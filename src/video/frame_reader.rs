use super::VideoMetadata;
use crate::image::types::Image;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Video frame reader using ffmpeg
pub struct VideoReader {
    path: PathBuf,
    metadata: VideoMetadata,
    context: Option<ffmpeg_next::format::context::Input>,
    video_stream_index: usize,
    current_frame: usize,
}

impl VideoReader {
    /// Open a video file for reading
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();

        // Initialize ffmpeg
        ffmpeg_next::init().context("Failed to initialize ffmpeg")?;

        // Open input
        let context = ffmpeg_next::format::input(&path).context("Failed to open video file")?;

        // Find video stream
        let video_stream = context
            .streams()
            .best(ffmpeg_next::media::Type::Video)
            .context("No video stream found")?;

        let video_stream_index = video_stream.index();

        // Extract metadata - use decoder to get dimensions
        let codec_params = video_stream.parameters();
        let codec_context = ffmpeg_next::codec::context::Context::from_parameters(codec_params)
            .context("Failed to create codec context")?;
        let video_decoder = codec_context
            .decoder()
            .video()
            .context("Failed to create video decoder")?;
        let width = video_decoder.width() as usize;
        let height = video_decoder.height() as usize;

        let time_base = video_stream.time_base();
        let fps = video_stream.avg_frame_rate();
        let fps = fps.numerator() as f64 / fps.denominator() as f64;

        let duration = video_stream.duration();
        let duration_secs = duration as f64 * f64::from(time_base);

        let frame_count = (duration_secs * fps) as usize;

        let metadata = VideoMetadata {
            width,
            height,
            fps,
            frame_count,
            duration_secs,
        };

        Ok(Self {
            path,
            metadata,
            context: Some(context),
            video_stream_index,
            current_frame: 0,
        })
    }

    /// Get video metadata
    pub fn metadata(&self) -> VideoMetadata {
        self.metadata
    }

    /// Get an iterator over video frames
    pub fn frames(&mut self) -> FrameIterator {
        // Reopen context if needed
        if self.context.is_none() {
            self.context = ffmpeg_next::format::input(&self.path).ok();
            self.current_frame = 0;
        }

        FrameIterator {
            reader: self,
            decoder: None,
            scaler: None,
        }
    }
}

/// Iterator over video frames
pub struct FrameIterator<'a> {
    reader: &'a mut VideoReader,
    decoder: Option<ffmpeg_next::decoder::Video>,
    scaler: Option<ffmpeg_next::software::scaling::Context>,
}

impl<'a> Iterator for FrameIterator<'a> {
    type Item = Result<Image>;

    fn next(&mut self) -> Option<Self::Item> {
        let context = self.reader.context.as_mut()?;

        // Initialize decoder on first call
        if self.decoder.is_none() {
            let stream = context.streams().get(self.reader.video_stream_index)?;
            let codec_params = stream.parameters();
            let decoder = ffmpeg_next::codec::context::Context::from_parameters(codec_params)
                .and_then(|ctx| ctx.decoder().video())
                .ok()?;
            self.decoder = Some(decoder);
        }

        let decoder = self.decoder.as_mut()?;
        let metadata = &self.reader.metadata;

        // Initialize scaler for RGB conversion
        if self.scaler.is_none() {
            let scaler = ffmpeg_next::software::scaling::Context::get(
                decoder.format(),
                decoder.width(),
                decoder.height(),
                ffmpeg_next::format::Pixel::RGB24,
                metadata.width as u32,
                metadata.height as u32,
                ffmpeg_next::software::scaling::Flags::BILINEAR,
            )
            .ok()?;
            self.scaler = Some(scaler);
        }

        let scaler = self.scaler.as_mut()?;

        // Read packets until we get a video frame
        for (stream, packet) in context.packets() {
            if stream.index() == self.reader.video_stream_index {
                // Decode packet
                if decoder.send_packet(&packet).is_err() {
                    continue;
                }

                let mut decoded = ffmpeg_next::util::frame::Video::empty();

                if decoder.receive_frame(&mut decoded).is_ok() {
                    // Convert to RGB
                    let mut rgb_frame = ffmpeg_next::util::frame::Video::empty();
                    if scaler.run(&decoded, &mut rgb_frame).is_err() {
                        continue;
                    }

                    // Extract RGB data
                    let data = rgb_frame.data(0);
                    let stride = rgb_frame.stride(0);

                    let mut rgb_data = Vec::with_capacity(metadata.width * metadata.height * 3);

                    for y in 0..metadata.height {
                        let row_start = y * stride;
                        let row_end = row_start + metadata.width * 3;
                        rgb_data.extend_from_slice(&data[row_start..row_end]);
                    }

                    self.reader.current_frame += 1;

                    // Create Image
                    return Some(Image::from_raw(
                        rgb_data,
                        metadata.width,
                        metadata.height,
                        3,
                    ));
                }
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_reader_opens_invalid_path() {
        let result = VideoReader::open("nonexistent.mp4");
        assert!(result.is_err());
    }
}
