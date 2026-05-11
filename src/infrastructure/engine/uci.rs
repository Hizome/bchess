use std::path::Path;
use std::process::Stdio;

use anyhow::Context;
use async_trait::async_trait;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;

use super::{AnalysisResult, UciEngine};
use crate::domain::{Move, Square, File, Rank, PieceType};

/// Engine state
enum EngineState {
    Idle,
    Ready,
    Thinking,
}

/// Messages sent to the engine actor
enum EngineCommand {
    Analyze {
        fen: String,
        depth: u8,
        response_tx: mpsc::Sender<anyhow::Result<AnalysisResult>>,
    },
    CalculateBestMove {
        fen: String,
        depth: u8,
        response_tx: mpsc::Sender<anyhow::Result<Move>>,
    },
    IsReady,
}

/// Actor that manages UCI engine communication
pub struct UciEngineActor {
    child: Child,
    state: EngineState,
}

impl UciEngineActor {
    /// Create a new UCI engine actor
    pub fn new(engine_path: &Path) -> anyhow::Result<Self> {
        let mut child = Command::new(engine_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .context("Failed to spawn UCI engine")?;

        let stdin = child.stdin.take().expect("Failed to take stdin");
        let stdout = child.stdout.take().expect("Failed to take stdout");

        let mut actor = Self {
            child,
            state: EngineState::Idle,
        };

        // Spawn the message loop
        Self::spawn_message_loop(&mut actor, stdin, stdout);

        Ok(actor)
    }

    /// Spawn the async message loop for engine communication
    fn spawn_message_loop(&mut self, stdin: tokio::process::ChildStdin, stdout: tokio::process::ChildStdout) {
        // We use a simple approach with channels for command processing
        // The actual implementation would spawn a task to handle stdin/stdout
        let _ = (stdin, stdout);
    }
}

/// UCI engine wrapper that implements the UciEngine trait
pub struct UciEngineImpl {
    // Future addition: channel to communicate with actor
}

#[async_trait]
impl UciEngine for UciEngineImpl {
    async fn analyze(&self, fen: &str, depth: u8) -> anyhow::Result<AnalysisResult> {
        // Placeholder implementation
        // In a full implementation, this would communicate with the engine actor
        // via channels and return the analysis result
        anyhow::bail!("UCI engine not yet fully implemented")
    }

    async fn calculate_best_move(&self, fen: &str, depth: u8) -> anyhow::Result<Move> {
        // Placeholder implementation
        anyhow::bail!("UCI engine not yet fully implemented")
    }

    fn is_ready(&self) -> bool {
        false
    }
}

/// Parse a UCI move string (e.g., "e2e4" or "e7e8q") into a Move
pub fn parse_uci_move(uci: &str, board: &crate::domain::Board) -> Option<Move> {
    if uci.len() < 4 {
        return None;
    }

    let from_str = &uci[0..2];
    let to_str = &uci[2..4];
    let promotion = if uci.len() > 4 {
        match uci[4..].chars().next()? {
            'q' => Some(PieceType::Queen),
            'r' => Some(PieceType::Rook),
            'b' => Some(PieceType::Bishop),
            'n' => Some(PieceType::Knight),
            _ => None,
        }
    } else {
        None
    };

    let from = Square::from_fen(from_str)?;
    let to = Square::from_fen(to_str)?;

    Some(Move::new(from, to, promotion))
}

/// Parse UCI info string to extract score and pv
fn parse_uci_info(line: &str) -> Option<(f64, Vec<String>)> {
    let mut score = None;
    let mut pv = Vec::new();

    let parts: Vec<&str> = line.split_whitespace().collect();
    let mut i = 0;

    while i < parts.len() {
        match parts[i] {
            "score" if i + 2 < parts.len() => {
                if parts[i + 1] == "cp" {
                    score = parts[i + 2].parse().ok();
                }
                i += 2;
            }
            "pv" => {
                pv = parts[i + 1..].iter().map(|s| s.to_string()).collect();
                break;
            }
            _ => {}
        }
        i += 1;
    }

    score.map(|s| (s, pv))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_uci_move_simple() {
        let board = crate::domain::Board::starting();
        let m = parse_uci_move("e2e4", &board).unwrap();
        assert_eq!(m.from(), Square::new(File::E, Rank::Two));
        assert_eq!(m.to(), Square::new(File::E, Rank::Four));
        assert_eq!(m.promotion(), None);
    }

    #[test]
    fn test_parse_uci_move_promotion() {
        let board = crate::domain::Board::starting();
        let m = parse_uci_move("e7e8q", &board).unwrap();
        assert_eq!(m.from(), Square::new(File::E, Rank::Seven));
        assert_eq!(m.to(), Square::new(File::E, Rank::Eight));
        assert_eq!(m.promotion(), Some(PieceType::Queen));
    }
}
