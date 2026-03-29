use serde::{Deserialize, Serialize};

pub use ode_core::solver::{
    RunResult, SimCompletionStatus, SimMetrics, SolverConfig, SolverMethod,
};
use ode_core::types::{StateVec, MAX_RENDER_POINTS};

pub fn default_render_particle_count() -> usize {
    MAX_RENDER_POINTS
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
    pub camera_preset: Option<String>,
    pub overlay: Option<OverlaySpec>,
}
