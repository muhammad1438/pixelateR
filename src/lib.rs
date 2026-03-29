//! PixelateR - Convert images to 8-bit pixel art with dithering and palette control
//!
//! This library provides the core `Pyx` engine for transforming images into pixel art.
//! It implements the pyxelate algorithm with enhancements including:
//!
//! - Multiple dithering algorithms (None, Naive, Bayer, Floyd-Steinberg, Atkinson, Riemersma)
//! - CIEDE2000 perceptual color quantization in LAB color space
//! - Bayesian Gaussian Mixture and KMeans clustering for palette generation
//! - Edge-aware downsampling using Sobel gradients
//! - Brightness and contrast adjustments
//! - Edge overlay with adaptive thresholding

pub mod cli;
pub mod consts;
pub mod dithering;
pub mod image;
pub mod ml;
pub mod palette;
pub mod processing;

#[cfg(feature = "video")]
pub mod video;

use anyhow::{anyhow, Result};
use consts::*;
use dithering::atkinson::AtkinsonDitherer;
use dithering::bayer::BayerDitherer;
use dithering::floyd_steinberg::FloydSteinbergDitherer;
use dithering::naive::NaiveDitherer;
use dithering::riemersma::RiemersmaDitherer;
use dithering::{DitherMode, Ditherer};
use ml::clustering::KMeans;
use ml::gaussian_mixture::BayesianGaussianMixture;
use ndarray::{Array2, Array3};
use palette::Palette;
use processing::color_space::{hsv_to_rgb, rgb_to_hsv, rgb_to_lab};
use processing::downsampling::SobelDownsampler;
use processing::filters::{
    adaptive_histogram_equalization, alpha_dilate, sobel_filter, truncated_svd,
};

/// Configuration for the Pyx pixelation engine.
///
/// Controls all aspects of the pixelation pipeline including:
/// - Target dimensions (height/width/factor)
/// - Upscaling multiplier
/// - Downsampling iterations (depth) and Sobel kernel size
/// - SVD noise reduction toggle
/// - Alpha transparency threshold
/// - Dithering mode and strength
/// - HSV color boosts
/// - CLAHE contrast enhancement
/// - Edge overlay with color, intensity, and threshold controls
/// - Brightness and contrast adjustments (range: -1.0 to 1.0)
#[derive(Debug, Clone)]
pub struct PyxConfig {
    /// Target height in pixels. If None, uses factor-based scaling.
    pub height: Option<usize>,
    /// Target width in pixels. If None, uses factor-based scaling.
    pub width: Option<usize>,
    /// Downscaling factor (e.g., 4 means 1/4 original size).
    pub factor: Option<usize>,
    /// Upscaling multiplier applied after pixelation (width, height).
    pub upscale: (usize, usize),
    /// Number of iterative downsampling passes. Each pass reduces by sobel_size.
    pub depth: usize,
    /// Sobel operator kernel size for gradient-based downsampling (typically 3).
    pub sobel_size: usize,
    /// Enable truncated SVD for noise reduction before processing.
    pub svd_enabled: bool,
    /// Alpha transparency threshold (0.0-1.0). Pixels below are treated as transparent.
    pub alpha_threshold: f64,
    /// Dithering algorithm to apply during quantization.
    pub dither: DitherMode,
    /// Suppress progress output during processing.
    pub quiet: bool,
    /// HSV saturation multiplier (1.0 = no change, >1.0 = more saturated).
    pub hsv_sat_mul: f64,
    /// HSV value/brightness multiplier (1.0 = no change, >1.0 = brighter).
    pub hsv_val_mul: f64,
    /// CLAHE (Contrast Limited Adaptive Histogram Equalization) strength (0.0-1.0).
    pub clahe_strength: f64,
    /// Dithering strength multiplier (0.0 = no dither effect, 1.0 = full strength).
    pub dither_strength: f64,
    /// Enable edge overlay for enhanced detail preservation.
    pub edge_overlay: bool,
    /// Edge overlay intensity (0.0-1.0).
    pub edge_intensity: f64,
    /// Edge overlay color as RGB triple (0.0-1.0 each). Default is black.
    pub edge_color: (f64, f64, f64),
    /// Edge detection threshold (0.0-1.0). Only edges above this are rendered.
    pub edge_threshold: f64,
    /// Brightness adjustment (-1.0 = darker, 0.0 = no change, 1.0 = brighter).
    pub brightness: f64,
    /// Contrast adjustment (-1.0 = flatter, 0.0 = no change, 1.0 = higher contrast).
    pub contrast: f64,
}

impl Default for PyxConfig {
    fn default() -> Self {
        Self {
            height: None,
            width: None,
            factor: None,
            upscale: (UPSCALE_X_DEFAULT, UPSCALE_Y_DEFAULT),
            depth: DEPTH_DEFAULT,
            sobel_size: SOBEL_SIZE_DEFAULT,
            svd_enabled: true,
            alpha_threshold: ALPHA_THRESHOLD_DEFAULT,
            dither: DitherMode::None,
            quiet: false,
            hsv_sat_mul: HSV_SAT_MUL_DEFAULT,
            hsv_val_mul: HSV_VAL_MUL_DEFAULT,
            clahe_strength: CLAHE_STRENGTH_DEFAULT,
            dither_strength: DITHER_STRENGTH_DEFAULT,
            edge_overlay: false,
            edge_intensity: EDGE_INTENSITY_DEFAULT,
            edge_color: (0.0, 0.0, 0.0),
            edge_threshold: EDGE_THRESHOLD_DEFAULT,
            brightness: BRIGHTNESS_DEFAULT,
            contrast: CONTRAST_DEFAULT,
        }
    }
}

