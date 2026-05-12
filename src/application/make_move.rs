use crate::domain::game::{Game, GameId};
use crate::domain::piece::Color;
use crate::domain::r#move::Move;
use crate::application::repository::GameRepository;
use crate::application::new_game::MockRepo;

pub struct MakeMoveService<'a, R: GameRepository> {
    repo: &'a mut R,
}

impl<'a, R: GameRepository> MakeMoveService<'a, R> {
    pub fn new(repo: &'a mut R) -> Self {
        Self { repo }
    }

    pub fn execute(&mut self, game_id: GameId, san: &str) -> anyhow::Result<Game> {
        let mut game = self.repo.find_by_id(&game_id)?
            .ok_or_else(|| anyhow::anyhow!("Game not found"))?;
        let m = Move::from_san(san, game.board())?;
        game.make_move(m)?;
        self.repo.save(&game)?;
        Ok(game)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::game::GameMode;

    #[test]
    fn test_make_valid_move() {
        let mut repo = MockRepo::new();
        let game = Game::new(GameMode::Pvp, Color::White);
        let game_id = game.id().clone();

        // Save the game first using MockRepo directly
        repo.save(&game).unwrap();

        let mut service = MakeMoveService::new(&mut repo);
        let result = service.execute(game_id, "e4");
        assert!(result.is_ok());
    }

    #[test]
    fn test_make_invalid_move() {
        let mut repo = MockRepo::new();
        let game = Game::new(GameMode::Pvp, Color::White);
        let game_id = game.id().clone();

        // Save the game first using MockRepo directly
        repo.save(&game).unwrap();

        let mut service = MakeMoveService::new(&mut repo);
        // White can't play e5 first - this is an invalid move sequence
        let result = service.execute(game_id, "e5");
        assert!(result.is_err());
    }
}
