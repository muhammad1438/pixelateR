pub mod atkinson;
pub mod bayer;
pub mod floyd_steinberg;
pub mod naive;
pub mod riemersma;

use anyhow::Result;
use ndarray::Array3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DitherMode {
    None,
    Naive,
    Bayer,
    Floyd,
    Atkinson,
    Riemersma,
}

impl Default for DitherMode {
    fn default() -> Self {
        DitherMode::None
    }
}

pub trait Ditherer {
    /// Apply dithering to quantized image using palette probabilities
    fn apply(
        &self,
        image: &Array3<f64>,
        probabilities: &Array3<f64>,
        palette: &[[u8; 3]],
    ) -> Result<Array3<f64>>;
}
