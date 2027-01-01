//! # Emberbound
//!
//! Composition root: wires the engine, the shared kernel and one plugin per
//! bounded context together. The only place that knows every crate.
//!
//! The game comes in two plugin groups:
//!
//! * [`GameplayPlugins`]: the shared kernel, the run's life cycle, the
//!   command handler and the simulation of the world, combat and monsters.
//!   They need no window, renderer, audio or input device.
//! * [`PresentationPlugins`]: everything a player sees, hears and touches:
//!   devices, the stored profile, achievements, gear drops, language,
//!   camera, ground drawing, the 3D view, y-sorting, UI, effects, sound,
//!   haptics and diagnostics.
//!
//! The game adds both on top of Bevy's `DefaultPlugins` (see `main.rs`);
//! [`headless_app`] runs the gameplay alone, as fast as it is stepped.

#[cfg(feature = "presentation")]
pub mod achievements;
#[cfg(feature = "presentation")]
pub mod analytics;
pub mod balance;
#[cfg(feature = "cheats")]
mod cheats;
mod checks;
mod commands;
#[cfg(feature = "presentation")]
mod daily;
pub mod data_dir;
#[cfg(feature = "presentation")]
mod diagnostics;
#[cfg(feature = "presentation")]
pub mod game_account;
#[cfg(feature = "presentation")]
mod gear_drops;
mod grudge;
#[cfg(feature = "presentation")]
mod haptics;
#[cfg(all(feature = "presentation", not(target_arch = "wasm32")))]
mod hot_reload;
#[cfg(feature = "presentation")]
mod input;
pub mod journal;
#[cfg(feature = "presentation")]
mod language;
#[cfg(feature = "presentation")]
mod loading;
#[cfg(feature = "presentation")]
mod notch;
mod objectives;
#[cfg(feature = "presentation")]
mod profile;
mod query;
#[cfg(feature = "presentation")]
pub mod ranking;
#[cfg(feature = "presentation")]
mod replays;
#[cfg(feature = "presentation")]
mod resume;
#[cfg(feature = "presentation")]
mod scrolls;
mod session;
mod shade;
pub mod sim;
mod synergies;

#[cfg(feature = "presentation")]
pub use profile::{KeyValueStore, ProfileStore};

use bevy::app::PluginGroupBuilder;
use bevy::ecs::schedule::SingleThreadedExecutor;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
#[cfg(feature = "presentation")]
use bevy::window::WindowMode;
use emberbound_core::{CommandQueue, GameState};
use emberbound_domain::command::Command;

/// The game's version, stamped on replays: a replay only plays back on the
/// version that recorded it.
pub const GAME_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The rules of the game, with no window, renderer, audio or devices.
/// Add after Bevy's time and state plugins (`DefaultPlugins`, or
/// `MinimalPlugins` and `StatesPlugin`).
pub struct GameplayPlugins;

impl PluginGroup for GameplayPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(emberbound_core::CorePlugin)
            .add(session::SessionPlugin)
            .add(commands::CommandsPlugin)
            .add(objectives::ObjectivesPlugin)
            .add(emberbound_world::WorldPlugin)
            .add(emberbound_combat::CombatPlugin)
            .add(emberbound_monsters::MonstersPlugin)
    }
}

/// What the player sees, hears and touches. Add after [`GameplayPlugins`],
/// on top of Bevy's `DefaultPlugins`. Needs the `presentation` feature (on by default).
#[cfg(feature = "presentation")]
pub struct PresentationPlugins;

