use dioxus::prelude::*;

use crate::state::ExperimentState;
use crate::systems;

#[component]
pub fn ParameterPanel() -> Element {
    let experiment: ExperimentState = use_context();
    let system_id = experiment.system_id.read().clone();
    let params = experiment.params.read().clone();
    let param_specs = systems::by_id(&system_id)
        .map(|system| system.params)
        .unwrap_or(&[]);
    let mut experiment_for_reset = experiment.clone();

    rsx! {
        div { class: "parameter-panel",
            div { class: "panel-toolbar",
                div { class: "panel__subheader", "Current system defaults can be reset at any time." }
                button {
                    r#type: "button",
                    class: "btn-ghost panel-toolbar__action",
                    onclick: move |_| experiment_for_reset.reset_current_system(),
                    "Reset"
                }
            }
            for (i, param) in param_specs.iter().enumerate() {
                {
                    let value = params.get(i).copied().unwrap_or(0.0);
                    let mut experiment_for_param = experiment.clone();
                    rsx! {
                        div { class: "param-row",
                            label { class: "param-slider__label", "{param.name}" }
                            input {
                                class: "panel-input param-input",
                                r#type: "number",
                                min: param.min.to_string(),
                                max: param.max.to_string(),
                                step: param.step.to_string(),
                                value: format!("{value:.4}"),
                                onchange: move |event| {
                                    if let Ok(next) = event.value().parse::<f64>() {
                                        experiment_for_param.set_param(i, next);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if param_specs.is_empty() {
                div { class: "panel__placeholder", "Select a system" }
            }
        }
    }
}
