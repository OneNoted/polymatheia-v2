use dioxus::prelude::*;

use crate::state::ExperimentState;
use crate::systems;

#[component]
pub fn InitialConditionsPanel() -> Element {
    let experiment: ExperimentState = use_context();
    let system_id = experiment.system_id.read().clone();
    let initial = experiment.initial.read().clone();
    let state_names = systems::by_id(&system_id)
        .map(|system| system.state_names)
        .unwrap_or(&[]);

    rsx! {
        div { class: "parameter-panel",
            div { class: "panel__subheader", "Starting state values for the current trajectory." }
            for (i, label) in state_names.iter().enumerate() {
                {
                    let value = initial.get(i).copied().unwrap_or(0.0);
                    let mut experiment_for_initial = experiment.clone();
                    rsx! {
                        div { class: "param-row",
                            label { class: "param-slider__label", "{label}" }
                            input {
                                class: "panel-input param-input",
                                r#type: "number",
                                step: "any",
                                value: format!("{value:.4}"),
                                onchange: move |event| {
                                    if let Ok(next) = event.value().parse::<f64>() {
                                        experiment_for_initial.set_initial(i, next);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
