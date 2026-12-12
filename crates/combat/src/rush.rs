//! Run variety: Asena's Fury. Each kill hurries the hero's attacks for a
//! few seconds, up to a handful of kills; the rush is gone once it runs
//! out. Kills are counted in `Resolve`; the next step's swing feels them.

use bevy::prelude::*;
use emberbound_core::{ActorDied, ActorKind, HeroState};
use emberbound_domain::powers::Rush;

use crate::sword::SwingCooldown;

/// The run's rush of kills.
#[derive(Resource, Default, Debug)]
pub struct Fury(Rush);

pub fn reset(mut fury: ResMut<Fury>) {
    *fury = Fury::default();
}

/// Counts this step's kills into the rush. A monster a summoner raised
/// counts for nothing, as everywhere.
pub fn rouse(mut deaths: MessageReader<ActorDied>, hero_state: Res<HeroState>, mut fury: ResMut<Fury>) {
    let kills = deaths.read().filter(|death| !matches!(death.kind, ActorKind::Hero) && !death.raised).count();
    fury.0.rouse(&hero_state.stats, kills as u32);
}

/// Winds the swing's cooldown on faster while the rush lasts, then lets
/// the rush wear.
pub fn hasten(
    time: Res<Time>,
    hero_state: Res<HeroState>,
    mut fury: ResMut<Fury>,
    mut cooldown: ResMut<SwingCooldown>,
) {
    let dt = time.delta_secs();
    cooldown.hasten(dt * fury.0.haste(&hero_state.stats));
    fury.0.wear(dt);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use emberbound_domain::bestiary::MonsterKind;

    use super::*;

    fn app(haste: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .add_message::<ActorDied>()
            .init_resource::<HeroState>()
            .init_resource::<Fury>()
            .init_resource::<SwingCooldown>()
            .add_systems(Update, (hasten, rouse).chain());
        app.world_mut().resource_mut::<HeroState>().stats.rush_haste = haste;
        app.update();
        app
    }

    fn kill(app: &mut App, raised: bool) {
        let entity = app.world_mut().spawn_empty().id();
        let kind = ActorKind::Monster(MonsterKind::Goblin);
        app.world_mut().write_message(ActorDied { entity, kind, position: Vec2::ZERO, raised });
    }

    fn kills(app: &App) -> u32 {
        app.world().resource::<Fury>().0.kills()
    }

    #[test]
    fn kills_build_a_rush_that_runs_out() {
        let mut app = app(0.1);
        for _ in 0..7 {
            kill(&mut app, false);
        }
        kill(&mut app, true);
        app.update();
        assert_eq!(kills(&app), emberbound_domain::powers::RUSH_KILLS, "capped, the raised not counted");
        for _ in 0..40 {
            app.update();
        }
        assert_eq!(kills(&app), 0, "run out");
    }

    #[test]
    fn the_rush_hurries_the_swing() {
        let mut app = app(0.1);
        for _ in 0..5 {
            kill(&mut app, false);
        }
        app.update();
        app.world_mut().resource_mut::<SwingCooldown>().set_remaining(1.0);
        app.update();
        // 0.1 s at half again as fast (5 kills at 10%): 0.05 s more.
        let left = app.world().resource::<SwingCooldown>().remaining();
        assert!((left - 0.95).abs() < 1e-4, "{left}");
    }

    #[test]
    fn no_rush_without_the_kut() {
        let mut app = app(0.0);
        kill(&mut app, false);
        app.update();
        assert_eq!(kills(&app), 0);
    }
}
