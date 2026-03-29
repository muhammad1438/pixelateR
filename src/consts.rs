//! Constants used throughout the PixelateR library.
//!
//! This module centralizes magic numbers and configuration defaults
//! for maintainability and consistency.

// ============================================================================
// Color Space Constants
// ============================================================================

/// BT.709 luma coefficient for red channel (used in edge detection and luminance calculations)
pub const LUMA_R: f64 = 0.2126;

/// BT.709 luma coefficient for green channel
pub const LUMA_G: f64 = 0.7152;

/// BT.709 luma coefficient for blue channel
pub const LUMA_B: f64 = 0.0722;

// ============================================================================
// sRGB to LAB Conversion Constants
// ============================================================================

/// sRGB to linear RGB conversion threshold
pub const SRGB_THRESHOLD: f64 = 0.04045;

/// sRGB gamma correction exponent
pub const SRGB_GAMMA: f64 = 2.4;

/// sRGB linear scale factor
pub const SRGB_SCALE: f64 = 12.92;

/// sRGB offset values
pub const SRGB_OFFSET: f64 = 0.055;

/// CIE XYZ reference white (D65 illuminant) - X component
pub const XYZ_XN: f64 = 0.95047;

/// CIE XYZ reference white (D65 illuminant) - Y component
pub const XYZ_YN: f64 = 1.00000;

/// CIE XYZ reference white (D65 illuminant) - Z component
pub const XYZ_ZN: f64 = 1.08883;

/// LAB f(t) breakpoint (6/29)
pub const LAB_BREAKPOINT: f64 = 6.0 / 29.0;

/// LAB offset constant (4/29)
pub const LAB_OFFSET: f64 = 4.0 / 29.0;

/// LAB linear scale factor ((29/6)^2 / 3 = 841/108 ≈ 7.787)
pub const LAB_SCALE: f64 = 841.0 / 108.0;

/// sRGB to XYZ transformation matrix (D65)
#[rustfmt::skip]
pub const SRGB_TO_XYZ: [f64; 9] = [
    // R        G        B
    0.4124564, 0.3575761, 0.1804375, // X
    0.2126729, 0.7151522, 0.0721750, // Y
    0.0193339, 0.1191920, 0.9503041, // Z
];

// ============================================================================
// SVD (Singular Value Decomposition) Constants
// ============================================================================

/// Default number of SVD components for noise reduction
pub const SVD_DEFAULT_COMPONENTS: usize = 5;

// ============================================================================
// Alpha Channel Constants
// ============================================================================

/// Default alpha transparency threshold (pixels below this are treated as transparent)
pub const ALPHA_THRESHOLD_DEFAULT: f64 = 0.6;

/// Alpha dilation kernel size
pub const ALPHA_DILATE_KERNEL_SIZE: usize = 3;

// ============================================================================
// Edge Detection Constants
// ============================================================================

/// Default Sobel operator kernel size
pub const SOBEL_SIZE_DEFAULT: usize = 3;

/// Minimum Sobel kernel size
pub const SOBEL_SIZE_MIN: usize = 2;

/// Default edge overlay intensity
pub const EDGE_INTENSITY_DEFAULT: f64 = 0.5;

/// Default edge detection threshold
pub const EDGE_THRESHOLD_DEFAULT: f64 = 0.15;

/// Minimum edge detection threshold
pub const EDGE_THRESHOLD_MIN: f64 = 0.0;

/// Maximum edge detection threshold
pub const EDGE_THRESHOLD_MAX: f64 = 1.0;

/// Edge tone mapping factor for light backgrounds (darkens edges)
pub const EDGE_LIGHT_BG_FACTOR: f64 = 0.3;

/// Minimum edge brightness for dark backgrounds
pub const EDGE_DARK_BG_MIN_BRIGHTNESS: f64 = 0.3;

/// Luminance threshold for adaptive edge coloring (0.5 = mid-gray)
pub const EDGE_ADAPTIVE_LUMA_THRESHOLD: f64 = 0.5;

// ============================================================================
// Brightness and Contrast Constants
// ============================================================================

/// Default brightness adjustment (0.0 = no change)
pub const BRIGHTNESS_DEFAULT: f64 = 0.0;

/// Minimum brightness adjustment
pub const BRIGHTNESS_MIN: f64 = -1.0;

/// Maximum brightness adjustment
pub const BRIGHTNESS_MAX: f64 = 1.0;

/// Default contrast adjustment (0.0 = no change)
pub const CONTRAST_DEFAULT: f64 = 0.0;

