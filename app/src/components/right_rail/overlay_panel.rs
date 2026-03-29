use dioxus::prelude::*;

use crate::state::ExperimentState;
use crate::types::OverlaySpec;

#[component]
pub fn OverlayPanel() -> Element {
    let experiment: ExperimentState = use_context();
    let overlay = experiment.overlay.read().clone();
    let enabled = overlay.is_some();
    let spec = overlay.unwrap_or_else(OverlaySpec::default);
    let mut experiment_for_toggle = experiment.clone();
    let mut experiment_for_colormap = experiment.clone();
    let mut experiment_for_opacity = experiment.clone();
    let mut experiment_for_resolution = experiment.clone();

    rsx! {
        div { class: "overlay-panel",
            div { class: "panel-toolbar",
                div { class: "panel__subheader",
                    if enabled { "Field overlay is active in the viewport." } else { "Add a lightweight scalar-field guide to the viewport." }
                }
                button {
                    r#type: "button",
                    class: "btn-ghost panel-toolbar__action",
                    onclick: move |_| experiment_for_toggle.set_overlay_enabled(!enabled),
                    if enabled { "Disable" } else { "Enable" }
                }
            }
            if enabled {
                div { class: "form-grid",
                    label { class: "form-label", "Colormap" }
                    select {
                        class: "panel-select",
                        value: spec.colormap.clone(),
                        onchange: move |event| {
                            let next = event.value();
                            experiment_for_colormap.set_overlay_colormap(&next);
                        },
                        option { value: "viridis", "Viridis" }
                        option { value: "magma", "Magma" }
                        option { value: "turbo", "Turbo" }
                        option { value: "plasma", "Plasma" }
                    }
                    label { class: "form-label", "Opacity" }
                    div { class: "range-field",
                        input {
                            class: "panel-range",
                            r#type: "range",
                            min: "0",
                            max: "1",
                            step: "0.05",
                            value: format!("{:.2}", spec.opacity),
                            oninput: move |event| {
                                if let Ok(next) = event.value().parse::<f32>() {
                                    experiment_for_opacity.set_overlay_opacity(next);
                                }
                            }
                        }
                        span { class: "range-field__value", "{spec.opacity:.2}" }
                    }
                    label { class: "form-label", "Resolution" }
                    input {
                        class: "panel-input",
                        r#type: "number",
                        min: "8",
                        step: "8",
                        value: spec.resolution.to_string(),
                        onchange: move |event| {
                            if let Ok(next) = event.value().parse::<u32>() {
                                experiment_for_resolution.set_overlay_resolution(next);
                            }
                        }
                    }
                }
            } else {
                div { class: "panel__placeholder", "Enable the overlay to tune color, opacity, and density." }
            }
        }
    }
}
