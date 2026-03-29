use dioxus::prelude::*;

use crate::components::layout::CockpitLayout;
use crate::hooks::use_simulation::use_simulation;

#[component]
pub fn Simulator() -> Element {
    use_simulation();

    rsx! {
        CockpitLayout {}
    }
}
