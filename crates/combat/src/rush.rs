//! Run variety: Asena's Fury. Each kill hurries the hero's attacks for a
//! few seconds, up to a handful of kills; the rush is gone once it runs
//! out. Kills are counted in `Resolve`; the next swing feels them: it
//! leaves a shorter cooldown (see [`Rush::cooldown`]), never shorter than
//! the boons' own floor.

use bevy::prelude::*;
use emberbound_core::{ActorDied, ActorKind, HeroState, Tuning};
use emberbound_domain::powers::{PowerLimits, Rush};
use emberbound_domain::progression::HeroStats;

/// The run's rush of kills.
#[derive(Resource, Default, Debug)]
pub struct Fury(Rush);

impl Fury {
    /// The cooldown a swing leaves now, hurried by the rush.
    pub(crate) fn cooldown(&self, stats: &HeroStats, limits: &PowerLimits) -> f32 {
        self.0.cooldown(stats, limits)
    }

    #[cfg(test)]
    pub(crate) fn of(rush: Rush) -> Self {
        Self(rush)
    }
}

pub fn reset(mut fury: ResMut<Fury>) {
    *fury = Fury::default();
}

/// Counts this step's kills into the rush. A monster a summoner raised
/// counts for nothing, as everywhere.
pub fn rouse(
    mut deaths: MessageReader<ActorDied>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    mut fury: ResMut<Fury>,
) {
    let kills = deaths.read().filter(|death| !matches!(death.kind, ActorKind::Hero) && !death.raised).count();
    fury.0.rouse(&hero_state.stats, kills as u32, &tuning.boons.powers);
}

/// Lets the rush wear, before the step's swing.
pub fn wear(time: Res<Time>, mut fury: ResMut<Fury>) {
    fury.0.wear(time.delta_secs());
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
            .init_resource::<Tuning>()
            .init_resource::<Fury>()
            .add_systems(Update, (wear, rouse).chain());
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
        let most = app.world().resource::<Tuning>().boons.powers.rush_kills;
        assert_eq!(kills(&app), most, "capped, the raised not counted");
        for _ in 0..40 {
            app.update();
        }
        assert_eq!(kills(&app), 0, "run out");
    }

    /// Five kills at 10% a kill: the next swing leaves a cooldown half again
    /// as quick; a rush past the limit is held to it and to the floor.
    #[test]
    fn the_rush_hurries_the_swing_within_its_limits() {
        let mut app = app(0.1);
        for _ in 0..5 {
            kill(&mut app, false);
        }
        app.update();
        let limits = emberbound_domain::boons::BoonTable::shipped().limits;
        let mut stats = app.world().resource::<HeroState>().stats;
        stats.attack_cooldown = 0.45;
        let fury = app.world().resource::<Fury>();
        assert!((fury.cooldown(&stats, &limits) - 0.3).abs() < 1e-5);
        stats.rush_haste = 0.24;
        stats.attack_cooldown = 0.15;
        assert_eq!(fury.cooldown(&stats, &limits), limits.attack_cooldown_floor);
    }

    #[test]
    fn no_rush_without_the_kut() {
        let mut app = app(0.0);
        kill(&mut app, false);
        app.update();
        assert_eq!(kills(&app), 0);
    }
}
