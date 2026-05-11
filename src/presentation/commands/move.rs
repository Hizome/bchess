use crate::application::make_move::MakeMoveService;
use crate::application::repository::GameRepository;
use crate::domain::game::GameId;
use crate::domain::r#move::Move;
use crate::presentation::cli::MoveCmd;

/// Execute the move command
pub fn execute_move<R: GameRepository>(
    matches: &MoveCmd,
    repo: &R,
    game_id: &GameId,
) -> anyhow::Result<()> {
    let mv = matches.mv.as_ref()
        .ok_or_else(|| anyhow::anyhow!("Move not provided. Use --mv <move>"))?;

    // Get the current game
    let mut game = repo.find_by_id(game_id)?
        .ok_or_else(|| anyhow::anyhow!("Game not found"))?;

    // Parse the move
    let parsed_move = Move::from_san(mv, game.board())?;

    // Execute the move using the application service
    let mut service = MakeMoveService::new(repo.clone());
    let updated_game = service.execute(game_id.clone(), mv)?;

    println!("Move {} accepted.", mv);
    println!("Turn: {:?}", updated_game.board().side_to_move());

    Ok(())
}