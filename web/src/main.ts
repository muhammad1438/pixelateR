// Main thread: sets up UI, sends jobs to a Worker for preview/transform
import { HistoryManager } from './history';

const fileInput = document.getElementById("fileInput") as HTMLInputElement;
const openBtn = document.getElementById("openFile") as HTMLButtonElement;
const exportBtn = document.getElementById("exportImg") as HTMLButtonElement;
const canvas = document.getElementById("canvas") as HTMLCanvasElement;
const ctx = canvas.getContext("2d")!;
const origCanvas = document.getElementById("origCanvas") as HTMLCanvasElement;
const origCtx = origCanvas ? origCanvas.getContext('2d')! : null;
const videoEl = document.getElementById("video") as HTMLVideoElement;
const videoInput = document.getElementById("videoInput") as HTMLInputElement;
const openVideoBtn = document.getElementById("openVideoBtn") as HTMLButtonElement;
const playPauseBtn = document.getElementById("playPause") as HTMLButtonElement;
const videoSeek = document.getElementById("videoSeek") as HTMLInputElement;
const videoFpsEl = document.getElementById("videoFps") as HTMLInputElement;
const exportWebMBtn = document.getElementById("exportWebM") as HTMLButtonElement;
const stopExportBtn = document.getElementById("stopExport") as HTMLButtonElement;
const exportFramesBtn = document.getElementById("exportFrames") as HTMLButtonElement;
const autoCropBtn = document.getElementById("autoCrop") as HTMLButtonElement;
const snapshotBtn = document.getElementById("snapshotBtn") as HTMLButtonElement;
const exportHud = document.getElementById("exportHud") as HTMLDivElement;
const exportTimeEl = document.getElementById("exportTime") as HTMLSpanElement;
const exportFramesEl = document.getElementById("exportFramesDisplay") as HTMLSpanElement;
const exportFpsEl = document.getElementById("exportFps") as HTMLSpanElement;
const zoomInBtn = document.getElementById("zoomIn") as HTMLButtonElement;
const zoomOutBtn = document.getElementById("zoomOut") as HTMLButtonElement;
const zoomResetBtn = document.getElementById("zoomReset") as HTMLButtonElement;
const zoomReadout = document.getElementById("zoomReadout") as HTMLDivElement;
const encCodecEl = document.getElementById('encCodec') as HTMLSelectElement;
const encQualityEl = document.getElementById('encQuality') as HTMLSelectElement;
const encBitrateEl = document.getElementById('encBitrate') as HTMLInputElement;
const encBitrateWrap = document.getElementById('encBitrateWrap') as HTMLLabelElement;
const undoBtn = document.getElementById('undo') as HTMLButtonElement;
const redoBtn = document.getElementById('redo') as HTMLButtonElement;

// History manager for undo/redo
const historyManager = new HistoryManager(50);

// Worker setup
const worker = new Worker("/src/worker.ts", { type: "module" });
let requestId = 0;
let latestApplied = 0;

worker.onmessage = (ev: MessageEvent<any>) => {
  const data = ev.data || {};

  // Handle log messages from worker
  if (data.type === 'log') {
    const logFn = data.level === 'error' ? console.error : data.level === 'warn' ? console.warn : data.level === 'info' ? console.info : console.log;
    logFn('[Worker]', data.message);
    return;
  }

  const { id, width, height, buffer, error } = data;
  console.log('[Main] Received message from worker:', { id, width, height, bufferSize: buffer?.byteLength, error });
  if (error) {
    console.error("[Main] Worker error:", error);
    // Don't clear canvas on error, keep showing previous result
    return;
  }
  if (typeof id !== "number" || !buffer) {
    console.warn('[Main] Invalid worker response - no id or buffer');
    return;
  }
  if (id < latestApplied) {
    console.log('[Main] Dropping stale result', id, '(latest is', latestApplied, ')');
    return; // drop stale
  }
  latestApplied = id;
  console.log('[Main] Applying result from job', id);
  const out = new Uint8ClampedArray(buffer);

  // Debug: Check if buffer has non-zero values
  let nonZeroCount = 0;
  let totalSum = 0;
  let sampleSize = Math.min(1000, out.length);
  for (let i = 0; i < sampleSize; i++) {
    if (out[i] > 0) nonZeroCount++;
    totalSum += out[i];
  }
  console.log(`[Main] Buffer sample: ${nonZeroCount}/${sampleSize} non-zero pixels, avg=${(totalSum/sampleSize).toFixed(2)}`);

  if (nonZeroCount === 0) {
    console.error('[Main] ⚠️ Worker returned all-zero buffer! Image will be blank.');
  }

  // Validate buffer size
  const expectedSize = width * height * 4;
  if (out.length !== expectedSize) {
    console.error(`[Main] ❌ Buffer size mismatch! Expected ${expectedSize} bytes (${width}x${height}x4), got ${out.length} bytes`);
    console.error(`[Main] This likely means WASM returned indexed/paletted data instead of RGBA`);
    return;
  }

  // Scale up preview results to match original canvas size
  const needsScaling = (canvas.width !== width || canvas.height !== height);

  if (needsScaling) {
    console.log(`[Main] Scaling preview ${width}x${height} → ${canvas.width}x${canvas.height}`);
    try {
      // Create temp canvas at preview size
      const tempCanvas = new OffscreenCanvas(width, height);
      const tempCtx = tempCanvas.getContext('2d')!;
      const outData = new ImageData(out, width, height);
      tempCtx.putImageData(outData, 0, 0);

      // Scale up to main canvas using nearest-neighbor (pixelated)
      ctx.imageSmoothingEnabled = false;
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      ctx.drawImage(tempCanvas, 0, 0, width, height, 0, 0, canvas.width, canvas.height);
    } catch (e) {
      console.error('[Main] ❌ Error creating/rendering ImageData:', e);
      return;
    }
  } else {
    try {
      const outData = new ImageData(out, width, height);
      ctx.putImageData(outData, 0, 0);
    } catch (e) {
      console.error('[Main] ❌ Error creating/rendering ImageData:', e);
      return;
    }
  }
  console.log('[Main] ✓ Image rendered to canvas');
  console.log('[Main] Canvas visible?', canvas.offsetWidth, 'x', canvas.offsetHeight, 'display:', window.getComputedStyle(canvas).display);
  console.log('[Main] Canvas style.transform:', canvas.style.transform, 'style.clipPath:', canvas.style.clipPath);

  // Save to history after successful render
  historyManager.pushState(canvas, `Processed (${ditherEl.value}, factor:${factorEl.value})`);
  updateUndoRedoButtons();

  // Update compare clip after drawing
  const cToggle = document.getElementById('compareToggle') as HTMLInputElement;
  const divider = document.getElementById('compareDivider') as HTMLDivElement;
  if (cToggle && divider) {
    const oc = document.getElementById('origCanvas') as HTMLCanvasElement;
    if (!cToggle.checked) {
      divider.style.display = 'none';
      if (oc) oc.style.display = 'none';
    } else {
      divider.style.display = 'none'; // No divider needed for side-by-side
      if (oc) oc.style.display = 'block';
    }
  }
  if (exporting && document.querySelector<HTMLButtonElement>('button.tab.active')?.dataset.tab === 'video') {
    // Count frames while exporting (approximate, based on processed frames applied)
    // We update HUD via interval below.
    (window as any).__exportFrames = ((window as any).__exportFrames || 0) + 1;
  }
};

const factorEl = document.getElementById("factor") as HTMLInputElement;
const depthEl = document.getElementById("depth") as HTMLInputElement;
const sobelEl = document.getElementById("sobel") as HTMLInputElement;
const alphaEl = document.getElementById("alpha") as HTMLInputElement;
const paletteModeEl = document.getElementById("paletteMode") as HTMLSelectElement;
const paletteValEl = document.getElementById("paletteValue") as HTMLInputElement;
const ditherEl = document.getElementById("dither") as HTMLSelectElement;
const ditherStrengthEl = document.getElementById("ditherStrength") as HTMLInputElement;
const palettePresetEl = document.getElementById("palettePreset") as HTMLSelectElement;
const paletteHexEl = document.getElementById("paletteHex") as HTMLInputElement;
const addHex = document.getElementById("addHex") as HTMLInputElement;
const addHexBtn = document.getElementById("addHexBtn") as HTMLButtonElement;
const swatches = document.getElementById("swatches") as HTMLDivElement;
const palAuto = document.getElementById("paletteAuto") as HTMLDivElement;
const palPre = document.getElementById("palettePre") as HTMLDivElement;
const palCustom = document.getElementById("paletteCustom") as HTMLDivElement;
const svdEl = document.getElementById("svd") as HTMLInputElement;
const claheEl = document.getElementById("clahe") as HTMLInputElement;
const satMulEl = document.getElementById("satMul") as HTMLInputElement;
const valMulEl = document.getElementById("valMul") as HTMLInputElement;
const edgeThEl = document.getElementById("edgeTh") as HTMLInputElement;
const brightnessEl = document.getElementById("brightness") as HTMLInputElement;
const contrastEl = document.getElementById("contrast") as HTMLInputElement;

