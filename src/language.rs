//! The game speaks the language picked in Settings and kept in the
//! profile: English until the player picks another, never detected. For
//! testing, `?lang=tr` in the page URL (or `EMBERBOUND_LANG=tr` natively)
//! starts in another language without touching the profile.

use bevy::prelude::*;
use emberbound_core::{Language, PlayerProfile};
use emberbound_domain::lexicon::Lang;

pub struct LanguagePlugin;

impl Plugin for LanguagePlugin {
    fn build(&self, app: &mut App) {
        let forced = requested().as_deref().and_then(Lang::from_tag);
        // The profile is loaded by now, so the very first screen speaks its
        // language.
        let picked = app.world().get_resource::<PlayerProfile>().map(|profile| profile.settings.language);
        app.insert_resource(Language(forced.or(picked).unwrap_or_default()))
            .insert_resource(ForcedLanguage(forced))
            .add_systems(PreUpdate, follow_profile.run_if(resource_changed::<PlayerProfile>));
    }
}

/// The language asked for in the URL, which holds until the player picks
/// one in Settings.
#[derive(Resource)]
struct ForcedLanguage(Option<Lang>);

/// Speaks the profile's language whenever it changes (at start-up, when it
/// is loaded, and when the player picks one).
fn follow_profile(
    profile: Res<PlayerProfile>,
    mut forced: ResMut<ForcedLanguage>,
    mut heard: Local<Option<Lang>>,
    mut language: ResMut<Language>,
) {
    let picked = profile.settings.language;
    if heard.replace(picked).is_some_and(|before| before != picked) {
        forced.0 = None;
    }
    language.set_if_neq(Language(forced.0.unwrap_or(picked)));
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

    fn app(forced: Option<Lang>) -> App {
        let mut app = App::new();
        app.init_resource::<PlayerProfile>()
            .insert_resource(Language(forced.unwrap_or_default()))
            .insert_resource(ForcedLanguage(forced))
            .add_systems(Update, follow_profile.run_if(resource_changed::<PlayerProfile>));
        app.update();
        app
    }

    fn pick(app: &mut App, lang: Lang) {
        app.world_mut().resource_mut::<PlayerProfile>().settings.language = lang;
        app.update();
    }

    fn speaking(app: &App) -> Lang {
        app.world().resource::<Language>().0
    }

    #[test]
    fn the_game_speaks_the_language_picked_in_settings() {
        let mut app = app(None);
        assert_eq!(speaking(&app), Lang::En);
        pick(&mut app, Lang::Tr);
        assert_eq!(speaking(&app), Lang::Tr);
        pick(&mut app, Lang::En);
        assert_eq!(speaking(&app), Lang::En);
    }

    #[test]
    fn the_url_language_holds_until_the_player_picks_one() {
        let mut app = app(Some(Lang::Tr));
        assert_eq!(speaking(&app), Lang::Tr);
        app.world_mut().resource_mut::<PlayerProfile>().gold = 5;
        app.update();
        assert_eq!(speaking(&app), Lang::Tr, "other profile changes keep it");
        pick(&mut app, Lang::Tr);
        pick(&mut app, Lang::En);
        assert_eq!(speaking(&app), Lang::En);
    }

    #[test]
    fn query_values_are_found_by_key() {
        assert_eq!(query_value("?lang=tr", "lang"), Some("tr"));
        assert_eq!(query_value("?debug&lang=tr-TR", "lang"), Some("tr-TR"));
        assert_eq!(query_value("?language=tr", "lang"), None);
        assert_eq!(query_value("", "lang"), None);
    }
}
