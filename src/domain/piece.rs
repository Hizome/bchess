#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn opposite(self) -> Self {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PieceType {
    King,
    Queen,
    Rook,
    Bishop,
    Knight,
    Pawn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Piece {
    WhiteKing,
    WhiteQueen,
    WhiteRook,
    WhiteBishop,
    WhiteKnight,
    WhitePawn,
    BlackKing,
    BlackQueen,
    BlackRook,
    BlackBishop,
    BlackKnight,
    BlackPawn,
}

impl Piece {
    pub fn who(&self) -> Color {
        match self {
            Piece::WhiteKing | Piece::WhiteQueen | Piece::WhiteRook |
            Piece::WhiteBishop | Piece::WhiteKnight | Piece::WhitePawn => Color::White,
            Piece::BlackKing | Piece::BlackQueen | Piece::BlackRook |
            Piece::BlackBishop | Piece::BlackKnight | Piece::BlackPawn => Color::Black,
        }
    }

    pub fn piece_type(&self) -> PieceType {
        match self {
            Piece::WhiteKing | Piece::BlackKing => PieceType::King,
            Piece::WhiteQueen | Piece::BlackQueen => PieceType::Queen,
            Piece::WhiteRook | Piece::BlackRook => PieceType::Rook,
            Piece::WhiteBishop | Piece::BlackBishop => PieceType::Bishop,
            Piece::WhiteKnight | Piece::BlackKnight => PieceType::Knight,
            Piece::WhitePawn | Piece::BlackPawn => PieceType::Pawn,
        }
    }

    pub fn to_fen_char(&self) -> char {
        match self {
            Piece::WhiteKing => 'K',
            Piece::WhiteQueen => 'Q',
            Piece::WhiteRook => 'R',
            Piece::WhiteBishop => 'B',
            Piece::WhiteKnight => 'N',
            Piece::WhitePawn => 'P',
            Piece::BlackKing => 'k',
            Piece::BlackQueen => 'q',
            Piece::BlackRook => 'r',
            Piece::BlackBishop => 'b',
            Piece::BlackKnight => 'n',
            Piece::BlackPawn => 'p',
        }
    }

    pub fn from_fen_char(c: char) -> Option<Piece> {
        match c {
            'K' => Some(Piece::WhiteKing),
            'Q' => Some(Piece::WhiteQueen),
            'R' => Some(Piece::WhiteRook),
            'B' => Some(Piece::WhiteBishop),
            'N' => Some(Piece::WhiteKnight),
            'P' => Some(Piece::WhitePawn),
            'k' => Some(Piece::BlackKing),
            'q' => Some(Piece::BlackQueen),
            'r' => Some(Piece::BlackRook),
            'b' => Some(Piece::BlackBishop),
            'n' => Some(Piece::BlackKnight),
            'p' => Some(Piece::BlackPawn),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_piece_color() {
        assert_eq!(Piece::WhiteKing.who(), Color::White);
        assert_eq!(Piece::BlackKing.who(), Color::Black);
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

    #[test]
    fn test_from_fen_char() {
        assert_eq!(Piece::from_fen_char('K'), Some(Piece::WhiteKing));
        assert_eq!(Piece::from_fen_char('q'), Some(Piece::BlackQueen));
    }
}
