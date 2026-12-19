//! Run variety: Tengri's Wrath. When the hero's special move starts, a
//! falling star is called down where it ends: a moment later for a move
//! that carries the hero (when the dash is done), at once for one cast
//! where they stand. The star lands as a meteor: [`crate::meteor::land`]
//! hangs the called stars, so this system needs no `Commands` of its own.

use bevy::prelude::*;
use emberbound_core::{DashCooldown, HeroState, Player, Tuning};
use emberbound_domain::combat::AttackProfile;

/// The special move last seen, and a star waiting to be called.
#[derive(Resource, Default, Debug)]
pub struct Skyfall {
    /// Dash cooldown seen last step; a jump up means a move started.
    last_cooldown: f32,
    /// Seconds until the star is called, while one waits.
    calling_in: Option<f32>,
}

/// Stars called this step, where they fall and how hard, for
/// `meteor::land` to hang.
#[derive(Resource, Default, Debug)]
pub struct Stars(pub(crate) Vec<(Vec2, AttackProfile)>);

pub fn reset(mut skyfall: ResMut<Skyfall>, mut stars: ResMut<Stars>) {
    *skyfall = Skyfall::default();
    *stars = Stars::default();
}

pub fn watch(
    time: Res<Time>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    hero: Single<(&Transform, &DashCooldown), With<Player>>,
    mut skyfall: ResMut<Skyfall>,
    mut stars: ResMut<Stars>,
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
        skyfall.calling_in = Some(if carried { tuning.boons.powers.skyfall_delay } else { 0.0 });
    }
    let Some(left) = skyfall.calling_in.as_mut() else { return };
    *left -= time.delta_secs();
    if *left > 0.0 {
        return;
    }
    skyfall.calling_in = None;
    let at = transform.translation.truncate();
    stars.0.push((at, AttackProfile::flat(damage, tuning.boons.powers.skyfall_knockback)));
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::Tuning;
    use emberbound_domain::profile::HeroId;
    use emberbound_domain::roster::WeaponId;

    use super::*;

    const FRAME: Duration = Duration::from_millis(50);

    fn app(hero: HeroId, weapon: WeaponId, damage: f32) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Tuning>()
            .init_resource::<Skyfall>()
            .init_resource::<Stars>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
            .add_systems(Update, watch);
        let tuning = app.world().resource::<Tuning>().clone();
        let mut hero_state = HeroState::new(&tuning, hero, weapon);
        hero_state.stats.skyfall_damage = damage;
        app.insert_resource(hero_state);
        let cooldown = DashCooldown { remaining: 0.0, total: 1.0, hold: 0.0 };
        let hero = app.world_mut().spawn((Player, Transform::default(), cooldown)).id();
        // The first update only starts the clock.
        app.update();
        (app, hero)
    }

    /// Starts the special move, then moves the hero by `step` each update
    /// for `frames` updates; returns where stars were called.
    fn dash(app: &mut App, hero: Entity, step: Vec2, frames: usize) -> Vec<(Vec2, AttackProfile)> {
        app.world_mut().get_mut::<DashCooldown>(hero).unwrap().remaining = 1.0;
        for _ in 0..frames {
            app.world_mut().get_mut::<Transform>(hero).unwrap().translation += step.extend(0.0);
            app.update();
        }
        app.world().resource::<Stars>().0.clone()
    }

    #[test]
    fn a_star_falls_where_a_dash_ends() {
        let (mut app, hero) = app(HeroId::Warrior, WeaponId::Longsword, 25.0);
        let stars = dash(&mut app, hero, Vec2::X * 10.0, 8);
        assert_eq!(stars.len(), 1);
        let (at, attack) = stars[0];
        // Called once the dash is done (after `skyfall_delay`, four or five
        // frames), not where it began.
        assert!((40.0..=50.0).contains(&at.x), "{stars:?}");
        assert_eq!(at.y, 0.0);
        let knockback = app.world().resource::<Tuning>().boons.powers.skyfall_knockback;
        assert_eq!((attack.damage, attack.knockback), (25.0, knockback));
        assert!(!attack.hero_blow);
    }

    #[test]
    fn a_move_cast_in_place_calls_the_star_at_once() {
        let (mut app, hero) = app(HeroId::Emberseer, WeaponId::EmberStaff, 25.0);
        let stars = dash(&mut app, hero, Vec2::ZERO, 1);
        assert_eq!(stars.len(), 1);
        assert_eq!(stars[0].0, Vec2::ZERO);
    }

    #[test]
    fn no_star_without_the_kut() {
        let (mut app, hero) = app(HeroId::Warrior, WeaponId::Longsword, 0.0);
        assert!(dash(&mut app, hero, Vec2::X, 10).is_empty());
    }
}
