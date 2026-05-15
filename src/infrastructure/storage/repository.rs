use std::path::Path;
use std::sync::Mutex;
use anyhow::Context;
use rusqlite::{Connection, params};
use crate::application::repository::GameRepository;
use crate::domain::game::{Game, GameId};
use crate::domain::{Board, Color, GameMode, GameStatus, Move, PieceType, Square};

pub struct SqliteRepository {
    conn: Mutex<Connection>,
}

impl SqliteRepository {
    pub fn new(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let conn = Connection::open(path)
            .context("failed to open database")?;
        let repo = Self { conn: Mutex::new(conn) };
        repo.init_db()?;
        Ok(repo)
    }

    fn init_db(&self) -> anyhow::Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "CREATE TABLE IF NOT EXISTS games (
                id TEXT PRIMARY KEY,
                mode TEXT NOT NULL,
                player_color TEXT NOT NULL,
                fen TEXT NOT NULL,
                history TEXT NOT NULL,
                position_history TEXT NOT NULL,
                status TEXT NOT NULL,
                initial_fen TEXT NOT NULL DEFAULT 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
            [],
        )
        .context("failed to create games table")?;
        // Migrate: add initial_fen column for older databases
        let col_exists: bool = conn
            .query_row(
                "SELECT 1 FROM pragma_table_info('games') WHERE name = 'initial_fen'",
                [],
                |_| Ok(true),
            )
            .unwrap_or(false);
        if !col_exists {
            conn.execute(
                "ALTER TABLE games ADD COLUMN initial_fen TEXT NOT NULL DEFAULT 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1'",
                [],
            )
            .context("failed to add initial_fen column")?;
        }
        Ok(())
    }

    fn game_to_row(game: &Game) -> anyhow::Result<(String, String, String, String, String, String, String, String, String, String)> {
        let mode = match game.mode() {
            GameMode::Pvp => "Pvp",
            GameMode::Pve => "Pve",
            GameMode::Eve => "Eve",
        };

        let player_color = match game.player_color() {
            Color::White => "White",
            Color::Black => "Black",
        };

        let fen = game.board().to_fen();
        let history = serialize_history(game.history());
        let position_history = serialize_position_history(game.position_history());

        let status = match game.status() {
            GameStatus::Ongoing => "Ongoing",
            GameStatus::WhiteWin => "WhiteWin",
            GameStatus::BlackWin => "BlackWin",
            GameStatus::Draw => "Draw",
        };

        let created_at = system_time_to_string(game.created_at());
        let updated_at = system_time_to_string(game.updated_at());

        Ok((
            game.id().as_str().to_string(),
            mode.to_string(),
            player_color.to_string(),
            fen,
            history,
            position_history,
            status.to_string(),
            game.initial_fen().to_string(),
            created_at,
            updated_at,
        ))
    }

    fn row_to_game(
        id: String,
        mode: String,
        player_color: String,
        fen: String,
        history: String,
        position_history: String,
        status: String,
        initial_fen: String,
        created_at: String,
        updated_at: String,
    ) -> anyhow::Result<Game> {
        let id = GameId::from_string(id);

        let mode = match mode.as_str() {
            "Pvp" => GameMode::Pvp,
            "Pve" => GameMode::Pve,
            "Eve" => GameMode::Eve,
            _ => anyhow::bail!("invalid game mode: {}", mode),
        };

        let player_color = match player_color.as_str() {
            "White" => Color::White,
            "Black" => Color::Black,
            _ => anyhow::bail!("invalid player color: {}", player_color),
        };

        let board = Board::from_fen(&fen)
            .map_err(|_| anyhow::anyhow!("failed to parse FEN: {}", fen))?;

        let history = deserialize_history(&history)?;
        let position_history = deserialize_position_history(&position_history)?;

        let status = match status.as_str() {
            "Ongoing" => GameStatus::Ongoing,
            "WhiteWin" => GameStatus::WhiteWin,
            "BlackWin" => GameStatus::BlackWin,
            "Draw" => GameStatus::Draw,
            _ => anyhow::bail!("invalid game status: {}", status),
        };

        let created_at = string_to_system_time(&created_at)?;
        let updated_at = string_to_system_time(&updated_at)?;

        Ok(Game::from_raw(
            id,
            mode,
            player_color,
            board,
            history,
            position_history,
            status,
            initial_fen,
            created_at,
            updated_at,
        ))
    }
}

