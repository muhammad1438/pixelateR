use super::filters::sobel_filter;
use ndarray::Array3;

pub struct SobelDownsampler {
    pub sobel_size: usize,
}

impl SobelDownsampler {
    pub fn new(sobel_size: usize) -> Self {
        Self { sobel_size }
    }

    /// Implements pyxelate's gradient-based downsampling
    /// Each iteration tiles the image into sobel_size x sobel_size blocks
    /// and downsamples using sum(channel*sobel)/sum(sobel) weighting
    pub fn downsample_iteration(&self, image: &Array3<f64>) -> Array3<f64> {
        let (height, width, channels) = image.dim();

        // Calculate output dimensions
        let out_height = height / self.sobel_size;
        let out_width = width / self.sobel_size;

        if out_height == 0 || out_width == 0 {
            return image.clone();
        }

        // Apply padding for edge handling (will implement exact padding later)
        let padded = self.pad_image(image);

        // Compute Sobel gradients
        let sobel = sobel_filter(&padded);

        // Downsample RGB channels using gradient weighting, alpha channel separately
        let mut output = Array3::<f64>::zeros((out_height, out_width, channels));

        // Process RGB channels with Sobel weighting
        for c in 0..channels.min(3) {
            for y in 0..out_height {
                for x in 0..out_width {
                    let mut weighted_sum = 0.0;
                    let mut gradient_sum = 0.0;

                    // Sum over the sobel_size x sobel_size tile
                    for dy in 0..self.sobel_size {
                        for dx in 0..self.sobel_size {
                            let py = y * self.sobel_size + dy;
                            let px = x * self.sobel_size + dx;

                            if py < padded.dim().0 && px < padded.dim().1 {
                                let pixel_value = padded[[py, px, c]];
                                // Only use Sobel from first 3 channels (RGB)
                                let gradient_weight = sobel[[py, px, c.min(2)]];

                                weighted_sum += pixel_value * gradient_weight;
                                gradient_sum += gradient_weight;
                            }
                        }
                    }

                    // Avoid division by zero
                    if gradient_sum > 0.0 {
                        output[[y, x, c]] = weighted_sum / gradient_sum;
                    } else {
                        // Fallback to simple average
                        let mut sum = 0.0;
                        let mut count = 0;
                        for dy in 0..self.sobel_size {
                            for dx in 0..self.sobel_size {
                                let py = y * self.sobel_size + dy;
                                let px = x * self.sobel_size + dx;
                                if py < padded.dim().0 && px < padded.dim().1 {
                                    sum += padded[[py, px, c]];
                                    count += 1;
                                }
                            }
                        }
                        if count > 0 {
                            output[[y, x, c]] = sum / count as f64;
                        }
                    }
                }
            }
        }

        // Handle alpha channel separately (simple average, no Sobel)
        if channels > 3 {
            for y in 0..out_height {
                for x in 0..out_width {
                    let mut alpha_sum = 0.0;
                    let mut count = 0;

                    for dy in 0..self.sobel_size {
                        for dx in 0..self.sobel_size {
                            let py = y * self.sobel_size + dy;
                            let px = x * self.sobel_size + dx;

                            if py < padded.dim().0 && px < padded.dim().1 {
                                alpha_sum += padded[[py, px, 3]];
                                count += 1;
                            }
                        }
                    }

                    if count > 0 {
                        output[[y, x, 3]] = alpha_sum / count as f64;
                    } else {
                        output[[y, x, 3]] = 1.0; // Default to fully opaque
                    }
                }
            }
        }

        output
    }

    /// Apply multiple downsampling iterations
    pub fn downsample(&self, image: &Array3<f64>, depth: usize) -> Array3<f64> {
        let mut current = image.clone();

        for _iteration in 0..depth {
            current = self.downsample_iteration(&current);

            // Stop if image becomes too small
            if current.dim().0 < self.sobel_size || current.dim().1 < self.sobel_size {
                break;
            }
        }

        current
    }

