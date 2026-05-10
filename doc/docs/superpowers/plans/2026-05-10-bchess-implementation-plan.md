# bchess CLI 项目实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 实现完整的CLI国际象棋游戏，支持PVP/PVE、引擎分析、高质量棋盘渲染、多主题系统

**Architecture:** 分层架构（domain/application/infrastructure/presentation），异步引擎通信，插拔式主题系统

**Tech Stack:** Rust 1.70+, clap, chess, uci, image, viuer, rusqlite, toml, tracing, anyhow, thiserror, tokio

---

## 阶段一：项目初始化

### Task 1.1: 初始化Cargo项目

**Files:**
- Create: `Cargo.toml`
- Create: `src/main.rs`

- [ ] **Step 1: 创建项目**

Run: `cargo init --name bchess`
Expected: 项目在当前目录初始化

- [ ] **Step 2: 添加依赖**

```toml
[package]
name = "bchess"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = "4.5"
inquire = "0.7"
chess = "0.4"
uci = "0.2"
image = "0.25"
viuer = "0.8"
rusqlite = { version = "0.32", features = ["bundled"] }
anyhow = "1.0"
thiserror = "2.0"
tracing = "0.1"
tracing-subscriber = "0.3"
tokio = { version = "1.0", features = ["rt-multi-thread", "sync", "time"] }
toml = "0.8"

[dev-dependencies]
tempfile = "3.0"
```

- [ ] **Step 3: 创建基础目录结构**

Run: `mkdir -p src/domain src/application src/infrastructure/storage src/infrastructure/engine src/infrastructure/renderer src/presentation/commands assets/pieces/lichess assets/themes`
Expected: 目录创建成功

- [ ] **Step 4: 提交**

```bash
git add -A
git commit -m "chore: initialize bchess project with dependencies

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## 阶段二：Domain层（核心业务逻辑，无外部依赖）

### Task 2.1: Piece模块

**Files:**
- Create: `src/domain/mod.rs`
- Create: `src/domain/piece.rs`
- Test: `src/domain/piece.rs` (内联测试)

- [ ] **Step 1: 编写测试**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_piece_color() {
        assert_eq!(Piece::White.who(), Color::White);
        assert_eq!(Piece::Black.who(), Color::Black);
    }

    #[test]
    fn test_piece_type() {
        let king = Piece::WhiteKing;
        assert_eq!(king.piece_type(), PieceType::King);
    }

    #[test]
    fn test_fen_char() {
        assert_eq!(Piece::WhiteKing.to_fen_char(), 'K');
        assert_eq!(Piece::BlackQueen.to_fen_char(), 'q');
    }
}
```

Run: `cargo test domain::piece`
Expected: FAIL - module not found

- [ ] **Step 2: 实现Piece枚举**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color { White, Black }

impl Color {
    pub fn opposite(self) -> Self {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PieceType { King, Queen, Rook, Bishop, Knight, Pawn }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Piece {
    WhiteKing, WhiteQueen, WhiteRook, WhiteBishop, WhiteKnight, WhitePawn,
    BlackKing, BlackQueen, BlackRook, BlackBishop, BlackKnight, BlackPawn,
}

impl Piece {
    pub fn who(&self) -> Color { /* ... */ }
    pub fn piece_type(&self) -> PieceType { /* ... */ }
    pub fn to_fen_char(&self) -> char { /* ... */ }
    pub fn from_fen_char(c: char) -> Option<Piece> { /* ... */ }
}
```

Run: `cargo test domain::piece`
Expected: PASS

- [ ] **Step 3: 提交**

```bash
git add src/domain/piece.rs src/domain/mod.rs
git commit -m "feat(domain): add piece module with Color, PieceType, Piece enums

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

### Task 2.2: Square和Board模块

**Files:**
- Create: `src/domain/square.rs`
- Create: `src/domain/board.rs`
- Test: `src/domain/board.rs` (内联测试)

- [ ] **Step 1: 编写Square测试**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_square_from_fen() {
        assert_eq!(Square::from_fen("e4").unwrap(), Square::new(File::E, Rank::Four));
        assert_eq!(Square::from_fen("a1").unwrap(), Square::new(File::A, Rank::One));
    }

    #[test]
    fn test_square_to_fen() {
        assert_eq!(Square::new(File::E, Rank::Four).to_fen(), "e4");
    }
}
```

Run: `cargo test domain::square`
Expected: FAIL

- [ ] **Step 2: 实现Square**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Square { file: File, rank: Rank }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum File { A, B, C, D, E, F, G, H }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rank { One, Two, Three, Four, Five, Six, Seven, Eight }

impl Square {
    pub fn new(file: File, rank: Rank) -> Self { Self { file, rank } }
    pub fn from_fen(s: &str) -> Option<Self> { /* parse e4 format */ }
    pub fn to_fen(&self) -> String { /* convert to e4 format */ }
}
```

Run: `cargo test domain::square`
Expected: PASS

- [ ] **Step 3: 编写Board测试**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_starting_position() {
        let board = Board::starting();
        assert_eq!(board.piece_at(Square::new(File::E, Rank::One)), Some(Piece::WhiteKing));
        assert_eq!(board.piece_at(Square::new(File::A, Rank::Two)), Some(Piece::WhitePawn));
    }

