use anyhow::Context;
use image::{ImageBuffer, Rgb, RgbImage};

use crate::domain::{Board, Color, Piece, PieceType, Square};
use crate::infrastructure::embedded_assets;
use crate::infrastructure::renderer::theme::Theme;

/// Options for rendering a chess board image
#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub size: u32,
    pub show_coordinates: bool,
    pub flip_board: bool,
    pub last_move: Option<(Square, Square)>,
    pub check_square: Option<Square>,
    pub info_text: Option<String>,
    pub board_theme: Option<String>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            size: 512,
            show_coordinates: true,
            flip_board: false,
            last_move: None,
            check_square: None,
            info_text: None,
            board_theme: None,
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
    pub fn new() -> Self {
        Self { size: 512 }
    }

    /// Renders a chess board to a PNG image
    pub fn render(
        &self,
        board: &Board,
        theme: &dyn Theme,
        options: &RenderOptions,
    ) -> anyhow::Result<RenderOutput> {
        if self.size < 64 {
            anyhow::bail!("Image size must be at least 64 pixels, got {}", self.size);
        }

        let board_colors = theme.board_colors();
        let highlights = theme.highlight_colors();
        let square_size = self.size / 8;
        let coord_space: u32 = if options.show_coordinates { 24 } else { 0 };
        let info_bar_height: u32 = if options.info_text.is_some() { 48 } else { 0 };
        let img_width = self.size + coord_space;
        let img_height = self.size + coord_space + info_bar_height;

        let mut img: RgbImage =
            ImageBuffer::from_pixel(img_width, img_height, Rgb([255, 255, 255]));

        // Draw board squares - either image or colored squares
        if let Some(ref board_name) = options.board_theme {
            // Load and draw board image
            if let Some(board_assets) = embedded_assets::boards::get_board(board_name) {
                let board_img = match board_assets.format {
                    embedded_assets::boards::BoardFormat::Jpeg => {
                        image::load_from_memory_with_format(board_assets.data, image::ImageFormat::Jpeg)?
                    }
                    embedded_assets::boards::BoardFormat::Png => {
                        image::load_from_memory_with_format(board_assets.data, image::ImageFormat::Png)?
                    }
                    embedded_assets::boards::BoardFormat::Svg => {
                        // Render SVG board to a DynamicImage
                        let opt = resvg::usvg::Options::default();
                        let tree = resvg::usvg::Tree::from_data(board_assets.data, &opt)
                            .map_err(|e| anyhow::anyhow!("Failed to parse board SVG: {}", e))?;
                        let mut pixmap = resvg::tiny_skia::Pixmap::new(self.size, self.size)
                            .ok_or_else(|| anyhow::anyhow!("Failed to create pixmap"))?;
                        resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
                        let raw = pixmap.take();
                        let rgb = image::ImageBuffer::from_raw(self.size, self.size, raw.to_vec())
                            .ok_or_else(|| anyhow::anyhow!("Failed to create image from SVG"))?;
                        image::DynamicImage::ImageRgb8(rgb)
                    }
                };
                // Resize to fit board area
                let resized = board_img.resize_exact(self.size, self.size, image::imageops::FilterType::Lanczos3).to_rgb8();
                // Draw board image with coordinate offset (left margin only)
                for y in 0..self.size {
                    for x in 0..self.size {
                        let px = coord_space + x;
                        let py = y;
                        if px < img.width() && py < img.height() {
                            img.put_pixel(px, py, *resized.get_pixel(x, y));
                        }
                    }
                }
            }
        } else {
            // Draw colored squares
            for rank in 0..8u32 {
                for file in 0..8u32 {
                    let (draw_rank, draw_file) = if options.flip_board {
                        (7 - rank, 7 - file)
                    } else {
                        (rank, file)
                    };
                    let is_light = (draw_rank + draw_file) % 2 == 0;
                    let color = if is_light {
                        parse_hex_color(&board_colors.light_square)?
                    } else {
                        parse_hex_color(&board_colors.dark_square)?
                    };

                    let x = coord_space + file * square_size;
                    let y = (7 - rank) * square_size;

                    draw_square(&mut img, x, y, square_size, square_size, color);
                }
            }
        }

        // Draw last-move highlight
        if let Some((from, to)) = options.last_move {
            let from_pos = square_to_pixel(from, square_size, coord_space, options.flip_board);
            let to_pos = square_to_pixel(to, square_size, coord_space, options.flip_board);
            draw_highlight(&mut img, from_pos.0, from_pos.1, square_size, &highlights.last_move)?;
            draw_highlight(&mut img, to_pos.0, to_pos.1, square_size, &highlights.last_move)?;
        }

        // Draw check highlight
        if let Some(sq) = options.check_square {
            let pos = square_to_pixel(sq, square_size, coord_space, options.flip_board);
            draw_highlight(&mut img, pos.0, pos.1, square_size, &highlights.check)?;
        }

        // Draw pieces
        for rank in 0..8u32 {
            for file in 0..8u32 {
                let (draw_rank, draw_file) = if options.flip_board {
                    (7 - rank, 7 - file)
                } else {
                    (rank, file)
                };
                let sq = Square::new(
                    crate::domain::File::from_index(draw_file as usize),
                    crate::domain::Rank::from_index(draw_rank as usize),
                );
                if let Some(piece) = board.piece_at(sq) {
                    let x = coord_space + file * square_size;
                    let y = (7 - rank) * square_size;
                    draw_piece(&mut img, x, y, square_size, piece, theme)?;
                }
            }
        }

        // Draw coordinates
        if options.show_coordinates {
            draw_coordinates(
                &mut img,
                &theme.annotation_options().coordinate_color,
                coord_space,
                square_size,
                options.flip_board,
            );
        }

        // Draw info bar
        if let Some(ref text) = options.info_text {
            let bar_y = self.size;
            let bg_color = parse_hex_color(&board_colors.dark_square)?;
            draw_square(&mut img, 0, bar_y, img_width, info_bar_height, bg_color);
            draw_text_bitmap(&mut img, text, 8, bar_y + 16, Rgb([240, 217, 181]));
        }

        Ok(RenderOutput::Image(img))
    }
}

