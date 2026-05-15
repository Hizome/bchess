pub mod actor;
pub mod parser;
pub mod protocol;

pub use actor::{UciEngineActor, UciEngineImpl};
pub use parser::{compute_score, parse_pv_moves, parse_uci_move, parse_uci_info, ParsedInfo};
pub use protocol::{EngineLog, GoMode, LogDirection};

use crate::domain::Move;
use async_trait::async_trait;

/// A single line of analysis from the engine (one candidate move)
pub struct AnalysisLine {
    pub mv: Move,
    pub score: f64,
    pub pv: Vec<Move>,
    pub depth: u8,
}

/// Result of analyzing a position
pub struct AnalysisResult {
    pub best_move: Move,
    pub score: f64,
    pub pv: Vec<Move>,
    pub depth: u8,
    pub multi_lines: Vec<AnalysisLine>,
}

/// Trait for UCI chess engine interaction
#[async_trait]
pub trait UciEngine: Send + Sync {
    /// Analyze a position with the given search mode and number of lines.
    async fn analyze(&self, fen: &str, go_mode: GoMode, lines: u8) -> anyhow::Result<AnalysisResult>;

    /// Calculate the best move for a position using the given search mode.
    async fn calculate_best_move(&self, fen: &str, go_mode: GoMode) -> anyhow::Result<Move>;

    /// Stop the current search (sends `stop` to the engine).
    async fn stop(&self) -> anyhow::Result<()>;

    /// Returns true if the engine is ready for commands.
    fn is_ready(&self) -> bool;
}
