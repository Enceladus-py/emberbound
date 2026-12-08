//! The aim pointer: a small arrowhead around the hero showing where the next
//! sword swing goes, bright when the sword is ready and dim while it
//! recovers. When aim assist picked the direction, the arrowhead glows ember
//! and brackets frame the enemy it locked onto. Shown only while fighting,
//! and never for a companion weapon (the Dragon Whistle), which strikes
//! nothing to aim.

use bevy::prelude::*;
use emberbound_core::{
    Aim, Body, GameState, Health, HeroState, Player, RunPhase, RunSetup, SpriteId, SpriteLibrary, Tuning,
    layer,
};
use emberbound_domain::roster::WeaponPattern;

use crate::theme;

/// How far out the arrowhead sits, as a share of the weapon's reach, never
/// closer than this many world units (it must clear the hero) and never
/// further (a bow's reach is how far its arrows fly, which would put the
/// pointer off a phone's screen).
const POINTER_REACH: f32 = 0.75;
const POINTER_MIN_DISTANCE: f32 = 13.0;
const POINTER_MAX_DISTANCE: f32 = 36.0;
/// Pointer opacity when the sword is ready, and while it recovers.
const READY_ALPHA: f32 = 0.95;
const RECOVERING_ALPHA: f32 = 0.35;
/// Breathing of the lock-on brackets.
const MARK_PULSE_RATE: f32 = 7.0;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::InRun), spawn_pointer.in_set(RunSetup::Spawn))
        .add_systems(Update, follow_aim.run_if(in_state(GameState::InRun)));
}

#[derive(Component)]
struct Pointer;

#[derive(Component)]
struct LockMark;

fn spawn_pointer(mut commands: Commands, library: Res<SpriteLibrary>) {
    let hidden = |id| {
        (
            library.sprite(id),
            Transform::from_xyz(0.0, 0.0, layer::FX),
            Visibility::Hidden,
            DespawnOnExit(GameState::InRun),
        )
    };
    commands.spawn((Pointer, hidden(SpriteId::AimPointer)));
    commands.spawn((LockMark, hidden(SpriteId::AimMark)));
}

/// Whether the hero's weapon strikes anything to aim: a companion weapon
/// (the Dragon Whistle) only spurs the dragon on.
fn aims(tuning: &Tuning, hero: &HeroState) -> bool {
    tuning.roster.resolve(hero.hero, hero.weapon).1.pattern() != WeaponPattern::Companion
}

/// How far from the hero the pointer sits for a weapon of `reach`.
fn pointer_distance(reach: f32) -> f32 {
    (reach * POINTER_REACH).clamp(POINTER_MIN_DISTANCE, POINTER_MAX_DISTANCE)
}

fn follow_aim(
    time: Res<Time>,
    phase: Option<Res<State<RunPhase>>>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    hero: Query<(&Transform, &Aim, &Health), With<Player>>,
    targets: Query<(&Transform, &Body), Without<Player>>,
    mut pointer: Single<
        (&mut Transform, &mut Sprite, &mut Visibility),
        (With<Pointer>, Without<LockMark>, Without<Player>, Without<Body>),
    >,
    mut mark: Single<
        (&mut Transform, &mut Visibility),
        (With<LockMark>, Without<Pointer>, Without<Player>, Without<Body>),
    >,
) {
    let fighting = phase.is_some_and(|phase| *phase.get() == RunPhase::Fighting);
    let aims = aims(&tuning, &hero_state);
    let hero = hero.single().ok().filter(|(.., health)| fighting && aims && !health.is_dead());
    let Some((hero, aim, _)) = hero else {
        pointer.2.set_if_neq(Visibility::Hidden);
        mark.1.set_if_neq(Visibility::Hidden);
        return;
    };

    let (transform, sprite, visibility) = &mut *pointer;
    let distance = pointer_distance(hero_state.stats.attack_reach);
    let origin = hero.translation.truncate();
    transform.translation = (origin + aim.direction * distance).extend(layer::FX);
    transform.rotation = Quat::from_rotation_z(aim.direction.to_angle());
    let tint = if aim.target.is_some() { theme::EMBER } else { Color::WHITE };
    let alpha = if aim.ready { READY_ALPHA } else { RECOVERING_ALPHA };
    sprite.color = tint.with_alpha(alpha);
    visibility.set_if_neq(Visibility::Inherited);

    let (mark_transform, mark_visibility) = &mut *mark;
    match aim.target.and_then(|target| targets.get(target).ok()) {
        Some((target, body)) => {
            let pulse = 1.0 + 0.08 * (time.elapsed_secs() * MARK_PULSE_RATE).sin();
            // The brackets hug the body with a pixel or two to spare.
            let size = (body.radius * 2.0 + 4.0) / 9.0 * pulse;
            mark_transform.translation = target.translation.truncate().extend(layer::FX);
            mark_transform.scale = Vec3::new(size, size, 1.0);
            mark_visibility.set_if_neq(Visibility::Inherited);
        }
        None => {
            mark_visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::profile::HeroId;
    use emberbound_domain::roster::{Roster, WeaponId};

    use super::*;

    #[test]
    fn no_pointer_for_the_dragon_whistle() {
        let tuning = Tuning::default();
        let mut hero = HeroState::new(&tuning, HeroId::Wyrmcaller, WeaponId::DragonWhistle);
        assert!(!aims(&tuning, &hero));
        for weapon in [WeaponId::BoneStaff, WeaponId::ChainFlail] {
            hero.weapon = weapon;
            assert!(aims(&tuning, &hero), "{weapon:?}");
        }
    }

    #[test]
    fn the_pointer_clears_the_hero_and_stays_on_screen_for_every_weapon() {
        let roster = Roster::shipped();
        for (weapon, spec) in &roster.weapons {
            let distance = pointer_distance(spec.reach);
            assert!((POINTER_MIN_DISTANCE..=POINTER_MAX_DISTANCE).contains(&distance), "{weapon:?}");
        }
        // A sword's pointer follows its reach; a bow's is held close.
        let longsword = roster.weapons[&WeaponId::Longsword].reach;
        assert_eq!(pointer_distance(longsword), longsword * POINTER_REACH);
        let spear = roster.weapons[&WeaponId::Spear].reach;
        assert_eq!(pointer_distance(spear), spear * POINTER_REACH);
        assert_eq!(pointer_distance(roster.weapons[&WeaponId::Longbow].reach), POINTER_MAX_DISTANCE);
    }
}
