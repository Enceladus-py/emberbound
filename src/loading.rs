//! Tells the web page when the game has begun to draw, so that its loading
//! screen (`index.html`, #438) stays up until there is something behind it.

use bevy::prelude::*;

/// Frames run before the page is told: the first ones prepare the pictures
/// and the shaders, and show nothing yet.
const WARM_UP: u32 = 10;

pub(crate) struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Last, count_frames);
    }
}

fn count_frames(mut frames: Local<u32>) {
    if *frames < WARM_UP {
        *frames += 1;
        if *frames == WARM_UP {
            tell_page();
        }
    }
}

/// Marks the page's loading screen: the script there fills its bar and takes
/// it away.
#[cfg(target_arch = "wasm32")]
fn tell_page() {
    let loading = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("loading"));
    if let Some(loading) = loading {
        _ = loading.set_attribute("data-ready", "");
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn tell_page() {}
