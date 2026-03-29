export type FrameCallback = (dt: number, elapsed: number) => void;

/**
 * Manages a requestAnimationFrame loop with delta-time tracking.
 */
export class AnimationLoop {
  private running = false;
  private rafId: number | null = null;
  private lastTime = 0;
  private elapsed = 0;
  private callbacks: FrameCallback[] = [];

  add(cb: FrameCallback): void {
    this.callbacks.push(cb);
  }

  start(): void {
    if (this.running) return;
    this.running = true;
    this.lastTime = performance.now();
    this.tick();
  }

  stop(): void {
    this.running = false;
    if (this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
  }

  private tick = (): void => {
    if (!this.running) return;

    const now = performance.now();
    const dt = Math.min((now - this.lastTime) / 1000, 0.1); // cap at 100ms
    this.lastTime = now;
    this.elapsed += dt;

    for (const cb of this.callbacks) {
      cb(dt, this.elapsed);
    }

    this.rafId = requestAnimationFrame(this.tick);
  };
}
