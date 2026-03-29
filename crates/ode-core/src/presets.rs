use crate::system::{OdeSystem, ParamSpec, SystemSpec};

pub struct BuiltinSystem {
    spec: &'static SystemSpec,
    rhs_fn: fn(f64, &[f64], &[f64], &mut [f64]),
}

impl BuiltinSystem {
    pub const fn new(
        spec: &'static SystemSpec,
        rhs_fn: fn(f64, &[f64], &[f64], &mut [f64]),
    ) -> Self {
        Self { spec, rhs_fn }
    }
}

impl OdeSystem for BuiltinSystem {
    fn dim(&self) -> usize {
        self.spec.dim
    }

    fn rhs(&self, t: f64, state: &[f64], params: &[f64], out: &mut [f64]) {
        (self.rhs_fn)(t, state, params, out);
    }

    fn spec(&self) -> &SystemSpec {
        self.spec
    }
}

const LORENZ_PARAMS: [ParamSpec; 3] = [
    ParamSpec {
        name: "sigma",
        default: 10.0,
        min: 0.1,
        max: 40.0,
        step: 0.1,
    },
    ParamSpec {
        name: "rho",
        default: 28.0,
        min: 0.1,
        max: 60.0,
        step: 0.1,
    },
    ParamSpec {
        name: "beta",
        default: 8.0 / 3.0,
        min: 0.1,
        max: 8.0,
        step: 0.01,
    },
];

const ROSSLER_PARAMS: [ParamSpec; 3] = [
    ParamSpec {
        name: "a",
        default: 0.2,
        min: 0.01,
        max: 2.0,
        step: 0.01,
    },
    ParamSpec {
        name: "b",
        default: 0.2,
        min: 0.01,
        max: 2.0,
        step: 0.01,
    },
    ParamSpec {
        name: "c",
        default: 5.7,
        min: 0.1,
        max: 20.0,
        step: 0.1,
    },
];

const CHEN_PARAMS: [ParamSpec; 3] = [
    ParamSpec {
        name: "a",
        default: 35.0,
        min: 0.1,
        max: 60.0,
        step: 0.1,
    },
    ParamSpec {
        name: "b",
        default: 3.0,
        min: 0.1,
        max: 12.0,
        step: 0.05,
    },
    ParamSpec {
        name: "c",
        default: 28.0,
        min: 0.1,
        max: 60.0,
        step: 0.1,
    },
];

const DOUBLE_PENDULUM_PARAMS: [ParamSpec; 5] = [
    ParamSpec {
        name: "m1",
        default: 1.0,
        min: 0.1,
        max: 10.0,
        step: 0.1,
    },
    ParamSpec {
        name: "m2",
        default: 1.0,
        min: 0.1,
        max: 10.0,
        step: 0.1,
    },
    ParamSpec {
        name: "l1",
        default: 1.0,
        min: 0.1,
        max: 5.0,
        step: 0.05,
    },
    ParamSpec {
        name: "l2",
        default: 1.0,
        min: 0.1,
        max: 5.0,
        step: 0.05,
    },
    ParamSpec {
        name: "g",
        default: 9.81,
        min: 0.1,
        max: 20.0,
        step: 0.1,
    },
];

const DUFFING_PARAMS: [ParamSpec; 5] = [
    ParamSpec {
        name: "alpha",
        default: -1.0,
        min: -4.0,
        max: 4.0,
        step: 0.05,
    },
    ParamSpec {
        name: "beta",
        default: 1.0,
        min: 0.1,
        max: 4.0,
        step: 0.05,
    },
    ParamSpec {
        name: "gamma",
        default: 0.35,
        min: 0.0,
        max: 2.5,
        step: 0.01,
    },
    ParamSpec {
        name: "delta",
        default: 0.2,
        min: 0.01,
        max: 2.0,
        step: 0.01,
    },
    ParamSpec {
        name: "omega",
        default: 1.2,
        min: 0.1,
        max: 4.0,
        step: 0.01,
    },
];