    #[test]
    fn test_fen_parsing() {
        let board = Board::from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1").unwrap();
        assert_eq!(board.side_to_move(), Color::Black);
    }
}
```

Run: `cargo test domain::board`
Expected: FAIL

- [ ] **Step 4: 实现Board**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    squares: [[Option<Piece>; 8]; 8],
    side_to_move: Color,
    castling_rights: CastlingRights,
    en_passant_square: Option<Square>,
    halfmove_clock: u32,
    fullmove_number: u32,
}

impl Board {
    pub fn starting() -> Self { /* standard chess starting position */ }
    pub fn from_fen(fen: &str) -> Result<Self, ParseFenError> { /* ... */ }
    pub fn to_fen(&self) -> String { /* ... */ }
    pub fn piece_at(&self, sq: Square) -> Option<Piece> { /* ... */ }
    pub fn side_to_move(&self) -> Color { self.side_to_move }
}
```

Run: `cargo test domain::board`
Expected: PASS

- [ ] **Step 5: 提交**

```bash
git add src/domain/square.rs src/domain/board.rs
git commit -m "feat(domain): add square and board modules

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

### Task 2.3: Move模块

**Files:**
- Create: `src/domain/move.rs`
- Test: `src/domain/move.rs` (内联测试)

- [ ] **Step 1: 编写Move测试**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_san_parsing() {
        let m = Move::from_san("e4", &Board::starting()).unwrap();
        assert_eq!(m.from(), Square::new(File::E, Rank::Two));
        assert_eq!(m.to(), Square::new(File::E, Rank::Four));
    }

    #[test]
    fn test_san_display() {
        let board = Board::starting();
        let m = Move::new(Square::new(File::E, Rank::Two), Square::new(File::E, Rank::Four), None);
        assert_eq!(m.to_san(&board), "e4");
    }
}
```

Run: `cargo test domain::move`
Expected: FAIL

- [ ] **Step 2: 实现Move**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    from: Square,
    to: Square,
    promotion: Option<PieceType>,
}

impl Move {
    pub fn new(from: Square, to: Square, promotion: Option<PieceType>) -> Self { /* ... */ }
    pub fn from_san(san: &str, board: &Board) -> Result<Self, ParseSanError> { /* ... */ }
    pub fn to_san(&self, board: &Board) -> String { /* ... */ }
    pub fn from(&self) -> Square { self.from }
    pub fn to(&self) -> Square { self.to }
}
```

Run: `cargo test domain::move`
Expected: PASS

- [ ] **Step 3: 提交**

```bash
git add src/domain/move.rs
git commit -m "feat(domain): add move module with SAN parsing

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

### Task 2.4: Game模块

**Files:**
- Create: `src/domain/game.rs`
- Test: `src/domain/game.rs` (内联测试)

- [ ] **Step 1: 编写Game测试**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_pvp_game() {
        let game = Game::new(GameMode::Pvp, Color::White);
        assert_eq!(game.status(), GameStatus::Ongoing);
        assert_eq!(game.board().side_to_move(), Color::White);
    }

    #[test]
    fn test_make_move() {
        let mut game = Game::new(GameMode::Pvp, Color::White);
        game.make_move(Move::from_san("e4", game.board()).unwrap()).unwrap();
        assert_eq!(game.board().side_to_move(), Color::Black);
    }
}
```

Run: `cargo test domain::game`
Expected: FAIL

- [ ] **Step 2: 实现Game**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    id: GameId,
    mode: GameMode,
    player_color: Color,
    board: Board,
    history: Vec<Move>,
    status: GameStatus,
    created_at: DateTime,
    updated_at: DateTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode { Pvp, Pve, Eve }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus { Ongoing, WhiteWin, BlackWin, Draw }

impl Game {
    pub fn new(mode: GameMode, player_color: Color) -> Self { /* ... */ }
    pub fn id(&self) -> GameId { self.id }
    pub fn board(&self) -> &Board { &self.board }
    pub fn status(&self) -> GameStatus { self.status }
    pub fn make_move(&mut self, m: Move) -> Result<(), GameError> { /* ... */ }
}
```

