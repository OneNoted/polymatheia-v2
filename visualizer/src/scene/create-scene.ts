import { createBuffer, createProgram, createVertexArray, getUniformLocation } from "../core/gl";
import { OrbitCamera } from "../core/orbit-camera";
import { clamp, crossVec3, hexToRgba, normalizeVec3, subVec3, type Vec3 } from "../core/math";
import { NBodyPass } from "./nbody-pass";
import { AnimationLoop } from "../util/animation-loop";
import type {
  NBodyScenePayload,
  OverlayPayload,
  RenderVisualsPayload,
  TrajectoryBounds,
} from "../types";

export interface SceneContext {
  gl: WebGL2RenderingContext;
  canvas: HTMLCanvasElement;
  resizeObserver: ResizeObserver;
  loop: AnimationLoop;
  camera: OrbitCamera;
  gridPass: GridPass;
  overlayPass: OverlayPass;
  trajectoryPass: TrajectoryPass;
  swarmPass: SwarmPass;
  nbodyPass: NBodyPass;
  currentPreset: ScenePreset;
  currentBounds: TrajectoryBounds | null;
  renderVisuals: RenderVisualsPayload;
  sceneMode: "ode" | "nbody";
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
  "nbody-gpu": { position: [22, 30, 28], target: [0, 0, 0], color: CTP_YELLOW },
};

const COLORMAPS: Record<string, number> = {
  viridis: CTP_GREEN,
  magma: CTP_PINK,
  turbo: CTP_YELLOW,
  plasma: CTP_MAUVE,
};

const DEFAULT_RENDER_VISUALS: RenderVisualsPayload = {
  visualization_mode: "trajectory",
  swarm_particle_count: 96,
  playback_speed: 1.0,
  trail_decay: 0.72,
  heat_contrast: 1.1,
  head_glow: 1.0,
};

const SWARM_ELECTRIC_BLUE: [number, number, number] = [125 / 255, 249 / 255, 1.0];
const SWARM_LIGHT_PINK: [number, number, number] = [1.0, 182 / 255, 193 / 255];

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

const TRAJECTORY_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_position;
layout(location = 1) in float a_lifetime;
uniform mat4 u_view_projection;
out float v_lifetime;
void main() {
  v_lifetime = a_lifetime;
  gl_Position = u_view_projection * vec4(a_position, 1.0);
}`;

const TRAJECTORY_FRAGMENT_SHADER = `#version 300 es
precision highp float;
in float v_lifetime;
uniform vec4 u_accent;
uniform float u_playhead;
uniform float u_trail_decay;
uniform float u_heat_contrast;
uniform float u_head_glow;
out vec4 out_color;

vec3 heat_color(float t) {
  vec3 cool = vec3(0.07, 0.12, 0.26);
  vec3 cyan = vec3(0.12, 0.62, 0.78);
  vec3 amber = vec3(0.96, 0.66, 0.20);
  vec3 hot = vec3(0.95, 0.33, 0.18);

  if (t < 0.34) {
    return mix(cool, cyan, smoothstep(0.0, 0.34, t));
  }
  if (t < 0.74) {
    return mix(cyan, amber, smoothstep(0.34, 0.74, t));
  }
  return mix(amber, hot, smoothstep(0.74, 1.0, t));
}