/// The main PixelateR engine for converting images to pixel art.
///
/// `Pyx` implements a multi-stage image processing pipeline:
/// 1. Alpha dilation (for transparent images)
/// 2. Resize to target dimensions
/// 3. Brightness/contrast adjustment
/// 4. Optional SVD noise reduction
/// 5. CLAHE contrast enhancement
/// 6. HSV brightness boost
/// 7. Iterative Sobel-based downsampling
/// 8. Color quantization via palette matching (CIEDE2000 in LAB space)
/// 9. Upscaling by replication
/// 10. Optional edge overlay
///
/// # Example
///
/// ```no_run
/// use pixelate_r::{Pyx, palette::Palette, dithering::DitherMode};
/// use pixelate_r::image::types::Image;
///
/// let img = Image::load("input.png").unwrap();
///
/// let mut pyx = Pyx::new()
///     .with_palette(Palette::AutoGenerated(8))
///     .with_dither(DitherMode::Floyd)
///     .with_factor(4);
///
/// let result = pyx.fit_transform(&img)?;
/// result.save("output.png")?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct Pyx {
    /// Current processing configuration
    pub config: PyxConfig,
    /// Color palette to use for quantization
    pub palette: Palette,
    /// Whether fit() has been called
    is_fitted: bool,
}

impl Default for Pyx {
    fn default() -> Self {
        Self {
            config: PyxConfig::default(),
            palette: Palette::AutoGenerated(8),
            is_fitted: false,
        }
    }
}

impl Pyx {
    /// Creates a new Pyx instance with default configuration.
    ///
    /// # Example
    ///
    /// ```
    /// use pixelate_r::Pyx;
    ///
    /// let pyx = Pyx::new();
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the color palette for quantization.
    ///
    /// # Arguments
    ///
    /// * `palette` - The palette to use, either:
    ///   - `Palette::AutoGenerated(n)` - Find n colors automatically using BGM/KMeans
    ///   - `Palette::Predefined(name)` - Use a hardware preset (Pico8, GameBoy, etc.)
    ///   - `Palette::Custom(colors)` - Use custom RGB colors
    pub fn with_palette(mut self, palette: Palette) -> Self {
        self.palette = palette;
        self
    }

    /// Sets the downscaling factor.
    ///
    /// # Arguments
    ///
    /// * `factor` - The output will be 1/factor of the original size.
    ///   For example, factor=4 produces an image 1/4 the original dimensions.
    pub fn with_factor(mut self, factor: usize) -> Self {
        self.config.factor = Some(factor);
        self
    }

    /// Sets explicit target dimensions.
    ///
    /// # Arguments
    ///
    /// * `width` - Target width in pixels
    /// * `height` - Target height in pixels
    ///
    /// Note: This overrides factor-based scaling.
    pub fn with_size(mut self, width: usize, height: usize) -> Self {
        self.config.width = Some(width);
        self.config.height = Some(height);
        self
    }

    /// Sets the dithering mode.
    ///
    /// # Arguments
    ///
    /// * `dither` - The dithering algorithm:
    ///   - `DitherMode::None` - No dithering, direct quantization
    ///   - `DitherMode::Naive` - Probability-based dithering (best for alpha)
    ///   - `DitherMode::Bayer` - Ordered dithering with 4x4 Bayer matrix (fastest)
    ///   - `DitherMode::Floyd` - Floyd-Steinberg error diffusion (slowest, highest quality)
    ///   - `DitherMode::Atkinson` - Atkinson error diffusion (good balance)
    ///   - `DitherMode::Riemersma` - Hilbert curve error diffusion (organic patterns)
    pub fn with_dither(mut self, dither: DitherMode) -> Self {
        self.config.dither = dither;
        self
    }

