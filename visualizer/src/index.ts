import {
  createScene,
  disposeScene,
  SceneContext,
  setCameraPreset,
  setOverlay,
  setRenderVisuals,
  setTrajectoryBuffer,
  clearTrajectory,
} from "./scene/create-scene";
import type {
  OverlayPayload,
  RenderStatus,
  RenderVisualsPayload,
  TrajectoryBounds,
} from "./types";

let ctx: SceneContext | null = null;

/**
 * Initialize the visualizer on the given canvas element.
 */
function init(canvasId: string): void {
  if (ctx) {
    console.warn("[polymatheia] already initialized, disposing first");
    dispose();
  }

  const canvas = document.getElementById(canvasId) as HTMLCanvasElement | null;
  if (!canvas) {
    console.error(`[polymatheia] canvas #${canvasId} not found`);
    return;
  }

  ctx = createScene(canvas);
  ctx.loop.start();
  console.log("[polymatheia] visualizer initialized");
}

function setStatus(status: RenderStatus): void {
  if (!ctx) {
    console.warn("[polymatheia] setStatus before init, ignoring");
    return;
  }
  ctx.status = status;
}

function updateCameraPreset(preset: string, animate: boolean): void {
  if (!ctx) {
    console.warn("[polymatheia] setCameraPreset before init, ignoring");
    return;
  }
  setCameraPreset(ctx, preset, animate);
}

function updateOverlayState(overlay: OverlayPayload | null): void {
  if (!ctx) {
    console.warn("[polymatheia] setOverlay before init, ignoring");
    return;
  }
  setOverlay(ctx, overlay);
}

function updateRenderVisualsState(renderVisuals: RenderVisualsPayload | null): void {
  if (!ctx) {
    console.warn("[polymatheia] setRenderVisuals before init, ignoring");
    return;
  }
  setRenderVisuals(ctx, renderVisuals);
}

function updateTrajectoryBuffer(
  buffer: Float32Array | ArrayLike<number>,
  lifetimes: Float32Array | ArrayLike<number>,
  pointCount: number,
  bounds: TrajectoryBounds | null
): void {
  if (!ctx) {
    console.warn("[polymatheia] setTrajectoryBuffer before init, ignoring");
    return;
  }
  setTrajectoryBuffer(ctx, buffer, lifetimes, pointCount, bounds);
}

function clearTrajectoryBuffer(): void {
  if (!ctx) {
    return;
  }
  clearTrajectory(ctx);
}

/**
 * Capture the current frame as a PNG data URL.
 */
function captureFrame(): string | null {
  if (!ctx) return null;
  return ctx.canvas.toDataURL("image/png");
}

/**
 * Clean up all WebGL resources.
 */
function dispose(): void {
  if (!ctx) return;
  disposeScene(ctx);
  ctx = null;
  console.log("[polymatheia] visualizer disposed");
}

// Self-register on window for wasm_bindgen access
(window as unknown as Record<string, unknown>).__polymatheia = {
  init,
  setStatus,
  setCameraPreset: updateCameraPreset,
  setOverlay: updateOverlayState,
  setRenderVisuals: updateRenderVisualsState,
  setTrajectoryBuffer: updateTrajectoryBuffer,
  clearTrajectory: clearTrajectoryBuffer,
  dispose,
  captureFrame,
};

console.log("[polymatheia] visualizer module loaded");
