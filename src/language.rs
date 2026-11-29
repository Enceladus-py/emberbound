//! Picks the language at start-up: `?lang=tr` in the page URL (or
//! `EMBERBOUND_LANG=tr` natively) wins, then the browser's or system's
//! language, then English. The Settings screen will let players choose.

use bevy::prelude::*;
use emberbound_core::Language;
use emberbound_domain::lexicon::Lang;

pub struct LanguagePlugin;

impl Plugin for LanguagePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Language(detect()));
    }
}

/// The first locale tag the game speaks, or English.
fn first_spoken<'a>(tags: impl IntoIterator<Item = &'a str>) -> Lang {
    tags.into_iter().find_map(Lang::from_tag).unwrap_or_default()
}

/// The value of `key` in a URL query string (`location.search`).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code, reason = "only the web has a query string"))]
fn query_value<'a>(search: &'a str, key: &str) -> Option<&'a str> {
    search.trim_start_matches('?').split('&').find_map(|pair| {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        (name == key).then_some(value)
    })
}

#[cfg(target_arch = "wasm32")]
fn detect() -> Lang {
    let Some(window) = web_sys::window() else { return Lang::default() };
    let search = window.location().search().unwrap_or_default();
    let navigator = window.navigator();
    let preferred: Vec<String> = navigator.languages().iter().filter_map(|tag| tag.as_string()).collect();
    let fallback = navigator.language();
    let tags = query_value(&search, "lang")
        .into_iter()
        .chain(preferred.iter().map(String::as_str))
        .chain(fallback.as_deref());
    first_spoken(tags)
}

#[cfg(not(target_arch = "wasm32"))]
fn detect() -> Lang {
    let tags: Vec<String> = ["EMBERBOUND_LANG", "LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .collect();
    first_spoken(tags.iter().map(String::as_str))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_language_the_game_speaks_wins() {
        assert_eq!(first_spoken(["de-DE", "tr-TR", "en-US"]), Lang::Tr);
        assert_eq!(first_spoken(["en-GB", "tr"]), Lang::En);
        assert_eq!(first_spoken(["de", "fr"]), Lang::En);
        assert_eq!(first_spoken([]), Lang::En);
    }

    #[test]
    fn query_values_are_found_by_key() {
        assert_eq!(query_value("?lang=tr", "lang"), Some("tr"));
        assert_eq!(query_value("?debug&lang=tr-TR", "lang"), Some("tr-TR"));
        assert_eq!(query_value("?language=tr", "lang"), None);
        assert_eq!(query_value("", "lang"), None);
    }
}
