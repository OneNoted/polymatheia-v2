use dioxus::prelude::*;

use crate::nbody::{
    body_class_default_color, body_class_from_id, default_nbody_config, nbody_template,
};
use crate::systems;
use crate::types::{
    default_render_particle_count, NBodyConfig, NBodyRenderPayload, NBodyRunResult, OverlaySpec,
    RenderVisuals, RunResult, SolverConfig, VisualizationMode,
};
use ode_core::types::{PackedTrajectory, StateVec, MAX_RENDER_POINTS};

/// Simulation lifecycle status
#[derive(Clone, Debug, PartialEq)]
pub enum SimStatus {
    Idle,
    Running,
    Paused,
    Recomputing,
    MaxStepsReached,
    Diverged { at_t: f64 },
    InvalidParams(String),
    Unsupported(String),
}

impl SimStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Idle => "idle",
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Recomputing => "recomputing",
            Self::MaxStepsReached => "max-steps",
            Self::Diverged { .. } => "diverged",
            Self::InvalidParams(_) => "invalid-params",
            Self::Unsupported(_) => "unsupported",
        }
    }
}

/// Central experiment state, provided via context
#[derive(Clone)]
pub struct ExperimentState {
    pub system_id: Signal<String>,
    pub params: Signal<Vec<f64>>,
    pub initial: Signal<StateVec>,
    pub solver_config: Signal<SolverConfig>,
    pub nbody: Signal<NBodyConfig>,
    pub render_tail_time: Signal<f64>,
    pub render_particle_count: Signal<usize>,
    pub render_visuals: Signal<RenderVisuals>,
    pub overlay: Signal<Option<OverlaySpec>>,
    pub status: Signal<SimStatus>,
    pub result: Signal<Option<RunResult>>,
    pub render: Signal<Option<PackedTrajectory>>,
    pub nbody_result: Signal<Option<NBodyRunResult>>,
    pub nbody_render: Signal<Option<NBodyRenderPayload>>,
    pub generation: Signal<u64>,
}

impl ExperimentState {
    fn solver_defaults_for(system_id: &str) -> SolverConfig {
        let mut config = SolverConfig::default();
        if let Some(system) = systems::by_id(system_id) {
            config.discard_transient_time = system.default_transient_time;
        }
        config
    }

    /// Create with Lorenz defaults
    pub fn lorenz_default() -> Self {
        Self {
            system_id: Signal::new("lorenz".to_string()),
            params: Signal::new(vec![10.0, 28.0, 8.0 / 3.0]),
            initial: Signal::new(vec![1.0, 1.0, 1.0]),
            solver_config: Signal::new(Self::solver_defaults_for("lorenz")),
            nbody: Signal::new(default_nbody_config()),
            render_tail_time: Signal::new(0.0),
            render_particle_count: Signal::new(default_render_particle_count()),
            render_visuals: Signal::new(RenderVisuals::default()),
            overlay: Signal::new(None),
            status: Signal::new(SimStatus::Idle),
            result: Signal::new(None),
            render: Signal::new(None),
            nbody_result: Signal::new(None),
            nbody_render: Signal::new(None),
            generation: Signal::new(0),
        }
    }

    pub fn is_nbody_mode(&self) -> bool {
        systems::is_nbody(self.system_id.read().as_str())
    }

    pub fn set_system(&mut self, system_id: &str) {
        let Some(system) = systems::by_id(system_id) else {
            self.status.set(SimStatus::InvalidParams(format!(
                "Unknown system: {system_id}"
            )));
            return;
        };

        self.system_id.set(system.id.to_string());
        if systems::is_nbody(system_id) {
            self.nbody.set(default_nbody_config());
            self.overlay.set(None);
        } else {
            self.params
                .set(system.params.iter().map(|param| param.default).collect());
            self.initial.set(system.default_initial.to_vec());
            let mut next_solver_config = self.solver_config.read().clone();
            next_solver_config.discard_transient_time = system.default_transient_time;
            self.solver_config.set(next_solver_config);
        }
        self.clear_outputs();
        self.status.set(SimStatus::Idle);
        self.bump_generation();
    }

    pub fn reset_current_system(&mut self) {
        let system_id = self.system_id.read().clone();
        self.set_system(&system_id);
    }

    pub fn set_param(&mut self, index: usize, value: f64) {
        let mut next = self.params.read().clone();
        if let Some(param) = next.get_mut(index) {
            *param = value;
            self.params.set(next);
            self.mark_recompute_needed();
        }
    }

