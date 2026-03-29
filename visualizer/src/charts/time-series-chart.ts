// ── Catppuccin Mocha trace palette ──────────────────────────────────────
const TRACE_COLORS = [
  "#a6e3a1", // green  (x)
  "#f9e2af", // yellow (y)
  "#74c7ec", // sapphire (z)
  "#fab387", // peach  (w)
];

const BG_COLOR = "#11111b";
const GRID_COLOR = "rgba(69, 71, 90, 0.10)";
const GRID_COLOR_MID = "rgba(69, 71, 90, 0.18)";
const TEXT_COLOR = "#7f849c";
const TEXT_FAINT = "#6c7086";
const FONT = "'Martian Mono', 'Consolas', monospace";

// ── Helpers ─────────────────────────────────────────────────────────────

/** Parse "#rrggbb" to [r, g, b] in 0-255 */
function hexRgb(hex: string): [number, number, number] {
  const n = parseInt(hex.slice(1), 16);
  return [(n >> 16) & 0xff, (n >> 8) & 0xff, n & 0xff];
}

function rgba(hex: string, a: number): string {
  const [r, g, b] = hexRgb(hex);
  return `rgba(${r},${g},${b},${a})`;
}

// ── Data types ──────────────────────────────────────────────────────────

export interface ChartData {
  /** Interleaved: [t0, s0_0, s0_1, ..., t1, s1_0, s1_1, ...] */
  buffer: Float32Array;
  traceCount: number;
  pointCount: number;
  timeRange: [number, number];
}

// ── Chart ───────────────────────────────────────────────────────────────

export class TimeSeriesChart {
  private ctx: CanvasRenderingContext2D;
  private canvas: HTMLCanvasElement;
  private ro: ResizeObserver;
  private rafId = 0;
  private data: ChartData | null = null;
  private names: string[] = [];
  private dirty = true;
  private disposed = false;

  // layout (CSS pixels)
  private margin = { top: 20, right: 8, bottom: 6, left: 6 };

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    const ctx = canvas.getContext("2d", { alpha: false });
    if (!ctx) throw new Error("Canvas 2D context unavailable");
    this.ctx = ctx;

    this.ro = new ResizeObserver(() => {
      this.dirty = true;
    });
    this.ro.observe(canvas.parentElement ?? canvas);

