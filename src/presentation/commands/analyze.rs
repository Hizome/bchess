use crate::application::repository::GameRepository;
use crate::domain::game::GameId;
use crate::domain::Color;
use crate::infrastructure::engine::UciEngine;

/// Execute the analyze command to analyze the current position with a UCI engine
pub async fn execute_analyze<E: UciEngine, R: GameRepository>(
    depth: u32,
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

    println!("Analyzing position (depth: {})...", depth);

    let result = engine
        .analyze(&fen, depth as u8, lines as u8)
        .await?;

    // Display multi-line results if more than one line was requested
    if lines > 1 && !result.multi_lines.is_empty() {
        println!();
        println!("Engine recommended moves:");
        for (i, line) in result.multi_lines.iter().enumerate() {
            let san = line.mv.to_san(game.board());
            let score_str = format_score(line.score);
            println!("  {}. {} ({})", i + 1, san, score_str);
        }
    } else {
        // Single line display
        let san = result.best_move.to_san(game.board());
        let score_str = format_score(result.score);
        println!();
        println!("Engine recommended move:");
        println!("  {} ({})", san, score_str);
    }

    // Show evaluation summary
    println!();
    let eval_str = format_eval(result.score, side);
    println!("Evaluation: {}", eval_str);

    Ok(())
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
