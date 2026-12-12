//! Run variety: Second Wind. Every level the hero gains heals them.

use bevy::prelude::*;
use emberbound_core::{Health, HeroState, Player};
use emberbound_domain::powers;

/// The level the hero stood at last step (none before the run's first).
#[derive(Resource, Default, Debug)]
pub struct Breath {
    seen: Option<u32>,
}

pub fn reset(mut breath: ResMut<Breath>) {
    *breath = Breath::default();
}

pub fn breathe(
    hero_state: Res<HeroState>,
    mut breath: ResMut<Breath>,
    mut hero: Single<&mut Health, With<Player>>,
) {
    let level = hero_state.progress.level();
    let gained = breath.seen.map_or(0, |seen| level.saturating_sub(seen));
    breath.seen = Some(level);
    let heal = powers::level_heal(&hero_state.stats, gained);
    // `heal` never revives, so a fallen hero stays down.
    if heal > 0.0 {
        hero.heal(heal);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(per_level: f32) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<HeroState>()
            .init_resource::<Breath>()
            .add_systems(Update, breathe);
        app.world_mut().resource_mut::<HeroState>().stats.level_heal = per_level;
        let mut health = Health::full(100.0);
        health.damage(90.0);
        let hero = app.world_mut().spawn((Player, health)).id();
        app.update();
        (app, hero)
    }

    fn level_up(app: &mut App, levels: u32) {
        let mut hero_state = app.world_mut().resource_mut::<HeroState>();
        for _ in 0..levels {
            let needed = hero_state.progress.xp_to_next() - hero_state.progress.xp();
            hero_state.progress.add_xp(needed);
        }
    }

    fn health(app: &App, hero: Entity) -> f32 {
        app.world().get::<Health>(hero).unwrap().current()
    }

    #[test]
    fn each_level_gained_heals() {
        let (mut app, hero) = app(20.0);
        assert_eq!(health(&app, hero), 10.0, "no heal for the level the run starts at");
        level_up(&mut app, 2);
        app.update();
        assert_eq!(health(&app, hero), 50.0);
        app.update();
        assert_eq!(health(&app, hero), 50.0, "once per level");
    }

    #[test]
    fn no_breath_without_the_kut() {
        let (mut app, hero) = app(0.0);
        level_up(&mut app, 1);
        app.update();
        assert_eq!(health(&app, hero), 10.0);
    }
}
