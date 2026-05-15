use inquire::Select;

use crate::infrastructure::config::{ConfigManager, Config};
use crate::infrastructure::embedded_assets::boards;
use crate::infrastructure::embedded_assets::pieces;

pub fn execute(config_manager: &ConfigManager, config: &mut Config) -> anyhow::Result<()> {
    let config_path = config_manager.config_dir().join("config.json");
    loop {
        println!("\nCurrent Settings:");
        println!("  Config file: {}", config_path.display());
        println!("  1. Board theme: {}", config.board_theme);
        println!("  2. Piece style: {}", config.piece_style);
        println!("  3. Coordinates: {}", if config.show_coordinates { "on" } else { "off" });
        println!("  4. Auto-show board: {}", if config.auto_show { "on" } else { "off" });
        println!("  5. Default engine: {}", config.default_engine.as_deref().unwrap_or("not set"));
        println!("  6. Default depth: {}", config.default_depth);
        println!("  7. Save and exit");
        println!("  8. Discard changes");

        let items = vec![
            "1. Board theme",
            "2. Piece style",
            "3. Coordinates",
            "4. Auto-show board",
            "5. Default engine",
            "6. Default depth",
            "7. Save and exit",
            "8. Discard changes",
        ];

        let selection = Select::new("Select an option:", items)
            .with_starting_cursor(0)
            .prompt()?;

        match selection {
            "1. Board theme" => set_board_theme(config)?,
            "2. Piece style" => set_piece_style(config)?,
            "3. Coordinates" => set_coordinates(config)?,
            "4. Auto-show board" => set_auto_show(config)?,
            "5. Default engine" => set_engine(config)?,
            "6. Default depth" => set_depth(config)?,
            "7. Save and exit" => {
                config_manager.save(config)?;
                println!("Settings saved to {}", config_manager.config_dir().join("config.json").display());
                break;
            }
            "8. Discard changes" => {
                println!("Changes discarded.");
                break;
            }
            _ => {}
        }
    }

    Ok(())
}

fn set_board_theme(config: &mut Config) -> anyhow::Result<()> {
    let all_boards = boards::get_all_boards();
    let items: Vec<&str> = all_boards.iter().map(|b| b.name).collect();
    let default_idx = all_boards.iter()
        .position(|b| b.name == config.board_theme)
        .unwrap_or(0);

    let selection = Select::new("Select board theme:", items)
        .with_starting_cursor(default_idx)
        .prompt()?;

    config.board_theme = selection.to_string();
    println!("Board theme set to: {}", config.board_theme);
    Ok(())
}

fn set_piece_style(config: &mut Config) -> anyhow::Result<()> {
    let all_styles = pieces::get_all_piece_styles();
    let items: Vec<&str> = all_styles.iter().map(|s| s.name).collect();
    let default_idx = all_styles.iter()
        .position(|s| s.name == config.piece_style)
        .unwrap_or(0);

    let selection = Select::new("Select piece style:", items)
        .with_starting_cursor(default_idx)
        .prompt()?;

    config.piece_style = selection.to_string();
    println!("Piece style set to: {}", config.piece_style);
    Ok(())
}

fn set_coordinates(config: &mut Config) -> anyhow::Result<()> {
    let items = vec!["on", "off"];
    let default_idx = if config.show_coordinates { 0 } else { 1 };

    let selection = Select::new("Show board coordinates:", items)
        .with_starting_cursor(default_idx)
        .prompt()?;

    config.show_coordinates = selection == "on";
    println!("Coordinates set to: {}", selection);
    Ok(())
}

fn set_auto_show(config: &mut Config) -> anyhow::Result<()> {
    let items = vec!["on", "off"];
    let default_idx = if config.auto_show { 0 } else { 1 };

    let selection = Select::new("Auto-show board after each move:", items)
        .with_starting_cursor(default_idx)
        .prompt()?;

    config.auto_show = selection == "on";
    println!("Auto-show board set to: {}", selection);
    Ok(())
}

fn set_engine(config: &mut Config) -> anyhow::Result<()> {
    let current = config.default_engine.clone().unwrap_or_default();
    println!("Tip: You can also edit the 'default_engine' field directly in ~/.bchess/config.json");
    let input = inquire::Text::new("Engine path (leave empty to clear):")
        .with_default(&current)
        .prompt()?;

    if input.trim().is_empty() {
        config.default_engine = None;
        println!("Default engine cleared.");
    } else {
        let p = std::path::Path::new(&input);
        if !p.exists() {
            println!("Warning: path does not exist: {}", input);
        }
        config.default_engine = Some(input);
        println!("Default engine set to: {}", config.default_engine.as_deref().unwrap_or(""));
    }
    Ok(())
}

fn set_depth(config: &mut Config) -> anyhow::Result<()> {
    let input = inquire::Text::new("Default analysis depth:")
        .with_default(&config.default_depth.to_string())
        .prompt()?;

    match input.parse::<u8>() {
        Ok(depth) => {
            config.default_depth = depth;
            println!("Default depth set to: {}", depth);
        }
        Err(_) => {
            println!("Invalid input, depth not changed.");
        }
    }
    Ok(())
}
