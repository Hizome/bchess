use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "bchess")]
#[command(about = "CLI chess game with blind play and engine analysis")]
pub enum Cli {
    New(NewCmd),
    Move(MoveCmd),
    Show(ShowCmd),
    List(ListCmd),
    Resume(ResumeCmd),
    Analyze(AnalyzeCmd),
    SetEngine(SetEngineCmd),
}

#[derive(Subcommand)]
pub enum NewCmd {
    /// Create a new game
    Run {
        /// Game mode: pvp, pve, eve
        #[arg(short, long)]
        mode: Option<String>,
    }
}

#[derive(Subcommand)]
pub enum MoveCmd {
    /// Make a move in the current game
    Run {
        /// The move to make (e.g., e2e4)
        #[arg(short, long)]
        mv: Option<String>,
    }
}

#[derive(Subcommand)]
pub enum ShowCmd {
    /// Show the current board
    Run {
        /// Show board in blind mode
        #[arg(short, long)]
        blind: bool,
    }
}

#[derive(Subcommand)]
pub enum ListCmd {
    /// List saved games
    Run {
        /// Filter by game status
        #[arg(short, long)]
        status: Option<String>,
    }
}

#[derive(Subcommand)]
pub enum ResumeCmd {
    /// Resume a saved game
    Run {
        /// Game ID to resume
        #[arg(short, long)]
        id: Option<String>,
    }
}

#[derive(Subcommand)]
pub enum AnalyzeCmd {
    /// Analyze the current position with engine
    Run {
        /// Number of moves to analyze
        #[arg(short, long)]
        depth: Option<u32>,
    }
}

#[derive(Subcommand)]
pub enum SetEngineCmd {
    /// Set the chess engine to use
    Run {
        /// Path to engine executable
        #[arg(short, long)]
        path: Option<String>,
    }
}
