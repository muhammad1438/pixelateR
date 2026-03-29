use super::color_space::{hsv_to_rgb, rgb_to_hsv};
use ndarray::Array3;

// Step 3 stubs – implement exact parity later

pub fn sobel_filter(image: &Array3<f64>) -> Array3<f64> {
    // Compute grayscale luminance then Sobel magnitude; output 3-channel map (same HWC)
    let (h, w, c) = image.dim();
    let mut gray = Array3::<f64>::zeros((h, w, 1));
    for y in 0..h {
        for x in 0..w {
            let r = image[[y, x, 0]];
            let g = image[[y, x, 1]];
            let b = image[[y, x, 2]];
            gray[[y, x, 0]] = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        }
    }

    let kx = [[-1.0, 0.0, 1.0], [-2.0, 0.0, 2.0], [-1.0, 0.0, 1.0]];
    let ky = [[-1.0, -2.0, -1.0], [0.0, 0.0, 0.0], [1.0, 2.0, 1.0]];

    let mut mag = Array3::<f64>::zeros((h, w, 1));
    for y in 0..h {
        for x in 0..w {
            let mut gx = 0.0;
            let mut gy = 0.0;
            for j in 0..3 {
                for i in 0..3 {
                    let ny = (y as isize + j as isize - 1).clamp(0, (h - 1) as isize) as usize;
                    let nx = (x as isize + i as isize - 1).clamp(0, (w - 1) as isize) as usize;
                    let v = gray[[ny, nx, 0]];
                    gx += v * kx[j][i];
                    gy += v * ky[j][i];
                }
            }
            let m = (gx * gx + gy * gy).sqrt();
            mag[[y, x, 0]] = m;
        }
    }

    // Normalize magnitude to [0,1]
    let mut maxv = 1e-12;
    for v in mag.iter() {
        if *v > maxv {
            maxv = *v;
        }
    }
    let mut out = Array3::<f64>::zeros((h, w, c));
    for y in 0..h {
        for x in 0..w {
            let m = (mag[[y, x, 0]] / maxv).clamp(0.0, 1.0);
            for ch in 0..c.min(3) {
                out[[y, x, ch]] = m;
            }
            if c > 3 {
                out[[y, x, 3]] = image[[y, x, 3]];
            }
        }
    }
    out
}

/// Apply 3x3 median filter in HSV space
/// Used for alpha-edge smoothing in pyxelate
pub fn median_filter_3x3_hsv(image: &Array3<f64>) -> Array3<f64> {
    let (height, width, channels) = image.dim();

    // Convert to HSV
    let hsv = rgb_to_hsv(image);
    let mut filtered = hsv.clone();

    // Apply median filter to each HSV channel
    for c in 0..channels.min(3) {
        for y in 0..height {
            for x in 0..width {
                let mut values = Vec::new();

                // Collect 3x3 neighborhood
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let ny = (y as i32 + dy).clamp(0, height as i32 - 1) as usize;
                        let nx = (x as i32 + dx).clamp(0, width as i32 - 1) as usize;
                        values.push(hsv[[ny, nx, c]]);
                    }
                }

                // Compute median
                values.sort_by(|a, b| a.partial_cmp(b).unwrap());
                filtered[[y, x, c]] = values[values.len() / 2];
            }
        }
    }

    // Convert back to RGB
    hsv_to_rgb(&filtered)
}

pub fn median_filter_3x3(image: &Array3<f64>) -> Array3<f64> {
    // Wrapper for backward compatibility
    median_filter_3x3_hsv(image)
}

pub fn adaptive_histogram_equalization(image: &Array3<f64>, strength: f64) -> Array3<f64> {
    // Simple contrast adjustment placeholder to emulate CLAHE effect
    // strength in [0,1]; k scales contrast up to ~0.7
    let k = (strength.clamp(0.0, 1.0)) * 0.7;
    let (h, w, c) = image.dim();
    let mut out = image.clone();
    for y in 0..h {
        for x in 0..w {
            for ch in 0..c.min(3) {
                let v = image[[y, x, ch]];
                // center around 0.5 and scale
                out[[y, x, ch]] = ((v - 0.5) * (1.0 + k) + 0.5).clamp(0.0, 1.0);
            }
        }
    }
    out
}

pub fn truncated_svd(image: &Array3<f64>, _n_components: usize) -> Array3<f64> {
    // Placeholder: return clone
    image.clone()
}

