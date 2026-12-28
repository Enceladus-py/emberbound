//! Sends text out of the game: to the system share sheet where the device
//! has one (phones, in the browser and in the Android app), else to the
//! browser's clipboard. Used for a daily run's result.

use emberbound_domain::lexicon::Key;

/// Whether the game has somewhere to send a text: a Share button shows only
/// where it does: on the web and in the Android app.
pub(crate) const AVAILABLE: bool = cfg!(any(target_arch = "wasm32", target_os = "android"));

/// Whether [`open_page`] has a browser to open.
pub(crate) const OPENS_PAGES: bool =
    cfg!(any(target_arch = "wasm32", target_os = "android", target_os = "ios"));

/// Where a text went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Each device knows only some of them.
#[allow(dead_code)]
pub(crate) enum Sent {
    /// To the share sheet, where the player still sends it or thinks
    /// better of it: the game never hears which.
    Sheet,
    Clipboard,
    Nowhere,
}

impl Sent {
    /// What the Share button says then; None keeps its word, to press again.
    pub(crate) fn says(self) -> Option<Key> {
        match self {
            Sent::Sheet => None,
            Sent::Clipboard => Some(Key::ShareCopied),
            Sent::Nowhere => Some(Key::ShareFailed),
        }
    }
}

/// Hands `text` to the browser's share sheet, or failing that its
/// clipboard.
#[cfg(target_arch = "wasm32")]
pub(crate) fn share(text: &str) -> Sent {
    use js_sys::{Function, Object, Reflect};
    use wasm_bindgen::{JsCast, JsValue};
    let Some(window) = web_sys::window() else { return Sent::Nowhere };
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
            return Sent::Sheet;
        }
    }
    let Ok(clipboard) = Reflect::get(&navigator, &JsValue::from_str("clipboard")) else {
        return Sent::Nowhere;
    };
    if clipboard.is_undefined() || clipboard.is_null() {
        return Sent::Nowhere;
    }
    let copied = method(&clipboard, "writeText")
        .is_some_and(|write| write.call1(&clipboard, &JsValue::from_str(text)).is_ok());
    if copied { Sent::Clipboard } else { Sent::Nowhere }
}

/// Has the activity open Android's share sheet with `text`
/// (`MainActivity.share`).
#[cfg(target_os = "android")]
pub(crate) fn share(text: &str) -> Sent {
    if emberbound_core::activity::send("share", text) { Sent::Sheet } else { Sent::Nowhere }
}

/// On a computer there is nowhere to send it: it goes to the log.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub(crate) fn share(text: &str) -> Sent {
    bevy::log::info!("share: {text}");
    Sent::Nowhere
}

/// Opens a web page beside the game: a new tab of the browser, or the
/// phone's browser (on Android, `MainActivity.openPage`). A `mailto:` address
/// opens the mail app instead. Whether it was asked for.
#[cfg(target_arch = "wasm32")]
pub(crate) fn open_page(address: &str) -> bool {
    // A mail leaves the page where it is; a new tab for it would stay empty.
    let target = if address.starts_with("mailto:") { "_self" } else { "_blank" };
    web_sys::window()
        .is_some_and(|window| matches!(window.open_with_url_and_target(address, target), Ok(Some(_))))
}

#[cfg(target_os = "android")]
pub(crate) fn open_page(address: &str) -> bool {
    emberbound_core::activity::send("openPage", address)
}

/// iOS takes this only from the main thread, where the game's systems may not
/// be: it is left for that thread's next turn.
#[cfg(target_os = "ios")]
pub(crate) fn open_page(address: &str) -> bool {
    use objc2_foundation::{MainThreadMarker, NSDictionary, NSString, NSURL};
    use objc2_ui_kit::UIApplication;

    let address = address.to_owned();
    dispatch2::DispatchQueue::main().exec_async(move || {
        let Some(main) = MainThreadMarker::new() else { return };
        // SAFETY: a string that outlives the call.
        let Some(url) = (unsafe { NSURL::URLWithString(&NSString::from_str(&address)) }) else { return };
        let app = UIApplication::sharedApplication(main);
        // SAFETY: on the main thread, with no options and nothing to call back.
        unsafe { app.openURL_options_completionHandler(&url, &NSDictionary::new(), None) };
    });
    true
}

/// On a computer the address goes to the log.
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub(crate) fn open_page(address: &str) -> bool {
    bevy::log::info!("page: {address}");
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_button_claims_only_what_happened() {
        assert_eq!(Sent::Sheet.says(), None, "the player may still close the sheet");
        assert_eq!(Sent::Clipboard.says(), Some(Key::ShareCopied));
        assert_eq!(Sent::Nowhere.says(), Some(Key::ShareFailed));
    }
}
