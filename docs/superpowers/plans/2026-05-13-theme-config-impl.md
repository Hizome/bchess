# Theme Configuration Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add configurable board and piece themes with interactive CLI selection

**Architecture:** Embed all board images and piece styles into the binary. Add board_theme and piece_style to Config. Create interactive CLI commands for selection.

**Tech Stack:** Rust, clap for CLI, dialoguer for interactive prompts

---

## File Structure

- **Create:** `src/infrastructure/embedded_assets/boards.rs` - Embed board images
- **Create:** `src/infrastructure/embedded_assets/pieces.rs` - Embed all piece styles
- **Modify:** `src/infrastructure/config.rs` - Add board_theme, piece_style fields
- **Modify:** `src/infrastructure/renderer/image.rs` - Load board/pieces from embedded data
- **Modify:** `src/infrastructure/renderer/theme.rs` - Add board image support to Theme
- **Modify:** `src/infrastructure/renderer/loader.rs` - Embed brown board default
- **Modify:** `src/presentation/cli.rs` - Add SetBoard, SetPiece subcommands
- **Create:** `src/presentation/commands/set_board.rs` - Interactive board selection
- **Create:** `src/presentation/commands/set_piece.rs` - Interactive piece selection
- **Modify:** `src/presentation/commands/mod.rs` - Export new commands

---

## Task 1: Embed Board Images

**Files:**
- Create: `src/infrastructure/embedded_assets/boards.rs`

- [ ] **Step 1: Create boards.rs with all board images embedded**

```rust
//! Embedded board images
//! Board themes from lila: blue-marble, blue2, blue3, canvas2, grey, horsey, leather, maple, maple2, marble, metal, olive, wood, wood2, wood3, wood4, blue, brown, green, green-plastic, ic, purple, purple-diag, pink-pyramid, ncf-board, newspaper

use std::collections::HashMap;

pub struct BoardAssets {
    pub name: &'static str,
    pub data: &'static [u8],
    pub format: BoardFormat,
}

pub enum BoardFormat {
    Jpeg,
    Png,
    Svg,
}

pub fn get_all_boards() -> Vec<BoardAssets> {
    vec![
        BoardAssets { name: "blue-marble", data: include_bytes!("../../../lila/public/images/board/blue-marble.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "blue2", data: include_bytes!("../../../lila/public/images/board/blue2.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "blue3", data: include_bytes!("../../../lila/public/images/board/blue3.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "canvas2", data: include_bytes!("../../../lila/public/images/board/canvas2.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "grey", data: include_bytes!("../../../lila/public/images/board/grey.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "horsey", data: include_bytes!("../../../lila/public/images/board/horsey.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "leather", data: include_bytes!("../../../lila/public/images/board/leather.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "maple", data: include_bytes!("../../../lila/public/images/board/maple.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "maple2", data: include_bytes!("../../../lila/public/images/board/maple2.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "marble", data: include_bytes!("../../../lila/public/images/board/marble.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "metal", data: include_bytes!("../../../lila/public/images/board/metal.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "olive", data: include_bytes!("../../../lila/public/images/board/olive.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "wood", data: include_bytes!("../../../lila/public/images/board/wood.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "wood2", data: include_bytes!("../../../lila/public/images/board/wood2.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "wood3", data: include_bytes!("../../../lila/public/images/board/wood3.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "wood4", data: include_bytes!("../../../lila/public/images/board/wood4.jpg"), format: BoardFormat::Jpeg },
        BoardAssets { name: "blue", data: include_bytes!("../../../lila/public/images/board/blue.png"), format: BoardFormat::Png },
        BoardAssets { name: "brown", data: include_bytes!("../../../lila/public/images/board/brown.png"), format: BoardFormat::Png },
        BoardAssets { name: "green", data: include_bytes!("../../../lila/public/images/board/green.png"), format: BoardFormat::Png },
        BoardAssets { name: "green-plastic", data: include_bytes!("../../../lila/public/images/board/green-plastic.png"), format: BoardFormat::Png },
        BoardAssets { name: "ic", data: include_bytes!("../../../lila/public/images/board/ic.png"), format: BoardFormat::Png },
        BoardAssets { name: "purple", data: include_bytes!("../../../lila/public/images/board/purple.png"), format: BoardFormat::Png },
        BoardAssets { name: "purple-diag", data: include_bytes!("../../../lila/public/images/board/purple-diag.png"), format: BoardFormat::Png },
        BoardAssets { name: "pink-pyramid", data: include_bytes!("../../../lila/public/images/board/pink-pyramid.png"), format: BoardFormat::Png },
        BoardAssets { name: "ncf-board", data: include_bytes!("../../../lila/public/images/board/ncf-board.png"), format: BoardFormat::Png },
        BoardAssets { name: "newspaper", data: include_bytes!("../../../lila/public/images/board/svg/newspaper.svg"), format: BoardFormat::Svg },
    ]
}

pub fn get_board(name: &str) -> Option<&'static BoardAssets> {
    get_all_boards().iter().find(|b| b.name == name)
}

pub fn get_default_board() -> &'static BoardAssets {
    get_board("brown").expect("brown board must be embedded")
}
```

