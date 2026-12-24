//! The game speaks the language picked in Settings and kept in the profile.
//! Until the player picks one it follows the device: Turkish on a Turkish
//! device, English on any other. For testing, `?lang=tr` in the page URL (or
//! `EMBERBOUND_LANG=tr` natively) starts in another language without touching
//! the profile. `index.html` picks the loading screen's language in the same
//! order.

use bevy::prelude::*;
use emberbound_core::{Language, PlayerProfile};
use emberbound_domain::lexicon::Lang;

pub struct LanguagePlugin;

impl Plugin for LanguagePlugin {
    fn build(&self, app: &mut App) {
        let forced = requested().as_deref().and_then(Lang::from_tag);
        let device = device_language().as_deref().and_then(Lang::from_tag);
        start(app, forced, device);
    }
}

/// Starts in the language `forced` for testing, else the player's pick, else
/// the `device`'s, else English.
fn start(app: &mut App, forced: Option<Lang>, device: Option<Lang>) {
    // The profile is loaded by now, so the very first screen speaks its
    // language.
    let spoken = app.world_mut().get_resource_mut::<PlayerProfile>().map(|mut profile| {
        profile.settings.follow_device(device);
        profile.settings.language
    });
    app.insert_resource(Language(forced.or(spoken).or(device).unwrap_or_default()))
        .insert_resource(ForcedLanguage(forced))
        .add_systems(PreUpdate, follow_profile.run_if(resource_changed::<PlayerProfile>));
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

/// The language tag asked for with `?lang=` (natively, `EMBERBOUND_LANG`).
fn requested() -> Option<String> {
    crate::query::setting("lang", "EMBERBOUND_LANG")
}

/// The browser's language, such as `tr-TR`.
#[cfg(target_arch = "wasm32")]
fn device_language() -> Option<String> {
    web_sys::window()?.navigator().language()
}

/// The phone's language, such as `tr-TR`. Asked of the system's resources:
/// `Locale.getDefault()` gives the first language the *app* has resources
/// for, which can be English on a phone set to Turkish.
#[cfg(target_os = "android")]
fn device_language() -> Option<String> {
    use jni::objects::JString;

    let app = bevy::android::ANDROID_APP.get()?;
    let ask = || -> jni::errors::Result<String> {
        // SAFETY: the app's own Java VM, which lives as long as the process.
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }?;
        let mut env = vm.attach_current_thread()?;
        let asked = env.with_local_frame(8, |env| -> jni::errors::Result<String> {
            let system = "android/content/res/Resources";
            let resources =
                env.call_static_method(system, "getSystem", "()Landroid/content/res/Resources;", &[])?.l()?;
            let configuration = env
                .call_method(resources, "getConfiguration", "()Landroid/content/res/Configuration;", &[])?
                .l()?;
            let locales =
                env.call_method(configuration, "getLocales", "()Landroid/os/LocaleList;", &[])?.l()?;
            let first = env.call_method(locales, "get", "(I)Ljava/util/Locale;", &[0.into()])?.l()?;
            let tag = env.call_method(first, "toLanguageTag", "()Ljava/lang/String;", &[])?.l()?;
            Ok(env.get_string(&JString::from(tag))?.into())
        });
        if asked.is_err() {
            // An exception left pending would end the app at the next call.
            env.exception_clear()?;
        }
        asked
    };
    ask().inspect_err(|error| warn!("Could not ask the phone for its language: {error}")).ok()
}

/// The computer's language, such as `tr-TR`.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn device_language() -> Option<String> {
    sys_locale::get_locale()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game started with `profile`, forced to a language for testing or
    /// not, on a device that speaks `device`.
    fn started(profile: PlayerProfile, forced: Option<Lang>, device: Option<Lang>) -> App {
        let mut app = App::new();
        app.insert_resource(profile);
        start(&mut app, forced, device);
        app
    }

    fn app(forced: Option<Lang>) -> App {
        let mut app = started(PlayerProfile::default(), forced, None);
        app.update();
        app
    }

    fn pick(app: &mut App, lang: Lang) {
        app.world_mut().resource_mut::<PlayerProfile>().settings.choose_language(lang);
        app.update();
    }

    fn speaking(app: &App) -> Lang {
        app.world().resource::<Language>().0
    }

    #[test]
    fn the_first_language_is_forced_then_picked_then_the_devices_then_english() {
        let (en, tr) = (Some(Lang::En), Some(Lang::Tr));
        for (forced, picked, device, expected) in [
            (None, None, None, Lang::En),
            (None, None, en, Lang::En),
            (None, None, tr, Lang::Tr),
            (None, en, tr, Lang::En),
            (None, tr, en, Lang::Tr),
            (en, tr, tr, Lang::En),
            (tr, None, en, Lang::Tr),
        ] {
            let mut profile = PlayerProfile::default();
            if let Some(lang) = picked {
                profile.settings.choose_language(lang);
            }
            let mut app = started(profile, forced, device);
            let case = format!("forced {forced:?}, picked {picked:?}, device {device:?}");
            assert_eq!(speaking(&app), expected, "{case}: from the very first screen");
            app.update();
            assert_eq!(speaking(&app), expected, "{case}");
            let settings = app.world().resource::<PlayerProfile>().settings;
            assert_eq!(
                settings.language,
                picked.or(device).unwrap_or_default(),
                "{case}: forcing isn't kept"
            );
            assert_eq!(settings.language_picked, picked.is_some(), "{case}");
        }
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
}
