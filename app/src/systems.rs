pub use ode_core::system::{ParamSpec, SystemSpec};

pub fn all() -> &'static [&'static SystemSpec] {
    ode_core::presets::all_specs()
}

pub fn by_id(id: &str) -> Option<&'static SystemSpec> {
    ode_core::presets::spec_by_id(id)
}
