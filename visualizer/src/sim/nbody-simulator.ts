import type { NBodyConfigPayload, NBodySimulationResultPayload } from "../types";

const MAX_BODIES = 6;
const BODY_STRIDE_FLOATS = 12;
const PADDED_VEC4_FLOATS = 4;

const COMPUTE_SHADER = /* wgsl */ `
const MAX_BODIES: u32 = 6u;

struct BodyState {
  position: vec4f,
  velocity: vec4f,
  meta: vec4f,
}

struct InitialStateBuffer {
  values: array<BodyState, MAX_BODIES>,
}

struct HistoryBuffer {
  values: array<vec4f>,
}

struct SimConfig {
  body_count: u32,
  step_count: u32,
  sample_stride: u32,
  sample_count: u32,
  dt: f32,
  g: f32,
  softening: f32,
  _padding: f32,
}

@group(0) @binding(0) var<storage, read> initial_states: InitialStateBuffer;
@group(0) @binding(1) var<storage, read_write> history_positions: HistoryBuffer;
@group(0) @binding(2) var<storage, read_write> history_velocities: HistoryBuffer;
@group(0) @binding(3) var<uniform> config: SimConfig;

var<workgroup> positions: array<vec4f, MAX_BODIES>;
var<workgroup> velocities: array<vec4f, MAX_BODIES>;
var<workgroup> masses: array<f32, MAX_BODIES>;
var<workgroup> next_positions: array<vec4f, MAX_BODIES>;
var<workgroup> half_velocities: array<vec4f, MAX_BODIES>;
var<workgroup> accel0: array<vec4f, MAX_BODIES>;
var<workgroup> accel1: array<vec4f, MAX_BODIES>;

fn compute_acceleration(index: u32, use_next: bool) -> vec3f {
  let self_position = select(positions[index], next_positions[index], use_next).xyz;
  var acceleration = vec3f(0.0, 0.0, 0.0);
  for (var other_index: u32 = 0u; other_index < config.body_count; other_index = other_index + 1u) {
    if (other_index == index) {
      continue;
    }
    let other_position = select(positions[other_index], next_positions[other_index], use_next).xyz;
    let delta = other_position - self_position;
    let distance_sq = max(dot(delta, delta) + config.softening * config.softening, 1e-6);
    let inv_distance = inverseSqrt(distance_sq);
    let inv_distance_cubed = inv_distance * inv_distance * inv_distance;
    acceleration = acceleration + config.g * masses[other_index] * delta * inv_distance_cubed;
  }
  return acceleration;
}

@compute @workgroup_size(MAX_BODIES)
fn main(@builtin(local_invocation_id) local_id: vec3u) {
  let index = local_id.x;
  let active = index < config.body_count;

  if (active) {
    positions[index] = initial_states.values[index].position;
    velocities[index] = initial_states.values[index].velocity;
    masses[index] = initial_states.values[index].meta.x;
    history_positions.values[index] = positions[index];
    history_velocities.values[index] = velocities[index];
  }

  workgroupBarrier();

  var step: u32 = 0u;
  var sampled: u32 = 1u;

  loop {
    if (step >= config.step_count) {
      break;
    }

    if (active) {
      accel0[index] = vec4f(compute_acceleration(index, false), 0.0);
    }
    workgroupBarrier();

    if (active) {
      let vel_half = velocities[index].xyz + 0.5 * config.dt * accel0[index].xyz;
      let pos_next = positions[index].xyz + config.dt * vel_half;
      next_positions[index] = vec4f(pos_next, 0.0);
      half_velocities[index] = vec4f(vel_half, 0.0);
    }
    workgroupBarrier();

    if (active) {
      accel1[index] = vec4f(compute_acceleration(index, true), 0.0);
    }
    workgroupBarrier();

    if (active) {
      let vel_next = half_velocities[index].xyz + 0.5 * config.dt * accel1[index].xyz;
      positions[index] = next_positions[index];
      velocities[index] = vec4f(vel_next, 0.0);
    }
    workgroupBarrier();

    step = step + 1u;

    if (step % config.sample_stride == 0u) {
      if (active && sampled < config.sample_count) {
        let sample_base = sampled * MAX_BODIES + index;
        history_positions.values[sample_base] = positions[index];
        history_velocities.values[sample_base] = velocities[index];
      }
      sampled = min(sampled + 1u, config.sample_count);
    }
    workgroupBarrier();
  }

  if (config.step_count % config.sample_stride != 0u && active) {
    let final_base = (config.sample_count - 1u) * MAX_BODIES + index;
    history_positions.values[final_base] = positions[index];
    history_velocities.values[final_base] = velocities[index];
  }
}
`;

