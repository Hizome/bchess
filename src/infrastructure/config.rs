use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub default_engine: Option<String>,
    pub default_depth: u8,
    pub current_game_id: Option<String>,
    pub board_theme: String,
    pub piece_style: String,
    #[serde(default)]
    pub show_coordinates: bool,
    #[serde(default)]
    pub flip_perspective: bool,
    #[serde(default)]
    pub auto_show: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            default_engine: None,
            default_depth: 15,
            current_game_id: None,
            board_theme: "brown".to_string(),
            piece_style: "merida".to_string(),
            show_coordinates: false,
            flip_perspective: false,
            auto_show: false,
        }
    }
}

pub struct ConfigManager {
    config_dir: PathBuf,
}

impl ConfigManager {
    pub fn new() -> Self {
        let config_dir = dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".bchess");
        ConfigManager { config_dir }
    }

    pub fn load(&self) -> anyhow::Result<Config> {
        let config_path = self.config_dir.join("config.json");
        if !config_path.exists() {
            return Ok(Config::default());
        }
        let contents = std::fs::read_to_string(&config_path)?;
        let config: Config = serde_json::from_str(&contents)?;
        Ok(config)
    }

    pub fn save(&self, config: &Config) -> anyhow::Result<()> {
        if !self.config_dir.exists() {
            std::fs::create_dir_all(&self.config_dir)?;
        }
        let config_path = self.config_dir.join("config.json");
        let contents = serde_json::to_string_pretty(config)?;
        std::fs::write(&config_path, contents)?;
        Ok(())
    }

    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }
}
