use ode_core::system::{ParamSpec, SystemSpec};

use crate::types::{NBodyBody, NBodyBodyClass, NBodyConfig};

pub const N_BODY_SYSTEM_ID: &str = "nbody-gpu";
pub const N_BODY_CUSTOM_TEMPLATE_ID: &str = "custom";
pub const MIN_NBODY_BODIES: usize = 2;
pub const MAX_NBODY_BODIES: usize = 6;

const EMPTY_PARAMS: [ParamSpec; 0] = [];
const EMPTY_STATE_NAMES: [&str; 0] = [];
const EMPTY_INITIAL: [f64; 0] = [];

#[derive(Clone, Copy)]
pub struct NBodyTemplate {
    pub id: &'static str,
    pub label: &'static str,
}

pub const N_BODY_TEMPLATES: [NBodyTemplate; 4] = [
    NBodyTemplate {
        id: "mini-system",
        label: "Mini System",
    },
    NBodyTemplate {
        id: "binary-orbit",
        label: "Binary Orbit",
    },
    NBodyTemplate {
        id: "figure-eight",
        label: "Figure Eight",
    },
    NBodyTemplate {
        id: N_BODY_CUSTOM_TEMPLATE_ID,
        label: "Custom",
    },
];

pub const N_BODY_BODY_CLASSES: [NBodyBodyClass; 4] = [
    NBodyBodyClass::Star,
    NBodyBodyClass::Rocky,
    NBodyBodyClass::Ice,
    NBodyBodyClass::GasGiant,
];

pub static N_BODY_SPEC: SystemSpec = SystemSpec {
    id: N_BODY_SYSTEM_ID,
    name: "Celestial N-Body",
    equation_hint: "a_i = G * sum_j m_j * r_ij / |r_ij|^3",
    description: "A GPU-backed Newtonian gravity sandbox with editable bodies, masses, and \
        initial states. It uses normalized units, full 3D positions and velocities, and point \
        masses with configurable softening.",
    dim: 0,
    params: &EMPTY_PARAMS,
    state_names: &EMPTY_STATE_NAMES,
    default_initial: &EMPTY_INITIAL,
    default_axes: [0, 1, 2],
    default_transient_time: 0.0,
    t_span: (0.0, 1.0),
};

pub fn default_nbody_config() -> NBodyConfig {
    nbody_template("mini-system")
}

pub fn body_class_density(body_class: &NBodyBodyClass) -> f64 {
    match body_class {
        NBodyBodyClass::Star => 1.4,
        NBodyBodyClass::Rocky => 5.5,
        NBodyBodyClass::Ice => 1.8,
        NBodyBodyClass::GasGiant => 0.7,
    }
}

pub fn body_class_default_color(body_class: &NBodyBodyClass) -> &'static str {
    match body_class {
        NBodyBodyClass::Star => "#f9e2af",
        NBodyBodyClass::Rocky => "#89b4fa",
        NBodyBodyClass::Ice => "#89dceb",
        NBodyBodyClass::GasGiant => "#f5c2e7",
    }
}

pub fn body_class_from_id(id: &str) -> NBodyBodyClass {
    match id {
        "star" => NBodyBodyClass::Star,
        "ice" => NBodyBodyClass::Ice,
        "gas_giant" => NBodyBodyClass::GasGiant,
        _ => NBodyBodyClass::Rocky,
    }
}

pub fn render_radius_for_body(body_class: &NBodyBodyClass, mass: f64) -> f32 {
    let density = body_class_density(body_class).max(1e-6);
    let volume_radius = (mass.max(1e-6) / density).cbrt() as f32;
    (6.0 * volume_radius.powf(1.15)).clamp(1.0, 24.0)
}

