use dioxus::prelude::*;

use crate::state::{ExperimentState, SimStatus};

#[component]
pub fn StatusOverlay() -> Element {
    let experiment: ExperimentState = use_context();
    let status = experiment.status.read();

    let (badge_class, label) = match &*status {
        SimStatus::Idle => ("status-badge status-badge--running", "READY"),
        SimStatus::Running => ("status-badge status-badge--running", "RUNNING"),
        SimStatus::Paused => ("status-badge status-badge--paused", "PAUSED"),
        SimStatus::Recomputing => ("status-badge status-badge--recomputing", "RECOMPUTING"),
        SimStatus::MaxStepsReached => ("status-badge status-badge--paused", "LIMIT"),
        SimStatus::Diverged { .. } => ("status-badge status-badge--diverged", "DIVERGED"),
        SimStatus::InvalidParams(_) => ("status-badge status-badge--diverged", "INVALID"),
        SimStatus::Unsupported(_) => ("status-badge status-badge--paused", "UNSUPPORTED"),
    };

    rsx! {
        div { class: "status-hud",
            div { class: badge_class,
                span { class: "status-dot" }
                span { "{label}" }
            }
        }
    }
}