Run: `cargo test domain::game`
Expected: PASS

- [ ] **Step 3: 提交**

```bash
git add src/domain/game.rs src/domain/mod.rs
git commit -m "feat(domain): add game module with game state management

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## 阶段三：Application层（用例）

### Task 3.1: Repository Trait定义

**Files:**
- Create: `src/application/mod.rs`
- Create: `src/application/repository.rs`

- [ ] **Step 1: 编写Repository Trait**

```rust
use crate::domain::game::Game;
use crate::domain::game::GameId;

pub trait GameRepository: Send + Sync {
    fn save(&self, game: &Game) -> anyhow::Result<()>;
    fn find_by_id(&self, id: &GameId) -> anyhow::Result<Option<Game>>;
    fn find_all(&self) -> anyhow::Result<Vec<Game>>;
    fn delete(&self, id: &GameId) -> anyhow::Result<()>;
}
```

Run: `cargo check`
Expected: PASS

- [ ] **Step 2: 提交**

```bash
git add src/application/mod.rs src/application/repository.rs
git commit -m "feat(application): define GameRepository trait

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

### Task 3.2: NewGame用例

**Files:**
- Create: `src/application/new_game.rs`

- [ ] **Step 1: 编写测试**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_new_game() {
        let repo = MockRepo::new();
        let mut service = NewGameService::new(repo);
        let game = service.execute(GameMode::Pvp, Color::White).unwrap();
        assert_eq!(game.mode(), GameMode::Pvp);
    }
}
```

Run: `cargo test new_game`
Expected: FAIL

- [ ] **Step 2: 实现NewGameService**

```rust
pub struct NewGameService<R: GameRepository> {
    repo: R,
}

impl<R: GameRepository> NewGameService<R> {
    pub fn new(repo: R) -> Self { Self { repo } }
    pub fn execute(&mut self, mode: GameMode, player_color: Color) -> anyhow::Result<Game> {
        let game = Game::new(mode, player_color);
        self.repo.save(&game)?;
        Ok(game)
    }
}
```

Run: `cargo test new_game`
Expected: PASS

- [ ] **Step 3: 提交**

```bash
git add src/application/new_game.rs
git commit -m "feat(application): add NewGameService

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

### Task 3.3: MakeMove用例

**Files:**
- Create: `src/application/make_move.rs`

- [ ] **Step 1: 编写测试**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_valid_move() {
        let repo = MockRepo::new();
        let mut service = MakeMoveService::new(repo);
        let result = service.execute(game_id, "e4");
        assert!(result.is_ok());
    }

    #[test]
    fn test_make_invalid_move() {
        let repo = MockRepo::new();
        let mut service = MakeMoveService::new(repo);
        let result = service.execute(game_id, "e5");  // white can't play e5 first
        assert!(result.is_err());
    }
}
```

Run: `cargo test make_move`
Expected: FAIL

- [ ] **Step 2: 实现MakeMoveService**

```rust
pub struct MakeMoveService<R: GameRepository> {
    repo: R,
}

impl<R: GameRepository> MakeMoveService<R> {
    pub fn new(repo: R) -> Self { Self { repo } }
    pub fn execute(&mut self, game_id: GameId, san: &str) -> anyhow::Result<Game> {
        let mut game = self.repo.find_by_id(&game_id)?
            .ok_or_else(|| anyhow!("Game not found"))?;
        let m = Move::from_san(san, game.board())?;
        game.make_move(m)?;
        self.repo.save(&game)?;
        Ok(game)
    }
}
```

Run: `cargo test make_move`
Expected: PASS

- [ ] **Step 3: 提交**

```bash
git add src/application/make_move.rs
git commit -m "feat(application): add MakeMoveService

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## 阶段四：Infrastructure层

### Task 4.1: SQLite存储实现

**Files:**
- Create: `src/infrastructure/storage/mod.rs`
- Create: `src/infrastructure/storage/repository.rs`