    /// Fits the model to an image, learning the optimal color palette.
    ///
    /// For `Palette::AutoGenerated(n)`, this uses Bayesian Gaussian Mixture (BGM)
    /// clustering to find n representative colors. Falls back to KMeans if BGM
    /// fails or doesn't converge.
    ///
    /// For predefined or custom palettes, this is a no-op.
    ///
    /// # Arguments
    ///
    /// * `img` - The input image to analyze
    ///
    /// # Returns
    ///
    /// * `Ok(())` on success
    /// * `Err` if clustering fails
    pub fn fit(&mut self, img: &image::types::Image) -> Result<()> {
        // Auto-palette generation using BGM for AutoGenerated palettes
        match &self.palette {
            Palette::AutoGenerated(n_colors) => {
                // Extract RGB pixel data for clustering
                let pixel_data = self.extract_pixel_data(img)?;

                // Try BGM first, fallback to KMeans if it fails or doesn't converge
                let mut bgm = BayesianGaussianMixture::new(*n_colors)
                    .with_max_iter(100)
                    .with_tolerance(1e-3)
                    .with_weight_concentration_prior(1.0);

                let learned_colors = if bgm.fit(&pixel_data).is_ok() {
                    if !bgm.has_converged() {
                        eprintln!("Warning: BGM did not converge, falling back to KMeans");
                        // Fallback to KMeans
                        let mut kmeans = KMeans::new(*n_colors)
                            .with_max_iter(100)
                            .with_tolerance(1e-4);
                        kmeans.fit(&pixel_data)?;
                        kmeans.get_palette()?
                    } else {
                        bgm.get_palette()?
                    }
                } else {
                    eprintln!("Warning: BGM failed, falling back to KMeans");
                    // Fallback to KMeans
                    let mut kmeans = KMeans::new(*n_colors)
                        .with_max_iter(100)
                        .with_tolerance(1e-4);
                    kmeans.fit(&pixel_data)?;
                    kmeans.get_palette()?
                };

                self.palette = Palette::Custom(palette::custom::CustomPalette {
                    colors: learned_colors,
                });
            }
            _ => {
                // For fixed palettes (Predefined, Custom), no fitting needed
            }
        }

        self.is_fitted = true;
        Ok(())
    }

    /// Transforms an image using the fitted palette.
    ///
    /// This applies the full pixelation pipeline:
    /// 1. Alpha dilation (for transparent images)
    /// 2. Resize to target dimensions
    /// 3. Brightness/contrast adjustment
    /// 4. Optional SVD noise reduction
    /// 5. CLAHE contrast enhancement
    /// 6. HSV brightness boost
    /// 7. Iterative Sobel-based downsampling
    /// 8. Color quantization via CIEDE2000 LAB distance
    /// 9. Dithering (if configured)
    /// 10. Upscaling by replication
    /// 11. Optional edge overlay
    ///
    /// # Arguments
    ///
    /// * `img` - The input image to transform
    ///
    /// # Returns
    ///
    /// * `Ok(Image)` - The pixelated output image
    /// * `Err` - If transform fails (e.g., model not fitted)
    ///
    /// # Panics
    ///
    /// Panics if called before `fit()` on images requiring auto-palette generation.
    pub fn transform(&self, img: &image::types::Image) -> Result<image::types::Image> {
        if !self.is_fitted {
            return Err(anyhow!("Model not fitted. Call fit() first."));
        }

        // Step 5 Pipeline: size resolution → alpha-dilate placeholder → resize →
        // optional SVD → CLAHE → HSV brightness boost → iterative downsample →
        // quantize via nearest LAB distance → upscale by replication

        // 1. Size resolution (height/width/factor/depth)
        let target_size = self.resolve_target_size(img);

        // 2. Alpha-dilate (Step 11)
        let mut processed = img.clone();

        // Apply alpha dilation if image has alpha channel
        if img.channels == 4 {
            let float_for_alpha = processed.to_float();
            let dilated = alpha_dilate(&float_for_alpha, self.config.alpha_threshold, 3);
            processed = image::types::Image::from_float(&dilated);
        }

        // 3. Resize to target size
        if let Some((target_w, target_h)) = target_size {
            processed = processed.resize(target_w, target_h)?;
        }

        // 4. Convert to float for processing
        let mut float_img = processed.to_float();

        // 5. Apply brightness and contrast adjustments
        float_img = self.apply_brightness_contrast(&float_img);

        // 6. Optional truncated SVD
        if self.config.svd_enabled {
            float_img = truncated_svd(&float_img, 5); // Use 5 components as default
        }

        // 6. CLAHE (Contrast Limited Adaptive Histogram Equalization)
        float_img = adaptive_histogram_equalization(&float_img, self.config.clahe_strength);

        // 7. HSV brightness boost
        float_img = self.apply_hsv_brightness_boost(&float_img);

        // 8. Iterative downsampling
        let downsampler = SobelDownsampler::new(self.config.sobel_size);
        float_img = downsampler.downsample(&float_img, self.config.depth);

        // 9. Quantize via nearest LAB distance to palette
        float_img = self.quantize_to_palette(&float_img)?;

        // 10. Upscale by replication
        float_img = self.upscale_by_replication(&float_img);

        // 11. Optional edge overlay blending
        let final_img = if self.config.edge_overlay {
            self.apply_edge_overlay(&float_img)
        } else {
            float_img
        };

        // 12. Convert back to u8 image
        Ok(image::types::Image::from_float(&final_img))
    }

    /// Fits the model to an image and transforms it in a single operation.
    ///
    /// This is a convenience method that calls `fit()` followed by `transform()`.
    /// Use this when you don't need to reuse the fitted palette on other images.
    ///
    /// # Arguments
    ///
    /// * `img` - The input image to process
    ///
    /// # Returns
    ///
    /// * `Ok(Image)` - The pixelated output image
    /// * `Err` - If fit or transform fails
    pub fn fit_transform(&mut self, img: &image::types::Image) -> Result<image::types::Image> {
        self.fit(img)?;
        self.transform(img)
    }

    // Helper methods for the transform pipeline

