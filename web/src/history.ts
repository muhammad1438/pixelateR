// History manager for undo/redo functionality
// Uses delta compression to reduce memory usage

export interface HistoryState {
  imageData: ImageData;
  timestamp: number;
  description?: string;
}

/**
 * Delta-compressed history state
 * Stores only changed regions between consecutive states
 */
export interface DeltaState {
  /** Full image data if keyframe, otherwise null */
  fullImageData: ImageData | null;
  /** Changed rectangles from previous state */
  dirtyRects: Array<{ x: number; y: number; width: number; height: number; data: ImageData }>;
  /** Reference to previous state index (-1 if keyframe) */
  prevIndex: number;
  timestamp: number;
  description?: string;
  /** True if this is a keyframe (full image) */
  isKeyframe: boolean;
}

export class HistoryManager {
  private states: DeltaState[] = [];
  private currentIndex: number = -1;
  private maxStates: number = 50;
  /** Maximum memory usage in MB (soft limit) */
  private maxMemoryMB: number = 100;
  /** Keyframe interval - force full image every N states */
  private keyframeInterval: number = 10;
  /** Estimated current memory usage in bytes */
  private estimatedMemoryBytes: number = 0;

  constructor(maxStates: number = 50) {
    this.maxStates = maxStates;
  }

  /**
   * Estimate memory usage of an ImageData in bytes
   */
  private estimateImageDataBytes(imageData: ImageData): number {
    return imageData.data.length + 20; // RGBA data + object overhead
  }

  /**
   * Calculate total estimated memory usage
   */
  private updateMemoryEstimate(): void {
    let total = 0;
    for (const state of this.states) {
      if (state.fullImageData) {
        total += this.estimateImageDataBytes(state.fullImageData);
      }
      for (const rect of state.dirtyRects) {
        total += this.estimateImageDataBytes(rect.data);
      }
    }
    this.estimatedMemoryBytes = total;
  }

