use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use ode_core::solver::simulate_system;
use ode_core::types::MAX_RENDER_POINTS;

use crate::state::{ExperimentState, SimStatus};
use crate::types::SimCompletionStatus;

pub fn use_simulation() {
    let experiment: ExperimentState = use_context();

    use_effect(move || {
        let generation = *experiment.generation.read();
        let system_id = experiment.system_id.read().clone();
        let params = experiment.params.read().clone();
        let initial = experiment.initial.read().clone();
        let solver_config = experiment.solver_config.read().clone();
        let mut experiment_for_run = experiment.clone();

        spawn(async move {
            TimeoutFuture::new(0).await;
            experiment_for_run.status.set(SimStatus::Recomputing);

            let simulation = simulate_system(&system_id, &params, &initial, &solver_config);
            if *experiment_for_run.generation.read() != generation {
                return;
            }

            match simulation {
                Ok(run_result) => {
                    let packed = run_result.trajectory.pack_for_render(MAX_RENDER_POINTS);
                    let next_status = match run_result.status {
                        SimCompletionStatus::Complete => SimStatus::Idle,
                        SimCompletionStatus::Diverged { at_t } => SimStatus::Diverged { at_t },
                        SimCompletionStatus::MaxStepsReached => SimStatus::MaxStepsReached,
                    };

                    experiment_for_run.render.set(Some(packed));
                    experiment_for_run.result.set(Some(run_result));
                    experiment_for_run.status.set(next_status);
                }
                Err(error) => {
                    experiment_for_run.render.set(None);
                    experiment_for_run.result.set(None);
                    experiment_for_run
                        .status
                        .set(SimStatus::InvalidParams(error.to_string()));
                }
            }
        });
    });
}
