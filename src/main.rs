mod application;
mod domain;
mod infrastructure;
mod presentation;

use std::path::PathBuf;
use clap::Parser;
use presentation::cli::Cli;
use presentation::commands::{execute_new_game, execute_move, execute_show, execute_list};
use infrastructure::storage::SqliteRepository;
use infrastructure::renderer::{TextRenderer, ThemeLoader, BoardRenderer};
use application::repository::GameRepository;

/// Get the database path, creating directories if needed
fn get_db_path() -> PathBuf {
    let data_dir = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from(".bchess"))
        .join("bchess");

    // Create directory if it doesn't exist
    if !data_dir.exists() {
        let _ = std::fs::create_dir_all(&data_dir);
    }

    data_dir.join("games.db")
}

/// Wrapper for new_game command
fn new_game<R: GameRepository>(
    mode: Option<String>,
    repo: R,
) -> anyhow::Result<()> {
    let _game = execute_new_game(&mode, repo)?;
    Ok(())
}

/// Find the active (ongoing) game from the repository
fn find_active_game<R: GameRepository>(repo: &R) -> anyhow::Result<crate::domain::game::GameId> {
    use crate::domain::game::GameStatus;

    let games = repo.find_all()?;
    let active_game = games
        .into_iter()
        .find(|g| g.status() == GameStatus::Ongoing)
        .ok_or_else(|| anyhow::anyhow!("No active game found. Use 'new' to create a game first."))?;
    Ok(active_game.id().clone())
}

/// Wrapper for move_piece command
fn move_piece<R: GameRepository>(
    mv: Option<String>,
    repo: R,
    game_id: &crate::domain::game::GameId,
) -> anyhow::Result<()> {
    execute_move(&mv, repo, game_id)?;
    Ok(())
}

/// Wrapper for show_board command
fn show_board<R: GameRepository>(
    blind: bool,
    repo: &R,
    game_id: &crate::domain::game::GameId,
    renderer: &dyn BoardRenderer,
    theme: Box<dyn infrastructure::renderer::Theme>,
) -> anyhow::Result<()> {
    execute_show(blind, repo, game_id, renderer, theme.as_ref())?;
    Ok(())
}

/// Wrapper for list_games command
fn list_games<R: GameRepository>(
    status: Option<String>,
    repo: &R,
) -> anyhow::Result<()> {
    execute_list(&status, repo)?;
    Ok(())
}

/// Placeholder for analyze_board command
fn analyze_board<R: GameRepository>(
    _depth: Option<u32>,
    _repo: &R,
    _engine_path: Option<&str>,
) -> anyhow::Result<()> {
    anyhow::bail!("Analyze command not yet implemented. Please set an engine path first using 'set-engine'.")
}

/// Placeholder for resume_game command
fn resume_game<R: GameRepository>(
    _id: Option<String>,
    _repo: &R,
) -> anyhow::Result<()> {
    anyhow::bail!("Resume command not yet implemented.")
}

/// Placeholder for set_engine command
fn set_engine<R: GameRepository>(
    _path: Option<String>,
    _repo: &R,
) -> anyhow::Result<()> {
    anyhow::bail!("Set engine command not yet implemented.")
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();
    let repo = SqliteRepository::new(get_db_path())?;
    let theme_loader = ThemeLoader::new();
    let renderer = TextRenderer::new();

    match cli {
        Cli::New { mode } => new_game(mode, repo)?,
        Cli::Move { mv } => {
            let game_id = find_active_game(&repo)?;
            move_piece(mv, repo, &game_id)?
        }
        Cli::Show { blind } => {
            let game_id = find_active_game(&repo)?;
            show_board(blind, &repo, &game_id, &renderer, theme_loader.load("lichess")?)?
        }
        Cli::List { status } => list_games(status, &repo)?,
        Cli::Analyze { depth } => analyze_board(depth, &repo, None)?,
        Cli::Resume { id } => resume_game(id, &repo)?,
        Cli::SetEngine { path } => set_engine(path, &repo)?,
    }

    Ok(())
}
