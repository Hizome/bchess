use std::time::{Duration, Instant};

use anyhow::Context;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout};
use tokio::time::timeout;

/// UCI search mode variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoMode {
    /// Search up to a given depth (plies)
    Depth(u16),
    /// Search for a fixed amount of time (milliseconds)
    Movetime(u64),
    /// Search until `stop()` is called
    Infinite,
    /// Search up to a given number of nodes
    Nodes(u64),
}

impl GoMode {
    /// Convert the mode to the UCI `go` command suffix.
    pub fn to_uci_string(&self) -> String {
        match self {
            GoMode::Depth(d) => format!("go depth {}", d),
            GoMode::Movetime(ms) => format!("go movetime {}", ms),
            GoMode::Infinite => "go infinite".to_string(),
            GoMode::Nodes(n) => format!("go nodes {}", n),
        }
    }
}

/// A single logged message direction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogDirection {
    GuiToEngine,
    EngineToGui,
}

/// One entry in the engine communication log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub direction: LogDirection,
    pub timestamp: Instant,
    pub message: String,
}

/// Records all UCI communication for debugging.
#[derive(Debug, Clone, Default)]
pub struct EngineLog {
    pub entries: Vec<LogEntry>,
}

impl EngineLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn log(&mut self, direction: LogDirection, message: impl Into<String>) {
        self.entries.push(LogEntry {
            direction,
            timestamp: Instant::now(),
            message: message.into(),
        });
    }

    /// Print all logged messages to stderr (useful for debugging).
    pub fn dump(&self) {
        for entry in &self.entries {
            let arrow = match entry.direction {
                LogDirection::GuiToEngine => "->",
                LogDirection::EngineToGui => "<-",
            };
            eprintln!("[engine] {} {}", arrow, entry.message);
        }
    }

    /// Print only the last N entries.
    pub fn dump_last(&self, n: usize) {
        let start = self.entries.len().saturating_sub(n);
        for entry in &self.entries[start..] {
            let arrow = match entry.direction {
                LogDirection::GuiToEngine => "->",
                LogDirection::EngineToGui => "<-",
            };
            eprintln!("[engine] {} {}", arrow, entry.message);
        }
    }
}

/// Initialize the engine with the standard UCI handshake.
pub async fn init_uci(
    stdin: &mut ChildStdin,
    reader: &mut BufReader<ChildStdout>,
    log: &mut EngineLog,
) -> anyhow::Result<()> {
    send_line(stdin, "uci", log).await?;
    wait_for(reader, "uciok", Duration::from_secs(10), log).await?;

    send_line(stdin, "isready", log).await?;
    wait_for(reader, "readyok", Duration::from_secs(10), log).await?;

    Ok(())
}

/// Send a line to the engine, logging it.
pub async fn send_line(
    stdin: &mut ChildStdin,
    line: &str,
    log: &mut EngineLog,
) -> anyhow::Result<()> {
    let cmd = format!("{}\n", line);
    stdin.write_all(cmd.as_bytes()).await?;
    stdin.flush().await?;
    log.log(LogDirection::GuiToEngine, line);
    Ok(())
}

/// Read lines from the engine until a line containing `target` is found.
pub async fn wait_for(
    reader: &mut BufReader<ChildStdout>,
    target: &str,
    timeout_duration: Duration,
    log: &mut EngineLog,
) -> anyhow::Result<()> {
    let result = timeout(timeout_duration, async {
        let mut line = String::new();
        loop {
            line.clear();
            let bytes = reader.read_line(&mut line).await?;
            if bytes == 0 {
                return Err(anyhow::anyhow!("Engine process terminated unexpectedly"));
            }
            let trimmed = line.trim();
            log.log(LogDirection::EngineToGui, trimmed);
            if trimmed == target {
                return Ok(());
            }
        }
    })
    .await;

    result.context(format!("Timed out waiting for '{}' from engine", target))?
}

/// Read lines from the engine until a line starting with `prefix` is found,
/// returning that line. Logs all intermediate lines.
pub async fn wait_for_prefix(
    reader: &mut BufReader<ChildStdout>,
    prefix: &str,
    timeout_duration: Duration,
    log: &mut EngineLog,
) -> anyhow::Result<String> {
    let result = timeout(timeout_duration, async {
        let mut line = String::new();
        loop {
            line.clear();
            let bytes = reader.read_line(&mut line).await?;
            if bytes == 0 {
                return Err(anyhow::anyhow!("Engine process terminated unexpectedly"));
            }
            let trimmed = line.trim().to_string();
            log.log(LogDirection::EngineToGui, &trimmed);
            if trimmed.starts_with(prefix) {
                return Ok(trimmed);
            }
        }
    })
    .await;

    result.context(format!("Timed out waiting for '{}' from engine", prefix))?
}

/// Drain any pending stdout from the engine (non-blocking, best effort).
pub async fn drain_stdout(
    reader: &mut BufReader<ChildStdout>,
    log: &mut EngineLog,
    max_lines: usize,
) {
    let mut line = String::new();
    for _ in 0..max_lines {
        line.clear();
        match tokio::time::timeout(Duration::from_millis(50), reader.read_line(&mut line)).await {
            Ok(Ok(0)) | Ok(Err(_)) | Err(_) => break,
            Ok(Ok(_)) => {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    log.log(LogDirection::EngineToGui, trimmed);
                }
            }
        }
    }
}

/// Kill a child process synchronously (best effort).
pub fn kill_sync(child: &mut Child) {
    if let Some(id) = child.id() {
        let _ = std::process::Command::new("kill")
            .arg("-9")
            .arg(id.to_string())
            .status();
    }
}

/// Set an engine option via UCI.
pub async fn set_option(
    stdin: &mut ChildStdin,
    reader: &mut BufReader<ChildStdout>,
    log: &mut EngineLog,
    name: &str,
    value: &str,
) -> anyhow::Result<()> {
    let cmd = format!("setoption name {} value {}", name, value);
    send_line(stdin, &cmd, log).await?;
    send_line(stdin, "isready", log).await?;
    wait_for(reader, "readyok", Duration::from_secs(5), log).await?;
    Ok(())
}