// Debug: Check if elements exist
if (!brightnessEl) console.error('[Main] ✗ brightness element not found!');
if (!contrastEl) console.error('[Main] ✗ contrast element not found!');
const tabs = Array.from(document.querySelectorAll<HTMLButtonElement>(".tab"));
const tabPanels = Array.from(document.querySelectorAll<HTMLElement>(".tab-panel"));
const themeToggle = document.getElementById("themeToggle") as HTMLButtonElement;
const previewScaleEl = document.getElementById("previewScale") as HTMLInputElement;
const upscaleXEl = document.getElementById("upscaleX") as HTMLInputElement;
const upscaleYEl = document.getElementById("upscaleY") as HTMLInputElement;
const webcamEl = document.getElementById("webcam") as HTMLVideoElement;
const startWebcamBtn = document.getElementById("startWebcam") as HTMLButtonElement;
const captureWebcamBtn = document.getElementById("captureWebcam") as HTMLButtonElement;
const stopWebcamBtn = document.getElementById("stopWebcam") as HTMLButtonElement;

let currentImage: ImageBitmap | null = null;
let videoLoaded = false;
let playing = false;
let lastPreviewAt = 0;
let exporting = false;
let mediaRecorder: MediaRecorder | null = null;
let recordedChunks: BlobPart[] = [];
let exportStart = 0;
let exportHudTimer: number | undefined;
let framesExporting = false;
let cancelFrames = false;
let webcamActive = false;
let webcamStream: MediaStream | null = null;

function readImageFile(file: File): Promise<ImageBitmap> {
  return new Promise((resolve, reject) => {
    const url = URL.createObjectURL(file);
    const img = new Image();
    img.onload = () => {
      createImageBitmap(img).then(resolve, reject);
      URL.revokeObjectURL(url);
    };
    img.onerror = reject;
    img.src = url;
  });
}

function drawBitmap(bmp: ImageBitmap) {
  // Set canvas dimensions and draw original to main canvas
  canvas.width = bmp.width;
  canvas.height = bmp.height;
  ctx.drawImage(bmp, 0, 0);

  // Draw original to origCanvas for comparison
  if (origCtx) {
    origCanvas.width = bmp.width;
    origCanvas.height = bmp.height;
    origCtx.clearRect(0,0,origCanvas.width, origCanvas.height);
    origCtx.drawImage(bmp, 0, 0);
  }

  console.log('[Main] drawBitmap:', bmp.width, 'x', bmp.height, '| canvas displayed:', canvas.offsetWidth, 'x', canvas.offsetHeight);

  // Clear history and save initial state when loading new image
  historyManager.clear();
  historyManager.pushState(canvas, 'Original image');
  updateUndoRedoButtons();
}

function getConfig() {
  // Palette value routing
  let palette_value = "";
  const palette_mode = paletteModeEl.value;

  if (palette_mode === "auto") {
    palette_value = String(Number(paletteValEl.value) || 8);
  } else if (palette_mode === "predefined") {
    palette_value = palettePresetEl.value;
  } else if (palette_mode === "custom") {
    const customColors = getCustomPaletteHex();
    if (customColors.length === 0) {
      // Fallback to auto if custom palette is empty
      console.warn('[Main] Custom palette empty, falling back to auto palette');
      // Return modified config with auto palette
      const config = buildConfigObject("auto", "8");
      return config;
    } else {
      palette_value = customColors.join(",");
    }
  }

  return buildConfigObject(palette_mode, palette_value);
}

function buildConfigObject(mode: string, value: string) {
  // Clamp values to safe ranges to prevent WASM crashes
  const factor = Math.max(1, Math.min(20, Number(factorEl.value) || 4));
  const depth = Math.max(0, Math.min(3, Number(depthEl.value) || 0));
  const sobel = Math.max(2, Math.min(10, Number(sobelEl.value) || 3));
  const alpha = Math.max(0, Math.min(1, Number(alphaEl.value) || 0.6));

  return {
    factor,
    depth,
    sobel,
    alpha,
    palette_mode: mode,
    palette_value: value,
    dither: ditherEl.value,
    dither_strength: Number(ditherStrengthEl.value),
    svd: svdEl.checked,
    clahe_strength: Number(claheEl.value),
    hsv_sat_mul: Number(satMulEl.value),
    hsv_val_mul: Number(valMulEl.value),
    edge_overlay: (document.getElementById("edgeOn") as HTMLInputElement).checked,
    edge_intensity: Number((document.getElementById("edgeInt") as HTMLInputElement).value),
    edge_color: (document.getElementById("edgeCol") as HTMLInputElement).value,
    edge_threshold: Number(edgeThEl?.value || 0.15),
    refit_palette: (document.getElementById("refitPalette") as HTMLInputElement)?.checked,
    keyframe_interval: Number((document.getElementById("keyInterval") as HTMLInputElement)?.value) || undefined,
    sensitivity: Number((document.getElementById("sceneSens") as HTMLInputElement)?.value) || undefined,
    pad_top: Number((document.getElementById("padTop") as HTMLInputElement)?.value) || undefined,
    pad_bottom: Number((document.getElementById("padBottom") as HTMLInputElement)?.value) || undefined,
    brightness: Number(brightnessEl?.value || 0),
    contrast: Number(contrastEl?.value || 0),
    upscale_x: Number((document.getElementById("upscaleX") as HTMLInputElement)?.value) || 1,
    upscale_y: Number((document.getElementById("upscaleY") as HTMLInputElement)?.value) || 1,
    quiet: true,
  };
}

function readInt(value: any): number | null {
  if (value === null || value === undefined || value === '') return null;
  const n = Number(value);
  if (!Number.isFinite(n)) return null;
  return Math.floor(n);
}

function predictOutputSize(cfg: any, inputW: number, inputH: number): { width: number; height: number } {
  let w = Math.max(1, Math.floor(inputW));
  let h = Math.max(1, Math.floor(inputH));

  const cfgWidth = readInt(cfg?.width);
  const cfgHeight = readInt(cfg?.height);
  const cfgFactor = readInt(cfg?.factor);

  if (cfgWidth !== null && cfgWidth > 0 && cfgHeight !== null && cfgHeight > 0) {
    w = cfgWidth;
    h = cfgHeight;
  } else if (cfgFactor !== null && cfgFactor > 0) {
    w = Math.max(1, Math.floor(w / cfgFactor));
    h = Math.max(1, Math.floor(h / cfgFactor));
  }

  const sobel = Math.max(1, readInt(cfg?.sobel) ?? 3);
  const depth = Math.max(0, readInt(cfg?.depth) ?? 1);
  for (let i = 0; i < depth; i++) {
    const nextW = Math.floor(w / sobel);
    const nextH = Math.floor(h / sobel);
    if (nextW === 0 || nextH === 0) break;
    w = nextW;
    h = nextH;
  }

  const upscaleX = Math.max(1, readInt(cfg?.upscale_x) ?? 1);
  const upscaleY = Math.max(1, readInt(cfg?.upscale_y) ?? 1);
  w = Math.max(1, w * upscaleX);
  h = Math.max(1, h * upscaleY);

  return { width: w, height: h };
}

async function runTransform() {
  if (!currentImage) {
    console.warn('[Main] runTransform called but no currentImage');
    return;
  }
  console.log('[Main] runTransform starting...');
  // Read pixels from canvas
  const w = currentImage.width;
  const h = currentImage.height;
  console.log('[Main] Creating offscreen canvas', w, 'x', h);
  const tmp = new OffscreenCanvas(w, h);
  const tctx = tmp.getContext("2d")!;
  tctx.drawImage(currentImage, 0, 0);
  const imgData = tctx.getImageData(0, 0, w, h);
  const rgba = imgData.data;
  console.log('[Main] Got image data, buffer size:', rgba.buffer.byteLength);

  const cfg = JSON.stringify(getConfig());
  const id = ++requestId;
  console.log('[Main] Sending job', id, 'to worker');
  console.log('[Main] Config:', cfg);
  // Transfer input buffer to worker
  worker.postMessage(
    { id, kind: "transform", width: w, height: h, channels: 4, config: cfg, buffer: rgba.buffer },
    [rgba.buffer]
  );
  console.log('[Main] Job', id, 'posted to worker');
}

