use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use ode_core::solver::simulate_system;

use crate::bridge;
use crate::state::{ExperimentState, SimStatus};
use crate::systems;
use crate::types::SimCompletionStatus;

pub fn use_simulation() {
    let experiment: ExperimentState = use_context();
    let experiment_for_simulation = experiment.clone();
    let experiment_for_render = experiment.clone();

    use_effect(move || {
        let generation = *experiment_for_simulation.generation.read();
        let system_id = experiment_for_simulation.system_id.read().clone();
        let params = experiment_for_simulation.params.read().clone();
        let initial = experiment_for_simulation.initial.read().clone();
        let solver_config = experiment_for_simulation.solver_config.read().clone();
        let nbody = experiment_for_simulation.nbody.read().clone();
        let mut experiment_for_run = experiment_for_simulation.clone();

        spawn(async move {
            TimeoutFuture::new(0).await;
            experiment_for_run.status.set(SimStatus::Recomputing);

            if systems::is_nbody(&system_id) {
                if let Err(error) = nbody.validate() {
                    experiment_for_run
                        .status
                        .set(SimStatus::InvalidParams(error));
                    experiment_for_run.result.set(None);
                    experiment_for_run.render.set(None);
                    experiment_for_run.nbody_result.set(None);
                    experiment_for_run.nbody_render.set(None);
                    return;
                }

                match bridge::simulate_nbody(&nbody).await {
                    Ok(run_result) => {
                        if *experiment_for_run.generation.read() != generation {
                            return;
                        }

                        if let Err(error) = run_result.validate() {
                            experiment_for_run
                                .status
                                .set(SimStatus::InvalidParams(error));
                            experiment_for_run.nbody_result.set(None);
                            experiment_for_run.nbody_render.set(None);
                            return;
                        }

                        experiment_for_run.result.set(None);
                        experiment_for_run.render.set(None);
                        experiment_for_run.nbody_result.set(Some(run_result));
                        experiment_for_run.status.set(SimStatus::Idle);
                    }
                    Err(error) => {
                        if *experiment_for_run.generation.read() != generation {
                            return;
                        }
                        experiment_for_run.result.set(None);
                        experiment_for_run.render.set(None);
                        experiment_for_run.nbody_result.set(None);
                        experiment_for_run.nbody_render.set(None);
                        experiment_for_run.status.set(SimStatus::Unsupported(error));
                    }
                }
                return;
            }

            let simulation = simulate_system(&system_id, &params, &initial, &solver_config);
            if *experiment_for_run.generation.read() != generation {
                return;
            }

            match simulation {
                Ok(run_result) => {
                    let next_status = match run_result.status {
                        SimCompletionStatus::Complete => SimStatus::Idle,
                        SimCompletionStatus::Diverged { at_t } => SimStatus::Diverged { at_t },
                        SimCompletionStatus::MaxStepsReached => SimStatus::MaxStepsReached,
                    };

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

    use_effect(move || {
        let result = experiment_for_render.result.read().clone();
        let nbody_result = experiment_for_render.nbody_result.read().clone();
        let render_tail_time = *experiment_for_render.render_tail_time.read();
        let render_particle_count = *experiment_for_render.render_particle_count.read();
        let mut experiment_for_render_state = experiment_for_render.clone();

        if let Some(result) = nbody_result {
            let packed = result.pack_for_render();
            experiment_for_render_state.nbody_render.set(Some(packed));
            experiment_for_render_state.render.set(None);
            return;
        }

        match result {
            Some(result) => {
                let packed = result
                    .trajectory
                    .pack_for_render(render_particle_count, render_tail_time);
                experiment_for_render_state.render.set(Some(packed));
                experiment_for_render_state.nbody_render.set(None);
            }
            None => {
                experiment_for_render_state.render.set(None);
                experiment_for_render_state.nbody_render.set(None);
            }
        }
    });
}