/// Dilate RGB under alpha threshold to avoid artifacts
/// Matches Python pyxelate's alpha handling
pub fn alpha_dilate(
    image: &Array3<f64>,
    alpha_threshold: f64,
    dilation_size: usize,
) -> Array3<f64> {
    let (height, width, channels) = image.dim();

    if channels < 4 {
        // No alpha channel, return as-is
        return image.clone();
    }

    let mut dilated = image.clone();

    // For each pixel with low alpha, dilate RGB from neighbors with high alpha
    for y in 0..height {
        for x in 0..width {
            let alpha = image[[y, x, 3]];

            if alpha < alpha_threshold {
                // Low alpha - dilate RGB from nearby opaque pixels
                let mut rgb_sum = [0.0, 0.0, 0.0];
                let mut count = 0;

                let half_size = dilation_size / 2;

                for dy in -(half_size as i32)..=(half_size as i32) {
                    for dx in -(half_size as i32)..=(half_size as i32) {
                        let ny = (y as i32 + dy).clamp(0, height as i32 - 1) as usize;
                        let nx = (x as i32 + dx).clamp(0, width as i32 - 1) as usize;

                        let neighbor_alpha = image[[ny, nx, 3]];

                        if neighbor_alpha >= alpha_threshold {
                            rgb_sum[0] += image[[ny, nx, 0]];
                            rgb_sum[1] += image[[ny, nx, 1]];
                            rgb_sum[2] += image[[ny, nx, 2]];
                            count += 1;
                        }
                    }
                }

                if count > 0 {
                    dilated[[y, x, 0]] = rgb_sum[0] / count as f64;
                    dilated[[y, x, 1]] = rgb_sum[1] / count as f64;
                    dilated[[y, x, 2]] = rgb_sum[2] / count as f64;
                }

                // Zero out alpha for pixels below threshold
                dilated[[y, x, 3]] = 0.0;
            } else {
                // Set alpha to 1.0 (255) for pixels above threshold
                dilated[[y, x, 3]] = 1.0;
            }
        }
    }

    dilated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median_filter_preserves_shape() {
        let img = Array3::<f64>::zeros((4, 4, 3));
        let filtered = median_filter_3x3_hsv(&img);
        assert_eq!(filtered.dim(), (4, 4, 3));
    }

    #[test]
    fn median_filter_smooths() {
        let mut img = Array3::<f64>::zeros((5, 5, 3));

        // Add a spike
        img[[2, 2, 0]] = 1.0;

        let filtered = median_filter_3x3_hsv(&img);

        // Center should be smoothed (but exact value depends on HSV conversion)
        assert!(filtered[[2, 2, 0]] < 1.0);
    }

    #[test]
    fn alpha_dilate_no_alpha_channel() {
        let img = Array3::<f64>::ones((3, 3, 3));
        let dilated = alpha_dilate(&img, 0.5, 3);

        // Should return unchanged if no alpha channel
        assert_eq!(dilated.dim(), (3, 3, 3));
    }

    #[test]
    fn alpha_dilate_preserves_opaque() {
        let mut img = Array3::<f64>::zeros((3, 3, 4));

        // Set center pixel to opaque red
        img[[1, 1, 0]] = 1.0; // R
        img[[1, 1, 3]] = 1.0; // Alpha

        let dilated = alpha_dilate(&img, 0.5, 3);

        // Opaque pixel should remain unchanged
        assert_eq!(dilated[[1, 1, 0]], 1.0);
        assert_eq!(dilated[[1, 1, 3]], 1.0);
    }

    #[test]
    fn alpha_dilate_fills_transparent() {
        let mut img = Array3::<f64>::zeros((3, 3, 4));

        // Set corners to opaque colors
        img[[0, 0, 0]] = 1.0; // Red
        img[[0, 0, 3]] = 1.0;

        img[[2, 2, 1]] = 1.0; // Green
        img[[2, 2, 3]] = 1.0;

        let dilated = alpha_dilate(&img, 0.5, 3);

        // Center pixel should be dilated with color from neighbors
        assert!(dilated[[1, 1, 0]] > 0.0 || dilated[[1, 1, 1]] > 0.0);

        // Center should have zero alpha (below threshold)
        assert_eq!(dilated[[1, 1, 3]], 0.0);
    }
}
