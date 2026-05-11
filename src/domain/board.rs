use crate::domain::r#move::Move;
use crate::domain::{Color, File, Piece, PieceType, Rank, Square};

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

    /// Returns a position key for repetition detection.
    /// This is the FEN without halfmove clock and fullmove number.
    pub fn position_key(&self) -> String {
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

        // Position key excludes halfmove clock and fullmove number
        format!("{} {} {} {}", placement, stm, castling, en_passant)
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

    pub fn make_move(&mut self, m: Move) {
        let from = m.from();
        let to = m.to();
        let promotion = m.promotion();

        // Get the piece at the from square
        let piece = self.squares[from.rank_index()][from.file_index()].take();

        if let Some(mut piece) = piece {
            // Handle promotion
            if let Some(promotion_piece) = promotion {
                piece = match (piece.who(), promotion_piece) {
                    (Color::White, PieceType::Queen) => Piece::WhiteQueen,
                    (Color::White, PieceType::Rook) => Piece::WhiteRook,
                    (Color::White, PieceType::Bishop) => Piece::WhiteBishop,
                    (Color::White, PieceType::Knight) => Piece::WhiteKnight,
                    (Color::Black, PieceType::Queen) => Piece::BlackQueen,
                    (Color::Black, PieceType::Rook) => Piece::BlackRook,
                    (Color::Black, PieceType::Bishop) => Piece::BlackBishop,
                    (Color::Black, PieceType::Knight) => Piece::BlackKnight,
                    _ => piece,
                };
            }

            // Handle castling - move the rook
            if piece.piece_type() == PieceType::King {
                let from_file = from.file_index();
                let to_file = to.file_index();
                if (from_file == 4 && to_file == 6) || (from_file == 4 && to_file == 2) {
                    // Kingside or queenside castling
                    let rook_from_file = if to_file == 6 { 7 } else { 0 };
                    let rook_to_file = if to_file == 6 { 5 } else { 3 };
                    let rank = from.rank_index();
                    let rook = self.squares[rank][rook_from_file].take();
                    if let Some(rook_piece) = rook {
                        self.squares[rank][rook_to_file] = Some(rook_piece);
                    }
                }
            }

            // Place the piece on the destination square
            self.squares[to.rank_index()][to.file_index()] = Some(piece);
        }

        // Handle en passant capture
        if piece.map_or(false, |p| p.piece_type() == PieceType::Pawn) {
            let from_file = from.file_index();
            let to_file = to.file_index();
            if from_file != to_file && self.squares[to.rank_index()][to_file].is_none() {
                // This was an en passant capture - remove the captured pawn
                let captured_pawn_rank = from.rank_index();
                self.squares[captured_pawn_rank][to_file] = None;
            }
        }

        // Update castling rights
        match piece {
            Some(Piece::WhiteKing) => {
                self.castling_rights.white_kingside = false;
                self.castling_rights.white_queenside = false;
            }
            Some(Piece::BlackKing) => {
                self.castling_rights.black_kingside = false;
                self.castling_rights.black_queenside = false;
            }
            Some(Piece::WhiteRook) => {
                if from.rank_index() == 0 {
                    match from.file_index() {
                        0 => self.castling_rights.white_queenside = false,
                        7 => self.castling_rights.white_kingside = false,
                        _ => {}
                    }
                }
            }
            Some(Piece::BlackRook) => {
                if from.rank_index() == 7 {
                    match from.file_index() {
                        0 => self.castling_rights.black_queenside = false,
                        7 => self.castling_rights.black_kingside = false,
                        _ => {}
                    }
                }
            }
            _ => {}
        }

        // Update en passant square
        if piece.map_or(false, |p| p.piece_type() == PieceType::Pawn) {
            let from_rank = from.rank_index();
            let to_rank = to.rank_index();
            if (from_rank == 1 && to_rank == 3) || (from_rank == 6 && to_rank == 4) {
                // Double pawn push - set en passant square
                let ep_rank = if from_rank == 1 { 2 } else { 5 };
                self.en_passant_square = Some(Square::new(
                    File::from_index(from.file_index()),
                    Rank::from_index(ep_rank),
                ));
            } else {
                self.en_passant_square = None;
            }
        } else {
            self.en_passant_square = None;
        }

        // Update halfmove clock
        if piece.map_or(false, |p| p.piece_type() == PieceType::Pawn) {
            self.halfmove_clock = 0;
        } else {
            self.halfmove_clock += 1;
        }

        // Update fullmove number
        if self.side_to_move == Color::Black {
            self.fullmove_number += 1;
        }

        // Toggle side to move
        self.side_to_move = self.side_to_move.opposite();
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