impl GameRepository for SqliteRepository {
    fn save(&self, game: &Game) -> anyhow::Result<()> {
        let (id, mode, player_color, fen, history, position_history, status, initial_fen, created_at, updated_at) =
            Self::game_to_row(game)?;

        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO games (id, mode, player_color, fen, history, position_history, status, initial_fen, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![id, mode, player_color, fen, history, position_history, status, initial_fen, created_at, updated_at],
        )
        .context("failed to save game")?;

        Ok(())
    }

    fn find_by_id(&self, id: &GameId) -> anyhow::Result<Option<Game>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, mode, player_color, fen, history, position_history, status, initial_fen, created_at, updated_at FROM games WHERE id = ?1")
            .context("failed to prepare statement")?;

        let result = stmt.query_row(params![id.as_str()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, String>(8)?,
                row.get::<_, String>(9)?,
            ))
        });

        match result {
            Ok((id, mode, player_color, fen, history, position_history, status, initial_fen, created_at, updated_at)) => {
                let game = Self::row_to_game(id, mode, player_color, fen, history, position_history, status, initial_fen, created_at, updated_at)?;
                Ok(Some(game))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e).context("failed to query game"),
        }
    }

    fn find_all(&self) -> anyhow::Result<Vec<Game>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, mode, player_color, fen, history, position_history, status, initial_fen, created_at, updated_at FROM games")
            .context("failed to prepare statement")?;

        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, String>(8)?,
                row.get::<_, String>(9)?,
            ))
        })
        .context("failed to query games")?;

        let mut games = Vec::new();
        for row in rows {
            let (id, mode, player_color, fen, history, position_history, status, initial_fen, created_at, updated_at) =
                row.context("failed to read game row")?;
            let game = Self::row_to_game(id, mode, player_color, fen, history, position_history, status, initial_fen, created_at, updated_at)?;
            games.push(game);
        }

        Ok(games)
    }

    fn delete(&self, id: &GameId) -> anyhow::Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM games WHERE id = ?1",
            params![id.as_str()],
        )
        .context("failed to delete game")?;
        Ok(())
    }
}

// JSON serialization helpers

