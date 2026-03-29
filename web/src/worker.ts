// Worker: loads WASM and performs preview/transform off the main thread
// After building WASM via wasm-pack, ensure /pkg/pixelater_wasm.js is available.

import { Job, ConfigObject, ResultMessage, ErrorMessage, LogMessage } from './types';

/**
 * Logs messages from worker to main thread via postMessage
 */
function logToMain(level: 'info' | 'warn' | 'error', ...args: unknown[]): void {
  const message: LogMessage = { type: 'log', level, message: args.map(String).join(' ') };
  (self as unknown as MessagePort).postMessage(message);
}

logToMain('info', '[Worker] Worker script started');

// @ts-ignore - provided by wasm-pack output
import init, { preview as wasmPreview, transform as wasmTransform } from "../pkg/pixelater_wasm.js";

logToMain('info', '[Worker] WASM imports loaded');

let ready = false;

/**
 * Ensures WASM module is initialized
 */
async function ensureWasm(): Promise<void> {
  if (!ready) {
    logToMain('info', '[Worker] Initializing WASM module...');
    try {
      await init();
      logToMain('info', '[Worker] ✓ WASM init() completed');
      ready = true;
    } catch (e: unknown) {
      logToMain('error', '[Worker] ✗ WASM init() failed:', String(e));
      throw e;
    }
  }
}

// Track latest job to drop stale results
let latestId = 0;

// Sequence/keyframe detection state
let lastHist: Uint32Array | null = null;
let framesSinceRefit = 0;

/**
 * Safely parses a value to integer, returns null if invalid
 */
function readInt(value: unknown): number | null {
  if (value === null || value === undefined || value === '') return null;
  const n = Number(value);
  if (!Number.isFinite(n)) return null;
  return Math.floor(n);
}

interface OutputSize {
  width: number;
  height: number;
}

/**
 * Predicts output dimensions based on config and input size
 */
function predictOutputSize(cfg: unknown, inputW: number, inputH: number): OutputSize {
  let w = Math.max(1, Math.floor(inputW));
  let h = Math.max(1, Math.floor(inputH));

  const cfgObj = cfg as Record<string, unknown> | undefined;
  const cfgWidth = readInt(cfgObj?.width);
  const cfgHeight = readInt(cfgObj?.height);
  const cfgFactor = readInt(cfgObj?.factor);

  if (cfgWidth !== null && cfgWidth > 0 && cfgHeight !== null && cfgHeight > 0) {
    w = cfgWidth;
    h = cfgHeight;
  } else if (cfgFactor !== null && cfgFactor > 0) {
    w = Math.max(1, Math.floor(w / cfgFactor));
    h = Math.max(1, Math.floor(h / cfgFactor));
  }

  const sobel = Math.max(1, readInt(cfgObj?.sobel) ?? 3);
  const depth = Math.max(0, readInt(cfgObj?.depth) ?? 1);
  for (let i = 0; i < depth; i++) {
    const nextW = Math.floor(w / sobel);
    const nextH = Math.floor(h / sobel);
    if (nextW === 0 || nextH === 0) break;
    w = nextW;
    h = nextH;
  }

  const upscaleX = Math.max(1, readInt(cfgObj?.upscale_x) ?? 1);
  const upscaleY = Math.max(1, readInt(cfgObj?.upscale_y) ?? 1);
  w = Math.max(1, w * upscaleX);
  h = Math.max(1, h * upscaleY);

  return { width: w, height: h };
}

/**
 * Computes histogram of luma values from RGBA data
 */
function computeHistLuma(rgba: Uint8Array, width: number, height: number): Uint32Array {
  const hist = new Uint32Array(256);
  const total = width * height;
  for (let i = 0; i < total; i++) {
    const r = rgba[i * 4];
    const g = rgba[i * 4 + 1];
    const b = rgba[i * 4 + 2];
    // BT.709 luma coefficients
    const y = Math.min(255, Math.max(0, Math.round(0.2126 * r + 0.7152 * g + 0.0722 * b)));
    hist[y]++;
  }
  return hist;
}

