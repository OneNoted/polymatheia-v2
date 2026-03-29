use serde::{Deserialize, Serialize};

use crate::nbody::{
    default_body, default_nbody_config, render_radius_for_body, MAX_NBODY_BODIES, MIN_NBODY_BODIES,
    N_BODY_CUSTOM_TEMPLATE_ID,
};

pub use ode_core::solver::{
    RunResult, SimCompletionStatus, SimMetrics, SolverConfig, SolverMethod,
};
use ode_core::types::{StateVec, TrajectoryBounds, MAX_RENDER_POINTS};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NBodyBodyClass {
    Star,
    Rocky,
    Ice,
    GasGiant,
}

impl NBodyBodyClass {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Star => "star",
            Self::Rocky => "rocky",
            Self::Ice => "ice",
            Self::GasGiant => "gas_giant",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Star => "Star",
            Self::Rocky => "Rocky",
            Self::Ice => "Ice",
            Self::GasGiant => "Gas Giant",
        }
    }
}

fn default_nbody_body_class() -> NBodyBodyClass {
    NBodyBodyClass::Rocky
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NBodyBody {
    pub name: String,
    #[serde(default = "default_nbody_body_class")]
    pub body_class: NBodyBodyClass,
    pub color: String,
    pub mass: f64,
    pub position: [f64; 3],
    pub velocity: [f64; 3],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NBodyConfig {
    pub template_id: String,
    pub g: f64,
    pub softening: f64,
    pub dt: f64,
    pub step_count: usize,
    pub sample_stride: usize,
    pub bodies: Vec<NBodyBody>,
}

impl Default for NBodyConfig {
    fn default() -> Self {
        default_nbody_config()
    }
}

impl NBodyConfig {
    pub fn validate(&self) -> Result<(), String> {
        if !(MIN_NBODY_BODIES..=MAX_NBODY_BODIES).contains(&self.bodies.len()) {
            return Err(format!(
                "Celestial mode supports {}-{} bodies",
                MIN_NBODY_BODIES, MAX_NBODY_BODIES
            ));
        }

        if !self.g.is_finite() || self.g <= 0.0 {
            return Err("Gravity constant must be positive".to_string());
        }

        if !self.softening.is_finite() || self.softening < 0.0 {
            return Err("Softening must be zero or positive".to_string());
        }

        if !self.dt.is_finite() || self.dt <= 0.0 {
            return Err("dt must be positive".to_string());
        }

        if self.step_count == 0 {
            return Err("Step count must be at least 1".to_string());
        }

        if self.sample_stride == 0 {
            return Err("Sample stride must be at least 1".to_string());
        }

        for (index, body) in self.bodies.iter().enumerate() {
            if body.name.trim().is_empty() {
                return Err(format!("Body {} needs a name", index + 1));
            }
            if !body.mass.is_finite() || body.mass <= 0.0 {
                return Err(format!("Body {} mass must be positive", index + 1));
            }
            if !body.position.iter().all(|value| value.is_finite()) {
                return Err(format!("Body {} position must be finite", index + 1));
            }
            if !body.velocity.iter().all(|value| value.is_finite()) {
                return Err(format!("Body {} velocity must be finite", index + 1));
            }
        }

        Ok(())
    }

    pub fn mark_custom(&mut self) {
        self.template_id = N_BODY_CUSTOM_TEMPLATE_ID.to_string();
    }

    pub fn add_body(&mut self) {
        if self.bodies.len() < MAX_NBODY_BODIES {
            self.bodies.push(default_body(self.bodies.len()));
            self.mark_custom();
        }
    }

    pub fn remove_body(&mut self, index: usize) {
        if self.bodies.len() > MIN_NBODY_BODIES && index < self.bodies.len() {
            self.bodies.remove(index);
            self.mark_custom();
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NBodyMetrics {
    pub simulated_time: f64,
    pub step_count: usize,
    pub sampled_steps: usize,
    pub energy_drift: Option<f64>,
    pub center_of_mass_drift: Option<f64>,
    pub min_pair_distance: Option<f64>,
    pub wall_time_ms: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NBodyRunResult {
    pub body_names: Vec<String>,
    pub body_classes: Vec<NBodyBodyClass>,
    pub body_colors: Vec<String>,
    pub body_masses: Vec<f64>,
    pub sample_count: usize,
    pub body_count: usize,
    pub times: Vec<f64>,
    pub positions: Vec<f32>,
    pub metrics: NBodyMetrics,
}

impl NBodyRunResult {
    pub fn validate(&self) -> Result<(), String> {
        if self.body_count == 0 || self.sample_count == 0 {
            return Err("N-body result is empty".to_string());
        }

        if self.body_names.len() != self.body_count
            || self.body_classes.len() != self.body_count
            || self.body_colors.len() != self.body_count
            || self.body_masses.len() != self.body_count
        {
            return Err("N-body metadata count mismatch".to_string());
        }

        if self.times.len() != self.sample_count {
            return Err("N-body time axis length mismatch".to_string());
        }

        if self.positions.len() != self.sample_count * self.body_count * 3 {
            return Err("N-body position buffer length mismatch".to_string());
        }

        if !self.positions.iter().all(|value| value.is_finite()) {
            return Err("N-body position buffer contains non-finite values".to_string());
        }

        Ok(())
    }

    pub fn pack_for_render(&self) -> NBodyRenderPayload {
        let bounds = bounds_from_positions(&self.positions);
        let start_t = self.times.first().copied().unwrap_or(0.0);
        let end_t = self.times.last().copied().unwrap_or(start_t);
        let duration = (end_t - start_t).max(1e-6);
        let lifetimes = self
            .times
            .iter()
            .map(|time| ((*time - start_t) / duration).clamp(0.0, 1.0) as f32)
            .collect::<Vec<_>>();
        let body_sizes = self
            .body_masses
            .iter()
            .zip(self.body_classes.iter())
            .map(|(mass, body_class)| render_radius_for_body(body_class, *mass))
            .collect::<Vec<_>>();

        NBodyRenderPayload {
            positions: self.positions.clone(),
            lifetimes,
            body_count: self.body_count,
            sample_count: self.sample_count,
            body_colors: self.body_colors.clone(),
            body_sizes,
            bounds,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NBodyRenderPayload {
    pub positions: Vec<f32>,
    pub lifetimes: Vec<f32>,
    pub body_count: usize,
    pub sample_count: usize,
    pub body_colors: Vec<String>,
    pub body_sizes: Vec<f32>,
    pub bounds: TrajectoryBounds,
}

fn bounds_from_positions(positions: &[f32]) -> TrajectoryBounds {
    if positions.is_empty() {
        return TrajectoryBounds::default();
    }

    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for chunk in positions.chunks_exact(3) {
        for axis in 0..3 {
            min[axis] = min[axis].min(chunk[axis]);
            max[axis] = max[axis].max(chunk[axis]);
        }
    }

    let center = [
        (min[0] + max[0]) * 0.5,
        (min[1] + max[1]) * 0.5,
        (min[2] + max[2]) * 0.5,
    ];
    let span = (max[0] - min[0]).max(max[1] - min[1]).max(max[2] - min[2]);

    TrajectoryBounds {
        min,
        max,
        center,
        span,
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
    #[serde(default)]
    pub params: Vec<f64>,
    #[serde(default)]
    pub initial: StateVec,
    #[serde(default)]
    pub solver: SolverConfig,
    #[serde(default)]
    pub render_tail_time: f64,
    #[serde(default = "default_render_particle_count")]
    pub render_particle_count: usize,
    #[serde(default)]
    pub render_visuals: RenderVisuals,
    pub camera_preset: Option<String>,
    pub overlay: Option<OverlaySpec>,
    #[serde(default)]
    pub nbody: Option<NBodyConfig>,
}

#[cfg(test)]
mod tests {
    use super::{NBodyBodyClass, NBodyConfig, NBodyRunResult, ShareState, SolverConfig};

    #[test]
    fn nbody_config_rejects_invalid_body_count() {
        let mut config = NBodyConfig::default();
        config.bodies.truncate(1);

        let error = config
            .validate()
            .expect_err("single-body configs should be rejected");
        assert!(error.contains("supports 2-6 bodies"));
    }

    #[test]
    fn nbody_result_validation_checks_buffer_lengths() {
        let result = NBodyRunResult {
            body_names: vec!["A".to_string(), "B".to_string()],
            body_classes: vec![NBodyBodyClass::Rocky, NBodyBodyClass::Rocky],
            body_colors: vec!["#fff".to_string(), "#000".to_string()],
            body_masses: vec![1.0, 1.0],
            sample_count: 2,
            body_count: 2,
            times: vec![0.0, 1.0],
            positions: vec![0.0; 6],
            metrics: Default::default(),
        };

        let error = result
            .validate()
            .expect_err("truncated position buffers should fail validation");
        assert!(error.contains("position buffer length mismatch"));
    }

    #[test]
    fn share_state_round_trip_preserves_nbody_payload() {
        let share_state = ShareState {
            version: 5,
            system_id: "nbody-gpu".to_string(),
            params: Vec::new(),
            initial: Vec::new(),
            solver: SolverConfig::default(),
            render_tail_time: 0.0,
            render_particle_count: 4_096,
            render_visuals: Default::default(),
            camera_preset: Some("nbody-gpu".to_string()),
            overlay: None,
            nbody: Some(NBodyConfig::default()),
        };

        let encoded = serde_json::to_vec(&share_state).expect("share state should serialize");
        let decoded: ShareState =
            serde_json::from_slice(&encoded).expect("share state should deserialize");

        assert_eq!(decoded.system_id, "nbody-gpu");
        assert!(decoded.nbody.is_some());
        assert_eq!(decoded.version, 5);
        assert_eq!(
            decoded
                .nbody
                .expect("nbody payload should exist")
                .bodies
                .first()
                .map(|body| body.body_class.clone()),
            Some(NBodyBodyClass::Star)
        );
    }

    #[test]
    fn pack_for_render_scales_body_size_with_mass() {
        let result = NBodyRunResult {
            body_names: vec!["Small".to_string(), "Large".to_string()],
            body_classes: vec![NBodyBodyClass::Rocky, NBodyBodyClass::Rocky],
            body_colors: vec!["#fff".to_string(), "#000".to_string()],
            body_masses: vec![1.0, 8.0],
            sample_count: 2,
            body_count: 2,
            times: vec![0.0, 1.0],
            positions: vec![0.0; 12],
            metrics: Default::default(),
        };

        let packed = result.pack_for_render();

        assert!(packed.body_sizes[1] > packed.body_sizes[0]);
    }

    #[test]
    fn pack_for_render_respects_body_class_density() {
        let result = NBodyRunResult {
            body_names: vec![
                "Star".to_string(),
                "Rocky".to_string(),
                "Ice".to_string(),
                "Gas".to_string(),
            ],
            body_classes: vec![
                NBodyBodyClass::Star,
                NBodyBodyClass::Rocky,
                NBodyBodyClass::Ice,
                NBodyBodyClass::GasGiant,
            ],
            body_colors: vec![
                "#fff".to_string(),
                "#fff".to_string(),
                "#fff".to_string(),
                "#fff".to_string(),
            ],
            body_masses: vec![1.0, 1.0, 1.0, 1.0],
            sample_count: 2,
            body_count: 4,
            times: vec![0.0, 1.0],
            positions: vec![0.0; 24],
            metrics: Default::default(),
        };

        let packed = result.pack_for_render();

        assert!(packed.body_sizes[3] > packed.body_sizes[0]);
        assert!(packed.body_sizes[0] > packed.body_sizes[2]);
        assert!(packed.body_sizes[2] > packed.body_sizes[1]);
    }
}