/// Minimum contrast adjustment
pub const CONTRAST_MIN: f64 = -1.0;

/// Maximum contrast adjustment
pub const CONTRAST_MAX: f64 = 1.0;

/// Epsilon for float comparison (brightness/contrast quick return)
pub const BRIGHTNESS_CONTRAST_EPSILON: f64 = 1e-6;

// ============================================================================
// HSV Adjustment Constants
// ============================================================================

/// Default HSV saturation multiplier (1.0 = no change)
pub const HSV_SAT_MUL_DEFAULT: f64 = 1.2;

/// Default HSV value/brightness multiplier (1.0 = no change)
pub const HSV_VAL_MUL_DEFAULT: f64 = 1.2;

// ============================================================================
// CLAHE (Contrast Limited Adaptive Histogram Equalization) Constants
// ============================================================================

/// Default CLAHE strength
pub const CLAHE_STRENGTH_DEFAULT: f64 = 0.4;

/// Minimum CLAHE strength
pub const CLAHE_STRENGTH_MIN: f64 = 0.0;

/// Maximum CLAHE strength
pub const CLAHE_STRENGTH_MAX: f64 = 1.0;

// ============================================================================
// Dithering Constants
// ============================================================================

/// Default dithering strength
pub const DITHER_STRENGTH_DEFAULT: f64 = 0.13;

/// Minimum dithering strength
pub const DITHER_STRENGTH_MIN: f64 = 0.0;

/// Maximum dithering strength
pub const DITHER_STRENGTH_MAX: f64 = 1.0;

// ============================================================================
// Image Processing Constants
// ============================================================================

/// Default downscaling factor
pub const FACTOR_DEFAULT: usize = 4;

/// Minimum downscaling factor
pub const FACTOR_MIN: usize = 1;

/// Maximum downscaling factor
pub const FACTOR_MAX: usize = 20;

/// Default downsampling depth (iterations)
pub const DEPTH_DEFAULT: usize = 1;

/// Minimum upscaled dimension
pub const MIN_DIMENSION: usize = 1;

// ============================================================================
// Palette Constants
// ============================================================================

/// Default palette color count for auto-generation
pub const PALETTE_COUNT_DEFAULT: usize = 8;

/// Minimum palette colors
pub const PALETTE_COUNT_MIN: usize = 1;

/// Maximum palette colors
pub const PALETTE_COUNT_MAX: usize = 256;

// ============================================================================
// Video Processing Constants
// ============================================================================

/// Default video quality preset
pub const VIDEO_QUALITY_DEFAULT: &str = "medium";

/// Default video bitrate for "low" quality (kbps)
pub const VIDEO_BITRATE_LOW_KBPS: u32 = 1500;

/// Default video bitrate for "medium" quality (kbps)
pub const VIDEO_BITRATE_MEDIUM_KBPS: u32 = 4000;

/// Default video bitrate for "high" quality (kbps)
pub const VIDEO_BITRATE_HIGH_KBPS: u32 = 8000;

/// Default video bitrate for "custom" quality (kbps)
pub const VIDEO_BITRATE_CUSTOM_KBPS: u32 = 4000;

// ============================================================================
// TAR Archive Constants (for frame export)
// ============================================================================

/// TAR header size in bytes
pub const TAR_HEADER_SIZE: usize = 512;

/// TAR block size in bytes
pub const TAR_BLOCK_SIZE: usize = 512;

/// TAR end-of-archive blocks (two empty 512-byte blocks)
pub const TAR_END_BLOCKS: usize = 2;

/// TAR file mode (0644 in octal = rw-r--r--)
pub const TAR_FILE_MODE: u32 = 0o644;

/// TAR magic string "ustar"
pub const TAR_MAGIC: &str = "ustar";

/// TAR version "00"
pub const TAR_VERSION: &str = "00";

// ============================================================================
// Upscaling Constants
// ============================================================================

/// Default upscale X multiplier
pub const UPSCALE_X_DEFAULT: usize = 1;

/// Default upscale Y multiplier
pub const UPSCALE_Y_DEFAULT: usize = 1;

// ============================================================================
// Probability Calculation Constants
// ============================================================================

/// Small epsilon value to prevent division by zero in probability calculations
pub const PROBABILITY_EPSILON: f64 = 1e-10;

/// Maximum colors for fixed-size distance array (stack-allocated optimization)
pub const MAX_COLORS_FIXED: usize = 256;
