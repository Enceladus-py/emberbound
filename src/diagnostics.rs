//! Which GPU the game renders with: logged once the renderer is up, and
//! shown in a corner with `?debug` in the page URL, so a report of broken
//! rendering on some phone comes with the GPU and driver that caused it.
//!
//! With `?debug`, frame times are also reported every [`REPORT_EVERY`]
//! seconds (median, 95th and 99th percentile, worst), in the log and in the
//! same corner. The `cheats` build's stress scenario (`X`) is the load to
//! measure them under. Each report also names the graphics quality and the
//! monsters on the map, so two reports can be told apart. The current run's
//! seed is shown there too, so a report of a bug names the run that hit it.
//!
//! Always on, debug or not: the game's one look at the frame rate (#70).
//! While nobody has set the graphics quality, the first [`QualityProbe::WINDOW`]
//! seconds of fighting in each run are timed, and of each stay in the Hearth
//! camp (#424), where the game opens, once it stands; and if most of those frames
//! were slow the quality drops to Low, saved as the game's pick
//! (`QualitySetBy::Auto`). It never raises it again and never touches a
//! quality the player chose, so it cannot flip back and forth. Only what is
//! drawn changes: the probe runs in `Update`, outside the gameplay step.

use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use emberbound_core::{GameState, Monster, PlayerProfile, RunPhase, RunSeed};

pub struct DiagnosticsPlugin;

impl Plugin for DiagnosticsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, report_adapter.run_if(not(resource_exists::<AdapterReported>)))
            .init_resource::<QualityProbe>()
            .add_systems(OnEnter(GameState::InRun), |mut probe: ResMut<QualityProbe>| {
                *probe = QualityProbe::default();
            })
            .add_systems(OnEnter(GameState::Hearth), |mut probe: ResMut<QualityProbe>| {
                *probe = QualityProbe::after(QualityProbe::SETTLE);
            })
            .add_systems(Update, probe_quality.run_if(measured).run_if(not(emberbound_core::catching_up)));
        if debug_requested() {
            app.insert_resource(emberbound_ui::ShowSeed(true))
                .init_resource::<FrameTimes>()
                .add_systems(Startup, (spawn_frame_time_text, spawn_seed_text))
                .add_systems(Last, report_frame_times)
                .add_systems(Last, show_seed.run_if(resource_changed::<RunSeed>));
        }
    }
}

/// Whether the world is being drawn at its full cost: in a fight, and in the
/// camp.
fn measured(screen: Res<State<GameState>>, phase: Option<Res<State<RunPhase>>>) -> bool {
    *screen.get() == GameState::Hearth || phase.is_some_and(|phase| *phase.get() == RunPhase::Fighting)
}

/// Seconds between frame-time reports.
const REPORT_EVERY: f32 = 10.0;

/// Times the first seconds of fighting in a run, to tell whether the device
/// keeps up with High graphics quality.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub(crate) struct QualityProbe {
    /// Seconds still to let pass before timing.
    settling: f32,
    /// Seconds timed so far.
    seconds: f32,
    frames: u32,
    /// Frames slower than [`QualityProbe::SLOW_FRAME`].
    slow: u32,
    /// Judged for this run or stay.
    done: bool,
}

impl QualityProbe {
    /// Seconds timed.
    pub(crate) const WINDOW: f32 = 10.0;
    /// A frame slower than this (under 24 fps) is slow. The budget is a
    /// steady 30 fps on a low-end phone, so a phone locked at 30 Hz (33 ms
    /// frames, as in battery saver) keeps High; one that cannot hold 24
    /// is better off with Low.
    pub(crate) const SLOW_FRAME: f32 = 1.0 / 24.0;
    /// The most one frame counts towards the window: a hidden tab or a
    /// suspended app comes back with one huge frame, which says nothing
    /// about the device.
    const LONGEST_FRAME: f32 = 0.25;

    /// Seconds the camp is left alone as it opens: its models and shaders
    /// are made then, which says nothing about how it runs.
    pub(crate) const SETTLE: f32 = 4.0;

    /// A probe that lets `settling` seconds pass before it times anything.
    pub(crate) fn after(settling: f32) -> Self {
        Self { settling, ..Self::default() }
    }

    /// Adds one frame of `seconds`. Once the window is full, the verdict:
    /// `Some(true)` when more than half of its frames were slow (the median
    /// frame was slow, so the frame time stayed high rather than spiked).
    /// `None` before that, and after the verdict.
    pub(crate) fn record(&mut self, seconds: f32) -> Option<bool> {
        if self.done || !seconds.is_finite() || seconds <= 0.0 {
            return None;
        }
        if self.settling > 0.0 {
            self.settling -= seconds.min(Self::LONGEST_FRAME);
            return None;
        }
        self.seconds += seconds.min(Self::LONGEST_FRAME);
        self.frames += 1;
        if seconds > Self::SLOW_FRAME {
            self.slow += 1;
        }
        if self.seconds < Self::WINDOW {
            return None;
        }
        self.done = true;
        Some(self.slow * 2 > self.frames)
    }
}

