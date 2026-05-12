use std::fs;
use std::path::PathBuf;

use anyhow::Context;

use crate::infrastructure::embedded_assets;
use super::theme::{DefaultTheme, Theme, ThemeConfig};

/// Loads themes from embedded data or user directory
pub struct ThemeLoader {
    user_dir: PathBuf,
}

impl ThemeLoader {
    /// Creates a new ThemeLoader
    pub fn new() -> Self {
        let user_dir = std::env::var("HOME")
            .ok()
            .map(|h| PathBuf::from(h).join(".bchess/themes"))
            .unwrap_or_else(|| PathBuf::from(".bchess/themes"));
        Self { user_dir }
    }

    /// Creates a new ThemeLoader with the given user directory
    pub fn with_dirs(_assets_dir: PathBuf, user_dir: PathBuf) -> Self {
        Self { user_dir }
    }

    /// Loads a theme by name
    ///
    /// Search order:
    /// 1. User directory: ~/.bchess/themes/
    /// 2. Embedded themes
    pub fn load(&self, name: &str) -> anyhow::Result<Box<dyn Theme>> {
        // Try user directory first
        let user_theme_path = self.user_dir.join(format!("{}.toml", name));
        if user_theme_path.exists() {
            return self.load_from_file(&user_theme_path, name);
        }

        // Load from embedded themes
        if name == "lichess" {
            return self.load_embedded("lichess");
        }

        anyhow::bail!("Theme '{}' not found", name)
    }

    fn load_embedded(&self, name: &str) -> anyhow::Result<Box<dyn Theme>> {
        let content = embedded_assets::themes::LICHESS_THEME;
        let config: ThemeConfig = toml::from_str(content)
            .context("Failed to parse embedded lichess theme")?;
        Ok(Box::new(DefaultTheme::from_config(config).with_name(name.to_string())))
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
        let mut themes = vec!["lichess".to_string()];

        // List themes from user directory
        if let Ok(entries) = fs::read_dir(&self.user_dir) {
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
    fn test_load_embedded_lichess_theme() {
        let loader = ThemeLoader::new();
        let theme = loader.load("lichess").unwrap();
        assert_eq!(theme.name(), "lichess");
        assert_eq!(theme.board_colors().light_square, "#F0D9B5");
    }

    #[test]
    fn test_load_user_theme() {
        let temp_dir = TempDir::new().unwrap();
        let user_dir = temp_dir.path().to_path_buf();

        let theme_path = user_dir.join("test.toml");
        let mut file = fs::File::create(&theme_path).unwrap();
        file.write_all(create_test_config().as_bytes()).unwrap();

        let loader = ThemeLoader::with_dirs(PathBuf::new(), user_dir);

        let theme = loader.load("test").unwrap();
        assert_eq!(theme.name(), "test");
        assert_eq!(theme.board_colors().light_square, "#F0D9B5");
    }

    #[test]
    fn test_list_themes() {
        let temp_dir = TempDir::new().unwrap();
        let user_dir = temp_dir.path().to_path_buf();

        fs::File::create(user_dir.join("theme1.toml")).unwrap();
        fs::File::create(user_dir.join("theme2.toml")).unwrap();

        let loader = ThemeLoader::with_dirs(PathBuf::new(), user_dir);

        let themes = loader.list_themes().unwrap();
        assert!(themes.contains(&"lichess".to_string()));
        assert!(themes.contains(&"theme1".to_string()));
        assert!(themes.contains(&"theme2".to_string()));
    }
}
