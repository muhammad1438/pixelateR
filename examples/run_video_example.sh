#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
IN="$ROOT_DIR/examples/media/big-buck-bunny.mp4"
OUT="${1:-/tmp/pixelater_bbb.webm}"

if [[ ! -f "$IN" ]]; then
  echo "Example input not found: $IN" >&2
  exit 1
fi

echo "Running PixelateR CLI (video) on $IN → $OUT"
echo "NOTE: Requires ffmpeg dev libs (libav*) and building with --features video"

cmd=(cargo run -p pixelate_r --features video -- "$IN" "$OUT" \
  --palette 8 --dither bayer --depth 1 --sobel 3 --factor 4 --fps 30 --codec vp9)

echo "${cmd[@]}"
"${cmd[@]}"
echo "Done: $OUT"

