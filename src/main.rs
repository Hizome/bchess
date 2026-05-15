mod application;
mod domain;
mod infrastructure;
mod presentation;

use std::path::PathBuf;
use clap::Parser;
use presentation::cli::Cli;
use presentation::commands::{execute_new_game, execute_move, execute_show, execute_list, execute_analyze, execute_resume, execute_settings, execute_moves, execute_undo, execute_save, execute_load, execute_setup};
use infrastructure::storage::SqliteRepository;
use infrastructure::renderer::{ImageRenderer, ThemeLoader, BoardRenderer};
use infrastructure::config::{Config, ConfigManager};
use infrastructure::engine::{UciEngineImpl, UciEngine, GoMode};
use application::repository::GameRepository;
use crate::domain::game::Game;
use crate::domain::piece::Color;

/// Get the database path, creating directories if needed
fn get_db_path() -> PathBuf {
    let data_dir = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from(".bchess"))
        .join("bchess");

    if !data_dir.exists() {
        let _ = std::fs::create_dir_all(&data_dir);
    }

    data_dir.join("games.db")
}

/// Create a new game and save it as the current game in config
fn new_game<R: GameRepository>(
    mode: Option<String>,
    color: Option<String>,
    repo: &mut R,
    config: &mut Config,
    config_manager: &ConfigManager,
) -> anyhow::Result<Game> {
    let game = execute_new_game(&mode, &color, repo, config)?;
    config.current_game_id = Some(game.id().as_str().to_string());
    config_manager.save(config)?;
    Ok(game)
}

/// Find the active (ongoing) game, first checking config for current_game_id
fn find_active_game<R: GameRepository>(
    repo: &R,
    config: &Config,
) -> anyhow::Result<crate::domain::game::GameId> {
    use crate::domain::game::GameStatus;

    // First, try the current_game_id from config
    if let Some(ref game_id_str) = config.current_game_id {
        let game_id = crate::domain::game::GameId::from_string(game_id_str.clone());
        if let Some(game) = repo.find_by_id(&game_id)? {
            if game.status() == GameStatus::Ongoing {
                return Ok(game_id);
            }
        }
    }

    // Fall back to finding any ongoing game
    let games = repo.find_all()?;
    let active_game = games
        .into_iter()
        .find(|g| g.status() == GameStatus::Ongoing)
        .ok_or_else(|| anyhow::anyhow!("No active game found. Use 'bchess new' to create a game first."))?;
    Ok(active_game.id().clone())
}

/// Find the current game from config, regardless of status (for show/analyze)
fn find_current_game<R: GameRepository>(
    repo: &R,
    config: &Config,
) -> anyhow::Result<crate::domain::game::GameId> {
    use crate::domain::game::GameStatus;

    if let Some(ref game_id_str) = config.current_game_id {
        let game_id = crate::domain::game::GameId::from_string(game_id_str.clone());
        if repo.find_by_id(&game_id)?.is_some() {
            return Ok(game_id);
        }
    }

    // Fall back to finding any game (ongoing or finished)
    let games = repo.find_all()?;
    let game = games
        .into_iter()
        .next()
        .ok_or_else(|| anyhow::anyhow!("No game found. Use 'bchess new' to create a game first."))?;
    Ok(game.id().clone())
}


/// Show the board
fn show_board<R: GameRepository>(
    blind: bool,
    flip: bool,
    flip_perspective: bool,
    show_coordinates: bool,
    repo: &R,
    game_id: &crate::domain::game::GameId,
    renderer: &dyn BoardRenderer,
    theme: Box<dyn infrastructure::renderer::Theme>,
    board_theme: Option<String>,
) -> anyhow::Result<()> {
    execute_show(blind, flip, flip_perspective, show_coordinates, repo, game_id, renderer, theme.as_ref(), board_theme)?;
    Ok(())
}

fn parse_game_mode(s: &str) -> anyhow::Result<domain::game::GameMode> {
    match s.to_lowercase().as_str() {
        "pvp" => Ok(domain::game::GameMode::Pvp),
        "pve" => Ok(domain::game::GameMode::Pve),
        "eve" => Ok(domain::game::GameMode::Eve),
        _ => anyhow::bail!("Invalid game mode: {}. Valid options are: pvp, pve, eve", s),
    }
}

fn parse_color(s: &str) -> anyhow::Result<Color> {
    match s.to_lowercase().as_str() {
        "white" => Ok(Color::White),
        "black" => Ok(Color::Black),
        "random" => {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            Ok(if now % 2 == 0 { Color::White } else { Color::Black })
        }
        _ => anyhow::bail!("Invalid color: {}. Valid options are: white, black, random", s),
    }
}

/// List games
fn list_games<R: GameRepository>(
    status: Option<String>,
    repo: &R,
) -> anyhow::Result<()> {
    execute_list(&status, repo)?;
    Ok(())
}