- [ ] **Step 2: Create embedded_assets/mod.rs to export modules**

```rust
pub mod boards;
pub mod pieces;
```

- [ ] **Step 3: Update infrastructure/mod.rs**

Add `pub mod embedded_assets;`

- [ ] **Step 4: Build to verify**

Run: `cargo build`
Expected: Compiles successfully (may warn about unused code)

- [ ] **Step 5: Commit**

```bash
git add src/infrastructure/embedded_assets/ src/infrastructure/mod.rs
git commit -m "feat: embed board images from lila"
```

---

## Task 2: Embed Piece Styles

**Files:**
- Modify: `src/infrastructure/embedded_assets/pieces.rs`

Note: cburnett pieces are already embedded at `assets/pieces/cburnett/`. Need to add 39 more styles.

- [ ] **Step 1: List all piece styles to embed**

Run: `ls /Users/harry/Play/lila/public/piece/`

- [ ] **Step 2: Create pieces.rs with all piece styles**

```rust
//! Embedded piece images
//! Piece styles from lila: alpha, anarcandy, caliente, california, cardinal, cburnett, celtic, chess7, chessnut, companion, cooke, disguised, dubrovny, fantasy, firi, fresca, gioco, governor, horsey, icpieces, kiwen-suwi, kosal, leipzig, letter, maestro, merida, monarchy, mono, mpchess, pirouetti, pixel, reillycraig, rhosgfx, riohacha, shahi-ivory-brown, shapes, spatial, staunty, tatiana, xkcd

use std::collections::HashMap;

pub struct PieceAssets {
    pub style: &'static str,
    pub pieces: HashMap<&'static str, &'static [u8]>,
}

pub fn get_all_piece_styles() -> Vec<PieceAssets> {
    vec![
        // merida (default)
        PieceAssets {
            style: "merida",
            pieces: hashmap! {
                "bB" => include_bytes!("../../../lila/public/piece/merida/bB.svg"),
                "bK" => include_bytes!("../../../lila/public/piece/merida/bK.svg"),
                "bN" => include_bytes!("../../../lila/public/piece/merida/bN.svg"),
                "bP" => include_bytes!("../../../lila/public/piece/merida/bP.svg"),
                "bQ" => include_bytes!("../../../lila/public/piece/merida/bQ.svg"),
                "bR" => include_bytes!("../../../lila/public/piece/merida/bR.svg"),
                "wB" => include_bytes!("../../../lila/public/piece/merida/wB.svg"),
                "wK" => include_bytes!("../../../lila/public/piece/merida/wK.svg"),
                "wN" => include_bytes!("../../../lila/public/piece/merida/wN.svg"),
                "wP" => include_bytes!("../../../lila/public/piece/merida/wP.svg"),
                "wQ" => include_bytes!("../../../lila/public/piece/merida/wQ.svg"),
                "wR" => include_bytes!("../../../lila/public/piece/merida/wR.svg"),
            },
        },
        // cburnett (already had, re-add for consistency)
        PieceAssets {
            style: "cburnett",
            pieces: hashmap! {
                "bB" => include_bytes!("../../../lila/public/piece/cburnett/bB.svg"),
                // ... all 12 pieces
            },
        },
        // ... all 39 styles
    ]
}
```

Continue embedding all 39 piece styles following the same pattern.

- [ ] **Step 3: Build to verify**

Run: `cargo build 2>&1 | head -50`
Expected: May take time due to many SVG files, should compile

- [ ] **Step 4: Commit**

```bash
git add src/infrastructure/embedded_assets/pieces.rs
git commit -m "feat: embed all piece styles from lila"
```

---

## Task 3: Update Config for Board/Piece Settings

**Files:**
- Modify: `src/infrastructure/config.rs`

- [ ] **Step 1: Read current Config struct**

Run: `cat src/infrastructure/config.rs`

