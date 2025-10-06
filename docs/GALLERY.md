# PixelateR Gallery

This gallery showcases the different dithering algorithms and settings available in PixelateR.

## Image Examples

All examples use the **Pico8 16-color palette** for consistent comparison.

### Cat Portrait 1

| Original | Bayer Dithering | Floyd-Steinberg Dithering |
|----------|----------------|--------------------------|
| ![Cat 1 Original](../examples/media/cat-1.jpg) | ![Cat 1 Bayer](../examples/output/cat-1-bayer-pico8.png) | ![Cat 1 Floyd](../examples/output/cat-1-floyd-pico8.png) |
| **Source**: 5152×7728 | **Settings**: `--factor 6 --upscale 6,6`<br/>**Size**: 1716×2574<br/>**File**: 468KB | **Settings**: `--factor 6 --upscale 6,6`<br/>**Size**: 1716×2574<br/>**File**: 337KB |

**Commands**:
```bash
# Bayer (ordered dithering)
./target/release/pixelate_r examples/media/cat-1.jpg \
  examples/output/cat-1-bayer-pico8.png \
  --palette pico8 --dither bayer --factor 6 --upscale 6,6

# Floyd-Steinberg (error diffusion)
./target/release/pixelate_r examples/media/cat-1.jpg \
  examples/output/cat-1-floyd-pico8.png \
  --palette pico8 --dither floyd --factor 6 --upscale 6,6
```

**Comparison**:
- **Bayer**: Consistent ordered pattern, retro aesthetic, slightly more pixelated look
- **Floyd-Steinberg**: Smoother gradients, more natural appearance, better detail preservation

---

### Cat Portrait 2

| Original | Bayer Dithering | Floyd-Steinberg Dithering |
|----------|----------------|--------------------------|
| ![Cat Original](../examples/media/cat.jpg) | ![Cat Bayer](../examples/output/cat-bayer-pico8.png) | ![Cat Floyd](../examples/output/cat-floyd-pico8.png) |
| **Source**: 3648×5472 | **Settings**: `--factor 6 --upscale 6,6`<br/>**Size**: 1212×1824<br/>**File**: 194KB | **Settings**: `--factor 6 --upscale 6,6`<br/>**Size**: 1212×1824<br/>**File**: 151KB |

**Commands**:
```bash
# Bayer
./target/release/pixelate_r examples/media/cat.jpg \
  examples/output/cat-bayer-pico8.png \
  --palette pico8 --dither bayer --factor 6 --upscale 6,6

# Floyd-Steinberg
./target/release/pixelate_r examples/media/cat.jpg \
  examples/output/cat-floyd-pico8.png \
  --palette pico8 --dither floyd --factor 6 --upscale 6,6
```

---

### Autumn Forest

| Original | Bayer Dithering | Floyd-Steinberg Dithering | Riemersma (Hilbert Curve) |
|----------|----------------|--------------------------|---------------------------|
| ![Fall Original](../examples/media/fall.jpg) | ![Fall Bayer](../examples/output/fall-bayer-pico8.png) | ![Fall Floyd](../examples/output/fall-floyd-pico8.png) | ![Fall Riemersma](../examples/output/fall-riemersma-pico8.png) |
| **Source**: 3888×5184 | **Settings**: `--factor 6 --upscale 6,6`<br/>**Size**: 1296×1728<br/>**File**: 262KB | **Settings**: `--factor 6 --upscale 6,6`<br/>**Size**: 1296×1728<br/>**File**: 223KB | **Settings**: `--factor 6`<br/>**Size**: 216×288<br/>**File**: 127KB |

**Commands**:
```bash
# Bayer
./target/release/pixelate_r examples/media/fall.jpg \
  examples/output/fall-bayer-pico8.png \
  --palette pico8 --dither bayer --factor 6 --upscale 6,6

# Floyd-Steinberg
./target/release/pixelate_r examples/media/fall.jpg \
  examples/output/fall-floyd-pico8.png \
  --palette pico8 --dither floyd --factor 6 --upscale 6,6

# Riemersma (Hilbert curve)
./target/release/pixelate_r examples/media/fall.jpg \
  examples/output/fall-riemersma-pico8.png \
  --palette pico8 --dither riemersma --factor 6
```

**Comparison**:
- **Bayer**: Clean, consistent patterns throughout
- **Floyd-Steinberg**: Natural color transitions, excellent for foliage
- **Riemersma**: Unique texture from space-filling curve, artistic effect

---

### Norway Landscape