    /// Pad image to ensure dimensions are exact multiples of sobel_size
    /// Uses edge replication padding (matches pyxelate behavior)
    fn pad_image(&self, image: &Array3<f64>) -> Array3<f64> {
        let (height, width, channels) = image.dim();

        // Calculate how much to pad to make dimensions divisible by sobel_size
        let pad_h = if height % self.sobel_size == 0 {
            0
        } else {
            self.sobel_size - (height % self.sobel_size)
        };

        let pad_w = if width % self.sobel_size == 0 {
            0
        } else {
            self.sobel_size - (width % self.sobel_size)
        };

        // If no padding needed, return original
        if pad_h == 0 && pad_w == 0 {
            return image.clone();
        }

        let new_height = height + pad_h;
        let new_width = width + pad_w;

        let mut padded = Array3::<f64>::zeros((new_height, new_width, channels));

        // Copy original image
        for y in 0..height {
            for x in 0..width {
                for c in 0..channels {
                    padded[[y, x, c]] = image[[y, x, c]];
                }
            }
        }

        // Pad right edge (replicate last column)
        if pad_w > 0 {
            for y in 0..height {
                let last_col = width - 1;
                for x in width..new_width {
                    for c in 0..channels {
                        padded[[y, x, c]] = image[[y, last_col, c]];
                    }
                }
            }
        }

        // Pad bottom edge (replicate last row)
        if pad_h > 0 {
            let last_row = height - 1;
            for y in height..new_height {
                for x in 0..width {
                    for c in 0..channels {
                        padded[[y, x, c]] = image[[last_row, x, c]];
                    }
                }
            }
        }

        // Pad bottom-right corner (replicate last pixel)
        if pad_h > 0 && pad_w > 0 {
            let last_row = height - 1;
            let last_col = width - 1;
            for y in height..new_height {
                for x in width..new_width {
                    for c in 0..channels {
                        padded[[y, x, c]] = image[[last_row, last_col, c]];
                    }
                }
            }
        }

        padded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downsampler_creates() {
        let downsampler = SobelDownsampler::new(3);
        assert_eq!(downsampler.sobel_size, 3);
    }

    #[test]
    fn downsampler_single_iteration() {
        let downsampler = SobelDownsampler::new(2);
        let image = Array3::<f64>::ones((4, 4, 3));
        let result = downsampler.downsample_iteration(&image);
        assert_eq!(result.dim(), (2, 2, 3));
    }

    #[test]
    fn downsampler_multiple_iterations() {
        let downsampler = SobelDownsampler::new(2);
        let image = Array3::<f64>::ones((8, 8, 3));
        let result = downsampler.downsample(&image, 2);
        // After 2 iterations: 8x8 -> 4x4 -> 2x2
        assert_eq!(result.dim(), (2, 2, 3));
    }

    #[test]
    fn downsampler_stops_when_too_small() {
        let downsampler = SobelDownsampler::new(3);
        let image = Array3::<f64>::ones((4, 4, 3));
        let result = downsampler.downsample(&image, 5); // Request many iterations
                                                        // Should stop early since 4x4 with sobel_size=3 gives 1x1, then can't continue
        assert!(result.dim().0 >= 1 && result.dim().1 >= 1);
    }

    #[test]
    fn pad_image_makes_dimensions_divisible() {
        let downsampler = SobelDownsampler::new(3);
        // 5x7 image with sobel_size=3 should pad to 6x9
        let image = Array3::<f64>::ones((5, 7, 3));
        let padded = downsampler.pad_image(&image);
        assert_eq!(padded.dim(), (6, 9, 3));
        // Check padding is divisible
        assert_eq!(padded.dim().0 % 3, 0);
        assert_eq!(padded.dim().1 % 3, 0);
    }

    #[test]
    fn pad_image_replicates_edges() {
        let downsampler = SobelDownsampler::new(2);
        // 3x3 image with unique values
        let mut image = Array3::<f64>::zeros((3, 3, 1));
        image[[2, 2, 0]] = 1.0; // Mark bottom-right corner
        image[[2, 0, 0]] = 0.5; // Mark bottom-left
        image[[0, 2, 0]] = 0.7; // Mark top-right

        let padded = downsampler.pad_image(&image);
        assert_eq!(padded.dim(), (4, 4, 1));

        // Check that bottom-right pixel was replicated
        assert_eq!(
            padded[[3, 3, 0]],
            1.0,
            "Bottom-right corner should replicate"
        );
        assert_eq!(
            padded[[3, 2, 0]],
            1.0,
            "Bottom edge should replicate from last row"
        );
    }

    #[test]
    fn pad_image_no_padding_when_divisible() {
        let downsampler = SobelDownsampler::new(2);
        // 4x4 is already divisible by 2
        let image = Array3::<f64>::ones((4, 4, 3));
        let padded = downsampler.pad_image(&image);
        assert_eq!(
            padded.dim(),
            (4, 4, 3),
            "Should not pad when already divisible"
        );
    }
}