    /// Resolves target dimensions from config priority: explicit width/height > factor
    fn resolve_target_size(&self, img: &image::types::Image) -> Option<(usize, usize)> {
        // Priority: explicit width/height > factor-based scaling
        if let (Some(w), Some(h)) = (self.config.width, self.config.height) {
            return Some((w, h));
        }

        if let Some(factor) = self.config.factor {
            let new_w = img.width / factor;
            let new_h = img.height / factor;
            if new_w > 0 && new_h > 0 {
                return Some((new_w, new_h));
            }
        }

        None // No resize needed
    }

    /// Applies HSV-based brightness and saturation boost.
    ///
    /// Converts to HSV, multiplies S and V channels by configured factors,
    /// then converts back to RGB.
    ///
    /// # Arguments
    ///
    /// * `img` - Input RGB image as f64 array
    fn apply_hsv_brightness_boost(&self, img: &Array3<f64>) -> Array3<f64> {
        // Convert to HSV, boost S and V channels, convert back to RGB
        let hsv = rgb_to_hsv(img);
        let mut boosted = hsv.clone();

        let (height, width, _) = boosted.dim();
        for y in 0..height {
            for x in 0..width {
                // Boost saturation and value channels (multiply by factor)
                if boosted.dim().2 >= 3 {
                    boosted[[y, x, 1]] = (boosted[[y, x, 1]] * self.config.hsv_sat_mul).min(1.0); // S channel
                    boosted[[y, x, 2]] = (boosted[[y, x, 2]] * self.config.hsv_val_mul).min(1.0);
                    // V channel
                }
            }
        }

        hsv_to_rgb(&boosted)
    }

    /// Applies brightness and contrast adjustments to an image.
    ///
    /// The contrast formula is: `contrasted = (pixel - 0.5) * (1.0 + contrast) + 0.5`
    /// This centers the contrast adjustment around the midpoint (0.5 gray).
    ///
    /// Brightness is then added: `final = contrasted + brightness`
    ///
    /// # Arguments
    ///
    /// * `img` - Input RGB image as f64 array (values 0.0-1.0)
    ///
    /// # Returns
    ///
    /// Adjusted image with RGB values clamped to 0.0-1.0 range.
    /// Alpha channel (if present) is preserved unchanged.
    fn apply_brightness_contrast(&self, img: &Array3<f64>) -> Array3<f64> {
        let brightness = self.config.brightness.clamp(-1.0, 1.0);
        let contrast = self.config.contrast.clamp(-1.0, 1.0);

        // Quick return if no adjustment needed (epsilon for float comparison)
        let epsilon: f64 = 1e-6;
        if brightness.abs() < epsilon && contrast.abs() < epsilon {
            return img.clone();
        }

        let (height, width, channels) = img.dim();
        let mut adjusted = img.clone();

        // Contrast factor: contrast = 0 -> factor = 1 (no change)
        // contrast = 1 -> factor = 2 (double contrast)
        // contrast = -1 -> factor = 0 (no contrast, flat gray)
        let contrast_factor = 1.0 + contrast;

        for y in 0..height {
            for x in 0..width {
                for c in 0..channels.min(3) {
                    // Only adjust RGB, not alpha
                    let pixel = img[[y, x, c]];

                    // Apply contrast around midpoint (0.5)
                    let contrasted = (pixel - 0.5) * contrast_factor + 0.5;

                    // Apply brightness
                    let final_value = (contrasted + brightness).clamp(0.0, 1.0);

                    adjusted[[y, x, c]] = final_value;
                }

                // Preserve alpha channel if it exists
                if channels > 3 {
                    adjusted[[y, x, 3]] = img[[y, x, 3]];
                }
            }
        }

        adjusted
    }

