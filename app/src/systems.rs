use crate::nbody::{N_BODY_SPEC, N_BODY_SYSTEM_ID};

pub use ode_core::system::{ParamSpec, SystemSpec};

pub fn all() -> Vec<&'static SystemSpec> {
    let mut systems = ode_core::presets::all_specs().to_vec();
    systems.push(&N_BODY_SPEC);
    systems
}

pub fn by_id(id: &str) -> Option<&'static SystemSpec> {
    if id == N_BODY_SYSTEM_ID {
        Some(&N_BODY_SPEC)
    } else {
        ode_core::presets::spec_by_id(id)
    }
}

pub fn is_nbody(id: &str) -> bool {
    id == N_BODY_SYSTEM_ID
}
