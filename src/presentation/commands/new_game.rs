use inquire::Select;
use crate::application::new_game::NewGameService;
use crate::application::repository::GameRepository;
use crate::domain::game::{Game, GameMode};
use crate::domain::piece::Color;
use crate::presentation::cli::NewCmd;

/// Execute the new game command
pub fn execute_new_game<R: GameRepository>(matches: &NewCmd, repo: &R) -> anyhow::Result<Game> {
    // Determine game mode from CLI argument or prompt interactively
    let mode = match &matches.mode {
        Some(m) => parse_game_mode(m)?,
        None => {
            let mode_options = vec!["pvp", "pve", "eve"];
            let selected = Select::new("Select game mode:", mode_options, "Which game mode would you like to play?").prompt()?;
            parse_game_mode(selected)?
        }
    };

    // Prompt for player color
    let color_options = vec!["White", "Black"];
    let color_selection = Select::new("Choose your color:", color_options.clone(), "Which color would you like to play?").prompt()?;
    let player_color = match color_selection {
        "White" => Color::White,
        "Black" => Color::Black,
        _ => Color::White,
    };

    // Create the game using the application service
    let mut service = NewGameService::new(repo.clone());
    let game = service.execute(mode, player_color)?;

    println!("Created new game: {}", game.id().as_str());
    println!("Mode: {:?}, Playing as: {:?}", game.mode(), game.player_color());

    Ok(game)
}

fn parse_game_mode(s: &str) -> anyhow::Result<GameMode> {
    match s.to_lowercase().as_str() {
        "pvp" => Ok(GameMode::Pvp),
        "pve" => Ok(GameMode::Pve),
        "eve" => Ok(GameMode::Eve),
        _ => anyhow::bail!("Invalid game mode: {}. Valid options are: pvp, pve, eve", s),
    }
}