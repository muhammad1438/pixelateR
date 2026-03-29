use super::{VideoCodec, VideoExportOptions, VideoReader, VideoWriter};
use crate::Pyx;
use anyhow::Result;
use std::path::Path;

/// Configuration for sequence processing
#[derive(Debug, Clone)]
pub struct SequenceConfig {
    /// Re-fit palette on keyframes
    pub refit_palette: bool,
    /// Frames between palette refits (if None, only on scene changes)
    pub keyframe_interval: Option<usize>,
    /// Scene change detection sensitivity (0.0-1.0)
    pub sensitivity: Option<f64>,
    /// Preserve audio track from input
    pub preserve_audio: bool,
    /// Output codec
    pub codec: VideoCodec,
    /// Output bitrate
    pub bitrate_bps: u64,
    /// Crop letterbox bars from top/bottom
    pub pad_top: usize,
    pub pad_bottom: usize,
    /// Auto-detect letterbox crop from first frame
    pub auto_crop: bool,
}

impl Default for SequenceConfig {
    fn default() -> Self {
        Self {
            refit_palette: false,
            keyframe_interval: None,
            sensitivity: None,
            preserve_audio: false,
            codec: VideoCodec::H264,
            bitrate_bps: 4_000_000,
            pad_top: 0,
            pad_bottom: 0,
            auto_crop: false,
        }
    }
}

/// Sequence processor for video frame-by-frame processing
pub struct SequenceProcessor {
    config: SequenceConfig,
}

impl SequenceProcessor {
    pub fn new(config: SequenceConfig) -> Self {
        Self { config }
    }

    /// Process a video file
    pub fn process_video<F>(
        &self,
        input: impl AsRef<Path>,
        output: impl AsRef<Path>,
        pyx: &mut Pyx,
        progress_callback: F,
    ) -> Result<()>
    where
        F: Fn(usize, usize),
    {
        // Open input video
        let mut reader = VideoReader::open(&input)?;
        let metadata = reader.metadata();

        if !pyx.config.quiet {
            println!(
                "Input video: {}x{}, {:.2} fps, {} frames",
                metadata.width, metadata.height, metadata.fps, metadata.frame_count
            );
        }

        // Detect crop if requested using the first frame
        let mut crop_top = self.config.pad_top;
        let mut crop_bottom = self.config.pad_bottom;
        let first_frame = reader.frames().next().transpose()?;
        if let Some(frame) = first_frame.as_ref() {
            if self.config.auto_crop {
                let (t, b) = detect_letterbox(frame);
                crop_top = t;
                crop_bottom = b;
            }
        }

        // Calculate output dimensions (apply crop before size transforms)
        let cropped_h = metadata.height.saturating_sub(crop_top + crop_bottom);
        let (out_width, out_height) = self.calculate_output_size(pyx, metadata.width, cropped_h);

        // Create output video writer
        let export_opts = VideoExportOptions {
            bitrate_bps: self.config.bitrate_bps,
        };
        let mut writer = VideoWriter::create(
            &output,
            metadata.fps,
            out_width,
            out_height,
            self.config.codec,
            &export_opts,
        )?;

        if !pyx.config.quiet {
            println!(
                "Output video: {}x{}, {:.2} fps",
                out_width, out_height, metadata.fps
            );
            println!("Processing frames...");
        }

        // Create keyframe detector if needed
        let mut keyframe_detector =
            if self.config.refit_palette && self.config.sensitivity.is_some() {
                Some(super::KeyframeDetector::new(
                    self.config.sensitivity.unwrap(),
                ))
            } else {
                None
            };

        // Process frames
        // Prepare iterator: if we consumed first frame, start with it then continue frames()
        let mut frame_idx = 0;
        let mut iter = reader.frames();
        // Note: if we peeked first_frame above, reuse it first
        let mut pending_first = first_frame;
        loop {
            let frame = if let Some(f) = pending_first.take() {
                f
            } else if let Some(fr) = iter.next() {
                fr?
            } else {
                break;
            };

            // Apply cropping (top/bottom)
            let frame = if crop_top > 0 || crop_bottom > 0 {
                crop_image(&frame, crop_top, crop_bottom)
            } else {
                frame
            };

            // Determine if this is a keyframe
            let is_keyframe = self.is_keyframe(frame_idx, &frame, &mut keyframe_detector);

            // Fit palette on first frame or keyframes
            if frame_idx == 0 || (self.config.refit_palette && is_keyframe) {
                pyx.fit(&frame)?;
            }

            // Transform frame
            let processed = pyx.transform(&frame)?;

            // Write to output
            writer.write_frame(&processed)?;

            // Report progress
            frame_idx += 1;
            progress_callback(frame_idx, metadata.frame_count);

            if !pyx.config.quiet && frame_idx % 30 == 0 {
                let percent = (frame_idx as f64 / metadata.frame_count as f64 * 100.0) as usize;
                println!(
                    "  Frame {}/{} ({}%)",
                    frame_idx, metadata.frame_count, percent
                );
            }
        }

        // Finalize video
        writer.finalize()?;

        if !pyx.config.quiet {
            println!("Video processing complete! Processed {} frames", frame_idx);
        }

        // TODO: Audio passthrough (requires ffmpeg CLI)
        if self.config.preserve_audio {
            if !pyx.config.quiet {
                println!("Warning: Audio passthrough not yet implemented");
            }
        }

        Ok(())
    }

