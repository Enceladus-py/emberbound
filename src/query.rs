//! Settings for testing read from the page URL (`?lang=tr`, `?seed=42`),
//! or natively from environment variables.

/// The value of `key` in a URL query string (`location.search`).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code, reason = "only the web has a query string"))]
pub(crate) fn query_value<'a>(search: &'a str, key: &str) -> Option<&'a str> {
    search.trim_start_matches('?').split('&').find_map(|pair| {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        (name == key).then_some(value)
    })
}

/// The value of `?key=` in the page URL.
#[cfg(target_arch = "wasm32")]
pub(crate) fn setting(key: &str, _env: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    query_value(&search, key).map(str::to_owned)
}

/// Natively, the environment variable `env` plays the part of `?key=`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn setting(_key: &str, env: &str) -> Option<String> {
    std::env::var(env).ok()
}

/// A run seed as typed in a URL or a terminal: a plain decimal number.
pub(crate) fn parse_seed(value: &str) -> Option<u64> {
    value.trim().parse().ok()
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
        assert_eq!(query_value("?debug&seed=42", "seed"), Some("42"));
    }

    #[test]
    fn seeds_are_plain_numbers() {
        assert_eq!(parse_seed("42"), Some(42));
        assert_eq!(parse_seed(" 18446744073709551615 "), Some(u64::MAX));
        for bad in ["", "-1", "abc", "4.2", "18446744073709551616"] {
            assert_eq!(parse_seed(bad), None, "{bad}");
        }
    }
}