  /**
   * Find dirty rectangles between two ImageData objects
   */
  private findDirtyRects(oldData: ImageData, newData: ImageData, maxRects: number = 10): Array<{ x: number; y: number; width: number; height: number; data: ImageData }> {
    const width = oldData.width;
    const height = oldData.height;

    if (width !== newData.width || height !== newData.height) {
      // Canvas resized - return full image as single dirty rect
      return [{ x: 0, y: 0, width, height, data: new ImageData(new Uint8ClampedArray(newData.data), width, height) }];
    }

    const oldPixels = oldData.data;
    const newPixels = newData.data;
    const dirtyRects: Array<{ x: number; y: number; width: number; height: number; data: ImageData }> = [];

    // Find bounds of changed pixels
    let minX = width, minY = height, maxX = 0, maxY = 0;
    let changed = false;

    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        const idx = (y * width + x) * 4;
        if (oldPixels[idx] !== newPixels[idx] ||
            oldPixels[idx + 1] !== newPixels[idx + 1] ||
            oldPixels[idx + 2] !== newPixels[idx + 2] ||
            oldPixels[idx + 3] !== newPixels[idx + 3]) {
          changed = true;
          minX = Math.min(minX, x);
          maxX = Math.max(maxX, x);
          minY = Math.min(minY, y);
          maxY = Math.max(maxY, y);
        }
      }
    }

    if (!changed) {
      return [];
    }

    // Expand rect slightly for safety margin
    const padding = 0;
    minX = Math.max(0, minX - padding);
    minY = Math.max(0, minY - padding);
    maxX = Math.min(width - 1, maxX + padding);
    maxY = Math.min(height - 1, maxY + padding);

    const rectWidth = maxX - minX + 1;
    const rectHeight = maxY - minY + 1;

    // Extract the dirty rectangle data
    const ctx = document.createElement('canvas').getContext('2d')!;
    const tempCanvas = ctx.canvas;
    tempCanvas.width = width;
    tempCanvas.height = height;
    ctx.putImageData(newData, 0, 0);
    const rectData = ctx.getImageData(minX, minY, rectWidth, rectHeight);

    dirtyRects.push({
      x: minX,
      y: minY,
      width: rectWidth,
      height: rectHeight,
      data: rectData
    });

    return dirtyRects.slice(0, maxRects);
  }

  /**
   * Apply dirty rects to reconstruct full image
   */
  private applyDeltas(baseImage: ImageData, dirtyRects: Array<{ x: number; y: number; width: number; height: number; data: ImageData }>): ImageData {
    const result = new ImageData(
      new Uint8ClampedArray(baseImage.data),
      baseImage.width,
      baseImage.height
    );

    const ctx = document.createElement('canvas').getContext('2d')!;
    const tempCanvas = ctx.canvas;
    tempCanvas.width = baseImage.width;
    tempCanvas.height = baseImage.height;
    ctx.putImageData(result, 0, 0);

    for (const rect of dirtyRects) {
      ctx.putImageData(rect.data, rect.x, rect.y);
    }

    return ctx.getImageData(0, 0, baseImage.width, baseImage.height);
  }

  /**
   * Save current canvas state to history with delta compression
   */
  pushState(canvas: HTMLCanvasElement, description?: string): void {
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    // Get current canvas data
    const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height);

    // Remove any states after current index (when user undid and then made a new change)
    if (this.currentIndex < this.states.length - 1) {
      this.states = this.states.slice(0, this.currentIndex + 1);
    }

    // Determine if this should be a keyframe
    const isKeyframe = this.states.length === 0 ||
                       (this.states.length % this.keyframeInterval === 0) ||
                       this.estimatedMemoryBytes > this.maxMemoryMB * 1024 * 1024;

    let newState: DeltaState;

    if (isKeyframe) {
      // Store full image
      newState = {
        fullImageData: imageData,
        dirtyRects: [],
        prevIndex: -1,
        timestamp: Date.now(),
        description,
        isKeyframe: true
      };
    } else {
      // Store only differences from previous state
      const prevState = this.states[this.currentIndex];
      let baseImage: ImageData;

      // Reconstruct previous state if needed
      if (prevState.isKeyframe) {
        baseImage = prevState.fullImageData!;
      } else {
        // Need to reconstruct by applying deltas from keyframe
        baseImage = this.reconstructState(this.currentIndex);
      }

      const dirtyRects = this.findDirtyRects(baseImage, imageData);

      // If delta is larger than keyframe, store as keyframe instead
      const deltaBytes = dirtyRects.reduce((sum, rect) => sum + rect.data.data.length, 0);
      const fullBytes = imageData.data.length;

      if (deltaBytes >= fullBytes * 0.9 || dirtyRects.length === 0) {
        // Delta compression not beneficial, store as keyframe
        newState = {
          fullImageData: imageData,
          dirtyRects: [],
          prevIndex: -1,
          timestamp: Date.now(),
          description,
          isKeyframe: true
        };
      } else {
        newState = {
          fullImageData: null,
          dirtyRects,
          prevIndex: this.currentIndex,
          timestamp: Date.now(),
          description,
          isKeyframe: false
        };
      }
    }

    // Add new state
    this.states.push(newState);

    // Remove oldest states if we exceed max or memory limit
    while (this.states.length > this.maxStates ||
           this.estimatedMemoryBytes > this.maxMemoryMB * 1024 * 1024) {
      this.states.shift();
      if (this.currentIndex >= 0) {
        this.currentIndex--;
      } else {
        break;
      }
    }

    this.currentIndex++;
    this.updateMemoryEstimate();

    const deltaBytes = newState.dirtyRects.reduce((sum, rect) => sum + rect.data.data.length, 0);
    const fullBytes = canvas.width * canvas.height * 4;
    const compressionRatio = isKeyframe ? '100%' :
      fullBytes > 0 ? Math.round((1 - deltaBytes / fullBytes) * 100) + '%' : 'N/A';
    console.log(`[History] Pushed state #${this.currentIndex} (${this.states.length} total, ${this.estimatedMemoryBytes / 1024 / 1024}MB): ${description || 'unnamed'} [${isKeyframe ? 'keyframe' : `${compressionRatio}% saved`}]`);
  }

  /**
   * Reconstruct full image state from a delta-compressed state
   */
  private reconstructState(index: number): ImageData {
    const state = this.states[index];

    if (state.isKeyframe) {
      return state.fullImageData!;
    }

    // Find the keyframe to start from
    let keyframeIndex = index;
    while (keyframeIndex > 0 && !this.states[keyframeIndex].isKeyframe) {
      keyframeIndex--;
    }

    const keyframe = this.states[keyframeIndex];
    if (!keyframe.isKeyframe || !keyframe.fullImageData) {
      // Fallback: search backwards for a keyframe
      for (let i = keyframeIndex - 1; i >= 0; i--) {
        if (this.states[i].isKeyframe && this.states[i].fullImageData) {
          keyframeIndex = i;
          break;
        }
      }
    }

    let result = this.states[keyframeIndex].fullImageData!;

    // Apply all deltas from keyframe to target
    for (let i = keyframeIndex + 1; i <= index; i++) {
      result = this.applyDeltas(result, this.states[i].dirtyRects);
    }

    return result;
  }

  /**
   * Undo to previous state
   */
  undo(canvas: HTMLCanvasElement): boolean {
    if (!this.canUndo()) {
      console.log('[History] Cannot undo - at oldest state');
      return false;
    }

    this.currentIndex--;
    const state = this.states[this.currentIndex];
    this.restoreState(canvas, state);
    console.log(`[History] Undo to state #${this.currentIndex}: ${state.description || 'unnamed'}`);
    return true;
  }

  /**
   * Redo to next state
   */
  redo(canvas: HTMLCanvasElement): boolean {
    if (!this.canRedo()) {
      console.log('[History] Cannot redo - at newest state');
      return false;
    }

    this.currentIndex++;
    const state = this.states[this.currentIndex];
    this.restoreState(canvas, state);
    console.log(`[History] Redo to state #${this.currentIndex}: ${state.description || 'unnamed'}`);
    return true;
  }

  /**
   * Check if undo is available
   */
  canUndo(): boolean {
    return this.currentIndex > 0;
  }

  /**
   * Check if redo is available
   */
  canRedo(): boolean {
    return this.currentIndex < this.states.length - 1;
  }

  /**
   * Restore a state to the canvas (handles both keyframes and delta states)
   */
  private restoreState(canvas: HTMLCanvasElement, state: DeltaState): void {
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    let imageData: ImageData;

    if (state.isKeyframe && state.fullImageData) {
      // Direct restore from keyframe
      imageData = state.fullImageData;
    } else {
      // Reconstruct from deltas
      imageData = this.reconstructState(this.currentIndex);
    }

    // Resize canvas if needed
    if (canvas.width !== imageData.width || canvas.height !== imageData.height) {
      canvas.width = imageData.width;
      canvas.height = imageData.height;
    }

    ctx.putImageData(imageData, 0, 0);
  }

  /**
   * Clear all history
   */
  clear(): void {
    this.states = [];
    this.currentIndex = -1;
    this.estimatedMemoryBytes = 0;
    console.log('[History] Cleared all history');
  }

  /**
   * Get current state info
   */
  getInfo(): { current: number; total: number; canUndo: boolean; canRedo: boolean; memoryMB: number } {
    return {
      current: this.currentIndex,
      total: this.states.length,
      canUndo: this.canUndo(),
      canRedo: this.canRedo(),
      memoryMB: this.estimatedMemoryBytes / 1024 / 1024
    };
  }

  /**
   * Get state descriptions for UI display
   */
  getStateList(): Array<{ index: number; description: string; timestamp: number; isKeyframe: boolean }> {
    return this.states.map((state, index) => ({
      index,
      description: state.description || `State ${index}`,
      timestamp: state.timestamp,
      isKeyframe: state.isKeyframe
    }));
  }

  /**
   * Set memory limit (in MB)
   */
  setMemoryLimit(limitMB: number): void {
    this.maxMemoryMB = limitMB;
    console.log(`[History] Memory limit set to ${limitMB}MB`);
  }

  /**
   * Set keyframe interval
   */
  setKeyframeInterval(interval: number): void {
    this.keyframeInterval = interval;
    console.log(`[History] Keyframe interval set to ${interval}`);
  }
}
