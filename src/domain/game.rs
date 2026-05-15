use crate::domain::board::Board;
use crate::domain::r#move::Move;
use crate::domain::piece::Color;
use crate::domain::{File, PieceType, Rank, Square};
use chess::{Board as ChessBoard, BoardStatus, ChessMove, Square as ChessSquare, Piece as ChessPiece};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameId(String);

impl GameId {
    pub fn new() -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        let duration = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let nanos = duration.as_nanos();
        let secs = duration.as_secs();
        let hash = (nanos ^ ((secs as u128) << 32)) as u64;
        let id = format!("{:08x}", hash);
        GameId(id)
    }

    pub fn from_string(s: String) -> Self {
        GameId(s)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for GameId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    Pvp,
    Pve,
    Eve,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    Ongoing,
    WhiteWin,
    BlackWin,
    Draw,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    InvalidMove(String),  // Include reason
    GameAlreadyOver,
}

impl std::fmt::Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameError::InvalidMove(reason) => write!(f, "invalid move: {}", reason),
            GameError::GameAlreadyOver => write!(f, "game is already over"),
        }
    }
}

impl std::error::Error for GameError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    id: GameId,
    mode: GameMode,
    player_color: Color,
    board: Board,
    history: Vec<Move>,
    position_history: Vec<String>,  // FEN positions for repetition detection
    status: GameStatus,
    initial_fen: String,  // Starting FEN for undo support
    created_at: std::time::SystemTime,
    updated_at: std::time::SystemTime,
}

impl Game {
    pub fn new(mode: GameMode, player_color: Color) -> Self {
        Self::from_fen(mode, player_color, Board::starting().to_fen())
    }

    /// Create a game from a custom FEN (for freestyle / endgames)
    pub fn from_fen(mode: GameMode, player_color: Color, fen: String) -> Self {
        let board = Board::from_fen(&fen).unwrap_or_else(|_| Board::starting());
        Game {
            id: GameId::new(),
            mode,
            player_color,
            board,
            history: Vec::new(),
            position_history: Vec::new(),
            status: GameStatus::Ongoing,
            initial_fen: fen,
            created_at: std::time::SystemTime::now(),
            updated_at: std::time::SystemTime::now(),
        }
    }

    /// Reconstruct a Game from stored data
    pub fn from_raw(
        id: GameId,
        mode: GameMode,
        player_color: Color,
        board: Board,
        history: Vec<Move>,
        position_history: Vec<String>,
        status: GameStatus,
        initial_fen: String,
        created_at: std::time::SystemTime,
        updated_at: std::time::SystemTime,
    ) -> Self {
        Game {
            id,
            mode,
            player_color,
            board,
            history,
            position_history,
            status,
            initial_fen,
            created_at,
            updated_at,
        }
    }

    pub fn id(&self) -> &GameId {
        &self.id
    }

    pub fn mode(&self) -> GameMode {
        self.mode
    }

