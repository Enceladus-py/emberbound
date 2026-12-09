//! Passive regeneration of the hero: their own (Kindling), plus what a
//! dragon's bond restores (Mossback's regrowth).

use bevy::prelude::*;
use emberbound_core::{Health, HeroState, Player, Tuning};

pub fn regenerate(
    time: Res<Time>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    mut health: Single<&mut Health, With<Player>>,
) {
    let rate = hero_state.stats.regen_per_second + tuning.companions.spec(hero_state.dragon).regrowth;
    // `heal` never revives, so a fallen hero stays down.
    if rate > 0.0 {
        health.heal(rate * time.delta_secs());
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use emberbound_domain::profile::DragonId;

    use super::*;

    fn app(rate: f32) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<HeroState>()
            .init_resource::<Tuning>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .add_systems(Update, regenerate);
        app.world_mut().resource_mut::<HeroState>().stats.regen_per_second = rate;
        let hero = app.world_mut().spawn((Player, Health::full(100.0))).id();
        // The first update only starts the clock; wound the hero after it.
        app.update();
        (app, hero)
    }

    fn health(app: &App, hero: Entity) -> f32 {
        app.world().get::<Health>(hero).unwrap().current()
    }

    #[test]
    fn health_rises_at_the_regen_rate_up_to_max() {
        let (mut app, hero) = app(5.0);
        app.world_mut().get_mut::<Health>(hero).unwrap().damage(10.0);
        app.update();
        assert!((health(&app, hero) - 90.5).abs() < 1e-4, "{}", health(&app, hero));
        app.update();
        assert!((health(&app, hero) - 91.0).abs() < 1e-4, "{}", health(&app, hero));
        for _ in 0..50 {
            app.update();
        }
        assert_eq!(health(&app, hero), 100.0);
    }

    #[test]
    fn no_regen_without_the_boon() {
        let (mut app, hero) = app(0.0);
        app.world_mut().get_mut::<Health>(hero).unwrap().damage(10.0);
        for _ in 0..10 {
            app.update();
        }
        assert_eq!(health(&app, hero), 90.0);
    }

    #[test]
    fn mossbacks_bond_adds_its_regrowth() {
        let (mut app, hero) = app(1.0);
        app.world_mut().resource_mut::<HeroState>().dragon = DragonId::Mossback;
        let regrowth = app.world().resource::<Tuning>().companions.spec(DragonId::Mossback).regrowth;
        assert!(regrowth > 0.0);
        app.world_mut().get_mut::<Health>(hero).unwrap().damage(10.0);
        app.update();
        let expected = 90.0 + (1.0 + regrowth) * 0.1;
        assert!((health(&app, hero) - expected).abs() < 1e-4, "{}", health(&app, hero));
    }

    #[test]
    fn a_fallen_hero_stays_down() {
        let (mut app, hero) = app(50.0);
        app.world_mut().get_mut::<Health>(hero).unwrap().damage(1_000.0);
        for _ in 0..10 {
            app.update();
        }
        assert!(app.world().get::<Health>(hero).unwrap().is_dead());
        assert_eq!(health(&app, hero), 0.0);
    }
}
