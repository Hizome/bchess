use crate::domain::game::{Game, GameId, GameMode};
use crate::domain::piece::Color;
use crate::application::repository::GameRepository;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

pub struct NewGameService<'a, R: GameRepository> {
    repo: &'a mut R,
}

impl<'a, R: GameRepository> NewGameService<'a, R> {
    pub fn new(repo: &'a mut R) -> Self {
        Self { repo }
    }

    pub fn execute(&mut self, mode: GameMode, player_color: Color) -> anyhow::Result<Game> {
        let game = Game::new(mode, player_color);
        self.repo.save(&game)?;
        Ok(game)
    }
}

/// In-memory mock repository for testing
pub struct MockRepo {
    games: Arc<RwLock<HashMap<GameId, Game>>>,
}

impl MockRepo {
    pub fn new() -> Self {
        Self {
            games: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for MockRepo {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for MockRepo {
    fn clone(&self) -> Self {
        Self {
            games: Arc::clone(&self.games),
        }
    }
}

impl GameRepository for MockRepo {
    fn save(&self, game: &Game) -> anyhow::Result<()> {
        let mut games = self.games.write().unwrap();
        games.insert(game.id().clone(), game.clone());
        Ok(())
    }

    fn find_by_id(&self, id: &GameId) -> anyhow::Result<Option<Game>> {
        let games = self.games.read().unwrap();
        Ok(games.get(id).cloned())
    }

    fn find_all(&self) -> anyhow::Result<Vec<Game>> {
        let games = self.games.read().unwrap();
        Ok(games.values().cloned().collect())
    }

    fn delete(&self, id: &GameId) -> anyhow::Result<()> {
        let mut games = self.games.write().unwrap();
        games.remove(id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_new_game() {
        let mut repo = MockRepo::new();
        let mut service = NewGameService::new(&mut repo);
        let game = service.execute(GameMode::Pvp, Color::White).unwrap();
        assert_eq!(game.mode(), GameMode::Pvp);
        assert_eq!(game.player_color(), Color::White);
    }

    #[test]
    fn test_new_game_is_saved() {
        let mut repo = MockRepo::new();
        let repo_clone = repo.clone();
        let mut service = NewGameService::new(&mut repo);
        let game = service.execute(GameMode::Pve, Color::Black).unwrap();

        // Verify the game was saved using the clone
        let saved_game = repo_clone.find_by_id(game.id()).unwrap().unwrap();
        assert_eq!(saved_game.id(), game.id());
    }
}
