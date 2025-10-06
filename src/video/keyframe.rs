use crate::image::types::Image;

/// Keyframe detector using histogram-based scene change detection
pub struct KeyframeDetector {
    sensitivity: f64,
    last_histogram: Option<Histogram>,
}

impl KeyframeDetector {
    pub fn new(sensitivity: f64) -> Self {
        Self {
            sensitivity: sensitivity.clamp(0.0, 1.0),
            last_histogram: None,
        }
    }

    /// Check if the current frame is a keyframe (scene change)
    pub fn is_keyframe(&mut self, frame: &Image) -> bool {
        let current_hist = Self::compute_histogram(frame);

        let is_keyframe = if let Some(ref last_hist) = self.last_histogram {
            let distance = Self::histogram_distance(last_hist, &current_hist);
            distance > self.sensitivity
        } else {
            // First frame is always a keyframe
            true
        };

        self.last_histogram = Some(current_hist);
        is_keyframe
    }

    /// Compute RGB histogram for the image
    fn compute_histogram(frame: &Image) -> Histogram {
        const BINS: usize = 32; // 32 bins per channel for efficiency

        let mut hist_r = vec![0u32; BINS];
        let mut hist_g = vec![0u32; BINS];
        let mut hist_b = vec![0u32; BINS];

        for y in 0..frame.height {
            for x in 0..frame.width {
                let r = frame.data[[y, x, 0]];
                let g = frame.data[[y, x, 1]];
                let b = frame.data[[y, x, 2]];

                let bin_r = (r as usize * BINS) / 256;
                let bin_g = (g as usize * BINS) / 256;
                let bin_b = (b as usize * BINS) / 256;

                hist_r[bin_r.min(BINS - 1)] += 1;
                hist_g[bin_g.min(BINS - 1)] += 1;
                hist_b[bin_b.min(BINS - 1)] += 1;
            }
        }

        Histogram {
            r: hist_r,
            g: hist_g,
            b: hist_b,
        }
    }

    /// Compute histogram distance using chi-square distance
    fn histogram_distance(h1: &Histogram, h2: &Histogram) -> f64 {
        let mut distance = 0.0;

        // Chi-square distance for each channel
        for i in 0..h1.r.len() {
            let sum = (h1.r[i] + h2.r[i]) as f64;
            if sum > 0.0 {
                let diff = h1.r[i] as f64 - h2.r[i] as f64;
                distance += (diff * diff) / sum;
            }

            let sum = (h1.g[i] + h2.g[i]) as f64;
            if sum > 0.0 {
                let diff = h1.g[i] as f64 - h2.g[i] as f64;
                distance += (diff * diff) / sum;
            }

            let sum = (h1.b[i] + h2.b[i]) as f64;
            if sum > 0.0 {
                let diff = h1.b[i] as f64 - h2.b[i] as f64;
                distance += (diff * diff) / sum;
            }
        }

        // Normalize to [0, 1] range
        distance / (h1.r.len() as f64 * 3.0)
    }
}

#[derive(Clone)]
struct Histogram {
    r: Vec<u32>,
    g: Vec<u32>,
    b: Vec<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyframe_detector_creates() {
        let detector = KeyframeDetector::new(0.3);
        assert_eq!(detector.sensitivity, 0.3);
    }

    #[test]
    fn keyframe_detector_clamps_sensitivity() {
        let detector = KeyframeDetector::new(1.5);
        assert_eq!(detector.sensitivity, 1.0);

        let detector = KeyframeDetector::new(-0.5);
        assert_eq!(detector.sensitivity, 0.0);
    }

    #[test]
    fn keyframe_detector_first_frame_is_keyframe() {
        let mut detector = KeyframeDetector::new(0.5);

        // Create a simple test image
        let img = Image::new(10, 10, 3);

        // First frame should always be a keyframe
        assert!(detector.is_keyframe(&img));
    }

    #[test]
    fn keyframe_detector_identical_frames() {
        let mut detector = KeyframeDetector::new(0.5);

        let img1 = Image::new(10, 10, 3);
        let img2 = Image::new(10, 10, 3);

        // First frame
        assert!(detector.is_keyframe(&img1));

        // Identical frame should not be a keyframe (distance = 0)
        assert!(!detector.is_keyframe(&img2));
    }

    #[test]
    fn histogram_computation() {
        let img = Image::new(4, 4, 3);
        let hist = KeyframeDetector::compute_histogram(&img);

        // All pixels are zero, so only first bin should be non-zero
        assert!(hist.r[0] > 0);
        assert_eq!(hist.r.iter().skip(1).sum::<u32>(), 0);
    }

    #[test]
    fn histogram_distance_identical() {
        let img = Image::new(4, 4, 3);
        let hist1 = KeyframeDetector::compute_histogram(&img);
        let hist2 = hist1.clone();

        let distance = KeyframeDetector::histogram_distance(&hist1, &hist2);
        assert_eq!(distance, 0.0);
    }
}