    fn is_keyframe(
        &self,
        frame_idx: usize,
        frame: &crate::image::types::Image,
        detector: &mut Option<super::KeyframeDetector>,
    ) -> bool {
        // Check interval-based keyframes
        if let Some(interval) = self.config.keyframe_interval {
            if frame_idx % interval == 0 {
                return true;
            }
        }

        // Check scene change detection
        if let Some(detector) = detector {
            return detector.is_keyframe(frame);
        }

        false
    }

    fn calculate_output_size(
        &self,
        pyx: &Pyx,
        input_width: usize,
        input_height: usize,
    ) -> (usize, usize) {
        // Apply size transformations from Pyx config
        let (width, height) = if let (Some(w), Some(h)) = (pyx.config.width, pyx.config.height) {
            (w, h)
        } else if let Some(factor) = pyx.config.factor {
            (input_width / factor, input_height / factor)
        } else {
            (input_width, input_height)
        };

        // Apply upscale
        let (scale_x, scale_y) = pyx.config.upscale;
        (width * scale_x, height * scale_y)
    }
}

fn crop_image(
    img: &crate::image::types::Image,
    pad_top: usize,
    pad_bottom: usize,
) -> crate::image::types::Image {
    let h = img.height;
    let w = img.width;
    let c = img.channels;
    let start = pad_top.min(h);
    let end = h.saturating_sub(pad_bottom);
    let new_h = end.saturating_sub(start);
    let mut out = crate::image::types::Image::new(w, new_h, c);
    for y in 0..new_h {
        for x in 0..w {
            for ch in 0..c {
                out.data[[y, x, ch]] = img.data[[y + start, x, ch]];
            }
        }
    }
    out
}

fn detect_letterbox(img: &crate::image::types::Image) -> (usize, usize) {
    // Simple luma mean/variance scan top and bottom
    let w = img.width;
    let h = img.height;
    let c = img.channels;
    let mut is_dark_row = |y: usize| -> bool {
        let mut sum: f64 = 0.0;
        let mut sum2: f64 = 0.0;
        for x in 0..w {
            let r = img.data[[y, x, 0]] as f64;
            let g = img.data[[y, x, 1]] as f64;
            let b = img.data[[y, x, 2]] as f64;
            let yv = 0.2126 * r + 0.7152 * g + 0.0722 * b; // 0..255
            sum += yv;
            sum2 += yv * yv;
        }
        let mean = sum / (w as f64);
        let var = (sum2 / (w as f64)) - mean * mean;
        mean < 8.0 && var < 16.0
    };
    let mut top = 0usize;
    for y in 0..(h.min(200).max((h as f64 * 0.3) as usize)) {
        if is_dark_row(y) {
            top += 1;
        } else {
            break;
        }
    }
    let mut bottom = 0usize;
    let start = h
        .saturating_sub((h as f64 * 0.3) as usize)
        .max(h.saturating_sub(200));
    for y in (start..h).rev() {
        if is_dark_row(y) {
            bottom += 1;
        } else {
            break;
        }
    }
    (top, bottom)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequence_config_default() {
        let config = SequenceConfig::default();
        assert!(!config.refit_palette);
        assert!(config.keyframe_interval.is_none());
        assert!(config.sensitivity.is_none());
        assert!(!config.preserve_audio);
    }

    #[test]
    fn sequence_processor_creates() {
        let config = SequenceConfig::default();
        let _processor = SequenceProcessor::new(config);
    }
}
