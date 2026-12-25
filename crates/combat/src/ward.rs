//! Run variety: the Ember Ward. Once taken, a ward of embers turns aside
//! the next blow on the hero (in `damage::resolve`, through
//! [`crate::blows::Kut`]), then rekindles over the kut's seconds.

use bevy::prelude::*;
use emberbound_core::HeroState;
use emberbound_domain::powers;
use emberbound_domain::progression::HeroStats;

/// The run's ember ward.
#[derive(Resource, Default, Debug)]
pub struct Ward(powers::Ward);

impl Ward {
    pub(crate) fn block(&mut self, stats: &HeroStats) -> bool {
        self.0.block(stats)
    }
}

pub fn reset(mut ward: ResMut<Ward>) {
    *ward = Ward::default();
}

/// Rekindles the ward on the run's clock.
pub fn recharge(time: Res<Time>, hero_state: Res<HeroState>, mut ward: ResMut<Ward>) {
    if hero_state.stats.ward_seconds > 0.0 {
        ward.0.tick(time.delta_secs());
    }
}

#[cfg(test)]
mod tests {
    use emberbound_core::{
        ActorDied, Announce, DamageApplied, DamageRequest, FxRequest, GameRng, Health, Invulnerable,
        Language, Player, ScreenShake, Tuning,
    };
    use emberbound_domain::combat::AttackProfile;

    use super::*;
    use crate::blows::BlowLanded;
    use crate::damage::{Rebirths, resolve};

    fn app(ward_seconds: f32) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<DamageRequest>()
            .add_message::<DamageApplied>()
            .add_message::<ActorDied>()
            .add_message::<Announce>()
            .add_message::<FxRequest>()
            .add_message::<BlowLanded>()
            .add_message::<crate::duet::BreathLanded>()
            .init_resource::<HeroState>()
            .init_resource::<Tuning>()
            .init_resource::<Rebirths>()
            .init_resource::<GameRng>()
            .init_resource::<ScreenShake>()
            .init_resource::<Language>()
            .init_resource::<Ward>()
            .init_resource::<emberbound_core::PotionEffects>()
            .init_resource::<emberbound_core::RunStats>()
            .add_systems(Update, (recharge, resolve).chain());
        app.world_mut().resource_mut::<HeroState>().stats.ward_seconds = ward_seconds;
        let hero = app.world_mut().spawn((Player, Transform::default(), Health::full(100.0))).id();
        (app, hero)
    }

    fn hit(app: &mut App, hero: Entity) -> f32 {
        // Lift the mercy window, so only the ward can stop the blow.
        app.world_mut().entity_mut(hero).remove::<Invulnerable>();
        let attack = AttackProfile::flat(10.0, 0.0);
        app.world_mut().write_message(DamageRequest { target: hero, attack, origin: Vec2::X });
        app.update();
        app.world().get::<Health>(hero).unwrap().current()
    }

    #[test]
    fn the_ward_turns_aside_one_blow_and_grants_the_mercy_window() {
        let (mut app, hero) = app(12.0);
        app.world_mut().entity_mut(hero).remove::<Invulnerable>();
        let attack = AttackProfile::flat(10.0, 0.0);
        app.world_mut().write_message(DamageRequest { target: hero, attack, origin: Vec2::X });
        app.update();
        assert_eq!(app.world().get::<Health>(hero).unwrap().current(), 100.0, "warded");
        assert!(app.world().get::<Invulnerable>(hero).is_some(), "a blocked blow still buys a moment");
        assert_eq!(hit(&mut app, hero), 90.0, "the ward is down");
    }

    #[test]
    fn no_ward_without_the_kut() {
        let (mut app, hero) = app(0.0);
        assert_eq!(hit(&mut app, hero), 90.0);
    }
}
