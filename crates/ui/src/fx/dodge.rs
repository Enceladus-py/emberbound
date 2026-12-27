//! A perfect dodge (#555): time slows for a moment and a ring spreads from
//! the hero (the word over them is `pickup_text`'s). Only the speed of the
//! frame clock changes, so the run takes the very same steps, further apart.

use bevy::prelude::*;
use emberbound_core::{FxKind, FxRequest, GameState, PerfectDodged, RunPhase, Tuning};

/// How far the ring spreads, in world units.
const RING: f32 = 26.0;

pub(crate) fn plugin(app: &mut App) {
    // Not only while fighting: leaving the fight must give time back.
    app.init_resource::<SlowTime>()
        .add_systems(Update, (slow_time, spread_ring).run_if(not(emberbound_core::catching_up)));
}

/// Seconds of the player's clock time stays slowed.
#[derive(Resource, Default)]
struct SlowTime(f32);

fn slow_time(
    real: Res<Time<Real>>,
    tuning: Res<Tuning>,
    phase: Option<Res<State<RunPhase>>>,
    mut dodged: MessageReader<PerfectDodged>,
    mut slow: ResMut<SlowTime>,
    mut clock: ResMut<Time<Virtual>>,
) {
    let rules = &tuning.progression.perfect_dodge;
    slow.0 = (slow.0 - real.delta_secs()).max(0.0);
    if dodged.read().count() > 0 {
        slow.0 = rules.slow_seconds;
    }
    if !phase.is_some_and(|phase| *phase.get() == RunPhase::Fighting) {
        slow.0 = 0.0;
    }
    let speed = if slow.0 > 0.0 { rules.slow_factor } else { 1.0 };
    if clock.relative_speed() != speed {
        clock.set_relative_speed(speed);
    }
}

fn spread_ring(
    state: Res<State<GameState>>,
    mut dodged: MessageReader<PerfectDodged>,
    mut fx: MessageWriter<FxRequest>,
) {
    for dodge in dodged.read() {
        if *state.get() == GameState::InRun {
            let edge = dodge.position + Vec2::X * RING;
            fx.write(FxRequest::between(FxKind::FrostRing, dodge.position, edge));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;

    use super::*;

    #[test]
    fn time_slows_for_a_moment_and_comes_back() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, plugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(50)));
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        let rules = app.world().resource::<Tuning>().progression.perfect_dodge;
        let speed = |app: &App| app.world().resource::<Time<Virtual>>().relative_speed();
        assert_eq!(speed(&app), 1.0);

        let dodge = PerfectDodged { position: Vec2::ZERO };
        app.world_mut().write_message(dodge);
        app.update();
        assert_eq!(speed(&app), rules.slow_factor);
        for _ in 0..(rules.slow_seconds / 0.05).ceil() as usize + 1 {
            app.update();
        }
        assert_eq!(speed(&app), 1.0, "by the player's clock, not the slowed one");

        app.world_mut().write_message(dodge);
        app.update();
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(RunPhase::Paused);
        app.update();
        assert_eq!(speed(&app), 1.0, "a pause gives time back");
    }
}
