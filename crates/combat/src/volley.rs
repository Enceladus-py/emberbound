//! The Ranger's Volley Roll: as `world` rolls the hero backward, a fan of
//! arrows flies the other way, where the hero aimed. Each arrow is a shot of
//! the hero's bow (see [`crate::sword::shot`]), a little weaker.

use bevy::prelude::*;
use emberbound_core::{Health, HeroState, Player, SignatureUsed, SpawnProjectile, Tuning};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::roster::{Signature, VolleyRoll, WeaponPattern};

use crate::sword::shot;

/// The unit headings of the fan around `aim`: `arrows` of them, spread
/// evenly up to `half_fan` degrees either side of it, from one edge to the
/// other (a lone arrow flies along the aim).
fn fan(aim: Vec2, volley: VolleyRoll) -> impl Iterator<Item = Vec2> {
    let aim = aim.normalize_or(Vec2::X);
    let VolleyRoll { arrows, half_fan, .. } = volley;
    (0..arrows).map(move |i| {
        let t = if arrows > 1 { i as f32 / (arrows - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
        Vec2::from_angle((t * half_fan).to_radians()).rotate(aim)
    })
}

pub fn loose(
    mut used: MessageReader<SignatureUsed>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    hero: Single<&Health, With<Player>>,
    mut projectiles: MessageWriter<SpawnProjectile>,
) {
    for used in used.read() {
        if used.signature != Signature::VolleyRoll || hero.is_dead() {
            continue;
        }
        let (_, weapon_id) = tuning.roster.resolve(hero_state.hero, hero_state.weapon);
        if weapon_id.pattern() != WeaponPattern::Projectile {
            continue;
        }
        let (_, weapon) = tuning.roster.specs(hero_state.hero, weapon_id);
        let weapon = (weapon_id, weapon);
        let stats = &hero_state.stats;
        let attack = stats.sword_attack(hero.fraction());
        // Each arrow deals a share of a shot's damage.
        let volley = tuning.roster.volley_roll();
        let attack = AttackProfile { damage: attack.damage * volley.damage, ..attack };
        for direction in fan(used.aim, volley) {
            projectiles.write(shot(
                used.origin,
                direction,
                attack,
                weapon,
                stats.attack_reach,
                &tuning.roster.patterns,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::profile::HeroId;
    use emberbound_domain::roster::{Roster, WeaponId};

    use super::*;

    fn app(hero: HeroId, weapon: WeaponId) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_systems(Update, loose);
        let tuning = app.world().resource::<Tuning>().clone();
        *app.world_mut().resource_mut::<HeroState>() = HeroState::new(&tuning, hero, weapon);
        app.world_mut().spawn((Player, Health::full(100.0)));
        app
    }

    fn roll(app: &mut App, signature: Signature, aim: Vec2) -> Vec<SpawnProjectile> {
        app.world_mut().write_message(SignatureUsed { signature, origin: Vec2::new(10.0, 0.0), aim });
        app.update();
        app.world_mut().resource_mut::<Messages<SpawnProjectile>>().drain().collect()
    }

    #[test]
    fn a_volley_roll_looses_a_fan_of_weaker_arrows_where_the_hero_aimed() {
        let mut app = app(HeroId::Ranger, WeaponId::Longbow);
        let arrows = roll(&mut app, Signature::VolleyRoll, Vec2::Y);
        let longbow = Roster::shipped().weapons[&WeaponId::Longbow];
        let volley = Roster::shipped().volley_roll();

        assert_eq!(arrows.len(), volley.arrows as usize);
        let headings: Vec<Vec2> = arrows.iter().map(|arrow| arrow.velocity.normalize()).collect();
        assert!(headings[2].distance(Vec2::Y) < 1e-5, "the middle arrow flies along the aim");
        assert!(headings.iter().all(|heading| heading.angle_to(Vec2::Y).abs() <= 30f32.to_radians() + 1e-5));
        assert!(headings[0].distance(headings[4]) > 0.5, "the fan spreads");
        for arrow in &arrows {
            assert_eq!(arrow.attack.damage, longbow.attack.damage * volley.damage);
            assert_eq!(arrow.pierce, longbow.pierce);
            assert!(arrow.position.distance(Vec2::new(10.0, 0.0)) < 10.0, "from where the roll began");
        }
    }

    #[test]
    fn other_signatures_loose_nothing() {
        let mut app = app(HeroId::Warrior, WeaponId::Longsword);
        assert!(roll(&mut app, Signature::Dash, Vec2::X).is_empty());
        // A Volley Roll with a weapon that shoots nothing looses nothing either.
        assert!(roll(&mut app, Signature::VolleyRoll, Vec2::X).is_empty());
    }

    #[test]
    fn the_fan_follows_the_data() {
        let lone = VolleyRoll { arrows: 1, ..VolleyRoll::default() };
        assert_eq!(fan(Vec2::Y, lone).collect::<Vec<_>>(), vec![Vec2::Y], "a lone arrow flies along the aim");
        let wide = VolleyRoll { arrows: 3, half_fan: 90.0, ..VolleyRoll::default() };
        let headings: Vec<Vec2> = fan(Vec2::Y, wide).collect();
        assert_eq!(headings.len(), 3);
        assert!(headings[0].distance(Vec2::X) < 1e-5 && headings[2].distance(Vec2::NEG_X) < 1e-5);
    }
}
