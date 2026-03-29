use js_sys::{Float32Array, Function, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::types::{NBodyConfig, NBodyRenderPayload, NBodyRunResult, OverlaySpec, RenderVisuals};
use ode_core::types::PackedTrajectory;

/// Get the __polymatheia global object
fn get_viz() -> Option<JsValue> {
    let window = web_sys::window()?;
    let pm = Reflect::get(&window, &JsValue::from_str("__polymatheia")).ok()?;
    if pm.is_undefined() || pm.is_null() {
        None
    } else {
        Some(pm)
    }
}

/// Call a method on the visualizer module
fn call_method(name: &str, args: &[JsValue]) -> Result<JsValue, JsValue> {
    let pm = get_viz().ok_or_else(|| JsValue::from_str("visualizer not loaded"))?;
    let func: Function = Reflect::get(&pm, &JsValue::from_str(name))?.into();
    match args.len() {
        0 => func.call0(&JsValue::NULL),
        1 => func.call1(&JsValue::NULL, &args[0]),
        2 => func.call2(&JsValue::NULL, &args[0], &args[1]),
        _ => func.apply(&JsValue::NULL, &js_sys::Array::from_iter(args.iter())),
    }
}

/// Initialize the visualizer with a canvas element ID
pub fn init(canvas_id: &str) {
    let _ = call_method("init", &[JsValue::from_str(canvas_id)]);
}

pub fn set_status(status: &str) {
    let _ = call_method("setStatus", &[JsValue::from_str(status)]);
}

pub fn set_camera_preset(preset: &str, animate: bool) {
    let _ = call_method(
        "setCameraPreset",
        &[JsValue::from_str(preset), JsValue::from_bool(animate)],
    );
}

pub fn set_overlay(overlay: Option<&OverlaySpec>) {
    let js_value = match overlay {
        Some(overlay) => serde_wasm_bindgen::to_value(overlay).unwrap_or(JsValue::NULL),
        None => JsValue::NULL,
    };
    let _ = call_method("setOverlay", &[js_value]);
}

pub fn set_render_visuals(render_visuals: &RenderVisuals) {
    let js_value = serde_wasm_bindgen::to_value(render_visuals).unwrap_or(JsValue::NULL);
    let _ = call_method("setRenderVisuals", &[js_value]);
}

pub fn is_webgpu_supported() -> bool {
    call_method("isWebGpuSupported", &[])
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

pub async fn simulate_nbody(config: &NBodyConfig) -> Result<NBodyRunResult, String> {
    let js_config = serde_wasm_bindgen::to_value(config)
        .map_err(|error| format!("Could not serialize N-body config: {error}"))?;
    let promise = call_method("simulateNBody", &[js_config])
        .map_err(js_error)?
        .dyn_into::<Promise>()
        .map_err(|_| "simulateNBody did not return a Promise".to_string())?;
    let result = JsFuture::from(promise).await.map_err(js_error)?;
    serde_wasm_bindgen::from_value(result)
        .map_err(|error| format!("Could not decode N-body result: {error}"))
}

pub fn set_nbody_scene(scene: Option<&NBodyRenderPayload>) {
    let js_value = match scene {
        Some(scene) => serde_wasm_bindgen::to_value(scene).unwrap_or(JsValue::NULL),
        None => JsValue::NULL,
    };
    let _ = call_method("setNBodyScene", &[js_value]);
}

pub fn set_trajectory_buffer(trajectory: Option<&PackedTrajectory>) {
    let Some(trajectory) = trajectory else {
        let _ = call_method("clearTrajectory", &[]);
        return;
    };

    let buffer = Float32Array::from(trajectory.positions.as_slice());
    let lifetimes = Float32Array::from(trajectory.lifetimes.as_slice());
    let bounds = serde_wasm_bindgen::to_value(&trajectory.bounds).unwrap_or(JsValue::NULL);
    let _ = call_method(
        "setTrajectoryBuffer",
        &[
            buffer.into(),
            lifetimes.into(),
            JsValue::from_f64(trajectory.point_count as f64),
            bounds,
        ],
    );
}

/// Dispose the visualizer
pub fn dispose() {
    let _ = call_method("dispose", &[]);
}

// ── Chart bridge ────────────────────────────────────────────────────────

pub fn init_chart(canvas_id: &str) {
    let _ = call_method("initChart", &[JsValue::from_str(canvas_id)]);
}

pub fn set_chart_data(
    buffer: &[f32],
    trace_count: usize,
    point_count: usize,
    trace_names: &[&str],
    time_range: (f64, f64),
) {
    let js_buffer = Float32Array::from(buffer);
    let js_names = js_sys::Array::new();
    for name in trace_names {
        js_names.push(&JsValue::from_str(name));
    }
    let js_time_range = js_sys::Array::new();
    js_time_range.push(&JsValue::from_f64(time_range.0));
    js_time_range.push(&JsValue::from_f64(time_range.1));
    let _ = call_method(
        "setChartData",
        &[
            js_buffer.into(),
            JsValue::from_f64(trace_count as f64),
            JsValue::from_f64(point_count as f64),
            js_names.into(),
            js_time_range.into(),
        ],
    );
}

pub fn clear_chart() {
    let _ = call_method("clearChart", &[]);
}

pub fn dispose_chart() {
    let _ = call_method("disposeChart", &[]);
}

/// Capture the current frame as a base64 PNG data URL
pub fn capture_frame() -> Option<String> {
    call_method("captureFrame", &[]).ok()?.as_string()
}

fn js_error(error: JsValue) -> String {
    error
        .dyn_ref::<js_sys::Error>()
        .map(|error| error.message().into())
        .or_else(|| error.as_string())
        .unwrap_or_else(|| format!("Browser bridge error: {error:?}"))
}