/// Lowers the graphics quality once, by itself, on a device that cannot
/// keep up; see the module docs.
fn probe_quality(time: Res<Time<Real>>, mut probe: ResMut<QualityProbe>, mut profile: ResMut<PlayerProfile>) {
    // Read without marking the profile changed, so it is not saved for nothing.
    if probe.done || !profile.settings.graphics_unset() {
        return;
    }
    let Some(slow) = probe.record(time.delta_secs()) else { return };
    let share = probe.slow as f32 / probe.frames.max(1) as f32;
    if slow {
        info!(
            "{:.0}% of the first {} frames took over {:.0} ms: graphics quality set to Low",
            share * 100.0,
            probe.frames,
            QualityProbe::SLOW_FRAME * 1000.0
        );
        profile.settings.auto_lower_graphics();
    } else {
        debug!(
            "{:.0}% of the first {} frames were slow: graphics quality stays",
            share * 100.0,
            probe.frames
        );
    }
}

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
    profile: Res<PlayerProfile>,
    monsters: Query<(), With<Monster>>,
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
        // What was drawn: the quality and the crowd it was drawn for.
        let load = format!("{:?} graphics, {} monsters", profile.settings.graphics, monsters.iter().count());
        info!("Frame time over {REPORT_EVERY} s: {report} ({load})");
        for mut text in &mut text {
            text.0 = format!("{report} | {load}");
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

    /// Feeds `frames` frames of `ms` milliseconds; the verdict, if one came.
    fn probe(probe: &mut QualityProbe, frames: usize, ms: f32) -> Option<bool> {
        (0..frames).filter_map(|_| probe.record(ms / 1000.0)).last()
    }

    #[test]
    fn ten_seconds_mostly_over_the_frame_budget_ask_for_low_quality() {
        // 15 fps throughout: 150 frames make the window.
        let mut slow = QualityProbe::default();
        assert_eq!(probe(&mut slow, 149, 66.7), None, "not judged before the window is full");
        assert_eq!(probe(&mut slow, 1, 66.7), Some(true));
        assert_eq!(probe(&mut slow, 600, 66.7), None, "judged once a run");

        // 60 fps with a hitch at the start and a slow patch: still High.
        let mut fine = QualityProbe::default();
        assert_eq!(probe(&mut fine, 1, 900.0), None);
        assert_eq!(probe(&mut fine, 100, 40.0), None);
        assert_eq!(probe(&mut fine, 600, 16.7), Some(false), "the frame time spiked, it did not stay high");

        // A phone locked at 30 Hz meets the budget, so it keeps High.
        let mut locked = QualityProbe::default();
        assert_eq!(probe(&mut locked, 400, 33.4), Some(false));
    }

    /// The camp opening, slow while its models are made, is not judged.
    #[test]
    fn a_slow_opening_is_not_held_against_the_camp() {
        let mut opening = QualityProbe::after(QualityProbe::SETTLE);
        assert_eq!(probe(&mut opening, 15, 250.0), None);
        assert_eq!(probe(&mut opening, 700, 16.7), Some(false));
        let mut slow = QualityProbe::after(QualityProbe::SETTLE);
        assert_eq!(probe(&mut slow, 230, 66.7), Some(true));
    }

    #[test]
    fn a_hidden_tab_does_not_end_the_window_or_count_as_a_slow_device() {
        let mut probe_ = QualityProbe::default();
        assert_eq!(probe_.record(30.0), None, "one huge frame counts a quarter of a second");
        assert_eq!(probe(&mut probe_, 600, 16.7), Some(false));
        for odd in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(QualityProbe::default().record(odd), None);
        }
    }

    #[test]
    fn the_game_lowers_an_unset_quality_once_and_leaves_a_chosen_one() {
        use bevy::state::app::StatesPlugin;
        use bevy::time::TimeUpdateStrategy;
        use emberbound_domain::profile::{GraphicsQuality, QualitySetBy};
        use std::time::Duration;

        let play_in = |screen: GameState, chosen: Option<GraphicsQuality>, frame_ms: u64| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, StatesPlugin))
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(frame_ms)))
                .init_state::<GameState>()
                .add_sub_state::<RunPhase>()
                .init_resource::<PlayerProfile>()
                .init_resource::<QualityProbe>()
                .add_systems(Update, probe_quality.run_if(measured));
            if let Some(quality) = chosen {
                app.world_mut().resource_mut::<PlayerProfile>().settings.choose_graphics(quality);
            }
            app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
            for _ in 0..(12_000 / frame_ms) {
                app.update();
            }
            let settings = app.world().resource::<PlayerProfile>().settings;
            (settings.graphics, settings.graphics_set_by)
        };
        let play = |chosen, frame_ms| play_in(GameState::InRun, chosen, frame_ms);
        assert_eq!(play(None, 50), (GraphicsQuality::Low, QualitySetBy::Auto), "20 fps: Low");
        assert_eq!(play(None, 16), (GraphicsQuality::High, QualitySetBy::Default), "60 fps: untouched");
        let mine = (GraphicsQuality::High, QualitySetBy::Player);
        assert_eq!(play(Some(GraphicsQuality::High), 50), mine, "the player's High stays");
        // The camp, where the game opens, is judged too; a menu is not.
        assert_eq!(play_in(GameState::Hearth, None, 50), (GraphicsQuality::Low, QualitySetBy::Auto));
        assert_eq!(play_in(GameState::Shop, None, 50), (GraphicsQuality::High, QualitySetBy::Default));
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
