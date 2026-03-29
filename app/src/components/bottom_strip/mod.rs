use dioxus::prelude::*;

use crate::state::ExperimentState;
use crate::systems;
use crate::types::RunResult;

#[component]
pub fn BottomStrip() -> Element {
    let experiment: ExperimentState = use_context();
    let system_id = experiment.system_id.read().clone();
    let result = experiment.result.read().clone();
    let render = experiment.render.read().clone();
    let render_tail_time = *experiment.render_tail_time.read();
    let system = systems::by_id(&system_id);

    let traces = result
        .as_ref()
        .map(|result| {
            let state_names = system.map(|system| system.state_names).unwrap_or(&[]);
            let start_index = result.trajectory.render_start_index(render_tail_time);
            (0..state_names.len().min(3))
                .filter_map(|index| {
                    trace_polyline(result, index, start_index)
                        .map(|polyline| (state_names[index], index, polyline))
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let particles_value = render
        .as_ref()
        .map(|packed| packed.point_count.to_string())
        .unwrap_or_else(|| "0".to_string());

    let (sim_time_value, render_time_value, steps_value, wall_value) = match &result {
        Some(result) => (
            format!(
                "{:.4}",
                result
                    .trajectory
                    .points
                    .last()
                    .map(|point| point.t)
                    .unwrap_or(0.0)
            ),
            format!(
                "{:.4}",
                result.trajectory.rendered_duration(render_tail_time)
            ),
            result.metrics.total_steps.to_string(),
            format!("{:.1} ms", result.metrics.wall_time_ms),
        ),
        None => (
            "0.0000".to_string(),
            "0.0000".to_string(),
            "0".to_string(),
            "\u{2014}".to_string(),
        ),
    };

    rsx! {
        div { class: "strip-traces",
            div { class: "panel__header", "Time Series" }
            if traces.is_empty() {
                div { class: "strip-traces__placeholder",
                    div { class: "trace-line trace-line--x" }
                    div { class: "trace-line trace-line--y" }
                    div { class: "trace-line trace-line--z" }
                }
            } else {
                div { class: "trace-chart",
                    svg {
                        class: "trace-chart__svg",
                        view_box: "0 0 100 100",
                        preserve_aspect_ratio: "none",
                        for (label, index, polyline) in traces {
                            polyline {
                                class: match index {
                                    0 => "trace-chart__line trace-chart__line--x",
                                    1 => "trace-chart__line trace-chart__line--y",
                                    _ => "trace-chart__line trace-chart__line--z",
                                },
                                points: polyline,
                            }
                            text {
                                x: "2",
                                y: (10 + index * 12).to_string(),
                                class: "trace-chart__label",
                                "{label}"
                            }
                        }
                    }
                }
            }
        }
        div { class: "strip-readouts",
            div { class: "panel__header", "Telemetry" }
            div { class: "readout-grid",
                div { class: "readout",
                    span { class: "readout__label", "System" }
                    span { class: "readout__value", "{system_id}" }
                }
                div { class: "readout",
                    span { class: "readout__label", "Sim t" }
                    span { class: "readout__value readout__value--mono", "{sim_time_value}" }
                }
                div { class: "readout",
                    span { class: "readout__label", "Render t" }
                    span { class: "readout__value readout__value--mono", "{render_time_value}" }
                }
                div { class: "readout",
                    span { class: "readout__label", "Steps" }
                    span { class: "readout__value readout__value--mono", "{steps_value}" }
                }
                div { class: "readout",
                    span { class: "readout__label", "Particles" }
                    span { class: "readout__value readout__value--mono", "{particles_value}" }
                }
                div { class: "readout",
                    span { class: "readout__label", "Wall" }
                    span { class: "readout__value readout__value--mono", "{wall_value}" }
                }
            }
        }
    }
}

fn trace_polyline(result: &RunResult, state_index: usize, start_index: usize) -> Option<String> {
    if result.trajectory.points.len().saturating_sub(start_index) < 2 {
        return None;
    }

    let point_limit = 220usize;
    let visible_points = &result.trajectory.points[start_index..];
    let stride = (visible_points.len() / point_limit).max(1);
    let values = result
        .trajectory
        .points
        .iter()
        .skip(start_index)
        .step_by(stride)
        .filter_map(|point| point.state.get(state_index).copied())
        .collect::<Vec<_>>();

    if values.len() < 2 {
        return None;
    }

    let min_value = values
        .iter()
        .copied()
        .fold(f64::INFINITY, |acc, value| acc.min(value));
    let max_value = values
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, |acc, value| acc.max(value));
    let span = (max_value - min_value).abs().max(1e-6);

    Some(
        values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let x = if values.len() == 1 {
                    0.0
                } else {
                    (index as f64 / (values.len() - 1) as f64) * 100.0
                };
                let y = 100.0 - (((value - min_value) / span) * 100.0);
                format!("{x:.2},{y:.2}")
            })
            .collect::<Vec<_>>()
            .join(" "),
    )
}