    /// Quantizes an image to the fitted palette using LAB color space.
    ///
    /// This is the core quantization method that:
    /// 1. Converts RGB to LAB color space
    /// 2. Computes per-pixel probability distribution based on color distance
    /// 3. Uses CIEDE2000 on native (accurate) or Euclidean on WASM (fast)
    /// 4. Applies dithering if configured
    /// 5. Preserves alpha channel if present
    ///
    /// # Arguments
    ///
    /// * `img` - Input RGB image as f64 array
    ///
    /// # Returns
    ///
    /// Quantized image with colors from the fitted palette.
    fn quantize_to_palette(&self, img: &Array3<f64>) -> Result<Array3<f64>> {
        // Convert image to LAB color space
        let lab_img = rgb_to_lab(img);

        // Get palette colors and convert to LAB
        let palette_colors = self.palette.colors();
        let n_colors = palette_colors.len();
        let mut lab_palette: Vec<[f64; 3]> = Vec::with_capacity(n_colors);

        for color in &palette_colors {
            let r = color[0] as f64 / 255.0;
            let g = color[1] as f64 / 255.0;
            let b = color[2] as f64 / 255.0;
            let (l, a, bb) = rgb_linear_to_lab_srgb(r, g, b);
            lab_palette.push([l, a, bb]);
        }

        let (height, width, channels) = img.dim();

        // Compute probability distribution for each pixel (distance-based) in LAB
        let mut probabilities = Array3::<f64>::zeros((height, width, n_colors));

        // Use simpler Euclidean distance on WASM for performance, CIEDE2000 on native
        #[cfg(not(target_arch = "wasm32"))]
        #[allow(unused_imports)]
        {
            use ndarray::{Axis, Zip};
            use rayon::prelude::*;
            // Parallel processing on native
            Zip::from(probabilities.axis_iter_mut(Axis(0)))
                .and(lab_img.axis_iter(Axis(0)))
                .par_for_each(|mut prob_row, lab_row| {
                    for x in 0..width {
                        let pixel = [lab_row[[x, 0]], lab_row[[x, 1]], lab_row[[x, 2]]];
                        let mut distances = [0.0; 256]; // Fixed array for up to 256 colors

                        for (idx, lab_color) in lab_palette.iter().enumerate().take(n_colors) {
                            distances[idx] = processing::color_space::ciede2000(pixel, *lab_color);
                        }

                        let epsilon = 1e-10;
                        let mut prob_sum = 0.0;
                        for idx in 0..n_colors {
                            let prob = 1.0 / (distances[idx] + epsilon);
                            prob_row[[x, idx]] = prob;
                            prob_sum += prob;
                        }

                        if prob_sum > 0.0 {
                            for idx in 0..n_colors {
                                prob_row[[x, idx]] /= prob_sum;
                            }
                        }
                    }
                });
        }

        // Sequential Euclidean distance on WASM for performance
        #[cfg(target_arch = "wasm32")]
        {
            for y in 0..height {
                for x in 0..width {
                    let pixel = [lab_img[[y, x, 0]], lab_img[[y, x, 1]], lab_img[[y, x, 2]]];
                    let mut distances = [0.0; 256]; // Fixed array

                    for (idx, lab_color) in lab_palette.iter().enumerate().take(n_colors) {
                        // Simple Euclidean distance in LAB space (faster than CIEDE2000)
                        distances[idx] = ((pixel[0] - lab_color[0]).powi(2)
                            + (pixel[1] - lab_color[1]).powi(2)
                            + (pixel[2] - lab_color[2]).powi(2))
                        .sqrt();
                    }

                    let epsilon = 1e-10;
                    let mut prob_sum = 0.0;
                    for idx in 0..n_colors {
                        let prob = 1.0 / (distances[idx] + epsilon);
                        probabilities[[y, x, idx]] = prob;
                        prob_sum += prob;
                    }

                    if prob_sum > 0.0 {
                        for idx in 0..n_colors {
                            probabilities[[y, x, idx]] /= prob_sum;
                        }
                    }
                }
            }
        }

        // Apply dithering based on config
        let quantized = match self.config.dither {
            DitherMode::None => {
                // No dithering - just use nearest color
                let mut result = Array3::<f64>::zeros((height, width, channels));
                for y in 0..height {
                    for x in 0..width {
                        // Find color with highest probability
                        let mut best_idx = 0;
                        let mut best_prob = probabilities[[y, x, 0]];
                        for idx in 1..n_colors {
                            if probabilities[[y, x, idx]] > best_prob {
                                best_prob = probabilities[[y, x, idx]];
                                best_idx = idx;
                            }
                        }

                        let color = palette_colors[best_idx];
                        result[[y, x, 0]] = color[0] as f64 / 255.0;
                        result[[y, x, 1]] = color[1] as f64 / 255.0;
                        result[[y, x, 2]] = color[2] as f64 / 255.0;

                        if channels > 3 {
                            result[[y, x, 3]] = img[[y, x, 3]];
                        }
                    }
                }
                result
            }
            DitherMode::Naive => {
                let boost = 1.0 + self.config.dither_strength;
                let ditherer = NaiveDitherer::new().with_boost(boost);
                let d3 = ditherer.apply(img, &probabilities, &palette_colors)?; // (h,w,3)
                if channels > 3 {
                    let mut out = Array3::<f64>::zeros((height, width, channels));
                    for y in 0..height {
                        for x in 0..width {
                            for c in 0..3 {
                                out[[y, x, c]] = d3[[y, x, c]];
                            }
                            out[[y, x, 3]] = img[[y, x, 3]];
                        }
                    }
                    out
                } else {
                    d3
                }
            }
            DitherMode::Bayer => {
                let ditherer =
                    BayerDitherer::new().with_strength(self.config.dither_strength.clamp(0.0, 1.0));
                let d3 = ditherer.apply(img, &probabilities, &palette_colors)?;
                if channels > 3 {
                    let mut out = Array3::<f64>::zeros((height, width, channels));
                    for y in 0..height {
                        for x in 0..width {
                            for c in 0..3 {
                                out[[y, x, c]] = d3[[y, x, c]];
                            }
                            out[[y, x, 3]] = img[[y, x, 3]];
                        }
                    }
                    out
                } else {
                    d3
                }
            }
            DitherMode::Floyd => {
                let ditherer = FloydSteinbergDitherer::new();
                let d3 = ditherer.apply(img, &probabilities, &palette_colors)?;
                if channels > 3 {
                    let mut out = Array3::<f64>::zeros((height, width, channels));
                    for y in 0..height {
                        for x in 0..width {
                            for c in 0..3 {
                                out[[y, x, c]] = d3[[y, x, c]];
                            }
                            out[[y, x, 3]] = img[[y, x, 3]];
                        }
                    }
                    out
                } else {
                    d3
                }
            }
            DitherMode::Atkinson => {
                let ditherer = AtkinsonDitherer::new();
                let d3 = ditherer.apply(img, &probabilities, &palette_colors)?;
                if channels > 3 {
                    let mut out = Array3::<f64>::zeros((height, width, channels));
                    for y in 0..height {
                        for x in 0..width {
                            for c in 0..3 {
                                out[[y, x, c]] = d3[[y, x, c]];
                            }
                            out[[y, x, 3]] = img[[y, x, 3]];
                        }
                    }
                    out
                } else {
                    d3
                }
            }
            DitherMode::Riemersma => {
                let ditherer = RiemersmaDitherer::new();
                let d3 = ditherer.apply(img, &probabilities, &palette_colors)?;
                if channels > 3 {
                    let mut out = Array3::<f64>::zeros((height, width, channels));
                    for y in 0..height {
                        for x in 0..width {
                            for c in 0..3 {
                                out[[y, x, c]] = d3[[y, x, c]];
                            }
                            out[[y, x, 3]] = img[[y, x, 3]];
                        }
                    }
                    out
                } else {
                    d3
                }
            }
        };

        Ok(quantized)
    }

