use dioxus::prelude::*;

use crate::bridge;
use crate::state::ExperimentState;
use crate::systems;

fn nbody_start_index(times: &[f64], tail_time: f64) -> usize {
    if times.is_empty() || tail_time <= 0.0 {
        return 0;
    }

    let end_t = *times.last().unwrap_or(&0.0);
    let start_t = end_t - tail_time;
    times
        .iter()
        .position(|time| *time >= start_t)
        .unwrap_or(times.len().saturating_sub(1))
}

fn nbody_position(
    positions: &[f32],
    body_count: usize,
    sample_index: usize,
    body_index: usize,
) -> [f64; 3] {
    let base = (sample_index * body_count + body_index) * 3;
    [
        positions.get(base).copied().unwrap_or(0.0) as f64,
        positions.get(base + 1).copied().unwrap_or(0.0) as f64,
        positions.get(base + 2).copied().unwrap_or(0.0) as f64,
    ]
}

/// Hook that manages the Canvas 2D time-series chart lifecycle.
/// Initializes on mount, sends trace data when state changes, disposes on drop.
pub fn use_chart(canvas_id: &str) {
    let canvas_id = canvas_id.to_string();
    let experiment: ExperimentState = use_context();

    let mut init_done = use_signal(|| false);

    // Initialize the chart once the canvas is in the DOM
    use_effect(move || {
        if !*init_done.read() {
            bridge::init_chart(&canvas_id);
            init_done.set(true);
        }
    });

    use_drop(bridge::dispose_chart);

    // Send chart data when result, tail time, or system changes
    use_effect(move || {
        if !*init_done.read() {
            return;
        }

        let result = experiment.result.read();
        let nbody_result = experiment.nbody_result.read();
        let render_tail_time = *experiment.render_tail_time.read();
        let system_id = experiment.system_id.read().clone();

        if let Some(result) = nbody_result.as_ref() {
            if result.sample_count < 2 {
                bridge::clear_chart();
                return;
            }

            let start_index = nbody_start_index(&result.times, render_tail_time);
            let visible_count = result.sample_count.saturating_sub(start_index);
            let trace_count = result.body_count.min(4);
            if visible_count < 2 || trace_count == 0 {
                bridge::clear_chart();
                return;
            }

            let stride = 1 + trace_count;
            let mut buffer = Vec::with_capacity(visible_count * stride);
            let total_mass = result.body_masses.iter().sum::<f64>().max(1e-6);

            for sample_index in start_index..result.sample_count {
                buffer.push(result.times[sample_index] as f32);

                let mut center = [0.0_f64; 3];
                for body_index in 0..result.body_count {
                    let position = nbody_position(
                        &result.positions,
                        result.body_count,
                        sample_index,
                        body_index,
                    );
                    let mass = result.body_masses.get(body_index).copied().unwrap_or(0.0);
                    center[0] += position[0] * mass;
                    center[1] += position[1] * mass;
                    center[2] += position[2] * mass;
                }
                center[0] /= total_mass;
                center[1] /= total_mass;
                center[2] /= total_mass;

                for body_index in 0..trace_count {
                    let position = nbody_position(
                        &result.positions,
                        result.body_count,
                        sample_index,
                        body_index,
                    );
                    let dx = position[0] - center[0];
                    let dy = position[1] - center[1];
                    let dz = position[2] - center[2];
                    buffer.push((dx * dx + dy * dy + dz * dz).sqrt() as f32);
                }
            }

            let names = result
                .body_names
                .iter()
                .take(trace_count)
                .map(String::as_str)
                .collect::<Vec<_>>();
            let t_min = result.times.get(start_index).copied().unwrap_or(0.0);
            let t_max = result.times.last().copied().unwrap_or(t_min);

            bridge::set_chart_data(&buffer, trace_count, visible_count, &names, (t_min, t_max));
            return;
        }

        let Some(result) = result.as_ref() else {
            bridge::clear_chart();
            return;
        };

        let start_index = result.trajectory.render_start_index(render_tail_time);
        let points = &result.trajectory.points[start_index..];

        if points.len() < 2 {
            bridge::clear_chart();
            return;
        }

        let system = systems::by_id(&system_id);
        let state_names: &[&str] = system.map(|s| s.state_names).unwrap_or(&[]);
        let dim = result.trajectory.dim;
        let trace_count = dim.min(4);

        // Pack interleaved buffer: [t, s0, s1, ..., t, s0, s1, ...]
        let stride = 1 + trace_count;
        let mut buffer = Vec::with_capacity(points.len() * stride);
        for point in points {
            buffer.push(point.t as f32);
            for d in 0..trace_count {
                buffer.push(point.state.get(d).copied().unwrap_or(0.0) as f32);
            }
        }

        let names: Vec<&str> = state_names.iter().take(trace_count).copied().collect();
        let t_min = points.first().map(|p| p.t).unwrap_or(0.0);
        let t_max = points.last().map(|p| p.t).unwrap_or(0.0);

        bridge::set_chart_data(&buffer, trace_count, points.len(), &names, (t_min, t_max));
    });
}