type NavigatorWithGpu = Navigator & { gpu?: GPU };

let devicePromise: Promise<GPUDevice | null> | null = null;
let pipelinePromise: Promise<GPUComputePipeline | null> | null = null;

export function isWebGpuSupported(): boolean {
  return Boolean((navigator as NavigatorWithGpu).gpu);
}

async function getDevice(): Promise<GPUDevice | null> {
  if (!isWebGpuSupported()) {
    return null;
  }

  if (!devicePromise) {
    devicePromise = (async () => {
      const gpu = (navigator as NavigatorWithGpu).gpu;
      const adapter = await gpu?.requestAdapter({
        powerPreference: "high-performance",
      });
      if (!adapter) {
        return null;
      }
      return adapter.requestDevice();
    })();
  }

  return devicePromise;
}

async function getPipeline(device: GPUDevice): Promise<GPUComputePipeline | null> {
  if (!pipelinePromise) {
    pipelinePromise = (async () => {
      const shaderModule = device.createShaderModule({ code: COMPUTE_SHADER });
      const compilationInfo = await shaderModule.getCompilationInfo();
      const errors = compilationInfo.messages.filter((message) => message.type === "error");
      if (errors.length > 0) {
        throw new Error(errors.map((error) => error.message).join("\n"));
      }

      return device.createComputePipeline({
        layout: "auto",
        compute: {
          module: shaderModule,
          entryPoint: "main",
        },
      });
    })();
  }

  return pipelinePromise;
}

function ceilDiv(a: number, b: number): number {
  return Math.floor((a + b - 1) / b);
}

function buildInitialState(config: NBodyConfigPayload): Float32Array {
  const buffer = new Float32Array(MAX_BODIES * BODY_STRIDE_FLOATS);
  for (let index = 0; index < config.bodies.length; index += 1) {
    const body = config.bodies[index];
    const base = index * BODY_STRIDE_FLOATS;
    buffer[base + 0] = body.position[0];
    buffer[base + 1] = body.position[1];
    buffer[base + 2] = body.position[2];
    buffer[base + 3] = 0;
    buffer[base + 4] = body.velocity[0];
    buffer[base + 5] = body.velocity[1];
    buffer[base + 6] = body.velocity[2];
    buffer[base + 7] = 0;
    buffer[base + 8] = body.mass;
  }
  return buffer;
}

function buildUniforms(config: NBodyConfigPayload, sampleCount: number): ArrayBuffer {
  const buffer = new ArrayBuffer(32);
  const ints = new Uint32Array(buffer, 0, 4);
  ints[0] = config.bodies.length;
  ints[1] = config.step_count;
  ints[2] = config.sample_stride;
  ints[3] = sampleCount;

  const floats = new Float32Array(buffer, 16, 4);
  floats[0] = config.dt;
  floats[1] = config.g;
  floats[2] = config.softening;
  floats[3] = 0;

  return buffer;
}

function createReadbackBuffer(device: GPUDevice, size: number): GPUBuffer {
  return device.createBuffer({
    size,
    usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ,
  });
}

function sampleTimeFor(index: number, config: NBodyConfigPayload): number {
  if (index === 0) {
    return 0;
  }

  const stepIndex = Math.min(index * config.sample_stride, config.step_count);
  return stepIndex * config.dt;
}

function vecDistance(a: [number, number, number], b: [number, number, number]): number {
  const dx = a[0] - b[0];
  const dy = a[1] - b[1];
  const dz = a[2] - b[2];
  return Math.hypot(dx, dy, dz);
}

function extractVec3(
  data: Float32Array,
  sampleIndex: number,
  bodyIndex: number,
): [number, number, number] {
  const base = (sampleIndex * MAX_BODIES + bodyIndex) * PADDED_VEC4_FLOATS;
  return [data[base + 0], data[base + 1], data[base + 2]];
}

