//! Embedded piece images - 5 popular styles: merida (default), cburnett, alpha, horsey, chessnut

use std::collections::HashMap;

pub struct PieceStyle {
    pub name: &'static str,
    pub pieces: HashMap<&'static str, &'static [u8]>,
}

static PIECE_CACHE: std::sync::OnceLock<Vec<PieceStyle>> = std::sync::OnceLock::new();

macro_rules! hashmap {
    ($($key:expr => $value:expr),* $(,)?) => {
        HashMap::from([$((std::borrow::Cow::Borrowed($key), $value as &dyn std::any::Any),)*])
    };
}

pub fn get_all_piece_styles() -> &'static Vec<PieceStyle> {
    PIECE_CACHE.get_or_init(|| {
        vec![
            PieceStyle {
                name: "merida",
                pieces: {
                    let mut m = HashMap::new();
                    m.insert("bB", include_bytes!("../../../assets/piece/merida/bB.svg") as &[u8]);
                    m.insert("bK", include_bytes!("../../../assets/piece/merida/bK.svg") as &[u8]);
                    m.insert("bN", include_bytes!("../../../assets/piece/merida/bN.svg") as &[u8]);
                    m.insert("bP", include_bytes!("../../../assets/piece/merida/bP.svg") as &[u8]);
                    m.insert("bQ", include_bytes!("../../../assets/piece/merida/bQ.svg") as &[u8]);
                    m.insert("bR", include_bytes!("../../../assets/piece/merida/bR.svg") as &[u8]);
                    m.insert("wB", include_bytes!("../../../assets/piece/merida/wB.svg") as &[u8]);
                    m.insert("wK", include_bytes!("../../../assets/piece/merida/wK.svg") as &[u8]);
                    m.insert("wN", include_bytes!("../../../assets/piece/merida/wN.svg") as &[u8]);
                    m.insert("wP", include_bytes!("../../../assets/piece/merida/wP.svg") as &[u8]);
                    m.insert("wQ", include_bytes!("../../../assets/piece/merida/wQ.svg") as &[u8]);
                    m.insert("wR", include_bytes!("../../../assets/piece/merida/wR.svg") as &[u8]);
                    m
                },
            },
            PieceStyle {
                name: "cburnett",
                pieces: {
                    let mut m = HashMap::new();
                    m.insert("bB", include_bytes!("../../../assets/piece/cburnett/bB.svg") as &[u8]);
                    m.insert("bK", include_bytes!("../../../assets/piece/cburnett/bK.svg") as &[u8]);
                    m.insert("bN", include_bytes!("../../../assets/piece/cburnett/bN.svg") as &[u8]);
                    m.insert("bP", include_bytes!("../../../assets/piece/cburnett/bP.svg") as &[u8]);
                    m.insert("bQ", include_bytes!("../../../assets/piece/cburnett/bQ.svg") as &[u8]);
                    m.insert("bR", include_bytes!("../../../assets/piece/cburnett/bR.svg") as &[u8]);
                    m.insert("wB", include_bytes!("../../../assets/piece/cburnett/wB.svg") as &[u8]);
                    m.insert("wK", include_bytes!("../../../assets/piece/cburnett/wK.svg") as &[u8]);
                    m.insert("wN", include_bytes!("../../../assets/piece/cburnett/wN.svg") as &[u8]);
                    m.insert("wP", include_bytes!("../../../assets/piece/cburnett/wP.svg") as &[u8]);
                    m.insert("wQ", include_bytes!("../../../assets/piece/cburnett/wQ.svg") as &[u8]);
                    m.insert("wR", include_bytes!("../../../assets/piece/cburnett/wR.svg") as &[u8]);
                    m
                },
            },
            PieceStyle {
                name: "alpha",
                pieces: {
                    let mut m = HashMap::new();
                    m.insert("bB", include_bytes!("../../../assets/piece/alpha/bB.svg") as &[u8]);
                    m.insert("bK", include_bytes!("../../../assets/piece/alpha/bK.svg") as &[u8]);
                    m.insert("bN", include_bytes!("../../../assets/piece/alpha/bN.svg") as &[u8]);
                    m.insert("bP", include_bytes!("../../../assets/piece/alpha/bP.svg") as &[u8]);
                    m.insert("bQ", include_bytes!("../../../assets/piece/alpha/bQ.svg") as &[u8]);
                    m.insert("bR", include_bytes!("../../../assets/piece/alpha/bR.svg") as &[u8]);
                    m.insert("wB", include_bytes!("../../../assets/piece/alpha/wB.svg") as &[u8]);
                    m.insert("wK", include_bytes!("../../../assets/piece/alpha/wK.svg") as &[u8]);
                    m.insert("wN", include_bytes!("../../../assets/piece/alpha/wN.svg") as &[u8]);
                    m.insert("wP", include_bytes!("../../../assets/piece/alpha/wP.svg") as &[u8]);
                    m.insert("wQ", include_bytes!("../../../assets/piece/alpha/wQ.svg") as &[u8]);
                    m.insert("wR", include_bytes!("../../../assets/piece/alpha/wR.svg") as &[u8]);
                    m
                },
            },
            PieceStyle {
                name: "horsey",
                pieces: {
                    let mut m = HashMap::new();
                    m.insert("bB", include_bytes!("../../../assets/piece/horsey/bB.svg") as &[u8]);
                    m.insert("bK", include_bytes!("../../../assets/piece/horsey/bK.svg") as &[u8]);
                    m.insert("bN", include_bytes!("../../../assets/piece/horsey/bN.svg") as &[u8]);
                    m.insert("bP", include_bytes!("../../../assets/piece/horsey/bP.svg") as &[u8]);
                    m.insert("bQ", include_bytes!("../../../assets/piece/horsey/bQ.svg") as &[u8]);
                    m.insert("bR", include_bytes!("../../../assets/piece/horsey/bR.svg") as &[u8]);
                    m.insert("wB", include_bytes!("../../../assets/piece/horsey/wB.svg") as &[u8]);
                    m.insert("wK", include_bytes!("../../../assets/piece/horsey/wK.svg") as &[u8]);
                    m.insert("wN", include_bytes!("../../../assets/piece/horsey/wN.svg") as &[u8]);
                    m.insert("wP", include_bytes!("../../../assets/piece/horsey/wP.svg") as &[u8]);
                    m.insert("wQ", include_bytes!("../../../assets/piece/horsey/wQ.svg") as &[u8]);
                    m.insert("wR", include_bytes!("../../../assets/piece/horsey/wR.svg") as &[u8]);
                    m
                },
            },
            PieceStyle {
                name: "chessnut",
                pieces: {
                    let mut m = HashMap::new();
                    m.insert("bB", include_bytes!("../../../assets/piece/chessnut/bB.svg") as &[u8]);
                    m.insert("bK", include_bytes!("../../../assets/piece/chessnut/bK.svg") as &[u8]);
                    m.insert("bN", include_bytes!("../../../assets/piece/chessnut/bN.svg") as &[u8]);
                    m.insert("bP", include_bytes!("../../../assets/piece/chessnut/bP.svg") as &[u8]);
                    m.insert("bQ", include_bytes!("../../../assets/piece/chessnut/bQ.svg") as &[u8]);
                    m.insert("bR", include_bytes!("../../../assets/piece/chessnut/bR.svg") as &[u8]);
                    m.insert("wB", include_bytes!("../../../assets/piece/chessnut/wB.svg") as &[u8]);
                    m.insert("wK", include_bytes!("../../../assets/piece/chessnut/wK.svg") as &[u8]);
                    m.insert("wN", include_bytes!("../../../assets/piece/chessnut/wN.svg") as &[u8]);
                    m.insert("wP", include_bytes!("../../../assets/piece/chessnut/wP.svg") as &[u8]);
                    m.insert("wQ", include_bytes!("../../../assets/piece/chessnut/wQ.svg") as &[u8]);
                    m.insert("wR", include_bytes!("../../../assets/piece/chessnut/wR.svg") as &[u8]);
                    m
                },
            },
        ]
    })
}

pub fn get_piece_style(name: &str) -> Option<&'static PieceStyle> {
    get_all_piece_styles().iter().find(|p| p.name == name)
}

pub fn get_default_style() -> &'static PieceStyle {
    get_piece_style("merida").expect("merida style must be embedded")
}

/// Get a specific piece SVG data by piece name (e.g., "wk", "bQ")
pub fn get_piece(piece_name: &str) -> Option<&'static [u8]> {
    get_default_style().pieces.get(piece_name).copied()
}
