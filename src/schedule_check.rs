//! Checks on how the gameplay step is put together, and that a run plays
//! out the same from the same seed and inputs.

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};
    use bevy::prelude::*;
    use bevy::state::app::StatesPlugin;

    /// Every plugin that adds gameplay systems, without a window or renderer.
    fn gameplay_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, AssetPlugin::default()))
            // Presentation resources some plugins create while building.
            .init_asset::<Image>()
            .init_asset::<TextureAtlasLayout>()
            .init_asset::<Mesh>()
            .init_asset::<ColorMaterial>()
            // Window events the session listens to; no window sends them here.
            .add_message::<bevy::window::WindowFocused>()
            .add_message::<bevy::window::WindowOccluded>()
            .add_plugins(emberbound_core::CorePlugin)
            .add_plugins((crate::session::SessionPlugin, crate::commands::CommandsPlugin))
            .add_plugins((
                emberbound_world::WorldPlugin,
                emberbound_combat::CombatPlugin,
                emberbound_monsters::MonstersPlugin,
            ));
        app
    }

    /// Two systems that touch the same data with no order between them run
    /// in either order on a multi-threaded executor, so a run would not play
    /// out the same twice. Order them (see `emberbound_core::Owner`).
    #[test]
    fn no_two_gameplay_systems_race_for_the_same_data() {
        let mut app = gameplay_app();
        let world = app.world_mut();
        let mut schedule = world.resource_mut::<Schedules>().remove(FixedUpdate).expect("gameplay step");
        schedule
            .set_build_settings(ScheduleBuildSettings { ambiguity_detection: LogLevel::Error, ..default() });
        if let Err(error) = schedule.initialize(world) {
            panic!("{}", error.to_string(schedule.graph(), world));
        }
    }

    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::{
        CommandQueue, GameRng, GameState, Health, HeroState, Interpolated, Monster, Player, RunPhase,
        RunSeed, RunStats,
    };
    use emberbound_domain::command::{Command, Intent};

    /// A minute of play: walking a square, swinging all the while, dashing
    /// at every corner. Every boon offer takes its first card.
    fn script(seed: u64) -> Vec<Command> {
        let mut commands = vec![Command::StartRun { seed: Some(seed) }];
        let sides = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
        for side in sides.iter().cycle().take(20) {
            let walk = Intent { movement: *side, attack: true, ..default() };
            commands.push(Command::Intent(Intent { dash: true, ..walk }));
            commands.push(Command::Hold { intent: walk, ticks: 179 });
        }
        // Stop at exactly this tick, however many steps the frame has left.
        commands.push(Command::Pause);
        // Picks wait at the back and land whenever an offer comes.
        commands.extend((0..40).map(|_| Command::ChooseBoon { index: 0 }));
        commands
    }

    /// Plays `script(seed)` headless in frames of `steps_per_frame`
    /// gameplay steps, then describes everything the run decided.
    fn play(seed: u64, steps_per_frame: f64) -> String {
        let mut app = gameplay_app();
        let step = app.world().resource::<Time<Fixed>>().timestep();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(step.mul_f64(steps_per_frame)));
        app.world_mut().resource_mut::<CommandQueue>().extend(script(seed));
        let mut frames = 0;
        let mut started = false;
        // Until the script pauses the run, or the run is over.
        while frames < 20_000 {
            app.update();
            frames += 1;
            let in_run = *app.world().resource::<State<GameState>>().get() == GameState::InRun;
            started |= in_run;
            let paused =
                app.world().get_resource::<State<RunPhase>>().map(|p| *p.get()) == Some(RunPhase::Paused);
            if started && (!in_run || paused) {
                break;
            }
        }
        assert!(frames < 20_000, "the script never finished");
        fingerprint(&mut app)
    }

    /// Gameplay positions (not the blends drawn between steps), health, progress, run stats, every monster and the next
    /// roll of the run's rng: two runs that agree here played out the same.
    fn fingerprint(app: &mut App) -> String {
        let world = app.world_mut();
        let state = *world.resource::<State<GameState>>().get();
        let phase = world.get_resource::<State<RunPhase>>().map(|phase| *phase.get());
        let seed = world.resource::<RunSeed>().current;
        let hero = *world.resource::<HeroState>();
        let stats = *world.resource::<RunStats>();
        let player = world
            .query_filtered::<(&Interpolated, &Health), With<Player>>()
            .iter(world)
            .map(|(at, h)| format!("{:?} {}/{}", at.position(), h.current(), h.max()))
            .collect::<Vec<_>>();
        let mut monsters = world
            .query::<(&Monster, &Interpolated, &Health)>()
            .iter(world)
            .map(|(m, at, h)| format!("{:?} {:?} {}", m.kind, at.position(), h.current()))
            .collect::<Vec<_>>();
        monsters.sort();
        let roll = world.resource_mut::<GameRng>().next_u64();
        format!(
            "{state:?} {phase:?} seed {seed}\nlevel {} xp {} {:?}\n{stats:?}\nhero {player:?}\n{} monsters {monsters:?}\nroll {roll}",
            hero.progress.level(),
            hero.progress.xp(),
            hero.stats,
            monsters.len(),
        )
    }

    #[test]
    fn the_same_seed_and_inputs_play_out_the_same_at_any_frame_rate() {
        let first = play(42, 1.0);
        assert!(first.contains("seed 42"), "{first}");
        assert!(!first.contains(" 0 monsters"), "the run should have met monsters: {first}");
        assert_eq!(play(42, 1.0), first, "the same run twice");
        // A 30 Hz screen and an uneven one see the same run as a 60 Hz one.
        assert_eq!(play(42, 2.0), first, "two steps per frame");
        assert_eq!(play(42, 0.7), first, "an uneven frame rate");
        assert_ne!(play(43, 1.0), first, "another seed, another run");
    }
}