const LOTKA_VOLTERRA_PARAMS: [ParamSpec; 4] = [
    ParamSpec {
        name: "alpha",
        default: 1.1,
        min: 0.1,
        max: 4.0,
        step: 0.01,
    },
    ParamSpec {
        name: "beta",
        default: 0.4,
        min: 0.01,
        max: 2.0,
        step: 0.01,
    },
    ParamSpec {
        name: "delta",
        default: 0.1,
        min: 0.01,
        max: 2.0,
        step: 0.01,
    },
    ParamSpec {
        name: "gamma",
        default: 0.4,
        min: 0.01,
        max: 2.0,
        step: 0.01,
    },
];

const FITZHUGH_NAGUMO_PARAMS: [ParamSpec; 4] = [
    ParamSpec {
        name: "a",
        default: 0.7,
        min: 0.1,
        max: 2.0,
        step: 0.01,
    },
    ParamSpec {
        name: "b",
        default: 0.8,
        min: 0.1,
        max: 2.0,
        step: 0.01,
    },
    ParamSpec {
        name: "tau",
        default: 12.5,
        min: 0.5,
        max: 40.0,
        step: 0.1,
    },
    ParamSpec {
        name: "I_ext",
        default: 0.5,
        min: -2.0,
        max: 2.0,
        step: 0.01,
    },
];

const LORENZ_SPEC: SystemSpec = SystemSpec {
    id: "lorenz",
    name: "Lorenz",
    equation_hint: "dx/dt = sigma(y-x)",
    description: "The Lorenz system is a simplified model of atmospheric convection. It exhibits \
        chaotic behavior for standard parameters (sigma=10, rho=28, beta=8/3), producing the \
        iconic butterfly-shaped strange attractor.",
    dim: 3,
    params: &LORENZ_PARAMS,
    state_names: &["x", "y", "z"],
    default_initial: &[1.0, 1.0, 1.0],
    default_axes: [0, 1, 2],
    default_transient_time: 5.0,
    t_span: (0.0, 35.0),
};

const ROSSLER_SPEC: SystemSpec = SystemSpec {
    id: "rossler",
    name: "Rossler",
    equation_hint: "dx/dt = -(y+z)",
    description: "The Rossler attractor is a system of three coupled ODEs that produces a simpler \
        chaotic attractor than the Lorenz system, with a single spiral that occasionally folds \
        back on itself.",
    dim: 3,
    params: &ROSSLER_PARAMS,
    state_names: &["x", "y", "z"],
    default_initial: &[0.1, 0.0, 0.0],
    default_axes: [0, 1, 2],
    default_transient_time: 20.0,
    t_span: (0.0, 120.0),
};

const CHEN_SPEC: SystemSpec = SystemSpec {
    id: "chen",
    name: "Chen",
    equation_hint: "dx/dt = a(y-x)",
    description: "The Chen attractor is a three-dimensional chaotic system closely related to the \
        Lorenz family, but with a sharper folding structure and distinct double-scroll geometry.",
    dim: 3,
    params: &CHEN_PARAMS,
    state_names: &["x", "y", "z"],
    default_initial: &[0.1, 0.0, 0.0],
    default_axes: [0, 1, 2],
    default_transient_time: 8.0,
    t_span: (0.0, 35.0),
};

const DOUBLE_PENDULUM_SPEC: SystemSpec = SystemSpec {
    id: "double-pendulum",
    name: "Double Pendulum",
    equation_hint: "theta_ddot = f(theta, omega, m, l)",
    description: "Two pendulums attached end-to-end create a system with extreme sensitivity to \
        initial conditions. Small changes in starting angle produce radically different \
        trajectories.",
    dim: 4,
    params: &DOUBLE_PENDULUM_PARAMS,
    state_names: &["theta1", "theta2", "omega1", "omega2"],
    default_initial: &[1.2, -0.4, 0.0, 0.0],
    default_axes: [0, 1, 2],
    default_transient_time: 0.0,
    t_span: (0.0, 25.0),
};

