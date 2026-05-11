use crate::domain::{Color, File, Piece, Rank, Square};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    squares: [[Option<Piece>; 8]; 8],
    side_to_move: Color,
    castling_rights: CastlingRights,
    en_passant_square: Option<Square>,
    halfmove_clock: u32,
    fullmove_number: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CastlingRights {
    white_kingside: bool,
    white_queenside: bool,
    black_kingside: bool,
    black_queenside: bool,
}

impl CastlingRights {
    pub fn new() -> Self {
        CastlingRights {
            white_kingside: true,
            white_queenside: true,
            black_kingside: true,
            black_queenside: true,
        }
    }

    pub fn to_fen(&self) -> String {
        let mut s = String::new();
        if self.white_kingside {
            s.push('K');
        }
        if self.white_queenside {
            s.push('Q');
        }
        if self.black_kingside {
            s.push('k');
        }
        if self.black_queenside {
            s.push('q');
        }
        if s.is_empty() {
            s.push('-');
        }
        s
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseFenError;

impl std::fmt::Display for ParseFenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failed to parse FEN string")
    }
}

impl std::error::Error for ParseFenError {}

impl Board {
    pub fn starting() -> Self {
        // Create empty board
        let squares: [[Option<Piece>; 8]; 8] = [[None; 8]; 8];

        let mut board = Board {
            squares,
            side_to_move: Color::White,
            castling_rights: CastlingRights::new(),
            en_passant_square: None,
            halfmove_clock: 0,
            fullmove_number: 1,
        };

        // Set up white pieces (rank 1)
        board.squares[0][0] = Some(Piece::WhiteRook);
        board.squares[0][1] = Some(Piece::WhiteKnight);
        board.squares[0][2] = Some(Piece::WhiteBishop);
        board.squares[0][3] = Some(Piece::WhiteQueen);
        board.squares[0][4] = Some(Piece::WhiteKing);
        board.squares[0][5] = Some(Piece::WhiteBishop);
        board.squares[0][6] = Some(Piece::WhiteKnight);
        board.squares[0][7] = Some(Piece::WhiteRook);

        // Set up white pawns (rank 2)
        for file in 0..8 {
            board.squares[1][file] = Some(Piece::WhitePawn);
        }

        // Set up black pieces (rank 8)
        board.squares[7][0] = Some(Piece::BlackRook);
        board.squares[7][1] = Some(Piece::BlackKnight);
        board.squares[7][2] = Some(Piece::BlackBishop);
        board.squares[7][3] = Some(Piece::BlackQueen);
        board.squares[7][4] = Some(Piece::BlackKing);
        board.squares[7][5] = Some(Piece::BlackBishop);
        board.squares[7][6] = Some(Piece::BlackKnight);
        board.squares[7][7] = Some(Piece::BlackRook);

        // Set up black pawns (rank 7)
        for file in 0..8 {
            board.squares[6][file] = Some(Piece::BlackPawn);
        }

        board
    }

    pub fn from_fen(fen: &str) -> Result<Self, ParseFenError> {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() < 6 {
            return Err(ParseFenError);
        }

        // Parse piece placement (1st field)
        let ranks: Vec<&str> = parts[0].split('/').collect();
        if ranks.len() != 8 {
            return Err(ParseFenError);
        }

        let mut squares: [[Option<Piece>; 8]; 8] = [[None; 8]; 8];

        // FEN goes from rank 8 to rank 1, but our array is rank 0 (One) to rank 7 (Eight)
        for (rank_idx, rank_str) in ranks.iter().enumerate() {
            // rank_idx 0 = FEN rank 8 = squares[7]
            // rank_idx 7 = FEN rank 1 = squares[0]
            let board_rank = 7 - rank_idx;
            let mut file_idx = 0;

            for c in rank_str.chars() {
                if file_idx >= 8 {
                    return Err(ParseFenError);
                }
                if let Some(digit) = c.to_digit(10) {
                    file_idx += digit as usize;
                } else if let Some(piece) = Piece::from_fen_char(c) {
                    squares[board_rank][file_idx] = Some(piece);
                    file_idx += 1;
                } else {
                    return Err(ParseFenError);
                }
            }

            if file_idx != 8 {
                return Err(ParseFenError);
            }
        }

        // Parse side to move (2nd field)
        let side_to_move = match parts[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err(ParseFenError),
        };

        // Parse castling rights (3rd field)
        let mut castling_rights = CastlingRights::new();
        if parts[2] != "-" {
            castling_rights.white_kingside = parts[2].contains('K');
            castling_rights.white_queenside = parts[2].contains('Q');
            castling_rights.black_kingside = parts[2].contains('k');
            castling_rights.black_queenside = parts[2].contains('q');
        } else {
            castling_rights.white_kingside = false;
            castling_rights.white_queenside = false;
            castling_rights.black_kingside = false;
            castling_rights.black_queenside = false;
        }

        // Parse en passant square (4th field)
        let en_passant_square = if parts[3] == "-" {
            None
        } else {
            Square::from_fen(parts[3])
        };

        // Parse halfmove clock (5th field)
        let halfmove_clock: u32 = parts[4].parse().unwrap_or(0);

        // Parse fullmove number (6th field)
        let fullmove_number: u32 = parts[5].parse().unwrap_or(1);

        Ok(Board {
            squares,
            side_to_move,
            castling_rights,
            en_passant_square,
            halfmove_clock,
            fullmove_number,
        })
    }

    pub fn to_fen(&self) -> String {
        // Piece placement (ranks 8 to 1)
        let mut placement = String::new();
        for rank in (0..8).rev() {
            let mut empty_count = 0;
            for file in 0..8 {
                match self.squares[rank][file] {
                    Some(piece) => {
                        if empty_count > 0 {
                            placement.push_str(&empty_count.to_string());
                            empty_count = 0;
                        }
                        placement.push(piece.to_fen_char());
                    }
                    None => {
                        empty_count += 1;
                    }
                }
            }
            if empty_count > 0 {
                placement.push_str(&empty_count.to_string());
            }
            if rank > 0 {
                placement.push('/');
            }
        }

        // Side to move
        let stm = match self.side_to_move {
            Color::White => "w",
            Color::Black => "b",
        };

        // Castling rights
        let castling = self.castling_rights.to_fen();

        // En passant square
        let en_passant = match self.en_passant_square {
            Some(sq) => sq.to_fen(),
            None => String::from("-"),
        };

        format!(
            "{} {} {} {} {} {}",
            placement, stm, castling, en_passant, self.halfmove_clock, self.fullmove_number
        )
    }

    pub fn piece_at(&self, sq: Square) -> Option<Piece> {
        self.squares[sq.rank_index()][sq.file_index()]
    }

    pub fn side_to_move(&self) -> Color {
        self.side_to_move
    }

    pub fn castling_rights(&self) -> &CastlingRights {
        &self.castling_rights
    }

    pub fn en_passant_square(&self) -> Option<Square> {
        self.en_passant_square
    }

    pub fn halfmove_clock(&self) -> u32 {
        self.halfmove_clock
    }

    pub fn fullmove_number(&self) -> u32 {
        self.fullmove_number
    }
}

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
        let fen = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";
        let board = Board::from_fen(fen).unwrap();
        assert_eq!(board.to_fen(), fen);
    }

    #[test]
    fn test_starting_fen() {
        let board = Board::starting();
        assert_eq!(board.to_fen(), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    }
}
