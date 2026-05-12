//! Embedded board images from lila

pub struct BoardAssets {
    pub name: &'static str,
    pub data: &'static [u8],
    pub format: BoardFormat,
}

#[derive(Clone, Copy)]
pub enum BoardFormat {
    Jpeg,
    Png,
    Svg,
}

static BOARD_CACHE: std::sync::OnceLock<Vec<BoardAssets>> = std::sync::OnceLock::new();

pub fn get_all_boards() -> &'static Vec<BoardAssets> {
    BOARD_CACHE.get_or_init(|| {
        vec![
            BoardAssets { name: "blue-marble", data: include_bytes!("../../../assets/board/blue-marble.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "blue2", data: include_bytes!("../../../assets/board/blue2.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "blue3", data: include_bytes!("../../../assets/board/blue3.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "canvas2", data: include_bytes!("../../../assets/board/canvas2.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "grey", data: include_bytes!("../../../assets/board/grey.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "horsey", data: include_bytes!("../../../assets/board/horsey.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "leather", data: include_bytes!("../../../assets/board/leather.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "maple", data: include_bytes!("../../../assets/board/maple.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "maple2", data: include_bytes!("../../../assets/board/maple2.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "marble", data: include_bytes!("../../../assets/board/marble.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "metal", data: include_bytes!("../../../assets/board/metal.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "olive", data: include_bytes!("../../../assets/board/olive.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "wood", data: include_bytes!("../../../assets/board/wood.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "wood2", data: include_bytes!("../../../assets/board/wood2.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "wood3", data: include_bytes!("../../../assets/board/wood3.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "wood4", data: include_bytes!("../../../assets/board/wood4.jpg"), format: BoardFormat::Jpeg },
            BoardAssets { name: "blue", data: include_bytes!("../../../assets/board/blue.png"), format: BoardFormat::Png },
            BoardAssets { name: "brown", data: include_bytes!("../../../assets/board/brown.png"), format: BoardFormat::Png },
            BoardAssets { name: "green", data: include_bytes!("../../../assets/board/green.png"), format: BoardFormat::Png },
            BoardAssets { name: "green-plastic", data: include_bytes!("../../../assets/board/green-plastic.png"), format: BoardFormat::Png },
            BoardAssets { name: "ic", data: include_bytes!("../../../assets/board/ic.png"), format: BoardFormat::Png },
            BoardAssets { name: "purple", data: include_bytes!("../../../assets/board/purple.png"), format: BoardFormat::Png },
            BoardAssets { name: "purple-diag", data: include_bytes!("../../../assets/board/purple-diag.png"), format: BoardFormat::Png },
            BoardAssets { name: "pink-pyramid", data: include_bytes!("../../../assets/board/pink-pyramid.png"), format: BoardFormat::Png },
            BoardAssets { name: "ncf-board", data: include_bytes!("../../../assets/board/ncf-board.png"), format: BoardFormat::Png },
            BoardAssets { name: "newspaper", data: include_bytes!("../../../assets/board/svg/newspaper.svg"), format: BoardFormat::Svg },
        ]
    })
}

pub fn get_board(name: &str) -> Option<&'static BoardAssets> {
    get_all_boards().iter().find(|b| b.name == name)
}

pub fn get_default_board() -> &'static BoardAssets {
    get_board("brown").expect("brown board must be embedded")
}
