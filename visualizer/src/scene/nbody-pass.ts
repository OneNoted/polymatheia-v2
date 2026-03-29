import { createBuffer, createProgram, createVertexArray, getUniformLocation } from "../core/gl";
import { clamp } from "../core/math";
import type { NBodyScenePayload, RenderVisualsPayload } from "../types";

/* ------------------------------------------------------------------ */
/*  Star field shaders                                                 */
/* ------------------------------------------------------------------ */

const STAR_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_position;
layout(location = 1) in float a_brightness;
layout(location = 2) in float a_twinkle_speed;
layout(location = 3) in float a_twinkle_phase;
layout(location = 4) in float a_size;
uniform mat4 u_view_projection;
uniform float u_time;
out float v_brightness;
void main() {
  float twinkle = 0.82 + 0.18 * sin(u_time * a_twinkle_speed + a_twinkle_phase);
  v_brightness = a_brightness * twinkle;
  gl_Position = u_view_projection * vec4(a_position, 1.0);
  gl_PointSize = a_size;
}`;

const STAR_FRAGMENT_SHADER = `#version 300 es
precision highp float;
in float v_brightness;
out vec4 out_color;
void main() {
  vec2 centered = gl_PointCoord - vec2(0.5);
  float dist = length(centered);
  float alpha = (1.0 - smoothstep(0.0, 0.5, dist)) * v_brightness;
  if (alpha <= 0.002) discard;
  // Cool blue-white tint for dim stars, warmer for bright
  vec3 color = mix(vec3(0.72, 0.80, 1.0), vec3(1.0, 0.96, 0.88), v_brightness);
  out_color = vec4(color, alpha * 0.42);
}`;

/* ------------------------------------------------------------------ */
/*  Trail shaders (velocity heat-graded orbital arcs)                  */
/* ------------------------------------------------------------------ */

const TRAIL_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_position;
layout(location = 1) in vec3 a_body_color;
layout(location = 2) in float a_lifetime;
layout(location = 3) in float a_velocity;
uniform mat4 u_view_projection;
out vec3 v_body_color;
out float v_lifetime;
out float v_velocity;
void main() {
  v_body_color = a_body_color;
  v_lifetime = a_lifetime;
  v_velocity = a_velocity;
  gl_Position = u_view_projection * vec4(a_position, 1.0);
}`;

const TRAIL_FRAGMENT_SHADER = `#version 300 es
precision highp float;
in vec3 v_body_color;
in float v_lifetime;
in float v_velocity;
uniform float u_playhead;
uniform float u_trail_decay;
uniform float u_heat_contrast;
uniform float u_head_glow;
uniform float u_alpha_scale;
uniform float u_glow_mode;
out vec4 out_color;

vec3 heatGradient(float t) {
  // Deep-space astrophysical heat gradient
  // indigo -> electric blue -> cyan -> warm white -> gold
  if (t < 0.25) {
    return mix(vec3(0.14, 0.06, 0.42), vec3(0.20, 0.38, 0.95), t * 4.0);
  } else if (t < 0.5) {
    return mix(vec3(0.20, 0.38, 0.95), vec3(0.28, 0.88, 0.82), (t - 0.25) * 4.0);
  } else if (t < 0.75) {
    return mix(vec3(0.28, 0.88, 0.82), vec3(0.96, 0.94, 0.88), (t - 0.5) * 4.0);
  }
  return mix(vec3(0.96, 0.94, 0.88), vec3(0.98, 0.72, 0.26), (t - 0.75) * 4.0);
}

void main() {
  if (v_lifetime > u_playhead + 0.002) discard;

  float trail_alpha = 1.0 - smoothstep(0.0, u_trail_decay, max(u_playhead - v_lifetime, 0.0));
  float head_boost = 1.0 - smoothstep(0.0, 0.07, abs(v_lifetime - u_playhead));

  // Velocity heat coloring blended with body color
  float heat_t = clamp((v_velocity - 0.5) * u_heat_contrast + 0.5, 0.0, 1.0);
  vec3 heat = heatGradient(heat_t);
  float heat_blend = clamp(u_heat_contrast * 0.45 - 0.15, 0.0, 1.0);
  vec3 trail_color = mix(v_body_color, heat, heat_blend);

  // Warm white boost at playhead
  trail_color = mix(trail_color, vec3(1.0, 0.97, 0.92), head_boost * 0.18 * (1.0 + u_head_glow * 0.35));

  // Glow mode: slight desaturation for atmospheric softness
  float luma = dot(trail_color, vec3(0.299, 0.587, 0.114));
  trail_color = mix(trail_color, vec3(luma), u_glow_mode * 0.15);

  float alpha = trail_alpha * (0.38 + head_boost * (0.52 + 0.3 * u_head_glow)) * u_alpha_scale;
  if (alpha <= 0.001) discard;

  out_color = vec4(trail_color, alpha);
}`;

