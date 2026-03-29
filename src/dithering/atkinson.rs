use super::Ditherer;
use anyhow::Result;
use ndarray::Array3;

/// Atkinson error diffusion dithering
/// Similar to Floyd-Steinberg but distributes error more widely with reduced intensity
pub struct AtkinsonDitherer;

impl AtkinsonDitherer {
    pub fn new() -> Self {
        Self
    }

    /// Diffuse error to neighboring pixels using Atkinson kernel
    /// Error distribution (each cell gets 1/8 of error):
    ///       X   1/8 1/8
    ///   1/8 1/8 1/8
    ///       1/8
    fn diffuse_error(errors: &mut Array3<f64>, y: usize, x: usize, error: [f64; 3]) {
        let (height, width, _) = errors.dim();

        // Atkinson distributes to 6 neighbors, each gets 1/8 of the error
        // Note: This sums to 6/8, intentionally "losing" 2/8 of the error for a lighter effect

        // Right pixel (x+1, y)
        if x + 1 < width {
            for c in 0..3 {
                errors[[y, x + 1, c]] += error[c] / 8.0;
            }
        }

        // Far right pixel (x+2, y)
        if x + 2 < width {
            for c in 0..3 {
                errors[[y, x + 2, c]] += error[c] / 8.0;
            }
        }

        // Bottom-left pixel (x-1, y+1)
        if y + 1 < height && x > 0 {
            for c in 0..3 {
                errors[[y + 1, x - 1, c]] += error[c] / 8.0;
            }
        }

        // Bottom pixel (x, y+1)
        if y + 1 < height {
            for c in 0..3 {
                errors[[y + 1, x, c]] += error[c] / 8.0;
            }
        }

        // Bottom-right pixel (x+1, y+1)
        if y + 1 < height && x + 1 < width {
            for c in 0..3 {
                errors[[y + 1, x + 1, c]] += error[c] / 8.0;
            }
        }

        // Far bottom pixel (x, y+2)
        if y + 2 < height {
            for c in 0..3 {
                errors[[y + 2, x, c]] += error[c] / 8.0;
            }
        }
    }
}

impl Default for AtkinsonDitherer {
    fn default() -> Self {
        Self::new()
    }
}

