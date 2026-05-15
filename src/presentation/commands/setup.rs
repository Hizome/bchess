use crate::application::repository::GameRepository;
use crate::domain::Color;
use crate::domain::game::{Game, GameMode};
use crate::infrastructure::config::Config;

/// Start a new game from a custom FEN position
pub fn execute_setup<R: GameRepository>(
    repo: &mut R,
    config: &mut Config,
    fen: &str,
    mode: GameMode,
    player_color: Color,
) -> anyhow::Result<()> {
    // Validate FEN
    let board = crate::domain::Board::from_fen(fen)
        .map_err(|_| anyhow::anyhow!("Invalid FEN: {}", fen))?;

    let game = Game::from_fen(mode, player_color, fen.to_string());

    repo.save(&game)?;
    config.current_game_id = Some(game.id().as_str().to_string());

    println!("New game started from custom position.");
    println!("Game ID: {}", game.id().as_str());
    println!("Mode: {:?} | You play: {:?}", mode, player_color);
    println!("FEN: {}", fen);
    println!("Turn: {:?}", board.side_to_move());

    Ok(())
}
