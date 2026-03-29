use dioxus::prelude::*;

use crate::browser;
use crate::pages::simulator::Simulator;
use crate::state::{ExperimentState, SimStatus};

#[derive(Clone, Routable, Debug, PartialEq)]
enum Route {
    #[route("/")]
    Simulator {},
}

#[component]
pub fn App() -> Element {
    // Provide experiment state to the entire app
    use_context_provider(|| {
        let mut experiment = ExperimentState::lorenz_default();

        match browser::share_state_from_hash() {
            Ok(Some(share_state)) => {
                if let Err(error) = experiment.apply_share_state(share_state) {
                    experiment.status.set(SimStatus::InvalidParams(error));
                }
            }
            Ok(None) => {}
            Err(error) => {
                experiment.status.set(SimStatus::InvalidParams(error));
            }
        }

        experiment
    });

    rsx! {
        Router::<Route> {}
    }
}