/**
 * Computes normalized difference between two histograms
 */
function histDiff(a: Uint32Array, b: Uint32Array): number {
  let sum = 0;
  let tot = 0;
  for (let i = 0; i < 256; i++) {
    sum += Math.abs(a[i] - b[i]);
    tot += a[i] + b[i];
  }
  if (tot === 0) return 0;
  return sum / tot; // 0..1-ish
}

self.onmessage = async (ev: MessageEvent<Job>): Promise<void> => {
  const job = ev.data;
  latestId = Math.max(latestId, job.id);
  logToMain('info', `[Worker] ====== Job ${job.id} START ======`);
  logToMain('info', '[Worker] Type:', job.kind);
  logToMain('info', '[Worker] Dimensions:', `${job.width}x${job.height}x${job.channels}`);
  logToMain('info', '[Worker] Buffer size:', job.buffer.byteLength, 'bytes');
  if (job.kind === 'preview') {
    logToMain('info', '[Worker] Scale down:', job.scaleDown);
  }

  try {
    logToMain('info', '[Worker] Ensuring WASM loaded...');
    await ensureWasm();
    logToMain('info', '[Worker] ✓ WASM ready!');

    let curW = job.width;
    let curH = job.height;
    let input = new Uint8Array(job.buffer);
    let expectedSize = curW * curH * job.channels;
    logToMain("info", '[Worker] Expected buffer size:', expectedSize);
    logToMain("info", '[Worker] Actual buffer size:', input.length);

    if (input.length !== expectedSize) {
      const err = `Buffer size mismatch! Expected ${expectedSize}, got ${input.length}`;
      logToMain("error", '[Worker] ✗', err);
      throw new Error(err);
    }

    let cfg: ConfigObject = {};
    try {
      cfg = JSON.parse(job.config) as ConfigObject;
      logToMain("info", '[Worker] Config:', JSON.stringify(cfg));
    } catch (e: unknown) {
      logToMain("error", '[Worker] ✗ Config parse failed:', e);
      throw e;
    }
    let effectiveConfig: ConfigObject = cfg;

    // Sequence handling: if sensitivity or keyframe_interval set, compute histogram diff
    if (cfg && (typeof cfg.sensitivity === "number" || typeof cfg.keyframe_interval === "number")) {
      const hist = computeHistLuma(input, curW, curH);
      let trigger = false;
      if (lastHist) {
        const diff = histDiff(hist, lastHist);
        const sens = Math.max(0, Math.min(1, Number(cfg.sensitivity) || 0.3));
        if (diff >= sens) trigger = true;
      }
      const interval = Number(cfg.keyframe_interval) || 0;
      if (interval > 0 && framesSinceRefit >= interval) trigger = true;

      // If trigger, force refit once
      effectiveConfig = { ...cfg, refit_palette: trigger ? true : cfg.refit_palette };

      if (trigger) framesSinceRefit = 0; else framesSinceRefit++;
      lastHist = hist;
    }

    // Apply top/bottom cropping if requested
    const padTop = Math.max(0, Number(cfg.pad_top) || 0);
    const padBottom = Math.max(0, Number(cfg.pad_bottom) || 0);
    if (padTop > 0 || padBottom > 0) {
      const newH = Math.max(0, curH - padTop - padBottom);
      const rowBytes = curW * job.channels;
      const cropped = new Uint8Array(newH * rowBytes);
      for (let y = 0; y < newH; y++) {
        const srcOffset = (y + padTop) * rowBytes;
        const dstOffset = y * rowBytes;
        cropped.set(input.subarray(srcOffset, srcOffset + rowBytes), dstOffset);
      }
      input = cropped;
      curH = newH;
      expectedSize = curW * curH * job.channels;
      logToMain('info', '[Worker] Cropped to', `${curW}x${curH}`);
    }

    let out: Uint8Array;
    const startTime = performance.now();

    if (job.kind === "preview") {
      const sd = job.scaleDown && job.scaleDown > 0 ? job.scaleDown : 2;
      const targetW = Math.floor(curW / sd);
      const targetH = Math.floor(curH / sd);
      logToMain("info", '[Worker] Calling wasmPreview');
      logToMain("info", '[Worker]   → Input:', `${curW}x${curH}`, `(${input.length} bytes)`);
      logToMain("info", '[Worker]   → Scale:', `1/${sd}`, `→ ${targetW}x${targetH}`);
      logToMain("info", '[Worker]   → Config:', JSON.stringify(effectiveConfig));

      out = await wasmPreview(input, curW, curH, job.channels, sd, JSON.stringify(effectiveConfig));

      const elapsed = (performance.now() - startTime).toFixed(1);
      logToMain("info", '[Worker] ✓ Preview complete:', `${out.length} bytes in ${elapsed}ms`);
    } else {
      logToMain("info", '[Worker] Calling wasmTransform');
      logToMain("info", '[Worker]   → Input:', `${curW}x${curH}`, `(${input.length} bytes)`);
      logToMain("info", '[Worker]   → Config:', JSON.stringify(effectiveConfig));

      out = await wasmTransform(input, curW, curH, job.channels, JSON.stringify(effectiveConfig));

      const elapsed = (performance.now() - startTime).toFixed(1);
      logToMain("info", '[Worker] ✓ Transform complete:', `${out.length} bytes in ${elapsed}ms`);
    }

    // If result corresponds to latest job id, post back, else drop
    if (job.id === latestId) {
      // Determine output dimensions based on pipeline config
      let baseW = curW;
      let baseH = curH;
      if (job.kind === 'preview') {
        const sd = job.scaleDown && job.scaleDown > 0 ? job.scaleDown : 2;
        baseW = Math.max(1, Math.floor(baseW / sd));
        baseH = Math.max(1, Math.floor(baseH / sd));
      }

      const predicted = predictOutputSize(effectiveConfig, baseW, baseH);
      const outWidth = predicted.width;
      const outHeight = predicted.height;

      // Validate output buffer size (allow some tolerance for rounding)
      const expectedBytes = outWidth * outHeight * 4;
      const sizeDiff = Math.abs(out.length - expectedBytes);
      if (sizeDiff > out.length * 0.1) {
        // Only warn if difference is > 10%
        logToMain(
          'warn',
          `[Worker] Output byte count (${out.length}) differs from expected ${expectedBytes} – actual: ${outWidth}x${outHeight}x4`
        );
      }

      logToMain("info", `[Worker] ====== Job ${job.id} SUCCESS ======`);
      logToMain("info", `[Worker] Output dimensions: ${outWidth}x${outHeight} (${out.length} bytes)`);
      logToMain("info", '[Worker] Posting result to main thread');

      // Transfer buffer back to main thread
      const outBuf = out.buffer.slice(0) as ArrayBuffer; // slice to own buffer
      const resultMessage: ResultMessage = { id: job.id, width: outWidth, height: outHeight, buffer: outBuf };
      (self as unknown as MessagePort).postMessage(resultMessage, [outBuf]);
    } else {
      logToMain("warn", `[Worker] ====== Job ${job.id} STALE ======`);
      logToMain("warn", '[Worker] Dropping result (latest is', latestId, ')');
    }
  } catch (e: unknown) {
    const job = ev.data;
    logToMain("error", `[Worker] ====== Job ${job.id} FAILED ======`);
    const err = e as Error;
    logToMain("error", '[Worker] Error type:', err.constructor?.name ?? 'Unknown');
    logToMain("error", '[Worker] Error message:', String(e));
    logToMain("error", '[Worker] Full error:', e);
    logToMain("error", '[Worker] Requested:', {
      type: job.kind,
      dimensions: `${job.width}x${job.height}x${job.channels}`,
      bufferSize: job.buffer.byteLength,
      config: job.config
    });
    const errorMessage: ErrorMessage = { id: job.id, error: String(e) };
    (self as unknown as MessagePort).postMessage(errorMessage);
  }
};
