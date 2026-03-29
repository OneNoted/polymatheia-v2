use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::HtmlAnchorElement;

use crate::types::ShareState;

pub fn share_state_from_hash() -> Result<Option<ShareState>, String> {
    let hash = current_hash()?;
    let encoded = match hash.strip_prefix("#share=") {
        Some(encoded) if !encoded.is_empty() => encoded,
        _ => return Ok(None),
    };

    let bytes = URL_SAFE_NO_PAD
        .decode(encoded)
        .map_err(|err| format!("Invalid shared state encoding: {err}"))?;
    let share_state = serde_json::from_slice::<ShareState>(&bytes)
        .map_err(|err| format!("Invalid shared state payload: {err}"))?;
    Ok(Some(share_state))
}

pub fn update_share_hash(share_state: &ShareState) -> Result<String, String> {
    let window = web_sys::window().ok_or_else(|| "Window unavailable".to_string())?;
    let payload = serde_json::to_vec(share_state)
        .map_err(|err| format!("Could not serialize share state: {err}"))?;
    let encoded = URL_SAFE_NO_PAD.encode(payload);

    window
        .location()
        .set_hash(&format!("share={encoded}"))
        .map_err(js_error)?;
    window.location().href().map_err(js_error)
}

pub fn copy_text_to_clipboard(text: String) {
    let Some(window) = web_sys::window() else {
        return;
    };

    let promise = window.navigator().clipboard().write_text(&text);
    spawn_local(async move {
        let _ = JsFuture::from(promise).await;
    });
}

pub fn download_data_url(filename: &str, data_url: &str) -> Result<(), String> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| "Document unavailable".to_string())?;

    let anchor = document
        .create_element("a")
        .map_err(js_error)?
        .dyn_into::<HtmlAnchorElement>()
        .map_err(|_| "Could not create anchor element".to_string())?;

    anchor.set_href(data_url);
    anchor.set_download(filename);
    anchor.click();
    Ok(())
}

fn current_hash() -> Result<String, String> {
    web_sys::window()
        .ok_or_else(|| "Window unavailable".to_string())?
        .location()
        .hash()
        .map_err(js_error)
}

fn js_error(error: JsValue) -> String {
    error
        .as_string()
        .unwrap_or_else(|| format!("Browser API error: {error:?}"))
}
