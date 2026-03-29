pub mod initial_conditions_panel;
pub mod nbody_panel;
pub mod overlay_panel;
pub mod parameter_panel;
pub mod solver_panel;
pub mod visuals_panel;

use dioxus::prelude::*;

use initial_conditions_panel::InitialConditionsPanel;
use nbody_panel::NBodyPanel;
use overlay_panel::OverlayPanel;
use parameter_panel::ParameterPanel;
use solver_panel::SolverPanel;
use visuals_panel::VisualsPanel;
use crate::state::ExperimentState;

#[component]
pub fn RightRail() -> Element {
    let experiment: ExperimentState = use_context();
    let is_nbody = experiment.is_nbody_mode();

    rsx! {
        if is_nbody {
            div { class: "rail-section",
                div { class: "panel__header", "Celestial Bodies" }
                NBodyPanel {}
            }
        } else {
            div { class: "rail-section",
                div { class: "panel__header", "Parameters" }
                ParameterPanel {}
            }
            div { class: "rail-section",
                div { class: "panel__header", "Initial Conditions" }
                InitialConditionsPanel {}
            }
            div { class: "rail-section",
                div { class: "panel__header", "Solver" }
                SolverPanel {}
            }
        }
        div { class: "rail-section",
            div { class: "panel__header", "Overlay" }
            OverlayPanel {}
        }
        div { class: "rail-section",
            div { class: "panel__header", "Visuals" }
            VisualsPanel {}
        }
    }
}
