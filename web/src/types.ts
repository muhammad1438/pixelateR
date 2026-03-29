/**
 * Type definitions shared between main thread and worker
 */

/**
 * Job message sent from main thread to worker
 */
export interface Job {
  id: number;
  kind: "preview" | "transform";
  width: number;
  height: number;
  channels: number;
  scaleDown?: number;
  config: string; // JSON string
  buffer: ArrayBuffer;
}

/**
 * Log message from worker to main thread
 */
export interface LogMessage {
  type: 'log';
  level: 'info' | 'warn' | 'error';
  message: string;
}

/**
 * Result message from worker to main thread
 */
export interface ResultMessage {
  id: number;
  width: number;
  height: number;
  buffer: ArrayBuffer;
  error?: never;
}

/**
 * Error message from worker to main thread
 */
export interface ErrorMessage {
  id: number;
  error: string;
  width?: never;
  height?: never;
  buffer?: never;
}

/**
 * Union type for all worker messages
 */
export type WorkerMessage = LogMessage | ResultMessage | ErrorMessage;

/**
 * Configuration object parsed from JSON
 */
export interface ConfigObject {
  width?: number;
  height?: number;
  factor?: number;
  depth?: number;
  sobel?: number;
  alpha?: number;
  svd?: boolean;
  clahe_strength?: number;
  hsv_sat_mul?: number;
  hsv_val_mul?: number;
  palette_mode?: string;
  palette_value?: string;
  dither?: string;
  dither_strength?: number;
  edge_overlay?: boolean;
  edge_intensity?: number;
  edge_color?: string;
  edge_threshold?: number;
  brightness?: number;
  contrast?: number;
  refit_palette?: boolean;
  keyframe_interval?: number;
  sensitivity?: number;
  pad_top?: number;
  pad_bottom?: number;
  upscale_x?: number;
  upscale_y?: number;
  quiet?: boolean;
}
