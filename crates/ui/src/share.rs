//! Sends text out of the game: to the system share sheet where the device
//! has one (phones), else to the clipboard. Used for a daily run's result.

/// Whether the game has somewhere to send a text: a Share button shows only
/// where it does. Off the web not yet (Android's share sheet would go through
/// `MainActivity`).
pub(crate) const AVAILABLE: bool = cfg!(target_arch = "wasm32");

/// Hands `text` to the browser's share sheet, or failing that its
/// clipboard. Whether either took it; off the web, never.
#[cfg(target_arch = "wasm32")]
pub(crate) fn share(text: &str) -> bool {
    use js_sys::{Function, Object, Reflect};
    use wasm_bindgen::{JsCast, JsValue};
    let Some(window) = web_sys::window() else { return false };
    let navigator: JsValue = window.navigator().into();
    let method = |on: &JsValue, name: &str| -> Option<Function> {
        Reflect::get(on, &JsValue::from_str(name)).ok()?.dyn_into::<Function>().ok()
    };
    // The share sheet needs the tap that pressed the button, which is
    // still fresh here. A cancelled sheet only rejects its promise.
    if let Some(share) = method(&navigator, "share") {
        let data = Object::new();
        if Reflect::set(&data, &JsValue::from_str("text"), &JsValue::from_str(text)).is_ok()
            && share.call1(&navigator, &data).is_ok()
        {
            return true;
        }
    }
    let Ok(clipboard) = Reflect::get(&navigator, &JsValue::from_str("clipboard")) else { return false };
    if clipboard.is_undefined() || clipboard.is_null() {
        return false;
    }
    method(&clipboard, "writeText")
        .is_some_and(|write| write.call1(&clipboard, &JsValue::from_str(text)).is_ok())
}

/// Off the web there is nowhere to send it yet: it goes to the log.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn share(text: &str) -> bool {
    bevy::log::info!("share: {text}");
    false
}
