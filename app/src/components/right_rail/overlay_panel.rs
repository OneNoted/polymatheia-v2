use dioxus::prelude::*;

use crate::state::ExperimentState;
use crate::types::OverlaySpec;

/// Color options presented as swatches.
/// Names match the colormap keys expected by the WebGL shader mapping.
const COLORS: &[(&str, &str)] = &[
    ("viridis", "#a6e3a1"),
    ("magma", "#f5c2e7"),
    ("turbo", "#f9e2af"),
    ("plasma", "#cba6f7"),
];

#[component]
pub fn OverlayPanel() -> Element {
    let experiment: ExperimentState = use_context();
    if experiment.is_nbody_mode() {
        return rsx! {
            div { class: "panel__placeholder",
                "Scalar overlays are disabled for the GPU celestial simulator."
            }
        };
    }

    let overlay = experiment.overlay.read().clone();
    let enabled = overlay.is_some();
    let spec = overlay.unwrap_or_else(OverlaySpec::default);

    let mut experiment_for_toggle = experiment.clone();
    let mut experiment_for_opacity = experiment.clone();
    let mut experiment_for_density = experiment.clone();

    rsx! {
        div { class: "overlay-controls",
            // Toggle row
            button {
                r#type: "button",
                class: if enabled { "overlay-toggle overlay-toggle--on" } else { "overlay-toggle" },
                onclick: move |_| experiment_for_toggle.set_overlay_enabled(!enabled),
                span { class: "overlay-toggle__dot" }
                span { class: "overlay-toggle__label",
                    if enabled { "On" } else { "Off" }
                }
            }

            if enabled {
                // Color swatches
                div { class: "overlay-swatches",
                    for &(name, hex) in COLORS.iter() {
                        {
                            let is_active = spec.colormap == name;
                            let mut experiment_for_color = experiment.clone();
                            rsx! {
                                button {
                                    r#type: "button",
                                    class: if is_active { "overlay-swatch overlay-swatch--active" } else { "overlay-swatch" },
                                    style: format!("--swatch-color: {hex}"),
                                    onclick: {
                                        let name = name.to_string();
                                        move |_| {
                                            experiment_for_color.set_overlay_colormap(&name);
                                        }
                                    },
                                }
                            }
                        }
                    }
                }

                // Opacity
                div { class: "overlay-slider",
                    label { class: "overlay-slider__label", "Opacity" }
                    div { class: "range-field",
                        input {
                            class: "panel-range",
                            r#type: "range",
                            min: "0.05",
                            max: "0.8",
                            step: "0.05",
                            value: format!("{:.2}", spec.opacity),
                            oninput: move |event| {
                                if let Ok(next) = event.value().parse::<f32>() {
                                    experiment_for_opacity.set_overlay_opacity(next);
                                }
                            }
                        }
                        span { class: "range-field__value", {format!("{:.0}%", spec.opacity * 100.0)} }
                    }
                }

                // Density
                div { class: "overlay-slider",
                    label { class: "overlay-slider__label", "Density" }
                    div { class: "range-field",
                        input {
                            class: "panel-range",
                            r#type: "range",
                            min: "16",
                            max: "128",
                            step: "8",
                            value: spec.resolution.to_string(),
                            oninput: move |event| {
                                if let Ok(next) = event.value().parse::<u32>() {
                                    experiment_for_density.set_overlay_resolution(next);
                                }
                            }
                        }
                        span { class: "range-field__value", "{spec.resolution}" }
                    }
                }
            }
        }
    }
}