function barycenter(
  positions: Float32Array,
  masses: number[],
  sampleIndex: number,
): [number, number, number] {
  let totalMass = 0;
  let x = 0;
  let y = 0;
  let z = 0;

  for (let bodyIndex = 0; bodyIndex < masses.length; bodyIndex += 1) {
    const mass = masses[bodyIndex];
    const [px, py, pz] = extractVec3(positions, sampleIndex, bodyIndex);
    totalMass += mass;
    x += px * mass;
    y += py * mass;
    z += pz * mass;
  }

  const safeMass = Math.max(totalMass, 1e-6);
  return [x / safeMass, y / safeMass, z / safeMass];
}

function totalEnergy(
  positions: Float32Array,
  velocities: Float32Array,
  masses: number[],
  g: number,
  softening: number,
  sampleIndex: number,
): number {
  let kinetic = 0;
  let potential = 0;

  for (let i = 0; i < masses.length; i += 1) {
    const [vx, vy, vz] = extractVec3(velocities, sampleIndex, i);
    kinetic += 0.5 * masses[i] * (vx * vx + vy * vy + vz * vz);

    for (let j = i + 1; j < masses.length; j += 1) {
      const pi = extractVec3(positions, sampleIndex, i);
      const pj = extractVec3(positions, sampleIndex, j);
      const dx = pj[0] - pi[0];
      const dy = pj[1] - pi[1];
      const dz = pj[2] - pi[2];
      const distance = Math.sqrt(dx * dx + dy * dy + dz * dz + softening * softening);
      potential -= (g * masses[i] * masses[j]) / Math.max(distance, 1e-6);
    }
  }

  return kinetic + potential;
}

function computeMetrics(
  config: NBodyConfigPayload,
  positions: Float32Array,
  velocities: Float32Array,
  sampleCount: number,
  wallTimeMs: number,
) {
  const masses = config.bodies.map((body) => body.mass);
  const initialEnergy = totalEnergy(positions, velocities, masses, config.g, config.softening, 0);
  const finalEnergy = totalEnergy(
    positions,
    velocities,
    masses,
    config.g,
    config.softening,
    sampleCount - 1,
  );
  const initialCenter = barycenter(positions, masses, 0);
  const finalCenter = barycenter(positions, masses, sampleCount - 1);

  let minPairDistance = Number.POSITIVE_INFINITY;
  for (let sampleIndex = 0; sampleIndex < sampleCount; sampleIndex += 1) {
    for (let i = 0; i < masses.length; i += 1) {
      for (let j = i + 1; j < masses.length; j += 1) {
        const distance = vecDistance(
          extractVec3(positions, sampleIndex, i),
          extractVec3(positions, sampleIndex, j),
        );
        minPairDistance = Math.min(minPairDistance, distance);
      }
    }
  }

  return {
    simulated_time: config.step_count * config.dt,
    step_count: config.step_count,
    sampled_steps: sampleCount,
    energy_drift: Math.abs(finalEnergy - initialEnergy) / Math.max(1e-6, Math.abs(initialEnergy)),
    center_of_mass_drift: vecDistance(initialCenter, finalCenter),
    min_pair_distance: Number.isFinite(minPairDistance) ? minPairDistance : null,
    wall_time_ms: wallTimeMs,
  };
}

function flattenPositions(
  config: NBodyConfigPayload,
  positions: Float32Array,
  sampleCount: number,
): number[] {
  const flattened: number[] = [];
  for (let sampleIndex = 0; sampleIndex < sampleCount; sampleIndex += 1) {
    for (let bodyIndex = 0; bodyIndex < config.bodies.length; bodyIndex += 1) {
      const [x, y, z] = extractVec3(positions, sampleIndex, bodyIndex);
      flattened.push(x, y, z);
    }
  }
  return flattened;
}

function formatErrorMessage(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }
  if (typeof error === "string") {
    return error;
  }
  try {
    return JSON.stringify(error);
  } catch {
    return String(error);
  }
}

export async function simulateNBody(
  config: NBodyConfigPayload,
): Promise<NBodySimulationResultPayload> {
  try {
    return await simulateNBodyGpu(config);
  } catch (error) {
    console.warn(
      `[polymatheia] WebGPU N-body simulation failed, falling back to CPU: ${formatErrorMessage(error)}`,
    );
    return simulateNBodyCpu(config);
  }
}

