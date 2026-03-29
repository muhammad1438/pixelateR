use anyhow::{Context, Result};
use rayon::prelude::*;
/// Video processing using ffmpeg CLI (simpler and more maintainable than FFI bindings)
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

use crate::{image::types::Image, Pyx};

pub struct VideoProcessor {
    temp_dir: TempDir,
    fps: u32,
}

impl VideoProcessor {
    pub fn new() -> Result<Self> {
        let temp_dir = TempDir::new().context("Failed to create temp directory")?;
        Ok(Self { temp_dir, fps: 10 })
    }

    pub fn with_fps(mut self, fps: u32) -> Self {
        self.fps = fps;
        self
    }

    /// Extract frames from video
    pub fn extract_frames(
        &self,
        input_video: &Path,
        scale: Option<(u32, u32)>,
        max_frames: Option<usize>,
    ) -> Result<Vec<PathBuf>> {
        let frames_dir = self.temp_dir.path().join("frames");
        std::fs::create_dir_all(&frames_dir)?;

        let mut vf_filters = vec![format!("fps={}", self.fps)];

        if let Some((w, h)) = scale {
            vf_filters.push(format!("scale={}:{}", w, h));
        }

        let vf_arg = vf_filters.join(",");
        let output_pattern = frames_dir.join("frame_%04d.png");

        let mut cmd = Command::new("ffmpeg");
        cmd.arg("-i").arg(input_video).arg("-vf").arg(&vf_arg);

        if let Some(max) = max_frames {
            cmd.arg("-frames:v").arg(max.to_string());
        }

        cmd.arg(output_pattern).arg("-y"); // Overwrite

        let output = cmd.output().context("Failed to run ffmpeg")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("ffmpeg failed: {}", stderr);
        }

        // Collect extracted frames
        let mut frames: Vec<PathBuf> = std::fs::read_dir(&frames_dir)?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("png"))
            .collect();

        frames.sort();
        Ok(frames)
    }

    /// Process frames in parallel with PixelateR
    pub fn process_frames(&self, frames: &[PathBuf], mut pyx: Pyx) -> Result<Vec<PathBuf>> {
        let output_dir = self.temp_dir.path().join("processed");
        std::fs::create_dir_all(&output_dir)?;

        // Fit palette on first frame if needed
        if !frames.is_empty() {
            let first_frame = Image::load(&frames[0])?;
            pyx.fit(&first_frame)?;
        }

        // Process frames in parallel
        let processed: Result<Vec<_>> = frames
            .par_iter()
            .map(|frame_path| {
                let img = Image::load(frame_path)?;
                let result = pyx.transform(&img)?;

                let output_path = output_dir.join(frame_path.file_name().unwrap());
                result.save(&output_path)?;

                Ok(output_path)
            })
            .collect();

        processed
    }

    /// Reassemble frames into video
    pub fn reassemble_video(
        &self,
        frames: &[PathBuf],
        output_video: &Path,
        codec: &str,
        crf: u8,
    ) -> Result<()> {
        if frames.is_empty() {
            anyhow::bail!("No frames to reassemble");
        }

        // Create pattern from first frame
        let first_frame = &frames[0];
        let parent = first_frame.parent().unwrap();
        let pattern = parent.join("frame_%04d.png");

        let mut cmd = Command::new("ffmpeg");
        cmd.arg("-framerate")
            .arg(self.fps.to_string())
            .arg("-i")
            .arg(&pattern)
            .arg("-c:v")
            .arg(codec)
            .arg("-pix_fmt")
            .arg("yuv420p")
            .arg("-crf")
            .arg(crf.to_string())
            .arg(output_video)
            .arg("-y"); // Overwrite

        let output = cmd.output().context("Failed to run ffmpeg")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("ffmpeg failed: {}", stderr);
        }

        Ok(())
    }

    /// Full pipeline: input video → pixelated output video
    pub fn process_video(
        &mut self,
        input_video: &Path,
        output_video: &Path,
        pyx: Pyx,
        scale: Option<(u32, u32)>,
        max_frames: Option<usize>,
    ) -> Result<()> {
        println!("Extracting frames...");
        let frames = self.extract_frames(input_video, scale, max_frames)?;
        println!("Extracted {} frames", frames.len());

        println!("Processing frames...");
        let processed = self.process_frames(&frames, pyx)?;
        println!("Processed {} frames", processed.len());

        println!("Reassembling video...");
        self.reassemble_video(&processed, output_video, "libx264", 18)?;
        println!("Video saved to: {}", output_video.display());

        Ok(())
    }
}
