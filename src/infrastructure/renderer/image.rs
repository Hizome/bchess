use std::path::PathBuf;

use anyhow::Context;
use image::{ImageBuffer, Rgb, RgbImage};

use crate::domain::{Board, Color, Piece, PieceType, Square};
use crate::infrastructure::renderer::theme::Theme;

/// Options for rendering a chess board image
#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub size: u32,
    pub show_coordinates: bool,
    pub flip_board: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            size: 512,
            show_coordinates: true,
            flip_board: false,
        }
    }
}

/// Output from the renderer
pub enum RenderOutput {
    Image(RgbImage),
    Text(String),
}

/// Image renderer that generates PNG chess board images
pub struct ImageRenderer {
    size: u32,
}

impl ImageRenderer {
    /// Creates a new ImageRenderer with default size of 512
    pub fn new() -> Self {
        Self { size: 512 }
    }

    /// Renders a chess board to a PNG image
    pub fn render(
        &self,
        board: &Board,
        theme: &dyn Theme,
        _options: &RenderOptions,
    ) -> anyhow::Result<RenderOutput> {
        if self.size < 64 {
            anyhow::bail!("Image size must be at least 64 pixels, got {}", self.size);
        }

        let board_colors = theme.board_colors();
        let square_size = self.size / 8;

        // Create RGB image buffer (with extra space for coordinates if shown)
        let coord_space: u32 = if _options.show_coordinates { 30 } else { 0 };
        let img_size = self.size + coord_space;
        let mut img: RgbImage = ImageBuffer::from_pixel(img_size, img_size, Rgb([255, 255, 255]));

        // Draw board squares
        for rank in 0..8 {
            for file in 0..8 {
                let is_light = (rank + file) % 2 == 0;
                let color = if is_light {
                    parse_hex_color(&board_colors.light_square)?
                } else {
                    parse_hex_color(&board_colors.dark_square)?
                };

                let x = coord_space + (file as u32) * square_size;
                let y = coord_space + ((7u32 - rank as u32)) * square_size;

                draw_square(&mut img, x, y, square_size, color);
            }
        }

        // Draw pieces
        for rank in 0..8 {
            for file in 0..8 {
                let sq = Square::new(
                    crate::domain::File::from_index(file),
                    crate::domain::Rank::from_index(rank),
                );
                if let Some(piece) = board.piece_at(sq) {
                    let x = coord_space + (file as u32) * square_size;
                    let y = coord_space + ((7u32 - rank as u32)) * square_size;
                    draw_piece(&mut img, x, y, square_size, piece, theme)?;
                }
            }
        }

        // Draw coordinates if enabled
        if _options.show_coordinates {
            draw_coordinates(&mut img, &theme.annotation_options().coordinate_color, coord_space, square_size);
        }

        Ok(RenderOutput::Image(img))
    }
}

impl Default for ImageRenderer {
    fn default() -> Self {
        Self::new()
    }
}

/// Parse a hex color string like "#F0D9B5" to RGB values
fn parse_hex_color(hex: &str) -> anyhow::Result<Rgb<u8>> {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        anyhow::bail!("Invalid hex color '{}': must be 6 characters", hex);
    }
    let r = u8::from_str_radix(&hex[0..2], 16)
        .with_context(|| format!("Invalid red component in hex color: {}", &hex[0..2]))?;
    let g = u8::from_str_radix(&hex[2..4], 16)
        .with_context(|| format!("Invalid green component in hex color: {}", &hex[2..4]))?;
    let b = u8::from_str_radix(&hex[4..6], 16)
        .with_context(|| format!("Invalid blue component in hex color: {}", &hex[4..6]))?;
    Ok(Rgb([r, g, b]))
}

/// Draw a single chess square
fn draw_square(img: &mut RgbImage, x: u32, y: u32, size: u32, color: Rgb<u8>) {
    for dy in 0..size {
        for dx in 0..size {
            img.put_pixel(x + dx, y + dy, color);
        }
    }
}

