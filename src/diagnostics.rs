//! Which GPU the game renders with: logged once the renderer is up, and
//! shown in a corner with `?debug` in the page URL, so a report of broken
//! rendering on some phone comes with the GPU and driver that caused it.
//!
//! With `?debug`, frame times are also reported every [`REPORT_EVERY`]
//! seconds (median, 95th and 99th percentile, worst), in the log and in the
//! same corner. The `cheats` build's stress scenario (`X`) is the load to
//! measure them under. The current run's seed is shown there too, so a
//! report of a bug names the run that hit it.

use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use emberbound_core::RunSeed;

pub struct DiagnosticsPlugin;

impl Plugin for DiagnosticsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, report_adapter.run_if(not(resource_exists::<AdapterReported>)));
        if debug_requested() {
            app.init_resource::<FrameTimes>()
                .add_systems(Startup, (spawn_frame_time_text, spawn_seed_text))
                .add_systems(Last, report_frame_times)
                .add_systems(Last, show_seed.run_if(resource_changed::<RunSeed>));
        }
    }
}

/// Seconds between frame-time reports.
const REPORT_EVERY: f32 = 10.0;

/// Frame times (milliseconds) since the last report.
#[derive(Resource, Default)]
struct FrameTimes {
    samples: Vec<f32>,
    elapsed: f32,
}

/// The overlay line showing the latest frame-time report.
#[derive(Component)]
struct FrameTimeText;

/// Frame-time percentiles over one report window, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq)]
struct FrameReport {
    frames: usize,
    p50: f32,
    p95: f32,
    p99: f32,
    worst: f32,
}

impl FrameReport {
    /// Nearest-rank percentiles of `samples`; `None` when there are none.
    fn of(samples: &[f32]) -> Option<FrameReport> {
        let mut sorted: Vec<f32> = samples.iter().copied().filter(|ms| ms.is_finite()).collect();
        sorted.sort_unstable_by(f32::total_cmp);
        let worst = *sorted.last()?;
        let rank = |p: f32| sorted[((p * sorted.len() as f32).ceil() as usize).clamp(1, sorted.len()) - 1];
        Some(FrameReport { frames: sorted.len(), p50: rank(0.5), p95: rank(0.95), p99: rank(0.99), worst })
    }
}

impl std::fmt::Display for FrameReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} frames: p50 {:.1} ms, p95 {:.1} ms, p99 {:.1} ms, worst {:.1} ms",
            self.frames, self.p50, self.p95, self.p99, self.worst
        )
    }
}

fn spawn_frame_time_text(mut commands: Commands) {
    commands.spawn((
        FrameTimeText,
        Text::new(""),
        TextFont { font_size: FontSize::Px(8.0), ..default() },
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.8)),
        Node { position_type: PositionType::Absolute, left: px(4), bottom: px(16), ..default() },
        GlobalZIndex(i32::MAX),
        Pickable::IGNORE,
    ));
}

/// The overlay line naming the run seed.
#[derive(Component)]
struct SeedText;

fn spawn_seed_text(mut commands: Commands) {
    commands.spawn((
        SeedText,
        Text::new(""),
        TextFont { font_size: FontSize::Px(8.0), ..default() },
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.8)),
        Node { position_type: PositionType::Absolute, left: px(4), bottom: px(28), ..default() },
        GlobalZIndex(i32::MAX),
        Pickable::IGNORE,
    ));
}

fn show_seed(seed: Res<RunSeed>, mut text: Query<&mut Text, With<SeedText>>) {
    let line = match seed.fixed {
        Some(fixed) => format!("seed {fixed} (fixed)"),
        // No run yet.
        None if *seed == RunSeed::default() => String::new(),
        None => format!("seed {}", seed.current),
    };
    // Replays are saved in debug mode (see `replays`).
    let line = if line.is_empty() { line } else { format!("{line} | F8 or R saves a replay") };
    for mut text in &mut text {
        text.0.clone_from(&line);
    }
}

/// Collects each frame's wall-clock time and reports the window's
/// percentiles once it is [`REPORT_EVERY`] seconds long.
fn report_frame_times(
    time: Res<Time<Real>>,
    mut times: ResMut<FrameTimes>,
    mut text: Query<&mut Text, With<FrameTimeText>>,
) {
    let delta = time.delta_secs();
    times.samples.push(delta * 1000.0);
    times.elapsed += delta;
    if times.elapsed < REPORT_EVERY {
        return;
    }
    if let Some(report) = FrameReport::of(&times.samples) {
        info!("Frame time over {REPORT_EVERY} s: {report}");
        for mut text in &mut text {
            text.0 = report.to_string();
        }
    }
    times.samples.clear();
    times.elapsed = 0.0;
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
pub(crate) fn debug_requested() -> bool {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .is_some_and(|search| wants_debug(&search))
}

/// Natively, `EMBERBOUND_DEBUG=1` plays the part of `?debug`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn debug_requested() -> bool {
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
    fn frame_reports_use_nearest_rank_percentiles() {
        // 1..=100 ms, shuffled: each percentile is its own rank.
        let samples: Vec<f32> = (1..=100).map(|i| ((i * 37) % 100 + 1) as f32).collect();
        let report = FrameReport::of(&samples).unwrap();
        assert_eq!(report, FrameReport { frames: 100, p50: 50.0, p95: 95.0, p99: 99.0, worst: 100.0 });
    }

    #[test]
    fn a_single_slow_frame_shows_as_the_worst_not_the_median() {
        let mut samples = vec![16.7; 59];
        samples.push(250.0);
        let report = FrameReport::of(&samples).unwrap();
        assert_eq!((report.p50, report.p95, report.worst), (16.7, 16.7, 250.0));
        assert_eq!(report.p99, 250.0, "1 frame in 60 is above the 99th percentile's rank");
    }

    #[test]
    fn no_frames_no_report() {
        assert_eq!(FrameReport::of(&[]), None);
        assert_eq!(FrameReport::of(&[f32::NAN]), None);
        assert_eq!(FrameReport::of(&[8.0]).map(|r| (r.p50, r.p99)), Some((8.0, 8.0)));
    }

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
