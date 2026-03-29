#[derive(Debug, Clone, Copy)]
pub enum PredefinedPalette {
    MonoBW,
    Pico8,
    GameBoyOriginal,
    MicrosoftWindows16,
}

impl PredefinedPalette {
    pub fn colors(&self) -> Vec<[u8; 3]> {
        match self {
            PredefinedPalette::MonoBW => vec![[0, 0, 0], [255, 255, 255]],
            PredefinedPalette::Pico8 => vec![
                [0, 0, 0],
                [29, 43, 83],
                [126, 37, 83],
                [0, 135, 81],
                [171, 82, 54],
                [95, 87, 79],
                [194, 195, 199],
                [255, 241, 232],
                [255, 0, 77],
                [255, 163, 0],
                [255, 236, 39],
                [0, 228, 54],
                [41, 173, 255],
                [131, 118, 156],
                [255, 119, 168],
                [255, 204, 170],
            ],
            PredefinedPalette::GameBoyOriginal => {
                vec![[0, 63, 0], [46, 115, 32], [140, 191, 10], [160, 207, 10]]
            }
            PredefinedPalette::MicrosoftWindows16 => vec![
                [0, 0, 0],
                [128, 0, 0],
                [0, 128, 0],
                [128, 128, 0],
                [0, 0, 128],
                [128, 0, 128],
                [0, 128, 128],
                [192, 192, 192],
                [128, 128, 128],
                [255, 0, 0],
                [0, 255, 0],
                [255, 255, 0],
                [0, 0, 255],
                [255, 0, 255],
                [0, 255, 255],
                [255, 255, 255],
            ],
        }
    }
}
