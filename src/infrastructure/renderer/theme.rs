use serde::Deserialize;

/// Board color configuration
#[derive(Debug, Deserialize, Clone)]
pub struct BoardColors {
    pub light_square: String,
    pub dark_square: String,
    pub border_color: String,
}

/// Highlight color configuration
#[derive(Debug, Deserialize, Clone)]
pub struct HighlightColors {
    pub last_move: String,
    pub check: String,
    pub selected: String,
}

/// Piece image configuration
#[derive(Debug, Deserialize, Clone)]
pub struct PieceConfig {
    pub style: String,
    pub font_size: u32,
}

/// PieceImages - holds piece image information
#[derive(Debug, Clone)]
pub struct PieceImages {
    pub style: String,
    pub font_size: u32,
}

impl PieceImages {
    pub fn new(style: String, font_size: u32) -> Self {
        Self { style, font_size }
    }
}

/// Annotation options
#[derive(Debug, Deserialize, Clone)]
pub struct AnnotationOptions {
    pub arrow_color: String,
    pub coordinates: bool,
    pub coordinate_color: String,
}

/// Info bar configuration
#[derive(Debug, Deserialize, Clone, Default)]
pub struct InfoBarConfig {
    pub show_fen: bool,
    pub show_last_move: bool,
    pub show_game_status: bool,
}

/// Theme configuration parsed from TOML
#[derive(Debug, Deserialize)]
pub struct ThemeConfig {
    pub board: BoardColors,
    pub highlight: HighlightColors,
    pub pieces: PieceConfig,
    pub annotation: AnnotationOptions,
    #[serde(default)]
    pub info_bar: InfoBarConfig,
}

/// Theme trait for customizable board appearance
pub trait Theme: Send + Sync {
    fn name(&self) -> &str;
    fn board_colors(&self) -> BoardColors;
    fn highlight_colors(&self) -> HighlightColors;
    fn piece_images(&self) -> &PieceImages;
    fn annotation_options(&self) -> AnnotationOptions;
    fn info_bar(&self) -> InfoBarConfig;
}

/// Default theme implementation
#[derive(Debug)]
pub struct DefaultTheme {
    name: String,
    board_colors: BoardColors,
    highlight_colors: HighlightColors,
    piece_images: PieceImages,
    annotation_options: AnnotationOptions,
    info_bar: InfoBarConfig,
}

impl DefaultTheme {
    pub fn from_config(config: ThemeConfig) -> Self {
        Self {
            name: String::new(),
            board_colors: config.board,
            highlight_colors: config.highlight,
            piece_images: PieceImages::new(config.pieces.style, config.pieces.font_size),
            annotation_options: config.annotation,
            info_bar: config.info_bar,
        }
    }

    pub fn with_name(mut self, name: String) -> Self {
        self.name = name;
        self
    }
}

impl Theme for DefaultTheme {
    fn name(&self) -> &str {
        &self.name
    }

    fn board_colors(&self) -> BoardColors {
        self.board_colors.clone()
    }

    fn highlight_colors(&self) -> HighlightColors {
        self.highlight_colors.clone()
    }

    fn piece_images(&self) -> &PieceImages {
        &self.piece_images
    }

    fn annotation_options(&self) -> AnnotationOptions {
        self.annotation_options.clone()
    }

    fn info_bar(&self) -> InfoBarConfig {
        self.info_bar.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_board_colors_clone() {
        let colors = BoardColors {
            light_square: "#F0D9B5".to_string(),
            dark_square: "#B58863".to_string(),
            border_color: "#2D2D2D".to_string(),
        };
        let cloned = colors.clone();
        assert_eq!(cloned.light_square, "#F0D9B5");
    }

    #[test]
    fn test_piece_images_new() {
        let images = PieceImages::new("lichess".to_string(), 48);
        assert_eq!(images.style, "lichess");
        assert_eq!(images.font_size, 48);
    }
}
