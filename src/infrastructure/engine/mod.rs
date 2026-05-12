pub mod uci;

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
    async fn analyze(&self, fen: &str, depth: u8, lines: u8) -> anyhow::Result<AnalysisResult>;
    async fn calculate_best_move(&self, fen: &str, depth: u8) -> anyhow::Result<Move>;
    fn is_ready(&self) -> bool;
}