/* ------------------------------------------------------------------ */
/*  Body point shaders (multi-layer stellar rendering)                 */
/* ------------------------------------------------------------------ */

const BODY_VERTEX_SHADER = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_position;
layout(location = 1) in vec3 a_body_color;
layout(location = 2) in float a_lifetime;
layout(location = 3) in float a_size;
layout(location = 4) in float a_velocity;
uniform mat4 u_view_projection;
uniform float u_point_scale;
out vec3 v_body_color;
out float v_lifetime;
out float v_velocity;
void main() {
  v_body_color = a_body_color;
  v_lifetime = a_lifetime;
  v_velocity = a_velocity;
  gl_Position = u_view_projection * vec4(a_position, 1.0);
  gl_PointSize = a_size * u_point_scale;
}`;

const BODY_FRAGMENT_SHADER = `#version 300 es
precision highp float;
in vec3 v_body_color;
in float v_lifetime;
in float v_velocity;
uniform float u_playhead;
uniform float u_head_glow;
uniform float u_alpha_scale;
uniform float u_heat_contrast;
uniform float u_layer; // 0 = corona, 1 = glow, 2 = core
out vec4 out_color;

vec3 heatGradient(float t) {
  if (t < 0.25) {
    return mix(vec3(0.14, 0.06, 0.42), vec3(0.20, 0.38, 0.95), t * 4.0);
  } else if (t < 0.5) {
    return mix(vec3(0.20, 0.38, 0.95), vec3(0.28, 0.88, 0.82), (t - 0.25) * 4.0);
  } else if (t < 0.75) {
    return mix(vec3(0.28, 0.88, 0.82), vec3(0.96, 0.94, 0.88), (t - 0.5) * 4.0);
  }
  return mix(vec3(0.96, 0.94, 0.88), vec3(0.98, 0.72, 0.26), (t - 0.75) * 4.0);
}

