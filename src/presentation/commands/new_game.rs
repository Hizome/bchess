use inquire::{Select, Text, CustomType};
use crate::application::new_game::NewGameService;
use crate::application::repository::GameRepository;
use crate::domain::game::{Game, GameMode};
use crate::domain::piece::Color;
use crate::presentation::cli::NewCmd;
use crate::infrastructure::config::Config;

/// Execute the new game command
pub fn execute_new_game<R: GameRepository>(
    mode_arg: &NewCmd,
    color_arg: &Option<String>,
    repo: &mut R,
    config: &mut Config,
) -> anyhow::Result<Game> {
    // Determine game mode from CLI argument or prompt interactively
    let mode = match mode_arg {
        Some(m) => parse_game_mode(m)?,
        None => {
            let mode_options = vec!["pvp", "pve", "eve"];
            let selected = Select::new("Select game mode:", mode_options).prompt()?;
            parse_game_mode(selected)?
        }
    };

    // Determine player color from CLI argument or prompt interactively
    // EVE mode doesn't need a player color, default to White
    let player_color = if mode == GameMode::Eve {
        Color::White
    } else {
        match color_arg.as_deref() {
            Some("white" | "White") => Color::White,
            Some("black" | "Black") => Color::Black,
            Some("random" | "Random") => {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos();
                if now % 2 == 0 { Color::White } else { Color::Black }
            }
            _ => {
                let color_options = vec!["White", "Black", "Random"];
                let color_selection = Select::new("Choose your color:", color_options.clone())
                    .prompt()
                    .unwrap_or("White");
                match color_selection {
                    "White" => Color::White,
                    "Black" => Color::Black,
                    "Random" => {
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_nanos();
                        if now % 2 == 0 { Color::White } else { Color::Black }
                    }
                    _ => Color::White,
                }
            }
        }
    };

    // For PVE or EVE, prompt for engine settings (auto-fallback in non-TTY)
    if mode == GameMode::Pve || mode == GameMode::Eve {
        let engine_default = config.default_engine.clone()
            .unwrap_or_else(|| "/usr/local/bin/stockfish".to_string());
        let engine_path = Text::new("Engine path:")
            .with_default(&engine_default)
            .prompt()
            .unwrap_or_else(|_| engine_default.clone());
        if std::path::Path::new(&engine_path).exists() {
            config.default_engine = Some(engine_path);
        } else {
            println!("Warning: Engine not found at {}", engine_path);
        }

        let depth: u8 = CustomType::new("Engine thinking depth:")
            .with_default(config.default_depth)
            .prompt()
            .unwrap_or(config.default_depth);
        config.default_depth = depth;
    }

    // Create the game using the application service
    let mut service = NewGameService::new(repo);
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