- [ ] **Step 1: 编写集成测试**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_save_and_load_game() {
        let dir = tempdir().unwrap();
        let repo = SqliteRepository::new(dir.path().join("test.db")).unwrap();
        let game = Game::new(GameMode::Pvp, Color::White);
        repo.save(&game).unwrap();
        let loaded = repo.find_by_id(game.id()).unwrap();
        assert_eq!(loaded, Some(game));
    }
}
```

Run: `cargo test --package infrastructure storage`
Expected: FAIL

- [ ] **Step 2: 实现SqliteRepository**

```rust
pub struct SqliteRepository {
    conn: Connection,
}

impl SqliteRepository {
    pub fn new(path: impl AsRef<Path>) -> anyhow::Result<Self> { /* ... */ }
    fn init_db(&self) -> anyhow::Result<()> { /* CREATE TABLE */ }
}

impl GameRepository for SqliteRepository {
    fn save(&self, game: &Game) -> anyhow::Result<()> { /* INSERT OR REPLACE */ }
    fn find_by_id(&self, id: &GameId) -> anyhow::Result<Option<Game>> { /* SELECT */ }
    fn find_all(&self) -> anyhow::Result<Vec<Game>> { /* SELECT ALL */ }
    fn delete(&self, id: &GameId) -> anyhow::Result<()> { /* DELETE */ }
}
```

Run: `cargo test --package infrastructure storage`
Expected: PASS

- [ ] **Step 3: 提交**

```bash
git add src/infrastructure/storage/
git commit -m "feat(infrastructure): implement SqliteRepository

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

### Task 4.2: UCI引擎异步通信

**Files:**
- Create: `src/infrastructure/engine/mod.rs`
- Create: `src/infrastructure/engine/uci.rs`

- [ ] **Step 1: 编写Engine Trait和测试**

```rust
pub trait UciEngine: Send + Sync {
    fn analyze(&self, fen: &str, depth: u8) -> anyhow::Result<AnalysisResult>;
    fn calculate_best_move(&self, fen: &str, depth: u8) -> anyhow::Result<Move>;
    fn is_ready(&self) -> bool;
}

pub struct AnalysisResult {
    pub best_move: Move,
    pub score: f64,
    pub pv: Vec<Move>,
    pub depth: u8,
}
```

Run: `cargo check`
Expected: PASS

- [ ] **Step 2: 实现UciEngineActor**

```rust
pub struct UciEngineActor {
    child: Child,
    state: EngineState,
    response_tx: mpsc::Sender<EngineResponse>,
}

enum EngineState { Idle, Ready, Thinking }

impl UciEngineActor {
    pub fn new(engine_path: &Path) -> anyhow::Result<Self> { /* spawn stockfish */ }
    pub fn calculate_best_move(&mut self, fen: &str, depth: u8) -> anyhow::Result<Move> { /* ... */ }
}
```

Run: `cargo check`
Expected: PASS

- [ ] **Step 3: 提交**

```bash
git add src/infrastructure/engine/
git commit -m "feat(infrastructure): implement async UCI engine communication

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

### Task 4.3: 主题系统

**Files:**
- Create: `src/infrastructure/renderer/theme.rs`
- Create: `src/infrastructure/renderer/loader.rs`

- [ ] **Step 1: 编写Theme Trait和配置解析**

```rust
pub trait Theme: Send + Sync {
    fn name(&self) -> &str;
    fn board_colors(&self) -> BoardColors;
    fn highlight_colors(&self) -> HighlightColors;
    fn piece_images(&self) -> &PieceImages;
    fn annotation_options(&self) -> AnnotationOptions;
}

#[derive(Debug, Deserialize)]
pub struct ThemeConfig {
    pub board: BoardColors,
    pub highlight: HighlightColors,
    pub pieces: PieceConfig,
    pub annotation: AnnotationOptions,
}
```

Run: `cargo check`
Expected: PASS

- [ ] **Step 2: 实现ThemeLoader**

```rust
pub struct ThemeLoader {
    assets_dir: PathBuf,
    user_dir: PathBuf,
}

impl ThemeLoader {
    pub fn load(&self, name: &str) -> anyhow::Result<Box<dyn Theme>> {
        // 1. 先尝试用户目录 ~/.bchess/themes/
        // 2. 再尝试内置 assets/themes/
        // 3. 默认使用 lichess
    }

