use crate::domain::{Board, Move, PieceType, Square};

/// Parsed info from a single `info` line
#[derive(Debug, Clone)]
pub struct ParsedInfo {
    pub score_cp: Option<f64>,
    pub score_mate: Option<i32>,
    pub pv: Vec<String>,
    pub depth: Option<u8>,
    pub multipv: Option<u8>,
}

/// Compute a displayable score from centipawn and mate info.
/// Centipawn scores are divided by 100.0 to get pawn units.
/// Mate scores are represented as large positive/negative values.
pub fn compute_score(score_cp: Option<f64>, score_mate: Option<i32>) -> f64 {
    match (score_cp, score_mate) {
        (_, Some(mate_in)) => {
            if mate_in > 0 {
                // Mate in N for the side to move: very positive
                10000.0 - mate_in as f64
            } else {
                // Mated in N: very negative
                -10000.0 - mate_in as f64
            }
        }
        (Some(cp), _) => cp / 100.0,
        (None, None) => 0.0,
    }
}

/// Parse a UCI move string (e.g., "e2e4" or "e7e8q") into a Move
pub fn parse_uci_move(uci: &str, _board: &Board) -> Option<Move> {
    if uci.len() < 4 {
        return None;
    }

    let from_str = &uci[0..2];
    let to_str = &uci[2..4];
    let promotion = if uci.len() > 4 {
        match uci[4..].chars().next()? {
            'q' => Some(PieceType::Queen),
            'r' => Some(PieceType::Rook),
            'b' => Some(PieceType::Bishop),
            'n' => Some(PieceType::Knight),
            _ => None,
        }
    } else {
        None
    };

    let from = Square::from_fen(from_str)?;
    let to = Square::from_fen(to_str)?;

    Some(Move::new(from, to, promotion))
}

/// Parse a sequence of UCI move strings on a given board into domain Moves
pub fn parse_pv_moves(pv_uci: &[String], initial_board: &Board) -> Vec<Move> {
    let mut board = initial_board.clone();
    let mut moves = Vec::new();

    for uci_str in pv_uci {
        if let Some(mv) = parse_uci_move(uci_str, &board) {
            board.make_move(mv.clone());
            moves.push(mv);
        } else {
            break;
        }
    }

    moves
}

/// Parse UCI info string to extract score, pv, depth, and multipv
pub fn parse_uci_info(line: &str) -> Option<ParsedInfo> {
    let mut score_cp = None;
    let mut score_mate = None;
    let mut pv = Vec::new();
    let mut depth = None;
    let mut multipv = None;

    let parts: Vec<&str> = line.split_whitespace().collect();
    let mut i = 0;

    while i < parts.len() {
        match parts[i] {
            "depth" if i + 1 < parts.len() => {
                depth = parts[i + 1].parse().ok();
                i += 1;
            }
            "multipv" if i + 1 < parts.len() => {
                multipv = parts[i + 1].parse().ok();
                i += 1;
            }
            "score" => {
                if i + 2 < parts.len() {
                    if parts[i + 1] == "cp" {
                        score_cp = parts[i + 2].parse().ok();
                        i += 2;
                    } else if parts[i + 1] == "mate" {
                        score_mate = parts[i + 2].parse().ok();
                        i += 2;
                    }
                }
            }
            "pv" => {
                pv = parts[i + 1..].iter().map(|s| s.to_string()).collect();
                break;
            }
            _ => {}
        }
        i += 1;
    }

    // We need at least a score or pv to be useful
    if score_cp.is_none() && score_mate.is_none() && pv.is_empty() {
        return None;
    }

    Some(ParsedInfo {
        score_cp,
        score_mate,
        pv,
        depth,
        multipv,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_uci_move_simple() {
        let board = Board::starting();
        let m = parse_uci_move("e2e4", &board).unwrap();
        assert_eq!(m.from(), Square::new(crate::domain::File::E, crate::domain::Rank::Two));
        assert_eq!(m.to(), Square::new(crate::domain::File::E, crate::domain::Rank::Four));
        assert_eq!(m.promotion(), None);
    }

    #[test]
    fn test_parse_uci_move_promotion() {
        let board = Board::starting();
        let m = parse_uci_move("e7e8q", &board).unwrap();
        assert_eq!(m.from(), Square::new(crate::domain::File::E, crate::domain::Rank::Seven));
        assert_eq!(m.to(), Square::new(crate::domain::File::E, crate::domain::Rank::Eight));
        assert_eq!(m.promotion(), Some(PieceType::Queen));
    }

    #[test]
    fn test_parse_uci_info_cp() {
        let info = parse_uci_info("info depth 20 seldepth 25 multipv 1 score cp 32 nodes 123456 nps 123456 pv e2e4 e7e5 g1f3").unwrap();
        assert_eq!(info.depth, Some(20));
        assert_eq!(info.multipv, Some(1));
        assert_eq!(info.score_cp, Some(32.0));
        assert_eq!(info.score_mate, None);
        assert_eq!(info.pv, vec!["e2e4", "e7e5", "g1f3"]);
    }

    #[test]
    fn test_parse_uci_info_mate() {
        let info = parse_uci_info("info depth 15 score mate 3 pv e2e4").unwrap();
        assert_eq!(info.depth, Some(15));
        assert_eq!(info.score_cp, None);
        assert_eq!(info.score_mate, Some(3));
    }

    #[test]
    fn test_compute_score_cp() {
        assert_eq!(compute_score(Some(32.0), None), 0.32);
        assert_eq!(compute_score(Some(-150.0), None), -1.5);
    }

    #[test]
    fn test_compute_score_mate() {
        // Mate in 3 for side to move
        assert_eq!(compute_score(None, Some(3)), 9997.0);
        // Mated in 5 (opponent mates in 5)
        assert_eq!(compute_score(None, Some(-5)), -9995.0);
    }
}
