use crate::application::repository::GameRepository;
use crate::domain::game::GameStatus;
use crate::presentation::cli::ListCmd;

/// Execute the list command to show saved games
pub fn execute_list<R: GameRepository>(matches: &ListCmd, repo: &R) -> anyhow::Result<()> {
    let games = repo.find_all()?;

    let status_filter = matches.status.as_ref();

    let filtered_games: Vec<_> = if let Some(status) = status_filter {
        let status = status.to_lowercase();
        games
            .into_iter()
            .filter(|g| {
                let status_str = match g.status() {
                    GameStatus::Ongoing => "ongoing",
                    GameStatus::WhiteWin => "whitewin",
                    GameStatus::BlackWin => "blackwin",
                    GameStatus::Draw => "draw",
                };
                status_str.to_lowercase().contains(&status)
            })
            .collect()
    } else {
        games
    };

    if filtered_games.is_empty() {
        println!("No saved games found.");
        return Ok(());
    }

    println!("Saved games:\n");
    println!("{:<12} {:<8} {:<12} {:<10}", "Game ID", "Mode", "Status", "Player");
    println!("{}", "-".repeat(45));

    for game in filtered_games {
        let status_str = match game.status() {
            GameStatus::Ongoing => "Ongoing",
            GameStatus::WhiteWin => "White Win",
            GameStatus::BlackWin => "Black Win",
            GameStatus::Draw => "Draw",
        };

        let mode_str = match game.mode() {
            crate::domain::game::GameMode::Pvp => "PvP",
            crate::domain::game::GameMode::Pve => "PvE",
            crate::domain::game::GameMode::Eve => "EvE",
        };

        let color_str = match game.player_color() {
            crate::domain::piece::Color::White => "White",
            crate::domain::piece::Color::Black => "Black",
        };

        println!(
            "{:<12} {:<8} {:<12} {:<10}",
            game.id().as_str(),
            mode_str,
            status_str,
            color_str
        );
    }

    Ok(())
}