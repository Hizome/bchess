# bchess CLI 项目架构设计

## 状态：已批准

## 一、技术选型

| 组件 | 选择 | 理由 |
|------|------|------|
| 语言 | Rust 1.70+ | PRD要求 |
| CLI框架 | clap 4.5 | 主流，类型安全 |
| 交互提示 | inquire | PRD要求 |
| 棋类规则 | chess 0.4 | Rust主流棋类库 |
| 图片渲染 | image 0.25 + rusttype | 高质量Unicode棋子渲染 |
| 终端显示 | viuer | 支持inline图片 |
| 数据库 | SQLite (rusqlite) | 多游戏管理，数据稳健 |
| 日志 | tracing + tracing-subscriber | 结构化日志 |
| 错误处理 | anyhow + thiserror | Rust最佳实践 |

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
    fn render(&self, board: &Board, options: &RenderOptions) -> Result<RenderOutput>;
}

pub enum RenderOutput {
    Image(Vec<u8>),  // PNG bytes
    Text(String),     // Unicode/ASCII
}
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
cargo add clap@4.5 inquire chess uci image rusttype viuer rusqlite anyhow thiserror tracing tracing-subscriber tokio
cargo add --dev tempfile  # for testing
```