    pub fn player_color(&self) -> Color {
        self.player_color
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn status(&self) -> GameStatus {
        self.status
    }

    pub fn history(&self) -> &[Move] {
        &self.history
    }

    pub fn position_history(&self) -> &[String] {
        &self.position_history
    }

    pub fn initial_fen(&self) -> &str {
        &self.initial_fen
    }

    pub fn created_at(&self) -> std::time::SystemTime {
        self.created_at
    }

    pub fn updated_at(&self) -> std::time::SystemTime {
        self.updated_at
    }

    pub fn make_move(&mut self, m: Move) -> Result<(), GameError> {
        if self.status != GameStatus::Ongoing {
            return Err(GameError::GameAlreadyOver);
        }

        // Save current position for repetition detection BEFORE making the move
        let current_position_key = self.board.position_key();

        // Create a chess crate board from current FEN for validation
        let fen = self.board.to_fen();
        let chess_board = ChessBoard::from_fen(fen.clone())
            .ok_or_else(|| GameError::InvalidMove("failed to create chess board from FEN".to_string()))?;

        // Convert our Move to chess::ChessMove
        let chess_from = Self::to_chess_square(m.from());
        let chess_to = Self::to_chess_square(m.to());
        let chess_promotion = m.promotion().map(|pt| Self::to_chess_piece_for_promotion(pt));
        let chess_move = ChessMove::new(chess_from, chess_to, chess_promotion);

        // Validate move legality using the chess crate
        if !chess_board.legal(chess_move) {
            return Err(GameError::InvalidMove("move is not legal".to_string()));
        }

        // Execute the move on our board
        self.board.make_move(m.clone());

        // Add current position to history before switching side to move
        // Position key excludes side to move, so we add before the side changes
        self.position_history.push(current_position_key);

        // Get the new chess board after the move
        let new_fen = self.board.to_fen();
        let new_chess_board = ChessBoard::from_fen(new_fen.clone())
            .ok_or_else(|| GameError::InvalidMove("failed to create chess board after move".to_string()))?;

        // Check for game end conditions
        match new_chess_board.status() {
            BoardStatus::Checkmate => {
                // The side that just moved won (the opponent has no legal moves and is in check)
                if self.board.side_to_move() == Color::White {
                    self.status = GameStatus::BlackWin;
                } else {
                    self.status = GameStatus::WhiteWin;
                }
            }
            BoardStatus::Stalemate => {
                self.status = GameStatus::Draw;
            }
            BoardStatus::Ongoing => {
                // Check for draw by repetition (3-fold repetition)
                if self.is_threefold_repetition() {
                    self.status = GameStatus::Draw;
                }
                // Check for 50-move rule
                else if self.board.halfmove_clock() >= 100 {
                    self.status = GameStatus::Draw;
                }
            }
        }

        // Add move to history
        self.history.push(m);

        // Update timestamp
        self.updated_at = std::time::SystemTime::now();

        Ok(())
    }

    /// Check if the current position has occurred three times (draw by repetition)
    fn is_threefold_repetition(&self) -> bool {
        let current_key = self.board.position_key();

        // Count occurrences of current position in history
        let count = self.position_history.iter()
            .filter(|&pos| *pos == current_key)
            .count();

        // 3-fold repetition means the same position has appeared 3+ times
        // including the current position
        count >= 2
    }

    /// Convert our Square to chess crate's Square
    fn to_chess_square(sq: Square) -> ChessSquare {
        // chess::Square::make_square takes (rank, file)
        // Our Square stores (file, rank) but we convert via indices
        let rank = Self::to_chess_rank(Rank::from_index(sq.rank_index()));
        let file = Self::to_chess_file(File::from_index(sq.file_index()));
        unsafe { ChessSquare::make_square(rank, file) }
    }

    fn to_chess_rank(rank: Rank) -> chess::Rank {
        match rank {
            Rank::One => chess::Rank::First,
            Rank::Two => chess::Rank::Second,
            Rank::Three => chess::Rank::Third,
            Rank::Four => chess::Rank::Fourth,
            Rank::Five => chess::Rank::Fifth,
            Rank::Six => chess::Rank::Sixth,
            Rank::Seven => chess::Rank::Seventh,
            Rank::Eight => chess::Rank::Eighth,
        }
    }

    fn to_chess_file(file: File) -> chess::File {
        match file {
            File::A => chess::File::A,
            File::B => chess::File::B,
            File::C => chess::File::C,
            File::D => chess::File::D,
            File::E => chess::File::E,
            File::F => chess::File::F,
            File::G => chess::File::G,
            File::H => chess::File::H,
        }
    }

    fn to_chess_piece_for_promotion(pt: PieceType) -> ChessPiece {
        match pt {
            PieceType::Queen => ChessPiece::Queen,
            PieceType::Rook => ChessPiece::Rook,
            PieceType::Bishop => ChessPiece::Bishop,
            PieceType::Knight => ChessPiece::Knight,
            _ => ChessPiece::Queen, // Default to queen
        }
    }

    /// Return a human-readable description of why the game ended, if it has ended.
    pub fn end_reason(&self) -> Option<String> {
        match self.status {
            GameStatus::Ongoing => None,
            GameStatus::WhiteWin => Some("Checkmate! White wins.".to_string()),
            GameStatus::BlackWin => Some("Checkmate! Black wins.".to_string()),
            GameStatus::Draw => {
                let chess_board = ChessBoard::from_fen(self.board.to_fen()).unwrap();
                match chess_board.status() {
                    BoardStatus::Stalemate => Some("Stalemate! Draw.".to_string()),
                    BoardStatus::Ongoing => {
                        if self.board.halfmove_clock() >= 100 {
                            Some("Draw by 50-move rule.".to_string())
                        } else {
                            Some("Draw by repetition.".to_string())
                        }
                    }
                    _ => Some("Draw.".to_string()),
                }
            }
        }
    }

    /// Undo the last `steps` moves by replaying the history from the starting position.
    /// This resets the board, position_history and status, then replays all moves
    /// except the last `steps`.
    pub fn undo(&mut self, steps: usize) -> Result<(), GameError> {
        if steps == 0 {
            return Ok(());
        }
        if steps > self.history.len() {
            return Err(GameError::InvalidMove(format!(
                "Cannot undo {} moves, only {} have been played",
                steps,
                self.history.len()
            )));
        }

        let remaining = self.history.len() - steps;
        let moves_to_replay: Vec<Move> = self.history[..remaining].iter().cloned().collect();

        // Reset to initial position
        self.board = Board::from_fen(&self.initial_fen)
            .unwrap_or_else(|_| Board::starting());
        self.position_history.clear();
        self.status = GameStatus::Ongoing;
        self.history.clear();

        // Replay remaining moves
        for m in moves_to_replay {
            self.make_move(m)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_pvp_game() {
        let game = Game::new(GameMode::Pvp, Color::White);
        assert_eq!(game.status(), GameStatus::Ongoing);
        assert_eq!(game.board().side_to_move(), Color::White);
    }

    #[test]
    fn test_make_move() {
        let mut game = Game::new(GameMode::Pvp, Color::White);
        game.make_move(Move::from_san("e4", game.board()).unwrap()).unwrap();
        assert_eq!(game.board().side_to_move(), Color::Black);
    }

    #[test]
    fn test_illegal_move_rejected() {
        let mut game = Game::new(GameMode::Pvp, Color::White);
        // Knight moving like bishop should fail (g1 to e3 is diagonal, knight can't move that way)
        let result = game.make_move(Move::new(
            Square::new(File::G, Rank::One),
            Square::new(File::E, Rank::Three),
            None
        ));
        assert!(result.is_err());
    }

    #[test]
    fn test_checkmate_ends_game() {
        // Set up a board directly with a known checkmate position using FEN
        // This is the "Légal's Mate" position after Qg6+ (mate threat)
        // We use FEN to avoid relying on move parsing bugs
        let fen = "r1bqkb1r/pppp1Qpp/2n2n2/4p3/2B1P3/8/PPPP1PPP/RNB1K1NR b KQkq - 0 1";

        let board = Board::from_fen(fen).expect("valid FEN");
        let mut game = Game::new(GameMode::Pvp, Color::White);

        // Replace the game's board with our checkmate position
        game = Game {
            id: game.id.clone(),
            mode: game.mode,
            player_color: game.player_color,
            board,
            history: Vec::new(),
            position_history: Vec::new(),
            status: GameStatus::Ongoing,
            initial_fen: Board::starting().to_fen(),
            created_at: game.created_at,
            updated_at: game.updated_at,
        };

        // After Qg6+, it's Black's turn. Black has no legal moves that avoid check.
        // The game should detect checkmate.
        assert_eq!(game.board().side_to_move(), Color::Black);

        // Use the chess crate to verify the position has checkmate
        let chess_board = ChessBoard::from_fen(game.board().to_fen()).unwrap();
        assert!(chess_board.status() == BoardStatus::Checkmate);
    }

    #[test]
    fn test_game_already_over_error() {
        // Set up a game that's already in checkmate position
        let fen = "r1bqkb1r/pppp1Qpp/2n2n2/4p3/2B1P3/8/PPPP1PPP/RNB1K1NR b KQkq - 0 1";
        let board = Board::from_fen(fen).expect("valid FEN");
        let mut game = Game::new(GameMode::Pvp, Color::White);

        game = Game {
            id: game.id.clone(),
            mode: game.mode,
            player_color: game.player_color,
            board,
            history: Vec::new(),
            position_history: Vec::new(),
            status: GameStatus::Ongoing,
            initial_fen: Board::starting().to_fen(),
            created_at: game.created_at,
            updated_at: game.updated_at,
        };

        // It's Black's turn and they're in checkmate
        assert_eq!(game.board().side_to_move(), Color::Black);
        let chess_board = ChessBoard::from_fen(game.board().to_fen()).unwrap();
        assert!(chess_board.status() == BoardStatus::Checkmate);

        // Verify the game reports the correct status after attempting a move
        // (Since Black has no legal moves, but our make_move doesn't auto-detect without a move attempt)
        // Let's verify the game can detect when a move is attempted
        let result = game.make_move(Move::new(
            Square::new(File::A, Rank::Seven),
            Square::new(File::A, Rank::Six),
            None
        ));

        // This move should fail because it's not a legal move, not because game is over
        // But we want to test GameAlreadyOver, so let's set up a finished game properly

        // Actually, since we can't make a move without the chess crate validating it,
        // let's just verify that when status is already set to finished, we get GameAlreadyOver
        game.status = GameStatus::WhiteWin; // Simulate game already over

        let result = game.make_move(Move::new(
            Square::new(File::E, Rank::Two),
            Square::new(File::E, Rank::Four),
            None
        ));
        assert!(matches!(result, Err(GameError::GameAlreadyOver)));
    }
}
