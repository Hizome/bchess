use std::io::{self, BufRead};
use std::time::SystemTime;
use crate::domain::{Board, Color, Move};
use crate::domain::game::{Game, GameId, GameMode};

/// Parse a PGN file and return (moves, initial_fen, result)
/// initial_fen is None if standard starting position
pub fn parse_pgn<R: BufRead>(reader: R) -> anyhow::Result<(Vec<Move>, Option<String>, String)> {
    let lines: Vec<String> = reader.lines().collect::<Result<Vec<_>, _>>()?;
    
    let mut tags = std::collections::HashMap::new();
    let mut in_tags = true;
    let mut movetext_lines = Vec::new();
    
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            in_tags = false;
            continue;
        }
        if in_tags && trimmed.starts_with('[') && trimmed.ends_with(']') {
            // Parse tag like [Event "Casual Game"]
            let inner = &trimmed[1..trimmed.len()-1];
            if let Some(space_pos) = inner.find(' ') {
                let key = inner[..space_pos].to_string();
                let val = inner[space_pos+1..].trim().trim_matches('"').to_string();
                tags.insert(key, val);
            }
        } else {
            in_tags = false;
            movetext_lines.push(trimmed.to_string());
        }
    }
    
    let initial_fen = tags.get("FEN").cloned();
    let result = tags.get("Result").cloned().unwrap_or_else(|| "*".to_string());
    
    // Parse movetext
    let movetext = movetext_lines.join(" ");
    let moves = parse_movetext(&movetext, initial_fen.as_deref())?;
    
    Ok((moves, initial_fen, result))
}

/// Parse movetext string into a list of moves
fn parse_movetext(text: &str, initial_fen: Option<&str>) -> anyhow::Result<Vec<Move>> {
    let mut board = if let Some(fen) = initial_fen {
        Board::from_fen(fen).map_err(|_| anyhow::anyhow!("invalid FEN in PGN"))?
    } else {
        Board::starting()
    };
    
    let mut moves = Vec::new();
    
    // Tokenize: split by whitespace
    let tokens: Vec<&str> = text.split_whitespace().collect();
    
    for token in tokens {
        // Skip move numbers like "1.", "1...", "12."
        if token.ends_with('.') || token.ends_with("...") {
            continue;
        }
        // Skip result tokens
        if token == "*" || token == "1-0" || token == "0-1" || token == "1/2-1/2" {
            continue;
        }
        // Skip comments { ... }
        if token.starts_with('{') || token.ends_with('}') {
            continue;
        }
        // Skip variations ( ... )
        if token.starts_with('(') || token.ends_with(')') {
            continue;
        }
        // Skip NAGs like $1, $2, !, ?, !!, ??, !?, ?!
        if token.starts_with('$') || token == "!" || token == "?" || token == "!!" || token == "??" || token == "!?" || token == "?!" {
            continue;
        }
        
        // Try to parse as SAN move
        match Move::from_san(token, &board) {
            Ok(mv) => {
                board.make_move(mv.clone());
                moves.push(mv);
            }
            Err(_) => {
                // Try stripping trailing punctuation again
                let cleaned = token.trim_end_matches('+').trim_end_matches('#');
                if cleaned != token {
                    match Move::from_san(cleaned, &board) {
                        Ok(mv) => {
                            board.make_move(mv.clone());
                            moves.push(mv);
                        }
                        Err(_) => {
                            // Could be a stray token, skip it
                            continue;
                        }
                    }
                } else {
                    continue;
                }
            }
        }
    }
    
    Ok(moves)
}

/// Generate PGN output for a game
pub fn generate_pgn(game: &Game, white_name: &str, black_name: &str, event: &str) -> String {
    let mut output = String::new();
    
    // Tags
    let date = system_time_to_date(game.created_at());
    let result_str = match game.status() {
        crate::domain::game::GameStatus::Ongoing => "*",
        crate::domain::game::GameStatus::WhiteWin => "1-0",
        crate::domain::game::GameStatus::BlackWin => "0-1",
        crate::domain::game::GameStatus::Draw => "1/2-1/2",
    };
    
    output.push_str(&format!("[Event \"{}\"]\n", event));
    output.push_str(&format!("[Site \"?\"]\n"));
    output.push_str(&format!("[Date \"{}\"]\n", date));
    output.push_str(&format!("[Round \"?\"]\n"));
    output.push_str(&format!("[White \"{}\"]\n", white_name));
    output.push_str(&format!("[Black \"{}\"]\n", black_name));
    output.push_str(&format!("[Result \"{}\"]\n", result_str));
    
    // Include FEN tag if non-standard starting position
    let starting_fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    if game.initial_fen() != starting_fen {
        output.push_str(&format!("[SetUp \"1\"]\n"));
        output.push_str(&format!("[FEN \"{}\"]\n", game.initial_fen()));
    }
    
    output.push('\n');
    
    // Movetext
    let mut board = Board::from_fen(game.initial_fen())
        .unwrap_or_else(|_| Board::starting());
    let mut move_num = board.fullmove_number();
    let mut is_white = board.side_to_move() == Color::White;
    
    let history = game.history();
    let mut line = String::new();
    
    for (i, mv) in history.iter().enumerate() {
        let san = mv.to_san(&board);
        
        if is_white {
            if i > 0 {
                line.push(' ');
            }
            line.push_str(&format!("{}. {}", move_num, san));
        } else {
            line.push(' ');
            line.push_str(&san);
        }
        
        board.make_move(mv.clone());
        is_white = !is_white;
        if is_white {
            move_num += 1;
        }
        
        // Wrap lines at ~80 chars
        if line.len() > 70 {
            output.push_str(&line);
            output.push('\n');
            line.clear();
        }
    }
    
    if !line.is_empty() {
        output.push_str(&line);
    }
    
    // Add result
    if !line.is_empty() && !output.ends_with('\n') {
        output.push(' ');
    }
    output.push_str(result_str);
    output.push('\n');
    
    output
}

/// Create a Game from parsed PGN data
pub fn game_from_pgn(
    moves: Vec<Move>,
    initial_fen: Option<String>,
    mode: GameMode,
    player_color: Color,
) -> anyhow::Result<Game> {
    let fen = initial_fen.unwrap_or_else(|| Board::starting().to_fen());
    let mut game = Game::from_fen(mode, player_color, fen);
    
    for mv in moves {
        game.make_move(mv)?;
    }
    
    Ok(game)
}

fn system_time_to_date(time: SystemTime) -> String {
    let duration = time.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    let secs = duration.as_secs();
    
    // Very rough date calculation from seconds since epoch
    let days_since_epoch = secs / 86400;
    let year = 1970 + days_since_epoch / 365;
    let day_of_year = days_since_epoch % 365;
    
    // Approximate month (ignores leap years, good enough for PGN)
    let days_in_month = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut month = 1;
    let mut day = day_of_year;
    for dim in days_in_month.iter() {
        if day < *dim {
            break;
        }
        day -= *dim;
        month += 1;
    }
    
    format!("{:04}.{:02}.{:02}", year, month, day + 1)
}
