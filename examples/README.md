# PixelateR Examples

This folder contains sample media for trying PixelateR via the CLI and the Web GUI.

## Files
- `media/big-buck-bunny.mp4` — short Big Buck Bunny clip for video processing demos.

## Run via CLI (Video)
Requires building with the `video` feature and FFmpeg system libraries installed (ffmpeg-next).

- Build and run (example flags):
```
cargo run -p pixelate_r --features video -- \
  PixelateR/examples/media/big-buck-bunny.mp4 \
  /tmp/pixelater_bbb.webm \
  --palette 8 --dither bayer --depth 1 --sobel 3 --factor 4 --fps 30
```
Notes:
- Output format is inferred by ffmpeg; you can adjust with `--codec vp9` and proper extension.
- If you want to stabilize the palette across frames: add `--refit false` once sequence args are fully wired.

## Run via Web GUI
- Build WASM: from `PixelateR/wasm` run:
```
wasm-pack build --target web --release && cp -r pkg ../web/
```
- Serve GUI with Rust server:
```
cargo run -p pixelater_web_serve -- --root PixelateR/web --port 8080
```
- Open `http://localhost:8080` in your browser
- Go to the Video tab, click “Open Video”, and select `PixelateR/examples/media/big-buck-bunny.mp4`
- Adjust settings and use “Start Export” to record an experimental WebM via MediaRecorder.

## Tips
- For faster preview on slower machines, increase “Preview Scale” in Advanced.
- Use presets to quickly explore styles (e.g., Game Boy, Pico-8).
- Edge overlay can help outlines pop; use a color with moderate intensity.

