use dioxus::prelude::*;

use crate::bridge;
use crate::state::ExperimentState;
use crate::systems;

/// Hook that manages the visualizer bridge lifecycle.
/// Initializes on mount, sends updates when state changes, disposes on drop.
pub fn use_visualizer(canvas_id: &str) {
    let canvas_id = canvas_id.to_string();
    let experiment: ExperimentState = use_context();

    // Initialize the bridge once the canvas is in the DOM
    let mut init_done = use_signal(|| false);

    use_effect(move || {
        if !*init_done.read() {
            bridge::init(&canvas_id);
            init_done.set(true);
        }
    });

    use_drop(bridge::dispose);

    // Send status updates
    use_effect(move || {
        if !*init_done.read() {
            return;
        }

        let status = experiment.status.read();
        let status_str = status.as_str().to_string();
        bridge::set_status(&status_str);
    });

    use_effect(move || {
        if !*init_done.read() {
            return;
        }

        let preset = experiment.system_id.read().clone();
        bridge::set_camera_preset(&preset, true);
    });

    use_effect(move || {
        if !*init_done.read() {
            return;
        }

        let system_id = experiment.system_id.read().clone();
        if systems::is_nbody(&system_id) {
            bridge::set_overlay(None);
        } else {
            let overlay = experiment.overlay.read().clone();
            bridge::set_overlay(overlay.as_ref());
        }
    });

    use_effect(move || {
        if !*init_done.read() {
            return;
        }

        let render_visuals = experiment.render_visuals.read().clone();
        bridge::set_render_visuals(&render_visuals);
    });

    use_effect(move || {
        if !*init_done.read() {
            return;
        }

        let system_id = experiment.system_id.read().clone();
        if systems::is_nbody(&system_id) {
            let scene = experiment.nbody_render.read().clone();
            bridge::set_nbody_scene(scene.as_ref());
            bridge::set_trajectory_buffer(None);
        } else {
            let packed = experiment.render.read().clone();
            bridge::set_trajectory_buffer(packed.as_ref());
            bridge::set_nbody_scene(None);
        }
    });
}