fn serialize_history(moves: &[Move]) -> String {
    let items: Vec<String> = moves
        .iter()
        .map(|m| {
            let from = m.from().to_fen();
            let to = m.to().to_fen();
            let promotion = m.promotion()
                .map(|pt| piece_type_char(pt))
                .unwrap_or("");
            if promotion.is_empty() {
                format!(r#"["{}","{}"]"#, from, to)
            } else {
                format!(r#"["{}","{}","{}"]"#, from, to, promotion)
            }
        })
        .collect();
    format!("[{}]", items.join(","))
}

fn deserialize_history(json: &str) -> anyhow::Result<Vec<Move>> {
    if json == "[]" {
        return Ok(Vec::new());
    }

    // Parse the JSON array manually
    let json = json.trim();
    if !json.starts_with('[') || !json.ends_with(']') {
        anyhow::bail!("invalid history JSON: {}", json);
    }

    let mut moves = Vec::new();
    let content = &json[1..json.len() - 1];

    if !content.is_empty() {
        let mut depth = 0;
        let mut start = 0;
        let mut in_string = false;

        for (i, c) in content.char_indices() {
            match c {
                '"' => in_string = !in_string,
                '[' if !in_string => depth += 1,
                ']' if !in_string => depth -= 1,
                ',' if !in_string && depth == 0 => {
                    let item = content[start..i].trim();
                    moves.push(parse_move_json(item)?);
                    start = i + 1;
                }
                _ => {}
            }
        }

        // Don't forget the last item
        let item = content[start..].trim();
        if !item.is_empty() {
            moves.push(parse_move_json(item)?);
        }
    }

    Ok(moves)
}

fn parse_move_json(json: &str) -> anyhow::Result<Move> {
    let json = json.trim();
    if !json.starts_with('[') || !json.ends_with(']') {
        anyhow::bail!("invalid move JSON: {}", json);
    }

    let content = &json[1..json.len() - 1];

    // Parse the array elements
    let mut elements = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    let mut in_string = false;

    for (i, c) in content.char_indices() {
        match c {
            '"' => in_string = !in_string,
            '[' if !in_string => depth += 1,
            ']' if !in_string => depth -= 1,
            ',' if !in_string && depth == 0 => {
                let element = content[start..i].trim();
                let element = strip_json_string_quotes(element);
                elements.push(element.to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    let element = content[start..].trim();
    let element = strip_json_string_quotes(element);
    elements.push(element.to_string());

    if elements.len() < 2 {
        anyhow::bail!("invalid move JSON: expected at least 2 elements, got {}", elements.len());
    }

    let from = Square::from_fen(&elements[0])
        .ok_or_else(|| anyhow::anyhow!("invalid from square: {}", elements[0]))?;
    let to = Square::from_fen(&elements[1])
        .ok_or_else(|| anyhow::anyhow!("invalid to square: {}", elements[1]))?;

    let promotion = if elements.len() > 2 && !elements[2].is_empty() {
        Some(char_to_piece_type(elements[2].chars().next().unwrap())?)
    } else {
        None
    };

    Ok(Move::new(from, to, promotion))
}

fn piece_type_char(pt: PieceType) -> &'static str {
    match pt {
        PieceType::King => "K",
        PieceType::Queen => "Q",
        PieceType::Rook => "R",
        PieceType::Bishop => "B",
        PieceType::Knight => "N",
        PieceType::Pawn => "P",
    }
}

fn char_to_piece_type(c: char) -> anyhow::Result<PieceType> {
    match c {
        'K' => Ok(PieceType::King),
        'Q' => Ok(PieceType::Queen),
        'R' => Ok(PieceType::Rook),
        'B' => Ok(PieceType::Bishop),
        'N' => Ok(PieceType::Knight),
        'P' => Ok(PieceType::Pawn),
        _ => anyhow::bail!("invalid piece type char: {}", c),
    }
}

fn strip_json_string_quotes(s: &str) -> &str {
    if s.starts_with('"') && s.ends_with('"') {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

fn serialize_position_history(positions: &[String]) -> String {
    let items: Vec<String> = positions
        .iter()
        .map(|p| format!(r#""{}""#, p))
        .collect();
    format!("[{}]", items.join(","))
}

fn deserialize_position_history(json: &str) -> anyhow::Result<Vec<String>> {
    if json == "[]" {
        return Ok(Vec::new());
    }

    let json = json.trim();
    if !json.starts_with('[') || !json.ends_with(']') {
        anyhow::bail!("invalid position_history JSON: {}", json);
    }

    let mut positions = Vec::new();
    let content = &json[1..json.len() - 1];

    if !content.is_empty() {
        let mut depth = 0;
        let mut start = 0;
        let mut in_string = false;

        for (i, c) in content.char_indices() {
            match c {
                '"' => in_string = !in_string,
                '[' if !in_string => depth += 1,
                ']' if !in_string => depth -= 1,
                ',' if !in_string && depth == 0 => {
                    let item = content[start..i].trim();
                    if item.starts_with('"') && item.ends_with('"') {
                        positions.push(item[1..item.len() - 1].to_string());
                    }
                    start = i + 1;
                }
                _ => {}
            }
        }

        // Don't forget the last item
        let item = content[start..].trim();
        if item.starts_with('"') && item.ends_with('"') {
            positions.push(item[1..item.len() - 1].to_string());
        }
    }

    Ok(positions)
}

fn system_time_to_string(time: std::time::SystemTime) -> String {
    let duration = time
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    format!("{}.{:09}Z", duration.as_secs(), duration.subsec_nanos())
}

fn string_to_system_time(s: &str) -> anyhow::Result<std::time::SystemTime> {
    let s = s.trim();
    let s = s.strip_suffix('Z').unwrap_or(s);
    let (secs_str, nanos_str) = if let Some(pos) = s.find('.') {
        (&s[..pos], &s[pos + 1..])
    } else {
        anyhow::bail!("invalid timestamp format: {}", s);
    };

    let secs: u64 = secs_str.parse()
        .map_err(|_| anyhow::anyhow!("invalid secs: {}", secs_str))?;
    let nanos: u32 = nanos_str.parse()
        .map_err(|_| anyhow::anyhow!("invalid nanos: {}", nanos_str))?;

    let duration = std::time::Duration::new(secs, nanos);
    Ok(std::time::UNIX_EPOCH + duration)
}
