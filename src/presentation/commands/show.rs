use crate::application::repository::GameRepository;
use crate::domain::game::GameId;
use crate::domain::piece::Color;
use crate::infrastructure::renderer::{BoardRenderer, RenderOptions, RenderOutput};
use crate::infrastructure::renderer::theme::Theme;

/// Execute the show command to display the board
pub fn execute_show<R: GameRepository>(
    blind: bool,
    flip: bool,
    repo: &R,
    game_id: &GameId,
    renderer: &dyn BoardRenderer,
    theme: &dyn Theme,
    board_theme: Option<String>,
) -> anyhow::Result<()> {
    let game = repo.find_by_id(game_id)?
        .ok_or_else(|| anyhow::anyhow!("No active game"))?;

    // Compute last move for highlighting
    let last_move = game.history().last().map(|m| (m.from(), m.to()));

    // Compute check square
    let check_square = detect_check_square(game.board());

    // Build info text
    let side = game.board().side_to_move();
    let fullmove = game.board().fullmove_number();
    let color_str = match side {
        Color::White => "白方",
        Color::Black => "黑方",
    };
    let last_move_str = game.history().last()
        .map(|m| m.to_san(game.board()))
        .unwrap_or_else(|| "无".to_string());
    let info_text = format!("{}第{}回合  最后一步: {}", color_str, fullmove, last_move_str);

    let options = RenderOptions {
        flip_board: flip || blind || game.player_color() == Color::Black,
        last_move,
        check_square,
        info_text: Some(info_text),
        board_theme,
        ..Default::default()
    };

    let output = renderer.render(game.board(), theme, &options)?;

    match output {
        RenderOutput::Image(bytes) => {
            let dynamic_img = image::DynamicImage::ImageRgb8(bytes);
            match viuer::print(&dynamic_img, &Default::default()) {
                Ok(_) => {}
                Err(_) => {
                    // Terminal doesn't support images, fall back to text
                    let text_renderer = crate::infrastructure::renderer::text::TextRenderer::new();
                    let text_output = text_renderer.render(game.board(), theme, &RenderOptions {
                        info_text: None,
                        ..options
                    })?;
                    if let RenderOutput::Text(text) = text_output {
                        println!("{}", text);
                    }
                }
            }
        }
        RenderOutput::Text(text) => {
            println!("{}", text);
        }
    }

    Ok(())
}

/// Detect if the current side is in check and return the king's square
fn detect_check_square(board: &crate::domain::Board) -> Option<crate::domain::Square> {
    let fen = board.to_fen();
    let chess_board = chess::Board::from_fen(fen)?;

    // checkers() returns a BitBoard of squares with pieces checking the king
    let checking_pieces = chess_board.checkers();
    if checking_pieces.0 == 0 {
        return None;
    }

    // Get the king's square
    let side = chess_board.side_to_move();
    let king_sq = chess_board.king_square(side);

    let file_idx = king_sq.get_file().to_index();
    let rank_idx = king_sq.get_rank().to_index();
    Some(crate::domain::Square::new(
        crate::domain::File::from_index(file_idx),
        crate::domain::Rank::from_index(rank_idx),
    ))
}
