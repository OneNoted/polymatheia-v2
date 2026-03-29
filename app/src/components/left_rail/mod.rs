pub mod preset_gallery;
pub mod system_notes;

use dioxus::prelude::*;

use preset_gallery::PresetGallery;
use system_notes::SystemNotes;

#[component]
pub fn LeftRail() -> Element {
    rsx! {
        div { class: "rail-section",
            div { class: "panel__header", "Systems" }
            PresetGallery {}
        }
        div { class: "rail-section",
            div { class: "panel__header", "Notes" }
            SystemNotes {}
        }
    }
}