#[cfg(feature = "presentation")]
impl PluginGroup for PresentationPlugins {
    fn build(self) -> PluginGroupBuilder {
        // How the world is shown (#339), chosen before anything is drawn:
        // isometric unless `?view=flat` (`EMBERBOUND_VIEW=flat`) asks for
        // the old straight-down view.
        if let Some(angle) =
            query::setting("view", "EMBERBOUND_VIEW").as_deref().and_then(emberbound_core::ViewAngle::named)
        {
            emberbound_core::ViewAngle::choose(angle);
        }
        let group = PluginGroupBuilder::start::<Self>()
            .add(input::InputPlugin)
            // Before the language, which starts in the profile's.
            .add(profile::ProfilePlugin)
            // Once the profile is loaded: a run cut short begins from it.
            .add(resume::ResumePlugin)
            // Presentation and profile only: never part of a run.
            .add(achievements::AchievementsPlugin)
            .add(game_account::GameAccountPlugin)
            .add(analytics::AnalyticsPlugin)
            .add(daily::DailyPlugin)
            .add(ranking::RankingPlugin)
            .add(gear_drops::GearDropsPlugin)
            .add(scrolls::ScrollsPlugin)
            .add(language::LanguagePlugin)
            .add(diagnostics::DiagnosticsPlugin)
            .add(replays::ReplaysPlugin)
            .add(haptics::HapticsPlugin)
            .add(loading::LoadingPlugin)
            .add(notch::NotchPlugin)
            .add(emberbound_world::WorldViewPlugin)
            .add(emberbound_view3d::View3dPlugin)
            .add(emberbound_combat::CombatViewPlugin)
            .add(emberbound_ui::UiPlugin)
            .add(emberbound_audio::SoundPlugin);
        #[cfg(not(target_arch = "wasm32"))]
        let group = group.add(hot_reload::HotReloadPlugin);
        #[cfg(feature = "cheats")]
        let group = group.add(cheats::CheatsPlugin);
        group
    }
}

/// Plays the game until the player leaves: Bevy's window, renderer and audio,
/// with the gameplay and presentation plugin groups on top. The desktop and
/// web program (`src/main.rs`) and the Android library (`crates/android`)
/// both start here.
#[cfg(feature = "presentation")]
pub fn play() {
    play_edition(Edition::Full);
}

/// Which game is played.
#[cfg(feature = "presentation")]
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Edition {
    /// The game as players get it.
    #[default]
    Full,
    /// For trying things out: the profile owns everything from the start
    /// (`Profile::open_everything`).
    Test,
}

/// [`play`], as `edition`.
#[cfg(feature = "presentation")]
pub fn play_edition(edition: Edition) {
    App::new()
        .insert_resource(edition)
        .add_plugins(
            DefaultPlugins
                // Crisp pixels: never blur sprites when scaling.
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Alazar: Dragon of Embers".into(),
                        canvas: Some("#game".into()),
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: true,
                        // On iOS a windowed game is laid out at the size it asks
                        // for, however small the screen.
                        mode: if cfg!(target_os = "ios") {
                            WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
                        } else {
                            WindowMode::Windowed
                        },
                        ..default()
                    }),
                    ..default()
                }),
        )
        .insert_resource(ClearColor(Color::srgb_u8(0x12, 0x10, 0x1a)))
        .add_plugins(GameplayPlugins)
        .add_plugins(PresentationPlugins)
        .run();
}

/// The gameplay alone, not started: no window, renderer, audio or devices,
/// and a manual clock that runs exactly one gameplay step per `update`.
/// Push commands onto the [`CommandQueue`] to play it.
pub fn headless_gameplay() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin)).add_plugins(GameplayPlugins);
    // One thread: a step's systems are tiny, so waking worker threads costs
    // more than the work (over ten times slower in the `sim` tool).
    let world = app.world_mut();
    let labels: Vec<_> = world.resource::<Schedules>().iter().map(|(_, schedule)| schedule.label()).collect();
    for label in labels {
        if let Some(schedule) = world.resource_mut::<Schedules>().get_mut(label) {
            schedule.set_executor(SingleThreadedExecutor::new());
        }
    }
    let step = app.world().resource::<Time<Fixed>>().timestep();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(step));
    app
}

/// [`headless_gameplay`] with a run from `seed` already started: the menus
/// are skipped and the run is entered through `StartRun`.
pub fn headless_app(seed: u64) -> App {
    let mut app = headless_gameplay();
    app.world_mut().resource_mut::<CommandQueue>().push_back(Command::StartRun { seed: Some(seed) });
    for _ in 0..10 {
        if *app.world().resource::<State<GameState>>().get() == GameState::InRun {
            return app;
        }
        app.update();
    }
    panic!("the headless run never started");
}
