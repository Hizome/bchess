use crate::application::make_move::MakeMoveService;
use crate::application::repository::GameRepository;
use crate::domain::game::{Game, GameId};

/// Execute the move command
pub fn execute_move<R: GameRepository>(
    mv: &str,
    repo: &mut R,
    game_id: &GameId,
) -> anyhow::Result<Game> {
    // Execute the move using the application service
    let mut service = MakeMoveService::new(repo);
    let updated_game = service.execute(game_id.clone(), mv)?;

    println!("Move {} accepted.", mv);
    println!("Turn: {:?}", updated_game.board().side_to_move());

    // Print end-of-game message if the game has ended
    if let Some(reason) = updated_game.end_reason() {
        println!("{}", reason);
    }

    Ok(updated_game)
}