pub fn nbody_template(id: &str) -> NBodyConfig {
    match id {
        "binary-orbit" => NBodyConfig {
            template_id: "binary-orbit".to_string(),
            g: 1.0,
            softening: 0.04,
            dt: 0.02,
            step_count: 4_000,
            sample_stride: 4,
            bodies: vec![
                NBodyBody {
                    name: "Primary".to_string(),
                    body_class: NBodyBodyClass::Star,
                    color: body_class_default_color(&NBodyBodyClass::Star).to_string(),
                    mass: 1.0,
                    position: [-6.0, 0.0, 0.0],
                    velocity: [0.0, -0.2041241452, 0.0],
                },
                NBodyBody {
                    name: "Companion".to_string(),
                    body_class: NBodyBodyClass::Star,
                    color: "#cdd6f4".to_string(),
                    mass: 1.0,
                    position: [6.0, 0.0, 0.0],
                    velocity: [0.0, 0.2041241452, 0.0],
                },
            ],
        },
        "figure-eight" => NBodyConfig {
            template_id: "figure-eight".to_string(),
            g: 1.0,
            softening: 0.02,
            dt: 0.008,
            step_count: 12_000,
            sample_stride: 8,
            bodies: vec![
                NBodyBody {
                    name: "Body A".to_string(),
                    body_class: NBodyBodyClass::Rocky,
                    color: "#f38ba8".to_string(),
                    mass: 1.0,
                    position: [0.97000436, -0.24308753, 0.0],
                    velocity: [0.466203685, 0.43236573, 0.0],
                },
                NBodyBody {
                    name: "Body B".to_string(),
                    body_class: NBodyBodyClass::Rocky,
                    color: "#a6e3a1".to_string(),
                    mass: 1.0,
                    position: [-0.97000436, 0.24308753, 0.0],
                    velocity: [0.466203685, 0.43236573, 0.0],
                },
                NBodyBody {
                    name: "Body C".to_string(),
                    body_class: NBodyBodyClass::Rocky,
                    color: "#89dceb".to_string(),
                    mass: 1.0,
                    position: [0.0, 0.0, 0.0],
                    velocity: [-0.93240737, -0.86473146, 0.0],
                },
            ],
        },
        _ => NBodyConfig {
            template_id: "mini-system".to_string(),
            g: 1.0,
            softening: 0.04,
            dt: 0.01,
            step_count: 9_000,
            sample_stride: 2,
            bodies: vec![
                NBodyBody {
                    name: "Helios".to_string(),
                    body_class: NBodyBodyClass::Star,
                    color: body_class_default_color(&NBodyBodyClass::Star).to_string(),
                    mass: 24.0,
                    position: [0.0, 0.0, 0.0],
                    velocity: [0.0, 0.0, -0.0474583284],
                },
                NBodyBody {
                    name: "Iris".to_string(),
                    body_class: NBodyBodyClass::Rocky,
                    color: body_class_default_color(&NBodyBodyClass::Rocky).to_string(),
                    mass: 0.9,
                    position: [8.5, 0.0, 0.0],
                    velocity: [0.0, 0.0, 1.6803361008],
                },
                NBodyBody {
                    name: "Nyx".to_string(),
                    body_class: NBodyBodyClass::Ice,
                    color: body_class_default_color(&NBodyBodyClass::Ice).to_string(),
                    mass: 0.3,
                    position: [-15.5, 0.0, 0.0],
                    velocity: [0.0, 0.0, -1.2443420337],
                },
            ],
        },
    }
}

pub fn default_body(index: usize) -> NBodyBody {
    const COLORS: [&str; 6] = [
        "#f38ba8", "#fab387", "#f9e2af", "#a6e3a1", "#89b4fa", "#cba6f7",
    ];

    let radius = 8.0 + index as f64 * 3.0;
    let angle = index as f64 * 0.9;
    let speed = (1.0 / radius.max(1.0)).sqrt();
    let body_class = NBodyBodyClass::Rocky;

    NBodyBody {
        name: format!("Body {}", index + 1),
        body_class,
        color: if index < COLORS.len() {
            COLORS[index].to_string()
        } else {
            body_class_default_color(&body_class).to_string()
        },
        mass: 0.5 + index as f64 * 0.15,
        position: [radius * angle.cos(), 0.0, radius * angle.sin()],
        velocity: [-speed * angle.sin(), 0.0, speed * angle.cos()],
    }
}