    this.tick();
  }

  setData(data: ChartData): void {
    this.data = data;
    this.dirty = true;
  }

  setTraceNames(names: string[]): void {
    this.names = names;
    this.dirty = true;
  }

  clear(): void {
    this.data = null;
    this.dirty = true;
  }

  dispose(): void {
    this.disposed = true;
    cancelAnimationFrame(this.rafId);
    this.ro.disconnect();
  }

  // ── Render loop ─────────────────────────────────────────────────────

  private tick = (): void => {
    if (this.disposed) return;
    if (this.dirty) {
      this.resize();
      this.render();
      this.dirty = false;
    }
    this.rafId = requestAnimationFrame(this.tick);
  };

  private resize(): void {
    const parent = this.canvas.parentElement;
    if (!parent) return;
    const dpr = Math.min(window.devicePixelRatio, 2);
    const w = Math.floor(parent.clientWidth * dpr);
    const h = Math.floor(parent.clientHeight * dpr);
    if (this.canvas.width !== w || this.canvas.height !== h) {
      this.canvas.width = w;
      this.canvas.height = h;
    }
  }

  // ── Drawing ─────────────────────────────────────────────────────────

  private render(): void {
    const { ctx, canvas } = this;
    const dpr = Math.min(window.devicePixelRatio, 2);
    const w = canvas.width / dpr;
    const h = canvas.height / dpr;

    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    // Background with subtle bottom gradient
    ctx.fillStyle = BG_COLOR;
    ctx.fillRect(0, 0, w, h);

    const grad = ctx.createLinearGradient(0, h * 0.5, 0, h);
    grad.addColorStop(0, "rgba(0,0,0,0)");
    grad.addColorStop(1, "rgba(0,0,0,0.2)");
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, w, h);

    this.drawGrid(w, h);

    if (this.data && this.data.pointCount >= 2) {
      this.drawTraces(w, h);
    }

    this.drawLegend(w, h);
  }

  private drawGrid(w: number, h: number): void {
    const { ctx, margin } = this;
    const plotW = w - margin.left - margin.right;
    const plotH = h - margin.top - margin.bottom;

    ctx.lineWidth = 0.5;

    // Vertical grid lines (10 divisions)
    for (let i = 0; i <= 10; i++) {
      const x = Math.round(margin.left + (i / 10) * plotW) + 0.5;
      ctx.strokeStyle = (i === 5) ? GRID_COLOR_MID : GRID_COLOR;
      ctx.beginPath();
      ctx.moveTo(x, margin.top);
      ctx.lineTo(x, margin.top + plotH);
      ctx.stroke();
    }

    // Horizontal grid lines (4 divisions)
    for (let i = 0; i <= 4; i++) {
      const y = Math.round(margin.top + (i / 4) * plotH) + 0.5;
      ctx.strokeStyle = (i === 2) ? GRID_COLOR_MID : GRID_COLOR;
      ctx.beginPath();
      ctx.moveTo(margin.left, y);
      ctx.lineTo(margin.left + plotW, y);
      ctx.stroke();
    }
  }

  /** Build a path for one trace, return it for reuse (glow + crisp pass). */
  private buildTracePath(
    d: number,
    plotW: number,
    plotH: number,
    mins: Float32Array,
    maxs: Float32Array,
  ): Path2D | null {
    const { margin, data } = this;
    if (!data) return null;

    const stride = 1 + data.traceCount;
    const count = data.pointCount;
    const span = maxs[d] - mins[d];
    const safeSpan = Math.abs(span) < 1e-12 ? 1 : span;

    const path = new Path2D();
    let started = false;

    for (let i = 0; i < count; i++) {
      const v = data.buffer[i * stride + 1 + d];
      if (!isFinite(v)) {
        started = false;
        continue;
      }
      const x = margin.left + (i / (count - 1)) * plotW;
      const y = margin.top + plotH - ((v - mins[d]) / safeSpan) * plotH;

      if (!started) {
        path.moveTo(x, y);
        started = true;
      } else {
        path.lineTo(x, y);
      }
    }

    return started ? path : null;
  }

  private drawTraces(w: number, h: number): void {
    const { ctx, margin, data } = this;
    if (!data) return;

    const plotW = w - margin.left - margin.right;
    const plotH = h - margin.top - margin.bottom;
    const stride = 1 + data.traceCount;
    const count = data.pointCount;

    // Compute per-trace min/max for normalization
    const mins = new Float32Array(data.traceCount).fill(Infinity);
    const maxs = new Float32Array(data.traceCount).fill(-Infinity);

    for (let i = 0; i < count; i++) {
      const base = i * stride + 1;
      for (let d = 0; d < data.traceCount; d++) {
        const v = data.buffer[base + d];
        if (!isFinite(v)) continue;
        if (v < mins[d]) mins[d] = v;
        if (v > maxs[d]) maxs[d] = v;
      }
    }

    // Add 5% padding to vertical range so traces don't touch edges
    for (let d = 0; d < data.traceCount; d++) {
      const pad = (maxs[d] - mins[d]) * 0.05;
      mins[d] -= pad;
      maxs[d] += pad;
    }

    const displayCount = Math.min(data.traceCount, 4);

    // Pass 1: Soft glow (wide, translucent)
    ctx.lineJoin = "round";
    ctx.lineCap = "round";
    for (let d = 0; d < displayCount; d++) {
      const path = this.buildTracePath(d, plotW, plotH, mins, maxs);
      if (!path) continue;
      const color = TRACE_COLORS[d] ?? TRACE_COLORS[0];

      ctx.strokeStyle = rgba(color, 0.12);
      ctx.lineWidth = 5;
      ctx.stroke(path);
    }

    // Pass 2: Crisp trace
    for (let d = 0; d < displayCount; d++) {
      const path = this.buildTracePath(d, plotW, plotH, mins, maxs);
      if (!path) continue;
      const color = TRACE_COLORS[d] ?? TRACE_COLORS[0];

      ctx.strokeStyle = rgba(color, 0.85);
      ctx.lineWidth = 1.4;
      ctx.stroke(path);
    }
  }

  private drawLegend(w: number, _h: number): void {
    const { ctx, data, names } = this;
    if (!data || data.traceCount === 0) return;

    const displayCount = Math.min(data.traceCount, 4);
    const fontSize = 8;
    ctx.font = `500 ${fontSize}px ${FONT}`;
    ctx.textBaseline = "middle";

    // Measure total width
    const dashW = 10;
    const dashGap = 4;
    const itemGap = 12;
    let totalW = 0;
    for (let d = 0; d < displayCount; d++) {
      const label = (names[d] ?? `s${d}`).toUpperCase();
      totalW += dashW + dashGap + ctx.measureText(label).width;
      if (d < displayCount - 1) totalW += itemGap;
    }

    // Position: top-right with some padding
    let x = w - this.margin.right - totalW - 2;
    const y = this.margin.top / 2;

    for (let d = 0; d < displayCount; d++) {
      const color = TRACE_COLORS[d] ?? TRACE_COLORS[0];
      const label = (names[d] ?? `s${d}`).toUpperCase();

      // Colored dash
      ctx.strokeStyle = rgba(color, 0.9);
      ctx.lineWidth = 2;
      ctx.lineCap = "round";
      ctx.beginPath();
      ctx.moveTo(x, y);
      ctx.lineTo(x + dashW, y);
      ctx.stroke();
      x += dashW + dashGap;

      // Label text
      ctx.fillStyle = TEXT_FAINT;
      ctx.fillText(label, x, y + 0.5);
      x += ctx.measureText(label).width + itemGap;
    }
  }
}