- [ ] **Step 2: Add board_theme and piece_style fields to Config**

Add after existing fields:
```rust
pub board_theme: String,
pub piece_style: String,
```

- [ ] **Step 3: Update Config::default() to set defaults**

```rust
board_theme: "brown".to_string(),
piece_style: "merida".to_string(),
```

- [ ] **Step 4: Update config.toml.example if exists**

- [ ] **Step 5: Build and test**

Run: `cargo build 2>&1 | grep -E "(error|warning:.*config)"`
Expected: No errors related to config

- [ ] **Step 6: Commit**

```bash
git add src/infrastructure/config.rs
git commit -m "feat: add board_theme and piece_style to config"
```

---

## Task 4: Update Image Renderer to Use Embedded Assets

**Files:**
- Modify: `src/infrastructure/renderer/image.rs`
- Modify: `src/infrastructure/renderer/theme.rs`

- [ ] **Step 1: Add board image rendering to Theme trait**

In theme.rs, add to Theme trait:
```rust
fn board_image(&self) -> Option<(&[u8], BoardImageFormat)>;
```

Add default implementation returning None for backward compatibility.

- [ ] **Step 2: Update DefaultTheme to return brown board image**

```rust
use crate::infrastructure::embedded_assets::boards;

impl Theme for DefaultTheme {
    // ... existing methods ...

    fn board_image(&self) -> Option<(&[u8], BoardImageFormat)> {
        let board = boards::get_default_board();
        Some((board.data, match board.format {
            boards::BoardFormat::Jpeg => BoardImageFormat::Jpeg,
            boards::BoardFormat::Png => BoardImageFormat::Png,
            boards::BoardFormat::Svg => BoardImageFormat::Svg,
        }))
    }
}
```

- [ ] **Step 3: Update image.rs render() to use board_image**

Modify the render method to:
1. Check if theme provides a board image
2. If yes, load and stretch the image to fill the board area
3. If no, fall back to current colored square rendering

```rust
// In render() method, replace square drawing with:
if let Some((image_data, format)) = theme.board_image() {
    // Load embedded board image
    let board_img = match format {
        BoardImageFormat::Jpeg => image::load_from_memory_with_format(image_data, image::ImageFormat::Jpeg)?,
        BoardImageFormat::Png => image::load_from_memory_with_format(image_data, image::ImageFormat::Png)?,
        BoardImageFormat::Svg => {
            // Render SVG using resvg
            let opt = resvg::usvg::Options::default();
            let tree = resvg::usvg::Tree::from_data(image_data, &opt)?;
            let mut pixmap = resvg::tiny_skia::Pixmap::new(self.size, self.size)?;
            resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
            image::ImageBuffer::from_raw(self.size, self.size, pixmap.take().to_vec())?.into()
        }
    };
    // Resize and draw board image
    let rgb_board = board_img.resize_exact(self.size, self.size, image::imageops::FilterType::Lanczos3).to_rgb8();
    // Draw with coordinates offset
    for y in 0..self.size {
        for x in 0..self.size {
            let px = coord_space + x;
            let py = coord_space + y;
            if px < img.width() && py < img.height() {
                img.put_pixel(px, py, *rgb_board.get_pixel(x, y));
            }
        }
    }
} else {
    // Existing colored squares logic
}
```

- [ ] **Step 4: Update draw_piece to use embedded pieces**

Modify `draw_piece` to use `embedded_assets::pieces::get_piece(style, piece_name)`.

- [ ] **Step 5: Build and test**

Run: `cargo build 2>&1 | grep -E "^error"`
Expected: No errors

- [ ] **Step 6: Test with show command**

Run: `cargo run -- show`
Expected: Shows board with brown background image and merida pieces

- [ ] **Step 7: Commit**

```bash
git add src/infrastructure/renderer/image.rs src/infrastructure/renderer/theme.rs
git commit -m "feat: use embedded board and piece assets in renderer"
```

---

## Task 5: Add SetBoard CLI Command

**Files:**
- Create: `src/presentation/commands/set_board.rs`
- Modify: `src/presentation/cli.rs`
- Modify: `src/presentation/commands/mod.rs`

- [ ] **Step 1: Create set_board.rs with interactive selection**

