use dioxus::prelude::*;

use crate::state::ExperimentState;
use crate::systems;

#[component]
pub fn SystemNotes() -> Element {
    let experiment: ExperimentState = use_context();
    let system_id = experiment.system_id.read();
    let description = systems::by_id(&system_id)
        .map(|system| system.description)
        .unwrap_or("Select a system to view its description.");

    rsx! {
        div { class: "system-notes",
            p { class: "system-notes__text", "{description}" }
        }
    }
}
