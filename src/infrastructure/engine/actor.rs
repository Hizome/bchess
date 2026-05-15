use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use anyhow::Context;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;
use tokio::time::timeout;

use super::{
    AnalysisLine, AnalysisResult, GoMode, LogDirection, UciEngine,
};
use super::parser::{compute_score, parse_pv_moves, parse_uci_info, parse_uci_move, ParsedInfo};
use super::protocol::{
    drain_stdout, init_uci, send_line, set_option, wait_for_prefix, EngineLog,
};
use crate::domain::{Board, Move};

const ENGINE_TIMEOUT: Duration = Duration::from_secs(30);
const DEFAULT_MULTI_PV: u8 = 1;

/// Messages sent to the engine actor
#[allow(clippy::enum_variant_names)]
pub enum EngineCommand {
    Analyze {
        fen: String,
        go_mode: GoMode,
        lines: u8,
        response_tx: mpsc::Sender<anyhow::Result<AnalysisResult>>,
    },
    CalculateBestMove {
        fen: String,
        go_mode: GoMode,
        response_tx: mpsc::Sender<anyhow::Result<Move>>,
    },
    Stop,
    Shutdown,
}

/// Actor that manages UCI engine communication.
///
/// The actor owns the engine child process and runs a message loop
/// that processes one command at a time.
pub struct UciEngineActor {
    command_tx: mpsc::Sender<EngineCommand>,
    ready: bool,
}

impl UciEngineActor {
    /// Create a new UCI engine actor, spawning the engine process and
    /// initializing it with the UCI handshake.
    pub async fn new(engine_path: &Path) -> anyhow::Result<Self> {
        let mut child = Command::new(engine_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .with_context(|| format!("Failed to spawn UCI engine at {:?}", engine_path))?;

        let stdin = child.stdin.take().expect("Failed to take stdin");
        let stdout = child.stdout.take().expect("Failed to take stdout");
        let stderr = child.stderr.take().expect("Failed to take stderr");

        let (command_tx, command_rx) = mpsc::channel(16);

        // Spawn the message loop task
        tokio::spawn(Self::message_loop(child, stdin, stdout, stderr, command_rx));

        Ok(Self {
            command_tx,
            ready: true,
        })
    }

    /// Send an analyze request to the engine actor
    pub async fn analyze(
        &self,
        fen: &str,
        go_mode: GoMode,
        lines: u8,
    ) -> anyhow::Result<AnalysisResult> {
        let (response_tx, mut response_rx) = mpsc::channel(1);

        self.command_tx
            .send(EngineCommand::Analyze {
                fen: fen.to_string(),
                go_mode,
                lines,
                response_tx,
            })
            .await
            .context("Engine actor channel closed")?;

        match timeout(ENGINE_TIMEOUT, response_rx.recv()).await {
            Ok(Some(result)) => result,
            Ok(None) => anyhow::bail!("Engine actor dropped response channel"),
            Err(_) => anyhow::bail!("Engine analysis timed out"),
        }
    }

    /// Send a calculate-best-move request to the engine actor
    pub async fn calculate_best_move(
        &self,
        fen: &str,
        go_mode: GoMode,
    ) -> anyhow::Result<Move> {
        let (response_tx, mut response_rx) = mpsc::channel(1);

        self.command_tx
            .send(EngineCommand::CalculateBestMove {
                fen: fen.to_string(),
                go_mode,
                response_tx,
            })
            .await
            .context("Engine actor channel closed")?;

        match timeout(ENGINE_TIMEOUT, response_rx.recv()).await {
            Ok(Some(result)) => result,
            Ok(None) => anyhow::bail!("Engine actor dropped response channel"),
            Err(_) => anyhow::bail!("Engine best-move calculation timed out"),
        }
    }

    /// Request the engine to stop searching.
    pub async fn stop(&self) -> anyhow::Result<()> {
        self.command_tx
            .send(EngineCommand::Stop)
            .await
            .context("Engine actor channel closed")
    }

    /// Shut down the engine actor
    pub async fn shutdown(&self) -> anyhow::Result<()> {
        self.command_tx
            .send(EngineCommand::Shutdown)
            .await
            .map_err(|_| anyhow::anyhow!("Engine actor already shut down"))
    }

    /// Access to the internal ready flag.
    pub fn is_ready(&self) -> bool {
        self.ready
    }

    /// The main message loop that processes engine commands.
    async fn message_loop(
        mut child: Child,
        mut stdin: tokio::process::ChildStdin,
        stdout: tokio::process::ChildStdout,
        stderr: tokio::process::ChildStderr,
        mut command_rx: mpsc::Receiver<EngineCommand>,
    ) {
        let mut reader = BufReader::new(stdout);
        let mut log = EngineLog::new();

        // Spawn a task to drain stderr so the pipe doesn't fill up
        tokio::spawn(async move {
            let mut err_reader = BufReader::new(stderr);
            let mut line = String::new();
            loop {
                line.clear();
                match err_reader.read_line(&mut line).await {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        let trimmed = line.trim();
                        if !trimmed.is_empty() {
                            tracing::debug!("[engine stderr] {}", trimmed);
                        }
                    }
                }
            }
        });

        // Perform UCI handshake
        if let Err(e) = init_uci(&mut stdin, &mut reader, &mut log).await {
            tracing::error!("Failed to initialize UCI engine: {}", e);
            log.dump();
            let _ = child.kill().await;
            return;
        }

        // Process commands one at a time
        while let Some(cmd) = command_rx.recv().await {
            match cmd {
                EngineCommand::Analyze {
                    fen,
                    go_mode,
                    lines,
                    response_tx,
                } => {
                    let result =
                        Self::do_analyze(&mut stdin, &mut reader, &mut log, &fen, go_mode, lines)
                            .await;
                    let _ = response_tx.send(result).await;
                }
                EngineCommand::CalculateBestMove {
                    fen,
                    go_mode,
                    response_tx,
                } => {
                    let result = Self::do_calculate_best_move(
                        &mut stdin, &mut reader, &mut log, &fen, go_mode,
                    )
                    .await;
                    let _ = response_tx.send(result).await;
                }
                EngineCommand::Stop => {
                    let _ = send_line(&mut stdin, "stop", &mut log).await;
                }
                EngineCommand::Shutdown => {
                    let _ = send_line(&mut stdin, "quit", &mut log).await;
                    // Give the engine a moment to quit gracefully
                    tokio::time::sleep(Duration::from_millis(200)).await;
                    break;
                }
            }
        }

        // Clean up: drain any remaining output, then kill if necessary
        drain_stdout(&mut reader, &mut log, 50).await;
        let _ = child.kill().await;
        tracing::debug!("Engine process terminated");
    }

