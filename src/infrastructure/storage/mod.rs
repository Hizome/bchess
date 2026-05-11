mod repository;

pub use repository::SqliteRepository;

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use crate::application::repository::GameRepository;
    use crate::domain::{Game, GameMode, Color};

    #[test]
    fn test_save_and_load_game() {
        let dir = tempdir().unwrap();
        let repo = SqliteRepository::new(dir.path().join("test.db")).unwrap();
        let game = Game::new(GameMode::Pvp, Color::White);
        repo.save(&game).unwrap();
        let loaded = repo.find_by_id(game.id()).unwrap();
        assert_eq!(loaded, Some(game));
    }
}
