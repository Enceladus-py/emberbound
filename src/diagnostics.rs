//! Which GPU the game renders with: logged once the renderer is up, and
//! shown in a corner with `?debug` in the page URL, so a report of broken
//! rendering on some phone comes with the GPU and driver that caused it.

use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;

pub struct DiagnosticsPlugin;

impl Plugin for DiagnosticsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, report_adapter.run_if(not(resource_exists::<AdapterReported>)));
    }
}

/// Inserted once the adapter has been reported.
#[derive(Resource)]
struct AdapterReported;

/// One line naming the GPU, its driver and the graphics backend.
fn describe(info: &RenderAdapterInfo) -> String {
    let mut line = format!("{} ({:?}, {:?})", info.name, info.backend, info.device_type);
    for detail in [&info.driver, &info.driver_info] {
        if !detail.is_empty() {
            line.push_str(" - ");
            line.push_str(detail);
        }
    }
    line
}

/// Whether a URL query string (`location.search`) asks for debug output:
/// a `debug` key, with or without a value.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code, reason = "only the web has a query string"))]
fn wants_debug(search: &str) -> bool {
    search.trim_start_matches('?').split('&').any(|pair| pair.split('=').next() == Some("debug"))
}

#[cfg(target_arch = "wasm32")]
fn debug_requested() -> bool {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .is_some_and(|search| wants_debug(&search))
}

/// Natively, `EMBERBOUND_DEBUG=1` plays the part of `?debug`.
#[cfg(not(target_arch = "wasm32"))]
fn debug_requested() -> bool {
    std::env::var_os("EMBERBOUND_DEBUG").is_some()
}

/// The renderer may come up a few frames after start-up (it is
/// asynchronous on the web), so this waits for the adapter info.
fn report_adapter(info: Option<Res<RenderAdapterInfo>>, mut commands: Commands) {
    let Some(info) = info else { return };
    commands.insert_resource(AdapterReported);
    let line = describe(&info);
    info!("GPU: {line}");
    if debug_requested() {
        commands.spawn((
            Text::new(line),
            TextFont { font_size: FontSize::Px(8.0), ..default() },
            TextColor(Color::srgba(1.0, 1.0, 1.0, 0.8)),
            Node { position_type: PositionType::Absolute, left: px(4), bottom: px(4), ..default() },
            GlobalZIndex(i32::MAX),
            Pickable::IGNORE,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_is_read_from_the_query_string() {
        for search in ["?debug", "?debug=1", "?seed=4&debug", "debug", "?a=b&debug=&c"] {
            assert!(wants_debug(search), "{search}");
        }
        for search in ["", "?", "?debugger", "?nodebug", "?seed=debug"] {
            assert!(!wants_debug(search), "{search}");
        }
    }
}
