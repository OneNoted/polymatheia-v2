use dioxus::prelude::*;

use crate::state::ExperimentState;
use crate::systems;

#[component]
pub fn PresetGallery() -> Element {
    let experiment: ExperimentState = use_context();
    let presets = systems::all();

    rsx! {
        div { class: "preset-gallery",
            for system in presets.into_iter() {
                {
                    let id = system.id.to_string();
                    let is_active = *experiment.system_id.read() == system.id;
                    let mut experiment_for_click = experiment.clone();
                    rsx! {
                        button {
                            r#type: "button",
                            class: if is_active { "preset-card preset-card--active" } else { "preset-card" },
                            "data-preset": system.id,
                            onclick: {
                                let id = id.clone();
                                move |_| {
                                    experiment_for_click.set_system(&id);
                                }
                            },
                            div { class: "preset-card__name", "{system.name}" }
                            div { class: "preset-card__equation", "{system.equation_hint}" }
                        }
                    }
                }
            }
        }
    }
}
