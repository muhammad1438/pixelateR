# Changelog

All notable changes to PixelateR will be documented in this file.

## [1.0.0] - 2024-10-06

### Added - Initial GitHub Release

#### 📝 Documentation
- **README.md**: Comprehensive project documentation with:
  - Centered logo with light/dark mode support (400px width)
  - Live example: Norway landscape before/after comparison
  - 4 Mermaid diagrams with accessible colors for light/dark themes:
    - System architecture diagram
    - Processing pipeline sequence diagram
    - Video processing workflow
    - WASM integration data flow
  - Complete installation instructions for CLI, video processing, and web interface
  - Full usage examples and command-line options
  - Performance benchmarks
  - Roadmap and contributing links
  - Acknowledgment of development with Claude Code and OpenAI Codex

- **GALLERY.md**: Visual showcase with:
  - 4 original images (cat-1, cat, fall, norway)
  - 10 pixelated variations demonstrating different algorithms
  - Side-by-side original vs pixelated comparisons
  - Detailed command examples for each conversion
  - Algorithm comparison guide (Bayer, Floyd-Steinberg, Riemersma)
  - Parameter guide (factor, upscaling, depth)
  - File size comparison table
  - Quick start examples for common use cases

- **LICENSE**: MIT License

- **CONTRIBUTING.md**: Complete contributor guidelines with:
  - Development setup instructions
  - Coding standards for Rust and TypeScript
  - Testing requirements and examples
  - Git commit conventions
  - Pull request process
  - Project structure overview
  - Areas for contribution

- **docs/README.md**: Documentation index and navigation guide

- **docs/VIDEO_PROCESSING_APPROACH.md**: Third-party analysis and implementation guide

- **docs/WEB_GUI_USAGE.md**: Web interface user guide

- **docs/EXAMPLES.md**: Detailed usage examples with parameter effects

- **docs/RUST_DEPENDENCIES.md**: Dependency documentation and rationale

#### 🎨 Visual Assets

- **Logo**: Added light and dark mode versions
  - `assets/light.png` (419KB)
  - `assets/dark.png` (389KB)
  - Displayed at 400px width in README

- **Example Images**: 4 high-resolution source images
  - `examples/media/cat-1.jpg` (5152×7728, 4.6MB)
  - `examples/media/cat.jpg` (3648×5472, 2.9MB)
  - `examples/media/fall.jpg` (3888×5184, 6.1MB)
  - `examples/media/norway.jpg` (6000×4000, 3.0MB)

- **Generated Examples**: 10 pixelated variations
  - Cat Portrait 1:
    - Bayer dithering (1716×2574, 468KB)
    - Floyd-Steinberg (1716×2574, 337KB)
  - Cat Portrait 2:
    - Bayer dithering (1212×1824, 194KB)
    - Floyd-Steinberg (1212×1824, 151KB)
  - Autumn Forest:
    - Bayer dithering (1296×1728, 262KB)
    - Floyd-Steinberg (1296×1728, 223KB)
    - Riemersma (216×288, 127KB)
  - Norway Landscape:
    - Bayer dithering (1998×1332, 248KB)
    - Floyd-Steinberg (1998×1332, 197KB)
    - Custom high-detail (6000×4000, 3.1MB)

#### 🔧 Configuration

- **.gitignore**: Comprehensive ignore rules for:
  - Rust build artifacts (`/target`, `*.pdb`)
  - WASM build outputs (`wasm/pkg/`, `*.wasm`)
  - Node.js dependencies and builds (`node_modules/`, `dist/`)
  - Large video files (`examples/output/*.mp4`)
  - Temporary processing scripts and directories
  - Development documentation archive (`docs/archive/`)
  - IDE and OS-specific files

#### 📂 Repository Organization

- **docs/archive/**: Moved historical development notes:
  - `STEP_*.md` files (18 implementation milestone docs)
  - `ARCHITECTURE.md` - Early architecture planning
  - `CONVERSION_PLAN.md` - Python-to-Rust conversion notes
  - `WEB_GUI_PLAN.md`, `WEB_GUI_DEBUGGING.md` - Development artifacts
  - `VIDEO_COMPARISON.md` - Feature comparison notes

### Changed

- **README.md**:
  - Updated all GitHub URLs from placeholder to `https://github.com/muhammad1438/pixelateR`
  - Mermaid diagrams now use accessible color scheme:
    - Purple (`#7C3AED`) for core processing components
    - Green (`#10B981`) for WASM/output components
    - Amber (`#F59E0B`) for decision points
    - All with white text and proper stroke widths for visibility
  - Logo resized from full width to 400px for better presentation

- **CONTRIBUTING.md**: Updated upstream repository URL

- **docs/README.md**: Updated with new documentation structure and archive organization

### Technical Details

#### Dithering Algorithms Showcased
- **Bayer (Ordered Dithering)**: 4×4 matrix, consistent patterns, retro aesthetic
- **Floyd-Steinberg (Error Diffusion)**: Smooth gradients, natural appearance
- **Riemersma (Hilbert Curve)**: Unique texture, artistic effect

#### Processing Parameters Demonstrated
- **Factor**: 1-8 (downsampling scale)
- **Upscale**: Nearest-neighbor resampling (e.g., 6×6)
- **Depth**: 0-2 (Sobel downsampling iterations)
- **Sobel**: 2-3 (edge detection kernel size)
- **Alpha**: 0.65 (edge blending strength)
- **Palette**: Pico8 16-color palette

#### Video Processing
- Example conversions of Big Buck Bunny (9:56, 14,315 frames):
  - Bayer: 122MB, 636×360, 1.7 Mbps
  - Floyd-Steinberg: 181MB, 636×360, 2.5 Mbps
  - Custom: 245MB, 320×180, 3.4 Mbps
- Files excluded from git via `.gitignore`

### Development Tools

- **Developed with**: Claude Code and OpenAI Codex (acknowledged in README)
- **Architecture**: Rust core, WASM bindings, TypeScript/Vite web frontend
- **Build Tools**: Cargo, wasm-pack, npm, FFmpeg

### Repository Metadata

- **License**: MIT
- **Repository**: https://github.com/muhammad1438/pixelateR
- **Language**: Rust 1.70+
- **Platforms**: CLI (cross-platform), Web (WASM), Video (FFmpeg-dependent)

---

## Future Releases

See [README.md - Roadmap](README.md#roadmap) for planned features:
- GPU acceleration via wgpu
- Additional color palettes (Gameboy, NES, C64)
- Pure Rust video encoding (rav1e integration)
- Multithreaded batch processing
- Web interface video upload support
- Palette editor
- Python bindings via PyO3
