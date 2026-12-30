//! Tells the web page or the phone's app when the game draws a whole picture, so
//! that the loading screen (`index.html`, #438, which the apps show too)
//! stays up until there is something behind it.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::{Render, RenderApp};

/// Frames in a row that must have all they draw with ready: each may ask
/// for more, the first ones for nearly everything.
const STEADY: u32 = 10;
/// The longest the game waits for that, should something never be ready.
const LONGEST: Duration = Duration::from_secs(20);

pub(crate) struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pipelines>().add_systems(Last, wait_for_the_picture);
        #[cfg(target_os = "ios")]
        app.add_systems(PreStartup, || emberbound_core::ios::cover(app_page(PAGE)));
    }

    fn finish(&self, app: &mut App) {
        let pipelines = app.world().resource::<Pipelines>().clone();
        // No renderer (a test): nothing to wait for but the frames.
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.insert_resource(pipelines).add_systems(Render, count_waiting);
        }
    }
}

/// How many of the renderer's pipelines (the shaders things are drawn with)
/// are still being built. A thing whose pipeline isn't ready is not drawn at
/// all: the camp's ground and people were missing for a moment on phones
/// (#562).
#[derive(Resource, Debug, Default, Clone)]
struct Pipelines(Arc<AtomicUsize>);

fn count_waiting(cache: Res<PipelineCache>, waiting: Res<Pipelines>) {
    waiting.0.store(cache.waiting_pipelines().count(), Ordering::Relaxed);
}

/// The frames ready so far, and whether the page was told.
#[derive(Debug, Default)]
struct Wait {
    steady: u32,
    told: bool,
}

impl Wait {
    /// Counts a frame with `waiting` pipelines still to come, `since` the
    /// start. Whether the picture is whole, once.
    fn frame(&mut self, waiting: usize, since: Duration) -> bool {
        self.steady = if waiting == 0 { self.steady + 1 } else { 0 };
        let whole = !self.told && (self.steady >= STEADY || since >= LONGEST);
        self.told |= whole;
        whole
    }
}

fn wait_for_the_picture(time: Res<Time<Real>>, pipelines: Res<Pipelines>, mut wait: Local<Wait>) {
    if !wait.told && wait.frame(pipelines.0.load(Ordering::Relaxed), time.elapsed()) {
        info!("The first picture is whole after {:.1} s", time.elapsed_secs());
        tell_page();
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

/// Has the activity take the loading screen away (`MainActivity.gameReady`).
#[cfg(target_os = "android")]
fn tell_page() {
    emberbound_core::activity::call("gameReady", None);
}

/// Marks the page as on the web; it fades, and is taken away.
#[cfg(target_os = "ios")]
fn tell_page() {
    emberbound_core::ios::uncover("document.getElementById('loading')?.setAttribute('data-ready', '')");
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn tell_page() {}

#[cfg(any(target_os = "ios", test))]
const PAGE: &str = include_str!("../index.html");

/// The web page as the iOS app shows it over the game: with nothing to
/// download, drawn under the notch too, and see-through once its loading
/// screen has faded.
#[cfg(any(target_os = "ios", test))]
fn app_page(page: &str) -> String {
    page.replacen("<div id=\"loading\"", "<div id=\"loading\" data-app", 1)
        .replacen("content=\"width=device-width,", "content=\"viewport-fit=cover, width=device-width,", 1)
        .replacen("</head>", "<style>html, body { background: transparent; }</style></head>", 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The page's own words are what `app_page` looks for.
    #[test]
    fn the_app_shows_the_web_pages_loading_screen() {
        let page = app_page(PAGE);
        for part in [
            "<div id=\"loading\" data-app ",
            "viewport-fit=cover",
            "background: transparent; }</style></head>",
        ] {
            assert_eq!(page.matches(part).count(), 1, "{part}");
        }
        assert!(page.contains("\"app\" in loading.dataset"), "the page no longer knows the app");
    }

    /// The loading screen stays while anything can't be drawn yet (#562),
    /// but never for good.
    #[test]
    fn the_page_is_told_once_the_picture_is_whole() {
        let soon = Duration::from_secs(1);
        let mut wait = Wait::default();
        for _ in 0..STEADY - 1 {
            assert!(!wait.frame(0, soon));
        }
        assert!(!wait.frame(3, soon), "a late one starts the count again");
        for _ in 0..STEADY - 1 {
            assert!(!wait.frame(0, soon));
        }
        assert!(wait.frame(0, soon));
        assert!(!wait.frame(0, soon), "told once");
        assert!(Wait::default().frame(1, LONGEST), "it gives up waiting");
    }
}
