#[derive(Debug, Clone)]
pub struct CustomPalette {
    pub colors: Vec<[u8; 3]>,
}

impl CustomPalette {
    pub fn from_rgb(rgb_colors: &[[u8; 3]]) -> Self {
        Self {
            colors: rgb_colors.to_vec(),
        }
    }

    pub fn from_hex(hex_colors: &[&str]) -> anyhow::Result<Self> {
        let mut colors = Vec::with_capacity(hex_colors.len());
        for h in hex_colors {
            let h = h.trim_start_matches('#');
            anyhow::ensure!(h.len() == 6, "hex color must be 6 chars");
            let r = u8::from_str_radix(&h[0..2], 16)?;
            let g = u8::from_str_radix(&h[2..4], 16)?;
            let b = u8::from_str_radix(&h[4..6], 16)?;
            colors.push([r, g, b]);
        }
        Ok(Self { colors })
    }
}
