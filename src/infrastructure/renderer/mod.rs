pub mod image;
pub mod loader;
pub mod theme;
pub mod text;

pub use image::{ImageRenderer, RenderOptions, RenderOutput};
pub use theme::{Theme, ThemeConfig, ThemeConfig as ThemeConfigType};
pub use loader::ThemeLoader;
pub use text::TextRenderer;

use crate::domain::Board;

/// Trait for rendering a chess board
pub trait BoardRenderer {
    /// Renders a chess board to output
    fn render(&self, board: &Board, theme: &dyn Theme, options: &RenderOptions) -> anyhow::Result<RenderOutput>;
}
