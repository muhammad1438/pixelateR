use super::Ditherer;
use anyhow::Result;
use ndarray::Array3;

/// Riemersma dithering using Hilbert space-filling curve
/// This algorithm diffuses error along a space-filling curve path
/// resulting in a more organic dithering pattern compared to Floyd-Steinberg
pub struct RiemersmaDitherer {
    history_size: usize,
}

impl RiemersmaDitherer {
    pub fn new() -> Self {
        Self {
            history_size: 16, // Number of recent errors to track
        }
    }

    pub fn with_history_size(mut self, size: usize) -> Self {
        self.history_size = size.max(1);
        self
    }

    /// Generate Hilbert curve coordinates for given size
    /// This creates a space-filling curve that visits every pixel
    fn hilbert_curve(order: usize) -> Vec<(usize, usize)> {
        let n = 1 << order; // 2^order
        let mut points = Vec::with_capacity(n * n);

        for i in 0..(n * n) {
            let (x, y) = Self::hilbert_index_to_xy(i, order);
            points.push((x, y));
        }

        points
    }

    /// Convert Hilbert curve index to (x, y) coordinates
    fn hilbert_index_to_xy(index: usize, order: usize) -> (usize, usize) {
        let mut x = 0;
        let mut y = 0;
        let mut s = 1;
        let mut idx = index;

        while s < (1 << order) {
            let rx = 1 & (idx / 2);
            let ry = 1 & (idx ^ rx);
            Self::hilbert_rot(s, &mut x, &mut y, rx, ry);
            x += s * rx;
            y += s * ry;
            idx /= 4;
            s *= 2;
        }

        (x, y)
    }

    /// Rotate/flip a quadrant appropriately
    fn hilbert_rot(n: usize, x: &mut usize, y: &mut usize, rx: usize, ry: usize) {
        if ry == 0 {
            if rx == 1 {
                *x = n - 1 - *x;
                *y = n - 1 - *y;
            }
            std::mem::swap(x, y);
        }
    }

    /// Calculate the order needed for Hilbert curve
    fn calculate_order(width: usize, height: usize) -> usize {
        let max_dim = width.max(height);
        let mut order = 0;
        while (1 << order) < max_dim {
            order += 1;
        }
        order
    }

    /// Diffuse error using exponential decay weights
    fn diffuse_error(
        errors: &mut Array3<f64>,
        curve: &[(usize, usize)],
        current_pos: usize,
        error: [f64; 3],
        history_size: usize,
    ) {
        let (height, width, _) = errors.dim();

        // Distribute error to future pixels along the curve
        // Use exponential decay: weight = exp(-distance / history_size)
        for i in 1..=history_size {
            let future_pos = current_pos + i;
            if future_pos >= curve.len() {
                break;
            }

            let (x, y) = curve[future_pos];
            if y >= height || x >= width {
                continue;
            }

            // Exponential decay weight
            let weight = (-((i as f64) / (history_size as f64))).exp();

            for c in 0..3 {
                errors[[y, x, c]] += error[c] * weight;
            }
        }
    }
}

impl Default for RiemersmaDitherer {
    fn default() -> Self {
        Self::new()
    }
}

impl Ditherer for RiemersmaDitherer {
    fn apply(
        &self,
        image: &Array3<f64>,
        probabilities: &Array3<f64>,
        palette: &[[u8; 3]],
    ) -> Result<Array3<f64>> {
        let (height, width, n_colors) = probabilities.dim();

        // Calculate Hilbert curve order and generate curve
        let order = Self::calculate_order(width, height);
        let curve = Self::hilbert_curve(order);

        // Error accumulation buffer
        let mut errors = Array3::<f64>::zeros((height, width, 3));

        // Output image
        let mut output = Array3::<f64>::zeros((height, width, 3));

        // Process pixels along Hilbert curve
        for (pos, &(x, y)) in curve.iter().enumerate() {
            // Skip out-of-bounds coordinates (Hilbert curve may extend beyond image)
            if y >= height || x >= width {
                continue;
            }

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

                // Calculate weighted distance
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

            // Diffuse error along curve
            Self::diffuse_error(&mut errors, &curve, pos, error, self.history_size);
        }

        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn riemersma_ditherer_creates() {
        let ditherer = RiemersmaDitherer::new();
        assert_eq!(ditherer.history_size, 16);
    }

    #[test]
    fn riemersma_with_custom_history() {
        let ditherer = RiemersmaDitherer::new().with_history_size(32);
        assert_eq!(ditherer.history_size, 32);
    }

    #[test]
    fn hilbert_curve_generates() {
        let curve = RiemersmaDitherer::hilbert_curve(2); // 4x4 grid
        assert_eq!(curve.len(), 16);

        // All coordinates should be within bounds
        for &(x, y) in &curve {
            assert!(x < 4 && y < 4);
        }
    }

    #[test]
    fn hilbert_index_to_xy_works() {
        let order = 2; // 4x4 grid
        let (x0, y0) = RiemersmaDitherer::hilbert_index_to_xy(0, order);
        assert_eq!((x0, y0), (0, 0));

        // Check that all indices produce valid coordinates
        for i in 0..16 {
            let (x, y) = RiemersmaDitherer::hilbert_index_to_xy(i, order);
            assert!(x < 4 && y < 4);
        }
    }

    #[test]
    fn riemersma_applies() {
        let ditherer = RiemersmaDitherer::new();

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
    fn calculate_order_correct() {
        assert_eq!(RiemersmaDitherer::calculate_order(4, 4), 2);
        assert_eq!(RiemersmaDitherer::calculate_order(8, 8), 3);
        assert_eq!(RiemersmaDitherer::calculate_order(16, 16), 4);
        assert_eq!(RiemersmaDitherer::calculate_order(5, 5), 3); // Rounds up
        assert_eq!(RiemersmaDitherer::calculate_order(10, 8), 4); // Max dimension
    }
}
