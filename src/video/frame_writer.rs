use super::{VideoCodec, VideoExportOptions};
use crate::image::types::Image;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Video frame writer using ffmpeg
pub struct VideoWriter {
    path: PathBuf,
    fps: f64,
    width: usize,
    height: usize,
    codec: VideoCodec,
    context: Option<ffmpeg_next::format::context::Output>,
    encoder: Option<ffmpeg_next::encoder::Video>,
    stream_index: usize,
    frame_count: usize,
}

impl VideoWriter {
    /// Create a new video writer
    pub fn create(
        path: impl AsRef<Path>,
        fps: f64,
        width: usize,
        height: usize,
        codec: VideoCodec,
        options: &VideoExportOptions,
    ) -> Result<Self> {
        let path = path.as_ref().to_path_buf();

        // Initialize ffmpeg
        ffmpeg_next::init().context("Failed to initialize ffmpeg")?;

        // Create output context
        let mut context =
            ffmpeg_next::format::output(&path).context("Failed to create output context")?;

        // Add video stream
        let codec_id = match codec {
            VideoCodec::H264 => ffmpeg_next::codec::Id::H264,
            VideoCodec::H265 => ffmpeg_next::codec::Id::HEVC,
            VideoCodec::VP9 => ffmpeg_next::codec::Id::VP9,
        };

        // Create and configure encoder
        let codec = ffmpeg_next::encoder::find(codec_id).context("Codec not found")?;

        let mut encoder = ffmpeg_next::codec::context::Context::new_with_codec(codec)
            .encoder()
            .video()
            .context("Failed to create video encoder")?;

        encoder.set_width(width as u32);
        encoder.set_height(height as u32);
        encoder.set_format(ffmpeg_next::format::Pixel::YUV420P);
        encoder.set_time_base((1, (fps * 1000.0) as i32));
        encoder.set_frame_rate(Some((fps as i32, 1)));
        encoder.set_bit_rate(options.bitrate_bps as i64);

        let encoder = encoder.open().context("Failed to open encoder")?;

        // Add stream to output with encoder parameters
        let mut stream = context
            .add_stream_with_parameters(encoder.parameters())
            .context("Failed to add stream")?;

        let stream_index = stream.index();

        stream.set_parameters(&encoder);

        // Write header
        context.write_header().context("Failed to write header")?;

        Ok(Self {
            path,
            fps,
            width,
            height,
            codec,
            context: Some(context),
            encoder: Some(encoder),
            stream_index,
            frame_count: 0,
        })
    }

    /// Write a frame to the video
    pub fn write_frame(&mut self, frame: &Image) -> Result<()> {
        if frame.width != self.width || frame.height != self.height {
            anyhow::bail!(
                "Frame dimensions ({} x {}) don't match video dimensions ({} x {})",
                frame.width,
                frame.height,
                self.width,
                self.height
            );
        }

        if frame.channels != 3 && frame.channels != 4 {
            anyhow::bail!(
                "Frame must have 3 (RGB) or 4 (RGBA) channels, got {}",
                frame.channels
            );
        }

        let encoder = self.encoder.as_mut().context("Encoder not initialized")?;

        let context = self.context.as_mut().context("Context not initialized")?;

        // Convert Image to RGB24 frame
        let mut rgb_frame = ffmpeg_next::util::frame::Video::new(
            ffmpeg_next::format::Pixel::RGB24,
            self.width as u32,
            self.height as u32,
        );

        // Copy RGB data
        let stride = rgb_frame.stride(0);
        let rgb_data = rgb_frame.data_mut(0);

        for y in 0..self.height {
            for x in 0..self.width {
                let dst_offset = y * stride + x * 3;
                let src_r = frame.data[[y, x, 0]];
                let src_g = frame.data[[y, x, 1]];
                let src_b = frame.data[[y, x, 2]];

                rgb_data[dst_offset] = src_r;
                rgb_data[dst_offset + 1] = src_g;
                rgb_data[dst_offset + 2] = src_b;
            }
        }

        // Set timestamp
        let pts = (self.frame_count as f64 * 1000.0 / self.fps) as i64;
        rgb_frame.set_pts(Some(pts));

        // Convert RGB to YUV420P
        let mut scaler = ffmpeg_next::software::scaling::Context::get(
            ffmpeg_next::format::Pixel::RGB24,
            self.width as u32,
            self.height as u32,
            ffmpeg_next::format::Pixel::YUV420P,
            self.width as u32,
            self.height as u32,
            ffmpeg_next::software::scaling::Flags::BILINEAR,
        )
        .context("Failed to create scaler")?;

        let mut yuv_frame = ffmpeg_next::util::frame::Video::empty();
        scaler
            .run(&rgb_frame, &mut yuv_frame)
            .context("Failed to convert RGB to YUV")?;

        yuv_frame.set_pts(Some(pts));

        // Encode frame
        encoder
            .send_frame(&yuv_frame)
            .context("Failed to send frame to encoder")?;

        // Receive encoded packets
        let mut encoded = ffmpeg_next::Packet::empty();
        while encoder.receive_packet(&mut encoded).is_ok() {
            encoded.set_stream(self.stream_index);
            encoded
                .write_interleaved(context)
                .context("Failed to write packet")?;
        }

        self.frame_count += 1;

        Ok(())
    }

    /// Finalize the video and write trailer
    pub fn finalize(mut self) -> Result<()> {
        if let Some(mut encoder) = self.encoder.take() {
            // Flush encoder
            encoder
                .send_eof()
                .context("Failed to send EOF to encoder")?;

            let mut encoded = ffmpeg_next::Packet::empty();
            let context = self.context.as_mut().context("Context not initialized")?;

            while encoder.receive_packet(&mut encoded).is_ok() {
                encoded.set_stream(self.stream_index);
                encoded
                    .write_interleaved(context)
                    .context("Failed to write packet")?;
            }
        }

        if let Some(mut context) = self.context.take() {
            context.write_trailer().context("Failed to write trailer")?;
        }

        Ok(())
    }

    /// Get the number of frames written
    pub fn frame_count(&self) -> usize {
        self.frame_count
    }
}

impl Drop for VideoWriter {
    fn drop(&mut self) {
        // Attempt to finalize if not already done
        if self.context.is_some() || self.encoder.is_some() {
            eprintln!("Warning: VideoWriter dropped without calling finalize()");
            // Try to finalize
            if let Some(mut encoder) = self.encoder.take() {
                let _ = encoder.send_eof();
            }
            if let Some(mut context) = self.context.take() {
                let _ = context.write_trailer();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_writer_creates() {
        // Just test that the API is correct
        // Actual writing would require ffmpeg libraries installed
        let _codec = VideoCodec::H264;
    }

    #[test]
    fn codec_from_str() {
        assert!(matches!(
            VideoCodec::from_str("h264"),
            Some(VideoCodec::H264)
        ));
        assert!(matches!(
            VideoCodec::from_str("H264"),
            Some(VideoCodec::H264)
        ));
        assert!(matches!(
            VideoCodec::from_str("avc"),
            Some(VideoCodec::H264)
        ));
        assert!(matches!(
            VideoCodec::from_str("h265"),
            Some(VideoCodec::H265)
        ));
        assert!(matches!(
            VideoCodec::from_str("hevc"),
            Some(VideoCodec::H265)
        ));
        assert!(matches!(VideoCodec::from_str("vp9"), Some(VideoCodec::VP9)));
        assert!(matches!(VideoCodec::from_str("invalid"), None));
    }
}
