export interface OverlayPayload {
  field_type?: "Speed" | "Divergence" | "Energy";
  colormap: string;
  opacity: number;
  resolution: number;
}

export type NBodyBodyClass = "star" | "rocky" | "ice" | "gas_giant";

export interface NBodyBodyPayload {
  name: string;
  body_class: NBodyBodyClass;
  color: string;
  mass: number;
  position: [number, number, number];
  velocity: [number, number, number];
}

export interface NBodyConfigPayload {
  template_id: string;
  g: number;
  softening: number;
  dt: number;
  step_count: number;
  sample_stride: number;
  bodies: NBodyBodyPayload[];
}

export interface NBodyMetricsPayload {
  simulated_time: number;
  step_count: number;
  sampled_steps: number;
  energy_drift: number | null;
  center_of_mass_drift: number | null;
  min_pair_distance: number | null;
  wall_time_ms: number;
}

export interface NBodySimulationResultPayload {
  body_names: string[];
  body_classes: NBodyBodyClass[];
  body_colors: string[];
  body_masses: number[];
  sample_count: number;
  body_count: number;
  times: number[];
  positions: number[];
  metrics: NBodyMetricsPayload;
}

export interface NBodyScenePayload {
  positions: number[];
  lifetimes: number[];
  body_count: number;
  sample_count: number;
  body_colors: string[];
  body_sizes: number[];
  bounds: TrajectoryBounds;
}

export interface RenderVisualsPayload {
  visualization_mode: "trajectory" | "swarm";
  swarm_particle_count: number;
  playback_speed: number;
  trail_decay: number;
  heat_contrast: number;
  head_glow: number;
}

export interface TrajectoryBounds {
  min: [number, number, number];
  max: [number, number, number];
  center: [number, number, number];
  span: number;
}

export type RenderStatus =
  | "idle"
  | "running"
  | "paused"
  | "recomputing"
  | "max-steps"
  | "diverged"
  | "invalid-params"
  | "unsupported";