/// Resolve the engine path: use provided path, config path, or try to find "stockfish" in PATH
fn resolve_engine_path(engine_path: Option<&str>, config: &Config) -> anyhow::Result<PathBuf> {
    // 1. Explicit --engine flag takes priority
    if let Some(path) = engine_path {
        let p = PathBuf::from(path);
        if p.exists() {
            return Ok(p);
        }
        anyhow::bail!("Engine not found at specified path: {}", path);
    }

    // 2. Config default_engine
    if let Some(ref path) = config.default_engine {
        let p = PathBuf::from(path);
        if p.exists() {
            return Ok(p);
        }
    }

    // 3. Search for "stockfish" in PATH
    let path_var = std::env::var("PATH").unwrap_or_default();
    let separator = if cfg!(windows) { ';' } else { ':' };
    for dir in path_var.split(separator) {
        let candidate = PathBuf::from(dir).join("stockfish");
        if candidate.exists() {
            return Ok(candidate);
        }
    }

    anyhow::bail!(
        "Could not find 'stockfish' in PATH. Install stockfish or specify engine path with --engine <path> or 'bchess settings'"
    )
}

/// Resume a game
fn resume_game<R: GameRepository>(
    id: Option<String>,
    repo: &R,
    config: &mut Config,
    config_manager: &ConfigManager,
) -> anyhow::Result<()> {
    execute_resume(&id, repo, config)?;
    config_manager.save(config)?;
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();
    let mut repo = SqliteRepository::new(get_db_path())?;
    let theme_loader = ThemeLoader::new();
    use crate::domain::game::{GameMode, GameStatus};
    let mut config_manager = ConfigManager::new();
    let mut config = config_manager.load()?;

    match cli {
        Cli::New { mode, color, fen } => {
            let mut game = if let Some(ref fen_str) = fen {
                // Custom starting position via FEN
                let game_mode = parse_game_mode(mode.as_deref().unwrap_or("pvp"))?;
                let player_color = parse_color(color.as_deref().unwrap_or("white"))?;
                let game = Game::from_fen(game_mode, player_color, fen_str.clone());
                repo.save(&game)?;
                config.current_game_id = Some(game.id().as_str().to_string());
                config_manager.save(&config)?;
                println!("Created new game from custom FEN: {}", game.id().as_str());
                println!("Mode: {:?}, Playing as: {:?}", game.mode(), game.player_color());
                game
            } else {
                new_game(mode, color, &mut repo, &mut config, &config_manager)?
            };

            // PvE + Black: engine plays the opening move
            if game.mode() == GameMode::Pve && game.player_color() == Color::Black && game.status() == GameStatus::Ongoing {
                let engine_path = resolve_engine_path(None, &config)?;
                let engine_impl = UciEngineImpl::new(&engine_path).await?;
                let fen = game.board().to_fen();
                let engine_move = engine_impl.calculate_best_move(&fen, GoMode::Depth(config.default_depth as u16)).await?;
                let san = engine_move.to_san(game.board());
                game.make_move(engine_move)?;
                repo.save(&game)?;
                println!("Engine played: {}", san);
                println!("Turn: {:?}", game.board().side_to_move());
                if let Some(reason) = game.end_reason() {
                    println!("{}", reason);
                }

                if config.auto_show {
                    let board_theme = if config.board_theme == "lichess" { None } else { Some(config.board_theme.clone()) };
                    let _ = show_board(false, false, config.flip_perspective, config.show_coordinates, &repo, game.id(), &ImageRenderer::new(), theme_loader.load("lichess")?, board_theme);
                }
            }

            // EVE: engine vs engine auto-play
            if game.mode() == GameMode::Eve && game.status() == GameStatus::Ongoing {
                let engine_path = resolve_engine_path(None, &config)?;
                let engine_impl = UciEngineImpl::new(&engine_path).await?;
                println!("Engine vs Engine match started...");

                while game.status() == GameStatus::Ongoing {
                    let fen = game.board().to_fen();
                    let engine_move = engine_impl.calculate_best_move(&fen, GoMode::Depth(config.default_depth as u16)).await?;
                    let san = engine_move.to_san(game.board());
                    game.make_move(engine_move)?;
                    repo.save(&game)?;
                    print!("{} ", san);
                }
                println!();
                if let Some(reason) = game.end_reason() {
                    println!("{}", reason);
                }
                println!("Total moves: {}", game.history().len());

                if config.auto_show {
                    let board_theme = if config.board_theme == "lichess" { None } else { Some(config.board_theme.clone()) };
                    let _ = show_board(false, false, config.flip_perspective, config.show_coordinates, &repo, game.id(), &ImageRenderer::new(), theme_loader.load("lichess")?, board_theme);
                }
            }
        }
        Cli::Move { mv } => {
            let game_id = find_active_game(&repo, &config)?;
            let mut game = repo.find_by_id(&game_id)?.ok_or_else(|| anyhow::anyhow!("Game not found"))?;

            // PvE: reject move if it's the engine's turn
            if game.mode() == GameMode::Pve {
                let side = game.board().side_to_move();
                let player = game.player_color();
                if side != player {
                    anyhow::bail!("It's the engine's turn ({:?} to move). Wait for the engine.", side);
                }
            }

            let mut game = execute_move(mv.as_str(), &mut repo, &game_id)?;

            // Auto-show board after player's move
            if config.auto_show {
                let board_theme = if config.board_theme == "lichess" { None } else { Some(config.board_theme.clone()) };
                let _ = show_board(false, false, config.flip_perspective, config.show_coordinates, &repo, &game_id, &ImageRenderer::new(), theme_loader.load("lichess")?, board_theme);
            }

            // PVE: engine responds automatically after player's move
            if game.mode() == GameMode::Pve && game.status() == GameStatus::Ongoing {
                let engine_path = resolve_engine_path(None, &config)?;
                let engine_impl = UciEngineImpl::new(&engine_path).await?;
                let fen = game.board().to_fen();
                let engine_move = engine_impl.calculate_best_move(&fen, GoMode::Depth(config.default_depth as u16)).await?;
                let san = engine_move.to_san(game.board());
                game.make_move(engine_move)?;
                repo.save(&game)?;
                println!("Engine played: {}", san);
                println!("Turn: {:?}", game.board().side_to_move());
                if let Some(reason) = game.end_reason() {
                    println!("{}", reason);
                }

                // Auto-show board after engine's move
                if config.auto_show {
                    let board_theme = if config.board_theme == "lichess" { None } else { Some(config.board_theme.clone()) };
                    let _ = show_board(false, false, config.flip_perspective, config.show_coordinates, &repo, &game_id, &ImageRenderer::new(), theme_loader.load("lichess")?, board_theme);
                }
            }

            config.current_game_id = Some(game_id.as_str().to_string());
            config_manager.save(&config)?;
        }
        Cli::Show { blind, flip, turn } => {
            if turn {
                config.flip_perspective = !config.flip_perspective;
                config_manager.save(&config)?;
                println!("Default perspective flip {}", if config.flip_perspective { "enabled" } else { "disabled" });
            }
            let game_id = find_current_game(&repo, &config)?;
            let board_theme = if config.board_theme == "lichess" { None } else { Some(config.board_theme.clone()) };
            show_board(blind, flip, config.flip_perspective, config.show_coordinates, &repo, &game_id, &ImageRenderer::new(), theme_loader.load("lichess")?, board_theme)?
        }
        Cli::List { status } => list_games(status, &repo)?,
        Cli::Analyze { depth, time, infinite, lines, engine } => {
            let lines = lines.unwrap_or(1);
            let go_mode = if infinite {
                GoMode::Infinite
            } else if let Some(ms) = time {
                GoMode::Movetime(ms)
            } else {
                GoMode::Depth(depth.unwrap_or(20) as u16)
            };
            let game_id = find_current_game(&repo, &config)?;
            let engine_path = resolve_engine_path(engine.as_deref(), &config)?;
            let engine_impl = UciEngineImpl::new(&engine_path).await?;
            execute_analyze(go_mode, lines, &repo, &game_id, &engine_impl).await?;
        }
        Cli::Moves => {
            let game_id = find_current_game(&repo, &config)?;
            execute_moves(&repo, &game_id)?;
        }
        Cli::Undo { steps } => {
            let game_id = find_current_game(&repo, &config)?;
            execute_undo(&mut repo, &game_id, steps)?;
        }
        Cli::Save { path, white, black, event } => {
            let game_id = find_current_game(&repo, &config)?;
            execute_save(&repo, &game_id, std::path::Path::new(&path), white.as_deref(), black.as_deref(), event.as_deref())?;
        }
        Cli::Load { path, mode, color } => {
            let game_mode = mode.as_deref().map(parse_game_mode).transpose()?;
            let player_color = color.as_deref().map(parse_color).transpose()?;
            execute_load(&mut repo, &mut config, std::path::Path::new(&path), game_mode, player_color)?;
            config_manager.save(&config)?;
        }
        Cli::Setup { fen, mode, color } => {
            let game_mode = parse_game_mode(mode.as_deref().unwrap_or("pvp"))?;
            let player_color = parse_color(color.as_deref().unwrap_or("white"))?;
            execute_setup(&mut repo, &mut config, &fen, game_mode, player_color)?;
            config_manager.save(&config)?;
        }
        Cli::Resume { id } => resume_game(id, &repo, &mut config, &config_manager)?,
        Cli::Settings => execute_settings(&config_manager, &mut config)?,
    }

    Ok(())
}