openBtn.addEventListener("click", () => fileInput.click());
fileInput.addEventListener("change", async () => {
  try {
    const f = fileInput.files?.[0];
    if (!f) {
      console.warn('[Main] No file selected');
      return;
    }
    console.log('[Main] Loading file:', f.name, f.type, f.size, 'bytes');
    currentImage = await readImageFile(f);
    console.log('[Main] ImageBitmap created:', currentImage.width, 'x', currentImage.height);
    drawBitmap(currentImage);
    console.log('[Main] Calling runTransform...');
    await runTransform();
    console.log('[Main] runTransform completed');
  } catch (e) {
    console.error('[Main] ❌ ERROR loading/processing image:', e);
    console.error('[Main] Error stack:', (e as Error).stack);
  }
});

openVideoBtn?.addEventListener("click", () => videoInput.click());
videoInput.addEventListener("change", async () => {
  const f = videoInput.files?.[0];
  if (!f) return;
  const url = URL.createObjectURL(f);
  videoEl.src = url;
  await videoEl.play().catch(() => {});
  videoEl.pause();
  videoEl.currentTime = 0;
  videoLoaded = true;
  playing = false;
  // Ensure canvas is sized for video
  const w = videoEl.videoWidth || 640;
  const h = videoEl.videoHeight || 360;
  canvas.width = w;
  canvas.height = h;
  if (origCanvas) { origCanvas.width = w; origCanvas.height = h; }
  console.log('[Main] Video loaded:', w, 'x', h);
});

playPauseBtn?.addEventListener("click", async () => {
  if (!videoLoaded) return;
  if (playing) {
    videoEl.pause(); playing = false; playPauseBtn.textContent = "Play";
  } else {
    await videoEl.play().catch(() => {}); playing = true; playPauseBtn.textContent = "Pause";
  }
});

videoEl.addEventListener("loadedmetadata", () => {
  videoSeek.max = String(videoEl.duration || 0);
});
videoEl.addEventListener("timeupdate", () => {
  videoSeek.value = String(videoEl.currentTime || 0);
});
videoSeek.addEventListener("input", () => {
  if (!videoLoaded) return; videoEl.currentTime = Number(videoSeek.value);
});

