use dioxus::prelude::*;

use crate::state::ExperimentState;
use crate::types::VisualizationMode;

#[component]
pub fn VisualsPanel() -> Element {
    let experiment: ExperimentState = use_context();
    let is_nbody = experiment.is_nbody_mode();
    let render_particle_count = *experiment.render_particle_count.read();
    let visuals = experiment.render_visuals.read().clone();

    rsx! {
        div { class: "solver-panel",
            div { class: "form-grid",
                if !is_nbody {
                    label { class: "form-label", "Mode" }
                    {
                        let mut experiment_for_mode = experiment.clone();
                        let mode_value = match visuals.visualization_mode {
                            VisualizationMode::Trajectory => "trajectory",
                            VisualizationMode::Swarm => "swarm",
                        };
                        rsx! {
                            select {
                                class: "panel-select",
                                value: mode_value,
                                onchange: move |event| {
                                    experiment_for_mode.set_visualization_mode(&event.value());
                                },
                                option { value: "trajectory", "Trajectory" }
                                option { value: "swarm", "Orbital Swarm" }
                            }
                        }
                    }
                    label { class: "form-label", "Swarm count" }
                    if matches!(visuals.visualization_mode, VisualizationMode::Swarm) {
                        {
                            let mut experiment_for_swarm = experiment.clone();
                            rsx! {
                                div { class: "range-field",
                                    input {
                                        class: "panel-range",
                                        r#type: "range",
                                        min: "12",
                                        max: "192",
                                        step: "4",
                                        value: visuals.swarm_particle_count.to_string(),
                                        oninput: move |event| {
                                            if let Ok(next) = event.value().parse::<usize>() {
                                                experiment_for_swarm.set_swarm_particle_count(next);
                                            }
                                        }
                                    }
                                    span { class: "range-field__value", "{visuals.swarm_particle_count}" }
                                }
                            }
                        }
                    } else {
                        div { class: "panel__placeholder", "Swarm controls appear in Orbital Swarm mode." }
                    }
                    label { class: "form-label", "Path samples" }
                    {
                        let mut experiment_for_particles = experiment.clone();
                        rsx! {
                            input {
                                class: "panel-input",
                                r#type: "number",
                                min: "2",
                                step: "1000",
                                value: render_particle_count.to_string(),
                                onchange: move |event| {
                                    if let Ok(next) = event.value().parse::<usize>() {
                                        experiment_for_particles.set_render_particle_count(next);
                                    }
                                }
                            }
                        }
                    }
                } else {
                    label { class: "form-label", "Render" }
                    div { class: "panel__placeholder", "GPU orbit mode uses sampled body trails and animated heads." }
                }
                label { class: "form-label", "Playback speed" }
                {
                    let mut experiment_for_speed = experiment.clone();
                    rsx! {
                        div { class: "range-field",
                            input {
                                class: "panel-range",
                                r#type: "range",
                                min: "0.25",
                                max: "4.0",
                                step: "0.05",
                                value: format!("{:.2}", visuals.playback_speed),
                                oninput: move |event| {
                                    if let Ok(next) = event.value().parse::<f32>() {
                                        experiment_for_speed.set_playback_speed(next);
                                    }
                                }
                            }
                            span { class: "range-field__value", {format!("{:.2}x", visuals.playback_speed)} }
                        }
                    }
                }
                label { class: "form-label", "Trail decay" }
                {
                    let mut experiment_for_decay = experiment.clone();
                    rsx! {
                        div { class: "range-field",
                            input {
                                class: "panel-range",
                                r#type: "range",
                                min: "0.05",
                                max: "1.0",
                                step: "0.01",
                                value: format!("{:.2}", visuals.trail_decay),
                                oninput: move |event| {
                                    if let Ok(next) = event.value().parse::<f32>() {
                                        experiment_for_decay.set_trail_decay(next);
                                    }
                                }
                            }
                            span { class: "range-field__value", {format!("{:.2}", visuals.trail_decay)} }
                        }
                    }
                }
                label { class: "form-label", "Heat contrast" }
                {
                    let mut experiment_for_contrast = experiment.clone();
                    rsx! {
                        div { class: "range-field",
                            input {
                                class: "panel-range",
                                r#type: "range",
                                min: "0.5",
                                max: "2.5",
                                step: "0.05",
                                value: format!("{:.2}", visuals.heat_contrast),
                                oninput: move |event| {
                                    if let Ok(next) = event.value().parse::<f32>() {
                                        experiment_for_contrast.set_heat_contrast(next);
                                    }
                                }
                            }
                            span { class: "range-field__value", {format!("{:.2}", visuals.heat_contrast)} }
                        }
                    }
                }
                label { class: "form-label", "Head glow" }
                {
                    let mut experiment_for_glow = experiment.clone();
                    rsx! {
                        div { class: "range-field",
                            input {
                                class: "panel-range",
                                r#type: "range",
                                min: "0.0",
                                max: "2.0",
                                step: "0.05",
                                value: format!("{:.2}", visuals.head_glow),
                                oninput: move |event| {
                                    if let Ok(next) = event.value().parse::<f32>() {
                                        experiment_for_glow.set_head_glow(next);
                                    }
                                }
                            }
                            span { class: "range-field__value", {format!("{:.2}", visuals.head_glow)} }
                        }
                    }
                }
            }
        }
    }
}
