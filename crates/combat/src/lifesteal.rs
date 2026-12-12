//! Run variety: Erlik's Thirst (and the Blood Pact) heal the hero for a
//! share of what their own blows deal.

use bevy::prelude::*;
use emberbound_core::{Health, HeroState, Player};
use emberbound_domain::powers;

use crate::blows::BlowLanded;

pub fn drink(
    mut landed: MessageReader<BlowLanded>,
    hero_state: Res<HeroState>,
    mut hero: Single<&mut Health, With<Player>>,
) {
    let dealt: f32 = landed.read().map(|blow| blow.amount).sum();
    let owed = powers::lifesteal(&hero_state.stats, dealt);
    // `heal` never revives, so a fallen hero stays down.
    if owed > 0.0 {
        hero.heal(owed);
    }
}

#[cfg(test)]
mod tests {
    use emberbound_core::ActorKind;
    use emberbound_domain::bestiary::MonsterKind;

    use super::*;

    fn app(share: f32) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<BlowLanded>()
            .init_resource::<HeroState>()
            .add_systems(Update, drink);
        app.world_mut().resource_mut::<HeroState>().stats.lifesteal = share;
        let mut health = Health::full(100.0);
        health.damage(50.0);
        let hero = app.world_mut().spawn((Player, health)).id();
        (app, hero)
    }

    fn land(app: &mut App, amount: f32) {
        let target = app.world_mut().spawn_empty().id();
        let victim = ActorKind::Monster(MonsterKind::Slime);
        let blow = BlowLanded { target, victim, amount, critical: false, position: Vec2::ZERO, fatal: false };
        app.world_mut().write_message(blow);
    }

    fn health(app: &App, hero: Entity) -> f32 {
        app.world().get::<Health>(hero).unwrap().current()
    }

    #[test]
    fn the_hero_drinks_a_share_of_every_blow() {
        let (mut app, hero) = app(0.1);
        land(&mut app, 20.0);
        land(&mut app, 30.0);
        app.update();
        assert!((health(&app, hero) - 55.0).abs() < 1e-4);
    }

    #[test]
    fn no_thirst_without_the_kut() {
        let (mut app, hero) = app(0.0);
        land(&mut app, 40.0);
        app.update();
        assert_eq!(health(&app, hero), 50.0);
    }
}
