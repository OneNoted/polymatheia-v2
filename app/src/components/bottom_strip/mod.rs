use dioxus::prelude::*;

use crate::hooks::use_chart::use_chart;
use crate::state::ExperimentState;

const CHART_CANVAS_ID: &str = "chart-canvas";

#[component]
pub fn BottomStrip() -> Element {
    let experiment: ExperimentState = use_context();
    let system_id = experiment.system_id.read().clone();
    let result = experiment.result.read().clone();
    let render = experiment.render.read().clone();
    let render_tail_time = *experiment.render_tail_time.read();

    use_chart(CHART_CANVAS_ID);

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
                    span { class: "readout__label", "Samples" }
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