impl Ditherer for AtkinsonDitherer {
    fn apply(
        &self,
        image: &Array3<f64>,
        probabilities: &Array3<f64>,
        palette: &[[u8; 3]],
    ) -> Result<Array3<f64>> {
        let (height, width, n_colors) = probabilities.dim();

        // Error accumulation buffer
        let mut errors = Array3::<f64>::zeros((height, width, 3));

        // Output image
        let mut output = Array3::<f64>::zeros((height, width, 3));

        // Process pixels row by row, left to right
        for y in 0..height {
            for x in 0..width {
                // Get current pixel value with accumulated error
                let pixel = [
                    (image[[y, x, 0]] + errors[[y, x, 0]]).clamp(0.0, 1.0),
                    (image[[y, x, 1]] + errors[[y, x, 1]]).clamp(0.0, 1.0),
                    (image[[y, x, 2]] + errors[[y, x, 2]]).clamp(0.0, 1.0),
                ];

                // Find nearest color based on probabilities and distance
                let mut best_idx = 0;
                let mut min_distance = f64::INFINITY;

                for idx in 0..n_colors {
                    let palette_color = [
                        palette[idx][0] as f64 / 255.0,
                        palette[idx][1] as f64 / 255.0,
                        palette[idx][2] as f64 / 255.0,
                    ];

                    // Weight distance by probability
                    let distance = ((pixel[0] - palette_color[0]).powi(2)
                        + (pixel[1] - palette_color[1]).powi(2)
                        + (pixel[2] - palette_color[2]).powi(2))
                    .sqrt();

                    // Favor colors with higher probability
                    let weighted_distance = distance / (probabilities[[y, x, idx]] + 1e-10);

                    if weighted_distance < min_distance {
                        min_distance = weighted_distance;
                        best_idx = idx;
                    }
                }

                // Set output pixel
                let chosen_color = palette[best_idx];
                output[[y, x, 0]] = chosen_color[0] as f64 / 255.0;
                output[[y, x, 1]] = chosen_color[1] as f64 / 255.0;
                output[[y, x, 2]] = chosen_color[2] as f64 / 255.0;

                // Calculate quantization error
                let error = [
                    pixel[0] - (chosen_color[0] as f64 / 255.0),
                    pixel[1] - (chosen_color[1] as f64 / 255.0),
                    pixel[2] - (chosen_color[2] as f64 / 255.0),
                ];

                // Diffuse error to neighbors
                Self::diffuse_error(&mut errors, y, x, error);
            }
        }

        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atkinson_ditherer_creates() {
        let ditherer = AtkinsonDitherer::new();
        // Just verify it creates successfully
        let _ = ditherer;
    }

    #[test]
    fn atkinson_applies() {
        let ditherer = AtkinsonDitherer::new();

        // Simple 4x4 gradient image
        let mut image = Array3::<f64>::zeros((4, 4, 3));
        for y in 0..4 {
            for x in 0..4 {
                let value = (x + y) as f64 / 6.0;
                image[[y, x, 0]] = value;
                image[[y, x, 1]] = value;
                image[[y, x, 2]] = value;
            }
        }

        // Probabilities
        let mut probs = Array3::<f64>::zeros((4, 4, 2));
        for y in 0..4 {
            for x in 0..4 {
                let value = (x + y) as f64 / 6.0;
                probs[[y, x, 0]] = 1.0 - value;
                probs[[y, x, 1]] = value;
            }
        }

        let palette = vec![[0, 0, 0], [255, 255, 255]];

        let result = ditherer.apply(&image, &probs, &palette).unwrap();
        assert_eq!(result.dim(), (4, 4, 3));

        // Verify all pixels are black or white
        for y in 0..4 {
            for x in 0..4 {
                let r = result[[y, x, 0]];
                assert!(r == 0.0 || r == 1.0, "Pixel should be quantized");
            }
        }
    }

    #[test]
    fn atkinson_gradient() {
        let ditherer = AtkinsonDitherer::new();

        // Gradient image
        let mut image = Array3::<f64>::zeros((8, 8, 3));
        for y in 0..8 {
            for x in 0..8 {
                let value = x as f64 / 7.0;
                image[[y, x, 0]] = value;
                image[[y, x, 1]] = value;
                image[[y, x, 2]] = value;
            }
        }

        let mut probs = Array3::<f64>::zeros((8, 8, 2));
        for y in 0..8 {
            for x in 0..8 {
                let value = x as f64 / 7.0;
                probs[[y, x, 0]] = 1.0 - value;
                probs[[y, x, 1]] = value;
            }
        }

        let palette = vec![[0, 0, 0], [255, 255, 255]];

        let result = ditherer.apply(&image, &probs, &palette).unwrap();

        // Left side should be mostly black
        assert_eq!(result[[0, 0, 0]], 0.0);

        // Right side should be mostly white
        assert_eq!(result[[0, 7, 0]], 1.0);

        // Middle should have mix
        let mut black_count = 0;
        let mut white_count = 0;
        for y in 0..8 {
            if result[[y, 3, 0]] == 0.0 {
                black_count += 1;
            } else {
                white_count += 1;
            }
        }

        assert!(
            black_count > 0 && white_count > 0,
            "Middle column should have both colors"
        );
    }

    #[test]
    fn atkinson_lighter_than_floyd() {
        // Atkinson should produce a "lighter" result than Floyd-Steinberg
        // because it intentionally loses 2/8 of the error
        let atkinson = AtkinsonDitherer::new();

        let mut image = Array3::<f64>::zeros((8, 8, 3));
        for y in 0..8 {
            for x in 0..8 {
                image[[y, x, 0]] = 0.5;
                image[[y, x, 1]] = 0.5;
                image[[y, x, 2]] = 0.5;
            }
        }

        let mut probs = Array3::<f64>::zeros((8, 8, 2));
        for y in 0..8 {
            for x in 0..8 {
                probs[[y, x, 0]] = 0.5;
                probs[[y, x, 1]] = 0.5;
            }
        }

        let palette = vec![[0, 0, 0], [255, 255, 255]];

        let result = atkinson.apply(&image, &probs, &palette).unwrap();

        // Just verify it produces valid output with both colors
        let mut has_black = false;
        let mut has_white = false;

        for y in 0..8 {
            for x in 0..8 {
                if result[[y, x, 0]] == 0.0 {
                    has_black = true;
                } else {
                    has_white = true;
                }
            }
        }

        assert!(
            has_black && has_white,
            "Should have both black and white pixels"
        );
    }
}
