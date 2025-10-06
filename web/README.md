# PixelateR Web App (Material 3) — Scaffold

This is a minimal scaffold for the browser GUI. It expects the WASM bindings from `PixelateR/wasm` to be built with `wasm-pack` and placed under `web/pkg/`.

Quick start
- Build WASM:
  - Install wasm-pack: https://rustwasm.github.io/wasm-pack/installer/
  - From `PixelateR/wasm`: `wasm-pack build --target web --release`
  - Copy or symlink the generated `pkg/` into `PixelateR/web/pkg/`
- Run with Rust static server (recommended):
  - `cargo run -p pixelater_web_serve -- --root PixelateR/web --port 8080`
  - Open `http://localhost:8080`
- Alternative dev servers:
  - `miniserve PixelateR/web -p 8080` (after `cargo install miniserve`)
  - Vite or other static servers are fine; just ensure `pkg/` is served at `/pkg/`

Structure
- `index.html` — basic app shell (M3-inspired) with canvas preview and settings panel.
- `src/main.ts` — main thread UI; sends preview/transform jobs to the worker.
- `src/worker.ts` — loads WASM and runs compute off the main thread; returns RGBA buffers.
- `src/style.css` — minimal layout; replace with Material 3 components in later phases.

Notes
- The GUI will evolve to use Material Web Components (M3), lit/svelte, and a proper bundler. This scaffold unblocks WASM integration, a workerized preview loop, and basic export plumbing.
- See `PixelateR/docs/WEB_GUI_PLAN.md` for the full feature plan and roadmap.
 - See `PixelateR/docs/WEB_GUI_USAGE.md` for detailed usage and troubleshooting.