async function simulateNBodyGpu(
  config: NBodyConfigPayload,
): Promise<NBodySimulationResultPayload> {
  if (config.bodies.length < 2 || config.bodies.length > MAX_BODIES) {
    throw new Error(`Celestial mode supports 2-${MAX_BODIES} bodies`);
  }

  const device = await getDevice();
  if (!device) {
    throw new Error("WebGPU is not available in this browser");
  }

  const pipeline = await getPipeline(device);
  if (!pipeline) {
    throw new Error("Could not initialize the WebGPU compute pipeline");
  }

  const sampleCount = ceilDiv(config.step_count, config.sample_stride) + 1;
  const historyByteLength = sampleCount * MAX_BODIES * PADDED_VEC4_FLOATS * Float32Array.BYTES_PER_ELEMENT;
  const startedAt = performance.now();

  const initialState = buildInitialState(config);
  const uniformBytes = buildUniforms(config, sampleCount);

  const initialBuffer = device.createBuffer({
    size: initialState.byteLength,
    usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST,
  });
  const historyPositionsBuffer = device.createBuffer({
    size: historyByteLength,
    usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC,
  });
  const historyVelocitiesBuffer = device.createBuffer({
    size: historyByteLength,
    usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC,
  });
  const uniformBuffer = device.createBuffer({
    size: uniformBytes.byteLength,
    usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
  });

  const positionsReadback = createReadbackBuffer(device, historyByteLength);
  const velocitiesReadback = createReadbackBuffer(device, historyByteLength);

  device.queue.writeBuffer(
    initialBuffer,
    0,
    initialState.buffer as ArrayBuffer,
    initialState.byteOffset,
    initialState.byteLength,
  );
  device.queue.writeBuffer(uniformBuffer, 0, uniformBytes);

  const bindGroup = device.createBindGroup({
    layout: pipeline.getBindGroupLayout(0),
    entries: [
      { binding: 0, resource: { buffer: initialBuffer } },
      { binding: 1, resource: { buffer: historyPositionsBuffer } },
      { binding: 2, resource: { buffer: historyVelocitiesBuffer } },
      { binding: 3, resource: { buffer: uniformBuffer } },
    ],
  });

  device.pushErrorScope("validation");
  device.pushErrorScope("internal");

  const encoder = device.createCommandEncoder();
  const pass = encoder.beginComputePass();
  pass.setPipeline(pipeline);
  pass.setBindGroup(0, bindGroup);
  pass.dispatchWorkgroups(1);
  pass.end();

  encoder.copyBufferToBuffer(historyPositionsBuffer, 0, positionsReadback, 0, historyByteLength);
  encoder.copyBufferToBuffer(historyVelocitiesBuffer, 0, velocitiesReadback, 0, historyByteLength);
  device.queue.submit([encoder.finish()]);
  await device.queue.onSubmittedWorkDone();

  const internalError = await device.popErrorScope();
  const validationError = await device.popErrorScope();
  if (internalError) {
    throw new Error(internalError.message);
  }
  if (validationError) {
    throw new Error(validationError.message);
  }

  await positionsReadback.mapAsync(GPUMapMode.READ);
  await velocitiesReadback.mapAsync(GPUMapMode.READ);

  const positions = new Float32Array(positionsReadback.getMappedRange().slice(0));
  const velocities = new Float32Array(velocitiesReadback.getMappedRange().slice(0));

  positionsReadback.unmap();
  velocitiesReadback.unmap();

  initialBuffer.destroy();
  historyPositionsBuffer.destroy();
  historyVelocitiesBuffer.destroy();
  uniformBuffer.destroy();
  positionsReadback.destroy();
  velocitiesReadback.destroy();

  const times = Array.from({ length: sampleCount }, (_, index) => sampleTimeFor(index, config));
  const flattenedPositions = flattenPositions(config, positions, sampleCount);
  const metrics = computeMetrics(
    config,
    positions,
    velocities,
    sampleCount,
    performance.now() - startedAt,
  );

  return {
    body_names: config.bodies.map((body) => body.name),
    body_classes: config.bodies.map((body) => body.body_class),
    body_colors: config.bodies.map((body) => body.color),
    body_masses: config.bodies.map((body) => body.mass),
    sample_count: sampleCount,
    body_count: config.bodies.length,
    times,
    positions: flattenedPositions,
    metrics,
  };
}

