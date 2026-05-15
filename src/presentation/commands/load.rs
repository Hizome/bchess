use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use crate::application::repository::GameRepository;
use crate::domain::Color;
use crate::domain::game::{Game, GameMode};
use crate::infrastructure::config::Config;
use crate::infrastructure::pgn::{game_from_pgn, parse_pgn};

/// Load a game from a PGN file and set it as the current game
pub fn execute_load<R: GameRepository>(
    repo: &mut R,
    config: &mut Config,
    path: &Path,
    mode: Option<GameMode>,
    color: Option<Color>,
) -> anyhow::Result<()> {
    let file = File::open(path)
        .map_err(|e| anyhow::anyhow!("Cannot open {}: {}", path.display(), e))?;
    let reader = BufReader::new(file);

    let (moves, initial_fen, result) = parse_pgn(reader)?;

    let game_mode = mode.unwrap_or(GameMode::Pvp);
    let player_color = color.unwrap_or(Color::White);

    let mut game = game_from_pgn(moves, initial_fen, game_mode, player_color)?;

    // Override the result if it was explicitly set in PGN and game is over
    match result.as_str() {
        "1-0" => {
            game = Game::from_raw(
                game.id().clone(),
                game.mode(),
                game.player_color(),
                game.board().clone(),
                game.history().to_vec(),
                game.position_history().to_vec(),
                crate::domain::game::GameStatus::WhiteWin,
                game.initial_fen().to_string(),
                game.created_at(),
                std::time::SystemTime::now(),
            );
        }
        "0-1" => {
            game = Game::from_raw(
                game.id().clone(),
                game.mode(),
                game.player_color(),
                game.board().clone(),
                game.history().to_vec(),
                game.position_history().to_vec(),
                crate::domain::game::GameStatus::BlackWin,
                game.initial_fen().to_string(),
                game.created_at(),
                std::time::SystemTime::now(),
            );
        }
        "1/2-1/2" => {
            game = Game::from_raw(
                game.id().clone(),
                game.mode(),
                game.player_color(),
                game.board().clone(),
                game.history().to_vec(),
                game.position_history().to_vec(),
                crate::domain::game::GameStatus::Draw,
                game.initial_fen().to_string(),
                game.created_at(),
                std::time::SystemTime::now(),
            );
        }
        _ => {}
    }

    repo.save(&game)?;
    config.current_game_id = Some(game.id().as_str().to_string());

    let history = game.history();
    if history.is_empty() {
        println!("Loaded game from {} (no moves yet).", path.display());
    } else {
        println!("Loaded game from {} with {} move(s).", path.display(), history.len());
    }
    println!("Game ID: {}", game.id().as_str());
    println!("Mode: {:?} | You play: {:?}", game.mode(), game.player_color());
    println!("Turn: {:?}", game.board().side_to_move());

    Ok(())
}