    pub fn set_initial(&mut self, index: usize, value: f64) {
        let mut next = self.initial.read().clone();
        if let Some(component) = next.get_mut(index) {
            *component = value;
            self.initial.set(next);
            self.mark_recompute_needed();
        }
    }

    pub fn set_solver_method(&mut self, method: &str) {
        let mut next = self.solver_config.read().clone();
        next.method = match method {
            "rk4" => crate::types::SolverMethod::Rk4 { dt: 0.01 },
            "dop853" => crate::types::SolverMethod::Dop853 {
                atol: 1e-10,
                rtol: 1e-8,
            },
            _ => crate::types::SolverMethod::Dopri5 {
                atol: 1e-8,
                rtol: 1e-6,
            },
        };
        self.solver_config.set(next);
        self.mark_recompute_needed();
    }

    pub fn set_solver_max_steps(&mut self, max_steps: usize) {
        let mut next = self.solver_config.read().clone();
        next.max_steps = max_steps.max(1);
        self.solver_config.set(next);
        self.mark_recompute_needed();
    }

    pub fn set_solver_dt(&mut self, dt: f64) {
        let mut next = self.solver_config.read().clone();
        if let crate::types::SolverMethod::Rk4 { dt: current } = &mut next.method {
            *current = dt.max(1e-5);
            self.solver_config.set(next);
            self.mark_recompute_needed();
        }
    }

    pub fn set_solver_discard_transient_time(&mut self, discard_transient_time: f64) {
        let mut next = self.solver_config.read().clone();
        next.discard_transient_time = discard_transient_time.max(0.0);
        self.solver_config.set(next);
        self.mark_recompute_needed();
    }

    pub fn set_render_tail_time(&mut self, render_tail_time: f64) {
        self.render_tail_time.set(render_tail_time.max(0.0));
    }

    pub fn set_render_particle_count(&mut self, render_particle_count: usize) {
        self.render_particle_count
            .set(render_particle_count.clamp(2, MAX_RENDER_POINTS));
    }

    pub fn set_playback_speed(&mut self, playback_speed: f32) {
        let mut next = self.render_visuals.read().clone();
        next.playback_speed = playback_speed.clamp(0.25, 4.0);
        self.render_visuals.set(next);
    }

    pub fn set_visualization_mode(&mut self, visualization_mode: &str) {
        let mut next = self.render_visuals.read().clone();
        next.visualization_mode = match visualization_mode {
            "swarm" => VisualizationMode::Swarm,
            _ => VisualizationMode::Trajectory,
        };
        self.render_visuals.set(next);
    }

    pub fn set_swarm_particle_count(&mut self, swarm_particle_count: usize) {
        let mut next = self.render_visuals.read().clone();
        next.swarm_particle_count = swarm_particle_count.clamp(12, 192);
        self.render_visuals.set(next);
    }

    pub fn set_trail_decay(&mut self, trail_decay: f32) {
        let mut next = self.render_visuals.read().clone();
        next.trail_decay = trail_decay.clamp(0.05, 1.0);
        self.render_visuals.set(next);
    }

    pub fn set_heat_contrast(&mut self, heat_contrast: f32) {
        let mut next = self.render_visuals.read().clone();
        next.heat_contrast = heat_contrast.clamp(0.5, 2.5);
        self.render_visuals.set(next);
    }

    pub fn set_head_glow(&mut self, head_glow: f32) {
        let mut next = self.render_visuals.read().clone();
        next.head_glow = head_glow.clamp(0.0, 2.0);
        self.render_visuals.set(next);
    }

    pub fn set_solver_atol(&mut self, atol: f64) {
        let mut next = self.solver_config.read().clone();
        match &mut next.method {
            crate::types::SolverMethod::Dopri5 { atol: current, .. }
            | crate::types::SolverMethod::Dop853 { atol: current, .. } => {
                *current = atol.max(1e-12);
                self.solver_config.set(next);
                self.mark_recompute_needed();
            }
            crate::types::SolverMethod::Rk4 { .. } => {}
        }
    }

