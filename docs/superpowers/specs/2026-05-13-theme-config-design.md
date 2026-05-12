# Theme Configuration Design

## Overview

Add support for configurable board and piece themes with interactive CLI selection.

## Resources

### Board Themes
From `/Users/harry/Play/lila/public/images/board` (exclude thumbnail/.orig):
- **JPG**: blue-marble, blue2, blue3, canvas2, grey, horsey, leather, maple, maple2, marble, metal, olive, wood, wood2, wood3, wood4
- **PNG**: blue, brown, green, green-plastic, ic, purple, purple-diag, pink-pyramid, ncf-board
- **SVG**: newspaper

### Piece Styles
From `/Users/harry/Play/lila/public/piece/` (all subdirectories, each with 12 SVG pieces):
alpha, anarcandy, caliente, california, cardinal, cburnett, celtic, chess7, chessnut, companion, cooke, disguised, dubrovny, fantasy, firi, fresca, gioco, governor, horsey, icpieces, kiwen-suwi, kosal, leipzig, letter, maestro, merida, monarchy, mono, mpchess, pirouetti, pixel, reillycraig, rhosgfx, riohacha, shahi-ivory-brown, shapes, spatial, staunty, tatiana, xkcd

## Defaults
- Board: `brown`
- Pieces: `merida`

## Configuration

Extend `Config` struct:
```toml
board_theme = "brown"
piece_style = "merida"
```

## CLI Commands

### `bchess set board`
Interactive selection of board theme. Lists all options with numbers. User enters number or name.

### `bchess set piece`
Interactive selection of piece style. Lists all options with numbers. User enters number or name.

## Architecture

1. **`embedded_assets/boards.rs`** - Embed all board images using `include_bytes!`
2. **`embedded_assets/pieces_ext.rs`** - Embed additional piece styles (cburnett already embedded)
3. **`image.rs`** - `draw_board_image()` reads from embedded data instead of filesystem
4. **`loader.rs`** - `ThemeLoader` embeds brown board as default
5. **`config.rs`** - Add `board_theme` and `piece_style` fields
6. **`cli.rs`** - Add `SetBoard` and `SetPiece` subcommands
7. **New commands**: `presentation/commands/set_board.rs`, `presentation/commands/set_piece.rs`

## Implementation Order
1. Add board images to embedded assets
2. Add piece styles to embedded assets
3. Update image.rs to load from embedded data
4. Update Config struct
5. Add CLI commands