impl Default for ImageRenderer {
    fn default() -> Self {
        Self::new()
    }
}

/// Convert a Square to pixel position on the image
fn square_to_pixel(
    sq: Square,
    square_size: u32,
    coord_space: u32,
    flip: bool,
) -> (u32, u32) {
    let file_idx = sq.file_index() as u32;
    let rank_idx = sq.rank_index() as u32;
    let (draw_file, draw_rank) = if flip {
        (7 - file_idx, 7 - rank_idx)
    } else {
        (file_idx, rank_idx)
    };
    let x = coord_space + draw_file * square_size;
    let y = (7 - draw_rank) * square_size;
    (x, y)
}

/// Parse a hex color string like "#F0D9B5" or "#7B61FF40" (with alpha) to RGB values
fn parse_hex_color(hex: &str) -> anyhow::Result<Rgb<u8>> {
    let hex = hex.trim_start_matches('#');
    if hex.len() < 6 {
        anyhow::bail!("Invalid hex color '{}': must be at least 6 characters", hex);
    }
    let r = u8::from_str_radix(&hex[0..2], 16)
        .with_context(|| format!("Invalid red component in hex color: {}", &hex[0..2]))?;
    let g = u8::from_str_radix(&hex[2..4], 16)
        .with_context(|| format!("Invalid green component in hex color: {}", &hex[2..4]))?;
    let b = u8::from_str_radix(&hex[4..6], 16)
        .with_context(|| format!("Invalid blue component in hex color: {}", &hex[4..6]))?;
    Ok(Rgb([r, g, b]))
}

/// Draw a single filled rectangle
fn draw_square(img: &mut RgbImage, x: u32, y: u32, w: u32, h: u32, color: Rgb<u8>) {
    for dy in 0..h {
        for dx in 0..w {
            if x + dx < img.width() && y + dy < img.height() {
                img.put_pixel(x + dx, y + dy, color);
            }
        }
    }
}

/// Draw a semi-transparent highlight overlay on a square
fn draw_highlight(img: &mut RgbImage, x: u32, y: u32, size: u32, hex_color: &str) -> anyhow::Result<()> {
    let hex = hex_color.trim_start_matches('#');
    let (rgb, alpha) = if hex.len() >= 8 {
        let r = u8::from_str_radix(&hex[0..2], 16)?;
        let g = u8::from_str_radix(&hex[2..4], 16)?;
        let b = u8::from_str_radix(&hex[4..6], 16)?;
        let a = u8::from_str_radix(&hex[6..8], 16)? as f32 / 255.0;
        (Rgb([r, g, b]), a)
    } else {
        (parse_hex_color(hex_color)?, 0.4)
    };

    for dy in 0..size {
        for dx in 0..size {
            if x + dx < img.width() && y + dy < img.height() {
                let bg = img.get_pixel(x + dx, y + dy);
                let r = (rgb[0] as f32 * alpha + bg[0] as f32 * (1.0 - alpha)) as u8;
                let g = (rgb[1] as f32 * alpha + bg[1] as f32 * (1.0 - alpha)) as u8;
                let b = (rgb[2] as f32 * alpha + bg[2] as f32 * (1.0 - alpha)) as u8;
                img.put_pixel(x + dx, y + dy, Rgb([r, g, b]));
            }
        }
    }
    Ok(())
}

