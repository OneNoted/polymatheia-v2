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
    let detail = match &*status {
        SimStatus::Diverged { at_t } => Some(format!("Trajectory diverged near t={at_t:.4}")),
        SimStatus::InvalidParams(message) | SimStatus::Unsupported(message) => {
            Some(message.clone())
        }
        _ => None,
    };

    rsx! {
        div { class: "status-hud",
            div { class: badge_class,
                span { class: "status-dot" }
                span { "{label}" }
            }
            if let Some(detail) = detail {
                div { class: "panel__placeholder", "{detail}" }
            }
        }
    }
}
