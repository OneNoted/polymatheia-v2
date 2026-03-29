use dioxus::prelude::*;

use crate::hooks::use_visualizer::use_visualizer;

const CANVAS_ID: &str = "scene-canvas";

#[component]
pub fn SceneViewport() -> Element {
    use_visualizer(CANVAS_ID);

    rsx! {
        div { class: "scene-viewport",
            canvas {
                id: CANVAS_ID,
                class: "scene-canvas",
            }
        }
    }
}
