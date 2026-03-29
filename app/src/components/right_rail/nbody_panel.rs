use dioxus::prelude::*;

use crate::nbody::{
    body_class_density, render_radius_for_body, MIN_NBODY_BODIES, N_BODY_BODY_CLASSES,
    N_BODY_CUSTOM_TEMPLATE_ID, N_BODY_TEMPLATES,
};
use crate::state::ExperimentState;

const AXES: [(&str, usize); 3] = [("x", 0), ("y", 1), ("z", 2)];

#[component]
pub fn NBodyPanel() -> Element {
    let experiment: ExperimentState = use_context();
    let nbody = experiment.nbody.read().clone();
    let body_count = nbody.bodies.len();
    let mut experiment_for_template = experiment.clone();
    let mut experiment_for_add = experiment.clone();

    rsx! {
        div { class: "solver-panel",
            div { class: "form-grid",
                label { class: "form-label", "Template" }
                select {
                    class: "panel-select",
                    value: nbody.template_id.clone(),
                    onchange: move |event| {
                        let next = event.value();
                        if next != N_BODY_CUSTOM_TEMPLATE_ID {
                            experiment_for_template.set_nbody_template(&next);
                        }
                    },
                    for template in N_BODY_TEMPLATES {
                        option {
                            value: template.id,
                            disabled: template.id == N_BODY_CUSTOM_TEMPLATE_ID,
                            "{template.label}"
                        }
                    }
                }
                label { class: "form-label", "Bodies" }
                div { class: "range-field",
                    span { class: "range-field__value", "{body_count}" }
                    button {
                        r#type: "button",
                        class: "btn-ghost btn-reset",
                        disabled: body_count >= crate::nbody::MAX_NBODY_BODIES,
                        onclick: move |_| experiment_for_add.add_nbody_body(),
                        "Add Body"
                    }
                }
                label { class: "form-label", "Gravity G" }
                {
                    let mut experiment_for_g = experiment.clone();
                    rsx! {
                        input {
                            class: "panel-input",
                            r#type: "number",
                            min: "0.000001",
                            step: "0.01",
                            value: format!("{:.4}", nbody.g),
                            onchange: move |event| {
                                if let Ok(next) = event.value().parse::<f64>() {
                                    experiment_for_g.set_nbody_gravity(next);
                                }
                            }
                        }
                    }
                }
                label { class: "form-label", "Softening" }
                {
                    let mut experiment_for_softening = experiment.clone();
                    rsx! {
                        input {
                            class: "panel-input",
                            r#type: "number",
                            min: "0",
                            step: "0.01",
                            value: format!("{:.4}", nbody.softening),
                            onchange: move |event| {
                                if let Ok(next) = event.value().parse::<f64>() {
                                    experiment_for_softening.set_nbody_softening(next);
                                }
                            }
                        }
                    }
                }
                label { class: "form-label", "dt" }
                {
                    let mut experiment_for_dt = experiment.clone();
                    rsx! {
                        input {
                            class: "panel-input",
                            r#type: "number",
                            min: "0.00001",
                            step: "0.001",
                            value: format!("{:.5}", nbody.dt),
                            onchange: move |event| {
                                if let Ok(next) = event.value().parse::<f64>() {
                                    experiment_for_dt.set_nbody_dt(next);
                                }
                            }
                        }
                    }
                }
                label { class: "form-label", "Steps" }
                {
                    let mut experiment_for_steps = experiment.clone();
                    rsx! {
                        input {
                            class: "panel-input",
                            r#type: "number",
                            min: "1",
                            step: "100",
                            value: nbody.step_count.to_string(),
                            onchange: move |event| {
                                if let Ok(next) = event.value().parse::<usize>() {
                                    experiment_for_steps.set_nbody_step_count(next);
                                }
                            }
                        }
                    }
                }
                label { class: "form-label", "Sample stride" }
                {
                    let mut experiment_for_stride = experiment.clone();
                    rsx! {
                        input {
                            class: "panel-input",
                            r#type: "number",
                            min: "1",
                            step: "1",
                            value: nbody.sample_stride.to_string(),
                            onchange: move |event| {
                                if let Ok(next) = event.value().parse::<usize>() {
                                    experiment_for_stride.set_nbody_sample_stride(next);
                                }
                            }
                        }
                    }
                }
            }

            div { class: "parameter-panel",
                for (index, body) in nbody.bodies.iter().enumerate() {
                    {
                        let can_remove = body_count > MIN_NBODY_BODIES;
                        let density = body_class_density(&body.body_class);
                        let derived_radius = render_radius_for_body(&body.body_class, body.mass);
                        let mut experiment_for_remove = experiment.clone();
                        rsx! {
                            div { class: "rail-section",
                                div { class: "panel__header",
                                    "{body.name}"
                                    if can_remove {
                                        button {
                                            r#type: "button",
                                            class: "btn-ghost btn-reset",
                                            onclick: move |_| experiment_for_remove.remove_nbody_body(index),
                                            "Remove"
                                        }
                                    }
                                }
                                div { class: "form-grid",
                                    label { class: "form-label", "Name" }
                                    {
                                        let mut experiment_for_name = experiment.clone();
                                        let name = body.name.clone();
                                        rsx! {
                                            input {
                                                class: "panel-input",
                                                r#type: "text",
                                                value: name,
                                                onchange: move |event| {
                                                    experiment_for_name.set_nbody_body_name(index, &event.value());
                                                }
                                            }
                                        }
                                    }
                                    label { class: "form-label", "Class" }
                                    {
                                        let mut experiment_for_class = experiment.clone();
                                        let class_value = body.body_class.as_str();
                                        rsx! {
                                            select {
                                                class: "panel-select",
                                                value: class_value,
                                                onchange: move |event| {
                                                    experiment_for_class.set_nbody_body_class(index, &event.value());
                                                },
                                                for body_class in N_BODY_BODY_CLASSES {
                                                    option {
                                                        value: body_class.as_str(),
                                                        "{body_class.label()}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    label { class: "form-label", "Color" }
                                    {
                                        let mut experiment_for_color = experiment.clone();
                                        let color = body.color.clone();
                                        rsx! {
                                            input {
                                                class: "panel-input",
                                                r#type: "color",
                                                value: color,
                                                onchange: move |event| {
                                                    experiment_for_color.set_nbody_body_color(index, &event.value());
                                                }
                                            }
                                        }
                                    }
                                    label { class: "form-label", "Mass" }
                                    {
                                        let mut experiment_for_mass = experiment.clone();
                                        rsx! {
                                            input {
                                                class: "panel-input",
                                                r#type: "number",
                                                min: "0.000001",
                                                step: "0.01",
                                                value: format!("{:.4}", body.mass),
                                                onchange: move |event| {
                                                    if let Ok(next) = event.value().parse::<f64>() {
                                                        experiment_for_mass.set_nbody_body_mass(index, next);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    label { class: "form-label", "Density" }
                                    div { class: "panel__placeholder",
                                        {format!("{density:.2}")}
                                    }
                                    label { class: "form-label", "Render radius" }
                                    div { class: "panel__placeholder",
                                        {format!("{derived_radius:.2}")}
                                    }
                                    label { class: "form-label", "Position" }
                                    div { class: "form-grid",
                                        for (axis_label, axis) in AXES {
                                            {
                                                let value = body.position[axis];
                                                let mut experiment_for_axis = experiment.clone();
                                                rsx! {
                                                    label { class: "form-label", "{axis_label}" }
                                                    input {
                                                        class: "panel-input",
                                                        r#type: "number",
                                                        step: "0.01",
                                                        value: format!("{value:.4}"),
                                                        onchange: move |event| {
                                                            if let Ok(next) = event.value().parse::<f64>() {
                                                                experiment_for_axis.set_nbody_body_position(index, axis, next);
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    label { class: "form-label", "Velocity" }
                                    div { class: "form-grid",
                                        for (axis_label, axis) in AXES {
                                            {
                                                let value = body.velocity[axis];
                                                let mut experiment_for_axis = experiment.clone();
                                                rsx! {
                                                    label { class: "form-label", "{axis_label}" }
                                                    input {
                                                        class: "panel-input",
                                                        r#type: "number",
                                                        step: "0.01",
                                                        value: format!("{value:.4}"),
                                                        onchange: move |event| {
                                                            if let Ok(next) = event.value().parse::<f64>() {
                                                                experiment_for_axis.set_nbody_body_velocity(index, axis, next);
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