/// Render an SVG from bytes to RGBA image data at the given size
fn render_svg_data(svg_data: &[u8], size: u32) -> anyhow::Result<image::RgbaImage> {
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(svg_data, &opt)
        .map_err(|e| anyhow::anyhow!("Failed to parse SVG: {}", e))?;

    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size)
        .ok_or_else(|| anyhow::anyhow!("Failed to create pixmap"))?;

    let tree_size = tree.size();
    let scale_x = size as f32 / tree_size.width();
    let scale_y = size as f32 / tree_size.height();
    let scale = scale_x.min(scale_y);
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);

    resvg::render(&tree, transform, &mut pixmap.as_mut());

    let raw = pixmap.take();
    image::ImageBuffer::from_raw(size, size, raw.to_vec())
        .ok_or_else(|| anyhow::anyhow!("Failed to create image from SVG render"))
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
    let _piece_style = theme.piece_images().style.clone();
    let piece_name = piece_to_filename(&piece);

    // Try embedded SVG first
    let piece_rgba = if let Some(svg_data) = embedded_assets::pieces::get_piece(&piece_name) {
        match render_svg_data(svg_data, size) {
            Ok(rgba) => rgba,
            Err(e) => {
                tracing::warn!("Failed to render SVG piece {}: {}", piece_name, e);
                draw_piece_fallback(img, x, y, size, piece);
                return Ok(());
            }
        }
    } else {
        draw_piece_fallback(img, x, y, size, piece);
        return Ok(());
    };

    // Alpha composite piece onto board
    for dy in 0..size {
        for dx in 0..size {
            if x + dx < img.width() && y + dy < img.height() {
                let pixel = piece_rgba.get_pixel(dx, dy);
                let alpha = pixel[3] as f32 / 255.0;
                if alpha > 0.01 {
                    let bg = img.get_pixel(x + dx, y + dy);
                    let r = (pixel[0] as f32 * alpha + bg[0] as f32 * (1.0 - alpha)) as u8;
                    let g = (pixel[1] as f32 * alpha + bg[1] as f32 * (1.0 - alpha)) as u8;
                    let b = (pixel[2] as f32 * alpha + bg[2] as f32 * (1.0 - alpha)) as u8;
                    img.put_pixel(x + dx, y + dy, Rgb([r, g, b]));
                }
            }
        }
    }

    Ok(())
}

/// Convert piece to filename (e.g., WhiteKing -> wK)
fn piece_to_filename(piece: &Piece) -> String {
    let color_char = match piece.who() {
        Color::White => "w",
        Color::Black => "b",
    };
    let piece_char = match piece.piece_type() {
        PieceType::King => "K",
        PieceType::Queen => "Q",
        PieceType::Rook => "R",
        PieceType::Bishop => "B",
        PieceType::Knight => "N",
        PieceType::Pawn => "P",
    };
    format!("{}{}", color_char, piece_char)
}

/// Draw piece using a simple filled circle as fallback
fn draw_piece_fallback(img: &mut RgbImage, x: u32, y: u32, size: u32, piece: Piece) {
    let color = match piece.who() {
        Color::White => Rgb([255, 255, 255]),
        Color::Black => Rgb([40, 40, 40]),
    };
    let border = match piece.who() {
        Color::White => Rgb([0, 0, 0]),
        Color::Black => Rgb([200, 200, 200]),
    };
    let cx = x + size / 2;
    let cy = y + size / 2;
    let radius = (size / 2 - 4) as i32;

    for dy in -(radius + 1)..=(radius + 1) {
        for dx in -(radius + 1)..=(radius + 1) {
            let dist = (dx * dx + dy * dy) as f32;
            let px = (cx as i32 + dx) as u32;
            let py = (cy as i32 + dy) as u32;
            if px < img.width() && py < img.height() {
                let r2 = (radius * radius) as f32;
                let border_r2 = ((radius + 1) * (radius + 1)) as f32;
                if dist <= r2 {
                    img.put_pixel(px, py, color);
                } else if dist <= border_r2 {
                    img.put_pixel(px, py, border);
                }
            }
        }
    }
}

