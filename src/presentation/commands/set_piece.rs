use inquire::Select;

use crate::infrastructure::config::{ConfigManager, Config};
use crate::infrastructure::embedded_assets::pieces;

pub fn execute(config_manager: &ConfigManager, config: &mut Config) -> anyhow::Result<()> {
    let all_styles = pieces::get_all_piece_styles();

    let items: Vec<&str> = all_styles.iter().map(|s| s.name).collect();

    let default_idx = all_styles.iter()
        .position(|s| s.name == config.piece_style)
        .unwrap_or(0);

    let selection = Select::new("Select piece style:", items)
        .with_starting_cursor(default_idx)
        .prompt()?;

    config.piece_style = selection.to_string();
    config_manager.save(config)?;

    println!("Piece style set to: {}", config.piece_style);
    Ok(())
}
