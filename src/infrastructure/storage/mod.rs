mod repository;

pub use repository::SqliteRepository;

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use crate::application::repository::GameRepository;
    use crate::domain::{Game, GameMode, Color, Move, Square};

    #[test]
    fn test_save_and_load_game() {
        let dir = tempdir().unwrap();
        let repo = SqliteRepository::new(dir.path().join("test.db")).unwrap();
        let game = Game::new(GameMode::Pvp, Color::White);
        repo.save(&game).unwrap();
        let loaded = repo.find_by_id(game.id()).unwrap();
        assert_eq!(loaded, Some(game));
    }

    #[test]
    fn test_save_and_load_game_with_moves() {
        let dir = tempdir().unwrap();
        let repo = SqliteRepository::new(dir.path().join("test.db")).unwrap();

        // Create a new game
        let mut game = Game::new(GameMode::Pvp, Color::White);

        // Make some moves
        let e2e4 = Move::new(
            Square::from_fen("e2").unwrap(),
            Square::from_fen("e4").unwrap(),
            None,
        );
        game.make_move(e2e4).unwrap();

        let d7d5 = Move::new(
            Square::from_fen("d7").unwrap(),
            Square::from_fen("d5").unwrap(),
            None,
        );
        game.make_move(d7d5).unwrap();

        // Save the game with moves
        repo.save(&game).unwrap();

        // Load the game back
        let loaded = repo.find_by_id(game.id()).unwrap().unwrap();

        // Verify the game state including history
        assert_eq!(loaded.id(), game.id());
        assert_eq!(loaded.history().len(), 2);
        assert_eq!(loaded.history()[0].from().to_fen(), "e2");
        assert_eq!(loaded.history()[0].to().to_fen(), "e4");
        assert_eq!(loaded.history()[1].from().to_fen(), "d7");
        assert_eq!(loaded.history()[1].to().to_fen(), "d5");
    }
}
