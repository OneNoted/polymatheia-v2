use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct ParamSpec {
    pub name: &'static str,
    pub default: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

/// System specification — constructed only from preset constants, never deserialized.
#[derive(Clone, Debug, Serialize)]
pub struct SystemSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub equation_hint: &'static str,
    pub description: &'static str,
    pub dim: usize,
    pub params: &'static [ParamSpec],
    pub state_names: &'static [&'static str],
    pub default_initial: &'static [f64],
    pub default_axes: [usize; 3],
    pub default_transient_time: f64,
    pub t_span: (f64, f64),
}

pub trait OdeSystem: Send + Sync {
    fn dim(&self) -> usize;
    fn rhs(&self, t: f64, state: &[f64], params: &[f64], out: &mut [f64]);
    fn spec(&self) -> &SystemSpec;
}
