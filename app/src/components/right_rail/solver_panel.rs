use dioxus::prelude::*;

use crate::state::ExperimentState;
use crate::types::SolverMethod;

#[component]
pub fn SolverPanel() -> Element {
    let experiment: ExperimentState = use_context();
    let config = experiment.solver_config.read().clone();
    let render_tail_time = *experiment.render_tail_time.read();
    let render_particle_count = *experiment.render_particle_count.read();
    let mut experiment_for_method = experiment.clone();
    let mut experiment_for_steps = experiment.clone();

    let method_value = match &config.method {
        SolverMethod::Rk4 { .. } => "rk4",
        SolverMethod::Dopri5 { .. } => "dopri5",
        SolverMethod::Dop853 { .. } => "dop853",
    };

    rsx! {
        div { class: "solver-panel",
            div { class: "form-grid",
                label { class: "form-label", "Method" }
                select {
                    class: "panel-select",
                    value: method_value,
                    onchange: move |event| {
                        let next = event.value();
                        experiment_for_method.set_solver_method(&next);
                    },
                    option { value: "dopri5", "Dopri5 (Adaptive)" }
                    option { value: "dop853", "DOP853 (High-Fidelity)" }
                    option { value: "rk4", "RK4 (Fixed)" }
                }
                label { class: "form-label", "Max steps" }
                input {
                    class: "panel-input",
                    r#type: "number",
                    min: "1",
                    step: "1000",
                    value: config.max_steps.to_string(),
                    onchange: move |event| {
                        if let Ok(next) = event.value().parse::<usize>() {
                            experiment_for_steps.set_solver_max_steps(next);
                        }
                    }
                }
                label { class: "form-label", "Discard t" }
                {
                    let mut experiment_for_discard = experiment.clone();
                    let discard = config.discard_transient_time;
                    rsx! {
                        input {
                            class: "panel-input",
                            r#type: "number",
                            min: "0",
                            step: "0.1",
                            value: format!("{discard:.2}"),
                            onchange: move |event| {
                                if let Ok(next) = event.value().parse::<f64>() {
                                    experiment_for_discard.set_solver_discard_transient_time(next);
                                }
                            }
                        }
                    }
                }
                label { class: "form-label", "Tail t" }
                {
                    let mut experiment_for_tail = experiment.clone();
                    rsx! {
                        input {
                            class: "panel-input",
                            r#type: "number",
                            min: "0",
                            step: "0.1",
                            value: format!("{render_tail_time:.2}"),
                            onchange: move |event| {
                                if let Ok(next) = event.value().parse::<f64>() {
                                    experiment_for_tail.set_render_tail_time(next);
                                }
                            }
                        }
                    }
                }
                label { class: "form-label", "Particles" }
                {
                    let mut experiment_for_particles = experiment.clone();
                    rsx! {
                        input {
                            class: "panel-input",
                            r#type: "number",
                            min: "2",
                            step: "1000",
                            value: render_particle_count.to_string(),
                            onchange: move |event| {
                                if let Ok(next) = event.value().parse::<usize>() {
                                    experiment_for_particles.set_render_particle_count(next);
                                }
                            }
                        }
                    }
                }
            }
            match &config.method {
                SolverMethod::Rk4 { dt } => {
                    let mut experiment_for_dt = experiment.clone();
                    rsx! {
                    div { class: "form-grid",
                        label { class: "form-label", "dt" }
                        input {
                            class: "panel-input",
                            r#type: "number",
                            min: "0.00001",
                            step: "0.0001",
                            value: format!("{dt:.5}"),
                            onchange: move |event| {
                                if let Ok(next) = event.value().parse::<f64>() {
                                    experiment_for_dt.set_solver_dt(next);
                                }
                            }
                        }
                    }
                }
                },
                SolverMethod::Dopri5 { atol, rtol } | SolverMethod::Dop853 { atol, rtol } => {
                    let mut experiment_for_atol = experiment.clone();
                    let mut experiment_for_rtol = experiment.clone();
                    rsx! {
                    div { class: "form-grid",
                        label { class: "form-label", "Abs tol" }
                        input {
                            class: "panel-input",
                            r#type: "number",
                            min: "0.000000000001",
                            step: "0.00000001",
                            value: format!("{atol:.8}"),
                            onchange: move |event| {
                                if let Ok(next) = event.value().parse::<f64>() {
                                    experiment_for_atol.set_solver_atol(next);
                                }
                            }
                        }
                        label { class: "form-label", "Rel tol" }
                        input {
                            class: "panel-input",
                            r#type: "number",
                            min: "0.000000000001",
                            step: "0.00000001",
                            value: format!("{rtol:.8}"),
                            onchange: move |event| {
                                if let Ok(next) = event.value().parse::<f64>() {
                                    experiment_for_rtol.set_solver_rtol(next);
                                }
                            }
                        }
                    }
                }
                },
            }
        }
    }
}
