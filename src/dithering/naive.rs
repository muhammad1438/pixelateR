use super::Ditherer;
use anyhow::Result;
use ndarray::Array3;
use rand::prelude::*;

/// Naive dithering using probability-based alternation
/// Matches Python pyxelate's naive dithering behavior
pub struct NaiveDitherer {
    boost: f64,
}

impl NaiveDitherer {
    pub fn new() -> Self {
        Self {
            boost: 1.13, // DITHER_NAIVE_BOOST from Python pyxelate
        }
    }

    pub fn with_boost(mut self, boost: f64) -> Self {
        self.boost = boost;
        self
    }
}

impl Default for NaiveDitherer {
    fn default() -> Self {
        Self::new()
    }
}

impl Ditherer for NaiveDitherer {
    fn apply(
        &self,
        _image: &Array3<f64>,
        probabilities: &Array3<f64>,
        palette: &[[u8; 3]],
    ) -> Result<Array3<f64>> {
        let (height, width, n_colors) = probabilities.dim();
        let mut rng = thread_rng();

        // Output image in f64 [0,1] range
        let mut output = Array3::<f64>::zeros((height, width, 3));

        for y in 0..height {
            for x in 0..width {
                // Get probability distribution for this pixel
                let mut probs = Vec::with_capacity(n_colors);
                for c in 0..n_colors {
                    probs.push(probabilities[[y, x, c]]);
                }

                // Apply boost to probabilities (similar to Python)
                // Boost increases contrast between probabilities
                for prob in probs.iter_mut() {
                    *prob = prob.powf(self.boost);
                }

                // Normalize probabilities
                let sum: f64 = probs.iter().sum();
                if sum > 0.0 {
                    for prob in probs.iter_mut() {
                        *prob /= sum;
                    }
                }

                // Apply row/column alternation pattern
                // This creates a checkerboard-like effect that matches Python behavior
                let alternation_factor = if (y + x) % 2 == 0 { 1.0 } else { 0.95 };

                // Sample from probability distribution with alternation
                let mut cumulative = 0.0;
                let random_value = rng.gen::<f64>() * alternation_factor;

                let mut chosen_color_idx = 0;
                for (idx, &prob) in probs.iter().enumerate() {
                    cumulative += prob;
                    if random_value <= cumulative {
                        chosen_color_idx = idx;
                        break;
                    }
                }

                // If we didn't select anything (shouldn't happen), use most probable
                if chosen_color_idx >= palette.len() {
                    chosen_color_idx = probs
                        .iter()
                        .enumerate()
                        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
                        .map(|(idx, _)| idx)
                        .unwrap_or(0);
                }

                // Set the chosen palette color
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
    fn naive_ditherer_creates() {
        let ditherer = NaiveDitherer::new();
        assert_eq!(ditherer.boost, 1.13);
    }

    #[test]
    fn naive_ditherer_applies() {
        let ditherer = NaiveDitherer::new();

        // Simple 2x2 image with 2 colors
        let image = Array3::<f64>::zeros((2, 2, 3));

        // Probabilities: 50/50 for two colors at each pixel
        let mut probs = Array3::<f64>::zeros((2, 2, 2));
        for y in 0..2 {
            for x in 0..2 {
                probs[[y, x, 0]] = 0.5;
                probs[[y, x, 1]] = 0.5;
            }
        }

        let palette = vec![[0, 0, 0], [255, 255, 255]];

        let result = ditherer.apply(&image, &probs, &palette).unwrap();
        assert_eq!(result.dim(), (2, 2, 3));

        // Verify output values are either black or white
        for y in 0..2 {
            for x in 0..2 {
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
    fn naive_ditherer_with_strong_preference() {
        let ditherer = NaiveDitherer::new();

        // 2x2 image
        let image = Array3::<f64>::zeros((2, 2, 3));

        // Strong preference for first color (90/10)
        let mut probs = Array3::<f64>::zeros((2, 2, 2));
        for y in 0..2 {
            for x in 0..2 {
                probs[[y, x, 0]] = 0.9; // Strong preference
                probs[[y, x, 1]] = 0.1;
            }
        }

        let palette = vec![[100, 0, 0], [0, 100, 0]];

        let result = ditherer.apply(&image, &probs, &palette).unwrap();

        // With strong preference, most pixels should choose first color
        let mut first_color_count = 0;
        for y in 0..2 {
            for x in 0..2 {
                if result[[y, x, 0]] > 0.3 {
                    // Red channel high means first color
                    first_color_count += 1;
                }
            }
        }

        // At least 3 out of 4 pixels should be first color given 90% probability
        assert!(
            first_color_count >= 3,
            "Expected strong preference to be respected"
        );
    }

    #[test]
    fn naive_ditherer_custom_boost() {
        let ditherer = NaiveDitherer::new().with_boost(2.0);
        assert_eq!(ditherer.boost, 2.0);
    }
}
