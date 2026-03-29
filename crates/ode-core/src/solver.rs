use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::presets::system_by_id;
use crate::system::OdeSystem;
use crate::types::{StateVec, TimePoint, Trajectory};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SolverMethod {
    Rk4 { dt: f64 },
    Dopri5 { atol: f64, rtol: f64 },
    Dop853 { atol: f64, rtol: f64 },
}

impl Default for SolverMethod {
    fn default() -> Self {
        Self::Dopri5 {
            atol: 1e-8,
            rtol: 1e-6,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SolverConfig {
    pub method: SolverMethod,
    pub max_steps: usize,
    pub vis_cadence_dt: f64,
    #[serde(default = "default_discard_transient_time")]
    pub discard_transient_time: f64,
}

impl Default for SolverConfig {
    fn default() -> Self {
        Self {
            method: SolverMethod::default(),
            max_steps: 100_000,
            vis_cadence_dt: 0.005,
            discard_transient_time: default_discard_transient_time(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SimCompletionStatus {
    Complete,
    Diverged { at_t: f64 },
    MaxStepsReached,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SimMetrics {
    pub lyapunov_estimate: Option<f64>,
    pub energy_drift: Option<f64>,
    pub total_steps: usize,
    pub rejected_steps: usize,
    pub wall_time_ms: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunResult {
    pub trajectory: Trajectory,
    pub metrics: SimMetrics,
    pub status: SimCompletionStatus,
}

#[derive(Debug, Error)]
pub enum SimulationError {
    #[error("Unknown system: {0}")]
    UnknownSystem(String),
    #[error("Expected {expected} parameters, got {actual}")]
    InvalidParamCount { expected: usize, actual: usize },
    #[error("Expected state dimension {expected}, got {actual}")]
    InvalidStateDimension { expected: usize, actual: usize },
    #[error("Invalid solver configuration")]
    InvalidSolverConfig,
}

pub fn simulate_system(
    system_id: &str,
    params: &[f64],
    initial: &[f64],
    config: &SolverConfig,
) -> Result<RunResult, SimulationError> {
    let system = system_by_id(system_id)
        .ok_or_else(|| SimulationError::UnknownSystem(system_id.to_string()))?;
    let spec = system.spec();

    if params.len() != spec.params.len() {
        return Err(SimulationError::InvalidParamCount {
            expected: spec.params.len(),
            actual: params.len(),
        });
    }

    if initial.len() != spec.dim {
        return Err(SimulationError::InvalidStateDimension {
            expected: spec.dim,
            actual: initial.len(),
        });
    }

    if config.max_steps == 0 || config.vis_cadence_dt <= 0.0 {
        return Err(SimulationError::InvalidSolverConfig);
    }

    let start_ms = now_ms();
    let mut result = match &config.method {
        SolverMethod::Rk4 { dt } if *dt > 0.0 => {
            integrate_fixed(system, params, initial, config, *dt)
        }
        SolverMethod::Dopri5 { atol, rtol } if *atol > 0.0 && *rtol > 0.0 => {
            integrate_adaptive(system, params, initial, config, *atol, *rtol, 1.0)
        }
        SolverMethod::Dop853 { atol, rtol } if *atol > 0.0 && *rtol > 0.0 => integrate_adaptive(
            system,
            params,
            initial,
            config,
            *atol * 0.25,
            *rtol * 0.25,
            0.9,
        ),
        _ => return Err(SimulationError::InvalidSolverConfig),
    };

    result.metrics.wall_time_ms = now_ms() - start_ms;
    Ok(result)
}

fn integrate_fixed(
    system: &dyn OdeSystem,
    params: &[f64],
    initial: &[f64],
    config: &SolverConfig,
    dt: f64,
) -> RunResult {
    let spec = system.spec();
    let (t_start, t_end) = spec.t_span;
    let cadence = config.vis_cadence_dt.max(1e-4);
    let emit_from_t = (t_start + config.discard_transient_time.max(0.0)).min(t_end);
    let mut state = initial.to_vec();
    let mut trajectory = Trajectory::new(spec.dim, spec.default_axes);
    if emit_from_t <= t_start {
        trajectory.points.push(TimePoint {
            t: t_start,
            state: state.clone(),
        });
    }

    let mut k1 = vec![0.0; spec.dim];
    let mut k2 = vec![0.0; spec.dim];
    let mut k3 = vec![0.0; spec.dim];
    let mut k4 = vec![0.0; spec.dim];
    let mut scratch = vec![0.0; spec.dim];
    let mut next_sample_t = if emit_from_t <= t_start {
        t_start + cadence
    } else {
        emit_from_t
    };
    let mut t = t_start;
    let mut completion = SimCompletionStatus::Complete;
    let mut accepted_steps = 0;

    while t < t_end && accepted_steps < config.max_steps {
        let step = dt.min(t_end - t);
        let prev_t = t;
        let prev_state = state.clone();

        rk4_step(
            system,
            params,
            t,
            &prev_state,
            step,
            &mut state,
            &mut k1,
            &mut k2,
            &mut k3,
            &mut k4,
            &mut scratch,
        );
        t += step;
        accepted_steps += 1;

        if !is_valid_state(&state) {
            completion = SimCompletionStatus::Diverged { at_t: t };
            break;
        }

        emit_samples(
            &mut trajectory,
            prev_t,
            &prev_state,
            t,
            &state,
            cadence,
            &mut next_sample_t,
        );
    }

    if matches!(completion, SimCompletionStatus::Complete) && t < t_end {
        completion = SimCompletionStatus::MaxStepsReached;
    }

    push_final_point(&mut trajectory, t, &state);

    RunResult {
        trajectory,
        metrics: SimMetrics {
            total_steps: accepted_steps,
            rejected_steps: 0,
            ..SimMetrics::default()
        },
        status: completion,
    }
}

fn integrate_adaptive(
    system: &dyn OdeSystem,
    params: &[f64],
    initial: &[f64],
    config: &SolverConfig,
    atol: f64,
    rtol: f64,
    safety: f64,
) -> RunResult {
    let spec = system.spec();
    let (t_start, t_end) = spec.t_span;
    let cadence = config.vis_cadence_dt.max(1e-4);
    let emit_from_t = (t_start + config.discard_transient_time.max(0.0)).min(t_end);
    let max_step = cadence;
    let mut trajectory = Trajectory::new(spec.dim, spec.default_axes);
    let mut state = initial.to_vec();
    if emit_from_t <= t_start {
        trajectory.points.push(TimePoint {
            t: t_start,
            state: state.clone(),
        });
    }

    let mut next_sample_t = if emit_from_t <= t_start {
        t_start + cadence
    } else {
        emit_from_t
    };
    let mut t = t_start;
    let mut step = max_step.min((t_end - t_start) / 1_024.0).max(1e-4);
    let mut accepted_steps = 0;
    let mut rejected_steps = 0;
    let mut completion = SimCompletionStatus::Complete;

    let mut k1 = vec![0.0; spec.dim];
    let mut k2 = vec![0.0; spec.dim];
    let mut k3 = vec![0.0; spec.dim];
    let mut k4 = vec![0.0; spec.dim];
    let mut k5 = vec![0.0; spec.dim];
    let mut k6 = vec![0.0; spec.dim];
    let mut k7 = vec![0.0; spec.dim];
    let mut y_temp = vec![0.0; spec.dim];
    let mut y_next = vec![0.0; spec.dim];
    let mut y_err = vec![0.0; spec.dim];

    while t < t_end && accepted_steps + rejected_steps < config.max_steps {
        step = step.min(t_end - t).min(max_step);

        let error_norm = dormand_prince_step(
            system,
            params,
            t,
            &state,
            step,
            &mut y_next,
            &mut y_err,
            &mut k1,
            &mut k2,
            &mut k3,
            &mut k4,
            &mut k5,
            &mut k6,
            &mut k7,
            &mut y_temp,
            atol,
            rtol,
        );

        if error_norm <= 1.0 {
            let prev_t = t;
            let prev_state = state.clone();

            state.clone_from(&y_next);
            t += step;
            accepted_steps += 1;

            if !is_valid_state(&state) {
                completion = SimCompletionStatus::Diverged { at_t: t };
                break;
            }

            emit_samples(
                &mut trajectory,
                prev_t,
                &prev_state,
                t,
                &state,
                cadence,
                &mut next_sample_t,
            );

            let scale = if error_norm == 0.0 {
                2.0
            } else {
                (safety * error_norm.powf(-0.2)).clamp(0.2, 5.0)
            };
            step = (step * scale).clamp(1e-5, max_step);
        } else {
            rejected_steps += 1;
            step = (step * (safety * error_norm.powf(-0.25)).clamp(0.1, 0.5)).max(1e-5);
        }
    }

    if matches!(completion, SimCompletionStatus::Complete) && t < t_end {
        completion = SimCompletionStatus::MaxStepsReached;
    }

    push_final_point(&mut trajectory, t, &state);

    RunResult {
        trajectory,
        metrics: SimMetrics {
            total_steps: accepted_steps,
            rejected_steps,
            ..SimMetrics::default()
        },
        status: completion,
    }
}

#[allow(clippy::too_many_arguments)]
fn rk4_step(
    system: &dyn OdeSystem,
    params: &[f64],
    t: f64,
    state: &[f64],
    dt: f64,
    out_state: &mut [f64],
    k1: &mut [f64],
    k2: &mut [f64],
    k3: &mut [f64],
    k4: &mut [f64],
    scratch: &mut [f64],
) {
    system.rhs(t, state, params, k1);
    for i in 0..state.len() {
        scratch[i] = state[i] + 0.5 * dt * k1[i];
    }
    system.rhs(t + 0.5 * dt, scratch, params, k2);

    for i in 0..state.len() {
        scratch[i] = state[i] + 0.5 * dt * k2[i];
    }
    system.rhs(t + 0.5 * dt, scratch, params, k3);

    for i in 0..state.len() {
        scratch[i] = state[i] + dt * k3[i];
    }
    system.rhs(t + dt, scratch, params, k4);

    for i in 0..state.len() {
        out_state[i] = state[i] + dt * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]) / 6.0;
    }
}

#[allow(clippy::too_many_arguments)]
fn dormand_prince_step(
    system: &dyn OdeSystem,
    params: &[f64],
    t: f64,
    state: &[f64],
    dt: f64,
    y_next: &mut [f64],
    y_err: &mut [f64],
    k1: &mut [f64],
    k2: &mut [f64],
    k3: &mut [f64],
    k4: &mut [f64],
    k5: &mut [f64],
    k6: &mut [f64],
    k7: &mut [f64],
    scratch: &mut [f64],
    atol: f64,
    rtol: f64,
) -> f64 {
    system.rhs(t, state, params, k1);

    for i in 0..state.len() {
        scratch[i] = state[i] + dt * (1.0 / 5.0) * k1[i];
    }
    system.rhs(t + dt * (1.0 / 5.0), scratch, params, k2);

    for i in 0..state.len() {
        scratch[i] = state[i] + dt * (3.0 / 40.0 * k1[i] + 9.0 / 40.0 * k2[i]);
    }
    system.rhs(t + dt * (3.0 / 10.0), scratch, params, k3);

    for i in 0..state.len() {
        scratch[i] =
            state[i] + dt * (44.0 / 45.0 * k1[i] - 56.0 / 15.0 * k2[i] + 32.0 / 9.0 * k3[i]);
    }
    system.rhs(t + dt * (4.0 / 5.0), scratch, params, k4);

    for i in 0..state.len() {
        scratch[i] = state[i]
            + dt * (19372.0 / 6561.0 * k1[i] - 25360.0 / 2187.0 * k2[i] + 64448.0 / 6561.0 * k3[i]
                - 212.0 / 729.0 * k4[i]);
    }
    system.rhs(t + dt * (8.0 / 9.0), scratch, params, k5);

    for i in 0..state.len() {
        scratch[i] = state[i]
            + dt * (9017.0 / 3168.0 * k1[i] - 355.0 / 33.0 * k2[i]
                + 46732.0 / 5247.0 * k3[i]
                + 49.0 / 176.0 * k4[i]
                - 5103.0 / 18656.0 * k5[i]);
    }
    system.rhs(t + dt, scratch, params, k6);

    for i in 0..state.len() {
        y_next[i] = state[i]
            + dt * (35.0 / 384.0 * k1[i] + 500.0 / 1113.0 * k3[i] + 125.0 / 192.0 * k4[i]
                - 2187.0 / 6784.0 * k5[i]
                + 11.0 / 84.0 * k6[i]);
    }
    system.rhs(t + dt, y_next, params, k7);

    let mut max_norm: f64 = 0.0;
    for i in 0..state.len() {
        let y4 = state[i]
            + dt * (5179.0 / 57600.0 * k1[i] + 7571.0 / 16695.0 * k3[i] + 393.0 / 640.0 * k4[i]
                - 92097.0 / 339200.0 * k5[i]
                + 187.0 / 2100.0 * k6[i]
                + 1.0 / 40.0 * k7[i]);
        y_err[i] = y_next[i] - y4;
        let scale = atol + rtol * state[i].abs().max(y_next[i].abs());
        max_norm = max_norm.max((y_err[i] / scale).abs());
    }

    max_norm
}

fn emit_samples(
    trajectory: &mut Trajectory,
    start_t: f64,
    start_state: &[f64],
    end_t: f64,
    end_state: &[f64],
    cadence: f64,
    next_sample_t: &mut f64,
) {
    if end_t <= start_t {
        return;
    }

    while *next_sample_t <= end_t + 1e-9 {
        let alpha = ((*next_sample_t - start_t) / (end_t - start_t)).clamp(0.0, 1.0);
        trajectory.points.push(TimePoint {
            t: *next_sample_t,
            state: lerp_state(start_state, end_state, alpha),
        });
        *next_sample_t += cadence;
    }
}

fn push_final_point(trajectory: &mut Trajectory, t: f64, state: &[f64]) {
    let should_push = trajectory
        .points
        .last()
        .map(|point| (point.t - t).abs() > 1e-9)
        .unwrap_or(true);
    if should_push {
        trajectory.points.push(TimePoint {
            t,
            state: state.to_vec(),
        });
    }
}

fn lerp_state(start: &[f64], end: &[f64], alpha: f64) -> StateVec {
    start
        .iter()
        .zip(end.iter())
        .map(|(a, b)| a + (b - a) * alpha)
        .collect()
}

fn is_valid_state(state: &[f64]) -> bool {
    state
        .iter()
        .all(|value| value.is_finite() && value.abs() < 1e9)
}

fn default_discard_transient_time() -> f64 {
    5.0
}

#[cfg(target_arch = "wasm32")]
fn now_ms() -> f64 {
    js_sys::Date::now()
}

#[cfg(not(target_arch = "wasm32"))]
fn now_ms() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};

    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs_f64() * 1000.0)
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lorenz_fixed_solver_produces_finite_trajectory() {
        let config = SolverConfig {
            method: SolverMethod::Rk4 { dt: 0.01 },
            max_steps: 20_000,
            vis_cadence_dt: 0.02,
            discard_transient_time: 0.0,
        };

        let result = simulate_system(
            "lorenz",
            &[10.0, 28.0, 8.0 / 3.0],
            &[1.0, 1.0, 1.0],
            &config,
        )
        .expect("lorenz simulation should succeed");

        assert!(result.trajectory.points.len() > 100);
        assert!(result
            .trajectory
            .points
            .iter()
            .all(|point| point.state.iter().all(|value| value.is_finite())));
    }

    #[test]
    fn duffing_adaptive_solver_uses_expected_axes() {
        let result = simulate_system(
            "duffing",
            &[-1.0, 1.0, 0.35, 0.2, 1.2],
            &[0.2, 0.0],
            &SolverConfig::default(),
        )
        .expect("duffing simulation should succeed");

        assert_eq!(result.trajectory.axes, [0, 1, 0]);
        assert!(result.metrics.total_steps > 0);
    }

    #[test]
    fn chen_solver_produces_finite_trajectory() {
        let result = simulate_system(
            "chen",
            &[35.0, 3.0, 28.0],
            &[0.1, 0.0, 0.0],
            &SolverConfig::default(),
        )
        .expect("chen simulation should succeed");

        assert!(result.trajectory.points.len() > 100);
        assert!(result
            .trajectory
            .points
            .iter()
            .all(|point| point.state.iter().all(|value| value.is_finite())));
    }

    #[test]
    fn invalid_parameter_count_is_rejected() {
        let error = simulate_system(
            "lorenz",
            &[10.0, 28.0],
            &[1.0, 1.0, 1.0],
            &SolverConfig::default(),
        )
        .expect_err("invalid parameter count should fail");

        assert!(matches!(
            error,
            SimulationError::InvalidParamCount {
                expected: 3,
                actual: 2
            }
        ));
    }
}