    /// Upscales an image by nearest-neighbor replication.
    ///
    /// Each pixel is replicated `scale_x` times horizontally and `scale_y` times vertically.
    /// This preserves the hard edges characteristic of pixel art.
    ///
    /// # Arguments
    ///
    /// * `img` - Input image as f64 array
    ///
    /// # Returns
    ///
    /// Upscaled image with dimensions multiplied by scale factors.
    fn upscale_by_replication(&self, img: &Array3<f64>) -> Array3<f64> {
        let (height, width, channels) = img.dim();
        let (scale_x, scale_y) = self.config.upscale;

        if scale_x == 1 && scale_y == 1 {
            return img.clone();
        }

        let new_height = height * scale_y;
        let new_width = width * scale_x;
        let mut upscaled = Array3::<f64>::zeros((new_height, new_width, channels));

        for y in 0..new_height {
            for x in 0..new_width {
                let src_y = y / scale_y;
                let src_x = x / scale_x;

                for c in 0..channels {
                    upscaled[[y, x, c]] = img[[src_y, src_x, c]];
                }
            }
        }

        upscaled
    }

    /// Applies an edge overlay using Sobel gradient magnitude.
    ///
    /// The edge detection uses the Sobel operator to find edges, then blends
    /// the configured edge color onto the original image. Edge visibility is
    /// adaptive:
    /// - On light backgrounds (luma > 0.5): edges are darkened (30% of color)
    /// - On dark backgrounds: edges are lightened (max 30% brightness)
    ///
    /// # Arguments
    ///
    /// * `img` - Input RGB image as f64 array
    ///
    /// # Returns
    ///
    /// Image with edge overlay blended on top.
    fn apply_edge_overlay(&self, img: &Array3<f64>) -> Array3<f64> {
        let (h, w, c) = img.dim();
        let edges = sobel_filter(img);
        let (cr, cg, cb) = self.config.edge_color;
        let a = self.config.edge_intensity.clamp(0.0, 1.0);
        let mut out = img.clone();

        // BT.709 luminance coefficients for adaptive edge coloring
        const LUMA_R: f64 = 0.2126;
        const LUMA_G: f64 = 0.7152;
        const LUMA_B: f64 = 0.0722;

        // Apply threshold and adaptive tone mapping for better edge visibility
        for y in 0..h {
            for x in 0..w {
                // Get edge magnitude
                let m = edges[[y, x, 0]];

                // Apply threshold to make edges sharper (only show strong edges)
                let threshold = self.config.edge_threshold.clamp(0.0, 1.0);
                let edge_strength = if m > threshold {
                    ((m - threshold) / (1.0 - threshold)).min(1.0)
                } else {
                    0.0
                };

                // Calculate luminance of pixel for adaptive edge color
                let luma = img[[y, x, 0]] * LUMA_R + img[[y, x, 1]] * LUMA_G + img[[y, x, 2]] * LUMA_B;

                // Adaptive edge color: invert edge color on light backgrounds for better visibility
                let (edge_r, edge_g, edge_b) = if luma > 0.5 {
                    // Light background: darken edges
                    (cr * 0.3, cg * 0.3, cb * 0.3)
                } else {
                    // Dark background: use original or lighten edges
                    (cr.max(0.3), cg.max(0.3), cb.max(0.3))
                };

                // Blend with stronger contrast
                let t = (edge_strength * a).clamp(0.0, 1.0);
                out[[y, x, 0]] = (1.0 - t) * img[[y, x, 0]] + t * edge_r;
                out[[y, x, 1]] = (1.0 - t) * img[[y, x, 1]] + t * edge_g;
                out[[y, x, 2]] = (1.0 - t) * img[[y, x, 2]] + t * edge_b;
                if c > 3 {
                    out[[y, x, 3]] = img[[y, x, 3]];
                }
            }
        }
        out
    }

