use crate::application::repository::GameRepository;
use crate::domain::game::GameId;
use crate::domain::piece::Color;
use crate::infrastructure::renderer::{BoardRenderer, RenderOptions, RenderOutput};
use crate::infrastructure::renderer::theme::Theme;
use crate::presentation::cli::ShowCmd;

/// Execute the show command to display the board
pub fn execute_show<R: GameRepository>(
    blind: bool,
    repo: &R,
    game_id: &GameId,
    renderer: &dyn BoardRenderer,
    theme: &dyn Theme,
) -> anyhow::Result<()> {
    let game = repo.find_by_id(game_id)?
        .ok_or_else(|| anyhow::anyhow!("No active game"))?;

    let options = RenderOptions {
        flip_board: blind || game.player_color() == Color::Black,
        ..Default::default()
    };

    let output = renderer.render(game.board(), theme, &options)?;

    match output {
        RenderOutput::Image(bytes) => {
            let dynamic_img = image::DynamicImage::ImageRgb8(bytes);
            viuer::print(&dynamic_img, &Default::default())?;
        }
        RenderOutput::Text(text) => {
            println!("{}", text);
        }
    }

    Ok(())
}