/// Draw a piece on the board
fn draw_piece(
    img: &mut RgbImage,
    x: u32,
    y: u32,
    size: u32,
    piece: Piece,
    theme: &dyn Theme,
) -> anyhow::Result<()> {
    // Get piece style from theme
    let piece_style = theme.piece_images().style.clone();

    // Try to load PNG piece image
    let piece_name = piece_to_filename(&piece);
    let base_path = std::env::var("BCHESS_ASSETS_DIR")
        .unwrap_or_else(|_| "assets".to_string());
    let piece_path = PathBuf::from(base_path)
        .join("pieces")
        .join(&piece_style)
        .join(format!("{}.png", piece_name));

    if piece_path.exists() {
        // Load and draw the PNG piece image
        let piece_img = image::open(&piece_path)?;
        let piece_img = piece_img.resize_exact(size, size, image::imageops::FilterType::Lanczos3);
        let rgba = piece_img.to_rgba8();

        // Composite piece onto board (accounting for alpha)
        for dy in 0..size {
            for dx in 0..size {
                let pixel = rgba.get_pixel(dx, dy);
                let alpha = pixel[3] as f32 / 255.0;
                if alpha > 0.5 {
                    let bg_pixel = img.get_pixel(x + dx, y + dy);
                    let r = (pixel[0] as f32 * alpha + bg_pixel[0] as f32 * (1.0 - alpha)) as u8;
                    let g = (pixel[1] as f32 * alpha + bg_pixel[1] as f32 * (1.0 - alpha)) as u8;
                    let b = (pixel[2] as f32 * alpha + bg_pixel[2] as f32 * (1.0 - alpha)) as u8;
                    img.put_pixel(x + dx, y + dy, Rgb([r, g, b]));
                }
            }
        }
    } else {
        // Fall back to drawing Unicode chess symbols
        draw_piece_fallback(img, x, y, size, piece, &theme.annotation_options().coordinate_color);
    }

    Ok(())
}

/// Convert piece to filename (e.g., WhiteKing -> wk)
fn piece_to_filename(piece: &Piece) -> String {
    let color_char = match piece.who() {
        Color::White => "w",
        Color::Black => "b",
    };
    let piece_char = match piece.piece_type() {
        PieceType::King => "k",
        PieceType::Queen => "q",
        PieceType::Rook => "r",
        PieceType::Bishop => "b",
        PieceType::Knight => "n",
        PieceType::Pawn => "p",
    };
    format!("{}{}", color_char, piece_char)
}

/// Draw piece using Unicode symbol fallback
#[allow(dead_code)]
fn draw_piece_fallback(
    img: &mut RgbImage,
    x: u32,
    y: u32,
    size: u32,
    piece: Piece,
    color: &str,
) {
    let _symbol = match piece {
        Piece::WhiteKing => "♔",
        Piece::WhiteQueen => "♕",
        Piece::WhiteRook => "♖",
        Piece::WhiteBishop => "♗",
        Piece::WhiteKnight => "♘",
        Piece::WhitePawn => "♙",
        Piece::BlackKing => "♚",
        Piece::BlackQueen => "♛",
        Piece::BlackRook => "♜",
        Piece::BlackBishop => "♝",
        Piece::BlackKnight => "♞",
        Piece::BlackPawn => "♟",
    };

    // For simplicity, just draw a colored square as fallback
    // A proper implementation would use a font renderer
    let rgb = parse_hex_color(color).unwrap_or(Rgb([128, 128, 128]));
    let center_x = x + size / 4;
    let center_y = y + size / 4;
    let marker_size = size / 2;

    for dy in 0..marker_size {
        for dx in 0..marker_size {
            if dx == 0 || dy == 0 || dx == marker_size - 1 || dy == marker_size - 1 {
                img.put_pixel(center_x + dx, center_y + dy, rgb);
            }
        }
    }
}

/// Draw board coordinates (a-h, 1-8)
#[allow(dead_code)]
fn draw_coordinates(_img: &mut RgbImage, _color: &str, _coord_space: u32, _square_size: u32) {
    // Note: Full coordinate drawing would require font rendering
    // For now, we just leave the coordinate space blank (white)
    // A proper implementation would render text using a font crate
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::renderer::ThemeLoader;

    #[test]
    fn test_render_starting_position() {
        let theme = ThemeLoader::new().load("lichess").unwrap();
        let renderer = ImageRenderer::new();
        let output = renderer
            .render(
                &Board::starting(),
                theme.as_ref(),
                &RenderOptions::default(),
            )
            .unwrap();
        assert!(matches!(output, RenderOutput::Image(_)));
    }

    #[test]
    fn test_render_options_default() {
        let options = RenderOptions::default();
        assert_eq!(options.size, 512);
        assert!(options.show_coordinates);
    }

    #[test]
    fn test_piece_to_filename() {
        assert_eq!(piece_to_filename(&Piece::WhiteKing), "wk");
        assert_eq!(piece_to_filename(&Piece::BlackQueen), "bq");
        assert_eq!(piece_to_filename(&Piece::WhitePawn), "wp");
        assert_eq!(piece_to_filename(&Piece::BlackRook), "br");
    }
}