| Original | Bayer Dithering | Floyd-Steinberg Dithering | Custom High-Detail |
|----------|----------------|--------------------------|-------------------|
| ![Norway Original](../examples/media/norway.jpg) | ![Norway Bayer](../examples/output/norway-bayer-pico8.png) | ![Norway Floyd](../examples/output/norway-floyd-pico8.png) | ![Norway Custom](../examples/output/norway-custom-floyd.png) |
| **Source**: 6000×4000 | **Settings**: `--factor 6 --upscale 6,6`<br/>**Size**: 1998×1332<br/>**File**: 248KB | **Settings**: `--factor 6 --upscale 6,6`<br/>**Size**: 1998×1332<br/>**File**: 197KB | **Settings**: `--factor 4 --upscale 4,4 --depth 0`<br/>**Size**: 6000×4000<br/>**File**: 3.1MB |

**Commands**:
```bash
# Bayer
./target/release/pixelate_r examples/media/norway.jpg \
  examples/output/norway-bayer-pico8.png \
  --palette pico8 --dither bayer --factor 6 --upscale 6,6

# Floyd-Steinberg
./target/release/pixelate_r examples/media/norway.jpg \
  examples/output/norway-floyd-pico8.png \
  --palette pico8 --dither floyd --factor 6 --upscale 6,6

# Custom (maximum detail)
./target/release/pixelate_r examples/media/norway.jpg \
  examples/output/norway-custom-floyd.png \
  --palette pico8 --dither floyd --factor 4 --upscale 4,4 --depth 0
```

**Comparison**:
- **Bayer**: Great for sky gradients, consistent water texture
- **Floyd-Steinberg**: Smoother mountains, better detail in clouds
- **Custom**: Higher resolution output, more detail retention, larger file size

---

## Algorithm Comparison Summary

### Bayer (Ordered Dithering)
- ✅ **Pros**: Fast, consistent patterns, classic retro look, smaller file sizes
- ❌ **Cons**: More visible patterns, less natural gradients
- 🎯 **Best for**: Retro games, pixel art style, performance-critical applications

### Floyd-Steinberg (Error Diffusion)
- ✅ **Pros**: Smooth gradients, natural appearance, excellent detail
- ❌ **Cons**: Slightly slower, can create directional artifacts
- 🎯 **Best for**: Photorealistic images, natural scenes, portraits

### Riemersma (Hilbert Curve)
- ✅ **Pros**: Unique texture, artistic effect, no directional bias
- ❌ **Cons**: Slower processing, unconventional look
- 🎯 **Best for**: Artistic projects, unique aesthetics, experimental work

---

## Parameter Guide

### Factor & Upscaling

| Factor | Downsampling | Upscale | Result | Use Case |
|--------|-------------|---------|--------|----------|
| 6 | 6× smaller | 6×6 | Same size | Standard pixelation |
| 4 | 4× smaller | 4×4 | Same size | More detail |
| 8 | 8× smaller | 8×8 | Same size | Very blocky |
| 6 | 6× smaller | None | 6× smaller | Compact output |

### Depth Iterations

- `--depth 0`: No Sobel downsampling (preserves detail)
- `--depth 1`: One Sobel iteration (balanced)
- `--depth 2+`: Multiple iterations (more simplified)

---

## File Size Comparison

| Image | Bayer | Floyd-Steinberg | Riemersma |
|-------|-------|----------------|-----------|
| Cat 1 (1716×2574) | 468KB | 337KB | - |
| Cat 2 (1212×1824) | 194KB | 151KB | - |
| Fall (1296×1728) | 262KB | 223KB | 127KB* |
| Norway (1998×1332) | 248KB | 197KB | - |

*Riemersma has no upscaling, resulting in smaller output dimensions

---

## Quick Start Examples

### Standard Pixelation
```bash
./target/release/pixelate_r input.jpg output.png \
  --palette pico8 \
  --dither floyd \
  --factor 6 \
  --upscale 6,6
```

### High Detail
```bash
./target/release/pixelate_r input.jpg output.png \
  --palette pico8 \
  --dither floyd \
  --factor 4 \
  --upscale 4,4 \
  --depth 0
```

### Retro Game Style
```bash
./target/release/pixelate_r input.jpg output.png \
  --palette pico8 \
  --dither bayer \
  --factor 8 \
  --upscale 8,8
```

### Artistic Effect
```bash
./target/release/pixelate_r input.jpg output.png \
  --palette pico8 \
  --dither riemersma \
  --factor 6
```

---

## Additional Resources

- [EXAMPLES.md](EXAMPLES.md) - Detailed usage examples
- [README.md](../README.md) - Full documentation
- [CONTRIBUTING.md](../CONTRIBUTING.md) - Contribution guidelines
