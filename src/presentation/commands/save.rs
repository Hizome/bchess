use std::fs;
use std::path::Path;
use crate::application::repository::GameRepository;
use crate::domain::game::GameId;
use crate::infrastructure::pgn::generate_pgn;

/// Save the current game to a PGN file
pub fn execute_save<R: GameRepository>(
    repo: &R,
    game_id: &GameId,
    path: &Path,
    white: Option<&str>,
    black: Option<&str>,
    event: Option<&str>,
) -> anyhow::Result<()> {
    let game = repo
        .find_by_id(game_id)?
        .ok_or_else(|| anyhow::anyhow!("No active game"))?;

    let white_name = white.unwrap_or("White");
    let black_name = black.unwrap_or("Black");
    let event_name = event.unwrap_or("Casual Game");

    let pgn = generate_pgn(&game, white_name, black_name, event_name);
    fs::write(path, pgn)?;

    println!("Game saved to {}", path.display());
    Ok(())
}