/// Get 5x7 bitmap for a character
fn get_char_bitmap(c: char) -> Option<&'static [[bool; 5]; 7]> {
    match c {
        'a' => Some(&[
            [false, true, true, true, false],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [true, true, true, true, true],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [true, false, false, false, true],
        ]),
        'b' => Some(&[
            [true, true, true, true, false],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [true, true, true, true, false],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [true, true, true, true, false],
        ]),
        'c' => Some(&[
            [false, true, true, true, false],
            [true, false, false, false, true],
            [true, false, false, false, false],
            [true, false, false, false, false],
            [true, false, false, false, false],
            [true, false, false, false, true],
            [false, true, true, true, false],
        ]),
        'd' => Some(&[
            [true, true, true, true, false],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [true, true, true, true, false],
        ]),
        'e' => Some(&[
            [true, true, true, true, true],
            [true, false, false, false, false],
            [true, false, false, false, false],
            [true, true, true, true, false],
            [true, false, false, false, false],
            [true, false, false, false, false],
            [true, true, true, true, true],
        ]),
        'f' => Some(&[
            [true, true, true, true, true],
            [true, false, false, false, false],
            [true, false, false, false, false],
            [true, true, true, true, false],
            [true, false, false, false, false],
            [true, false, false, false, false],
            [true, false, false, false, false],
        ]),
        'g' => Some(&[
            [false, true, true, true, false],
            [true, false, false, false, true],
            [true, false, false, false, false],
            [true, false, true, true, true],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [false, true, true, true, false],
        ]),
        'h' => Some(&[
            [true, false, false, false, true],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [true, true, true, true, true],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [true, false, false, false, true],
        ]),
        '1' => Some(&[
            [false, false, true, false, false],
            [false, true, true, false, false],
            [true, false, true, false, false],
            [false, false, true, false, false],
            [false, false, true, false, false],
            [false, false, true, false, false],
            [true, true, true, true, true],
        ]),
        '2' => Some(&[
            [false, true, true, true, false],
            [true, false, false, false, true],
            [false, false, false, false, true],
            [false, false, true, true, false],
            [false, true, false, false, false],
            [true, false, false, false, false],
            [true, true, true, true, true],
        ]),
        '3' => Some(&[
            [false, true, true, true, false],
            [true, false, false, false, true],
            [false, false, false, false, true],
            [false, false, true, true, false],
            [false, false, false, false, true],
            [true, false, false, false, true],
            [false, true, true, true, false],
        ]),
        '4' => Some(&[
            [true, false, false, false, true],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [true, true, true, true, true],
            [false, false, false, false, true],
            [false, false, false, false, true],
            [false, false, false, false, true],
        ]),
        '5' => Some(&[
            [true, true, true, true, true],
            [true, false, false, false, false],
            [true, true, true, true, false],
            [false, false, false, false, true],
            [false, false, false, false, true],
            [true, false, false, false, true],
            [false, true, true, true, false],
        ]),
        '6' => Some(&[
            [false, true, true, true, false],
            [true, false, false, false, false],
            [true, false, false, false, false],
            [true, true, true, true, false],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [false, true, true, true, false],
        ]),
        '7' => Some(&[
            [true, true, true, true, true],
            [false, false, false, false, true],
            [false, false, false, true, false],
            [false, false, true, false, false],
            [false, true, false, false, false],
            [false, true, false, false, false],
            [false, true, false, false, false],
        ]),
        '8' => Some(&[
            [false, true, true, true, false],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [false, true, true, true, false],
            [true, false, false, false, true],
            [true, false, false, false, true],
            [false, true, true, true, false],
        ]),
        ' ' => Some(&[
            [false, false, false, false, false],
            [false, false, false, false, false],
            [false, false, false, false, false],
            [false, false, false, false, false],
            [false, false, false, false, false],
            [false, false, false, false, false],
            [false, false, false, false, false],
        ]),
        ':' => Some(&[
            [false, false, false, false, false],
            [false, false, true, false, false],
            [false, false, true, false, false],
            [false, false, false, false, false],
            [false, false, true, false, false],
            [false, false, true, false, false],
            [false, false, false, false, false],
        ]),
        _ => None,
    }
}

/// Draw a single character using bitmap font
fn draw_char(img: &mut RgbImage, c: char, x: u32, y: u32, color: Rgb<u8>) {
    draw_char_scaled(img, c, x, y, color, 1);
}