    pub fn list_themes(&self) -> anyhow::Result<Vec<String>> { /* ... */ }
}
```

Run: `cargo check`
Expected: PASS

- [ ] **Step 3: 创建内置主题配置文件**

Create: `assets/themes/lichess.toml`
```toml
[board]
light_square = "#F0D9B5"
dark_square = "#B58863"
border_color = "#2D2D2D"

[highlight]
last_move = "#7B61FF40"
check = "#FF000060"
selected = "#177DDC40"

[pieces]
style = "lichess"
font_size = 48

[annotation]
arrow_color = "#15781B"
coordinates = true
coordinate_color = "#2D2D2D"

[info_bar]
show_fen = true
show_last_move = true
show_game_status = true
```

Run: `cargo check`
Expected: PASS

- [ ] **Step 4: 提交**

```bash
git add src/infrastructure/renderer/theme.rs src/infrastructure/renderer/loader.rs assets/themes/
git commit -m "feat(infrastructure): add theme system with TOML config support

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

### Task 4.4: 图片渲染器

**Files:**
- Create: `src/infrastructure/renderer/image.rs`

- [ ] **Step 1: 编写测试**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_starting_position() {
        let theme = ThemeLoader::new().load("lichess").unwrap();
        let renderer = ImageRenderer::new();
        let output = renderer.render(Board::starting(), theme.as_ref(), &RenderOptions::default()).unwrap();
        assert!(matches!(output, RenderOutput::Image(_)));
    }
}
```

Run: `cargo test image_renderer`
Expected: FAIL

- [ ] **Step 2: 实现ImageRenderer**

```rust
pub struct ImageRenderer {
    size: u32,
}

impl ImageRenderer {
    pub fn new() -> Self { Self { size: 512 } }
    pub fn render(&self, board: &Board, theme: &dyn Theme, options: &RenderOptions) -> anyhow::Result<RenderOutput> {
        // 1. 创建 512x512 RGB 图像缓冲区
        // 2. 绘制棋盘方格
        // 3. 绘制高亮
        // 4. 加载并绘制棋子PNG
        // 5. 绘制坐标
        // 6. 生成PNG并返回
    }
}
```

Run: `cargo test image_renderer`
Expected: PASS

- [ ] **Step 3: 提交**

```bash
git add src/infrastructure/renderer/image.rs src/infrastructure/renderer/mod.rs
git commit -m "feat(infrastructure): implement ImageRenderer with PNG pieces

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

### Task 4.5: 文本渲染器

**Files:**
- Create: `src/infrastructure/renderer/text.rs`

- [ ] **Step 1: 编写测试**

```rust
#[test]
fn test_render_text_board() {
    let renderer = TextRenderer;
    let output = renderer.render(Board::starting(), &LichessTheme, &RenderOptions::default()).unwrap();
    assert!(matches!(output, RenderOutput::Text(_)));
}
```

Run: `cargo test text_renderer`
Expected: FAIL

- [ ] **Step 2: 实现TextRenderer**

```rust
pub struct TextRenderer;

impl BoardRenderer for TextRenderer {
    fn render(&self, board: &Board, theme: &dyn Theme, options: &RenderOptions) -> anyhow::Result<RenderOutput> {
        // Unicode 棋子字符
        // ASCII 棋盘带坐标
        Ok(RenderOutput::Text(rendered))
    }
}
```

Run: `cargo test text_renderer`
Expected: PASS

- [ ] **Step 3: 提交**

```bash
git add src/infrastructure/renderer/text.rs
git commit -m "feat(infrastructure): implement TextRenderer with Unicode pieces

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## 阶段五：Presentation层

### Task 5.1: CLI命令定义

**Files:**
- Create: `src/presentation/cli.rs`

- [ ] **Step 1: 定义clap命令**

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "bchess")]
#[command(about = "CLI chess game with blind play and engine analysis")]
pub enum Cli {
    New(NewCmd),
    Move(MoveCmd),
    Show(ShowCmd),
    List(ListCmd),
    Resume(ResumeCmd),
    Analyze(AnalyzeCmd),
    SetEngine(SetEngineCmd),
}

#[derive(Subcommand)]
pub enum NewCmd {
    /// Create a new game
    Run {
        /// Game mode: pvp, pve, eve
        #[arg(short, long)]
        mode: Option<String>,
    }
}
```

Run: `cargo check`
Expected: PASS

- [ ] **Step 2: 提交**

