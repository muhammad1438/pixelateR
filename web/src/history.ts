// History manager for undo/redo functionality
// Stores canvas states as ImageData snapshots

export interface HistoryState {
  imageData: ImageData;
  timestamp: number;
  description?: string;
}

export class HistoryManager {
  private states: HistoryState[] = [];
  private currentIndex: number = -1;
  private maxStates: number = 50; // Limit to prevent memory issues

  constructor(maxStates: number = 50) {
    this.maxStates = maxStates;
  }

  /**
   * Save current canvas state to history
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

    // Add new state
    this.states.push({
      imageData,
      timestamp: Date.now(),
      description
    });

    // Remove oldest states if we exceed max
    if (this.states.length > this.maxStates) {
      this.states.shift();
    } else {
      this.currentIndex++;
    }

    console.log(`[History] Pushed state #${this.currentIndex} (${this.states.length} total): ${description || 'unnamed'}`);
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
   * Restore a state to the canvas
   */
  private restoreState(canvas: HTMLCanvasElement, state: HistoryState): void {
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    // Resize canvas if needed
    if (canvas.width !== state.imageData.width || canvas.height !== state.imageData.height) {
      canvas.width = state.imageData.width;
      canvas.height = state.imageData.height;
    }

    ctx.putImageData(state.imageData, 0, 0);
  }

  /**
   * Clear all history
   */
  clear(): void {
    this.states = [];
    this.currentIndex = -1;
    console.log('[History] Cleared all states');
  }

  /**
   * Get current state info
   */
  getInfo(): { current: number; total: number; canUndo: boolean; canRedo: boolean } {
    return {
      current: this.currentIndex,
      total: this.states.length,
      canUndo: this.canUndo(),
      canRedo: this.canRedo()
    };
  }

  /**
   * Get state descriptions for UI display
   */
  getStateList(): Array<{ index: number; description: string; timestamp: number }> {
    return this.states.map((state, index) => ({
      index,
      description: state.description || `State ${index}`,
      timestamp: state.timestamp
    }));
  }
}
