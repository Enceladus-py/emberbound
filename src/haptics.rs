//! A short buzz when the hero is hurt, for touch players who left haptics
//! on. Phones that can't vibrate (and every desktop) simply ignore it.
//!
//! Some browsers (every iOS browser, since they all run on WebKit) have no
//! `navigator.vibrate` at all. Calling the missing function throws, and a
//! throw out of a Bevy system stops the game loop, so the game froze on the
//! first hit. [`vibrate`] looks the function up first and catches any throw.

use bevy::prelude::*;
use emberbound_core::{ActorKind, DamageApplied, InputMode, PlayerProfile};

/// Milliseconds of buzz for a hit, and for the fatal one.
const HIT_MS: u32 = 35;
const FATAL_MS: u32 = 120;

pub struct HapticsPlugin;

impl Plugin for HapticsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, buzz_on_hurt);
    }
}

fn buzz_on_hurt(mut hits: MessageReader<DamageApplied>, mode: Res<InputMode>, profile: Res<PlayerProfile>) {
    let wanted = *mode == InputMode::Touch && profile.settings.haptics;
    let longest = hits
        .read()
        .filter(|hit| hit.victim == ActorKind::Hero && hit.amount > 0.0)
        .map(|hit| if hit.fatal { FATAL_MS } else { HIT_MS })
        .max();
    if let (true, Some(ms)) = (wanted, longest) {
        vibrate(ms);
    }
}

#[cfg(target_arch = "wasm32")]
fn vibrate(ms: u32) {
    use wasm_bindgen::JsCast;

    // Not `Navigator::vibrate_with_duration`: its binding cannot catch the
    // throw when the browser has no `vibrate`.
    let Some(navigator) = web_sys::window().map(|window| window.navigator()) else { return };
    let vibrate = js_sys::Reflect::get(&navigator, &"vibrate".into())
        .ok()
        .and_then(|function| function.dyn_into::<js_sys::Function>().ok());
    if let Some(vibrate) = vibrate {
        let _ = vibrate.call1(&navigator, &ms.into());
    }
}

/// Asks the activity, which holds the phone's vibrator (`MainActivity.vibrate`).
#[cfg(target_os = "android")]
fn vibrate(ms: u32) {
    use jni::objects::{JObject, JValue};

    let Some(app) = bevy::android::ANDROID_APP.get() else { return };
    let buzz = || -> jni::errors::Result<()> {
        // SAFETY: the app's own Java VM, which lives as long as the process.
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }?;
        let mut env = vm.attach_current_thread()?;
        // SAFETY: a reference `app` keeps valid; `JObject` does not delete it.
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        let called = env.call_method(&activity, "vibrate", "(I)V", &[JValue::Int(ms as i32)]);
        if called.is_err() {
            // An exception left pending would end the app at the next call.
            env.exception_clear()?;
        }
        called.map(|_| ())
    };
    if let Err(error) = buzz() {
        warn_once!("Could not vibrate: {error}");
    }
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn vibrate(_ms: u32) {}
