pub mod naive;
pub mod bayer;
pub mod floyd_steinberg;
pub mod atkinson;
pub mod riemersma;

use ndarray::Array3;
use anyhow::Result;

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
    fn apply(&self, image: &Array3<f64>, probabilities: &Array3<f64>, palette: &[[u8; 3]]) -> Result<Array3<f64>>;
}

/// No dithering - just use the most probable color
pub struct NoneDitherer;

impl Ditherer for NoneDitherer {
    fn apply(&self, image: &Array3<f64>, _probabilities: &Array3<f64>, _palette: &[[u8; 3]]) -> Result<Array3<f64>> {
        // For "none" dithering, just return the already quantized image
        Ok(image.clone())
    }
}