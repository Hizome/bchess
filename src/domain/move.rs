use crate::domain::board::Board;
use crate::domain::{Color, File, Piece, PieceType, Rank, Square};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    from: Square,
    to: Square,
    promotion: Option<PieceType>,
}

impl Move {
    pub fn new(from: Square, to: Square, promotion: Option<PieceType>) -> Self {
        Self { from, to, promotion }
    }

    pub fn from_san(san: &str, board: &Board) -> Result<Self, ParseSanError> {
        // Handle castling
        if san == "O-O" || san == "O-O-O" {
            return Err(ParseSanError);
        }

        // Simple pawn move parsing: e4, e5, etc.
        // Format: target square only for pawn moves
        if san.len() == 2 {
            let to = Square::from_fen(san).ok_or(ParseSanError)?;
            let file = Self::file_from_index(to.file_index());
            // For a pawn move, we need to find the pawn that can move to this square
            // Pawns move forward (up for white, down for black)
            let from = match board.side_to_move() {
                Color::White => {
                    // White pawns move from lower ranks to higher ranks
                    let rank_idx = to.rank_index();
                    if rank_idx == 3 {
                        // Could be from rank 2 (one square) or rank 1 (two squares)
                        let from_sq_two = Square::new(file, Rank::Two);
                        if board.piece_at(from_sq_two) == Some(Piece::WhitePawn) {
                            from_sq_two
                        } else {
                            let from_sq_one = Square::new(file, Rank::Three);
                            if board.piece_at(from_sq_one) == Some(Piece::WhitePawn) {
                                from_sq_one
                            } else {
                                return Err(ParseSanError);
                            }
                        }
                    } else if rank_idx > 0 && rank_idx < 7 {
                        // One square move
                        let from_rank = Self::rank_from_index(rank_idx - 1);
                        let from_sq = Square::new(file, from_rank);
                        if board.piece_at(from_sq) == Some(Piece::WhitePawn) {
                            from_sq
                        } else {
                            return Err(ParseSanError);
                        }
                    } else {
                        return Err(ParseSanError);
                    }
                }
                Color::Black => {
                    // Black pawns move from higher to lower ranks
                    let rank_idx = to.rank_index();
                    if rank_idx == 4 {
                        // Could be from rank 5 (one square) or rank 6 (two squares)
                        let from_sq_five = Square::new(file, Rank::Five);
                        if board.piece_at(from_sq_five) == Some(Piece::BlackPawn) {
                            from_sq_five
                        } else {
                            let from_sq_six = Square::new(file, Rank::Six);
                            if board.piece_at(from_sq_six) == Some(Piece::BlackPawn) {
                                from_sq_six
                            } else {
                                return Err(ParseSanError);
                            }
                        }
                    } else if rank_idx > 0 && rank_idx < 7 {
                        let from_rank = Self::rank_from_index(rank_idx + 1);
                        let from_sq = Square::new(file, from_rank);
                        if board.piece_at(from_sq) == Some(Piece::BlackPawn) {
                            from_sq
                        } else {
                            return Err(ParseSanError);
                        }
                    } else {
                        return Err(ParseSanError);
                    }
                }
            };
            return Ok(Move::new(from, to, None));
        }

        // TODO: Handle other move types (piece moves, captures, promotions, check, etc.)
        Err(ParseSanError)
    }

    fn file_from_index(idx: usize) -> File {
        match idx {
            0 => File::A,
            1 => File::B,
            2 => File::C,
            3 => File::D,
            4 => File::E,
            5 => File::F,
            6 => File::G,
            7 => File::H,
            _ => File::A, // unreachable
        }
    }

    fn rank_from_index(idx: usize) -> Rank {
        match idx {
            0 => Rank::One,
            1 => Rank::Two,
            2 => Rank::Three,
            3 => Rank::Four,
            4 => Rank::Five,
            5 => Rank::Six,
            6 => Rank::Seven,
            7 => Rank::Eight,
            _ => Rank::One, // unreachable
        }
    }

    pub fn to_san(&self, board: &Board) -> String {
        // Simple pawn move: just target square
        // For non-pawns, we'd need to include the piece letter
        // For now, just return the target square
        let _board = board; // suppress unused warning
        self.to.to_fen()
    }

    pub fn from(&self) -> Square {
        self.from
    }

    pub fn to(&self) -> Square {
        self.to
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseSanError;

impl std::fmt::Display for ParseSanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failed to parse SAN string")
    }
}

impl std::error::Error for ParseSanError {}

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
