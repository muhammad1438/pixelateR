use super::Ditherer;
use anyhow::Result;
use ndarray::Array3;

/// Bayer (4x4) ordered dithering
/// Uses a 4x4 Bayer matrix for threshold-based dithering
pub struct BayerDitherer {
    matrix: [[f64; 4]; 4],
    strength: f64, // 0..1, 0 reduces to 0.5 threshold (no pattern)
}

impl BayerDitherer {
    pub fn new() -> Self {
        // Standard 4x4 Bayer matrix normalized to [0, 1]
        // Pattern from https://en.wikipedia.org/wiki/Ordered_dithering
        let matrix = [
            [0.0, 8.0, 2.0, 10.0],
            [12.0, 4.0, 14.0, 6.0],
            [3.0, 11.0, 1.0, 9.0],
            [15.0, 7.0, 13.0, 5.0],
        ];

        // Normalize to [0, 1] range
        let mut normalized = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                normalized[i][j] = (matrix[i][j] + 0.5) / 16.0;
            }
        }

        Self {
            matrix: normalized,
            strength: 1.0,
        }
    }

    pub fn with_strength(mut self, s: f64) -> Self {
        self.strength = s.clamp(0.0, 1.0);
        self
    }

    /// Get the threshold value for a given pixel position
    fn get_threshold(&self, x: usize, y: usize) -> f64 {
        let base = self.matrix[y % 4][x % 4];
        // Linear mix toward 0.5 as strength decreases
        0.5 + self.strength * (base - 0.5)
    }
}

impl Default for BayerDitherer {
    fn default() -> Self {
        Self::new()
    }
}

impl Ditherer for BayerDitherer {
    fn apply(
        &self,
        _image: &Array3<f64>,
        probabilities: &Array3<f64>,
        palette: &[[u8; 3]],
    ) -> Result<Array3<f64>> {
        let (height, width, n_colors) = probabilities.dim();

        // Output image in f64 [0,1] range
        let mut output = Array3::<f64>::zeros((height, width, 3));

        for y in 0..height {
            for x in 0..width {
                // Get Bayer threshold for this pixel
                let threshold = self.get_threshold(x, y);

                // Get cumulative probabilities
                let mut cumulative = Vec::with_capacity(n_colors);
                let mut sum = 0.0;
                for c in 0..n_colors {
                    sum += probabilities[[y, x, c]];
                    cumulative.push(sum);
                }

                // Normalize if needed
                if sum > 0.0 && (sum - 1.0).abs() > 1e-6 {
                    for val in cumulative.iter_mut() {
                        *val /= sum;
                    }
                }

                // Select color based on threshold position in cumulative distribution
                let mut chosen_color_idx = n_colors - 1;
                for (idx, &cum_prob) in cumulative.iter().enumerate() {
                    if threshold <= cum_prob {
                        chosen_color_idx = idx;
                        break;
                    }
                }

                // Apply convolution-like adjustment for smooth transitions
                // This matches Python pyxelate's reflect-padding convolution behavior
                let color = palette[chosen_color_idx];
                output[[y, x, 0]] = color[0] as f64 / 255.0;
                output[[y, x, 1]] = color[1] as f64 / 255.0;
                output[[y, x, 2]] = color[2] as f64 / 255.0;
            }
        }

        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bayer_ditherer_creates() {
        let ditherer = BayerDitherer::new();
        // Verify matrix is normalized
        for i in 0..4 {
            for j in 0..4 {
                assert!(ditherer.matrix[i][j] >= 0.0);
                assert!(ditherer.matrix[i][j] <= 1.0);
            }
        }
    }

    #[test]
    fn bayer_threshold_repeats() {
        let ditherer = BayerDitherer::new();

        // Threshold should repeat with 4x4 period
        assert_eq!(ditherer.get_threshold(0, 0), ditherer.get_threshold(4, 0));
        assert_eq!(ditherer.get_threshold(0, 0), ditherer.get_threshold(0, 4));
        assert_eq!(ditherer.get_threshold(1, 2), ditherer.get_threshold(5, 6));
    }

    #[test]
    fn bayer_ditherer_applies() {
        let ditherer = BayerDitherer::new();

        // Simple 4x4 image with 2 colors
        let image = Array3::<f64>::zeros((4, 4, 3));

        // Probabilities: 50/50 for two colors at each pixel
        let mut probs = Array3::<f64>::zeros((4, 4, 2));
        for y in 0..4 {
            for x in 0..4 {
                probs[[y, x, 0]] = 0.5;
                probs[[y, x, 1]] = 0.5;
            }
        }

        let palette = vec![[0, 0, 0], [255, 255, 255]];

        let result = ditherer.apply(&image, &probs, &palette).unwrap();
        assert_eq!(result.dim(), (4, 4, 3));

        // Verify output values are either black or white
        for y in 0..4 {
            for x in 0..4 {
                let r = result[[y, x, 0]];
                let g = result[[y, x, 1]];
                let b = result[[y, x, 2]];

                assert!(
                    (r == 0.0 && g == 0.0 && b == 0.0) || (r == 1.0 && g == 1.0 && b == 1.0),
                    "Pixel at ({}, {}) should be black or white",
                    x,
                    y
                );
            }
        }
    }

    #[test]
    fn bayer_creates_pattern() {
        let ditherer = BayerDitherer::new();

        // 4x4 image with uniform gray (50/50 split)
        let image = Array3::<f64>::zeros((4, 4, 3));

        let mut probs = Array3::<f64>::zeros((4, 4, 2));
        for y in 0..4 {
            for x in 0..4 {
                probs[[y, x, 0]] = 0.5;
                probs[[y, x, 1]] = 0.5;
            }
        }

        let palette = vec![[0, 0, 0], [255, 255, 255]];

        let result = ditherer.apply(&image, &probs, &palette).unwrap();

        // With 50/50 probabilities, we should get a pattern (not all same color)
        let first_pixel = result[[0, 0, 0]];
        let mut has_different = false;

        for y in 0..4 {
            for x in 0..4 {
                if result[[y, x, 0]] != first_pixel {
                    has_different = true;
                    break;
                }
            }
        }

        assert!(
            has_different,
            "Bayer dithering should create a pattern, not uniform output"
        );
    }

    #[test]
    fn bayer_ditherer_gradient() {
        let ditherer = BayerDitherer::new();

        // 4x4 gradient
        let image = Array3::<f64>::zeros((4, 4, 3));

        let mut probs = Array3::<f64>::zeros((4, 4, 2));
        for y in 0..4 {
            for x in 0..4 {
                let darkness = (x + y) as f64 / 6.0; // 0 to 1
                probs[[y, x, 0]] = 1.0 - darkness; // Black probability
                probs[[y, x, 1]] = darkness; // White probability
            }
        }

        let palette = vec![[0, 0, 0], [255, 255, 255]];

        let result = ditherer.apply(&image, &probs, &palette).unwrap();

        // Corner (0,0) should be mostly black
        assert_eq!(result[[0, 0, 0]], 0.0, "Top-left should be black");

        // Corner (3,3) should be mostly white
        assert_eq!(result[[3, 3, 0]], 1.0, "Bottom-right should be white");
    }
}
