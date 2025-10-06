# Video Processing Approach

## Third-Party Reference: video-to-pixel-art

The `video-to-pixel-art` JavaScript project (MIT licensed) uses:

### Architecture
1. **GPU Processing**: WebGL shaders for real-time frame processing
2. **Browser APIs**:
   - `VideoFrame` - Captures frames from canvas
   - `VideoEncoder` (Web Codecs API) - H.264 encoding
   - `Mp4Muxer` library - Multiplexes encoded frames into MP4

### Workflow
```
Video Input (HTMLVideoElement)
    ↓
WebGL Fragment Shader Processing:
  - Pixelation (downsampling coordinates)
  - Bayer dithering (4x4 matrix)
  - Palette quantization (Euclidean distance)
  - Sobel edge detection
    ↓
Rendered Canvas Frame
    ↓
VideoEncoder (H.264, 30fps, configurable bitrate)
    ↓
Mp4Muxer (ArrayBuffer target)
    ↓
Blob Download (MP4 file)
```

### Key Implementation Details
- **Pixel shader** (lines 478-504 in pixelShader.js):
  ```glsl
  vec2 pixelatedCoord = floor(vTexCoord * resolution / pixelSize) * pixelSize / resolution;
  vec4 color = texture2D(uTexture, pixelatedCoord);
  float threshold = getBayerValue(gl_FragCoord.xy);
  vec3 adjustedColor = color.rgb + (threshold - 0.5) * ditherFactor;
  vec3 quantizedColor = findClosestColor(adjustedColor);
  ```

- **Video encoding** (lines 152-166 in canvasVideoExport.js):
  ```javascript
  setInterval(() => {
      drawScene(); // Render shader
      renderCanvasToVideoFrameAndEncode({ canvas, videoEncoder, frameNumber, fps });
      frameNumber++;
  }, 1000/fps);
  ```

## PixelateR Rust Implementation

### Approach 1: FFmpeg CLI Wrapper (Current)
**Status**: ✅ Implemented in `src/video/ffmpeg_cli.rs`

**Workflow**:
```
Input video
    ↓
ffmpeg: Extract frames → PNG sequence
    ↓
Rayon parallel processing:
  For each frame:
    - Load image
    - Apply Pyx transformation (palette, dither, edges)
    - Save processed PNG
    ↓
ffmpeg: Reassemble frames → H.264 MP4
```

**Pros**:
- Simple, no FFI binding issues
- Leverages battle-tested ffmpeg
- Easy to maintain

**Cons**:
- Disk I/O overhead
- Not truly real-time

### Approach 2: FFmpeg FFI (Attempted, blocked by API changes)
**Status**: ❌ Blocked by ffmpeg-next 7.x API incompatibilities

**Issues**:
- `stream.codec()` removed
- `Parameters::width()/height()` changed to `as_video().width/height`
- `Context::from_parameters()` API changed
- Requires significant refactoring for new API

### Approach 3: Pure Rust Encoding (Future)
**Libraries to explore**:
- `rav1e` - AV1 encoder (Rust native)
- `openh264-rs` - H.264 encoder bindings
- `mp4` crate - MP4 muxing
- `av-data` + `av-format` - Codec-agnostic framework

**Workflow** (similar to JS approach):
```rust
use rav1e::prelude::*;
use mp4::{Mp4Writer, TrackKind};

let mut encoder = EncoderConfig::default()
    .with_encoder_config(/* config */)
    .build().unwrap();

for frame in video_frames {
    let processed = pyx.transform(&frame)?;
    let encoded = encoder.encode(processed)?;
    muxer.write_sample(encoded)?;
}
```

## Current Implementation

See `src/video/ffmpeg_cli.rs` for the working FFmpeg CLI-based processor:

```rust
let mut processor = VideoProcessor::new()?;
processor.process_video(input, output, pyx, scale, max_frames)?;
```

This provides:
- ✅ Parallel frame processing with Rayon
- ✅ Palette fitting on first frame
- ✅ H.264/H.265/VP9 codec support
- ✅ Configurable FPS, bitrate, CRF
- ✅ Automatic temp directory management

## Recommendations

1. **Keep FFmpeg CLI approach** for production use (stable, feature-complete)
2. **Monitor ffmpeg-next** for API stabilization before attempting FFI again
3. **Consider pure Rust** (rav1e/openh264) for:
   - Embedded systems
   - WASM targets
   - Eliminating external dependencies

## References

- video-to-pixel-art: https://github.com/CollidingScopes/video-to-pixel-art
- Web Codecs API: https://developer.mozilla.org/en-US/docs/Web/API/VideoEncoder
- mp4-muxer: https://github.com/Vanilagy/mp4-muxer
- ffmpeg-next: https://github.com/zmwangx/rust-ffmpeg
- rav1e: https://github.com/xiph/rav1e
