# bchess CLI 项目架构设计

## 状态：已批准

## 一、技术选型

| 组件 | 选择 | 理由 |
|------|------|------|
| 语言 | Rust 1.70+ | PRD要求 |
| CLI框架 | clap 4.5 | 主流，类型安全 |
| 交互提示 | inquire | PRD要求 |
| 棋类规则 | chess 0.4 | Rust主流棋类库 |
| 图片渲染 | image 0.25 | PNG图片加载 |
| 终端显示 | viuer | 支持inline图片 |
| 数据库 | SQLite (rusqlite) | 多游戏管理，数据稳健 |
| 日志 | tracing + tracing-subscriber | 结构化日志 |
| 错误处理 | anyhow + thiserror | Rust最佳实践 |
| 主题配置 | toml | TOML解析 |

## 二、整体架构

```
src/
├── domain/           # 纯 chess 逻辑，无外部依赖
│   ├── mod.rs
│   ├── piece.rs      # 棋子、颜色、类型
│   ├── board.rs      # 棋盘状态（FEN）
│   ├── move.rs       # 走法表示与验证（SAN/LAN）
│   └── game.rs       # 游戏状态实体
├── application/      # 用例层，组合domain逻辑
│   ├── mod.rs
│   ├── new_game.rs   # 创建游戏
│   ├── make_move.rs  # 执行走法
│   └── analyze.rs    # 引擎分析
├── infrastructure/  # 外部适配器
│   ├── mod.rs
│   ├── storage/      # SQLite持久化
│   │   ├── mod.rs
│   │   └── repository.rs
│   ├── engine/       # UCI引擎异步通信
│   │   ├── mod.rs
│   │   └── uci.rs
│   └── renderer/    # 渲染器trait及实现
│       ├── mod.rs
│       ├── image.rs # 图片渲染（image + rusttype）
│       └── text.rs  # 文本渲染（Unicode ASCII）
├── presentation/   # CLI入口
│   ├── mod.rs
│   ├── cli.rs      # clap命令定义
│   └── commands/   # 各命令实现
└── main.rs
```

**依赖方向**：`presentation` → `application` → `domain` → 无外部依赖
`infrastructure` 实现 `application` 定义的接口

## 三、核心Trait设计

### 3.1 Storage Trait

```rust
pub trait GameRepository: Send + Sync {
    fn save(&self, game: &Game) -> Result<()>;
    fn find_by_id(&self, id: &GameId) -> Result<Option<Game>>;
    fn find_all(&self) -> Result<Vec<Game>>;
    fn delete(&self, id: &GameId) -> Result<()>;
}
```

### 3.2 Engine Trait

```rust
pub trait UciEngine: Send + Sync {
    fn analyze(&self, fen: &str, depth: u8) -> Result<AnalysisResult>;
    fn calculate_best_move(&self, fen: &str, depth: u8) -> Result<Move>;
    fn is_ready(&self) -> bool;
}
```

### 3.3 Renderer Trait