/// Draw a single character with scale factor (each pixel becomes scale x scale block)
fn draw_char_scaled(img: &mut RgbImage, c: char, x: u32, y: u32, color: Rgb<u8>, scale: u32) {
    if let Some(bitmap) = get_char_bitmap(c) {
        for (dy, row) in bitmap.iter().enumerate() {
            for (dx, &on) in row.iter().enumerate() {
                if on {
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let px = x + dx as u32 * scale + sx;
                            let py = y + dy as u32 * scale + sy;
                            if px < img.width() && py < img.height() {
                                img.put_pixel(px, py, color);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Draw a text string using bitmap font
fn draw_text_bitmap(img: &mut RgbImage, text: &str, x: u32, y: u32, color: Rgb<u8>) {
    let mut cx = x;
    for c in text.chars() {
        if c.is_ascii_uppercase() {
            // Convert to lowercase for our font
            if let Some(lc) = c.to_lowercase().next() {
                draw_char(img, lc, cx, y, color);
            }
        } else {
            draw_char(img, c, cx, y, color);
        }
        cx += 6; // 5 pixels wide + 1 pixel gap
    }
}

/// Draw board coordinates (a-h, 1-8) using bitmap font, scaled 2x for readability
fn draw_coordinates(
    img: &mut RgbImage,
    color: &str,
    coord_space: u32,
    square_size: u32,
    flip: bool,
) {
    let rgb = parse_hex_color(color).unwrap_or(Rgb([80, 80, 80]));
    let scale = 2;
    let font_w = 5 * scale; // bitmap is 5px wide
    let font_h = 7 * scale; // bitmap is 7px tall

    let board_height = 8 * square_size;

    for i in 0..8u32 {
        // File letters (a-h) at the bottom of each column
        let file_char = if flip {
            (b'h' - i as u8) as char
        } else {
            (b'a' + i as u8) as char
        };
        let fx = coord_space + i * square_size + square_size / 2 - font_w / 2;
        let fy = board_height + 4;
        draw_char_scaled(img, file_char, fx, fy, rgb, scale);

        // Rank numbers (1-8) on the left side of each row
        let rank_char = if flip {
            (b'1' + i as u8) as char
        } else {
            (b'8' - i as u8) as char
        };
        let rx = coord_space / 2 - font_w / 2;
        let ry = i * square_size + square_size / 2 - font_h / 2;
        draw_char_scaled(img, rank_char, rx, ry, rgb, scale);
    }
}

impl crate::infrastructure::renderer::BoardRenderer for ImageRenderer {
    fn render(
        &self,
        board: &crate::domain::Board,
        theme: &dyn crate::infrastructure::renderer::theme::Theme,
        options: &RenderOptions,
    ) -> anyhow::Result<RenderOutput> {
        ImageRenderer::render(self, board, theme, options)
    }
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
    fn test_render_with_highlights() {
        let theme = ThemeLoader::new().load("lichess").unwrap();
        let renderer = ImageRenderer::new();
        let from = Square::new(crate::domain::File::E, crate::domain::Rank::Two);
        let to = Square::new(crate::domain::File::E, crate::domain::Rank::Four);
        let options = RenderOptions {
            last_move: Some((from, to)),
            check_square: None,
            ..Default::default()
        };
        let output = renderer
            .render(&Board::starting(), theme.as_ref(), &options)
            .unwrap();
        assert!(matches!(output, RenderOutput::Image(_)));
    }

    #[test]
    fn test_render_flipped() {
        let theme = ThemeLoader::new().load("lichess").unwrap();
        let renderer = ImageRenderer::new();
        let options = RenderOptions {
            flip_board: true,
            ..Default::default()
        };
        let output = renderer
            .render(&Board::starting(), theme.as_ref(), &options)
            .unwrap();
        assert!(matches!(output, RenderOutput::Image(_)));
    }

    #[test]
    fn test_render_options_default() {
        let options = RenderOptions::default();
        assert_eq!(options.size, 512);
        assert!(options.show_coordinates);
        assert!(!options.flip_board);
        assert!(options.last_move.is_none());
        assert!(options.check_square.is_none());
    }

    #[test]
    fn test_piece_to_filename() {
        assert_eq!(piece_to_filename(&Piece::WhiteKing), "wK");
        assert_eq!(piece_to_filename(&Piece::BlackQueen), "bQ");
        assert_eq!(piece_to_filename(&Piece::WhitePawn), "wP");
        assert_eq!(piece_to_filename(&Piece::BlackRook), "bR");
    }
}








