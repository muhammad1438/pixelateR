use clap::Parser;
use std::path::PathBuf;

/// PixelateR: Convert images to pixel art with dithering and palette control
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct CliArgs {
    /// Input image file
    #[arg(value_name = "INFILE")]
    pub input: PathBuf,

    /// Output image file
    #[arg(value_name = "OUTFILE")]
    pub output: PathBuf,

    /// Target width (overrides factor)
    #[arg(long)]
    pub width: Option<usize>,

    /// Target height (overrides factor)
    #[arg(long)]
    pub height: Option<usize>,

    /// Downscaling factor (e.g., 4 means 1/4 size)
    #[arg(long)]
    pub factor: Option<usize>,

    /// Upscaling factor (width,height) e.g., "2,2"
    #[arg(long, value_parser = parse_upscale)]
    pub upscale: Option<(usize, usize)>,

    /// Number of downsampling iterations
    #[arg(long, default_value = "1")]
    pub depth: usize,

    /// Palette: integer for auto-gen count or name (e.g., "MonoBW", "Pico8")
    #[arg(long, default_value = "8")]
    pub palette: String,

    /// Dithering mode: none, naive, bayer, floyd, atkinson
    #[arg(long, default_value = "none")]
    pub dither: String,

    /// Sobel operator size for gradient-based downsampling
    #[arg(long, default_value = "3")]
    pub sobel: usize,

    /// Alpha transparency threshold (0.0-1.0)
    #[arg(long, default_value = "0.6")]
    pub alpha: f64,

    /// Disable truncated SVD preprocessing
    #[arg(long)]
    pub nosvd: bool,

    /// Sequence/video mode
    #[arg(long)]
    pub sequence: bool,

    /// Re-fit palette on keyframes in sequence mode
    #[arg(long)]
    pub refit: bool,

    /// Padding for sequence mode (top,bottom) - not implemented
    #[arg(long, value_parser = parse_padding)]
    pub pad: Option<(usize, usize)>,

    /// Keyframe detection interval (frames between refits)
    #[arg(long)]
    pub keyframe: Option<usize>,

    /// Sensitivity for scene change detection (0.0-1.0)
    #[arg(long)]
    pub sensitivity: Option<f64>,

    /// Video codec (h264, h265, vp9) - only for video output
    #[arg(long, default_value = "h264")]
    pub codec: String,

    /// Target video bitrate in kbps (e.g., 4000). Overrides quality preset if set.
    #[arg(long)]
    pub bitrate: Option<u32>,

    /// Quality preset for video export (low, medium, high, custom)
    #[arg(long, default_value = "medium")]
    pub quality: String,

    /// Auto-detect letterbox bars and crop them before processing (top/bottom)
    #[arg(long)]
    pub auto_crop: bool,

    /// Output frame rate (for video) - if not set, uses input fps
    #[arg(long)]
    pub fps: Option<f64>,

    /// Suppress progress output
    #[arg(long, short)]
    pub quiet: bool,

    /// CLAHE strength (0.0-1.0)
    #[arg(long, default_value = "0.4")]
    pub clahe: f64,

    /// HSV saturation multiplier
    #[arg(long, default_value = "1.2")]
    pub sat: f64,

    /// HSV value multiplier
    #[arg(long, default_value = "1.2")]
    pub val: f64,

    /// Enable edge overlay
    #[arg(long)]
    pub edge_overlay: bool,

    /// Edge overlay intensity
    #[arg(long, default_value = "0.5")]
    pub edge_intensity: f64,

    /// Edge detection threshold
    #[arg(long, default_value = "0.15")]
    pub edge_threshold: f64,

    /// Dithering strength
    #[arg(long, default_value = "0.13")]
    pub dither_strength: f64,

    /// Brightness adjustment (-1.0 to 1.0)
    #[arg(long, default_value = "0.0")]
    pub brightness: f64,

    /// Contrast adjustment (-1.0 to 1.0)
    #[arg(long, default_value = "0.0")]
    pub contrast: f64,
}