    pub fn set_solver_rtol(&mut self, rtol: f64) {
        let mut next = self.solver_config.read().clone();
        match &mut next.method {
            crate::types::SolverMethod::Dopri5 { rtol: current, .. }
            | crate::types::SolverMethod::Dop853 { rtol: current, .. } => {
                *current = rtol.max(1e-12);
                self.solver_config.set(next);
                self.mark_recompute_needed();
            }
            crate::types::SolverMethod::Rk4 { .. } => {}
        }
    }

    pub fn set_nbody_template(&mut self, template_id: &str) {
        self.nbody.set(nbody_template(template_id));
        self.mark_recompute_needed();
    }

    pub fn add_nbody_body(&mut self) {
        let mut next = self.nbody.read().clone();
        next.add_body();
        self.nbody.set(next);
        self.mark_recompute_needed();
    }

    pub fn remove_nbody_body(&mut self, index: usize) {
        let mut next = self.nbody.read().clone();
        next.remove_body(index);
        self.nbody.set(next);
        self.mark_recompute_needed();
    }

    pub fn set_nbody_gravity(&mut self, g: f64) {
        self.update_nbody(|next| {
            next.g = g.max(1e-6);
        });
    }

    pub fn set_nbody_softening(&mut self, softening: f64) {
        self.update_nbody(|next| {
            next.softening = softening.max(0.0);
        });
    }

    pub fn set_nbody_dt(&mut self, dt: f64) {
        self.update_nbody(|next| {
            next.dt = dt.max(1e-5);
        });
    }

    pub fn set_nbody_step_count(&mut self, step_count: usize) {
        self.update_nbody(|next| {
            next.step_count = step_count.max(1);
        });
    }

    pub fn set_nbody_sample_stride(&mut self, sample_stride: usize) {
        self.update_nbody(|next| {
            next.sample_stride = sample_stride.max(1);
        });
    }

    pub fn set_nbody_body_name(&mut self, index: usize, name: &str) {
        self.update_nbody(|next| {
            if let Some(body) = next.bodies.get_mut(index) {
                body.name = name.to_string();
            }
        });
    }

    pub fn set_nbody_body_color(&mut self, index: usize, color: &str) {
        self.update_nbody(|next| {
            if let Some(body) = next.bodies.get_mut(index) {
                body.color = color.to_string();
            }
        });
    }

    pub fn set_nbody_body_class(&mut self, index: usize, body_class_id: &str) {
        self.update_nbody(|next| {
            if let Some(body) = next.bodies.get_mut(index) {
                body.body_class = body_class_from_id(body_class_id);
                body.color = body_class_default_color(&body.body_class).to_string();
            }
        });
    }

    pub fn set_nbody_body_mass(&mut self, index: usize, mass: f64) {
        self.update_nbody(|next| {
            if let Some(body) = next.bodies.get_mut(index) {
                body.mass = mass.max(1e-6);
            }
        });
    }

    pub fn set_nbody_body_position(&mut self, index: usize, axis: usize, value: f64) {
        self.update_nbody(|next| {
            if let Some(body) = next.bodies.get_mut(index) {
                if let Some(component) = body.position.get_mut(axis) {
                    *component = value;
                }
            }
        });
    }

    pub fn set_nbody_body_velocity(&mut self, index: usize, axis: usize, value: f64) {
        self.update_nbody(|next| {
            if let Some(body) = next.bodies.get_mut(index) {
                if let Some(component) = body.velocity.get_mut(axis) {
                    *component = value;
                }
            }
        });
    }

    pub fn set_overlay_enabled(&mut self, enabled: bool) {
        let next = if enabled {
            self.overlay
                .read()
                .clone()
                .or_else(|| Some(OverlaySpec::default()))
        } else {
            None
        };
        self.overlay.set(next);
        self.bump_generation();
    }

    pub fn set_overlay_colormap(&mut self, colormap: &str) {
        let mut next = self.overlay.read().clone().unwrap_or_default();
        next.colormap = colormap.to_string();
        self.overlay.set(Some(next));
        self.bump_generation();
    }

    pub fn set_overlay_opacity(&mut self, opacity: f32) {
        let mut next = self.overlay.read().clone().unwrap_or_default();
        next.opacity = opacity.clamp(0.0, 1.0);
        self.overlay.set(Some(next));
        self.bump_generation();
    }

    pub fn set_overlay_resolution(&mut self, resolution: u32) {
        let mut next = self.overlay.read().clone().unwrap_or_default();
        next.resolution = resolution.max(8);
        self.overlay.set(Some(next));
        self.bump_generation();
    }

