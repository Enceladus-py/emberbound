//! Run variety: Tengri's Wrath. When the hero's special move starts, a
//! falling star is called down where it ends: a moment later for a move
//! that carries the hero (when the dash is done), at once for one cast
//! where they stand. The star lands as a meteor (see [`crate::meteor`]).

use bevy::prelude::*;
use emberbound_core::{DashCooldown, HeroState, Player, SpriteLibrary};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::powers::{SKYFALL_DELAY, SKYFALL_KNOCKBACK, SKYFALL_RADIUS};

use crate::meteor::{Fall, call};

/// The special move last seen, and a star waiting to be called.
#[derive(Resource, Default, Debug)]
pub struct Skyfall {
    /// Dash cooldown seen last step; a jump up means a move started.
    last_cooldown: f32,
    /// Seconds until the star is called, while one waits.
    calling_in: Option<f32>,
}

pub fn reset(mut skyfall: ResMut<Skyfall>) {
    *skyfall = Skyfall::default();
}

pub fn watch(
    time: Res<Time>,
    hero_state: Res<HeroState>,
    library: Res<SpriteLibrary>,
    hero: Single<(&Transform, &DashCooldown), With<Player>>,
    mut skyfall: ResMut<Skyfall>,
    mut commands: Commands,
) {
    let (transform, cooldown) = *hero;
    let moved = cooldown.remaining > skyfall.last_cooldown + 0.05;
    skyfall.last_cooldown = cooldown.remaining;
    let damage = hero_state.stats.skyfall_damage;
    if damage <= 0.0 {
        skyfall.calling_in = None;
        return;
    }
    if moved {
        let carried = hero_state.hero.signature().carries_the_hero();
        skyfall.calling_in = Some(if carried { SKYFALL_DELAY } else { 0.0 });
    }
    let Some(left) = skyfall.calling_in.as_mut() else { return };
    *left -= time.delta_secs();
    if *left > 0.0 {
        return;
    }
    skyfall.calling_in = None;
    let at = transform.translation.truncate();
    let attack = AttackProfile::flat(damage, SKYFALL_KNOCKBACK);
    call(&mut commands, &library, at, attack, SKYFALL_RADIUS, Fall::Meteor);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::{CorePlugin, Tuning};
    use emberbound_domain::profile::HeroId;
    use emberbound_domain::roster::WeaponId;

    use super::*;
    use crate::meteor::GroundBlow;

    const FRAME: Duration = Duration::from_millis(50);

    fn app(hero: HeroId, weapon: WeaponId, damage: f32) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<Skyfall>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
            .add_systems(Update, watch);
        let tuning = app.world().resource::<Tuning>().clone();
        let mut hero_state = HeroState::new(&tuning, hero, weapon);
        hero_state.stats.skyfall_damage = damage;
        *app.world_mut().resource_mut::<HeroState>() = hero_state;
        let cooldown = DashCooldown { remaining: 0.0, total: 1.0, hold: 0.0 };
        let hero = app.world_mut().spawn((Player, Transform::default(), cooldown)).id();
        // The first update only starts the clock.
        app.update();
        (app, hero)
    }

    /// Starts the special move, then moves the hero by `step` each update
    /// for `frames` updates; returns where stars were called.
    fn dash(app: &mut App, hero: Entity, step: Vec2, frames: usize) -> Vec<Vec2> {
        app.world_mut().get_mut::<DashCooldown>(hero).unwrap().remaining = 1.0;
        for _ in 0..frames {
            app.world_mut().get_mut::<Transform>(hero).unwrap().translation += step.extend(0.0);
            app.update();
        }
        let world = app.world_mut();
        world
            .query_filtered::<&Transform, With<GroundBlow>>()
            .iter(world)
            .map(|t| t.translation.truncate())
            .collect()
    }

    #[test]
    fn a_star_falls_where_a_dash_ends() {
        let (mut app, hero) = app(HeroId::Warrior, WeaponId::Longsword, 25.0);
        let stars = dash(&mut app, hero, Vec2::X * 10.0, 8);
        assert_eq!(stars.len(), 1);
        // Called once the dash is done (after SKYFALL_DELAY, four or five
        // frames), not where it began.
        assert!((40.0..=50.0).contains(&stars[0].x), "{stars:?}");
        assert_eq!(stars[0].y, 0.0);
    }

    #[test]
    fn a_move_cast_in_place_calls_the_star_at_once() {
        let (mut app, hero) = app(HeroId::Emberseer, WeaponId::EmberStaff, 25.0);
        let stars = dash(&mut app, hero, Vec2::ZERO, 1);
        assert_eq!(stars, vec![Vec2::ZERO]);
    }

    #[test]
    fn no_star_without_the_kut() {
        let (mut app, hero) = app(HeroId::Warrior, WeaponId::Longsword, 0.0);
        assert!(dash(&mut app, hero, Vec2::X, 10).is_empty());
    }
}
