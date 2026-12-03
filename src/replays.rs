//! Saving replays of played runs, in debug mode (`?debug`, natively
//! `EMBERBOUND_DEBUG=1`): natively `replays/<time>-seed<N>.ron` when a run
//! ends, and `F8` or `R` saves the run so far (on the web it is
//! downloaded). `R` is there because macOS keeps `F8` for media control
//! unless `fn` is held.
//! `sim --replay <file>` plays one back and checks it ends in the same
//! state (see `crate::sim::play_replay`).

use bevy::prelude::*;
use emberbound_core::GameState;

use crate::commands::RunRecording;

/// Save the run so far.
const SAVE_KEYS: [KeyCode; 2] = [KeyCode::F8, KeyCode::KeyR];

pub struct ReplaysPlugin;

impl Plugin for ReplaysPlugin {
    fn build(&self, app: &mut App) {
        if !crate::diagnostics::debug_requested() {
            return;
        }
        app.add_systems(Update, save_on_key);
        // A file per finished run; the web would pop up a download each time.
        #[cfg(not(target_arch = "wasm32"))]
        app.add_systems(OnEnter(GameState::GameOver), save).add_systems(OnEnter(GameState::Victory), save);
    }
}

fn save_on_key(world: &mut World) {
    let pressed = world.resource::<ButtonInput<KeyCode>>().any_just_pressed(SAVE_KEYS);
    let screen = *world.resource::<State<GameState>>().get();
    if pressed && matches!(screen, GameState::InRun | GameState::GameOver | GameState::Victory) {
        save(world);
    }
}

/// Writes the current run's replay, stamped with the game's state hash now
/// (unless the recording is full and stops early).
fn save(world: &mut World) {
    let hash = crate::sim::state_hash(world);
    let recording = world.resource::<RunRecording>();
    let replay = recording.replay_to_save(hash);
    if recording.is_full() {
        warn!(
            "The run was too long to record in full; this replay stops early, at step {}, \
             and has no state hash to check",
            replay.steps
        );
    }
    let name = format!("{}-seed{}.ron", unix_seconds(), replay.seed);
    match write(&name, &replay.to_ron()) {
        Ok(place) => match &replay.hash {
            Some(hash) => info!("Replay of {} steps saved to {place} (state hash {hash})", replay.steps),
            None => info!("Replay of the first {} steps saved to {place}", replay.steps),
        },
        Err(error) => warn!("Could not save the replay: {error}"),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn unix_seconds() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_secs())
}

#[cfg(target_arch = "wasm32")]
fn unix_seconds() -> u64 {
    (js_sys::Date::now() / 1000.0) as u64
}

/// Natively: `replays/<name>`, next to where the game was started.
#[cfg(not(target_arch = "wasm32"))]
fn write(name: &str, text: &str) -> Result<String, String> {
    let dir = std::path::Path::new("replays");
    std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let path = dir.join(name);
    std::fs::write(&path, text).map_err(|error| error.to_string())?;
    Ok(path.display().to_string())
}

/// On the web: a download of `<name>`.
#[cfg(target_arch = "wasm32")]
fn write(name: &str, text: &str) -> Result<String, String> {
    use wasm_bindgen::JsCast;
    let fail = |error: wasm_bindgen::JsValue| format!("{error:?}");
    let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(text));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("text/plain");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options).map_err(fail)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(fail)?;
    let document = web_sys::window().and_then(|window| window.document()).ok_or("no document")?;
    let link: web_sys::HtmlAnchorElement =
        document.create_element("a").map_err(fail)?.dyn_into().map_err(|_| "not a link".to_owned())?;
    link.set_href(&url);
    link.set_download(name);
    link.click();
    web_sys::Url::revoke_object_url(&url).map_err(fail)?;
    Ok(format!("a download ({name})"))
}
