use crate::application::make_move::MakeMoveService;
use crate::application::repository::GameRepository;
use crate::domain::game::{Game, GameId};
use crate::presentation::cli::MoveCmd;

/// Execute the move command
pub fn execute_move<R: GameRepository>(
    matches: &MoveCmd,
    repo: &mut R,
    game_id: &GameId,
) -> anyhow::Result<Game> {
    let mv = matches.as_ref()
        .ok_or_else(|| anyhow::anyhow!("Move not provided. Use --mv <move>"))?;

    // Execute the move using the application service
    let mut service = MakeMoveService::new(repo);
    let updated_game = service.execute(game_id.clone(), mv)?;

    println!("Move {} accepted.", mv);
    println!("Turn: {:?}", updated_game.board().side_to_move());

    Ok(updated_game)
}
