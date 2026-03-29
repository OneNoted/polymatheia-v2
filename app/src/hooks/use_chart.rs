use dioxus::prelude::*;

use crate::bridge;
use crate::state::ExperimentState;
use crate::systems;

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
        let render_tail_time = *experiment.render_tail_time.read();
        let system_id = experiment.system_id.read().clone();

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
