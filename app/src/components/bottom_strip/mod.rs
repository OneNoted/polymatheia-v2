use dioxus::prelude::*;

use crate::hooks::use_chart::use_chart;
use crate::state::ExperimentState;

const CHART_CANVAS_ID: &str = "chart-canvas";

fn format_optional_metric(value: Option<f64>) -> String {
    value
        .map(|value| format!("{value:.4}"))
        .unwrap_or_else(|| "\u{2014}".to_string())
}

#[component]
pub fn BottomStrip() -> Element {
    let experiment: ExperimentState = use_context();
    let system_id = experiment.system_id.read().clone();
    let result = experiment.result.read().clone();
    let nbody_result = experiment.nbody_result.read().clone();
    let render = experiment.render.read().clone();
    let render_tail_time = *experiment.render_tail_time.read();

    use_chart(CHART_CANVAS_ID);

    let readouts = if let Some(result) = nbody_result {
        vec![
            ("System".to_string(), system_id),
            ("Bodies".to_string(), result.body_count.to_string()),
            (
                "Sim t".to_string(),
                format!("{:.4}", result.metrics.simulated_time),
            ),
            ("Steps".to_string(), result.metrics.step_count.to_string()),
            ("Samples".to_string(), result.sample_count.to_string()),
            (
                "Energy drift".to_string(),
                format_optional_metric(result.metrics.energy_drift),
            ),
            (
                "COM drift".to_string(),
                format_optional_metric(result.metrics.center_of_mass_drift),
            ),
            (
                "Min dist".to_string(),
                format_optional_metric(result.metrics.min_pair_distance),
            ),
            (
                "Wall".to_string(),
                format!("{:.1} ms", result.metrics.wall_time_ms),
            ),
        ]
    } else {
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

        vec![
            ("System".to_string(), system_id),
            ("Sim t".to_string(), sim_time_value),
            ("Render t".to_string(), render_time_value),
            ("Steps".to_string(), steps_value),
            ("Samples".to_string(), particles_value),
            ("Wall".to_string(), wall_value),
        ]
    };

    rsx! {
        div { class: "strip-traces",
            div { class: "panel__header", "Time Series" }
            div { class: "trace-chart",
                canvas {
                    id: CHART_CANVAS_ID,
                    class: "trace-chart__canvas",
                }
            }
        }
        div { class: "strip-readouts",
            div { class: "panel__header", "Telemetry" }
            div { class: "readout-grid",
                for (label, value) in readouts.into_iter() {
                    div { class: "readout",
                        span { class: "readout__label", "{label}" }
                        span { class: "readout__value readout__value--mono", "{value}" }
                    }
                }
            }
        }
    }
}
