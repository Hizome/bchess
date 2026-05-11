use crate::domain::game::Game;
use crate::domain::game::GameId;

pub trait GameRepository: Send + Sync {
    fn save(&self, game: &Game) -> anyhow::Result<()>;
    fn find_by_id(&self, id: &GameId) -> anyhow::Result<Option<Game>>;
    fn find_all(&self) -> anyhow::Result<Vec<Game>>;
    fn delete(&self, id: &GameId) -> anyhow::Result<()>;
}