```bash
git add src/presentation/cli.rs src/presentation/mod.rs
git commit -m "feat(presentation): define CLI commands with clap

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

### Task 5.2: 命令实现

**Files:**
- Create: `src/presentation/commands/new_game.rs`
- Create: `src/presentation/commands/move.rs`
- Create: `src/presentation/commands/show.rs`
- Create: `src/presentation/commands/list.rs`

- [ ] **Step 1: 实现NewGameCommand**

```rust
pub fn execute_new_game(matches: &NewCmd) -> anyhow::Result<()> {
    // 使用 inquire 进行交互式设置
    // 调用 application 层
    // 打印结果
}
```

Run: `cargo check`
Expected: PASS

- [ ] **Step 2: 实现ShowCommand（关键渲染）**

```rust
pub fn execute_show(matches: &ShowCmd, repo: &dyn GameRepository, renderer: &dyn BoardRenderer, theme: &dyn Theme) -> anyhow::Result<()> {
    let game = repo.find_by_id(&current_game_id)?
        .ok_or_else(|| anyhow!("No active game"))?;

    let options = RenderOptions {
        flip_board: matches.flip || game.player_color() == Color::Black,
        ..Default::default()
    };

    let output = renderer.render(game.board(), theme, &options)?;

    // 使用 viuer 显示图片或打印文本
    match output {
        RenderOutput::Image(bytes) => viuer::print_image(&bytes, &Default::default())?,
        RenderOutput::Text(text) => println!("{}", text),
    }

    Ok(())
}
```

Run: `cargo check`
Expected: PASS

- [ ] **Step 3: 提交**

```bash
git add src/presentation/commands/
git commit -m "feat(presentation): implement CLI commands

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

### Task 5.3: 主程序入口

**Files:**
- Create: `src/main.rs`

- [ ] **Step 1: 实现main函数**

```rust
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();
    let repo = SqliteRepository::new(get_db_path())?;
    let theme_loader = ThemeLoader::new(get_assets_dir());
    let renderer = ImageRenderer::new();  // 可根据终端能力切换

    match cli {
        Cli::New(cmd) => new_game(cmd, &repo)?,
        Cli::Move(cmd) => move_piece(cmd, &repo)?,
        Cli::Show(cmd) => show_board(cmd, &repo, &renderer, theme_loader.load("lichess")?)?,
        Cli::List(cmd) => list_games(cmd, &repo)?,
        Cli::Analyze(cmd) => analyze_board(cmd, &repo, &engine)?,
        Cli::Resume(cmd) => resume_game(cmd, &repo)?,
        Cli::SetEngine(cmd) => set_engine(cmd, &repo)?,
    }

    Ok(())
}
```

Run: `cargo build --release`
Expected: 二进制编译成功

- [ ] **Step 2: 提交**

```bash
git add src/main.rs
git commit -m "feat: wire up main entry point

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## 阶段六：集成测试与验证

### Task 6.1: 端到端测试

- [ ] **Step 1: 测试完整游戏流程**

```bash
cargo run -- new --mode pvp
cargo run -- move e4
cargo run -- show
cargo run -- move e5
cargo run -- list
```

Expected: 所有命令正常工作

- [ ] **Step 2: 测试棋盘渲染**

```bash
cargo run -- show
```

Expected: 显示512x512棋盘图片或Unicode文本棋盘

- [ ] **Step 3: 提交最终版本**

```bash
git add -A
git commit -m "feat: complete bchess MVP with all core features

Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## 附录：文件清单

```
src/
├── domain/
│   ├── mod.rs
│   ├── piece.rs
│   ├── square.rs
│   ├── board.rs
│   ├── move.rs
│   └── game.rs
├── application/
│   ├── mod.rs
│   ├── repository.rs
│   ├── new_game.rs
│   └── make_move.rs
├── infrastructure/
│   ├── mod.rs
│   ├── storage/
│   │   ├── mod.rs
│   │   └── repository.rs
│   ├── engine/
│   │   ├── mod.rs
│   │   └── uci.rs
│   └── renderer/
│       ├── mod.rs
│       ├── theme.rs
│       ├── loader.rs
│       ├── image.rs
│       └── text.rs
├── presentation/
│   ├── mod.rs
│   ├── cli.rs
│   └── commands/
│       ├── mod.rs
│       ├── new_game.rs
│       ├── move.rs
│       ├── show.rs
│       └── list.rs
└── main.rs
assets/
├── pieces/
│   └── lichess/
│       ├── wK.png, wQ.png, wR.png, wB.png, wN.png, wP.png
│       └── bK.png, bQ.png, bR.png, bB.png, bN.png, bP.png
└── themes/
    └── lichess.toml
```
