//! The language at start-up is English. For testing, `?lang=tr` in the page
//! URL (or `EMBERBOUND_LANG=tr` natively) starts in another language; the
//! Settings screen will let players choose and remember it.

use bevy::prelude::*;
use emberbound_core::Language;
use emberbound_domain::lexicon::Lang;

pub struct LanguagePlugin;

impl Plugin for LanguagePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Language(requested().as_deref().and_then(Lang::from_tag).unwrap_or_default()));
    }
}

/// The value of `key` in a URL query string (`location.search`).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code, reason = "only the web has a query string"))]
fn query_value<'a>(search: &'a str, key: &str) -> Option<&'a str> {
    search.trim_start_matches('?').split('&').find_map(|pair| {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        (name == key).then_some(value)
    })
}

/// The language tag asked for with `?lang=`.
#[cfg(target_arch = "wasm32")]
fn requested() -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    query_value(&search, "lang").map(str::to_owned)
}

/// Natively, `EMBERBOUND_LANG` plays the part of `?lang=`.
#[cfg(not(target_arch = "wasm32"))]
fn requested() -> Option<String> {
    std::env::var("EMBERBOUND_LANG").ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_values_are_found_by_key() {
        assert_eq!(query_value("?lang=tr", "lang"), Some("tr"));
        assert_eq!(query_value("?debug&lang=tr-TR", "lang"), Some("tr-TR"));
        assert_eq!(query_value("?language=tr", "lang"), None);
        assert_eq!(query_value("", "lang"), None);
    }
}
