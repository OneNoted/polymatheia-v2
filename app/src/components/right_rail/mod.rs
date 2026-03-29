pub mod initial_conditions_panel;
pub mod overlay_panel;
pub mod parameter_panel;
pub mod solver_panel;
pub mod visuals_panel;

use dioxus::prelude::*;

use initial_conditions_panel::InitialConditionsPanel;
use overlay_panel::OverlayPanel;
use parameter_panel::ParameterPanel;
use solver_panel::SolverPanel;
use visuals_panel::VisualsPanel;

#[component]
pub fn RightRail() -> Element {
    rsx! {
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
