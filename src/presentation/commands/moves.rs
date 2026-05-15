use crate::application::repository::GameRepository;
use crate::domain::game::GameId;
use crate::domain::{Board, Color, Move};

/// Execute the moves command to display the game notation (PGN-style)
pub fn execute_moves<R: GameRepository>(repo: &R, game_id: &GameId) -> anyhow::Result<()> {
    let game = repo
        .find_by_id(game_id)?
        .ok_or_else(|| anyhow::anyhow!("No active game"))?;

    let history = game.history();
    if history.is_empty() {
        println!("No moves have been played yet.");
        return Ok(());
    }

    let notation = format_moves(history, game.board().side_to_move(), game.initial_fen());
    println!("{}", notation);

    Ok(())
}

/// Format a list of moves into PGN-style notation.
///
/// Example (White to move first):
///   `1. e4 e5 2. Nf3 Nc6 3. Bb5`
///
/// If `current_side` is provided, it is used to determine whether the
/// sequence starts with a White or Black move.
fn format_moves(moves: &[Move], current_side: Color, initial_fen: &str) -> String {
    // Reconstruct the board move-by-move to generate correct SAN
    let mut board = Board::from_fen(initial_fen).unwrap_or_else(|_| Board::starting());
    let mut parts = Vec::new();
    let mut move_num = board.fullmove_number();
    let mut is_white = board.side_to_move() == Color::White;

    for (i, mv) in moves.iter().enumerate() {
        let san = mv.to_san(&board);

        if is_white {
            parts.push(format!("{}. {}", move_num, san));
        } else {
            // Check if this is the first move of the line (shouldn't happen for standard games)
            if i == 0 {
                parts.push(format!("{}... {}", move_num, san));
            } else {
                parts.push(san);
            }
        }

        board.make_move(mv.clone());
        is_white = !is_white;
        if is_white {
            move_num += 1;
        }
    }

    // If the last move was by White, indicate whose turn it is
    if !is_white && current_side == Color::White {
        parts.push(format!("{}...", move_num));
    }

    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Board, Move, Square, File, Rank};

    #[test]
    fn test_format_moves_empty() {
        let result = format_moves(&[], Color::White, Board::starting().to_fen().as_str());
        assert_eq!(result, "");
    }

    #[test]
    fn test_format_moves_single_white_move() {
        let moves = vec![
            Move::new(Square::new(File::E, Rank::Two), Square::new(File::E, Rank::Four), None),
        ];
        let result = format_moves(&moves, Color::Black, Board::starting().to_fen().as_str());
        assert_eq!(result, "1. e4");
    }

    #[test]
    fn test_format_moves_full_turn() {
        let moves = vec![
            Move::new(Square::new(File::E, Rank::Two), Square::new(File::E, Rank::Four), None),
            Move::new(Square::new(File::E, Rank::Seven), Square::new(File::E, Rank::Five), None),
        ];
        let result = format_moves(&moves, Color::White, Board::starting().to_fen().as_str());
        assert_eq!(result, "1. e4 e5");
    }

    #[test]
    fn test_format_moves_three_half_moves() {
        let moves = vec![
            Move::new(Square::new(File::E, Rank::Two), Square::new(File::E, Rank::Four), None),
            Move::new(Square::new(File::E, Rank::Seven), Square::new(File::E, Rank::Five), None),
            Move::new(Square::new(File::G, Rank::One), Square::new(File::F, Rank::Three), None),
        ];
        // After 3 half-moves, it's Black's turn
        let result = format_moves(&moves, Color::Black, Board::starting().to_fen().as_str());
        assert_eq!(result, "1. e4 e5 2. Nf3");
    }

    #[test]
    fn test_format_moves_ends_with_white_move() {
        let moves = vec![
            Move::new(Square::new(File::E, Rank::Two), Square::new(File::E, Rank::Four), None),
            Move::new(Square::new(File::E, Rank::Seven), Square::new(File::E, Rank::Five), None),
            Move::new(Square::new(File::G, Rank::One), Square::new(File::F, Rank::Three), None),
        ];
        // After 3 half-moves: W-e4, B-e5, W-Nf3. Current side = Black.
        // The notation shows "2..." because it's Black's turn in move 2.
        let result = format_moves(&moves, Color::Black, Board::starting().to_fen().as_str());
        assert_eq!(result, "1. e4 e5 2. Nf3");
    }

    #[test]
    fn test_format_moves_black_to_move() {
        // FEN: Black to move after 1.e4
        let fen = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";
        let moves = vec![
            Move::new(Square::new(File::B, Rank::Eight), Square::new(File::C, Rank::Six), None),
        ];
        let result = format_moves(&moves, Color::White, fen);
        assert_eq!(result, "1... Nc6");
    }
}
