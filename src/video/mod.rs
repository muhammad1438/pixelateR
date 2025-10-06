// CLI-based video processing (simpler, no FFmpeg FFI)
pub mod ffmpeg_cli;
pub use ffmpeg_cli::VideoProcessor;

#[cfg(feature = "video")]
pub mod frame_reader;
#[cfg(feature = "video")]
pub mod frame_writer;
#[cfg(feature = "video")]
pub mod sequence;
#[cfg(feature = "video")]
pub mod keyframe;

#[cfg(feature = "video")]
pub use frame_reader::VideoReader;
#[cfg(feature = "video")]
pub use frame_writer::VideoWriter;
#[cfg(feature = "video")]
pub use sequence::{SequenceProcessor, SequenceConfig};
#[cfg(feature = "video")]
pub use keyframe::KeyframeDetector;

#[derive(Debug, Clone, Copy)]
pub struct VideoMetadata {
    pub width: usize,
    pub height: usize,
    pub fps: f64,
    pub frame_count: usize,
    pub duration_secs: f64,
}

#[derive(Debug, Clone, Copy)]
pub enum VideoCodec {
    H264,
    H265,
    VP9,
}

impl VideoCodec {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "h264" | "avc" => Some(VideoCodec::H264),
            "h265" | "hevc" => Some(VideoCodec::H265),
            "vp9" => Some(VideoCodec::VP9),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct VideoExportOptions {
    pub bitrate_bps: u64,
}
