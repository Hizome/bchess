use crate::application::repository::GameRepository;
use crate::domain::game::{GameId, GameMode};

/// Execute the undo command.
///
/// - PvP: undo `steps` moves (default 1).
/// - PvE: undo one full turn (2 half-moves) so the player can replay their move.
pub fn execute_undo<R: GameRepository>(
    repo: &mut R,
    game_id: &GameId,
    steps: Option<usize>,
) -> anyhow::Result<()> {
    let mut game = repo
        .find_by_id(game_id)?
        .ok_or_else(|| anyhow::anyhow!("No active game"))?;

    if game.history().is_empty() {
        anyhow::bail!("No moves to undo.");
    }

    let steps_to_undo = match game.mode() {
        GameMode::Pvp => steps.unwrap_or(1),
        GameMode::Pve => {
            if steps.is_some() {
                println!("Note: In PvE mode, undo always reverts one full turn.");
            }
            // In PvE, one "turn" means 2 half-moves (player + engine),
            // unless only the engine's opening move exists.
            let hist_len = game.history().len();
            if hist_len >= 2 {
                2
            } else {
                1
            }
        }
        GameMode::Eve => {
            anyhow::bail!("Undo is not supported in EVE mode.");
        }
    };

    game.undo(steps_to_undo)?;
    repo.save(&game)?;

    println!(
        "Undone {} move(s). Turn: {:?}",
        steps_to_undo,
        game.board().side_to_move()
    );

    Ok(())
}
