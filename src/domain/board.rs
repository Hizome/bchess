use crate::domain::{Color, File, Piece, Rank, Square};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    squares: [[Option<Piece>; 8]; 8],
    side_to_move: Color,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CastlingRights {
    white_kingside: bool,
    white_queenside: bool,
    black_kingside: bool,
    black_queenside: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseFenError;

impl Board {
    pub fn starting() -> Self {
        // Create empty board
        let squares: [[Option<Piece>; 8]; 8] = [[None; 8]; 8];

        let mut board = Board {
            squares,
            side_to_move: Color::White,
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
        if parts.len() < 2 {
            return Err(ParseFenError);
        }

        let side_to_move = match parts[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err(ParseFenError),
        };

        // For now, just return a basic board with the correct side to move
        // Full FEN parsing will be implemented later
        let squares: [[Option<Piece>; 8]; 8] = [[None; 8]; 8];
        Ok(Board {
            squares,
            side_to_move,
        })
    }

    pub fn to_fen(&self) -> String {
        String::new()
    }

    pub fn piece_at(&self, sq: Square) -> Option<Piece> {
        self.squares[sq.rank_index()][sq.file_index()]
    }

    pub fn side_to_move(&self) -> Color {
        self.side_to_move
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
        let board = Board::from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1").unwrap();
        assert_eq!(board.side_to_move(), Color::Black);
    }
}
