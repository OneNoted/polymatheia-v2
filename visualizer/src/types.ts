export interface OverlayPayload {
  field_type?: "Speed" | "Divergence" | "Energy";
  colormap: string;
  opacity: number;
  resolution: number;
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
  | "invalid-params";