    /// Perform analysis: send position + go, collect info and bestmove lines
    async fn do_analyze(
        stdin: &mut tokio::process::ChildStdin,
        reader: &mut BufReader<tokio::process::ChildStdout>,
        log: &mut EngineLog,
        fen: &str,
        go_mode: GoMode,
        lines: u8,
    ) -> anyhow::Result<AnalysisResult> {
        // Configure MultiPV
        let target_multi_pv = if lines > 1 { lines } else { DEFAULT_MULTI_PV };
        set_option(stdin, reader, log, "MultiPV", &target_multi_pv.to_string()).await?;

        // Send position
        let position_cmd = format!("position fen {}", fen);
        send_line(stdin, &position_cmd, log).await?;

        // Send go command
        let go_cmd = go_mode.to_uci_string();
        send_line(stdin, &go_cmd, log).await?;

        // Read info lines and bestmove
        let mut info_lines: Vec<ParsedInfo> = Vec::new();
        let mut bestmove_uci: Option<String> = None;

        let mut line = String::new();
        loop {
            line.clear();
            let bytes = reader.read_line(&mut line).await?;
            if bytes == 0 {
                return Err(anyhow::anyhow!("Engine process terminated during analysis"));
            }

            let trimmed = line.trim();
            log.log(LogDirection::EngineToGui, trimmed);

            if trimmed.starts_with("info") {
                if let Some(info) = parse_uci_info(trimmed) {
                    info_lines.push(info);
                }
            } else if trimmed.starts_with("bestmove") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 2 {
                    bestmove_uci = Some(parts[1].to_string());
                }
                break;
            }
        }

        let bestmove_str =
            bestmove_uci.ok_or_else(|| anyhow::anyhow!("Engine did not return bestmove"))?;

        // Parse the board from FEN to convert UCI moves
        let board = Board::from_fen(fen)
            .map_err(|_| anyhow::anyhow!("Invalid FEN string for analysis"))?;

        let best_move = parse_uci_move(&bestmove_str, &board)
            .ok_or_else(|| anyhow::anyhow!("Failed to parse engine bestmove: {}", bestmove_str))?;