```rust
pub trait BoardRenderer: Send + Sync {
    fn render(&self, board: &Board, theme: &dyn Theme, options: &RenderOptions) -> Result<RenderOutput>;
}

pub enum RenderOutput {
    Image(Vec<u8>),  // PNG bytes
    Text(String),     // Unicode/ASCII
}

pub struct RenderOptions {
    pub flip_board: bool,           // 是否翻转棋盘
    pub show_coordinates: bool,
    pub highlight_last_move: bool,
    pub highlight_check: bool,
    pub show_arrow: Option<SquarePair>,  // 可选箭头
}
```
```

## 四、数据模型

### 4.1 Game（领域实体）

```rust
pub struct Game {
    pub id: GameId,           // 8位UUID
    pub mode: GameMode,       // PVP | PVE | EVE
    pub player_color: Color,  // 用户颜色
    pub board: Board,         // 当前棋盘状态
    pub history: Vec<Move>,   // 走法历史（SAN）
    pub status: GameStatus,   // Ongoing | WhiteWin | BlackWin | Draw
    pub created_at: DateTime,
    pub updated_at: DateTime,
}
```

### 4.2 数据库Schema（SQLite）

```sql
CREATE TABLE games (
    id TEXT PRIMARY KEY,
    mode TEXT NOT NULL,
    player_color TEXT NOT NULL,
    fen TEXT NOT NULL,
    history TEXT NOT NULL,      -- JSON数组
    status TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE config (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
```

## 五、异步引擎架构

```
┌─────────────────────────────────────────────────────────────┐
│                        Main Thread                          │
│  ┌─────────────┐    ┌──────────────┐    ┌────────────────┐  │
│  │ CLI Command │───▶│ Application  │───▶│ UciEngineProxy │  │
│  └─────────────┘    │    Layer     │    │   (mpsc tx)    │  │
└─────────────────────┴──────────────┴────┴───────┬────────┘
                                                  │ spawn
                    ┌────────────────────────────▼────────┐
                    │          Engine Actor               │
                    │  ┌─────────┐    ┌───────────────┐  │
                    │  │  State  │───▶│ Message Loop  │  │
                    │  │ Machine │◀───│  (stdin/stdout)│  │
                    │  └─────────┘    └───────────────┘  │
                    └─────────────────────────────────────┘
```

**状态机**：Idle → Ready → Thinking → Idle

## 六、渲染器实现路径

### 阶段一（文本渲染）
- 使用Unicode棋子字符（♔♕♖♗♘♇等）
- ASCII棋盘带坐标

### 阶段二（图片渲染）
- 512x512 PNG棋盘
- rusttype渲染Unicode棋子
- 高亮最后一步、将军状态

## 六（二）、主题系统架构

### 资源目录结构
```
assets/
├── pieces/                    # 棋子PNG图片
│   ├── lichess/              # lichess主题棋子
│   │   ├── wK.png            # 白王
│   │   ├── wQ.png            # 白后
│   │   ├── wR.png            # 白车
│   │   ├── wB.png            # 白象
│   │   ├── wN.png            # 白马
│   │   ├── wP.png            # 白兵
│   │   ├── bK.png            # 黑王
│   │   ├── bQ.png            # 黑后
│   │   ├── bR.png            # 黑车
│   │   ├── bB.png            # 黑象
│   │   ├── bN.png            # 黑马
│   │   └── bP.png            # 黑兵
│   └── classic/              # classic主题棋子
│       └── ...
└── themes/                    # 主题配置（TOML）
    ├── lichess.toml          # lichess主题
    ├── classic.toml          # 经典主题
    └── modern.toml           # 现代主题
```

### 主题配置格式（TOML）
```toml
[board]
light_square = "#F0D9B5"      # 浅色方格
dark_square = "#B58863"       # 深色方格
border_color = "#2D2D2D"      # 边框颜色

[highlight]
last_move = "#7B61FF40"      # 最后一步高亮（半透明紫色）
check = "#FF000060"          # 将军高亮（半透明红色）
selected = "#177DDC40"       # 选中方格（半透明蓝色）

[pieces]
style = "lichess"             # 棋子风格目录名
font_size = 48               # 文字模式下字体大小

[annotation]
arrow_color = "#15781B"       # 箭头颜色
coordinates = true           # 是否显示坐标
coordinate_color = "#2D2D2D" # 坐标颜色

[info_bar]
show_fen = true
show_last_move = true
show_game_status = true
```

### Theme Trait设计
```rust
pub trait Theme: Send + Sync {
    fn name(&self) -> &str;
    fn board_colors(&self) -> BoardColors;
    fn highlight_colors(&self) -> HighlightColors;
    fn piece_images(&self) -> &PieceImages;  // 路径到PNG文件
    fn annotation_options(&self) -> AnnotationOptions;
}

pub struct PieceImages {
    pub white_king: PathBuf,
    pub white_queen: PathBuf,
    pub white_rook: PathBuf,
    pub white_bishop: PathBuf,
    pub white_knight: PathBuf,
    pub white_pawn: PathBuf,
    pub black_king: PathBuf,
    pub black_queen: PathBuf,
    pub black_rook: PathBuf,
    pub black_bishop: PathBuf,
    pub black_knight: PathBuf,
    pub black_pawn: PathBuf,
}
```

### 主题加载器
```rust
pub struct ThemeLoader {
    assets_dir: PathBuf,
}

impl ThemeLoader {
    pub fn load(&self, name: &str) -> Result<Box<dyn Theme>>;
    pub fn list_themes(&self) -> Result<Vec<String>>;
    pub fn reload(&self) -> Result<()>;  // 热重载支持
}
```

### 主题优先级
1. 用户自定义主题（`~/.bchess/themes/`）
2. 内置主题（`assets/themes/`）
3. 默认主题（lichess）

## 七、错误处理策略

```rust
// 领域层 - 使用 thiserror 定义精确错误
#[derive(Error, Debug)]
pub enum GameError {
    #[error("Invalid move: {0}")]
    InvalidMove(String),
    #[error("Not your turn")]
    NotYourTurn,
    #[error("Game is over: {0}")]
    GameOver(GameResult),
}

// 应用层 - 使用 anyhow 处理可组合错误
pub type Result<T> = std::result::Result<T, anyhow::Error>;
```

## 八、测试策略（TDD）

```
domain/          → 纯单元测试，无mock
application/     → 单元测试 + mock repository/engine
infrastructure/ → 集成测试（真实SQLite、真实引擎）
presentation/   → 命令行集成测试
```

## 九、项目初始化命令

```bash
cargo init --name bchess
cargo add clap@4.5 inquire chess uci image viuer rusqlite anyhow thiserror tracing tracing-subscriber tokio toml
cargo add --dev tempfile  # for testing
```

## 十、静态资源

项目自带内置主题和棋子图片，放在 `assets/` 目录下：
- 用户可自定义添加主题到 `~/.bchess/themes/`
- 用户可自定义棋子图片到 `~/.bchess/pieces/<theme>/`
