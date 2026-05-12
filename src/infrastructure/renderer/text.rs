use std::fmt::Write;

use crate::domain::{Board, Piece, Square};
use crate::infrastructure::renderer::{BoardRenderer, RenderOptions, RenderOutput};
use crate::infrastructure::renderer::theme::Theme;

/// Text renderer that outputs ASCII/Unicode chess boards
pub struct TextRenderer;

impl TextRenderer {
    pub fn new() -> Self {
        Self
    }

    fn piece_to_unicode(piece: Piece) -> &'static str {
        match piece {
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
        }
    }
}

impl BoardRenderer for TextRenderer {
    fn render(
        &self,
        board: &Board,
        _theme: &dyn Theme,
        options: &RenderOptions,
    ) -> anyhow::Result<RenderOutput> {
        let show_coordinates = options.show_coordinates;
        let mut rendered = String::new();

        // Top coordinates
        if show_coordinates {
            rendered.push_str("    a b c d e f g h\n");
            rendered.push_str("  ┌─────────────────┐\n");
        }

        // Render ranks from 8 to 1 (Black's back rank to White's back rank)
        for rank in (0..8).rev() {
            if show_coordinates {
                write!(rendered, "{} │ ", 8 - rank).unwrap();
            }

            for file in 0..8 {
                let sq = Square::new(
                    crate::domain::File::from_index(file),
                    crate::domain::Rank::from_index(rank),
                );
                match board.piece_at(sq) {
                    Some(piece) => rendered.push_str(TextRenderer::piece_to_unicode(piece)),
                    None => rendered.push_str("·"),
                };
                if file < 7 {
                    rendered.push_str(" ");
                }
            }

            if show_coordinates {
                write!(rendered, " │ {}", 8 - rank).unwrap();
            }
            rendered.push('\n');
        }

        // Bottom coordinates
        if show_coordinates {
            rendered.push_str("  └─────────────────┘\n");
            rendered.push_str("    a b c d e f g h\n");
        }

        Ok(RenderOutput::Text(rendered))
    }
}

impl Default for TextRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::renderer::ThemeLoader;

    #[test]
    fn test_text_renderer_board() {
        let theme = ThemeLoader::new().load("lichess").unwrap();
        let renderer = TextRenderer::new();
        let output = renderer
            .render(&Board::starting(), theme.as_ref(), &RenderOptions::default())
            .unwrap();
        assert!(matches!(output, RenderOutput::Text(_)));
    }

    #[test]
    fn test_render_text_contains_unicode_pieces() {
        let theme = ThemeLoader::new().load("lichess").unwrap();
        let renderer = TextRenderer::new();
        let output = renderer
            .render(&Board::starting(), theme.as_ref(), &RenderOptions::default())
            .unwrap();
        if let RenderOutput::Text(text) = output {
            // Starting position should have Unicode pieces
            assert!(text.contains('♔')); // White king
            assert!(text.contains('♚')); // Black king
            assert!(text.contains('♖')); // White rook
            assert!(text.contains('♜')); // Black rook
        }
    }

    #[test]
    fn test_render_text_without_coordinates() {
        let theme = ThemeLoader::new().load("lichess").unwrap();
        let renderer = TextRenderer::new();
        let options = RenderOptions {
            size: 512,
            show_coordinates: false,
            flip_board: false,
            last_move: None,
            check_square: None,
            info_text: None,
            board_theme: None,
        };
        let output = renderer
            .render(&Board::starting(), theme.as_ref(), &options)
            .unwrap();
        if let RenderOutput::Text(text) = output {
            // Should not have file/rank labels
            assert!(!text.contains("a b c d e f g h"));
        }
    }

    #[test]
    fn test_piece_to_unicode() {
        assert_eq!(TextRenderer::piece_to_unicode(Piece::WhiteKing), "♔");
        assert_eq!(TextRenderer::piece_to_unicode(Piece::WhiteQueen), "♕");
        assert_eq!(TextRenderer::piece_to_unicode(Piece::WhiteRook), "♖");
        assert_eq!(TextRenderer::piece_to_unicode(Piece::WhiteBishop), "♗");
        assert_eq!(TextRenderer::piece_to_unicode(Piece::WhiteKnight), "♘");
        assert_eq!(TextRenderer::piece_to_unicode(Piece::WhitePawn), "♙");
        assert_eq!(TextRenderer::piece_to_unicode(Piece::BlackKing), "♚");
        assert_eq!(TextRenderer::piece_to_unicode(Piece::BlackQueen), "♛");
        assert_eq!(TextRenderer::piece_to_unicode(Piece::BlackRook), "♜");
        assert_eq!(TextRenderer::piece_to_unicode(Piece::BlackBishop), "♝");
        assert_eq!(TextRenderer::piece_to_unicode(Piece::BlackKnight), "♞");
        assert_eq!(TextRenderer::piece_to_unicode(Piece::BlackPawn), "♟");
    }
}
