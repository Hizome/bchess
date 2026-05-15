use clap::Parser;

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
        /// Start from a custom FEN position
        #[arg(short, long)]
        fen: Option<String>,
    },
    /// Make a move in the current game
    #[command(visible_alias = "m")]
    Move {
        /// The move to make (e.g., e4)
        mv: String,
    },
    /// Show the current board
    #[command(visible_alias = "s")]
    Show {
        /// Show board in blind mode
        #[arg(short, long)]
        blind: bool,
        /// Flip the board temporarily (this turn only)
        #[arg(short, long)]
        flip: bool,
        /// Toggle default perspective permanently
        #[arg(short, long)]
        turn: bool,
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
        /// Analysis depth (plies)
        #[arg(short, long)]
        depth: Option<u32>,
        /// Analysis time in milliseconds
        #[arg(short, long)]
        time: Option<u64>,
        /// Search until interrupted (Ctrl+C)
        #[arg(short, long)]
        infinite: bool,
        /// Number of lines to analyze
        #[arg(short, long)]
        lines: Option<u32>,
        /// Path to UCI engine executable
        #[arg(short, long)]
        engine: Option<String>,
    },
    /// Show moves played so far (game notation)
    #[command(visible_alias = "mv")]
    Moves,
    /// Undo last move(s)
    #[command(visible_alias = "u")]
    Undo {
        /// Number of moves to undo (PvP only)
        #[arg(short, long)]
        steps: Option<usize>,
    },
    /// Save current game to PGN file
    #[command(visible_alias = "sv")]
    Save {
        /// Output file path
        path: String,
        /// White player name
        #[arg(short, long)]
        white: Option<String>,
        /// Black player name
        #[arg(short, long)]
        black: Option<String>,
        /// Event name
        #[arg(short, long)]
        event: Option<String>,
    },
    /// Load a game from PGN file
    #[command(visible_alias = "ld")]
    Load {
        /// Input file path
        path: String,
        /// Game mode after loading: pvp, pve, eve
        #[arg(short, long)]
        mode: Option<String>,
        /// Player color after loading
        #[arg(short, long)]
        color: Option<String>,
    },
    /// Start a new game from a custom FEN position
    #[command(visible_alias = "su")]
    Setup {
        /// FEN string for the starting position
        fen: String,
        /// Game mode: pvp, pve, eve
        #[arg(short, long)]
        mode: Option<String>,
        /// Player color: white, black, random
        #[arg(short, long)]
        color: Option<String>,
    },
    /// Open settings menu
    #[command(visible_alias = "st")]
    Settings,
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
}

pub type NewCmd = Option<String>;
pub type MoveCmd = String;
pub type ShowCmd = bool;
pub type ListCmd = Option<String>;
pub type ResumeCmd = Option<String>;
pub type AnalyzeCmd = Option<u32>;
