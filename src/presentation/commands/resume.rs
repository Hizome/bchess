use crate::application::repository::GameRepository;
use crate::domain::game::{GameId, GameStatus};
use crate::domain::piece::Color;
use crate::infrastructure::config::Config;

/// Execute the resume command
pub fn execute_resume<R: GameRepository>(
    id: &Option<String>,
    repo: &R,
    config: &mut Config,
) -> anyhow::Result<()> {
    let game = if let Some(game_id) = id {
        // Resume a specific game by ID
        repo.find_by_id(&GameId::from_string(game_id.clone()))?
            .ok_or_else(|| anyhow::anyhow!("Game not found: {}", game_id))?
    } else {
        // Find the most recent ongoing game
        let games = repo.find_all()?;
        games
            .into_iter()
            .filter(|g| g.status() == GameStatus::Ongoing)
            .max_by_key(|g| g.updated_at())
            .ok_or_else(|| anyhow::anyhow!("No ongoing game found. Use 'bchess new' to create a game first."))?
    };

    // Check that the game is still ongoing
    if game.status() != GameStatus::Ongoing {
        anyhow::bail!("Game {} is already finished.", game.id().as_str());
    }

    // Save the current game ID to config
    config.current_game_id = Some(game.id().as_str().to_string());

    let color_str = match game.board().side_to_move() {
        Color::White => "White",
        Color::Black => "Black",
    };
    let fullmove = game.board().fullmove_number();

    println!("Resumed game: {}", game.id().as_str());
    println!("Current turn: {} move {}", color_str, fullmove);
    println!("Use 'bchess move <move>' to continue");
    println!("Use 'bchess show' to view the board");

    Ok(())
}
