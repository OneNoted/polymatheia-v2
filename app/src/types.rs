use serde::{Deserialize, Serialize};

pub use ode_core::solver::{
    RunResult, SimCompletionStatus, SimMetrics, SolverConfig, SolverMethod,
};
use ode_core::types::{StateVec, MAX_RENDER_POINTS};

pub fn default_render_particle_count() -> usize {
    MAX_RENDER_POINTS
}

fn default_playback_speed() -> f32 {
    1.0
}

fn default_visualization_mode() -> VisualizationMode {
    VisualizationMode::Trajectory
}

fn default_swarm_particle_count() -> usize {
    96
}

fn default_trail_decay() -> f32 {
    0.72
}

fn default_heat_contrast() -> f32 {
    1.1
}

fn default_head_glow() -> f32 {
    1.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VisualizationMode {
    Trajectory,
    Swarm,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RenderVisuals {
    #[serde(default = "default_visualization_mode")]
    pub visualization_mode: VisualizationMode,
    #[serde(default = "default_swarm_particle_count")]
    pub swarm_particle_count: usize,
    #[serde(default = "default_playback_speed")]
    pub playback_speed: f32,
    #[serde(default = "default_trail_decay")]
    pub trail_decay: f32,
    #[serde(default = "default_heat_contrast")]
    pub heat_contrast: f32,
    #[serde(default = "default_head_glow")]
    pub head_glow: f32,
}

impl Default for RenderVisuals {
    fn default() -> Self {
        Self {
            visualization_mode: default_visualization_mode(),
            swarm_particle_count: default_swarm_particle_count(),
            playback_speed: default_playback_speed(),
            trail_decay: default_trail_decay(),
            heat_contrast: default_heat_contrast(),
            head_glow: default_head_glow(),
        }
    }
}

/// Scalar field overlay type
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum OverlayFieldType {
    Speed,
    Divergence,
    Energy,
}

/// Configuration for the scalar field overlay
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OverlaySpec {
    pub field_type: OverlayFieldType,
    pub colormap: String,
    pub opacity: f32,
    pub resolution: u32,
}

impl Default for OverlaySpec {
    fn default() -> Self {
        Self {
            field_type: OverlayFieldType::Speed,
            colormap: "viridis".to_string(),
            opacity: 0.3,
            resolution: 64,
        }
    }
}

/// Full experiment state for URL sharing
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShareState {
    pub version: u8,
    pub system_id: String,
    pub params: Vec<f64>,
    pub initial: StateVec,
    pub solver: SolverConfig,
    #[serde(default)]
    pub render_tail_time: f64,
    #[serde(default = "default_render_particle_count")]
    pub render_particle_count: usize,
    #[serde(default)]
    pub render_visuals: RenderVisuals,
    pub camera_preset: Option<String>,
    pub overlay: Option<OverlaySpec>,
}
