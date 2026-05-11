use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "bchess")]
#[command(about = "CLI chess game with blind play and engine analysis")]
pub enum Cli {
    /// Create a new game
    New {
        /// Game mode: pvp, pve, eve
        #[arg(short, long)]
        mode: Option<String>,
    },
    /// Make a move in the current game
    Move {
        /// The move to make (e.g., e2e4)
        #[arg(short, long)]
        mv: Option<String>,
    },
    /// Show the current board
    Show {
        /// Show board in blind mode
        #[arg(short, long)]
        blind: bool,
    },
    /// List saved games
    List {
        /// Filter by game status
        #[arg(short, long)]
        status: Option<String>,
    },
    /// Resume a saved game
    Resume {
        /// Game ID to resume
        #[arg(short, long)]
        id: Option<String>,
    },
    /// Analyze the current position with engine
    Analyze {
        /// Number of moves to analyze
        #[arg(short, long)]
        depth: Option<u32>,
    },
    /// Set the chess engine to use
    SetEngine {
        /// Path to engine executable
        #[arg(short, long)]
        path: Option<String>,
    },
}

impl Cli {
    pub fn new_cmd(&self) -> Option<&NewCmd> {
        match self {
            Cli::New { mode } => Some(mode),
            _ => None,
        }
    }

    pub fn move_cmd(&self) -> Option<&MoveCmd> {
        match self {
            Cli::Move { mv } => Some(mv),
            _ => None,
        }
    }

    pub fn show_cmd(&self) -> Option<&ShowCmd> {
        match self {
            Cli::Show { blind } => Some(blind),
            _ => None,
        }
    }

    pub fn list_cmd(&self) -> Option<&ListCmd> {
        match self {
            Cli::List { status } => Some(status),
            _ => None,
        }
    }

    pub fn resume_cmd(&self) -> Option<&ResumeCmd> {
        match self {
            Cli::Resume { id } => Some(id),
            _ => None,
        }
    }

    pub fn analyze_cmd(&self) -> Option<&AnalyzeCmd> {
        match self {
            Cli::Analyze { depth } => Some(depth),
            _ => None,
        }
    }

    pub fn set_engine_cmd(&self) -> Option<&SetEngineCmd> {
        match self {
            Cli::SetEngine { path } => Some(path),
            _ => None,
        }
    }
}

pub type NewCmd = Option<String>;
pub type MoveCmd = Option<String>;
pub type ShowCmd = bool;
pub type ListCmd = Option<String>;
pub type ResumeCmd = Option<String>;
pub type AnalyzeCmd = Option<u32>;
pub type SetEngineCmd = Option<String>;
