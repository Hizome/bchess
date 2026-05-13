use inquire::{Select, Text, Confirm};

use crate::infrastructure::config::{ConfigManager, Config};
use crate::infrastructure::embedded_assets::boards;
use crate::infrastructure::embedded_assets::pieces;

pub fn execute(config_manager: &ConfigManager, config: &mut Config) -> anyhow::Result<()> {
    loop {
        println!("\n当前配置:");
        println!("  1. 棋盘主题: {}", config.board_theme);
        println!("  2. 棋子风格: {}", config.piece_style);
        println!("  3. 坐标显示: {}", if config.show_coordinates { "on" } else { "off" });
        println!("  4. 默认引擎: {}", config.default_engine.as_deref().unwrap_or("未设置"));
        println!("  5. 默认深度: {}", config.default_depth);
        println!("  6. 保存并退出");
        println!("  7. 放弃修改");

        let items = vec![
            "1. 棋盘主题",
            "2. 棋子风格",
            "3. 坐标显示",
            "4. 默认引擎",
            "5. 默认深度",
            "6. 保存并退出",
            "7. 放弃修改",
        ];

        let selection = Select::new("选择要修改的项目:", items)
            .with_starting_cursor(0)
            .prompt()?;

        match selection {
            "1. 棋盘主题" => set_board_theme(config)?,
            "2. 棋子风格" => set_piece_style(config)?,
            "3. 坐标显示" => set_coordinates(config)?,
            "4. 默认引擎" => set_engine(config)?,
            "5. 默认深度" => set_depth(config)?,
            "6. 保存并退出" => {
                config_manager.save(config)?;
                println!("配置已保存到 {}", config_manager.config_dir().join("config.json").display());
                break;
            }
            "7. 放弃修改" => {
                println!("已放弃修改。");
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

    let selection = Select::new("选择棋盘主题:", items)
        .with_starting_cursor(default_idx)
        .prompt()?;

    config.board_theme = selection.to_string();
    println!("棋盘主题已设置为: {}", config.board_theme);
    Ok(())
}

fn set_piece_style(config: &mut Config) -> anyhow::Result<()> {
    let all_styles = pieces::get_all_piece_styles();
    let items: Vec<&str> = all_styles.iter().map(|s| s.name).collect();
    let default_idx = all_styles.iter()
        .position(|s| s.name == config.piece_style)
        .unwrap_or(0);

    let selection = Select::new("选择棋子风格:", items)
        .with_starting_cursor(default_idx)
        .prompt()?;

    config.piece_style = selection.to_string();
    println!("棋子风格已设置为: {}", config.piece_style);
    Ok(())
}

fn set_coordinates(config: &mut Config) -> anyhow::Result<()> {
    let items = vec!["on", "off"];
    let default_idx = if config.show_coordinates { 0 } else { 1 };

    let selection = Select::new("显示棋盘坐标:", items)
        .with_starting_cursor(default_idx)
        .prompt()?;

    config.show_coordinates = selection == "on";
    println!("坐标显示已设置为: {}", selection);
    Ok(())
}

fn set_engine(config: &mut Config) -> anyhow::Result<()> {
    let current = config.default_engine.clone().unwrap_or_default();
    let input = Text::new("输入引擎路径 (留空清除):").with_default(&current).prompt()?;

    if input.trim().is_empty() {
        config.default_engine = None;
        println!("默认引擎已清除。");
    } else {
        let p = std::path::Path::new(&input);
        if !p.exists() {
            println!("警告: 路径不存在: {}", input);
        }
        config.default_engine = Some(input);
        println!("默认引擎已设置为: {}", config.default_engine.as_deref().unwrap_or(""));
    }
    Ok(())
}

fn set_depth(config: &mut Config) -> anyhow::Result<()> {
    let input = Text::new("输入默认分析深度:")
        .with_default(&config.default_depth.to_string())
        .prompt()?;

    match input.parse::<u8>() {
        Ok(depth) => {
            config.default_depth = depth;
            println!("默认深度已设置为: {}", depth);
        }
        Err(_) => {
            println!("输入无效，深度未修改。");
        }
    }
    Ok(())
}
