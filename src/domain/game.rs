use crate::domain::board::Board;
use crate::domain::r#move::Move;
use crate::domain::piece::Color;

#[derive(Debug, Clone, PartialEq, Eq)]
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
    InvalidMove,
    GameAlreadyOver,
}

impl std::fmt::Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameError::InvalidMove => write!(f, "invalid move"),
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
    status: GameStatus,
    created_at: std::time::SystemTime,
    updated_at: std::time::SystemTime,
}

impl Game {
    pub fn new(mode: GameMode, player_color: Color) -> Self {
        Game {
            id: GameId::new(),
            mode,
            player_color,
            board: Board::starting(),
            history: Vec::new(),
            status: GameStatus::Ongoing,
            created_at: std::time::SystemTime::now(),
            updated_at: std::time::SystemTime::now(),
        }
    }

    pub fn id(&self) -> &GameId {
        &self.id
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn status(&self) -> GameStatus {
        self.status
    }

    pub fn make_move(&mut self, m: Move) -> Result<(), GameError> {
        if self.status != GameStatus::Ongoing {
            return Err(GameError::GameAlreadyOver);
        }

        // Validate the move - the move must be made by the correct side
        let moving_piece = self.board.piece_at(m.from());
        if moving_piece.is_none() {
            return Err(GameError::InvalidMove);
        }

        let piece_color = moving_piece.unwrap().who();
        if piece_color != self.board.side_to_move() {
            return Err(GameError::InvalidMove);
        }

        // Execute the move
        self.board.make_move(m.clone());

        // Add move to history
        self.history.push(m);

        // Update timestamp
        self.updated_at = std::time::SystemTime::now();

        // Check for game end conditions
        // For now, we just check if the game is ongoing
        // A full implementation would check for checkmate, stalemate, etc.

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
}