    /// Extracts pixel data from an image for clustering analysis.
    ///
    /// Converts the image to a 2D array where each row is a pixel's RGB values
    /// normalized to [0, 1] range. This format is suitable for KMeans or BGM
    /// clustering algorithms.
    ///
    /// # Arguments
    ///
    /// * `img` - The input image to extract data from
    ///
    /// # Returns
    ///
    /// A 2D array of shape (width * height, 3) containing RGB values.
    fn extract_pixel_data(&self, img: &image::types::Image) -> Result<Array2<f64>> {
        let total_pixels = img.width * img.height;
        let mut pixel_data = Array2::<f64>::zeros((total_pixels, 3));

        let mut pixel_idx = 0;
        for y in 0..img.height {
            for x in 0..img.width {
                // Extract RGB values and normalize to [0,1]
                pixel_data[[pixel_idx, 0]] = img.data[[y, x, 0]] as f64 / 255.0;
                pixel_data[[pixel_idx, 1]] = img.data[[y, x, 1]] as f64 / 255.0;
                pixel_data[[pixel_idx, 2]] = img.data[[y, x, 2]] as f64 / 255.0;
                pixel_idx += 1;
            }
        }

        Ok(pixel_data)
    }
}

/// Converts sRGB colors to CIE LAB color space.
///
/// This helper function mirrors the implementation in `processing::color_space`
/// but operates on single colors rather than full images. Used for palette
/// conversion to LAB space.
///
/// # Arguments
///
/// * `r_srgb` - Red component in sRGB space (0.0-1.0)
/// * `g_srgb` - Green component in sRGB space (0.0-1.0)
/// * `b_srgb` - Blue component in sRGB space (0.0-1.0)
///
/// # Returns
///
/// A tuple of (L*, a*, b*) where:
/// - L* is lightness (0-100)
/// - a* is green-red opponent channel
/// - b* is blue-yellow opponent channel
fn rgb_linear_to_lab_srgb(r_srgb: f64, g_srgb: f64, b_srgb: f64) -> (f64, f64, f64) {
    fn srgb_to_linear(u: f64) -> f64 {
        if u <= SRGB_THRESHOLD {
            u / SRGB_SCALE
        } else {
            ((u + SRGB_OFFSET) / 1.055).powf(SRGB_GAMMA)
        }
    }

    fn f_lab(t: f64) -> f64 {
        let breakpoint_cubed = LAB_BREAKPOINT.powi(3);
        if t > breakpoint_cubed {
            t.cbrt()
        } else {
            t / LAB_SCALE + LAB_OFFSET
        }
    }

    let r = srgb_to_linear(r_srgb);
    let g = srgb_to_linear(g_srgb);
    let b = srgb_to_linear(b_srgb);
    let x = r * SRGB_TO_XYZ[0] + g * SRGB_TO_XYZ[1] + b * SRGB_TO_XYZ[2];
    let y = r * SRGB_TO_XYZ[3] + g * SRGB_TO_XYZ[4] + b * SRGB_TO_XYZ[5];
    let z = r * SRGB_TO_XYZ[6] + g * SRGB_TO_XYZ[7] + b * SRGB_TO_XYZ[8];
    let xr = x / XYZ_XN;
    let yr = y / XYZ_YN;
    let zr = z / XYZ_ZN;
    let fx = f_lab(xr);
    let fy = f_lab(yr);
    let fz = f_lab(zr);
    (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
}

// =============================================================================
// PyxConfigBuilder - Builder pattern for constructing Pyx from CLI args
// =============================================================================

/// Builder for constructing a configured `Pyx` instance from CLI arguments.
///
/// This builder eliminates code duplication across `run_image`, `run_video_cli`,
/// and `run_video` functions by centralizing the Pyx configuration logic.
///
/// # Example
///
/// ```ignore
/// use pixelate_r::{Pyx, PyxConfigBuilder};
/// use pixelate_r::cli::CliArgs;
///
/// let args: CliArgs = get_args();
/// let palette = args.parse_palette().unwrap();
/// let dither = args.parse_dither().unwrap();
///
/// let pyx = PyxConfigBuilder::new(palette, dither)
///     .with_size_or_factor(args.width, args.height, args.factor)
///     .with_upscale(args.upscale)
///     .with_depth(args.depth)
///     .with_sobel_size(args.sobel)
///     .with_alpha_threshold(args.alpha)
///     .with_svd_enabled(!args.nosvd)
///     .with_quiet(args.quiet)
///     .with_clahe_strength(args.clahe)
///     .with_hsv_sat_mul(args.sat)
///     .with_hsv_val_mul(args.val)
///     .with_edge_overlay(args.edge_overlay, args.edge_intensity, args.edge_threshold)
///     .with_dither_strength(args.dither_strength)
///     .with_brightness_contrast(args.brightness, args.contrast)
///     .build();
/// ```
pub struct PyxConfigBuilder {
    palette: Palette,
    dither: DitherMode,
    width: Option<usize>,
    height: Option<usize>,
    factor: Option<usize>,
    upscale: Option<(usize, usize)>,
    depth: usize,
    sobel_size: usize,
    alpha_threshold: f64,
    svd_enabled: bool,
    quiet: bool,
    clahe_strength: f64,
    hsv_sat_mul: f64,
    hsv_val_mul: f64,
    edge_overlay: bool,
    edge_intensity: f64,
    edge_threshold: f64,
    edge_color: (f64, f64, f64),
    dither_strength: f64,
    brightness: f64,
    contrast: f64,
}

impl PyxConfigBuilder {
    /// Creates a new builder with required palette and dithering mode.
    pub fn new(palette: Palette, dither: DitherMode) -> Self {
        Self {
            palette,
            dither,
            width: None,
            height: None,
            factor: None,
            upscale: None,
            depth: DEPTH_DEFAULT,
            sobel_size: SOBEL_SIZE_DEFAULT,
            alpha_threshold: ALPHA_THRESHOLD_DEFAULT,
            svd_enabled: true,
            quiet: false,
            clahe_strength: CLAHE_STRENGTH_DEFAULT,
            hsv_sat_mul: HSV_SAT_MUL_DEFAULT,
            hsv_val_mul: HSV_VAL_MUL_DEFAULT,
            edge_overlay: false,
            edge_intensity: EDGE_INTENSITY_DEFAULT,
            edge_threshold: EDGE_THRESHOLD_DEFAULT,
            edge_color: (0.0, 0.0, 0.0), // Black edges by default
            dither_strength: DITHER_STRENGTH_DEFAULT,
            brightness: BRIGHTNESS_DEFAULT,
            contrast: CONTRAST_DEFAULT,
        }
    }

    /// Sets explicit target dimensions or factor-based scaling.
    ///
    /// Priority: explicit width/height > factor > no scaling.
    pub fn with_size_or_factor(
        mut self,
        width: Option<usize>,
        height: Option<usize>,
        factor: Option<usize>,
    ) -> Self {
        self.width = width;
        self.height = height;
        self.factor = factor;
        self
    }

    /// Sets the upscaling multiplier.
    pub fn with_upscale(mut self, upscale: Option<(usize, usize)>) -> Self {
        self.upscale = upscale;
        self
    }

    /// Sets the downsampling depth (iterations).
    pub fn with_depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }

    /// Sets the Sobel operator kernel size.
    pub fn with_sobel_size(mut self, sobel_size: usize) -> Self {
        self.sobel_size = sobel_size;
        self
    }

    /// Sets the alpha transparency threshold.
    pub fn with_alpha_threshold(mut self, alpha_threshold: f64) -> Self {
        self.alpha_threshold = alpha_threshold;
        self
    }

    /// Enables or disables SVD noise reduction.
    pub fn with_svd_enabled(mut self, enabled: bool) -> Self {
        self.svd_enabled = enabled;
        self
    }

    /// Sets quiet mode (suppress progress output).
    pub fn with_quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    /// Sets CLAHE (Contrast Limited Adaptive Histogram Equalization) strength.
    pub fn with_clahe_strength(mut self, strength: f64) -> Self {
        self.clahe_strength = strength;
        self
    }

    /// Sets HSV saturation multiplier.
    pub fn with_hsv_sat_mul(mut self, multiplier: f64) -> Self {
        self.hsv_sat_mul = multiplier;
        self
    }

    /// Sets HSV value/brightness multiplier.
    pub fn with_hsv_val_mul(mut self, multiplier: f64) -> Self {
        self.hsv_val_mul = multiplier;
        self
    }

    /// Configures edge overlay settings.
    pub fn with_edge_overlay(
        mut self,
        enabled: bool,
        intensity: f64,
        threshold: f64,
    ) -> Self {
        self.edge_overlay = enabled;
        self.edge_intensity = intensity;
        self.edge_threshold = threshold;
        self
    }

    /// Sets edge color for overlay.
    pub fn with_edge_color(mut self, r: f64, g: f64, b: f64) -> Self {
        self.edge_color = (r, g, b);
        self
    }

    /// Sets dithering strength multiplier.
    pub fn with_dither_strength(mut self, strength: f64) -> Self {
        self.dither_strength = strength;
        self
    }

    /// Sets brightness and contrast adjustments.
    pub fn with_brightness_contrast(mut self, brightness: f64, contrast: f64) -> Self {
        self.brightness = brightness;
        self.contrast = contrast;
        self
    }

    /// Builds the configured `Pyx` instance.
    pub fn build(self) -> Pyx {
        let mut pyx = Pyx::new()
            .with_palette(self.palette)
            .with_dither(self.dither);

        // Apply size/factor
        if let (Some(w), Some(h)) = (self.width, self.height) {
            pyx = pyx.with_size(w, h);
        } else if let Some(f) = self.factor {
            pyx = pyx.with_factor(f);
        }

        // Apply upscale
        if let Some((w, h)) = self.upscale {
            pyx.config.upscale = (w, h);
        }

        // Apply all other config fields
        pyx.config.depth = self.depth;
        pyx.config.sobel_size = self.sobel_size;
        pyx.config.alpha_threshold = self.alpha_threshold;
        pyx.config.svd_enabled = self.svd_enabled;
        pyx.config.quiet = self.quiet;
        pyx.config.clahe_strength = self.clahe_strength;
        pyx.config.hsv_sat_mul = self.hsv_sat_mul;
        pyx.config.hsv_val_mul = self.hsv_val_mul;
        pyx.config.edge_overlay = self.edge_overlay;
        pyx.config.edge_intensity = self.edge_intensity;
        pyx.config.edge_threshold = self.edge_threshold;
        pyx.config.edge_color = self.edge_color;
        pyx.config.dither_strength = self.dither_strength;
        pyx.config.brightness = self.brightness;
        pyx.config.contrast = self.contrast;

        pyx
    }
}