function simulateNBodyCpu(config: NBodyConfigPayload): NBodySimulationResultPayload {
  if (config.bodies.length < 2 || config.bodies.length > MAX_BODIES) {
    throw new Error(`Celestial mode supports 2-${MAX_BODIES} bodies`);
  }

  const bodyCount = config.bodies.length;
  const sampleCount = ceilDiv(config.step_count, config.sample_stride) + 1;
  const startedAt = performance.now();

  let positions = config.bodies.map((body) => [...body.position] as [number, number, number]);
  let velocities = config.bodies.map((body) => [...body.velocity] as [number, number, number]);

  const historyPositions = new Float32Array(sampleCount * MAX_BODIES * PADDED_VEC4_FLOATS);
  const historyVelocities = new Float32Array(sampleCount * MAX_BODIES * PADDED_VEC4_FLOATS);

  const writeSample = (sampleIndex: number) => {
    for (let bodyIndex = 0; bodyIndex < bodyCount; bodyIndex += 1) {
      const historyBase = (sampleIndex * MAX_BODIES + bodyIndex) * PADDED_VEC4_FLOATS;
      const position = positions[bodyIndex];
      const velocity = velocities[bodyIndex];
      historyPositions[historyBase + 0] = position[0];
      historyPositions[historyBase + 1] = position[1];
      historyPositions[historyBase + 2] = position[2];
      historyVelocities[historyBase + 0] = velocity[0];
      historyVelocities[historyBase + 1] = velocity[1];
      historyVelocities[historyBase + 2] = velocity[2];
    }
  };

  const computeAcceleration = (sourcePositions: [number, number, number][]) => {
    return sourcePositions.map((position, index) => {
      let ax = 0;
      let ay = 0;
      let az = 0;
      for (let otherIndex = 0; otherIndex < bodyCount; otherIndex += 1) {
        if (otherIndex === index) {
          continue;
        }
        const other = sourcePositions[otherIndex];
        const dx = other[0] - position[0];
        const dy = other[1] - position[1];
        const dz = other[2] - position[2];
        const distanceSq =
          dx * dx + dy * dy + dz * dz + config.softening * config.softening;
        const invDistance = 1 / Math.sqrt(Math.max(distanceSq, 1e-6));
        const invDistanceCubed = invDistance * invDistance * invDistance;
        const scale = config.g * config.bodies[otherIndex].mass * invDistanceCubed;
        ax += dx * scale;
        ay += dy * scale;
        az += dz * scale;
      }
      return [ax, ay, az] as [number, number, number];
    });
  };

  writeSample(0);
  let sampled = 1;

  for (let step = 0; step < config.step_count; step += 1) {
    const accel0 = computeAcceleration(positions);
    const halfVelocities = velocities.map((velocity, index) => [
      velocity[0] + 0.5 * config.dt * accel0[index][0],
      velocity[1] + 0.5 * config.dt * accel0[index][1],
      velocity[2] + 0.5 * config.dt * accel0[index][2],
    ] as [number, number, number]);

    const nextPositions = positions.map((position, index) => [
      position[0] + config.dt * halfVelocities[index][0],
      position[1] + config.dt * halfVelocities[index][1],
      position[2] + config.dt * halfVelocities[index][2],
    ] as [number, number, number]);

    const accel1 = computeAcceleration(nextPositions);
    velocities = halfVelocities.map((velocity, index) => [
      velocity[0] + 0.5 * config.dt * accel1[index][0],
      velocity[1] + 0.5 * config.dt * accel1[index][1],
      velocity[2] + 0.5 * config.dt * accel1[index][2],
    ] as [number, number, number]);
    positions = nextPositions;

    if ((step + 1) % config.sample_stride === 0 && sampled < sampleCount) {
      writeSample(sampled);
      sampled += 1;
    }
  }

  if (sampled < sampleCount) {
    writeSample(sampleCount - 1);
  }

  const times = Array.from({ length: sampleCount }, (_, index) => sampleTimeFor(index, config));
  const flattenedPositions = flattenPositions(config, historyPositions, sampleCount);
  const metrics = computeMetrics(
    config,
    historyPositions,
    historyVelocities,
    sampleCount,
    performance.now() - startedAt,
  );

  return {
    body_names: config.bodies.map((body) => body.name),
    body_classes: config.bodies.map((body) => body.body_class),
    body_colors: config.bodies.map((body) => body.color),
    body_masses: config.bodies.map((body) => body.mass),
    sample_count: sampleCount,
    body_count: bodyCount,
    times,
    positions: flattenedPositions,
    metrics,
  };
}