const DUFFING_SPEC: SystemSpec = SystemSpec {
    id: "duffing",
    name: "Duffing",
    equation_hint: "x_ddot + delta*x_dot + alpha*x + beta*x^3 = gamma*cos(omega*t)",
    description: "The Duffing oscillator models a nonlinear spring with periodic forcing. It \
        demonstrates period-doubling cascades and strange attractors in the transition to chaos.",
    dim: 2,
    params: &DUFFING_PARAMS,
    state_names: &["x", "v"],
    default_initial: &[0.2, 0.0],
    default_axes: [0, 1, 0],
    default_transient_time: 15.0,
    t_span: (0.0, 80.0),
};

const LOTKA_VOLTERRA_SPEC: SystemSpec = SystemSpec {
    id: "lotka-volterra",
    name: "Lotka-Volterra",
    equation_hint: "dx/dt = alpha*x - beta*x*y",
    description:
        "The classic predator-prey model describes oscillating populations where predator \
        abundance lags prey abundance. Orbits form closed cycles in the phase plane.",
    dim: 2,
    params: &LOTKA_VOLTERRA_PARAMS,
    state_names: &["prey", "predator"],
    default_initial: &[10.0, 5.0],
    default_axes: [0, 1, 0],
    default_transient_time: 0.0,
    t_span: (0.0, 40.0),
};

const FITZHUGH_NAGUMO_SPEC: SystemSpec = SystemSpec {
    id: "fitzhugh-nagumo",
    name: "FitzHugh-Nagumo",
    equation_hint: "dv/dt = v - v^3/3 - w + I",
    description: "A simplified model of neuronal excitability. It captures the essential dynamics \
        of action potential generation: threshold behavior, excitation, and recovery.",
    dim: 2,
    params: &FITZHUGH_NAGUMO_PARAMS,
    state_names: &["v", "w"],
    default_initial: &[-1.0, 1.0],
    default_axes: [0, 1, 0],
    default_transient_time: 20.0,
    t_span: (0.0, 80.0),
};

const LORENZ_SYSTEM: BuiltinSystem = BuiltinSystem::new(&LORENZ_SPEC, lorenz_rhs);
const ROSSLER_SYSTEM: BuiltinSystem = BuiltinSystem::new(&ROSSLER_SPEC, rossler_rhs);
const CHEN_SYSTEM: BuiltinSystem = BuiltinSystem::new(&CHEN_SPEC, chen_rhs);
const DOUBLE_PENDULUM_SYSTEM: BuiltinSystem =
    BuiltinSystem::new(&DOUBLE_PENDULUM_SPEC, double_pendulum_rhs);
const DUFFING_SYSTEM: BuiltinSystem = BuiltinSystem::new(&DUFFING_SPEC, duffing_rhs);
const LOTKA_VOLTERRA_SYSTEM: BuiltinSystem =
    BuiltinSystem::new(&LOTKA_VOLTERRA_SPEC, lotka_volterra_rhs);
const FITZHUGH_NAGUMO_SYSTEM: BuiltinSystem =
    BuiltinSystem::new(&FITZHUGH_NAGUMO_SPEC, fitzhugh_nagumo_rhs);

const SPECS: [&SystemSpec; 7] = [
    &LORENZ_SPEC,
    &ROSSLER_SPEC,
    &CHEN_SPEC,
    &DOUBLE_PENDULUM_SPEC,
    &DUFFING_SPEC,
    &LOTKA_VOLTERRA_SPEC,
    &FITZHUGH_NAGUMO_SPEC,
];

const SYSTEMS: [&BuiltinSystem; 7] = [
    &LORENZ_SYSTEM,
    &ROSSLER_SYSTEM,
    &CHEN_SYSTEM,
    &DOUBLE_PENDULUM_SYSTEM,
    &DUFFING_SYSTEM,
    &LOTKA_VOLTERRA_SYSTEM,
    &FITZHUGH_NAGUMO_SYSTEM,
];

