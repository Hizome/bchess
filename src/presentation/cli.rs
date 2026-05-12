use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "bchess")]
#[command(about = "CLI chess game with blind play and engine analysis")]
pub enum Cli {
    /// Create a new game
    #[command(visible_alias = "n")]
    New {
        /// Game mode: pvp, pve, eve
        #[arg(short, long)]
        mode: Option<String>,
        /// Player color: white, black, random
        #[arg(short, long)]
        color: Option<String>,
    },
    /// Make a move in the current game
    #[command(visible_alias = "m")]
    Move {
        /// The move to make (e.g., e4)
        #[arg(short, long)]
        mv: Option<String>,
    },
    /// Show the current board
    #[command(visible_alias = "s")]
    Show {
        /// Show board in blind mode
        #[arg(short, long)]
        blind: bool,
        /// Flip the board (show from black's perspective)
        #[arg(short, long)]
        flip: bool,
    },
    /// List saved games
    #[command(visible_alias = "l")]
    List {
        /// Filter by game status
        #[arg(short, long)]
        status: Option<String>,
    },
    /// Resume a saved game
    #[command(visible_alias = "r")]
    Resume {
        /// Game ID to resume
        #[arg(short, long)]
        id: Option<String>,
    },
    /// Analyze the current position with engine
    #[command(visible_alias = "a")]
    Analyze {
        /// Analysis depth
        #[arg(short, long)]
        depth: Option<u32>,
        /// Number of lines to analyze
        #[arg(short, long)]
        lines: Option<u32>,
        /// Path to UCI engine executable
        #[arg(short, long)]
        engine: Option<String>,
    },
    /// Set the chess engine to use
    #[command(visible_alias = "se")]
    SetEngine {
        /// Path to engine executable
        #[arg(short, long)]
        path: Option<String>,
    },
    /// Set board theme
    #[command(visible_alias = "sb")]
    SetBoard,
    /// Set piece style
    #[command(visible_alias = "sp")]
    SetPiece,
}

impl Cli {
    pub fn new_cmd(&self) -> Option<&NewCmd> {
        match self {
            Cli::New { mode, .. } => Some(mode),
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
            Cli::Show { blind, .. } => Some(blind),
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
            Cli::Analyze { depth, .. } => Some(depth),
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
