import { createBuffer, createProgram, createVertexArray, getUniformLocation } from "../core/gl";
import { OrbitCamera } from "../core/orbit-camera";
import { hexToRgba, type Vec3 } from "../core/math";
import { AnimationLoop } from "../util/animation-loop";
import type { OverlayPayload, TrajectoryBounds } from "../types";

export interface SceneContext {
  gl: WebGL2RenderingContext;
  canvas: HTMLCanvasElement;
  resizeObserver: ResizeObserver;
  loop: AnimationLoop;
  camera: OrbitCamera;
  gridPass: GridPass;
  overlayPass: OverlayPass;
  trajectoryPass: TrajectoryPass;
  currentPreset: ScenePreset;
  currentBounds: TrajectoryBounds | null;
  status: string;
}

interface ScenePreset {
  position: Vec3;
  target: Vec3;
  color: number;
}

const CTP_CRUST = 0x11111b;
const CTP_SURFACE0 = 0x313244;
const CTP_GREEN = 0xa6e3a1;
const CTP_BLUE = 0x89b4fa;
const CTP_MAUVE = 0xcba6f7;
const CTP_PEACH = 0xfab387;
const CTP_PINK = 0xf5c2e7;
const CTP_TEAL = 0x94e2d5;
const CTP_YELLOW = 0xf9e2af;

const PRESETS: Record<string, ScenePreset> = {
  lorenz: { position: [40, 30, 50], target: [0, 0, 0], color: CTP_GREEN },
  rossler: { position: [32, 18, 42], target: [0, 0, 0], color: CTP_YELLOW },
  chen: { position: [38, 24, 48], target: [0, 0, 0], color: CTP_TEAL },
  "double-pendulum": { position: [24, 32, 64], target: [0, 4, 0], color: CTP_MAUVE },
  duffing: { position: [30, 22, 46], target: [0, 0, 0], color: CTP_BLUE },
  "lotka-volterra": { position: [28, 26, 44], target: [0, 0, 0], color: CTP_PEACH },
  "fitzhugh-nagumo": { position: [34, 24, 52], target: [0, 0, 0], color: CTP_PINK },
};

const COLORMAPS: Record<string, number> = {
  viridis: CTP_GREEN,
  magma: CTP_PINK,
  turbo: CTP_YELLOW,
  plasma: CTP_MAUVE,
};

const LINE_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_position;
uniform mat4 u_view_projection;
void main() {
  gl_Position = u_view_projection * vec4(a_position, 1.0);
}`;

const LINE_FRAGMENT_SHADER = `#version 300 es
precision highp float;
uniform vec4 u_color;
out vec4 out_color;
void main() {
  out_color = u_color;
}`;

const OVERLAY_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_position;
layout(location = 1) in vec2 a_uv;
uniform mat4 u_view_projection;
out vec2 v_uv;
void main() {
  v_uv = a_uv;
  gl_Position = u_view_projection * vec4(a_position, 1.0);
}`;