        // Group info lines by multipv index, keeping the one with the highest depth for each
        let num_lines = lines as usize;
        let mut best_info_per_line: Vec<Option<ParsedInfo>> = vec![None; num_lines.max(1)];

        for info in info_lines {
            let idx = info.multipv.unwrap_or(1) as usize;
            if idx == 0 || idx > num_lines.max(1) {
                continue;
            }
            let slot = &mut best_info_per_line[idx - 1];
            match slot {
                None => {
                    *slot = Some(info);
                }
                Some(existing) => {
                    let new_depth = info.depth.unwrap_or(0);
                    let old_depth = existing.depth.unwrap_or(0);
                    if new_depth >= old_depth {
                        *slot = Some(info);
                    }
                }
            }
        }

        // Build AnalysisLine entries
        let mut multi_lines = Vec::new();
        let mut best_score = 0.0_f64;

        for (i, opt_info) in best_info_per_line.into_iter().enumerate() {
            if let Some(info) = opt_info {
                let score = compute_score(info.score_cp, info.score_mate);
                if i == 0 {
                    best_score = score;
                }

                // Parse PV moves
                let pv_moves = parse_pv_moves(&info.pv, &board);

                // The move for this line: use the first PV move if available
                let mv = if let Some(first) = pv_moves.first() {
                    first.clone()
                } else {
                    continue;
                };

                multi_lines.push(AnalysisLine {
                    mv,
                    score,
                    pv: pv_moves,
                    depth: info.depth.unwrap_or_else(|| match go_mode {
                        GoMode::Depth(d) => d as u8,
                        _ => 0,
                    }),
                });
            }
        }

        // The primary PV from line 1 (best line)
        let (primary_pv, primary_depth) = multi_lines
            .first()
            .map(|l| (l.pv.clone(), l.depth))
            .unwrap_or((vec![best_move.clone()], match go_mode {
                GoMode::Depth(d) => d as u8,
                _ => 0,
            }));

        Ok(AnalysisResult {
            best_move,
            score: best_score,
            pv: primary_pv,
            depth: primary_depth,
            multi_lines,
        })
    }

    /// Calculate best move: similar to analyze but returns just the best Move
    async fn do_calculate_best_move(
        stdin: &mut tokio::process::ChildStdin,
        reader: &mut BufReader<tokio::process::ChildStdout>,
        log: &mut EngineLog,
        fen: &str,
        go_mode: GoMode,
    ) -> anyhow::Result<Move> {
        // Ensure MultiPV is reset to 1
        set_option(stdin, reader, log, "MultiPV", "1").await?;

        // Send position
        let position_cmd = format!("position fen {}", fen);
        send_line(stdin, &position_cmd, log).await?;

        // Send go command
        let go_cmd = go_mode.to_uci_string();
        send_line(stdin, &go_cmd, log).await?;

        // Read until bestmove
        let bestmove_line =
            wait_for_prefix(reader, "bestmove", Duration::from_secs(30), log).await?;

        let parts: Vec<&str> = bestmove_line.split_whitespace().collect();
        let bestmove_str = parts
            .get(1)
            .ok_or_else(|| anyhow::anyhow!("Engine did not return bestmove"))?;

        let board = Board::from_fen(fen)
            .map_err(|_| anyhow::anyhow!("Invalid FEN string for analysis"))?;

        parse_uci_move(bestmove_str, &board)
            .ok_or_else(|| anyhow::anyhow!("Failed to parse engine bestmove: {}", bestmove_str))
    }
}

/// UCI engine wrapper that implements the UciEngine trait
pub struct UciEngineImpl {
    actor: UciEngineActor,
}

impl UciEngineImpl {
    /// Create a new UciEngineImpl by spawning the engine at the given path
    pub async fn new(engine_path: &Path) -> anyhow::Result<Self> {
        let actor = UciEngineActor::new(engine_path).await?;
        Ok(Self { actor })
    }
}

#[async_trait::async_trait]
impl UciEngine for UciEngineImpl {
    async fn analyze(&self, fen: &str, go_mode: GoMode, lines: u8) -> anyhow::Result<AnalysisResult> {
        self.actor.analyze(fen, go_mode, lines).await
    }

    async fn calculate_best_move(&self, fen: &str, go_mode: GoMode) -> anyhow::Result<Move> {
        self.actor.calculate_best_move(fen, go_mode).await
    }

    async fn stop(&self) -> anyhow::Result<()> {
        self.actor.stop().await
    }

    fn is_ready(&self) -> bool {
        self.actor.is_ready()
    }
}
