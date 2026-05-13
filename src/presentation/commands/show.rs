use crate::application::repository::GameRepository;
use crate::domain::game::GameId;
use crate::domain::piece::Color;
use crate::infrastructure::renderer::{BoardRenderer, RenderOptions, RenderOutput};
use crate::infrastructure::renderer::theme::Theme;

/// Execute the show command to display the board
pub fn execute_show<R: GameRepository>(
    blind: bool,
    flip: bool,
    flip_perspective: bool,
    show_coordinates: bool,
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

    // Base perspective: white player sees white's side, black player sees black's side.
    // flip_perspective inverts the default base perspective.
    // --flip toggles the perspective one more time (XOR).
    let base_flip = game.player_color() == Color::Black;
    let options = RenderOptions {
        flip_board: (flip ^ flip_perspective ^ base_flip) || blind,
        last_move,
        check_square,
        info_text: None,
        show_coordinates,
        board_theme,
        ..Default::default()
    };

    let output = renderer.render(game.board(), theme, &options)?;

    match output {
        RenderOutput::Image(img) => {
            print_kitty(&img)?;
        }
        RenderOutput::Text(text) => {
            println!("{}", text);
        }
    }

    Ok(())
}

/// Print image using the Kitty graphics protocol.
/// https://sw.kovidgoyal.net/kitty/graphics-protocol.html
fn print_kitty(img: &image::RgbImage) -> anyhow::Result<()> {
    use std::io::Write;

    // Resize to a reasonable size for terminal display.
    // 400px is a good balance between clarity and data size.
    let dynamic = image::DynamicImage::ImageRgb8(img.clone());
    let resized = dynamic.resize(400, 400, image::imageops::FilterType::Lanczos3);
    let rgba = resized.to_rgba8();
    let raw = rgba.as_raw();

    use base64::Engine;
    let encoded = base64::engine::general_purpose::STANDARD.encode(raw);
    let mut chunks = encoded.chars().peekable();

    let w = resized.width();
    let h = resized.height();

    // First chunk: describe the image
    let first: String = chunks.by_ref().take(4096).collect();
    print!("\x1b_Gf=32,a=T,t=d,s={},v={},m=1;{}\x1b\\", w, h, first);

    // Middle chunks: more data
    while chunks.peek().is_some() {
        let chunk: String = chunks.by_ref().take(4096).collect();
        let m = if chunks.peek().is_some() { 1 } else { 0 };
        print!("\x1b_Gm={};{}\x1b\\", m, chunk);
    }

    println!();
    std::io::stdout().flush()?;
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