fn parse_upscale(s: &str) -> Result<(usize, usize), String> {
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() != 2 {
        return Err(format!("upscale must be 'width,height', got: {}", s));
    }
    let width = parts[0]
        .parse::<usize>()
        .map_err(|e| format!("invalid width: {}", e))?;
    let height = parts[1]
        .parse::<usize>()
        .map_err(|e| format!("invalid height: {}", e))?;
    Ok((width, height))
}

fn parse_padding(s: &str) -> Result<(usize, usize), String> {
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() != 2 {
        return Err(format!("pad must be 'top,bottom', got: {}", s));
    }
    let top = parts[0]
        .parse::<usize>()
        .map_err(|e| format!("invalid top padding: {}", e))?;
    let bottom = parts[1]
        .parse::<usize>()
        .map_err(|e| format!("invalid bottom padding: {}", e))?;
    Ok((top, bottom))
}

impl CliArgs {
    /// Parse palette string to Palette enum
    pub fn parse_palette(&self) -> Result<crate::palette::Palette, String> {
        use crate::palette::{predefined::PredefinedPalette, Palette};

        // Try to parse as integer (auto-generate)
        if let Ok(n) = self.palette.parse::<usize>() {
            if n == 0 || n > 256 {
                return Err(format!("palette count must be 1-256, got: {}", n));
            }
            return Ok(Palette::AutoGenerated(n));
        }

        // Try to parse as predefined palette name
        match self.palette.as_str() {
            "MonoBW" | "monobw" => Ok(Palette::Predefined(PredefinedPalette::MonoBW)),
            "Pico8" | "pico8" => Ok(Palette::Predefined(PredefinedPalette::Pico8)),
            "GameBoyOriginal" | "gameboy" => {
                Ok(Palette::Predefined(PredefinedPalette::GameBoyOriginal))
            }
            "MicrosoftWindows16" | "windows16" => {
                Ok(Palette::Predefined(PredefinedPalette::MicrosoftWindows16))
            }
            _ => Err(format!("unknown palette: {}", self.palette)),
        }
    }

    /// Parse dither string to DitherMode enum
    pub fn parse_dither(&self) -> Result<crate::dithering::DitherMode, String> {
        use crate::dithering::DitherMode;

        match self.dither.to_lowercase().as_str() {
            "none" => Ok(DitherMode::None),
            "naive" => Ok(DitherMode::Naive),
            "bayer" => Ok(DitherMode::Bayer),
            "floyd" | "floyd-steinberg" => Ok(DitherMode::Floyd),
            "atkinson" => Ok(DitherMode::Atkinson),
            "riemersma" => Ok(DitherMode::Riemersma),
            _ => Err(format!("unknown dither mode: {}", self.dither)),
        }
    }

    /// Validate arguments
    pub fn validate(&self) -> Result<(), String> {
        // Video mode validation
        #[cfg(not(feature = "video"))]
        if self.sequence {
            return Err("sequence mode requires --features video at build time".to_string());
        }

        if self.alpha < 0.0 || self.alpha > 1.0 {
            return Err(format!("alpha must be 0.0-1.0, got: {}", self.alpha));
        }

        if let Some(s) = self.sensitivity {
            if s < 0.0 || s > 1.0 {
                return Err(format!("sensitivity must be 0.0-1.0, got: {}", s));
            }
        }

        if self.sobel < 2 {
            return Err(format!("sobel size must be >= 2, got: {}", self.sobel));
        }

        if self.depth == 0 {
            // Depth 0 is allowed (no downsampling)
        }

        // Validate that at least one of width/height/factor is specified or use defaults
        if self.width.is_none() && self.height.is_none() && self.factor.is_none() {
            // This is fine - will use original size
        }

        Ok(())
    }