pub fn all_specs() -> &'static [&'static SystemSpec] {
    &SPECS
}

pub fn spec_by_id(id: &str) -> Option<&'static SystemSpec> {
    SPECS.iter().copied().find(|spec| spec.id == id)
}

pub fn system_by_id(id: &str) -> Option<&'static BuiltinSystem> {
    SYSTEMS.iter().copied().find(|system| system.spec.id == id)
}

fn lorenz_rhs(_t: f64, state: &[f64], params: &[f64], out: &mut [f64]) {
    let sigma = params[0];
    let rho = params[1];
    let beta = params[2];
    let x = state[0];
    let y = state[1];
    let z = state[2];

    out[0] = sigma * (y - x);
    out[1] = x * (rho - z) - y;
    out[2] = x * y - beta * z;
}

fn rossler_rhs(_t: f64, state: &[f64], params: &[f64], out: &mut [f64]) {
    let a = params[0];
    let b = params[1];
    let c = params[2];
    let x = state[0];
    let y = state[1];
    let z = state[2];

    out[0] = -y - z;
    out[1] = x + a * y;
    out[2] = b + z * (x - c);
}

fn chen_rhs(_t: f64, state: &[f64], params: &[f64], out: &mut [f64]) {
    let a = params[0];
    let b = params[1];
    let c = params[2];
    let x = state[0];
    let y = state[1];
    let z = state[2];

    out[0] = a * (y - x);
    out[1] = (c - a) * x - x * z + c * y;
    out[2] = x * y - b * z;
}

fn double_pendulum_rhs(_t: f64, state: &[f64], params: &[f64], out: &mut [f64]) {
    let m1 = params[0];
    let m2 = params[1];
    let l1 = params[2];
    let l2 = params[3];
    let g = params[4];

    let theta1 = state[0];
    let theta2 = state[1];
    let omega1 = state[2];
    let omega2 = state[3];

    let delta = theta1 - theta2;
    let sin_delta = delta.sin();
    let cos_delta = delta.cos();
    let denom = 2.0 * m1 + m2 - m2 * (2.0 * delta).cos();

    out[0] = omega1;
    out[1] = omega2;
    out[2] = (-g * (2.0 * m1 + m2) * theta1.sin()
        - m2 * g * (theta1 - 2.0 * theta2).sin()
        - 2.0 * sin_delta * m2 * (omega2 * omega2 * l2 + omega1 * omega1 * l1 * cos_delta))
        / (l1 * denom);
    out[3] = (2.0
        * sin_delta
        * (omega1 * omega1 * l1 * (m1 + m2)
            + g * (m1 + m2) * theta1.cos()
            + omega2 * omega2 * l2 * m2 * cos_delta))
        / (l2 * denom);
}

fn duffing_rhs(t: f64, state: &[f64], params: &[f64], out: &mut [f64]) {
    let alpha = params[0];
    let beta = params[1];
    let gamma = params[2];
    let delta = params[3];
    let omega = params[4];
    let x = state[0];
    let v = state[1];

    out[0] = v;
    out[1] = gamma * (omega * t).cos() - delta * v - alpha * x - beta * x.powi(3);
}

fn lotka_volterra_rhs(_t: f64, state: &[f64], params: &[f64], out: &mut [f64]) {
    let alpha = params[0];
    let beta = params[1];
    let delta = params[2];
    let gamma = params[3];
    let prey = state[0];
    let predator = state[1];

    out[0] = alpha * prey - beta * prey * predator;
    out[1] = delta * prey * predator - gamma * predator;
}

fn fitzhugh_nagumo_rhs(_t: f64, state: &[f64], params: &[f64], out: &mut [f64]) {
    let a = params[0];
    let b = params[1];
    let tau = params[2];
    let i_ext = params[3];
    let v = state[0];
    let w = state[1];

    out[0] = v - v.powi(3) / 3.0 - w + i_ext;
    out[1] = (v + a - b * w) / tau;
}