exportWebMBtn?.addEventListener("click", async () => {
  if (exporting) return;
  // Prefer WebCodecs (IVF) if available and supported
  const hasWebCodecs = 'VideoEncoder' in window;
  if (hasWebCodecs) {
    try {
      await exportWithWebCodecs();
      return;
    } catch (e) {
      console.warn('[Export] WebCodecs failed, falling back to MediaRecorder', e);
    }
  }
  // Fallback: MediaRecorder realtime capture
  const fps = Number(videoFpsEl.value) || 30;
  const stream = canvas.captureStream(fps);
  const br = getEncoderBitrate() * 1000;
  let mime = encCodecEl?.value === 'vp8' ? 'video/webm;codecs=vp8' : 'video/webm;codecs=vp9';
  let options: any = { mimeType: mime };
  try {
    (options as any).videoBitsPerSecond = br;
    mediaRecorder = new MediaRecorder(stream, options);
  } catch {
    mediaRecorder = new MediaRecorder(stream);
  }
  recordedChunks = [];
  mediaRecorder.ondataavailable = (e) => { if (e.data && e.data.size > 0) recordedChunks.push(e.data); };
  mediaRecorder.onstop = () => {
    const blob = new Blob(recordedChunks, { type: "video/webm" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a"); a.href = url; a.download = "pixelater.webm"; a.click(); URL.revokeObjectURL(url);
    exporting = false; stopExportBtn.disabled = true; exportWebMBtn.disabled = false;
    exportHud.classList.remove('active');
    if (exportHudTimer) window.clearInterval(exportHudTimer);
  };
  mediaRecorder.start(); exporting = true; stopExportBtn.disabled = false; exportWebMBtn.disabled = true;
  // Auto-play to render frames during export
  videoEl.play().catch(() => {}); playing = true; playPauseBtn.textContent = "Pause";
  // Init HUD
  (window as any).__exportFrames = 0;
  exportStart = performance.now();
  exportHud.classList.add('active');
  exportHudTimer = window.setInterval(() => {
    const frames = (window as any).__exportFrames || 0;
    const elapsedMs = performance.now() - exportStart;
    const seconds = Math.floor(elapsedMs / 1000);
    const mm = String(Math.floor(seconds / 60)).padStart(2, '0');
    const ss = String(seconds % 60).padStart(2, '0');
    exportTimeEl.textContent = `${mm}:${ss}`;
    exportFramesEl.textContent = String(frames);
    const fpsNow = Math.round((frames / (elapsedMs / 1000)) || 0);
    exportFpsEl.textContent = String(fpsNow);
  }, 250);
});

async function exportWithWebCodecs() {
  if (!videoLoaded) throw new Error('No video loaded');
  const fps = Number(videoFpsEl.value) || 30;
  const duration = videoEl.duration || 0;
  if (!duration || !isFinite(duration)) throw new Error('Invalid video duration');
  const totalFrames = Math.floor(duration * fps);

  // Pause for precise stepping
  videoEl.pause(); playing = false; playPauseBtn.textContent = 'Play';

  // Choose codec
  const uiCodec = encCodecEl?.value || 'vp9';
  let codec = uiCodec === 'vp8' ? 'vp8' : 'vp09.00.10.08'; // VP8 or VP9 profile 0
  const videoWidth = videoEl.videoWidth;
  const videoHeight = videoEl.videoHeight;
  const exportConfigObj = getConfig();
  const exportConfigJson = JSON.stringify(exportConfigObj);
  const { width: outWidth, height: outHeight } = predictOutputSize(exportConfigObj, videoWidth, videoHeight);
  // @ts-ignore
  const supported = await (window as any).VideoEncoder.isConfigSupported?.({ codec, width: outWidth, height: outHeight, framerate: fps });
  if (!supported || !supported.supported) codec = 'vp8';

  // IVF writer
  const w = videoWidth, h = videoHeight;
  const frames: Array<{data: Uint8Array, timestamp: number}> = [];
  let frameCount = 0;
  // @ts-ignore
  const encoder = new (window as any).VideoEncoder({
    output: (chunk: any) => {
      const data = new Uint8Array(chunk.byteLength);
      chunk.copyTo(data);
      frames.push({ data, timestamp: chunk.timestamp });
      frameCount++;
    },
    error: (e: any) => { throw e; }
  });
  const bitrate = getEncoderBitrate() * 1000;
  encoder.configure({ codec, width: outWidth, height: outHeight, framerate: fps, hardwareAcceleration: 'prefer-hardware', bitrate });

  // HUD
  exporting = true; framesExporting = false; stopExportBtn.disabled = false; exportWebMBtn.disabled = true;
  (window as any).__exportFrames = 0;
  exportStart = performance.now();
  exportHud.classList.add('active');
  exportHudTimer = window.setInterval(() => {
    const f = (window as any).__exportFrames || 0;
    const elapsedMs = performance.now() - exportStart;
    const seconds = Math.floor(elapsedMs / 1000);
    const mm = String(Math.floor(seconds / 60)).padStart(2, '0');
    const ss = String(seconds % 60).padStart(2, '0');
    exportTimeEl.textContent = `${mm}:${ss}`;
    exportFramesEl.textContent = String(f);
    const fpsNow = Math.round((f / (elapsedMs / 1000)) || 0);
    exportFpsEl.textContent = String(fpsNow);
  }, 250);

  // Process frames
  const tmp = new OffscreenCanvas(w, h);
  const tctx = tmp.getContext('2d')!;
  for (let i=0; i<totalFrames; i++) {
    const t = i / fps;
    await new Promise<void>((resolve) => {
      const seekHandler = () => { videoEl.removeEventListener('seeked', seekHandler); resolve(); };
      videoEl.addEventListener('seeked', seekHandler);
      videoEl.currentTime = Math.min(t, duration - 1e-3);
    });
    // Draw and transform frame via worker
    tctx.drawImage(videoEl, 0, 0);
    const img = tctx.getImageData(0, 0, w, h);
    const id = ++requestId;
    const result: { pixels: Uint8Array; width: number; height: number } = await new Promise((resolve) => {
      const handler = (ev: MessageEvent<any>) => {
        const data = ev.data || {};
        if (data.type === 'log') return;
        if (data.id === id && data.buffer) {
          (worker as any).removeEventListener('message', handler);
          const width = data.width ?? outWidth;
          const height = data.height ?? outHeight;
          resolve({ pixels: new Uint8Array(data.buffer), width, height });
        }
      };
      (worker as any).addEventListener('message', handler);
      worker.postMessage({ id, kind: 'transform', width: w, height: h, channels: 4, config: exportConfigJson, buffer: img.data.buffer }, [img.data.buffer]);
    });
    // Create VideoFrame from transformed RGBA
    const outImage = new ImageData(new Uint8ClampedArray(result.pixels), result.width, result.height);
    // @ts-ignore
    const frame = new (window as any).VideoFrame(outImage, { timestamp: Math.round((i * 1_000_000) / fps) });
    encoder.encode(frame, { keyFrame: i === 0 });
    frame.close();
    (window as any).__exportFrames = i+1;
    if (i % 5 === 0) await new Promise(r => setTimeout(r, 0));
  }
  await encoder.flush();
  encoder.close();

  // Write IVF
  function writeIVF(frames: Array<{data: Uint8Array, timestamp: number}>, w: number, h: number, fps: number, fourcc: string) {
    const header = new Uint8Array(32);
    const view = new DataView(header.buffer);
    // 'DKIF'
    header.set([0x44,0x4B,0x49,0x46], 0);
    view.setUint16(4, 0, true); // version
    view.setUint16(6, 32, true); // header size
    header.set(new TextEncoder().encode(fourcc), 8);
    view.setUint16(12, w, true);
    view.setUint16(14, h, true);
    view.setUint32(16, 1, true); // timebase denom
    view.setUint32(20, fps, true); // timebase num
    view.setUint32(24, frames.length, true);
    view.setUint32(28, 0, true);
    const chunks: Uint8Array[] = [header];
    for (let i=0;i<frames.length;i++) {
      const f = frames[i];
      const fh = new Uint8Array(12);
      const dv = new DataView(fh.buffer);
      dv.setUint32(0, f.data.length, true);
      dv.setBigUint64(4, BigInt(i), true);
      chunks.push(fh, f.data);
    }
    let total = 0; for (const c of chunks) total += c.length;
    const out = new Uint8Array(total);
    let off = 0; for (const c of chunks) { out.set(c, off); off += c.length; }
    return out;
  }
  const fourcc = codec === 'vp8' ? 'VP80' : 'VP90';
  const ivfData = writeIVF(frames, outWidth, outHeight, fps, fourcc);
  const blob = new Blob([ivfData], { type: 'video/x-ivf' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a'); a.href = url; a.download = 'pixelater.ivf'; a.click(); URL.revokeObjectURL(url);

  exporting = false; framesExporting = false; stopExportBtn.disabled = true; exportWebMBtn.disabled = false;
  exportHud.classList.remove('active'); if (exportHudTimer) window.clearInterval(exportHudTimer);
}
stopExportBtn?.addEventListener("click", () => {
  if (mediaRecorder && exporting) { mediaRecorder.stop(); }
  if (framesExporting) { cancelFrames = true; }
});

function debounce<T extends (...args: any[]) => void>(fn: T, delay = 150) {
  let t: number | undefined;
  return (...args: Parameters<T>) => {
    if (t) window.clearTimeout(t);
    t = window.setTimeout(() => fn(...args), delay);
  };
}

const requestPreview = debounce(async () => {
  console.log('[Main] requestPreview called');
  if (!currentImage) {
    console.log('[Main] No currentImage, skipping');
    return;
  }
  const w = currentImage.width;
  const h = currentImage.height;
  console.log('[Main] Processing image:', `${w}x${h}`);
  const tmp = offscreen(w, h);
  const tctx = tmp.getContext("2d")!;
  tctx.drawImage(currentImage, 0, 0);
  const imgData = tctx.getImageData(0, 0, w, h);
  const cfg = JSON.stringify(getConfig());
  const base = Math.max(1, Math.min(4, Number(previewScaleEl?.value) || 2));
  for (let sd = base; sd >= 1; sd--) {
    const id = ++requestId;
    const buf = imgData.data.buffer.slice(0);
    worker.postMessage({ id, kind: "preview", width: w, height: h, channels: 4, scaleDown: sd, config: cfg, buffer: buf }, [buf]);
    await new Promise(r => setTimeout(r, 40));
  }
}, 150);

for (const el of [factorEl, depthEl, sobelEl, alphaEl, paletteModeEl, paletteValEl, ditherEl, ditherStrengthEl]) {
  el.addEventListener("input", () => requestPreview());
  el.addEventListener("change", () => requestPreview());
}
for (const el of [palettePresetEl, paletteHexEl, addHex, document.getElementById("edgeOn") as HTMLInputElement, document.getElementById("edgeInt") as HTMLInputElement, document.getElementById("edgeCol") as HTMLInputElement]) {
  el.addEventListener("input", () => requestPreview());
  el.addEventListener("change", () => requestPreview());
}
for (const el of [svdEl, claheEl, satMulEl, valMulEl, previewScaleEl, edgeThEl, brightnessEl, contrastEl, upscaleXEl, upscaleYEl]) {
  el.addEventListener("input", () => requestPreview());
  el.addEventListener("change", () => requestPreview());
}

exportBtn.addEventListener("click", () => {
  const a = document.createElement("a");
  a.download = "pixelater.png";
  a.href = canvas.toDataURL("image/png");
  a.click();
});

// Snapshot current frame (video) or image canvas
snapshotBtn?.addEventListener('click', () => {
  const a = document.createElement('a');
  a.download = 'pixelater_frame.png';
  a.href = canvas.toDataURL('image/png');
  a.click();
});

// Zoom handling
let zoom = 1;
function applyZoom() {
  canvas.style.transform = `scale(${zoom})`;
  if (zoomReadout) zoomReadout.textContent = `${Math.round(zoom * 100)}%`;
  ;(window as any).__zoom = zoom;
}
function setZoom(z: number) {
  zoom = Math.max(0.25, Math.min(8, z));
  applyZoom();
}
zoomInBtn?.addEventListener('click', () => setZoom(zoom * 1.25));
zoomOutBtn?.addEventListener('click', () => setZoom(zoom / 1.25));
zoomResetBtn?.addEventListener('click', () => setZoom(1));
canvas.addEventListener('dblclick', () => setZoom(zoom === 1 ? 2 : 1));
// Ctrl + wheel to zoom
canvas.addEventListener('wheel', (e) => {
  const we = e as WheelEvent;
  if (we.ctrlKey) {
    e.preventDefault();
    const factor = we.deltaY > 0 ? 1/1.1 : 1.1;
    setZoom(zoom * factor);
  }
}, { passive: false });
applyZoom();
// Ensure compare UI is in a safe default (hidden) on load
function initCompareUI() {
  const divider = document.getElementById('compareDivider') as HTMLDivElement;
  const oc = document.getElementById('origCanvas') as HTMLCanvasElement;
  if (divider) divider.style.display = 'none';
  if (oc) oc.style.display = 'none';
}
initCompareUI();

// Compare & loupe controls (update clip without re-render)
function updateCompareUI() {
  const cToggle = document.getElementById('compareToggle') as HTMLInputElement;
  const divider = document.getElementById('compareDivider') as HTMLDivElement;
  if (!cToggle || !divider) return;
  if (!cToggle.checked) {
    divider.style.display = 'none';
    if (origCanvas) origCanvas.style.display = 'none';
  } else {
    divider.style.display = 'none'; // No divider for side-by-side
    if (origCanvas) {
      origCanvas.style.display = 'block';
      // If we have a current image or video, draw it to origCanvas
      const activeTab = document.querySelector<HTMLButtonElement>('.tab.active')?.dataset.tab;
      if (activeTab === 'image' && currentImage && origCtx) {
        if (origCanvas.width !== currentImage.width || origCanvas.height !== currentImage.height) {
          origCanvas.width = currentImage.width;
          origCanvas.height = currentImage.height;
        }
        origCtx.clearRect(0, 0, origCanvas.width, origCanvas.height);
        origCtx.drawImage(currentImage, 0, 0);
      } else if (activeTab === 'video' && videoLoaded && origCtx) {
        const w = videoEl.videoWidth || canvas.width;
        const h = videoEl.videoHeight || canvas.height;
        if (origCanvas.width !== w || origCanvas.height !== h) {
          origCanvas.width = w;
          origCanvas.height = h;
        }
        origCtx.clearRect(0, 0, w, h);
        origCtx.drawImage(videoEl, 0, 0, w, h);
      }
    }
  }
}
document.getElementById('compareToggle')?.addEventListener('change', updateCompareUI);
document.getElementById('compareSplit')?.addEventListener('input', updateCompareUI);

// Loupe follow
canvas.addEventListener('mousemove', (e) => {
  const lToggle = document.getElementById('loupeToggle') as HTMLInputElement;
  const el = document.getElementById('loupe') as HTMLDivElement;
  const lcv = document.getElementById('loupeCanvas') as HTMLCanvasElement;
  if (!lToggle || !lToggle.checked || !el || !lcv) { if (el) el.style.display = 'none'; return; }
  const lctx = lcv.getContext('2d')!;
  el.style.display = 'block';
  const rect = canvas.getBoundingClientRect();
  const stageRect = (document.querySelector('.stage') as HTMLElement).getBoundingClientRect();
  const zx = (window as any).__zoom || 1;
  const x = (e.clientX - rect.left) / zx;
  const y = (e.clientY - rect.top) / zx;
  const sx = Math.max(0, Math.min(canvas.width - 20, Math.floor(x - 10)));
  const sy = Math.max(0, Math.min(canvas.height - 20, Math.floor(y - 10)));
  const img = ctx.getImageData(sx, sy, 20, 20);
  lctx.imageSmoothingEnabled = false;
  const off = new OffscreenCanvas(20,20); const tctx = off.getContext('2d')!;
  tctx.putImageData(img, 0, 0);
  lctx.clearRect(0,0,120,120);
  // @ts-ignore
  lctx.drawImage(off, 0,0,20,20, 0,0,120,120);
  const sample = ctx.getImageData(Math.max(0,Math.min(canvas.width-1, Math.floor(x))), Math.max(0,Math.min(canvas.height-1, Math.floor(y))), 1,1).data;
  const r = sample[0], g = sample[1], b = sample[2];
  const hex = '#' + [r,g,b].map(v=>v.toString(16).padStart(2,'0')).join('');
  const info = document.getElementById('loupeInfo') as HTMLDivElement;
  if (info) info.textContent = `RGB: ${r},${g},${b}  HEX: ${hex}`;
  const lx = e.clientX - stageRect.left + 16;
  const ly = e.clientY - stageRect.top + 16;
  el.style.left = `${lx}px`;
  el.style.top = `${ly}px`;
});
canvas.addEventListener('mouseleave', () => { const el = document.getElementById('loupe') as HTMLDivElement; if (el) el.style.display = 'none'; });

// Encoder quality UI
function getEncoderBitrate(): number {
  const q = encQualityEl?.value || 'medium';
  if (q === 'low') return 1500; // kbps
  if (q === 'high') return 8000;
  if (q === 'custom') return Math.max(100, Number(encBitrateEl?.value) || 4000);
  return 4000; // medium default
}
encQualityEl?.addEventListener('change', () => {
  const showCustom = encQualityEl.value === 'custom';
  if (encBitrateWrap) encBitrateWrap.style.display = showCustom ? '' : 'none';
});
if (encBitrateWrap && encQualityEl) encBitrateWrap.style.display = encQualityEl.value === 'custom' ? '' : 'none';

// Auto-crop letterbox detection
autoCropBtn?.addEventListener('click', () => {
  if (!videoLoaded) return;
  const w = videoEl.videoWidth || 0;
  const h = videoEl.videoHeight || 0;
  if (!w || !h) return;
  const tmp = new OffscreenCanvas(w, h);
  const tctx = tmp.getContext('2d')!;
  tctx.drawImage(videoEl, 0, 0, w, h);
  const img = tctx.getImageData(0, 0, w, h).data;
  function rowStats(y: number) {
    let sum = 0, sum2 = 0;
    for (let x = 0; x < w; x++) {
      const i = (y * w + x) * 4;
      const r = img[i], g = img[i+1], b = img[i+2];
      const yv = 0.2126*r + 0.7152*g + 0.0722*b; // 0..255
      sum += yv; sum2 += yv*yv;
    }
    const mean = sum / w;
    const var_ = Math.max(0, sum2 / w - mean*mean);
    return { mean, var_ };
  }
  // scan top
  let top = 0;
  for (let y = 0; y < Math.min( Math.floor(h*0.3), 200 ); y++) {
    const {mean, var_} = rowStats(y);
    if (mean < 8 && var_ < 16) top++; else break;
  }
  // scan bottom
  let bottom = 0;
  for (let y = h-1; y >= Math.max(h - Math.floor(h*0.3), h-200); y--) {
    const {mean, var_} = rowStats(y);
    if (mean < 8 && var_ < 16) bottom++; else break;
  }
  (document.getElementById('padTop') as HTMLInputElement).value = String(top);
  (document.getElementById('padBottom') as HTMLInputElement).value = String(bottom);
  saveSettings();
  console.info(`[AutoCrop] Detected top=${top}, bottom=${bottom}`);
});

// Frame-accurate export: PNG frames into a TAR archive
// Uses chunked processing to keep UI responsive
exportFramesBtn?.addEventListener('click', async () => {
  if (!videoLoaded) return;
  const fps = Number(videoFpsEl.value) || 30;
  const duration = videoEl.duration || 0;
  if (!duration || !isFinite(duration)) return;
  const totalFrames = Math.floor(duration * fps);

  // Chunk configuration
  const FRAMES_PER_CHUNK = 10;
  const YIELD_DELAY_MS = 50;

  // Pause playback for precise stepping
  videoEl.pause(); playing = false; playPauseBtn.textContent = 'Play';
  exporting = true; framesExporting = true;
  exportStart = performance.now();
  (window as any).__exportFrames = 0;
  exportHud.classList.add('active');
  if (exportHudTimer) window.clearInterval(exportHudTimer);

  // Progress tracking
  let lastFrameCount = 0;
  let estimatedTotalMs = 0;

  function updateProgress(currentFrame: number) {
    const elapsedMs = performance.now() - exportStart;
    const seconds = Math.floor(elapsedMs / 1000);
    const mm = String(Math.floor(seconds / 60)).padStart(2, '0');
    const ss = String(seconds % 60).padStart(2, '0');
    exportTimeEl.textContent = `${mm}:${ss}`;
    exportFramesEl.textContent = String(currentFrame);
    const fpsNow = Math.round((currentFrame / (elapsedMs / 1000)) || 0);
    exportFpsEl.textContent = String(fpsNow);

    // Calculate ETA
    if (currentFrame > lastFrameCount) {
      const framesProcessed = currentFrame - lastFrameCount;
      const msPerFrame = elapsedMs / framesProcessed;
      const remainingFrames = totalFrames - currentFrame;
      estimatedTotalMs = remainingFrames * msPerFrame;
      const etaSeconds = Math.floor(estimatedTotalMs / 1000);
      const etaMm = String(Math.floor(etaSeconds / 60)).padStart(2, '0');
      const etaSs = String(etaSeconds % 60).padStart(2, '0');
      exportHud.setAttribute('title', `ETA: ${etaMm}:${etaSs} (${Math.round(msPerFrame)}ms/frame)`);
    }

    lastFrameCount = currentFrame;
  }

  exportHudTimer = window.setInterval(() => updateProgress((window as any).__exportFrames || 0), 250);

  // Helper: build TAR archive in memory
  const tarParts: Uint8Array[] = [];
  let tarSize = 0;
  function pad(n: number) { return (n + 511) & ~511; }
  function oct(num: number, len: number) {
    let s = num.toString(8);
    if (s.length > len-1) s = s.slice(-len+1);
    s = s.padStart(len-1, '0') + '\0';
    return s;
  }
  function putStr(buf: Uint8Array, off: number, s: string, len: number) {
    for (let i=0;i<len;i++) buf[off+i] = i<s.length ? s.charCodeAt(i) : 0;
  }
  function addFile(name: string, data: Uint8Array) {
    const header = new Uint8Array(512);
    putStr(header, 0, name, 100);
    putStr(header, 100, oct(0o644, 8), 8);
    putStr(header, 108, oct(0,8), 8); // uid
    putStr(header, 116, oct(0,8), 8); // gid
    putStr(header, 124, oct(data.length, 12), 12);
    putStr(header, 136, oct(Math.floor(Date.now()/1000), 12), 12);
    // checksum placeholder
    for (let i=148;i<156;i++) header[i] = 32; // spaces
    header[156] = '0'.charCodeAt(0); // typeflag
    putStr(header, 257, 'ustar', 6);
    putStr(header, 263, '00', 2);
    // compute checksum
    let sum = 0; for (let i=0;i<512;i++) sum += header[i];
    putStr(header, 148, oct(sum, 8), 8);
    tarParts.push(header); tarSize += 512;
    tarParts.push(data); tarSize += data.length;
    const padLen = pad(data.length) - data.length;
    if (padLen) { tarParts.push(new Uint8Array(padLen)); tarSize += padLen; }
  }

  // Iterate frames in chunks
  const tmp = new OffscreenCanvas(videoEl.videoWidth, videoEl.videoHeight);
  const tctx = tmp.getContext('2d')!;
  const exportFramesConfig = getConfig();
  const exportFramesConfigJson = JSON.stringify(exportFramesConfig);
  const { width: frameOutWidth, height: frameOutHeight } = predictOutputSize(exportFramesConfig, tmp.width, tmp.height);

  for (let i = 0; i < totalFrames; i++) {
    // Check for cancellation
    if (cancelFrames) {
      console.log('[Video Export] Cancelled by user at frame', i);
      break;
    }

    // Process frame
    const t = i / fps;
    await new Promise<void>((resolve) => {
      const seekHandler = () => { videoEl.removeEventListener('seeked', seekHandler); resolve(); };
      videoEl.addEventListener('seeked', seekHandler);
      videoEl.currentTime = Math.min(t, duration - 1e-3);
    });
    tctx.drawImage(videoEl, 0, 0);
    const w = tmp.width, h = tmp.height;
    const imgData = tctx.getImageData(0, 0, w, h);
    const id = ++requestId;

    // Send transform to worker and await a response via a temporary promise
    const result: { pixels: Uint8Array; width: number; height: number } = await new Promise((resolve, reject) => {
      const timeout = setTimeout(() => {
        (worker as any).removeEventListener('message', handler as any);
        reject(new Error(`Frame export timeout at frame ${i}`));
      }, 30000); // 30 second timeout per frame

      const handler = (ev: MessageEvent<any>) => {
        const data = ev.data || {};
        if (data.type === 'log') return;
        if (data.id === id && data.buffer) {
          (worker as any).removeEventListener('message', handler as any);
          clearTimeout(timeout);
          const width = data.width ?? frameOutWidth;
          const height = data.height ?? frameOutHeight;
          resolve({ pixels: new Uint8Array(data.buffer), width, height });
        }
      };
      (worker as any).addEventListener('message', handler);
      worker.postMessage({ id, kind: 'transform', width: w, height: h, channels: 4, config: exportFramesConfigJson, buffer: imgData.data.buffer }, [imgData.data.buffer]);
    });

    // Convert RGBA bytes to PNG via a temp canvas
    const outCanvas = new OffscreenCanvas(result.width, result.height);
    const octx = outCanvas.getContext('2d')!;
    const outImage = new ImageData(new Uint8ClampedArray(result.pixels), result.width, result.height);
    octx.putImageData(outImage, 0, 0);
    const blob = await outCanvas.convertToBlob({ type: 'image/png' });
    const buf = new Uint8Array(await blob.arrayBuffer());
    const fname = `frame_${String(i+1).padStart(5, '0')}.png`;
    addFile(fname, buf);

    // Update frame counter
    (window as any).__exportFrames = i + 1;

    // Yield after each chunk to keep UI responsive
    if ((i + 1) % FRAMES_PER_CHUNK === 0) {
      updateProgress(i + 1);
      await new Promise(resolve => setTimeout(resolve, YIELD_DELAY_MS));
    }
  }

  // End of archive: two empty blocks
  tarParts.push(new Uint8Array(512));
  tarParts.push(new Uint8Array(512));
  tarSize += 1024;
  // Concatenate parts
  const tarBuf = new Uint8Array(tarSize);
  let offset = 0;
  for (const part of tarParts) { tarBuf.set(part, offset); offset += part.length; }
  const tarBlob = new Blob([tarBuf], { type: 'application/x-tar' });
  if (!cancelFrames) {
    const url = URL.createObjectURL(tarBlob);
    const a = document.createElement('a'); a.href = url; a.download = 'pixelater_frames.tar'; a.click(); URL.revokeObjectURL(url);
  }
  exporting = false; framesExporting = false; cancelFrames = false;
  exportHud.classList.remove('active');
  exportHud.removeAttribute('title');
  if (exportHudTimer) window.clearInterval(exportHudTimer);
});

// Webcam controls
startWebcamBtn?.addEventListener("click", async () => {
  try {
    webcamStream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: "user" }, audio: false });
    webcamEl.srcObject = webcamStream;
    webcamActive = true;
  } catch (e) {
    console.error("Webcam error:", e);
    alert("Unable to access webcam: " + e);
  }
});
stopWebcamBtn?.addEventListener("click", () => {
  if (webcamStream) {
    webcamStream.getTracks().forEach(t => t.stop());
  }
  webcamStream = null; webcamActive = false;
});
captureWebcamBtn?.addEventListener("click", async () => {
  if (!webcamActive) return;
  const w = webcamEl.videoWidth || 0; const h = webcamEl.videoHeight || 0;
  if (!w || !h) return;
  const tmp = new OffscreenCanvas(w, h);
  const tctx = tmp.getContext("2d")!;
  tctx.drawImage(webcamEl, 0, 0, w, h);
  const bmp = await (tmp as any).transferToImageBitmap?.() || await createImageBitmap(tmp);
  currentImage = bmp as ImageBitmap;
  drawBitmap(currentImage);
  requestPreview();
});

// Tabs
tabs.forEach(btn => {
  btn.addEventListener("click", () => {
    const tab = btn.dataset.tab;
    if (!tab) return;
    tabs.forEach(t => t.classList.toggle("active", t === btn));
    tabs.forEach(t => t.setAttribute("aria-selected", String(t === btn)));
    tabPanels.forEach(p => p.classList.toggle("active", p.dataset.tabPanel === tab));
  });
});

// Keyboard navigation for tabs (left/right/home/end)
document.querySelector(".tabs")?.addEventListener("keydown", (e) => {
  const ke = e as KeyboardEvent;
  const current = document.activeElement as HTMLButtonElement | null;
  if (!current || !current.classList.contains("tab")) return;
  let idx = tabs.indexOf(current);
  if (idx < 0) return;
  let handled = true;
  switch (ke.key) {
    case "ArrowRight": idx = (idx + 1) % tabs.length; break;
    case "ArrowLeft": idx = (idx - 1 + tabs.length) % tabs.length; break;
    case "Home": idx = 0; break;
    case "End": idx = tabs.length - 1; break;
    default: handled = false;
  }
  if (handled) {
    e.preventDefault();
    tabs[idx].focus();
    tabs[idx].click();
  }
});

// Theme toggle
const logoDark = document.getElementById("logo-dark") as HTMLImageElement;
const logoLight = document.getElementById("logo-light") as HTMLImageElement;

function updateLogo() {
  const isLight = document.documentElement.getAttribute("data-theme") === "light";
  if (logoDark && logoLight) {
    logoDark.style.display = isLight ? "none" : "block";
    logoLight.style.display = isLight ? "block" : "none";
  }
}

themeToggle.addEventListener("click", () => {
  const light = document.documentElement.getAttribute("data-theme") === "light";
  document.documentElement.setAttribute("data-theme", light ? "dark" : "light");
  updateLogo();
});

// Initialize logo on page load
updateLogo();

// Global keyboard shortcuts
document.addEventListener('keydown', (e) => {
  const activeTab = document.querySelector<HTMLButtonElement>('button.tab.active')?.dataset.tab;
  if (activeTab === 'video') {
    if (e.code === 'Space') { e.preventDefault(); playPauseBtn?.click(); }
    const step = e.shiftKey ? 5 : 1;
    if (e.code === 'ArrowRight') { e.preventDefault(); videoEl.currentTime = Math.min((videoEl.currentTime || 0) + step, (videoEl.duration || 0) - 0.001); }
    if (e.code === 'ArrowLeft') { e.preventDefault(); videoEl.currentTime = Math.max((videoEl.currentTime || 0) - step, 0); }
    if (e.key.toLowerCase() === 's') { snapshotBtn?.click(); }
    if (e.key.toLowerCase() === 'e') { exportWebMBtn?.click(); }
    if (e.key === 'Escape') { stopExportBtn?.click(); }
  }
  if (e.key === '+' || (e.key === '=' && e.shiftKey)) { setZoom(zoom * 1.1); }
  if (e.key === '-' || e.key === '_') { setZoom(zoom / 1.1); }
  if (e.key.toLowerCase() === 'z') { setZoom(1); }
});

// Persist and restore settings
function saveSettings() {
  try {
    const cfg = getConfig();
    (cfg as any).custom_hex = getCustomPaletteHex();
    (cfg as any).preview_scale = Number(previewScaleEl?.value);
    (cfg as any).upscale_x = Number(upscaleXEl?.value);
    (cfg as any).upscale_y = Number(upscaleYEl?.value);
    localStorage.setItem("pixelater-settings", JSON.stringify(cfg));
  } catch {}
}
function loadSettings() {
  try {
    const raw = localStorage.getItem("pixelater-settings");
    if (!raw) return;
    const s = JSON.parse(raw);
    if (s.factor) factorEl.value = String(s.factor);
    if (s.depth !== undefined) depthEl.value = String(s.depth);
    if (s.sobel !== undefined) sobelEl.value = String(s.sobel);
    if (s.alpha !== undefined) alphaEl.value = String(s.alpha);
    if (s.palette_mode) paletteModeEl.value = s.palette_mode;
    if (s.palette_value) paletteValEl.value = s.palette_value;
    if (s.dither) ditherEl.value = s.dither;
    if (typeof s.svd === "boolean") svdEl.checked = s.svd;
    if (s.clahe_strength !== undefined) claheEl.value = String(s.clahe_strength);
    if (s.hsv_sat_mul !== undefined) satMulEl.value = String(s.hsv_sat_mul);
    if (s.hsv_val_mul !== undefined) valMulEl.value = String(s.hsv_val_mul);
    if (s.preview_scale !== undefined && previewScaleEl) previewScaleEl.value = String(s.preview_scale);
    if (s.edge_threshold !== undefined && edgeThEl) edgeThEl.value = String(s.edge_threshold);
    if (s.upscale_x !== undefined && upscaleXEl) upscaleXEl.value = String(s.upscale_x);
    if (s.upscale_y !== undefined && upscaleYEl) upscaleYEl.value = String(s.upscale_y);
  } catch {}
}

[factorEl, depthEl, sobelEl, alphaEl, paletteModeEl, paletteValEl, ditherEl, ditherStrengthEl, svdEl, claheEl, satMulEl, valMulEl, edgeThEl, upscaleXEl, upscaleYEl].forEach(el => {
  el.addEventListener("change", saveSettings);
  el.addEventListener("input", debounce(saveSettings, 300));
});

loadSettings();

// Offscreen canvas reuse
let _off: OffscreenCanvas | null = null;
function offscreen(w: number, h: number): OffscreenCanvas {
  if (!_off) _off = new OffscreenCanvas(w, h);
  if (_off.width !== w || _off.height !== h) { _off.width = w; _off.height = h; }
  return _off;
}

// Palette UI logic
function updatePaletteUI() {
  palAuto.classList.toggle("hidden", paletteModeEl.value !== "auto");
  palPre.classList.toggle("hidden", paletteModeEl.value !== "predefined");
  palCustom.classList.toggle("hidden", paletteModeEl.value !== "custom");
}
paletteModeEl.addEventListener("change", () => { updatePaletteUI(); requestPreview(); saveSettings(); });

function getCustomPaletteHex(): string[] {
  // parse input hex plus swatches
  const list: string[] = [];
  const raw = (paletteHexEl.value || "").split(",");
  for (const t of raw) {
    const s = t.trim(); if (!s) continue; list.push(normalizeHex(s));
  }
  swatches.querySelectorAll<HTMLDivElement>(".sw").forEach(div => {
    const h = div.getAttribute("data-hex"); if (h) list.push(normalizeHex(h));
  });
  return dedupe(list);
}
function dedupe(a: string[]) { return Array.from(new Set(a)); }
function normalizeHex(h: string) { const s = h.startsWith("#") ? h : ("#"+h); return s.slice(0,7).toLowerCase(); }
function addSwatch(hex: string) {
  const div = document.createElement("div");
  div.className = "sw";
  div.style.background = hex;
  div.title = hex;
  div.setAttribute("data-hex", hex);
  div.addEventListener("click", () => { div.remove(); requestPreview(); saveSettings(); });
  swatches.appendChild(div);
}
addHexBtn.addEventListener("click", () => {
  const hex = normalizeHex(addHex.value || "#000000");
  addSwatch(hex);
  requestPreview();
  saveSettings();
});

// Restore palette state (after loadSettings)
updatePaletteUI();
const saved = localStorage.getItem("pixelater-settings");
try {
  if (saved) {
    const s = JSON.parse(saved);
    if (Array.isArray(s.custom_hex)) {
      s.custom_hex.forEach((h: string) => addSwatch(normalizeHex(h)));
    }
  }
} catch {}

// Presets
function applyPreset(name: string) {
  switch (name) {
    case "gameboy":
      paletteModeEl.value = "predefined"; palettePresetEl.value = "GameBoyOriginal";
      factorEl.value = "6"; depthEl.value = "1"; sobelEl.value = "3"; alphaEl.value = "0.6";
      ditherEl.value = "bayer"; ditherStrengthEl.value = "0.6";
      svdEl.checked = true; claheEl.value = "0.3"; satMulEl.value = "1.0"; valMulEl.value = "1.0";
      break;
    case "pico8":
      paletteModeEl.value = "predefined"; palettePresetEl.value = "Pico8";
      factorEl.value = "4"; depthEl.value = "1"; sobelEl.value = "3"; alphaEl.value = "0.6";
      ditherEl.value = "none"; ditherStrengthEl.value = "0.13";
      svdEl.checked = true; claheEl.value = "0.4"; satMulEl.value = "1.2"; valMulEl.value = "1.1";
      break;
    case "newspaper":
      paletteModeEl.value = "auto"; paletteValEl.value = "2";
      factorEl.value = "5"; depthEl.value = "1"; sobelEl.value = "3"; alphaEl.value = "0.6";
      ditherEl.value = "bayer"; ditherStrengthEl.value = "1.0";
      svdEl.checked = false; claheEl.value = "0.2"; satMulEl.value = "0.7"; valMulEl.value = "0.9";
      break;
    case "posterize":
      paletteModeEl.value = "auto"; paletteValEl.value = "6";
      factorEl.value = "4"; depthEl.value = "1"; sobelEl.value = "3"; alphaEl.value = "0.6";
      ditherEl.value = "none"; ditherStrengthEl.value = "0.13";
      svdEl.checked = true; claheEl.value = "0.5"; satMulEl.value = "1.3"; valMulEl.value = "1.1";
      break;
  }
  updatePaletteUI();
  saveSettings();
  requestPreview();
}

document.querySelectorAll<HTMLButtonElement>(".preset").forEach(btn => {
  btn.addEventListener("click", () => applyPreset(btn.dataset.preset || ""));
});

// Randomize (simple deterministic via seed)
const randSeedEl = document.getElementById("randSeed") as HTMLInputElement;
const randomizeBtn = document.getElementById("randomize") as HTMLButtonElement;
randomizeBtn.addEventListener("click", () => {
  const seed = Number(randSeedEl.value) || 42;
  // Simple LCG
  let x = seed >>> 0;
  function rnd() { x = (1664525 * x + 1013904223) >>> 0; return (x & 0xffff) / 0xffff; }
  // Randomize a few knobs
  factorEl.value = String(2 + Math.floor(rnd() * 8));
  const modes = ["none","naive","bayer","floyd","atkinson"]; ditherEl.value = modes[Math.floor(rnd()*modes.length)];
  ditherStrengthEl.value = rnd().toFixed(2);
  satMulEl.value = (0.7 + rnd()*1.6).toFixed(1); valMulEl.value = (0.8 + rnd()*1.4).toFixed(1);
  claheEl.value = rnd().toFixed(2);
  // Palette mode
  const pmodes = ["auto","predefined","custom"]; paletteModeEl.value = pmodes[Math.floor(rnd()*pmodes.length)];
  if (paletteModeEl.value === "auto") { paletteValEl.value = String(2 + Math.floor(rnd()*10)); }
  if (paletteModeEl.value === "predefined") {
    const presets = ["MonoBW","Pico8","GameBoyOriginal","MicrosoftWindows16"]; palettePresetEl.value = presets[Math.floor(rnd()*presets.length)];
  }
  updatePaletteUI(); saveSettings(); requestPreview();
});

// Preview loop for video when active
function tick(ts: number) {
  const activeTab = document.querySelector<HTMLButtonElement>(".tab.active")?.dataset.tab;
  if (activeTab === "video" && videoLoaded) {
    const targetFps = 1000 / Math.max(5, Math.min(60, Number(videoFpsEl.value) || 30));
    if (ts - lastPreviewAt > targetFps) {
      lastPreviewAt = ts;
      // Draw current video frame to offscreen and send to worker
      const w = videoEl.videoWidth || canvas.width;
      const h = videoEl.videoHeight || canvas.height;
      if (w > 0 && h > 0) {
        // Draw original frame for compare view
        const cToggle = document.getElementById('compareToggle') as HTMLInputElement;
        if (origCtx && cToggle && cToggle.checked) {
          if (origCanvas.width !== w || origCanvas.height !== h) { origCanvas.width = w; origCanvas.height = h; }
          origCtx.clearRect(0,0,w,h);
          origCtx.drawImage(videoEl, 0, 0, w, h);
        }
        const tmp = new OffscreenCanvas(w, h);
        const tctx = tmp.getContext("2d")!;
        tctx.drawImage(videoEl, 0, 0, w, h);
        const imgData = tctx.getImageData(0, 0, w, h);
        const cfg = JSON.stringify(getConfig());
        const id = ++requestId;
        const sd = Math.max(1, Math.min(4, Number((document.getElementById('videoPreviewScale') as HTMLInputElement)?.value) || 1));
        worker.postMessage({ id, kind: "preview", width: w, height: h, channels: 4, scaleDown: sd, config: cfg, buffer: imgData.data.buffer }, [imgData.data.buffer]);
        // Update compare UI after posting
        (document.getElementById('compareSplit') as HTMLInputElement)?.dispatchEvent(new Event('input'));
      }
    }
  } else if (activeTab === "image" && webcamActive) {
    const targetFps = 1000 / 30;
    if (ts - lastPreviewAt > targetFps) {
      lastPreviewAt = ts;
      const w = webcamEl.videoWidth || 0; const h = webcamEl.videoHeight || 0;
      if (w > 0 && h > 0) {
        const tmp = new OffscreenCanvas(w, h);
        const tctx = tmp.getContext("2d")!;
        tctx.drawImage(webcamEl, 0, 0, w, h);
        const imgData = tctx.getImageData(0, 0, w, h);
        const cfg = JSON.stringify(getConfig());
        const id = ++requestId;
        worker.postMessage({ id, kind: "preview", width: w, height: h, channels: 4, scaleDown: 1, config: cfg, buffer: imgData.data.buffer }, [imgData.data.buffer]);
      }
    }
  }
  requestAnimationFrame(tick);
}
requestAnimationFrame(tick);

// Debug Console Setup
const debugOutput = document.getElementById("debug-output");
const debugToggle = document.getElementById("debug-toggle");
const debugClear = document.getElementById("debug-clear");
const debugConsole = document.getElementById("debug-console");

function addDebugLine(type: string, ...args: any[]) {
  if (!debugOutput) return;

  const line = document.createElement("div");
  line.className = `debug-line ${type}`;

  const timestamp = document.createElement("span");
  timestamp.className = "timestamp";
  const now = new Date();
  timestamp.textContent = `${now.getHours().toString().padStart(2, '0')}:${now.getMinutes().toString().padStart(2, '0')}:${now.getSeconds().toString().padStart(2, '0')}.${now.getMilliseconds().toString().padStart(3, '0')}`;
  line.appendChild(timestamp);

  const message = args.map(arg => {
    if (typeof arg === 'object') {
      try {
        return JSON.stringify(arg, null, 2);
      } catch {
        return String(arg);
      }
    }
    return String(arg);
  }).join(' ');

  line.appendChild(document.createTextNode(message));
  debugOutput.appendChild(line);
  debugOutput.scrollTop = debugOutput.scrollHeight;

  // Limit to last 2000 lines for more history
  while (debugOutput.children.length > 2000) {
    debugOutput.removeChild(debugOutput.firstChild!);
  }
}

// Intercept console methods
const originalConsole = {
  log: console.log,
  info: console.info,
  warn: console.warn,
  error: console.error
};

console.log = (...args) => {
  originalConsole.log(...args);
  addDebugLine('log', ...args);
};

console.info = (...args) => {
  originalConsole.info(...args);
  addDebugLine('info', ...args);
};

console.warn = (...args) => {
  originalConsole.warn(...args);
  addDebugLine('warn', ...args);
};

console.error = (...args) => {
  originalConsole.error(...args);
  addDebugLine('error', ...args);
};

// Toggle minimize/maximize
function toggleDebugConsole() {
  if (!debugConsole || !debugToggle) return;
  debugConsole.classList.toggle('minimized');
  debugToggle.textContent = debugConsole.classList.contains('minimized') ? '▲' : '_';
}

if (debugToggle) {
  debugToggle.addEventListener('click', (e) => {
    e.stopPropagation();
    toggleDebugConsole();
  });
}

// Click header to toggle (not buttons)
const debugHeader = document.getElementById('debug-header');
if (debugHeader) {
  debugHeader.addEventListener('click', (e) => {
    // Only toggle if clicking the header itself, not buttons
    if (e.target === debugHeader || (e.target as HTMLElement).tagName === 'SPAN') {
      toggleDebugConsole();
    }
  });
}

// Clear console
if (debugClear && debugOutput) {
  debugClear.addEventListener('click', (e) => {
    e.stopPropagation();
    debugOutput.innerHTML = '';
    console.info('[Debug] Console cleared');
  });
}

// Resize debug console with mouse drag
const debugResize = document.getElementById('debug-resize');
if (debugResize && debugConsole) {
  let isResizing = false;
  let startY = 0;
  let startHeight = 200;

  debugResize.addEventListener('mousedown', (e) => {
    isResizing = true;
    startY = e.clientY;
    startHeight = debugConsole.offsetHeight;
    document.body.style.cursor = 'ns-resize';
    document.body.style.userSelect = 'none';
    e.preventDefault();
  });

  document.addEventListener('mousemove', (e) => {
    if (!isResizing) return;
    const deltaY = startY - e.clientY; // Inverted because console is at bottom
    const newHeight = Math.max(100, Math.min(window.innerHeight - 100, startHeight + deltaY));
    debugConsole.style.height = `${newHeight}px`;
  });

  document.addEventListener('mouseup', () => {
    if (isResizing) {
      isResizing = false;
      document.body.style.cursor = '';
      document.body.style.userSelect = '';
    }
  });
}

// Convert title attributes to data-tooltip to prevent double tooltips
// This prevents the browser's default tooltip from showing
document.querySelectorAll('[title]').forEach((element) => {
  const title = element.getAttribute('title');
  if (title && !element.hasAttribute('aria-label')) {
    // Keep aria-label for accessibility, but convert title to data-tooltip
    element.setAttribute('data-tooltip', title);
    element.removeAttribute('title');
  }
});

// ============================================================================
// UNDO/REDO SYSTEM
// ============================================================================

function updateUndoRedoButtons() {
  undoBtn.disabled = !historyManager.canUndo();
  redoBtn.disabled = !historyManager.canRedo();
  const info = historyManager.getInfo();
  console.log(`[History] State ${info.current + 1}/${info.total} (undo: ${info.canUndo}, redo: ${info.canRedo})`);
}

undoBtn.addEventListener('click', () => {
  if (historyManager.undo(canvas)) {
    updateUndoRedoButtons();
    console.log('[Main] Undo successful');
  }
});

redoBtn.addEventListener('click', () => {
  if (historyManager.redo(canvas)) {
    updateUndoRedoButtons();
    console.log('[Main] Redo successful');
  }
});

// Keyboard shortcuts: Ctrl+Z for undo, Ctrl+Y or Ctrl+Shift+Z for redo
document.addEventListener('keydown', (e) => {
  if (e.ctrlKey || e.metaKey) {
    if (e.key === 'z' && !e.shiftKey) {
      e.preventDefault();
      undoBtn.click();
    } else if (e.key === 'y' || (e.key === 'z' && e.shiftKey)) {
      e.preventDefault();
      redoBtn.click();
    }
  }
});

// Welcome message
console.info('[PixelateR] Debug console initialized');
console.log('[PixelateR] WASM package:', '../pkg/pixelater_wasm.js');
console.log('[PixelateR] Server:', window.location.href);
console.log('[PixelateR] Debug buttons:', debugToggle ? 'found' : 'NOT FOUND', debugClear ? 'found' : 'NOT FOUND');
console.log('[PixelateR] History manager initialized (max 50 states)');