void main() {
  if (v_lifetime > u_playhead + 0.002) {
    discard;
  }

  float trail_alpha = 1.0 - smoothstep(0.0, u_trail_decay, max(u_playhead - v_lifetime, 0.0));
  float heat_t = clamp((v_lifetime - 0.5) * u_heat_contrast + 0.5, 0.0, 1.0);
  float head_glow = u_head_glow * (1.0 - smoothstep(0.0, 0.08, abs(v_lifetime - u_playhead)));
  vec3 color = mix(heat_color(heat_t), u_accent.rgb, 0.14);
  color = mix(color, vec3(1.0, 0.97, 0.92), min(1.0, head_glow * 0.34));

  float alpha = trail_alpha * min(1.0, 0.28 + 0.52 * pow(heat_t, 0.7) + head_glow * 0.24);
  if (alpha <= 0.001) {
    discard;
  }
  out_color = vec4(color, alpha);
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

const SWARM_LINE_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_position;
layout(location = 1) in vec4 a_color;
uniform mat4 u_view_projection;
out vec4 v_color;
void main() {
  v_color = a_color;
  gl_Position = u_view_projection * vec4(a_position, 1.0);
}`;

const SWARM_POINT_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_position;
layout(location = 1) in vec4 a_color;
uniform mat4 u_view_projection;
uniform float u_point_size;
out vec4 v_color;
void main() {
  v_color = a_color;
  gl_Position = u_view_projection * vec4(a_position, 1.0);
  gl_PointSize = u_point_size;
}`;

const SWARM_COLOR_FRAGMENT_SHADER = `#version 300 es
precision highp float;
in vec4 v_color;
out vec4 out_color;
void main() {
  if (v_color.a <= 0.001) {
    discard;
  }
  out_color = v_color;
}`;

const SWARM_POINT_FRAGMENT_SHADER = `#version 300 es
precision highp float;
in vec4 v_color;
uniform float u_alpha_scale;
out vec4 out_color;
void main() {
  vec2 centered = gl_PointCoord - vec2(0.5);
  float dist = length(centered);
  float alpha = 1.0 - smoothstep(0.18, 0.5, dist);
  if (alpha <= 0.001 || v_color.a <= 0.001) {
    discard;
  }
  out_color = vec4(v_color.rgb, v_color.a * alpha * u_alpha_scale);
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
  const swarmPass = new SwarmPass(gl);
  const nbodyPass = new NBodyPass(gl);
  const loop = new AnimationLoop();
  const initialPreset = PRESETS.lorenz;

  camera.setLookAt(initialPreset.position, initialPreset.target, false);
  trajectoryPass.setColor(initialPreset.color);
  trajectoryPass.setRenderVisuals(DEFAULT_RENDER_VISUALS);
  swarmPass.setAccentColor(initialPreset.color);
  swarmPass.setRenderVisuals(DEFAULT_RENDER_VISUALS);
  nbodyPass.setRenderVisuals(DEFAULT_RENDER_VISUALS);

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
    swarmPass,
    nbodyPass,
    currentPreset: initialPreset,
    currentBounds: null,
    renderVisuals: DEFAULT_RENDER_VISUALS,
    sceneMode: "ode",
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
  ctx.swarmPass.setAccentColor(preset.color);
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

export function setRenderVisuals(
  ctx: SceneContext,
  renderVisuals: RenderVisualsPayload | null
): void {
  ctx.renderVisuals = renderVisuals ?? DEFAULT_RENDER_VISUALS;
  ctx.trajectoryPass.setRenderVisuals(ctx.renderVisuals);
  ctx.swarmPass.setRenderVisuals(ctx.renderVisuals);
  ctx.nbodyPass.setRenderVisuals(ctx.renderVisuals);
}

export function setTrajectoryBuffer(
  ctx: SceneContext,
  buffer: Float32Array | ArrayLike<number>,
  lifetimes: Float32Array | ArrayLike<number>,
  pointCount: number,
  bounds: TrajectoryBounds | null
): void {
  const positions = buffer instanceof Float32Array ? buffer : Float32Array.from(buffer);
  const ages = lifetimes instanceof Float32Array ? lifetimes : Float32Array.from(lifetimes);
  ctx.sceneMode = "ode";
  ctx.currentBounds = bounds;
  ctx.trajectoryPass.setTrajectory(positions, ages, pointCount);
  ctx.swarmPass.setTrajectory(positions, ages, pointCount);
  ctx.nbodyPass.clear();
}

export function setNBodyScene(
  ctx: SceneContext,
  scene: NBodyScenePayload | null
): void {
  ctx.sceneMode = scene ? "nbody" : "ode";
  ctx.currentBounds = scene?.bounds ?? null;
  ctx.nbodyPass.setScene(scene);
  if (scene) {
    ctx.trajectoryPass.clear();
    ctx.swarmPass.clear();
  }
}

export function clearTrajectory(ctx: SceneContext): void {
  ctx.trajectoryPass.clear();
  ctx.swarmPass.clear();
}

export function clearNBodyScene(ctx: SceneContext): void {
  ctx.nbodyPass.clear();
}

export function disposeScene(ctx: SceneContext): void {
  ctx.loop.stop();
  ctx.resizeObserver.disconnect();
  ctx.camera.dispose();
  ctx.gridPass.dispose();
  ctx.overlayPass.dispose();
  ctx.trajectoryPass.dispose();
  ctx.swarmPass.dispose();
  ctx.nbodyPass.dispose();
}

function renderScene(ctx: SceneContext, dt: number): void {
  const { gl } = ctx;
  if (ctx.sceneMode === "ode" && ctx.renderVisuals.visualization_mode === "swarm") {
    ctx.camera.nudgeYaw(dt * 0.015);
  } else if (ctx.sceneMode === "nbody") {
    ctx.camera.nudgeYaw(dt * 0.008);
  }
  const aspect = ctx.canvas.width / Math.max(ctx.canvas.height, 1);
  const viewProjection = ctx.camera.update(dt, aspect);

  const clear = hexToRgba(CTP_CRUST, 1);
  gl.clearColor(clear[0], clear[1], clear[2], clear[3]);
  gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);

  ctx.gridPass.draw(viewProjection);
  ctx.overlayPass.draw(viewProjection);
  if (ctx.sceneMode === "nbody") {
    ctx.nbodyPass.draw(viewProjection);
  } else if (ctx.renderVisuals.visualization_mode === "swarm") {
    ctx.swarmPass.draw(viewProjection, ctx.camera.getPosition());
  } else {
    ctx.trajectoryPass.draw(viewProjection);
  }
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

interface SwarmAgent {
  phase: number;
  color: [number, number, number];
  orbiterColor: [number, number, number];
  orbitRadius: number;
  orbitSpeed: number;
  orbitAngle: number;
  orbitBasisA: Vec3;
  orbitBasisB: Vec3;
}

function lerpNumber(a: number, b: number, t: number): number {
  return a + (b - a) * t;
}

function catmullRom(p0: number, p1: number, p2: number, p3: number, t: number): number {
  const t2 = t * t;
  const t3 = t2 * t;
  return 0.5 * (
    (2 * p1) +
    (-p0 + p2) * t +
    (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 +
    (-p0 + 3 * p1 - 3 * p2 + p3) * t3
  );
}

function mixRgb(
  a: [number, number, number],
  b: [number, number, number],
  t: number
): [number, number, number] {
  return [
    lerpNumber(a[0], b[0], t),
    lerpNumber(a[1], b[1], t),
    lerpNumber(a[2], b[2], t),
  ];
}

function hashFloat(seed: number): number {
  const value = Math.sin(seed * 127.1 + 311.7) * 43758.5453123;
  return value - Math.floor(value);
}

function sampleSwarmPalette(t: number): [number, number, number] {
  return mixRgb(SWARM_ELECTRIC_BLUE, SWARM_LIGHT_PINK, clamp(t, 0, 1));
}

function createOrbitBasis(seed: number): [Vec3, Vec3] {
  const axis = normalizeVec3([
    hashFloat(seed + 0.1) * 2 - 1,
    hashFloat(seed + 0.2) * 2 - 1,
    hashFloat(seed + 0.3) * 2 - 1,
  ]);
  let basisA = crossVec3(axis, [1, 0, 0]);
  if (Math.hypot(basisA[0], basisA[1], basisA[2]) < 1e-4) {
    basisA = crossVec3(axis, [0, 1, 0]);
  }
  basisA = normalizeVec3(basisA);
  const basisB = normalizeVec3(crossVec3(axis, basisA));
  return [basisA, basisB];
}

class SwarmPass {
  private readonly gl: WebGL2RenderingContext;
  private readonly trailProgram: WebGLProgram;
  private readonly trailVao: WebGLVertexArrayObject;
  private readonly trailBuffer: WebGLBuffer;
  private readonly trailViewProjectionLocation: WebGLUniformLocation;
  private readonly pointProgram: WebGLProgram;
  private readonly pointVao: WebGLVertexArrayObject;
  private readonly pointBuffer: WebGLBuffer;
  private readonly orbiterVao: WebGLVertexArrayObject;
  private readonly orbiterBuffer: WebGLBuffer;
  private readonly pointViewProjectionLocation: WebGLUniformLocation;
  private readonly pointSizeLocation: WebGLUniformLocation;
  private readonly pointAlphaScaleLocation: WebGLUniformLocation;
  private trailVertexCount = 0;
  private pointVertexCount = 0;
  private orbiterVertexCount = 0;
  private pathPositions = new Float32Array(0);
  private pathPointCount = 0;
  private accentRgb: [number, number, number] = [0.65, 0.89, 0.63];
  private playbackSpeed = DEFAULT_RENDER_VISUALS.playback_speed;
  private trailDecay = DEFAULT_RENDER_VISUALS.trail_decay;
  private heatContrast = DEFAULT_RENDER_VISUALS.heat_contrast;
  private headGlow = DEFAULT_RENDER_VISUALS.head_glow;
  private swarmParticleCount = DEFAULT_RENDER_VISUALS.swarm_particle_count;
  private agents: SwarmAgent[] = [];
  private playbackStartedAt = 0;
  private basePlaybackDurationMs = 4_500;
  private playbackHoldMs = 1_000;

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.trailProgram = createProgram(gl, SWARM_LINE_VERTEX_SHADER, SWARM_COLOR_FRAGMENT_SHADER);
    this.trailVao = createVertexArray(gl);
    this.trailBuffer = createBuffer(gl);
    this.trailViewProjectionLocation = getUniformLocation(
      gl,
      this.trailProgram,
      "u_view_projection"
    );

    this.pointProgram = createProgram(gl, SWARM_POINT_VERTEX_SHADER, SWARM_POINT_FRAGMENT_SHADER);
    this.pointVao = createVertexArray(gl);
    this.pointBuffer = createBuffer(gl);
    this.orbiterVao = createVertexArray(gl);
    this.orbiterBuffer = createBuffer(gl);
    this.pointViewProjectionLocation = getUniformLocation(
      gl,
      this.pointProgram,
      "u_view_projection"
    );
    this.pointSizeLocation = getUniformLocation(gl, this.pointProgram, "u_point_size");
    this.pointAlphaScaleLocation = getUniformLocation(gl, this.pointProgram, "u_alpha_scale");

    this.configureColorBuffer(this.trailVao, this.trailBuffer);
    this.configureColorBuffer(this.pointVao, this.pointBuffer);
    this.configureColorBuffer(this.orbiterVao, this.orbiterBuffer);
    this.regenerateAgents();
  }

  setAccentColor(hex: number): void {
    const rgba = hexToRgba(hex, 1);
    this.accentRgb = [rgba[0], rgba[1], rgba[2]];
    this.regenerateAgents();
  }

  setRenderVisuals(renderVisuals: RenderVisualsPayload): void {
    this.playbackSpeed = clamp(renderVisuals.playback_speed, 0.25, 4.0);
    this.trailDecay = clamp(renderVisuals.trail_decay, 0.05, 1.0);
    this.heatContrast = clamp(renderVisuals.heat_contrast, 0.5, 2.5);
    this.headGlow = clamp(renderVisuals.head_glow, 0.0, 2.0);
    const nextCount = Math.round(clamp(renderVisuals.swarm_particle_count, 12, 192));
    if (nextCount !== this.swarmParticleCount) {
      this.swarmParticleCount = nextCount;
      this.regenerateAgents();
    }
  }

  setTrajectory(positions: Float32Array, _lifetimes: Float32Array, pointCount: number): void {
    this.pathPointCount = Math.min(pointCount, Math.floor(positions.length / 3));
    this.pathPositions = positions.slice(0, this.pathPointCount * 3);
    this.playbackStartedAt = performance.now();
    this.basePlaybackDurationMs = clamp(this.pathPointCount * 18, 8_000, 20_000);
    this.playbackHoldMs = 1_500;
  }

  clear(): void {
    this.pathPositions = new Float32Array(0);
    this.pathPointCount = 0;
    this.trailVertexCount = 0;
    this.pointVertexCount = 0;
    this.orbiterVertexCount = 0;
    this.playbackStartedAt = 0;
  }

  draw(viewProjection: Float32Array, cameraPosition: Vec3): void {
    if (this.pathPointCount < 2) {
      return;
    }

    this.rebuildGeometry(this.currentPlayhead(), cameraPosition);

    if (this.trailVertexCount > 0) {
      this.gl.depthMask(false);
      this.gl.blendFunc(this.gl.SRC_ALPHA, this.gl.ONE_MINUS_SRC_ALPHA);
      this.gl.useProgram(this.trailProgram);
      this.gl.uniformMatrix4fv(this.trailViewProjectionLocation, false, viewProjection);
      this.gl.bindVertexArray(this.trailVao);
      this.gl.drawArrays(this.gl.TRIANGLES, 0, this.trailVertexCount);
      this.gl.depthMask(true);
    }

    if (this.pointVertexCount > 0) {
      this.gl.blendFunc(this.gl.SRC_ALPHA, this.gl.ONE);
      this.gl.useProgram(this.pointProgram);
      this.gl.uniformMatrix4fv(this.pointViewProjectionLocation, false, viewProjection);
      this.gl.uniform1f(this.pointAlphaScaleLocation, 0.03);
      this.gl.uniform1f(this.pointSizeLocation, 10 + this.headGlow * 3.5);
      this.gl.bindVertexArray(this.pointVao);
      this.gl.drawArrays(this.gl.POINTS, 0, this.pointVertexCount);
      this.gl.blendFunc(this.gl.SRC_ALPHA, this.gl.ONE_MINUS_SRC_ALPHA);
      this.gl.uniform1f(this.pointAlphaScaleLocation, 1.0);
      this.gl.uniform1f(this.pointSizeLocation, 8 + this.headGlow * 4);
      this.gl.bindVertexArray(this.pointVao);
      this.gl.drawArrays(this.gl.POINTS, 0, this.pointVertexCount);
    }

    if (this.orbiterVertexCount > 0) {
      this.gl.blendFunc(this.gl.SRC_ALPHA, this.gl.ONE);
      this.gl.useProgram(this.pointProgram);
      this.gl.uniformMatrix4fv(this.pointViewProjectionLocation, false, viewProjection);
      this.gl.uniform1f(this.pointAlphaScaleLocation, 0.02);
      this.gl.uniform1f(this.pointSizeLocation, 5 + this.headGlow * 1.5);
      this.gl.bindVertexArray(this.orbiterVao);
      this.gl.drawArrays(this.gl.POINTS, 0, this.orbiterVertexCount);
      this.gl.blendFunc(this.gl.SRC_ALPHA, this.gl.ONE_MINUS_SRC_ALPHA);
      this.gl.uniform1f(this.pointAlphaScaleLocation, 1.0);
      this.gl.uniform1f(this.pointSizeLocation, 4 + this.headGlow * 1.5);
      this.gl.bindVertexArray(this.orbiterVao);
      this.gl.drawArrays(this.gl.POINTS, 0, this.orbiterVertexCount);
    }

    this.gl.bindVertexArray(null);
  }

  dispose(): void {
    this.gl.deleteBuffer(this.trailBuffer);
    this.gl.deleteBuffer(this.pointBuffer);
    this.gl.deleteBuffer(this.orbiterBuffer);
    this.gl.deleteVertexArray(this.trailVao);
    this.gl.deleteVertexArray(this.pointVao);
    this.gl.deleteVertexArray(this.orbiterVao);
    this.gl.deleteProgram(this.trailProgram);
    this.gl.deleteProgram(this.pointProgram);
  }

  private configureColorBuffer(vao: WebGLVertexArrayObject, buffer: WebGLBuffer): void {
    this.gl.bindVertexArray(vao);
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, buffer);
    this.gl.enableVertexAttribArray(0);
    this.gl.vertexAttribPointer(0, 3, this.gl.FLOAT, false, 28, 0);
    this.gl.enableVertexAttribArray(1);
    this.gl.vertexAttribPointer(1, 4, this.gl.FLOAT, false, 28, 12);
    this.gl.bindVertexArray(null);
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, null);
  }

  private regenerateAgents(): void {
    this.agents = Array.from({ length: this.swarmParticleCount }, (_, index) => {
      const seed = index + 1;
      const phase = hashFloat(seed * 1.91);
      const color = mixRgb(
        sampleSwarmPalette(hashFloat(seed * 2.17)),
        this.accentRgb,
        0.12
      );
      const orbiterColor: [number, number, number] = [
        1 - color[0] * 0.38,
        1 - color[1] * 0.38,
        1 - color[2] * 0.38,
      ];
      const [orbitBasisA, orbitBasisB] = createOrbitBasis(seed * 3.13);

      return {
        phase,
        color,
        orbiterColor,
        orbitRadius: 0.08 + hashFloat(seed * 4.31) * 0.12,
        orbitSpeed: 0.25 + hashFloat(seed * 5.19) * 0.4,
        orbitAngle: hashFloat(seed * 6.07) * Math.PI * 2,
        orbitBasisA,
        orbitBasisB,
      };
    });
  }

  private rebuildGeometry(playhead: number, cameraPosition: Vec3): void {
    const trailVertices: number[] = [];
    const pointVertices: number[] = [];
    const orbiterVertices: number[] = [];
    const trailSegments = 96;
    const trailSpan = 0.004 + this.trailDecay * 0.024;
    const motionSeconds = performance.now() * 0.001 * Math.pow(this.playbackSpeed, 1.35);

    for (const agent of this.agents) {
      const pathT = (playhead + agent.phase) % 1;
      const effectiveTrailSpan = Math.min(trailSpan, pathT);
      const heatT = clamp((pathT - 0.5) * this.heatContrast + 0.5, 0, 1);
      const paletteColor = sampleSwarmPalette(heatT);
      const mainColor = mixRgb(mixRgb(agent.color, paletteColor, 0.5), this.accentRgb, 0.08);
      const headPosition = this.samplePath(pathT);
      const mainAlpha = clamp(0.52 + this.headGlow * 0.12, 0.32, 0.9);
      pointVertices.push(
        headPosition[0],
        headPosition[1],
        headPosition[2],
        mainColor[0],
        mainColor[1],
        mainColor[2],
        mainAlpha
      );

      const orbitAngle = agent.orbitAngle + motionSeconds * agent.orbitSpeed;
      const orbitOffset: Vec3 = [
        agent.orbitRadius *
          (Math.cos(orbitAngle) * agent.orbitBasisA[0] +
            Math.sin(orbitAngle) * agent.orbitBasisB[0]),
        agent.orbitRadius *
          (Math.cos(orbitAngle) * agent.orbitBasisA[1] +
            Math.sin(orbitAngle) * agent.orbitBasisB[1]),
        agent.orbitRadius *
          (Math.cos(orbitAngle) * agent.orbitBasisA[2] +
            Math.sin(orbitAngle) * agent.orbitBasisB[2]),
      ];
      orbiterVertices.push(
        headPosition[0] + orbitOffset[0],
        headPosition[1] + orbitOffset[1],
        headPosition[2] + orbitOffset[2],
        agent.orbiterColor[0],
        agent.orbiterColor[1],
        agent.orbiterColor[2],
        clamp(0.36 + this.headGlow * 0.08, 0.22, 0.75)
      );

      const trailColor = mixRgb(agent.color, paletteColor, 0.82);
      const ribbonSamples: Array<{ pos: Vec3; alpha: number; halfWidth: number }> = [];
      for (let segment = 0; segment < trailSegments; segment += 1) {
        const local = segment / Math.max(trailSegments - 1, 1);
        const trailT = pathT - local * effectiveTrailSpan;
        if (trailT < 0) {
          break;
        }

        ribbonSamples.push({
          pos: this.samplePath(trailT),
          alpha: Math.pow(1 - local, 1.22) * (0.08 + this.headGlow * 0.025),
          halfWidth: 0.014 + (1 - local) * (0.018 + this.headGlow * 0.006),
        });
      }

      if (ribbonSamples.length >= 2) {
        const ribbonFrames = ribbonSamples.map((sample, index) => {
          const prev = ribbonSamples[Math.max(index - 1, 0)].pos;
          const next = ribbonSamples[Math.min(index + 1, ribbonSamples.length - 1)].pos;
          const tangent = normalizeVec3(subVec3(next, prev));
          const side = this.computeTrailSide(cameraPosition, sample.pos, tangent);
          const left: Vec3 = [
            sample.pos[0] - side[0] * sample.halfWidth,
            sample.pos[1] - side[1] * sample.halfWidth,
            sample.pos[2] - side[2] * sample.halfWidth,
          ];
          const right: Vec3 = [
            sample.pos[0] + side[0] * sample.halfWidth,
            sample.pos[1] + side[1] * sample.halfWidth,
            sample.pos[2] + side[2] * sample.halfWidth,
          ];
          return { left, right, alpha: sample.alpha };
        });

        for (let index = 0; index < ribbonFrames.length - 1; index += 1) {
          this.pushTrailRibbon(
            trailVertices,
            ribbonFrames[index].left,
            ribbonFrames[index].right,
            ribbonFrames[index + 1].left,
            ribbonFrames[index + 1].right,
            trailColor,
            ribbonFrames[index].alpha,
            ribbonFrames[index + 1].alpha
          );
        }
      }
    }

    this.trailVertexCount = trailVertices.length / 7;
    this.pointVertexCount = pointVertices.length / 7;
    this.orbiterVertexCount = orbiterVertices.length / 7;

    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.trailBuffer);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, new Float32Array(trailVertices), this.gl.DYNAMIC_DRAW);
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.pointBuffer);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, new Float32Array(pointVertices), this.gl.DYNAMIC_DRAW);
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.orbiterBuffer);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, new Float32Array(orbiterVertices), this.gl.DYNAMIC_DRAW);
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, null);
  }

  private samplePath(t: number): Vec3 {
    if (this.pathPointCount <= 1) {
      return [0, 0, 0];
    }

    if (this.pathPointCount <= 3) {
      const scaledIndex = clamp(t, 0, 1) * (this.pathPointCount - 1);
      const lower = Math.floor(scaledIndex);
      const upper = Math.min(lower + 1, this.pathPointCount - 1);
      const mix = scaledIndex - lower;
      const lowerOffset = lower * 3;
      const upperOffset = upper * 3;

      return [
        lerpNumber(this.pathPositions[lowerOffset], this.pathPositions[upperOffset], mix),
        lerpNumber(this.pathPositions[lowerOffset + 1], this.pathPositions[upperOffset + 1], mix),
        lerpNumber(this.pathPositions[lowerOffset + 2], this.pathPositions[upperOffset + 2], mix),
      ];
    }

    const scaledIndex = clamp(t, 0, 1) * (this.pathPointCount - 1);
    const index1 = Math.floor(scaledIndex);
    const index2 = Math.min(index1 + 1, this.pathPointCount - 1);
    const index0 = Math.max(index1 - 1, 0);
    const index3 = Math.min(index2 + 1, this.pathPointCount - 1);
    const mix = scaledIndex - index1;
    const offset0 = index0 * 3;
    const offset1 = index1 * 3;
    const offset2 = index2 * 3;
    const offset3 = index3 * 3;

    return [
      catmullRom(
        this.pathPositions[offset0],
        this.pathPositions[offset1],
        this.pathPositions[offset2],
        this.pathPositions[offset3],
        mix
      ),
      catmullRom(
        this.pathPositions[offset0 + 1],
        this.pathPositions[offset1 + 1],
        this.pathPositions[offset2 + 1],
        this.pathPositions[offset3 + 1],
        mix
      ),
      catmullRom(
        this.pathPositions[offset0 + 2],
        this.pathPositions[offset1 + 2],
        this.pathPositions[offset2 + 2],
        this.pathPositions[offset3 + 2],
        mix
      ),
    ];
  }

  private computeTrailSide(cameraPosition: Vec3, position: Vec3, tangent: Vec3): Vec3 {
    let side = crossVec3(normalizeVec3(subVec3(cameraPosition, position)), tangent);
    let sideLength = Math.hypot(side[0], side[1], side[2]);
    if (sideLength <= 1e-4) {
      side = crossVec3([0, 1, 0], tangent);
      sideLength = Math.hypot(side[0], side[1], side[2]);
      if (sideLength <= 1e-4) {
        return [1, 0, 0];
      }
    }
    return [side[0] / sideLength, side[1] / sideLength, side[2] / sideLength];
  }

  private pushTrailRibbon(
    trailVertices: number[],
    left0: Vec3,
    right0: Vec3,
    left1: Vec3,
    right1: Vec3,
    color: [number, number, number],
    alpha0: number,
    alpha1: number
  ): void {
    trailVertices.push(
      left0[0], left0[1], left0[2], color[0], color[1], color[2], alpha0,
      right0[0], right0[1], right0[2], color[0], color[1], color[2], alpha0,
      left1[0], left1[1], left1[2], color[0], color[1], color[2], alpha1,
      right0[0], right0[1], right0[2], color[0], color[1], color[2], alpha0,
      right1[0], right1[1], right1[2], color[0], color[1], color[2], alpha1,
      left1[0], left1[1], left1[2], color[0], color[1], color[2], alpha1
    );
  }

  private currentPlayhead(): number {
    if (this.pathPointCount < 2 || this.playbackStartedAt <= 0) {
      return 1.0;
    }

    const playbackRate = Math.pow(this.playbackSpeed, 1.6);
    const playbackDurationMs = this.basePlaybackDurationMs / playbackRate;
    const cycleMs = playbackDurationMs + this.playbackHoldMs;
    const elapsedMs = (performance.now() - this.playbackStartedAt) % cycleMs;
    if (elapsedMs >= playbackDurationMs) {
      return 1.0;
    }

    return clamp(elapsedMs / playbackDurationMs, 0.01, 1.0);
  }
}

class TrajectoryPass {
  private readonly gl: WebGL2RenderingContext;
  private readonly program: WebGLProgram;
  private readonly vao: WebGLVertexArrayObject;
  private readonly positionBuffer: WebGLBuffer;
  private readonly lifetimeBuffer: WebGLBuffer;
  private readonly accentLocation: WebGLUniformLocation;
  private readonly playheadLocation: WebGLUniformLocation;
  private readonly trailDecayLocation: WebGLUniformLocation;
  private readonly heatContrastLocation: WebGLUniformLocation;
  private readonly headGlowLocation: WebGLUniformLocation;
  private readonly viewProjectionLocation: WebGLUniformLocation;
  private pointCount = 0;
  private accent = hexToRgba(CTP_GREEN, 1.0);
  private playbackSpeed = DEFAULT_RENDER_VISUALS.playback_speed;
  private trailDecay = DEFAULT_RENDER_VISUALS.trail_decay;
  private heatContrast = DEFAULT_RENDER_VISUALS.heat_contrast;
  private headGlow = DEFAULT_RENDER_VISUALS.head_glow;
  private playbackStartedAt = 0;
  private basePlaybackDurationMs = 4_500;
  private playbackHoldMs = 1_000;

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.program = createProgram(gl, TRAJECTORY_VERTEX_SHADER, TRAJECTORY_FRAGMENT_SHADER);
    this.vao = createVertexArray(gl);
    this.positionBuffer = createBuffer(gl);
    this.lifetimeBuffer = createBuffer(gl);
    this.viewProjectionLocation = getUniformLocation(gl, this.program, "u_view_projection");
    this.accentLocation = getUniformLocation(gl, this.program, "u_accent");
    this.playheadLocation = getUniformLocation(gl, this.program, "u_playhead");
    this.trailDecayLocation = getUniformLocation(gl, this.program, "u_trail_decay");
    this.heatContrastLocation = getUniformLocation(gl, this.program, "u_heat_contrast");
    this.headGlowLocation = getUniformLocation(gl, this.program, "u_head_glow");

    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.positionBuffer);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 0, 0);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.lifetimeBuffer);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 1, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
  }

  setColor(hex: number): void {
    this.accent = hexToRgba(hex, 1.0);
  }

  setRenderVisuals(renderVisuals: RenderVisualsPayload): void {
    this.playbackSpeed = clamp(renderVisuals.playback_speed, 0.25, 4.0);
    this.trailDecay = clamp(renderVisuals.trail_decay, 0.05, 1.0);
    this.heatContrast = clamp(renderVisuals.heat_contrast, 0.5, 2.5);
    this.headGlow = clamp(renderVisuals.head_glow, 0.0, 2.0);
  }

  setTrajectory(positions: Float32Array, lifetimes: Float32Array, pointCount: number): void {
    this.pointCount = Math.min(
      pointCount,
      Math.floor(positions.length / 3),
      lifetimes.length
    );
    this.playbackStartedAt = performance.now();
    this.basePlaybackDurationMs = clamp(this.pointCount * 10, 2_400, 8_000);
    this.playbackHoldMs = 900;

    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.positionBuffer);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, positions, this.gl.STATIC_DRAW);
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.lifetimeBuffer);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, lifetimes, this.gl.STATIC_DRAW);
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, null);
  }

  clear(): void {
    this.pointCount = 0;
    this.playbackStartedAt = 0;
  }

  draw(viewProjection: Float32Array): void {
    if (this.pointCount < 2) {
      return;
    }

    const playhead = this.currentPlayhead();
    this.gl.useProgram(this.program);
    this.gl.uniformMatrix4fv(this.viewProjectionLocation, false, viewProjection);
    this.gl.uniform4fv(this.accentLocation, this.accent);
    this.gl.uniform1f(this.playheadLocation, playhead);
    this.gl.uniform1f(this.trailDecayLocation, this.trailDecay);
    this.gl.uniform1f(this.heatContrastLocation, this.heatContrast);
    this.gl.uniform1f(this.headGlowLocation, this.headGlow);
    this.gl.bindVertexArray(this.vao);
    this.gl.drawArrays(this.gl.LINE_STRIP, 0, this.pointCount);
    this.gl.bindVertexArray(null);
  }

  dispose(): void {
    this.gl.deleteBuffer(this.positionBuffer);
    this.gl.deleteBuffer(this.lifetimeBuffer);
    this.gl.deleteVertexArray(this.vao);
    this.gl.deleteProgram(this.program);
  }

  private currentPlayhead(): number {
    if (this.pointCount < 2 || this.playbackStartedAt <= 0) {
      return 1.0;
    }

    const playbackDurationMs = this.basePlaybackDurationMs / this.playbackSpeed;
    const cycleMs = playbackDurationMs + this.playbackHoldMs;
    const elapsedMs = (performance.now() - this.playbackStartedAt) % cycleMs;
    if (elapsedMs >= playbackDurationMs) {
      return 1.0;
    }

    return clamp(elapsedMs / playbackDurationMs, 0.02, 1.0);
  }
}