```rust
use dialoguer::Select;

pub fn execute(config_manager: &ConfigManager, config: &mut Config) -> anyhow::Result<()> {
    let boards = crate::infrastructure::embedded_assets::boards::get_all_boards();

    println!("Select board theme:\n");
    let items: Vec<String> = boards.iter().map(|b| {
        if b.name == config.board_theme {
            format!("{} (current)", b.name)
        } else {
            b.name.to_string()
        }
    }).collect();

    let selection = Select::new()
        .with_prompt("Select board theme")
        .items(&items)
        .default(boards.iter().position(|b| b.name == config.board_theme).unwrap_or(0))
        .interact()?;

    config.board_theme = boards[selection].name.to_string();
    config_manager.save(config)?;

    println!("Board theme set to: {}", config.board_theme);
    Ok(())
}
```

- [ ] **Step 2: Update mod.rs to export set_board**

```rust
pub mod set_board;
pub use set_board::execute as execute_set_board;
```

- [ ] **Step 3: Add SetBoard variant to Cli enum in cli.rs**

```rust
SetBoard,
```

- [ ] **Step 4: Add match arm in main.rs**

```rust
Cli::SetBoard => {
    execute_set_board(&config_manager, &mut config)?;
}
```

- [ ] **Step 5: Build and test**

Run: `cargo build 2>&1 | grep -E "^error"`
Expected: No errors

- [ ] **Step 6: Test interactive command**

Run: `cargo run -- set board`
Expected: Shows interactive selection list

- [ ] **Step 7: Commit**

```bash
git add src/presentation/commands/set_board.rs src/presentation/commands/mod.rs src/presentation/cli.rs src/main.rs
git commit -m "feat: add set board CLI command"
```

---

## Task 6: Add SetPiece CLI Command

**Files:**
- Create: `src/presentation/commands/set_piece.rs`
- Modify: `src/presentation/cli.rs`
- Modify: `src/presentation/commands/mod.rs`

- [ ] **Step 1: Create set_piece.rs with interactive selection**

```rust
use dialoguer::Select;

pub fn execute(config_manager: &ConfigManager, config: &mut Config) -> anyhow::Result<()> {
    let pieces = crate::infrastructure::embedded_assets::pieces::get_all_piece_styles();

    println!("Select piece style:\n");
    let items: Vec<String> = pieces.iter().map(|p| {
        if p.style == config.piece_style {
            format!("{} (current)", p.style)
        } else {
            p.style.to_string()
        }
    }).collect();

    let selection = Select::new()
        .with_prompt("Select piece style")
        .items(&items)
        .default(pieces.iter().position(|p| p.style == config.piece_style).unwrap_or(0))
        .interact()?;

    config.piece_style = pieces[selection].style.to_string();
    config_manager.save(config)?;

    println!("Piece style set to: {}", config.piece_style);
    Ok(())
}
```

- [ ] **Step 2: Update mod.rs to export set_piece**

```rust
pub mod set_piece;
pub use set_piece::execute as execute_set_piece;
```

- [ ] **Step 3: Add SetPiece variant to Cli enum in cli.rs**

```rust
SetPiece,
```

- [ ] **Step 4: Add match arm in main.rs**

```rust
Cli::SetPiece => {
    execute_set_piece(&config_manager, &mut config)?;
}
```

- [ ] **Step 5: Build and test**

Run: `cargo build 2>&1 | grep -E "^error"`
Expected: No errors

- [ ] **Step 6: Test interactive command**

Run: `cargo run -- set piece`
Expected: Shows interactive selection list

- [ ] **Step 7: Commit**

```bash
git add src/presentation/commands/set_piece.rs src/presentation/commands/mod.rs src/presentation/cli.rs src/main.rs
git commit -m "feat: add set piece CLI command"
```

---

## Task 7: Final Integration and Testing

- [ ] **Step 1: Build release**

Run: `cargo build --release`
Expected: Compiles successfully

- [ ] **Step 2: Test from different directory**

Run: `cd /tmp && /Users/harry/Play/bchess/target/release/bchess show`
Expected: Works without external files

- [ ] **Step 3: Test new commands**

Run: `cargo run -- set board`
Run: `cargo run -- set piece`
Expected: Interactive selection works

- [ ] **Step 4: Verify theme applied**

Run: `cargo run -- show` after changing theme
Expected: Shows new board/piece style

- [ ] **Step 5: Run all tests**

Run: `cargo test`
Expected: All tests pass

---

## Self-Review Checklist

- [ ] All board images embedded
- [ ] All piece styles embedded (39 + cburnett)
- [ ] Config has board_theme and piece_style
- [ ] Renderer uses embedded assets
- [ ] set board command works
- [ ] set piece command works
- [ ] Binary runs standalone from any directory
- [ ] Tests pass
