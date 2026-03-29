use dioxus::prelude::*;

use crate::bridge;
use crate::browser;
use crate::state::{ExperimentState, SimStatus};

use super::bottom_strip::BottomStrip;
use super::center::scene_viewport::SceneViewport;
use super::center::status_overlay::StatusOverlay;
use super::left_rail::LeftRail;
use super::right_rail::RightRail;

#[component]
pub fn CockpitLayout() -> Element {
    let experiment: ExperimentState = use_context();
    let mut left_rail_open = use_signal(|| false);
    let mut share_label = use_signal(|| "Share".to_string());
    let mut export_label = use_signal(|| "Export".to_string());

    rsx! {
        // Atmospheric overlays
        div { class: "noise-overlay" }
        div { class: "scanline-overlay" }

        // Boot sequence overlay
        div { class: "boot-overlay", id: "boot-overlay",
            div { class: "boot-title", "POLYMATHEIA" }
            div { class: "boot-scanline" }
        }

        div { class: "cockpit",
            // Header
            header { class: "cockpit__header",
                div { class: "header__logo",
                    span { class: "logo-text", "POLYMATHEIA" }
                    span { class: "logo-version", "v2" }
                }
                button {
                    r#type: "button",
                    class: "btn-ghost header__btn header__rail-toggle",
                    onclick: move |_| {
                        let is_open = *left_rail_open.read();
                        left_rail_open.set(!is_open);
                    },
                    if *left_rail_open.read() { "Hide Systems" } else { "Systems" }
                }
                div { class: "header__spacer" }
                div { class: "header__actions",
                    button {
                        r#type: "button",
                        class: "btn-ghost header__btn",
                        onclick: move |_| {
                            let mut experiment = experiment.clone();
                            let share_state = experiment.share_state();
                            match browser::update_share_hash(&share_state) {
                                Ok(url) => {
                                    browser::copy_text_to_clipboard(url);
                                    share_label.set("Copied".to_string());
                                }
                                Err(error) => {
                                    experiment.status.set(SimStatus::InvalidParams(error));
                                    share_label.set("Share".to_string());
                                }
                            }
                        },
                        "{share_label.read()}"
                    }
                    button {
                        r#type: "button",
                        class: "btn-ghost header__btn",
                        onclick: move |_| {
                            if let Some(frame) = bridge::capture_frame() {
                                if browser::download_data_url("polymatheia-frame.png", &frame).is_ok() {
                                    export_label.set("Saved".to_string());
                                }
                            }
                        },
                        "{export_label.read()}"
                    }
                }
            }

            // Left rail: presets + notes
            aside {
                class: "cockpit__left-rail",
                "data-open": if *left_rail_open.read() { "true" } else { "false" },
                LeftRail {}
            }

            // Center: 3D viewport
            main { class: "cockpit__viewport",
                SceneViewport {}
                StatusOverlay {}
            }

            // Right rail: parameters + controls
            aside { class: "cockpit__right-rail",
                RightRail {}
            }

            // Bottom strip: time series + readouts
            footer { class: "cockpit__bottom-strip",
                BottomStrip {}
            }
        }
    }
}
