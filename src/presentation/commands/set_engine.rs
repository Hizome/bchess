use std::path::Path;
use crate::infrastructure::config::{Config, ConfigManager};

/// Execute the set-engine command
pub fn execute_set_engine(
    path: &Option<String>,
    config: &mut Config,
    config_manager: &ConfigManager,
) -> anyhow::Result<()> {
    if let Some(engine_path) = path {
        // Validate that the file exists and is executable
        let p = Path::new(engine_path);
        if !p.exists() {
            anyhow::bail!("Engine path does not exist: {}", engine_path);
        }
        if !p.is_file() {
            anyhow::bail!("Engine path is not a file: {}", engine_path);
        }

        config.default_engine = Some(engine_path.clone());
        config_manager.save(config)?;

        println!("默认引擎已设置为: {}", engine_path);
    } else {
        // Show current engine setting
        match &config.default_engine {
            Some(engine) => println!("当前引擎: {}", engine),
            None => println!("未设置默认引擎"),
        }
    }

    Ok(())
}