    pub fn share_state(&self) -> crate::types::ShareState {
        let system_id = self.system_id.read().clone();
        crate::types::ShareState {
            version: 5,
            system_id: system_id.clone(),
            params: self.params.read().clone(),
            initial: self.initial.read().clone(),
            solver: self.solver_config.read().clone(),
            render_tail_time: *self.render_tail_time.read(),
            render_particle_count: *self.render_particle_count.read(),
            render_visuals: self.render_visuals.read().clone(),
            camera_preset: Some(system_id.clone()),
            overlay: if systems::is_nbody(&system_id) {
                None
            } else {
                self.overlay.read().clone()
            },
            nbody: if systems::is_nbody(&system_id) {
                Some(self.nbody.read().clone())
            } else {
                None
            },
        }
    }

    pub fn apply_share_state(
        &mut self,
        share_state: crate::types::ShareState,
    ) -> Result<(), String> {
        if systems::is_nbody(&share_state.system_id) {
            let nbody = share_state.nbody.unwrap_or_default();
            nbody.validate()?;

            self.system_id.set(share_state.system_id);
            self.nbody.set(nbody);
            self.solver_config.set(share_state.solver);
            self.render_tail_time
                .set(share_state.render_tail_time.max(0.0));
            self.render_particle_count.set(
                share_state
                    .render_particle_count
                    .clamp(2, MAX_RENDER_POINTS),
            );
            self.render_visuals.set(RenderVisuals {
                visualization_mode: VisualizationMode::Trajectory,
                swarm_particle_count: share_state
                    .render_visuals
                    .swarm_particle_count
                    .clamp(12, 192),
                playback_speed: share_state.render_visuals.playback_speed.clamp(0.25, 4.0),
                trail_decay: share_state.render_visuals.trail_decay.clamp(0.05, 1.0),
                heat_contrast: share_state.render_visuals.heat_contrast.clamp(0.5, 2.5),
                head_glow: share_state.render_visuals.head_glow.clamp(0.0, 2.0),
            });
            self.overlay.set(None);
            self.clear_outputs();
            self.status.set(SimStatus::Idle);
            self.bump_generation();
            return Ok(());
        }

        let Some(system) = systems::by_id(&share_state.system_id) else {
            return Err(format!("Unknown shared system: {}", share_state.system_id));
        };

        if share_state.params.len() != system.params.len() {
            return Err(format!(
                "Shared parameter count {} does not match system {}",
                share_state.params.len(),
                system.id
            ));
        }

        self.system_id.set(share_state.system_id);
        self.params.set(share_state.params);
        self.initial.set(share_state.initial);
        self.solver_config.set(share_state.solver);
        self.render_tail_time
            .set(share_state.render_tail_time.max(0.0));
        self.render_particle_count.set(
            share_state
                .render_particle_count
                .clamp(2, MAX_RENDER_POINTS),
        );
        self.render_visuals.set(RenderVisuals {
            visualization_mode: share_state.render_visuals.visualization_mode,
            swarm_particle_count: share_state
                .render_visuals
                .swarm_particle_count
                .clamp(12, 192),
            playback_speed: share_state.render_visuals.playback_speed.clamp(0.25, 4.0),
            trail_decay: share_state.render_visuals.trail_decay.clamp(0.05, 1.0),
            heat_contrast: share_state.render_visuals.heat_contrast.clamp(0.5, 2.5),
            head_glow: share_state.render_visuals.head_glow.clamp(0.0, 2.0),
        });
        self.overlay.set(share_state.overlay);
        self.clear_outputs();
        self.status.set(SimStatus::Idle);
        self.bump_generation();
        Ok(())
    }

    fn update_nbody<F>(&mut self, mutate: F)
    where
        F: FnOnce(&mut NBodyConfig),
    {
        let mut next = self.nbody.read().clone();
        mutate(&mut next);
        next.mark_custom();
        self.nbody.set(next);
        self.mark_recompute_needed();
    }

    fn clear_outputs(&mut self) {
        self.result.set(None);
        self.render.set(None);
        self.nbody_result.set(None);
        self.nbody_render.set(None);
    }

    fn mark_recompute_needed(&mut self) {
        self.status.set(SimStatus::Idle);
        self.clear_outputs();
        self.bump_generation();
    }

    fn bump_generation(&mut self) {
        let next_generation = *self.generation.read() + 1;
        self.generation.set(next_generation);
    }
}
