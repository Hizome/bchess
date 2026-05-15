use crate::application::repository::GameRepository;
use crate::domain::game::GameId;
use crate::domain::{Board, Color, Move};
use crate::infrastructure::engine::{GoMode, UciEngine};

/// Execute the analyze command to analyze the current position with a UCI engine
pub async fn execute_analyze<E: UciEngine, R: GameRepository>(
    go_mode: GoMode,
    lines: u32,
    repo: &R,
    game_id: &GameId,
    engine: &E,
) -> anyhow::Result<()> {
    let game = repo
        .find_by_id(game_id)?
        .ok_or_else(|| anyhow::anyhow!("No active game"))?;

    let fen = game.board().to_fen();
    let side = game.board().side_to_move();

    let mode_str = match go_mode {
        GoMode::Depth(d) => format!("depth: {}", d),
        GoMode::Movetime(ms) => format!("time: {}ms", ms),
        GoMode::Infinite => "infinite".to_string(),
        GoMode::Nodes(n) => format!("nodes: {}", n),
    };
    println!("Analyzing position ({})...", mode_str);

    let result = engine.analyze(&fen, go_mode, lines as u8).await?;

    println!();

    // Display multi-line results if more than one line was requested
    if lines > 1 && !result.multi_lines.is_empty() {
        for line in result.multi_lines.iter() {
            let score_str = format_score(line.score);
            let pv_str = format_pv(&line.pv, game.board());
            println!("{}  {}", score_str, pv_str);
        }
    } else {
        // Single line display
        let score_str = format_score(result.score);
        let pv_str = format_pv(&result.pv, game.board());
        println!("{}  {}", score_str, pv_str);
    }

    // Show evaluation summary
    println!();
    let eval_str = format_eval(result.score, side);
    println!("Evaluation: {}", eval_str);

    Ok(())
}

/// Format a sequence of moves into a compact PGN-style variation string.
///
/// Examples:
/// - White to move: `1. e4 e5 2. Nf3 Nc6`
/// - Black to move: `1... e5 2. Nf3 Nc6 3. Bb5 Nf6`
fn format_pv(pv: &[Move], initial_board: &Board) -> String {
    if pv.is_empty() {
        return String::new();
    }

    let mut board = initial_board.clone();
    let mut parts = Vec::new();
    let mut move_num = 1;
    let mut is_white = initial_board.side_to_move() == Color::White;
    let mut needs_move_num = true;

    for mv in pv.iter() {
        let san = mv.to_san(&board);

        if is_white {
            parts.push(format!("{}. {}", move_num, san));
            needs_move_num = false;
        } else {
            if needs_move_num {
                // Black's first move in the PV
                parts.push(format!("{}... {}", move_num, san));
            } else {
                parts.push(san);
            }
            needs_move_num = true;
        }

        board.make_move(mv.clone());
        is_white = !is_white;
        if needs_move_num {
            move_num += 1;
        }
    }

    parts.join(" ")
}

/// Format the score for display next to a move.
/// The score is from the engine's perspective (side to move).
fn format_score(score: f64) -> String {
    if score.abs() > 9000.0 {
        // Mate score
        let mate_in = (10000.0 - score.abs()) as i32;
        if score > 0.0 {
            format!("M{}", mate_in)
        } else {
            format!("-M{}", mate_in)
        }
    } else {
        format!("{:+.2}", score)
    }
}

/// Format the evaluation line showing which side has the advantage.
fn format_eval(score: f64, side: Color) -> String {
    // The score from the engine is relative to the side to move.
    // Convert to absolute (positive = white advantage).
    let absolute = match side {
        Color::White => score,
        Color::Black => -score,
    };

    if absolute.abs() > 9000.0 {
        let mate_in = (10000.0 - absolute.abs()) as i32;
        if absolute > 0.0 {
            format!("White mates in M{}", mate_in)
        } else {
            format!("Black mates in M{}", mate_in)
        }
    } else if absolute > 0.01 {
        format!("White +{:.2}", absolute)
    } else if absolute < -0.01 {
        format!("Black +{:.2}", -absolute)
    } else {
        "Equal 0.00".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Board, Move, Square, File, Rank};

    #[test]
    fn test_format_pv_white_starts() {
        let board = Board::starting();
        let pv = vec![
            Move::new(Square::new(File::E, Rank::Two), Square::new(File::E, Rank::Four), None),
            Move::new(Square::new(File::E, Rank::Seven), Square::new(File::E, Rank::Five), None),
            Move::new(Square::new(File::G, Rank::One), Square::new(File::F, Rank::Three), None),
        ];
        let result = format_pv(&pv, &board);
        assert_eq!(result, "1. e4 e5 2. Nf3");
    }

    #[test]
    fn test_format_pv_black_starts() {
        // Set up a position where it's Black to move
        let board = Board::from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1").unwrap();
        let pv = vec![
            Move::new(Square::new(File::E, Rank::Seven), Square::new(File::E, Rank::Five), None),
            Move::new(Square::new(File::G, Rank::One), Square::new(File::F, Rank::Three), None),
            Move::new(Square::new(File::B, Rank::Eight), Square::new(File::C, Rank::Six), None),
        ];
        let result = format_pv(&pv, &board);
        assert_eq!(result, "1... e5 2. Nf3 Nc6");
    }

    #[test]
    fn test_format_pv_empty() {
        let board = Board::starting();
        let result = format_pv(&[], &board);
        assert_eq!(result, "");
    }

    #[test]
    fn test_format_pv_single_move() {
        let board = Board::starting();
        let pv = vec![
            Move::new(Square::new(File::E, Rank::Two), Square::new(File::E, Rank::Four), None),
        ];
        let result = format_pv(&pv, &board);
        assert_eq!(result, "1. e4");
    }
}
