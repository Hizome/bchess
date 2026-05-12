use inquire::Select;

use crate::infrastructure::config::{ConfigManager, Config};
use crate::infrastructure::embedded_assets::boards;

pub fn execute(config_manager: &ConfigManager, config: &mut Config) -> anyhow::Result<()> {
    let all_boards = boards::get_all_boards();

    let items: Vec<&str> = all_boards.iter().map(|b| b.name).collect();

    let default_idx = all_boards.iter()
        .position(|b| b.name == config.board_theme)
        .unwrap_or(0);

    let selection = Select::new("Select board theme:", items)
        .with_starting_cursor(default_idx)
        .prompt()?;

    config.board_theme = selection.to_string();
    config_manager.save(config)?;

    println!("Board theme set to: {}", config.board_theme);
    Ok(())
}
