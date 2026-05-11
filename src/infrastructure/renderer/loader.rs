use std::fs;
use std::path::PathBuf;

use anyhow::Context;

use super::theme::{DefaultTheme, Theme, ThemeConfig};

/// Loads themes from user and built-in directories
pub struct ThemeLoader {
    assets_dir: PathBuf,
    user_dir: PathBuf,
}

impl ThemeLoader {
    /// Creates a new ThemeLoader with default directories
    ///
    /// Assets are loaded from the `assets/themes` directory relative to the crate root.
    /// User themes are loaded from `~/.bchess/themes/`.
    pub fn new() -> Self {
        let assets_dir = PathBuf::from("assets/themes");
        let user_dir = std::env::var("HOME")
            .ok()
            .map(|h| PathBuf::from(h).join(".bchess/themes"))
            .unwrap_or_else(|| PathBuf::from(".bchess/themes"));
        Self {
            assets_dir,
            user_dir,
        }
    }

    /// Creates a new ThemeLoader with the given assets and user directories
    pub fn with_dirs(assets_dir: PathBuf, user_dir: PathBuf) -> Self {
        Self {
            assets_dir,
            user_dir,
        }
    }

    /// Loads a theme by name
    ///
    /// Search order:
    /// 1. User directory: ~/.bchess/themes/
    /// 2. Built-in assets: assets/themes/
    /// 3. Default "lichess" theme
    pub fn load(&self, name: &str) -> anyhow::Result<Box<dyn Theme>> {
        // Try user directory first
        let user_theme_path = self.user_dir.join(format!("{}.toml", name));
        if user_theme_path.exists() {
            return self.load_from_file(&user_theme_path, name);
        }

        // Try assets directory
        let asset_theme_path = self.assets_dir.join(format!("{}.toml", name));
        if asset_theme_path.exists() {
            return self.load_from_file(&asset_theme_path, name);
        }

        // Fall back to default lichess theme
        let default_path = self.assets_dir.join("lichess.toml");
        if default_path.exists() {
            return self.load_from_file(&default_path, "lichess");
        }

        anyhow::bail!("Theme '{}' not found", name)
    }

    fn load_from_file(&self, path: &PathBuf, name: &str) -> anyhow::Result<Box<dyn Theme>> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read theme file: {}", path.display()))?;

        let config: ThemeConfig = toml::from_str(&content)
            .with_context(|| format!("Failed to parse theme: {}", path.display()))?;

        Ok(Box::new(DefaultTheme::from_config(config).with_name(name.to_string())))
    }

    /// Lists all available themes
    pub fn list_themes(&self) -> anyhow::Result<Vec<String>> {
        let mut themes = Vec::new();

        // List themes from user directory
        if let Ok(entries) = fs::read_dir(&self.user_dir) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.ends_with(".toml") {
                        let theme_name = name.trim_end_matches(".toml").to_string();
                        themes.push(theme_name);
                    }
                }
            }
        }

        // List themes from assets directory
        if let Ok(entries) = fs::read_dir(&self.assets_dir) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.ends_with(".toml") {
                        let theme_name = name.trim_end_matches(".toml").to_string();
                        if !themes.contains(&theme_name) {
                            themes.push(theme_name);
                        }
                    }
                }
            }
        }

        Ok(themes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    fn create_test_config() -> String {
        "\
[board]\n\
light_square = \"#F0D9B5\"\n\
dark_square = \"#B58863\"\n\
border_color = \"#2D2D2D\"\n\
\n\
[highlight]\n\
last_move = \"#7B61FF40\"\n\
check = \"#FF000060\"\n\
selected = \"#177DDC40\"\n\
\n\
[pieces]\n\
style = \"lichess\"\n\
font_size = 48\n\
\n\
[annotation]\n\
arrow_color = \"#15781B\"\n\
coordinates = true\n\
coordinate_color = \"#2D2D2D\"\n\
\n\
[info_bar]\n\
show_fen = true\n\
show_last_move = true\n\
show_game_status = true\n\
"
        .to_string()
    }

    #[test]
    fn test_load_theme_from_assets() {
        let temp_dir = TempDir::new().unwrap();
        let assets_dir = temp_dir.path().join("themes");
        fs::create_dir_all(&assets_dir).unwrap();

        let theme_path = assets_dir.join("test.toml");
        let mut file = fs::File::create(&theme_path).unwrap();
        file.write_all(create_test_config().as_bytes()).unwrap();

        let loader = ThemeLoader::with_dirs(assets_dir, PathBuf::from("/nonexistent"));

        let theme = loader.load("test").unwrap();
        assert_eq!(theme.name(), "test");
        assert_eq!(theme.board_colors().light_square, "#F0D9B5");
    }

    #[test]
    fn test_list_themes() {
        let temp_dir = TempDir::new().unwrap();
        let assets_dir = temp_dir.path().join("themes");
        fs::create_dir_all(&assets_dir).unwrap();

        fs::File::create(assets_dir.join("theme1.toml")).unwrap();
        fs::File::create(assets_dir.join("theme2.toml")).unwrap();

        let loader = ThemeLoader::with_dirs(assets_dir, PathBuf::from("/nonexistent"));

        let themes = loader.list_themes().unwrap();
        assert!(themes.contains(&"theme1".to_string()));
        assert!(themes.contains(&"theme2".to_string()));
    }
}