    /// Resolve target bitrate (bps) from bitrate or quality preset
    pub fn resolve_bitrate_bps(&self) -> u64 {
        if let Some(kbps) = self.bitrate {
            return (kbps as u64) * 1000;
        }
        match self.quality.to_lowercase().as_str() {
            "low" => 1_500_000,
            "high" => 8_000_000,
            "custom" => 4_000_000, // default if custom but not provided
            _ => 4_000_000,        // medium
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_palette_auto() {
        let args = CliArgs {
            input: PathBuf::from("in.png"),
            output: PathBuf::from("out.png"),
            width: None,
            height: None,
            factor: None,
            upscale: None,
            depth: 1,
            palette: "16".to_string(),
            dither: "none".to_string(),
            sobel: 3,
            alpha: 0.6,
            nosvd: false,
            sequence: false,
            refit: false,
            pad: None,
            keyframe: None,
            sensitivity: None,
            codec: "h264".to_string(),
            bitrate: None,
            quality: "medium".to_string(),
            auto_crop: false,
            fps: None,
            quiet: false,
            clahe: 0.4,
            sat: 1.2,
            val: 1.2,
            edge_overlay: false,
            edge_intensity: 0.5,
            edge_threshold: 0.15,
            dither_strength: 0.13,
            brightness: 0.0,
            contrast: 0.0,
        };

        let palette = args.parse_palette().unwrap();
        match palette {
            crate::palette::Palette::AutoGenerated(n) => assert_eq!(n, 16),
            _ => panic!("Expected AutoGenerated palette"),
        }
    }

    #[test]
    fn parse_palette_predefined() {
        let args = CliArgs {
            input: PathBuf::from("in.png"),
            output: PathBuf::from("out.png"),
            width: None,
            height: None,
            factor: None,
            upscale: None,
            depth: 1,
            palette: "Pico8".to_string(),
            dither: "none".to_string(),
            sobel: 3,
            alpha: 0.6,
            nosvd: false,
            sequence: false,
            refit: false,
            pad: None,
            keyframe: None,
            sensitivity: None,
            codec: "h264".to_string(),
            bitrate: None,
            quality: "medium".to_string(),
            auto_crop: false,
            fps: None,
            quiet: false,
            clahe: 0.4,
            sat: 1.2,
            val: 1.2,
            edge_overlay: false,
            edge_intensity: 0.5,
            edge_threshold: 0.15,
            dither_strength: 0.13,
            brightness: 0.0,
            contrast: 0.0,
        };

        let palette = args.parse_palette().unwrap();
        match palette {
            crate::palette::Palette::Predefined(_) => {}
            _ => panic!("Expected Predefined palette"),
        }
    }

    #[test]
    fn parse_dither_modes() {
        let modes = vec!["none", "naive", "bayer", "floyd", "atkinson"];

        for mode in modes {
            let args = CliArgs {
                input: PathBuf::from("in.png"),
                output: PathBuf::from("out.png"),
                width: None,
                height: None,
                factor: None,
                upscale: None,
                depth: 1,
                palette: "8".to_string(),
                dither: mode.to_string(),
                sobel: 3,
                alpha: 0.6,
                nosvd: false,
                sequence: false,
                refit: false,
                pad: None,
                keyframe: None,
                sensitivity: None,
                codec: "h264".to_string(),
                bitrate: None,
                quality: "medium".to_string(),
                auto_crop: false,
                fps: None,
                quiet: false,
                clahe: 0.4,
                sat: 1.2,
                val: 1.2,
                edge_overlay: false,
                edge_intensity: 0.5,
                edge_threshold: 0.15,
                dither_strength: 0.13,
                brightness: 0.0,
                contrast: 0.0,
            };

            assert!(
                args.parse_dither().is_ok(),
                "Failed to parse dither: {}",
                mode
            );
        }
    }

    #[test]
    fn validate_args() {
        let args = CliArgs {
            input: PathBuf::from("in.png"),
            output: PathBuf::from("out.png"),
            width: None,
            height: None,
            factor: Some(4),
            upscale: None,
            depth: 1,
            palette: "8".to_string(),
            dither: "none".to_string(),
            sobel: 3,
            alpha: 0.6,
            nosvd: false,
            sequence: false,
            refit: false,
            pad: None,
            keyframe: None,
            sensitivity: None,
            codec: "h264".to_string(),
            bitrate: None,
            quality: "medium".to_string(),
            auto_crop: false,
            fps: None,
            quiet: false,
            clahe: 0.4,
            sat: 1.2,
            val: 1.2,
            edge_overlay: false,
            edge_intensity: 0.5,
            edge_threshold: 0.15,
            dither_strength: 0.13,
            brightness: 0.0,
            contrast: 0.0,
        };

        assert!(args.validate().is_ok());
    }
}