const OVERLAY_FRAGMENT_SHADER = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform vec4 u_color;
uniform float u_density;
out vec4 out_color;
void main() {
  float gx = smoothstep(0.94, 1.0, abs(sin(v_uv.x * u_density * 3.14159265)));
  float gy = smoothstep(0.94, 1.0, abs(sin(v_uv.y * u_density * 3.14159265)));
  float grid = max(gx, gy);
  float alpha = u_color.a * (0.18 + 0.82 * grid);
  vec3 color = mix(u_color.rgb * 0.45, u_color.rgb, grid);
  out_color = vec4(color, alpha);
}`;

export function createScene(canvas: HTMLCanvasElement): SceneContext {
  const gl = canvas.getContext("webgl2", {
    alpha: true,
    antialias: true,
    powerPreference: "high-performance",
  });

  if (!gl) {
    throw new Error("WebGL2 is not available in this browser");
  }

  gl.enable(gl.DEPTH_TEST);
  gl.enable(gl.BLEND);
  gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);

  const camera = new OrbitCamera(canvas);
  const gridPass = new GridPass(gl, 100, 40, -20);
  const overlayPass = new OverlayPass(gl);
  const trajectoryPass = new TrajectoryPass(gl);
  const loop = new AnimationLoop();
  const initialPreset = PRESETS.lorenz;

  camera.setLookAt(initialPreset.position, initialPreset.target, false);
  trajectoryPass.setColor(initialPreset.color);

  const resize = () => {
    const parent = canvas.parentElement;
    if (!parent) {
      return;
    }
    const width = Math.max(1, Math.floor(parent.clientWidth * Math.min(window.devicePixelRatio, 2)));
    const height = Math.max(1, Math.floor(parent.clientHeight * Math.min(window.devicePixelRatio, 2)));
    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
      gl.viewport(0, 0, width, height);
    }
  };

  resize();
  const resizeObserver = new ResizeObserver(resize);
  if (canvas.parentElement) {
    resizeObserver.observe(canvas.parentElement);
  }

  const ctx: SceneContext = {
    gl,
    canvas,
    resizeObserver,
    loop,
    camera,
    gridPass,
    overlayPass,
    trajectoryPass,
    currentPreset: initialPreset,
    currentBounds: null,
    status: "idle",
  };

  loop.add((dt) => {
    renderScene(ctx, dt);
  });

  return ctx;
}

export function setCameraPreset(
  ctx: SceneContext,
  presetId: string,
  animate: boolean
): void {
  const preset = PRESETS[presetId] ?? PRESETS.lorenz;
  ctx.currentPreset = preset;
  ctx.camera.setLookAt(preset.position, preset.target, animate);
  ctx.trajectoryPass.setColor(preset.color);
}

export function setOverlay(
  ctx: SceneContext,
  overlay: OverlayPayload | null
): void {
  if (!overlay || overlay.opacity <= 0) {
    ctx.overlayPass.setEnabled(false);
    return;
  }

  ctx.overlayPass.setEnabled(true);
  ctx.overlayPass.setColor(COLORMAPS[overlay.colormap] ?? CTP_BLUE, overlay.opacity);
  ctx.overlayPass.setDensity(overlay.resolution);
}

export function setTrajectoryBuffer(
  ctx: SceneContext,
  buffer: Float32Array | ArrayLike<number>,
  pointCount: number,
  bounds: TrajectoryBounds | null
): void {
  const positions = buffer instanceof Float32Array ? buffer : Float32Array.from(buffer);
  ctx.currentBounds = bounds;
  ctx.trajectoryPass.setTrajectory(positions, pointCount);
}

export function clearTrajectory(ctx: SceneContext): void {
  ctx.currentBounds = null;
  ctx.trajectoryPass.clear();
}

export function disposeScene(ctx: SceneContext): void {
  ctx.loop.stop();
  ctx.resizeObserver.disconnect();
  ctx.camera.dispose();
  ctx.gridPass.dispose();
  ctx.overlayPass.dispose();
  ctx.trajectoryPass.dispose();
}

function renderScene(ctx: SceneContext, dt: number): void {
  const { gl } = ctx;
  const aspect = ctx.canvas.width / Math.max(ctx.canvas.height, 1);
  const viewProjection = ctx.camera.update(dt, aspect);

  const clear = hexToRgba(CTP_CRUST, 1);
  gl.clearColor(clear[0], clear[1], clear[2], clear[3]);
  gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);

  ctx.gridPass.draw(viewProjection);
  ctx.overlayPass.draw(viewProjection);
  ctx.trajectoryPass.draw(viewProjection);
}

class GridPass {
  private readonly gl: WebGL2RenderingContext;
  private readonly program: WebGLProgram;
  private readonly vao: WebGLVertexArrayObject;
  private readonly buffer: WebGLBuffer;
  private readonly colorLocation: WebGLUniformLocation;
  private readonly viewProjectionLocation: WebGLUniformLocation;
  private readonly vertexCount: number;

  constructor(gl: WebGL2RenderingContext, size: number, divisions: number, y: number) {
    this.gl = gl;
    this.program = createProgram(gl, LINE_VERTEX_SHADER, LINE_FRAGMENT_SHADER);
    this.vao = createVertexArray(gl);
    this.buffer = createBuffer(gl);
    this.viewProjectionLocation = getUniformLocation(gl, this.program, "u_view_projection");
    this.colorLocation = getUniformLocation(gl, this.program, "u_color");

    const positions: number[] = [];
    const half = size * 0.5;
    for (let index = 0; index <= divisions; index += 1) {
      const t = index / divisions;
      const offset = -half + t * size;
      positions.push(offset, y, -half, offset, y, half);
      positions.push(-half, y, offset, half, y, offset);
    }

    this.vertexCount = positions.length / 3;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(positions), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
  }

  draw(viewProjection: Float32Array): void {
    const color = hexToRgba(CTP_SURFACE0, 0.28);
    this.gl.useProgram(this.program);
    this.gl.uniformMatrix4fv(this.viewProjectionLocation, false, viewProjection);
    this.gl.uniform4fv(this.colorLocation, color);
    this.gl.bindVertexArray(this.vao);
    this.gl.drawArrays(this.gl.LINES, 0, this.vertexCount);
    this.gl.bindVertexArray(null);
  }

  dispose(): void {
    this.gl.deleteBuffer(this.buffer);
    this.gl.deleteVertexArray(this.vao);
    this.gl.deleteProgram(this.program);
  }
}

class OverlayPass {
  private readonly gl: WebGL2RenderingContext;
  private readonly program: WebGLProgram;
  private readonly vao: WebGLVertexArrayObject;
  private readonly buffer: WebGLBuffer;
  private readonly viewProjectionLocation: WebGLUniformLocation;
  private readonly colorLocation: WebGLUniformLocation;
  private readonly densityLocation: WebGLUniformLocation;
  private enabled = false;
  private color = hexToRgba(CTP_BLUE, 0.0);
  private density = 64;

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.program = createProgram(gl, OVERLAY_VERTEX_SHADER, OVERLAY_FRAGMENT_SHADER);
    this.vao = createVertexArray(gl);
    this.buffer = createBuffer(gl);
    this.viewProjectionLocation = getUniformLocation(gl, this.program, "u_view_projection");
    this.colorLocation = getUniformLocation(gl, this.program, "u_color");
    this.densityLocation = getUniformLocation(gl, this.program, "u_density");

    const plane = new Float32Array([
      -45, -6, -45, 0, 0,
       45, -6, -45, 1, 0,
      -45, -6,  45, 0, 1,
      -45, -6,  45, 0, 1,
       45, -6, -45, 1, 0,
       45, -6,  45, 1, 1,
    ]);

    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, plane, gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 20, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 2, gl.FLOAT, false, 20, 12);
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
  }

  setEnabled(enabled: boolean): void {
    this.enabled = enabled;
  }

  setColor(hex: number, opacity: number): void {
    this.color = hexToRgba(hex, Math.min(0.85, Math.max(0.0, opacity)));
  }

  setDensity(density: number): void {
    this.density = Math.max(4, density / 4);
  }

  draw(viewProjection: Float32Array): void {
    if (!this.enabled || this.color[3] <= 0.001) {
      return;
    }

    this.gl.useProgram(this.program);
    this.gl.uniformMatrix4fv(this.viewProjectionLocation, false, viewProjection);
    this.gl.uniform4fv(this.colorLocation, this.color);
    this.gl.uniform1f(this.densityLocation, this.density);
    this.gl.bindVertexArray(this.vao);
    this.gl.drawArrays(this.gl.TRIANGLES, 0, 6);
    this.gl.bindVertexArray(null);
  }

  dispose(): void {
    this.gl.deleteBuffer(this.buffer);
    this.gl.deleteVertexArray(this.vao);
    this.gl.deleteProgram(this.program);
  }
}

class TrajectoryPass {
  private readonly gl: WebGL2RenderingContext;
  private readonly program: WebGLProgram;
  private readonly vao: WebGLVertexArrayObject;
  private readonly buffer: WebGLBuffer;
  private readonly colorLocation: WebGLUniformLocation;
  private readonly viewProjectionLocation: WebGLUniformLocation;
  private pointCount = 0;
  private color = hexToRgba(CTP_GREEN, 0.95);

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.program = createProgram(gl, LINE_VERTEX_SHADER, LINE_FRAGMENT_SHADER);
    this.vao = createVertexArray(gl);
    this.buffer = createBuffer(gl);
    this.viewProjectionLocation = getUniformLocation(gl, this.program, "u_view_projection");
    this.colorLocation = getUniformLocation(gl, this.program, "u_color");

    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
  }

  setColor(hex: number): void {
    this.color = hexToRgba(hex, 0.95);
  }

  setTrajectory(positions: Float32Array, pointCount: number): void {
    this.pointCount = Math.min(pointCount, Math.floor(positions.length / 3));
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.buffer);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, positions, this.gl.STATIC_DRAW);
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, null);
  }

  clear(): void {
    this.pointCount = 0;
  }

  draw(viewProjection: Float32Array): void {
    if (this.pointCount < 2) {
      return;
    }

    this.gl.useProgram(this.program);
    this.gl.uniformMatrix4fv(this.viewProjectionLocation, false, viewProjection);
    this.gl.uniform4fv(this.colorLocation, this.color);
    this.gl.bindVertexArray(this.vao);
    this.gl.drawArrays(this.gl.LINE_STRIP, 0, this.pointCount);
    this.gl.bindVertexArray(null);
  }

  dispose(): void {
    this.gl.deleteBuffer(this.buffer);
    this.gl.deleteVertexArray(this.vao);
    this.gl.deleteProgram(this.program);
  }
}
