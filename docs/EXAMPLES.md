# PixelateR Examples

This document showcases various examples of image and video processing using PixelateR.

## Table of Contents

- [Image Examples](#image-examples)
- [Video Examples](#video-examples)
- [Comparison Guide](#comparison-guide)
- [Parameter Effects](#parameter-effects)

## Image Examples

### Basic Pixelation

#### Original Image
![Original](../examples/media/big-buck-bunny-frame.png)

#### Bayer Dithering (Factor 6)
```bash
./target/release/pixelate_r input.png output.png \
  --palette pico8 \
  --dither bayer \
  --factor 6 \
  --upscale 6,6
```

**Result**: Clean, consistent pixelation with ordered dithering patterns. Good for retro aesthetic.

#### Floyd-Steinberg Dithering (Factor 6)
```bash
./target/release/pixelate_r input.png output.png \
  --palette pico8 \
  --dither floyd \
  --factor 6 \
  --upscale 6,6
```

**Result**: Smoother gradients, more natural appearance. Better for photorealistic images.

#### Riemersma Dithering (Halftone)
```bash
./target/release/pixelate_r input.png output.png \
  --palette pico8 \
  --dither riemersma \
  --factor 6
```

**Result**: Unique texture from Hilbert curve traversal. Artistic effect.

### Advanced Settings

#### High Detail with Sobel Edge Detection
```bash
./target/release/pixelate_r input.png output.png \
  --palette pico8 \
  --dither floyd \
  --factor 1 \
  --depth 1 \
  --sobel 2 \
  --alpha 0.65
```

**Features**:
- `factor=1`: Minimal downsampling
- `depth=1`: One iteration of Sobel downsampling
- `sobel=2`: Smaller kernel for finer detail
- `alpha=0.65`: Edge blending strength

**Result**: Maximum detail retention, suitable for images with text or fine details.

#### Brightness and Contrast Adjustment
```bash
./target/release/pixelate_r input.png output.png \
  --palette pico8 \
  --dither floyd \
  --factor 6 \
  --upscale 6,6 \
  --brightness 20 \
  --contrast 15
```

**Result**: Enhanced visibility, better color separation.

## Video Examples

All video examples use the Big Buck Bunny test video:
- **Duration**: 9:56
- **Original Resolution**: 1280×720
- **Frame Rate**: 24fps
- **Total Frames**: 14,315

### Example 1: Bayer Dithering (Standard Quality)

**Command**:
```bash
# Extract frames
mkdir -p /tmp/pixelate-video /tmp/pixelate-output
ffmpeg -i input.mp4 -vf "scale=640:360" /tmp/pixelate-video/frame_%05d.png

# Process frames
for f in /tmp/pixelate-video/frame_*.png; do
  out="/tmp/pixelate-output/$(basename "$f")"
  ./target/release/pixelate_r "$f" "$out" \
    --palette pico8 \
    --dither bayer \
    --factor 6 \
    --upscale 6,6 \
    --depth 0 \
    --quiet
done

# Reassemble video
ffmpeg -framerate 24 -i /tmp/pixelate-output/frame_%05d.png \
  -c:v libx264 -preset medium -crf 18 -pix_fmt yuv420p \
  output.mp4
```

**Output**:
- **File Size**: 122MB
- **Resolution**: 636×360
- **Bitrate**: 1.7 Mbps
- **Quality**: Good balance of size and detail

**Best For**: General pixel art videos, retro game aesthetics

### Example 2: Floyd-Steinberg Dithering (High Quality)

**Command**: Same as above, but with `--dither floyd`

**Output**:
- **File Size**: 181MB
- **Resolution**: 636×360
- **Bitrate**: 2.5 Mbps
- **Quality**: Smoother gradients, more detail

**Best For**: Photorealistic videos, natural scenes, gradients

### Example 3: Custom Settings (Maximum Detail)

**Command**:
```bash
# Process with custom settings
for f in /tmp/pixelate-video/frame_*.png; do
  out="/tmp/pixelate-output/$(basename "$f")"
  ./target/release/pixelate_r "$f" "$out" \
    --palette pico8 \
    --dither floyd \
    --factor 1 \
    --depth 1 \
    --sobel 2 \
    --alpha 0.65 \
    --quiet
done
```

**Output**:
- **File Size**: 245MB
- **Resolution**: 320×180
- **Bitrate**: 3.4 Mbps
- **Quality**: Maximum detail, smaller output size

**Best For**: Text-heavy videos, detailed scenes, archival

## Comparison Guide

### Dithering Algorithm Comparison

| Algorithm | Speed | Quality | File Size | Best Use Case |
|-----------|-------|---------|-----------|--------------|
| Bayer | Fast | Good | Small | Retro games, consistent patterns |
| Floyd-Steinberg | Medium | Excellent | Large | Photos, natural images |
| Riemersma | Slow | Unique | Medium | Artistic effects, textures |

### Factor vs Resolution

| Factor | Input 640×360 | Output (no upscale) | Output (upscale factor×factor) |
|--------|---------------|---------------------|-------------------------------|
| 1 | 640×360 | 640×360 | 640×360 |
| 2 | 640×360 | 320×180 | 640×360 |
| 4 | 640×360 | 160×90 | 640×360 |
| 6 | 640×360 | 106×60 | 636×360 |
| 8 | 640×360 | 80×45 | 640×360 |

**Note**: Upscaling maintains viewable resolution while creating pixelated aesthetic.

### Depth Iterations

| Depth | Downsampling Iterations | Detail Level | Use Case |
|-------|------------------------|--------------|----------|
| 0 | None | High | Standard pixelation |
| 1 | 1 Sobel pass | Medium-High | Balanced detail/size |
| 2 | 2 Sobel passes | Medium | Simplified images |
| 3+ | 3+ Sobel passes | Low | Abstract, highly pixelated |

## Parameter Effects

### Factor

- **Low (1-2)**: Minimal pixelation, preserves detail
- **Medium (4-6)**: Classic pixel art look
- **High (8+)**: Very blocky, abstract

### Alpha (Edge Blending)

- **0.0**: Pure downsampled image (no edge detection)
- **0.5**: Balanced blend (default)
- **1.0**: Pure edge-detected image (high contrast)

### Sobel Kernel Size

- **2**: Fine detail, smaller edges
- **3**: Standard edge detection (default)
- **4-5**: Stronger edges, more aggressive simplification

### Brightness/Contrast

- **Brightness**: -100 to +100 (0 = no change)
  - Negative: Darkens image
  - Positive: Brightens image

- **Contrast**: -100 to +100 (0 = no change)
  - Negative: Reduces contrast (flatter)
  - Positive: Increases contrast (more separation)

## Sample Workflows

### Workflow 1: Quick Pixelation

For quick pixel art conversion:

```bash
./target/release/pixelate_r input.png output.png \
  --palette pico8 \
  --dither bayer \
  --factor 6
```

### Workflow 2: High-Quality Photo

For photorealistic pixel art:

```bash
./target/release/pixelate_r input.png output.png \
  --palette pico8 \
  --dither floyd \
  --factor 4 \
  --upscale 4,4 \
  --brightness 10 \
  --contrast 10
```

### Workflow 3: Artistic Effect

For unique artistic style:

```bash
./target/release/pixelate_r input.png output.png \
  --palette pico8 \
  --dither riemersma \
  --factor 6 \
  --alpha 0.7
```

### Workflow 4: Video Conversion

For full video processing:

```bash
# 1. Extract frames at target resolution
mkdir -p /tmp/pixelate-video /tmp/pixelate-output
ffmpeg -i input.mp4 -vf "scale=640:360" /tmp/pixelate-video/frame_%05d.png

# 2. Process all frames
for f in /tmp/pixelate-video/frame_*.png; do
  out="/tmp/pixelate-output/$(basename "$f")"
  ./target/release/pixelate_r "$f" "$out" \
    --palette pico8 \
    --dither floyd \
    --factor 6 \
    --upscale 6,6 \
    --quiet
done

# 3. Reassemble with H.264
ffmpeg -framerate 24 -i /tmp/pixelate-output/frame_%05d.png \
  -c:v libx264 -preset medium -crf 18 -pix_fmt yuv420p \
  output-pixelated.mp4
```

## Tips and Best Practices

### For Images

1. **Start with factor=6**: Good default for most images
2. **Use upscaling**: Maintains viewable resolution
3. **Try Floyd-Steinberg first**: Generally best quality
4. **Adjust brightness/contrast**: Enhance visibility
5. **Experiment**: Each image responds differently

### For Videos

1. **Extract at lower resolution**: 640×360 is usually sufficient
2. **Use --quiet flag**: Reduces processing output
3. **Monitor disk space**: 14k frames × 200KB = ~2.8GB
4. **Keep frame rate**: 24fps or original rate
5. **Use CRF 18**: Good quality/size balance

### Common Issues

#### Output Too Small
- Increase upscale values
- Reduce factor value
- Use depth=0 (no Sobel iterations)

#### Output Too Blocky
- Reduce factor value
- Use Floyd-Steinberg instead of Bayer
- Adjust alpha to blend more edge data

#### Colors Look Wrong
- Try different palette
- Adjust brightness/contrast
- Check input image color space

#### Video Processing Slow
- Use --quiet flag
- Process on SSD for faster I/O
- Consider lower resolution input
- Use Bayer instead of Floyd-Steinberg

## Resources

- Full documentation: [README.md](../README.md)
- Video processing guide: [VIDEO_PROCESSING_APPROACH.md](VIDEO_PROCESSING_APPROACH.md)
- Web interface guide: [WEB_GUI_USAGE.md](WEB_GUI_USAGE.md)
- Contributing: [CONTRIBUTING.md](../CONTRIBUTING.md)

## Sample Images

Sample images are located in `examples/media/`:

- `big-buck-bunny-frame.png` - Single frame from test video
- Additional samples can be added to this directory

Sample videos (excluded from git, generate locally):

- `examples/output/big-buck-bunny-pixelated-full.mp4`
- `examples/output/big-buck-bunny-floyd-pico8.mp4`
- `examples/output/big-buck-bunny-custom.mp4`