void main() {
  if (v_lifetime > u_playhead + 0.002) discard;

  float head_boost = 1.0 - smoothstep(0.0, 0.035, abs(v_lifetime - u_playhead));
  if (head_boost <= 0.001) discard;

  vec2 centered = gl_PointCoord - vec2(0.5);
  float dist = length(centered);

  // Heat-tinted body color
  float heat_t = clamp((v_velocity - 0.5) * u_heat_contrast + 0.5, 0.0, 1.0);
  vec3 heat = heatGradient(heat_t);
  float heat_blend = clamp(u_heat_contrast * 0.35 - 0.1, 0.0, 0.8);
  vec3 base_color = mix(v_body_color, heat, heat_blend);

  float alpha;
  vec3 color;

  if (u_layer < 0.5) {
    // Atmosphere: faint outer halo close to the physical radius
    alpha = 1.0 - smoothstep(0.32, 0.5, dist);
    color = mix(base_color, vec3(1.0, 0.96, 0.90), 0.10);
  } else if (u_layer < 1.5) {
    // Rim glow: light falloff just outside the body disk
    alpha = 1.0 - smoothstep(0.12, 0.5, dist);
    color = mix(base_color, vec3(1.0, 0.98, 0.94), head_boost * 0.08);
  } else {
    // Core: solid body disk with a subtle hot center
    alpha = 1.0 - smoothstep(0.0, 0.5, dist);
    float core_white = (1.0 - smoothstep(0.0, 0.16, dist)) * 0.24;
    color = mix(base_color, vec3(1.0, 0.99, 0.95), core_white + head_boost * 0.06);
  }

  alpha *= head_boost * (0.65 + 0.55 * u_head_glow) * u_alpha_scale;
  if (alpha <= 0.001) discard;

  out_color = vec4(color, alpha);
}`;

/* ------------------------------------------------------------------ */
/*  Helpers                                                            */
/* ------------------------------------------------------------------ */

const STAR_COUNT = 500;

function hashFloat(seed: number): number {
  const x = Math.sin(seed * 127.1 + 311.7) * 43758.5453;
  return x - Math.floor(x);
}

function hexToRgb(hex: string): [number, number, number] {
  const normalized = hex.trim().replace("#", "");
  const expanded =
    normalized.length === 3
      ? normalized
          .split("")
          .map((c) => `${c}${c}`)
          .join("")
      : normalized;
  const parsed = Number.parseInt(expanded, 16);
  if (!Number.isFinite(parsed)) {
    return [0.65, 0.72, 0.98];
  }
  return [
    ((parsed >> 16) & 0xff) / 255,
    ((parsed >> 8) & 0xff) / 255,
    (parsed & 0xff) / 255,
  ];
}

function generateStarField(): Float32Array {
  const data: number[] = [];
  for (let i = 0; i < STAR_COUNT; i += 1) {
    const seed = i + 1;
    // Fibonacci sphere for even angular distribution
    const phi = Math.acos(1 - 2 * (i + 0.5) / STAR_COUNT);
    const theta = Math.PI * (1 + Math.sqrt(5)) * i;
    const radius = 350;
    data.push(
      radius * Math.sin(phi) * Math.cos(theta),
      radius * Math.sin(phi) * Math.sin(theta),
      radius * Math.cos(phi),
      0.3 + hashFloat(seed * 1.71) * 0.7,
      0.5 + hashFloat(seed * 2.31) * 2.5,
      hashFloat(seed * 3.47) * Math.PI * 2,
      1.0 + hashFloat(seed * 4.13) * 1.5,
    );
  }
  return new Float32Array(data);
}

/* ------------------------------------------------------------------ */
/*  NBodyPass                                                          */
/* ------------------------------------------------------------------ */

export class NBodyPass {
  private readonly gl: WebGL2RenderingContext;

  // Star field
  private readonly starProgram: WebGLProgram;
  private readonly starVao: WebGLVertexArrayObject;
  private readonly starBuffer: WebGLBuffer;
  private readonly starViewProjectionLoc: WebGLUniformLocation;
  private readonly starTimeLoc: WebGLUniformLocation;

  // Trail lines
  private readonly trailProgram: WebGLProgram;
  private readonly trailVao: WebGLVertexArrayObject;
  private readonly trailBuffer: WebGLBuffer;
  private readonly trailViewProjectionLoc: WebGLUniformLocation;
  private readonly trailPlayheadLoc: WebGLUniformLocation;
  private readonly trailDecayLoc: WebGLUniformLocation;
  private readonly trailHeatContrastLoc: WebGLUniformLocation;
  private readonly trailHeadGlowLoc: WebGLUniformLocation;
  private readonly trailAlphaScaleLoc: WebGLUniformLocation;
  private readonly trailGlowModeLoc: WebGLUniformLocation;

  // Body points
  private readonly bodyProgram: WebGLProgram;
  private readonly bodyVao: WebGLVertexArrayObject;
  private readonly bodyBuffer: WebGLBuffer;
  private readonly bodyViewProjectionLoc: WebGLUniformLocation;
  private readonly bodyPlayheadLoc: WebGLUniformLocation;
  private readonly bodyHeadGlowLoc: WebGLUniformLocation;
  private readonly bodyPointScaleLoc: WebGLUniformLocation;
  private readonly bodyAlphaScaleLoc: WebGLUniformLocation;
  private readonly bodyLayerLoc: WebGLUniformLocation;
  private readonly bodyHeatContrastLoc: WebGLUniformLocation;

  private trailVertexCount = 0;
  private bodyVertexCount = 0;
  private bodyPositions: Float32Array[] = [];
  private bodyVelocities: Float64Array[] = [];
  private bodyColors: Array<[number, number, number]> = [];
  private bodySizes: number[] = [];
  private playbackSpeed = 1.0;
  private trailDecay = 0.72;
  private heatContrast = 1.0;
  private headGlow = 1.0;
  private sampleCount = 0;
  private playbackStartedAt = 0;
  private playbackDurationMs = 10_000;
  private holdMs = 1_600;

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;

    // --- Star field ---
    this.starProgram = createProgram(gl, STAR_VERTEX_SHADER, STAR_FRAGMENT_SHADER);
    this.starVao = createVertexArray(gl);
    this.starBuffer = createBuffer(gl);
    this.starViewProjectionLoc = getUniformLocation(gl, this.starProgram, "u_view_projection");
    this.starTimeLoc = getUniformLocation(gl, this.starProgram, "u_time");
    this.configureStarBuffer();
    const starData = generateStarField();
    gl.bindBuffer(gl.ARRAY_BUFFER, this.starBuffer);
    gl.bufferData(gl.ARRAY_BUFFER, starData, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);

    // --- Trail lines ---
    this.trailProgram = createProgram(gl, TRAIL_VERTEX_SHADER, TRAIL_FRAGMENT_SHADER);
    this.trailVao = createVertexArray(gl);
    this.trailBuffer = createBuffer(gl);
    this.trailViewProjectionLoc = getUniformLocation(gl, this.trailProgram, "u_view_projection");
    this.trailPlayheadLoc = getUniformLocation(gl, this.trailProgram, "u_playhead");
    this.trailDecayLoc = getUniformLocation(gl, this.trailProgram, "u_trail_decay");
    this.trailHeatContrastLoc = getUniformLocation(gl, this.trailProgram, "u_heat_contrast");
    this.trailHeadGlowLoc = getUniformLocation(gl, this.trailProgram, "u_head_glow");
    this.trailAlphaScaleLoc = getUniformLocation(gl, this.trailProgram, "u_alpha_scale");
    this.trailGlowModeLoc = getUniformLocation(gl, this.trailProgram, "u_glow_mode");
    this.configureTrailBuffer();

    // --- Body points ---
    this.bodyProgram = createProgram(gl, BODY_VERTEX_SHADER, BODY_FRAGMENT_SHADER);
    this.bodyVao = createVertexArray(gl);
    this.bodyBuffer = createBuffer(gl);
    this.bodyViewProjectionLoc = getUniformLocation(gl, this.bodyProgram, "u_view_projection");
    this.bodyPlayheadLoc = getUniformLocation(gl, this.bodyProgram, "u_playhead");
    this.bodyHeadGlowLoc = getUniformLocation(gl, this.bodyProgram, "u_head_glow");
    this.bodyPointScaleLoc = getUniformLocation(gl, this.bodyProgram, "u_point_scale");
    this.bodyAlphaScaleLoc = getUniformLocation(gl, this.bodyProgram, "u_alpha_scale");
    this.bodyLayerLoc = getUniformLocation(gl, this.bodyProgram, "u_layer");
    this.bodyHeatContrastLoc = getUniformLocation(gl, this.bodyProgram, "u_heat_contrast");
    this.configureBodyBuffer();
  }

  setRenderVisuals(renderVisuals: RenderVisualsPayload): void {
    this.playbackSpeed = clamp(renderVisuals.playback_speed, 0.25, 4.0);
    this.trailDecay = clamp(renderVisuals.trail_decay, 0.05, 1.0);
    this.heatContrast = clamp(renderVisuals.heat_contrast, 0.5, 2.5);
    this.headGlow = clamp(renderVisuals.head_glow, 0.0, 2.0);
  }

  setScene(scene: NBodyScenePayload | null): void {
    if (!scene || scene.body_count === 0 || scene.sample_count < 2) {
      this.clear();
      return;
    }

    this.sampleCount = scene.sample_count;
    this.playbackDurationMs = clamp(scene.sample_count * 18, 8_000, 18_000);
    this.playbackStartedAt = performance.now() - this.playbackDurationMs * 0.68;

    const span = Math.max(scene.bounds.span, 1e-5);
    const worldScale = 32 / span;
    const center = scene.bounds.center;

    // Derive per-body velocity magnitudes from position deltas, normalized to [0,1]
    const velocities: Float64Array[] = [];
    for (let b = 0; b < scene.body_count; b += 1) {
      const vel = new Float64Array(scene.sample_count);
      for (let s = 0; s < scene.sample_count; s += 1) {
        const other = s === 0 ? 1 : s - 1;
        const curr = (s * scene.body_count + b) * 3;
        const ref = (other * scene.body_count + b) * 3;
        const dx = scene.positions[curr] - scene.positions[ref];
        const dy = scene.positions[curr + 1] - scene.positions[ref + 1];
        const dz = scene.positions[curr + 2] - scene.positions[ref + 2];
        vel[s] = Math.sqrt(dx * dx + dy * dy + dz * dz);
      }
      let minV = vel[0];
      let maxV = vel[0];
      for (let s = 1; s < scene.sample_count; s += 1) {
        if (vel[s] < minV) minV = vel[s];
        if (vel[s] > maxV) maxV = vel[s];
      }
      const range = maxV - minV;
      if (range > 1e-10) {
        for (let s = 0; s < scene.sample_count; s += 1) {
          vel[s] = (vel[s] - minV) / range;
        }
      } else {
        vel.fill(0.5);
      }
      velocities.push(vel);
    }

    const trailData: number[] = [];
    this.bodyPositions = [];
    this.bodyVelocities = velocities;
    this.bodyColors = [];
    this.bodySizes = [];

    for (let b = 0; b < scene.body_count; b += 1) {
      const [cr, cg, cb] = hexToRgb(scene.body_colors[b] ?? "#89b4fa");
      const size = scene.body_sizes[b] ?? 1.0;
      const bodyPositions = new Float32Array(scene.sample_count * 3);
      this.bodyColors.push([cr, cg, cb]);
      this.bodySizes.push(size);

      for (let s = 0; s < scene.sample_count; s += 1) {
        const base = (s * scene.body_count + b) * 3;
        const x = (scene.positions[base] - center[0]) * worldScale;
        const y = (scene.positions[base + 1] - center[1]) * worldScale;
        const z = (scene.positions[base + 2] - center[2]) * worldScale;
        const lifetime = scene.lifetimes[s] ?? 0;
        const v = velocities[b][s];
        const bodyBase = s * 3;
        bodyPositions[bodyBase] = x;
        bodyPositions[bodyBase + 1] = y;
        bodyPositions[bodyBase + 2] = z;

        if (s > 0) {
          const prevBase = ((s - 1) * scene.body_count + b) * 3;
          const px = (scene.positions[prevBase] - center[0]) * worldScale;
          const py = (scene.positions[prevBase + 1] - center[1]) * worldScale;
          const pz = (scene.positions[prevBase + 2] - center[2]) * worldScale;
          const prevLifetime = scene.lifetimes[s - 1] ?? 0;
          const pv = velocities[b][s - 1];

          // Trail: position(3) + color(3) + lifetime(1) + velocity(1)
          trailData.push(px, py, pz, cr, cg, cb, prevLifetime, pv);
          trailData.push(x, y, z, cr, cg, cb, lifetime, v);
        }
      }

      this.bodyPositions.push(bodyPositions);
    }

    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.trailBuffer);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, new Float32Array(trailData), this.gl.STATIC_DRAW);
    this.trailVertexCount = trailData.length / 8;

    this.bodyVertexCount = scene.body_count;
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, null);
  }

  clear(): void {
    this.trailVertexCount = 0;
    this.bodyVertexCount = 0;
    this.bodyPositions = [];
    this.bodyVelocities = [];
    this.bodyColors = [];
    this.bodySizes = [];
    this.sampleCount = 0;
    this.playbackStartedAt = 0;
  }

  draw(viewProjection: Float32Array): void {
    const gl = this.gl;

    // --- Star field (always visible in nbody mode) ---
    gl.depthMask(false);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE);
    gl.useProgram(this.starProgram);
    gl.uniformMatrix4fv(this.starViewProjectionLoc, false, viewProjection);
    gl.uniform1f(this.starTimeLoc, performance.now() * 0.001);
    gl.bindVertexArray(this.starVao);
    gl.drawArrays(gl.POINTS, 0, STAR_COUNT);
    gl.depthMask(true);

    if (this.trailVertexCount === 0 && this.bodyVertexCount === 0) {
      return;
    }

    const playhead = this.currentPlayhead();

    // --- Trail glow pass (additive, soft atmospheric haze) ---
    if (this.trailVertexCount > 0) {
      gl.depthMask(false);
      gl.blendFunc(gl.SRC_ALPHA, gl.ONE);
      gl.useProgram(this.trailProgram);
      gl.uniformMatrix4fv(this.trailViewProjectionLoc, false, viewProjection);
      gl.uniform1f(this.trailPlayheadLoc, playhead);
      gl.uniform1f(this.trailDecayLoc, this.trailDecay);
      gl.uniform1f(this.trailHeatContrastLoc, this.heatContrast);
      gl.uniform1f(this.trailHeadGlowLoc, this.headGlow);
      gl.uniform1f(this.trailAlphaScaleLoc, 0.08);
      gl.uniform1f(this.trailGlowModeLoc, 1.0);
      gl.bindVertexArray(this.trailVao);
      gl.drawArrays(gl.LINES, 0, this.trailVertexCount);

      // --- Trail core pass (standard blend, bright velocity-graded arcs) ---
      gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
      gl.uniform1f(this.trailAlphaScaleLoc, 0.72);
      gl.uniform1f(this.trailGlowModeLoc, 0.0);
      gl.drawArrays(gl.LINES, 0, this.trailVertexCount);
      gl.depthMask(true);
    }

    // --- Body rendering: 3-layer stellar compositing ---
    if (this.bodyVertexCount > 0) {
      this.updateBodyBuffer(playhead);
      gl.useProgram(this.bodyProgram);
      gl.uniformMatrix4fv(this.bodyViewProjectionLoc, false, viewProjection);
      gl.uniform1f(this.bodyPlayheadLoc, playhead);
      gl.uniform1f(this.bodyHeadGlowLoc, this.headGlow);
      gl.uniform1f(this.bodyHeatContrastLoc, this.heatContrast);
      gl.bindVertexArray(this.bodyVao);

      // Atmosphere: slightly larger than the physical body radius
      gl.blendFunc(gl.SRC_ALPHA, gl.ONE);
      gl.uniform1f(this.bodyPointScaleLoc, 1.8 + this.headGlow * 0.15);
      gl.uniform1f(this.bodyAlphaScaleLoc, 0.05);
      gl.uniform1f(this.bodyLayerLoc, 0.0);
      gl.drawArrays(gl.POINTS, 0, this.bodyVertexCount);

      // Rim glow: close to the disk edge
      gl.uniform1f(this.bodyPointScaleLoc, 1.28 + this.headGlow * 0.08);
      gl.uniform1f(this.bodyAlphaScaleLoc, 0.10);
      gl.uniform1f(this.bodyLayerLoc, 1.0);
      gl.drawArrays(gl.POINTS, 0, this.bodyVertexCount);

      // Core: actual visible body radius
      gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
      gl.uniform1f(this.bodyPointScaleLoc, 1.0);
      gl.uniform1f(this.bodyAlphaScaleLoc, 1.0);
      gl.uniform1f(this.bodyLayerLoc, 2.0);
      gl.drawArrays(gl.POINTS, 0, this.bodyVertexCount);

      gl.bindVertexArray(null);
    }
  }

  dispose(): void {
    this.gl.deleteBuffer(this.starBuffer);
    this.gl.deleteBuffer(this.trailBuffer);
    this.gl.deleteBuffer(this.bodyBuffer);
    this.gl.deleteVertexArray(this.starVao);
    this.gl.deleteVertexArray(this.trailVao);
    this.gl.deleteVertexArray(this.bodyVao);
    this.gl.deleteProgram(this.starProgram);
    this.gl.deleteProgram(this.trailProgram);
    this.gl.deleteProgram(this.bodyProgram);
  }

  /* ---- buffer layout configuration ---- */

  private configureStarBuffer(): void {
    const gl = this.gl;
    gl.bindVertexArray(this.starVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.starBuffer);
    // position(3) + brightness(1) + twinkleSpeed(1) + twinklePhase(1) + size(1) = 28 bytes
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 28, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 1, gl.FLOAT, false, 28, 12);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 1, gl.FLOAT, false, 28, 16);
    gl.enableVertexAttribArray(3);
    gl.vertexAttribPointer(3, 1, gl.FLOAT, false, 28, 20);
    gl.enableVertexAttribArray(4);
    gl.vertexAttribPointer(4, 1, gl.FLOAT, false, 28, 24);
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
  }

  private configureTrailBuffer(): void {
    const gl = this.gl;
    gl.bindVertexArray(this.trailVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.trailBuffer);
    // position(3) + bodyColor(3) + lifetime(1) + velocity(1) = 32 bytes
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 32, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 32, 12);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 1, gl.FLOAT, false, 32, 24);
    gl.enableVertexAttribArray(3);
    gl.vertexAttribPointer(3, 1, gl.FLOAT, false, 32, 28);
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
  }

  private configureBodyBuffer(): void {
    const gl = this.gl;
    gl.bindVertexArray(this.bodyVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.bodyBuffer);
    // position(3) + bodyColor(3) + lifetime(1) + size(1) + velocity(1) = 36 bytes
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 36, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 36, 12);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 1, gl.FLOAT, false, 36, 24);
    gl.enableVertexAttribArray(3);
    gl.vertexAttribPointer(3, 1, gl.FLOAT, false, 36, 28);
    gl.enableVertexAttribArray(4);
    gl.vertexAttribPointer(4, 1, gl.FLOAT, false, 36, 32);
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
  }

  private updateBodyBuffer(playhead: number): void {
    if (this.bodyVertexCount === 0 || this.sampleCount < 2) {
      return;
    }

    const samplePosition = playhead * (this.sampleCount - 1);
    const sampleIndex = Math.floor(samplePosition);
    const nextIndex = Math.min(sampleIndex + 1, this.sampleCount - 1);
    const sampleT = samplePosition - sampleIndex;
    const bodyData: number[] = [];

    for (let bodyIndex = 0; bodyIndex < this.bodyVertexCount; bodyIndex += 1) {
      const positions = this.bodyPositions[bodyIndex];
      const color = this.bodyColors[bodyIndex] ?? [0.65, 0.72, 0.98];
      const size = this.bodySizes[bodyIndex] ?? 1.0;
      const velocities = this.bodyVelocities[bodyIndex];
      const base = sampleIndex * 3;
      const nextBase = nextIndex * 3;

      const x = positions[base] + (positions[nextBase] - positions[base]) * sampleT;
      const y = positions[base + 1] + (positions[nextBase + 1] - positions[base + 1]) * sampleT;
      const z = positions[base + 2] + (positions[nextBase + 2] - positions[base + 2]) * sampleT;
      const velocity =
        velocities[sampleIndex] + (velocities[nextIndex] - velocities[sampleIndex]) * sampleT;

      bodyData.push(x, y, z, color[0], color[1], color[2], playhead, size, velocity);
    }

    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.bodyBuffer);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, new Float32Array(bodyData), this.gl.DYNAMIC_DRAW);
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, null);
  }

  private currentPlayhead(): number {
    if (this.playbackStartedAt === 0 || this.sampleCount < 2) {
      return 1.0;
    }

    const elapsed = (performance.now() - this.playbackStartedAt) * this.playbackSpeed;
    const loopDuration = this.playbackDurationMs + this.holdMs;
    const loopPosition = elapsed % loopDuration;
    if (loopPosition >= this.playbackDurationMs) {
      return 1.0;
    }
    return clamp(loopPosition / this.playbackDurationMs, 0, 1);
  }
}
