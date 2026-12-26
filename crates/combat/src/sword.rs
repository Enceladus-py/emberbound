//! The hero's weapon, swung (or shot) along the hero's [`Aim`] (see
//! [`crate::aim`]), or along facing where there is no aim. An arc weapon
//! (the Longsword, the Greatsword) sweeps around that direction, a thrust
//! (the Spear) strikes everything on a line along it, a projectile weapon
//! (the Longbow, the Ember Staff) looses a shot along it, a cone (the Flame
//! Tome) breathes fire a short way ahead (the Shield and Mace bashes the
//! same way, throwing back what it meets), and a ground weapon (the Meteor
//! Rod) calls an impact down where the hero aims (the Warhammer slams one
//! down just ahead; see [`crate::meteor`]). The Halberd is an arc that
//! sweeps the whole way round. The Chain Flail's ball circles the hero on
//! its own ([`crate::flail`]): here its blows are only counted.
//! Each weapon's reach and width, and the numbers of each pattern (the
//! roster's `patterns`), come from the roster (`assets/data/heroes.ron`).

use bevy::prelude::*;
use emberbound_core::{
    Aim, Body, DamageRequest, Facing, GameCue, GameState, Health, HeroState, Lunge, Player, PlayerIntent,
    Primed, ShotFlight, SpawnProjectile, SpriteId, SpriteLibrary, Team, Tuning, Velocity, layer,
};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::combo::ComboChain;
use emberbound_domain::math;
use emberbound_domain::roster::{Patterns, WeaponId, WeaponPattern, WeaponSpec};

use crate::meteor;

const SLASH_FPS: f32 = 20.0;
const SLAM_FPS: f32 = 16.0;
/// A blade's sweep and a thrust's streak (six frames each): a fifth of a
/// second.
const BLADE_FPS: f32 = 30.0;
/// A combo finisher's flash (five frames).
const FLASH_FPS: f32 = 25.0;
/// The widest a finisher's flash is drawn, in world units: a blade's is as
/// wide as its reach, a bow's or a rod's no wider than this.
const FLASH_MOST: f32 = 22.0;

/// The hero's shot from a projectile weapon: it flies `reach` along
/// `direction` at the weapon's speed, as wide as its spread, through as many
/// extra enemies as it pierces. A bolt with a burst radius bursts where it
/// strikes, as much wider as `reach` is longer than the weapon's own; a glaive flies `reach` out and as far back; an ember staff's
/// orb seeks the nearest enemy as it flies. How far from the hero it leaves
/// and how it seeks are the roster's `patterns.shot`.
pub(crate) fn shot(
    origin: Vec2,
    direction: Vec2,
    attack: AttackProfile,
    (weapon_id, weapon): (WeaponId, &WeaponSpec),
    reach: f32,
    patterns: &Patterns,
) -> SpawnProjectile {
    let (flight, legs) = if weapon_id.returns() {
        (ShotFlight::Return, 2.0)
    } else if weapon_id.homes() {
        (ShotFlight::Homing { seek: patterns.shot.homing_seek, turn: patterns.shot.homing_turn }, 1.0)
    } else if weapon.burst > 0.0 {
        // Long Reach widens the burst as much as it lengthens the flight.
        (ShotFlight::Burst { radius: weapon.burst * weapon.area_scale(reach) }, 1.0)
    } else {
        (ShotFlight::Straight, 1.0)
    };
    let sprite = match weapon_id {
        WeaponId::Crossbow => SpriteId::Bolt,
        WeaponId::Glaive => SpriteId::Glaive,
        WeaponId::EmberStaff => SpriteId::FireOrb,
        WeaponId::ThrowingKnives => SpriteId::Knife,
        _ => SpriteId::Arrow,
    };
    SpawnProjectile {
        team: Team::Hero,
        sprite,
        position: origin + direction * patterns.shot.offset,
        velocity: direction * weapon.speed,
        attack,
        radius: weapon.spread,
        // Paced to the view, a shot up or down the screen crosses more ground
        // a second; its reach stays the same on the ground.
        lifetime: legs * reach / (weapon.speed * emberbound_core::ViewAngle::get().stretch(direction)),
        pierce: weapon.pierce,
        flight,
        chill: None,
        curse: None,
    }
}

/// Seconds until the next swing is allowed. Kept as a plain countdown because
/// boons shorten `attack_cooldown` in the middle of a run. Also counts swings
/// for boons that act on every n-th one, and the combo's chain of blows
/// (every few in a row, a finisher; see [`emberbound_domain::combo`]).
#[derive(Resource, Default)]
pub struct SwingCooldown {
    remaining: f32,
    swings: u32,
    chain: ComboChain,
    /// Whether the last blow was a finisher.
    finisher: bool,
}

impl SwingCooldown {
    /// Whether the next swing may happen now.
    pub fn is_ready(&self) -> bool {
        self.remaining <= 0.0
    }

    /// Whether the blow under way is a combo finisher: until the next one,
    /// for what strikes on between them (a flail's ball).
    pub fn finishing(&self) -> bool {
        self.finisher
    }

    /// A blow struck a moment ago, a finisher or not.
    #[cfg(test)]
    pub(crate) fn struck(finisher: bool) -> Self {
        Self { finisher, ..default() }
    }

    /// Blows struck in the combo's chain so far.
    #[cfg(test)]
    fn combo_blows(&self) -> u32 {
        self.chain.blows()
    }
}

pub fn reset(mut cooldown: ResMut<SwingCooldown>) {
    *cooldown = SwingCooldown::default();
}

/// Whether a body of `radius` whose centre sits at `offset` from the hero
/// overlaps the arc of `half_angle` degrees either side of the unit vector
/// `facing`. The arc is widened by the angle the body subtends, so a big
/// monster whose centre lies just outside the arc is still hit when its
/// flank is inside it. Anything within `point_blank` of the hero (plus its
/// radius) is hit regardless of angle.
fn in_arc(offset: Vec2, facing: Vec2, reach: f32, half_angle: f32, radius: f32, point_blank: f32) -> bool {
    let distance = offset.length();
    if distance > reach + radius {
        return false;
    }
    if distance < point_blank + radius {
        return true;
    }
    let angle = math::acos((offset.dot(facing) / distance).clamp(-1.0, 1.0));
    let subtended = math::asin((radius / distance).min(1.0));
    angle <= half_angle.to_radians() + subtended
}

/// Whether a body of `radius` whose centre sits at `offset` from the hero
/// overlaps the thrust along the unit vector `facing`: a line `reach` long
/// and `half_width` either side, starting at the hero.
fn in_line(offset: Vec2, facing: Vec2, reach: f32, half_width: f32, radius: f32) -> bool {
    let along = offset.dot(facing);
    let across = facing.perp_dot(offset).abs();
    (-radius..=reach + radius).contains(&along) && across <= half_width + radius
}

/// Whether a body of `radius` whose centre sits at `offset` from the hero
/// overlaps the cone of `half_angle` degrees either side of the unit vector
/// `facing`, `reach` long. Unlike an arc, nothing behind the hero is
/// caught, however close, unless the hero stands inside its body.
fn in_cone(offset: Vec2, facing: Vec2, reach: f32, half_angle: f32, radius: f32) -> bool {
    let distance = offset.length();
    if distance > reach + radius {
        return false;
    }
    if distance <= radius {
        return true;
    }
    let angle = math::acos((offset.dot(facing) / distance).clamp(-1.0, 1.0));
    let subtended = math::asin((radius / distance).min(1.0));
    angle <= half_angle.to_radians() + subtended
}

/// What a cone weapon's blow looks like: the Bastion's shield bash sends
/// out a shockwave, the Flame Tome (and any other) breathes fire.
fn cone_sprite(weapon: WeaponId) -> SpriteId {
    match weapon {
        WeaponId::ShieldMace => SpriteId::ShieldBash,
        _ => SpriteId::FlameCone,
    }
}

/// Whether an arc weapon's blow is drawn as a spin all around the hero
/// rather than a crescent ahead: an arc that sweeps the whole way round
/// (the Bastion's Halberd, spread 180).
fn spins(weapon: &WeaponSpec) -> bool {
    weapon.spread >= 180.0
}

/// Where a ground blow lands: on the enemy aim assist locked onto when it
/// stands within `reach`, else `reach` along `facing`.
fn landing(origin: Vec2, facing: Vec2, reach: f32, locked: Option<Vec2>) -> Vec2 {
    locked.filter(|at| at.distance(origin) <= reach).unwrap_or(origin + facing * reach)
}

/// Where to call a meteor down on a foe at `at` moving at `velocity`, to
/// land `seconds` from now: ahead of them, though never by more than the
/// impact's `radius`, so it still catches one who stops.
fn lead(at: Vec2, velocity: Vec2, seconds: f32, radius: f32) -> Vec2 {
    at + (velocity * seconds).clamp_length_max(radius)
}

/// How far a dash-cut along the unit vector `direction` carries a hero of
/// `hero_radius`, with horde bodies at `bodies` (offset from the hero,
/// radius): the reach when the hero lands clear there (`landing_margin`
/// clear of every body, so that they do not finish the cut standing in the
/// horde and take its touch the moment the lunge's cover ends), else the furthest
/// clear landing short of it, in front of what stands in the way (an elder
/// dragon: she stops before it, out of its touch, and the cut's line still
/// reaches it). Never past the reach, so the lunge's cover lasts it all.
/// With nowhere clear on the line, the hero holds their ground. The bodies
/// are where they stand as the blow falls: one this cut kills still counts,
/// and a dragon's charge can still run into her.
fn clear_landing(
    direction: Vec2,
    reach: f32,
    hero_radius: f32,
    bodies: &[(Vec2, f32)],
    landing_margin: f32,
) -> f32 {
    let clear = |t: f32| {
        let at = direction * t;
        bodies.iter().all(|(centre, radius)| at.distance(*centre) >= radius + hero_radius + landing_margin)
    };
    // Whole world units back from the reach.
    (0..=reach.floor() as i32).map(|d| reach - d as f32).find(|t| clear(*t)).unwrap_or(0.0)
}

/// Whether a body of `radius` whose centre sits at `offset` from the hero is
/// caught by a slam of `slam_radius` all around the hero.
fn in_slam(offset: Vec2, slam_radius: f32, radius: f32) -> bool {
    offset.length() <= slam_radius + radius
}

pub fn swing(
    time: Res<Time>,
    intent: Res<PlayerIntent>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    mut cooldown: ResMut<SwingCooldown>,
    fury: Res<crate::rush::Fury>,
    mut primed: ResMut<Primed>,
    hero: Single<(&Transform, &Facing, &Health, Option<&Aim>, Option<&Body>), With<Player>>,
    targets: Query<(Entity, &Transform, &Team, &Body), With<Health>>,
    velocities: Query<&Velocity>,
    mut commands: Commands,
    mut damage: MessageWriter<DamageRequest>,
    mut projectiles: MessageWriter<SpawnProjectile>,
    mut lunges: MessageWriter<Lunge>,
    mut cues: MessageWriter<GameCue>,
) {
    cooldown.remaining = (cooldown.remaining - time.delta_secs()).max(0.0);
    let (hero_transform, facing, health, aim, hero_body) = *hero;
    let combo = tuning.roster.patterns.combo;
    if !intent.attack || health.is_dead() || cooldown.remaining > 0.0 {
        // A weapon left ready with no blow lets the combo's chain go cold.
        if cooldown.remaining <= 0.0 {
            cooldown.chain.rest(time.delta_secs(), &combo);
        }
        return;
    }
    let (hero_id, weapon_id) = tuning.roster.resolve(hero_state.hero, hero_state.weapon);
    // A companion weapon (the Dragon Whistle) strikes nothing itself: the
    // dragon fights harder instead (see `crate::companion`).
    let pattern = weapon_id.pattern();
    if pattern == WeaponPattern::Companion {
        return;
    }
    let stats = &hero_state.stats;
    // Asena's Fury hurries the swing (never past the floor), and Last Light
    // (a synergy) quickens the blows in Last Stand: the quicker one wins.
    cooldown.remaining =
        fury.cooldown(stats, &tuning.boons.limits).min(stats.attack_cooldown_at(health.fraction()));
    cooldown.swings += 1;
    cues.write(GameCue::SwordSwing);
    // Every few blows in a row, a finisher: harder, further, and brighter.
    let finisher = cooldown.chain.blow(&combo);
    cooldown.finisher = finisher;
    if finisher {
        cues.write(GameCue::ComboFinisher);
    }
    // After a Shadowstep, the next blow that strikes is a sure critical hit.
    let attack = primed.apply(stats.sword_attack(health.fraction()));
    let attack = if finisher { combo.finish(attack) } else { attack };

    let origin = hero_transform.translation.truncate();
    let facing = aim.as_ref().map_or(facing.0, |aim| aim.direction).normalize_or(Vec2::X);
    // A finisher reaches further: a blade's arc, a thrust, a cone, a slam,
    // a shot's flight and a ground blow's landing and impact.
    let reach = stats.attack_reach * if finisher { combo.reach } else { 1.0 };
    let (_, weapon) = tuning.roster.specs(hero_id, weapon_id);
    let patterns = &tuning.roster.patterns;
    let shoots = pattern == WeaponPattern::Projectile;
    let lands_away = pattern == WeaponPattern::Ground;
    let orbits = pattern == WeaponPattern::Orbit;
    if stats.wave_every > 0 && cooldown.swings.is_multiple_of(stats.wave_every) {
        // A sword's crescent leaves from halfway along its reach, a bow's,
        // a rod's or a flail's from the hero (their reach is how far their
        // blows go, or how far the ball circles).
        let start = if shoots || lands_away || orbits { patterns.shot.offset } else { reach * 0.5 };
        let wave = &patterns.crescent_wave;
        projectiles.write(SpawnProjectile {
            team: Team::Hero,
            sprite: SpriteId::SlashWave,
            position: origin + facing * start,
            velocity: facing * wave.speed,
            attack: AttackProfile { damage: attack.damage * wave.damage, ..attack },
            radius: wave.radius,
            lifetime: wave.lifetime,
            pierce: wave.pierce,
            flight: ShotFlight::Straight,
            chill: None,
            curse: None,
        });
        // Like any shot, the crescent carries a Shadowstep's sure crit away.
        primed.spend();
    }

    if orbits {
        // A flail's ball strikes on its own as it circles (see
        // `crate::flail`), as hard as this blow; here it only counts towards
        // the boons and the combo.
        return;
    }
    if finisher {
        // The finisher's flash, a white star where the blow goes: as wide
        // as a blade's reach, halfway along it.
        let width = reach.min(FLASH_MOST);
        let scale = width / library.size(SpriteId::ComboBurst).x;
        let at = if spins(weapon) { origin } else { origin + facing * width * 0.5 };
        commands.spawn((
            library.one_shot(SpriteId::ComboBurst, FLASH_FPS),
            Transform::from_translation(at.extend(layer::FX)).with_scale(Vec3::new(scale, scale, 1.0)),
            DespawnOnExit(GameState::InRun),
        ));
    }
    if shoots {
        // One shot, or a fan of them (the Throwing Knives). A Shadowstep's
        // sure crit rides every shot of the blow, as it does every target
        // of a swing.
        for (x, y) in weapon.headings((facing.x, facing.y)) {
            projectiles.write(shot(origin, Vec2::new(x, y), attack, (weapon_id, weapon), reach, patterns));
        }
        primed.spend();
        return;
    }
    if lands_away {
        // On the enemy aim assist locked onto; else (a deliberate aim) on
        // the nearest enemy within reach along the aim, so a rod aimed at a
        // monster close by does not overshoot it.
        let cone = tuning.progression.aim_assist.cone_degrees.to_radians();
        let locked = aim
            .and_then(|aim| aim.target)
            .and_then(|target| targets.get(target).ok())
            .map(|(foe, transform, ..)| (foe, transform.translation.truncate()))
            .or_else(|| {
                targets
                    .iter()
                    .filter(|(_, _, team, _)| **team == Team::Horde)
                    .map(|(foe, transform, ..)| (foe, transform.translation.truncate()))
                    .filter(|(_, at)| {
                        let offset = *at - origin;
                        offset.length() <= reach && facing.angle_to(offset).abs() <= cone
                    })
                    .min_by(|(_, a), (_, b)| {
                        a.distance_squared(origin).total_cmp(&b.distance_squared(origin))
                    })
            });
        // Long Reach widens the impact as much as it lengthens the reach.
        let radius = weapon.spread * weapon.area_scale(reach);
        let fall = meteor::Fall::of(weapon_id);
        let seconds = fall.seconds(&patterns.ground);
        // A meteor falls slowly enough for a foe who never stands still (an
        // imp) to be gone from under every one: it is called down where
        // they are heading.
        let at = match locked {
            Some((foe, at)) if fall == meteor::Fall::Meteor && at.distance(origin) <= reach => {
                let pace = |velocity: &Velocity| emberbound_core::ViewAngle::get().pace(velocity.0);
                let ahead = lead(at, velocities.get(foe).map_or(Vec2::ZERO, pace), seconds, radius);
                // Never past the reach, and never off to where the hero aims.
                origin + (ahead - origin).clamp_length_max(reach)
            }
            _ => landing(origin, facing, reach, locked.map(|(_, at)| at)),
        };
        meteor::call(&mut commands, &library, at, attack, radius, fall, seconds);
        primed.spend();
        return;
    }
    // A dash-cut (the Katana) strikes the line ahead, as it lies when the
    // blow falls (like a thrust), and carries the hero along it: `world`
    // moves them, stopping at terrain.
    let dash_cut = pattern == WeaponPattern::DashCut;
    if dash_cut {
        let bodies: Vec<(Vec2, f32)> = targets
            .iter()
            .filter(|(_, _, team, _)| **team == Team::Horde)
            .map(|(_, transform, _, body)| (transform.translation.truncate() - origin, body.radius))
            .collect();
        let hero_radius = hero_body.map_or(tuning.roster.movement.body_radius, |body| body.radius);
        // Kuts can stretch the reach past what a lunge covers in its time
        // (`world`'s `take_lunge`): she lands clear of where it stops.
        let movement = &tuning.roster.movement;
        let speed = (hero_state.stats.speed(health.fraction()) * movement.dash_speed_factor).max(1.0);
        let step = time.delta_secs().max(f32::EPSILON);
        let carry =
            speed * emberbound_core::ViewAngle::get().stretch(facing) * step * movement.lunge_max_steps(step);
        let margin = patterns.dash_cut.landing_margin;
        let distance = clear_landing(facing, reach.min(carry), hero_radius, &bodies, margin);
        // Backing away, she cuts where she stands: the blade never carries
        // her into what she is leaving (#468).
        let backing_away = intent.movement.dot(facing) < 0.0;
        if distance > 0.0 && !backing_away {
            lunges.write(Lunge { direction: facing, distance });
        }
    }
    let thrust = pattern == WeaponPattern::Thrust || dash_cut;
    let cone = pattern == WeaponPattern::Cone;
    let spread = weapon.spread;

    let rotation = Quat::from_rotation_z(facing.to_angle());
    if cone {
        // The flames (or a shield bash's shockwave) start at the hero and
        // their tip lands at the reach.
        let sprite = cone_sprite(weapon_id);
        let scale = reach / library.size(sprite).x;
        commands.spawn((
            library.one_shot(sprite, SLASH_FPS),
            Transform::from_translation((origin + facing * reach * 0.5).extend(layer::FX))
                .with_rotation(rotation)
                .with_scale(Vec3::new(scale, scale, 1.0)),
            DespawnOnExit(GameState::InRun),
        ));
    } else if thrust {
        // The streak starts at the hero and its tip lands at the reach.
        let scale = reach / library.size(SpriteId::ThrustStreak).x;
        commands.spawn((
            library.one_shot(SpriteId::ThrustStreak, BLADE_FPS),
            Transform::from_translation((origin + facing * reach * 0.5).extend(layer::FX))
                .with_rotation(rotation)
                .with_scale(Vec3::new(scale, scale, 1.0)),
            DespawnOnExit(GameState::InRun),
        ));
    } else if spins(weapon) {
        // The halberd's spin sweeps all the way around the hero, its outer
        // edge at the reach.
        let scale = 2.0 * reach / library.size(SpriteId::HalberdSpin).x;
        commands.spawn((
            library.one_shot(SpriteId::HalberdSpin, SLASH_FPS),
            Transform::from_translation(origin.extend(layer::FX))
                .with_rotation(rotation)
                .with_scale(Vec3::new(scale, scale, 1.0)),
            DespawnOnExit(GameState::InRun),
        ));
    } else {
        // The crescent sits near the middle of its frame: drawn the arc's
        // `span` reaches wide and its `offset` reaches out, its outer edge
        // lands at the reach. A finisher's is wider and white-hot.
        let sprite = if finisher { SpriteId::ComboArc } else { SpriteId::SlashArc };
        let scale = reach * patterns.arc.span / library.size(sprite).x;
        commands.spawn((
            library.one_shot(sprite, BLADE_FPS),
            Transform::from_translation((origin + facing * reach * patterns.arc.offset).extend(layer::FX))
                .with_rotation(rotation)
                .with_scale(Vec3::new(scale, scale, 1.0)),
            DespawnOnExit(GameState::InRun),
        ));
    }

    // Every few swings a slam also strikes all around the hero, harder.
    let slams = weapon.slam_every > 0 && cooldown.swings.is_multiple_of(weapon.slam_every);
    let slam_radius = reach * patterns.slam.reach;
    if slams {
        let scale = 2.0 * slam_radius / library.size(SpriteId::GroundSlam).x;
        commands.spawn((
            library.one_shot(SpriteId::GroundSlam, SLAM_FPS),
            Transform::from_translation(origin.extend(layer::FX)).with_scale(Vec3::new(scale, scale, 1.0)),
            DespawnOnExit(GameState::InRun),
        ));
    }
    let slam_attack = AttackProfile {
        damage: attack.damage * patterns.slam.damage,
        knockback: attack.knockback * patterns.slam.knockback,
        ..attack
    };

    let mut struck_any = false;
    for (target, transform, team, body) in &targets {
        if *team != Team::Horde {
            continue;
        }
        let offset = transform.translation.truncate() - origin;
        if slams && in_slam(offset, slam_radius, body.radius) {
            damage.write(DamageRequest { target, attack: slam_attack, origin });
            struck_any = true;
            continue;
        }
        let struck = if thrust {
            in_line(offset, facing, reach, spread, body.radius)
        } else if cone {
            in_cone(offset, facing, reach, spread, body.radius)
        } else {
            in_arc(offset, facing, reach, spread, body.radius, patterns.arc.point_blank)
        };
        if struck {
            damage.write(DamageRequest { target, attack, origin });
            struck_any = true;
        }
    }
    if struck_any {
        primed.spend();
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::roster::Roster;

    use super::*;

    const REACH: f32 = 26.0;
    /// The Longsword's half arc, in degrees.
    const ARC: f32 = 75.0;
    const SMALL: f32 = 5.0;
    /// The Ashen Tyrant's size.
    const DRAGON: f32 = 22.0;
    /// The shipped patterns' numbers (`patterns` in `assets/data/heroes.ron`;
    /// `the_shipped_patterns_are_the_old_numbers` holds them to these).
    const POINT_BLANK: f32 = 10.0;
    const LANDING_MARGIN: f32 = 5.0;
    const SHOT_OFFSET: f32 = 6.0;
    const HOMING_SEEK: f32 = 80.0;
    const HOMING_TURN: f32 = 4.0;

    #[test]
    fn the_shipped_patterns_are_the_old_numbers() {
        let patterns = Roster::shipped().patterns;
        assert_eq!(patterns, Patterns::default());
        assert_eq!(patterns.arc.point_blank, POINT_BLANK);
        assert_eq!(patterns.dash_cut.landing_margin, LANDING_MARGIN);
        assert_eq!(patterns.shot.offset, SHOT_OFFSET);
        assert_eq!((patterns.shot.homing_seek, patterns.shot.homing_turn), (HOMING_SEEK, HOMING_TURN));
    }

    fn at(degrees: f32, distance: f32) -> Vec2 {
        Vec2::from_angle(degrees.to_radians()) * distance
    }

    #[test]
    fn a_centre_inside_the_arc_is_hit() {
        assert!(in_arc(at(0.0, 20.0), Vec2::X, REACH, ARC, SMALL, POINT_BLANK));
        assert!(in_arc(at(70.0, 20.0), Vec2::X, REACH, ARC, SMALL, POINT_BLANK));
        assert!(in_arc(at(-70.0, 20.0), Vec2::X, REACH, ARC, SMALL, POINT_BLANK));
    }

    #[test]
    fn a_big_body_overlapping_the_arc_edge_is_hit() {
        // Centre 100 degrees off the facing, but the flank reaches into the arc.
        assert!(in_arc(at(100.0, 35.0), Vec2::X, REACH, ARC, DRAGON, POINT_BLANK));
        assert!(in_arc(at(-100.0, 35.0), Vec2::X, REACH, ARC, DRAGON, POINT_BLANK));
    }

    #[test]
    fn a_small_body_just_outside_the_arc_edge_is_missed() {
        assert!(!in_arc(at(110.0, 20.0), Vec2::X, REACH, ARC, SMALL, POINT_BLANK));
    }

    #[test]
    fn a_target_behind_the_hero_is_missed() {
        assert!(!in_arc(at(180.0, 20.0), Vec2::X, REACH, ARC, SMALL, POINT_BLANK));
        // A dragon behind the hero whose body stays clear of the arc.
        assert!(!in_arc(at(180.0, 40.0), Vec2::X, REACH, ARC, DRAGON, POINT_BLANK));
    }

    #[test]
    fn anything_at_point_blank_is_hit() {
        assert!(in_arc(at(180.0, POINT_BLANK - 1.0), Vec2::X, REACH, ARC, SMALL, POINT_BLANK));
        // A big body pressed against the hero's back.
        assert!(in_arc(at(180.0, POINT_BLANK + DRAGON - 1.0), Vec2::X, REACH, ARC, DRAGON, POINT_BLANK));
    }

    #[test]
    fn a_target_out_of_reach_is_missed() {
        assert!(!in_arc(at(0.0, REACH + SMALL + 1.0), Vec2::X, REACH, ARC, SMALL, POINT_BLANK));
        assert!(in_arc(at(0.0, REACH + SMALL - 1.0), Vec2::X, REACH, ARC, SMALL, POINT_BLANK));
    }

    #[test]
    fn a_thrust_hits_a_narrow_line_ahead() {
        let (reach, half_width) = (46.0, 6.0);
        assert!(in_line(at(0.0, 40.0), Vec2::X, reach, half_width, SMALL));
        assert!(in_line(Vec2::new(30.0, 10.0), Vec2::X, reach, half_width, SMALL));
        // Too far to the side, behind, or past the tip.
        assert!(!in_line(Vec2::new(30.0, 12.0), Vec2::X, reach, half_width, SMALL));
        assert!(!in_line(at(180.0, 20.0), Vec2::X, reach, half_width, SMALL));
        assert!(!in_line(at(0.0, reach + SMALL + 1.0), Vec2::X, reach, half_width, SMALL));
        // A dragon's flank across the line is hit.
        assert!(in_line(Vec2::new(30.0, 25.0), Vec2::X, reach, half_width, DRAGON));
        // The line follows the facing.
        assert!(in_line(at(90.0, 40.0), Vec2::Y, reach, half_width, SMALL));
        assert!(!in_line(at(0.0, 40.0), Vec2::Y, reach, half_width, SMALL));
    }

    #[test]
    fn a_cone_hits_a_narrow_wedge_ahead_and_nothing_behind() {
        let (reach, half) = (30.0, 30.0);
        assert!(in_cone(at(0.0, 25.0), Vec2::X, reach, half, SMALL));
        assert!(in_cone(at(28.0, 20.0), Vec2::X, reach, half, SMALL));
        assert!(!in_cone(at(60.0, 20.0), Vec2::X, reach, half, SMALL));
        assert!(!in_cone(at(0.0, reach + SMALL + 1.0), Vec2::X, reach, half, SMALL));
        // Close behind the hero: an arc would hit it, a cone does not.
        assert!(!in_cone(at(180.0, POINT_BLANK - 1.0), Vec2::X, reach, half, SMALL));
        assert!(in_arc(at(180.0, POINT_BLANK - 1.0), Vec2::X, reach, half, SMALL, POINT_BLANK));
        // Pressed against the hero, it is caught.
        assert!(in_cone(at(180.0, SMALL - 1.0), Vec2::X, reach, half, SMALL));
    }

    #[test]
    fn a_ground_blow_lands_on_a_locked_enemy_in_reach_or_at_the_reach() {
        let origin = Vec2::new(10.0, 0.0);
        assert_eq!(landing(origin, Vec2::Y, 70.0, None), Vec2::new(10.0, 70.0));
        assert_eq!(landing(origin, Vec2::Y, 70.0, Some(Vec2::new(40.0, 30.0))), Vec2::new(40.0, 30.0));
        assert_eq!(landing(origin, Vec2::Y, 70.0, Some(Vec2::new(10.0, 90.0))), Vec2::new(10.0, 70.0));
    }

    #[test]
    fn a_slam_hits_all_around() {
        assert!(in_slam(at(180.0, 30.0), 33.8, SMALL));
        assert!(in_slam(at(90.0, 38.0), 33.8, SMALL));
        assert!(!in_slam(at(0.0, 40.0), 33.8, SMALL));
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<SwingCooldown>()
            .init_resource::<crate::rush::Fury>()
            .init_resource::<Primed>()
            .add_systems(Update, (crate::shadowstep::prime, swing).chain());
        app.world_mut().resource_mut::<HeroState>().stats.attack_reach = REACH;
        app.world_mut().resource_mut::<PlayerIntent>().attack = true;
        app.world_mut().spawn((Player, Transform::default(), Facing(Vec2::X), Health::full(100.0)));
        app
    }

    fn spawn_target(app: &mut App, team: Team, offset: Vec2, radius: f32) -> Entity {
        let body = Body { radius, walks: true };
        let transform = Transform::from_translation(offset.extend(0.0));
        app.world_mut().spawn((team, body, transform, Health::full(50.0))).id()
    }

    fn struck(app: &mut App) -> Vec<Entity> {
        let requests = app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect::<Vec<_>>();
        requests.into_iter().map(|request| request.target).collect()
    }

    #[test]
    fn a_swing_hits_only_the_horde() {
        let mut app = app();
        let monster = spawn_target(&mut app, Team::Horde, at(0.0, 20.0), SMALL);
        spawn_target(&mut app, Team::Hero, at(10.0, 20.0), SMALL);
        app.update();

        assert_eq!(struck(&mut app), vec![monster]);
    }

    /// Run variety: a swing during Asena's Fury leaves a hurried cooldown,
    /// held to the floor however many kills and stacks hurry it.
    #[test]
    fn a_rush_hurries_the_swing_down_to_the_floor_only() {
        let mut app = app();
        let floor = app.world().resource::<Tuning>().boons.limits.attack_cooldown_floor;
        {
            let mut hero = app.world_mut().resource_mut::<HeroState>();
            hero.stats.attack_cooldown = floor * 1.2;
            hero.stats.rush_haste = 0.24;
        }
        let mut rush = emberbound_domain::powers::Rush::default();
        let stats = app.world().resource::<HeroState>().stats;
        let powers = app.world().resource::<Tuning>().boons.powers;
        rush.rouse(&stats, powers.rush_kills, &powers);
        app.insert_resource(crate::rush::Fury::of(rush));
        app.update();
        assert_eq!(app.world().resource::<SwingCooldown>().remaining, floor);
    }

    #[test]
    fn a_swing_hits_a_dragon_whose_flank_overlaps_the_arc() {
        let mut app = app();
        let dragon = spawn_target(&mut app, Team::Horde, at(100.0, 35.0), DRAGON);
        spawn_target(&mut app, Team::Horde, at(180.0, 20.0), SMALL);
        spawn_target(&mut app, Team::Horde, at(0.0, REACH + SMALL + 1.0), SMALL);
        app.update();

        assert_eq!(struck(&mut app), vec![dragon]);
    }

    fn wield(app: &mut App, weapon: WeaponId) {
        let mut hero = app.world_mut().resource_mut::<HeroState>();
        hero.hero = weapon.hero();
        hero.weapon = weapon;
        hero.stats.attack_reach = Roster::shipped().weapons[&weapon].reach;
    }

    #[test]
    fn a_spear_thrust_pierces_a_line_and_misses_the_flanks() {
        let mut app = app();
        wield(&mut app, WeaponId::Spear);
        let near = spawn_target(&mut app, Team::Horde, at(0.0, 15.0), SMALL);
        let far = spawn_target(&mut app, Team::Horde, at(0.0, 40.0), SMALL);
        // Inside a sword's arc, but off the spear's line.
        spawn_target(&mut app, Team::Horde, at(60.0, 20.0), SMALL);
        app.update();

        assert_eq!(struck(&mut app), vec![near, far]);
    }

    #[test]
    fn twin_daggers_stab_a_short_line_and_crit_surely_on_the_first_hit_after_a_shadowstep() {
        let mut app = app();
        let tuning = app.world().resource::<Tuning>().clone();
        let duelist =
            HeroState::new(&tuning, emberbound_domain::profile::HeroId::Duelist, WeaponId::TwinDaggers);
        *app.world_mut().resource_mut::<HeroState>() = duelist;
        let daggers = Roster::shipped().weapons[&WeaponId::TwinDaggers];
        // Within a spear's reach, past the daggers' (a combo finisher's too).
        let past = daggers.reach * tuning.roster.patterns.combo.reach + SMALL + 4.0;
        assert!(past < Roster::shipped().weapons[&WeaponId::Spear].reach);
        spawn_target(&mut app, Team::Horde, at(0.0, past), SMALL);
        app.world_mut().write_message(emberbound_core::SignatureUsed {
            signature: emberbound_domain::roster::Signature::Shadowstep,
            origin: Vec2::ZERO,
            aim: Vec2::X,
        });
        let swing_at = |app: &mut App| {
            app.world_mut().resource_mut::<SwingCooldown>().remaining = 0.0;
            app.update();
            app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect::<Vec<_>>()
        };
        assert!(swing_at(&mut app).is_empty(), "a stab that meets nothing");

        let near = spawn_target(&mut app, Team::Horde, at(0.0, 15.0), SMALL);
        let blows = [swing_at(&mut app), swing_at(&mut app)];
        assert!(blows.iter().all(|blows| blows.len() == 1 && blows[0].target == near));
        assert_eq!(blows[0][0].attack.crit_chance, 1.0, "the first hit after a Shadowstep");
        assert_eq!(blows[1][0].attack.crit_chance, daggers.attack.crit_chance, "and only that one");
    }

    #[test]
    fn a_crescent_wave_carries_a_shadowsteps_crit_away() {
        let mut app = app();
        app.world_mut().resource_mut::<HeroState>().stats.wave_every = 1;
        app.world_mut().write_message(emberbound_core::SignatureUsed {
            signature: emberbound_domain::roster::Signature::Shadowstep,
            origin: Vec2::ZERO,
            aim: Vec2::X,
        });
        let mut waves = Vec::new();
        for _ in 0..2 {
            app.world_mut().resource_mut::<SwingCooldown>().remaining = 0.0;
            app.update();
            let shots =
                app.world_mut().resource_mut::<Messages<SpawnProjectile>>().drain().collect::<Vec<_>>();
            waves.push(shots[0].attack.crit_chance);
        }
        let usual = app.world().resource::<HeroState>().stats.attack.crit_chance;
        assert_eq!(waves, vec![1.0, usual], "the swing met nothing, its wave took the crit");
    }

    fn as_duelist(app: &mut App, weapon: WeaponId) {
        let tuning = app.world().resource::<Tuning>().clone();
        let duelist = HeroState::new(&tuning, emberbound_domain::profile::HeroId::Duelist, weapon);
        *app.world_mut().resource_mut::<HeroState>() = duelist;
    }

    #[test]
    fn a_cut_lands_clear_of_the_horde() {
        let reach = 36.0;
        // Nothing in the way: the full reach.
        assert_eq!(clear_landing(Vec2::X, reach, 5.0, &[], LANDING_MARGIN), reach);
        // A small monster right where the cut ends: she stops in front of
        // it, never past the reach.
        let short = clear_landing(Vec2::X, reach, 5.0, &[(Vec2::new(reach, 0.0), 5.0)], LANDING_MARGIN);
        assert!(short <= reach - 15.0 + 1e-3, "{short}");
        // An elder dragon ahead: she stops in front of it, out of its touch.
        let dragon = (Vec2::new(40.0, 0.0), 22.0);
        let short = clear_landing(Vec2::X, reach, 5.0, &[dragon], LANDING_MARGIN);
        assert!(short <= 40.0 - 22.0 - 5.0 - LANDING_MARGIN + 1e-3, "{short}");
        assert!((Vec2::X * short).distance(dragon.0) >= 22.0 + 5.0, "clear of its touch");
        // Right up against it already: she holds her ground.
        assert_eq!(clear_landing(Vec2::X, reach, 5.0, &[(Vec2::new(28.0, 0.0), 22.0)], LANDING_MARGIN), 0.0);
    }

    #[test]
    fn a_katana_cuts_the_line_ahead_and_carries_the_hero_along_it() {
        let mut app = app();
        as_duelist(&mut app, WeaponId::Katana);
        let katana = Roster::shipped().weapons[&WeaponId::Katana];
        let near = spawn_target(&mut app, Team::Horde, at(0.0, 10.0), SMALL);
        let far = spawn_target(&mut app, Team::Horde, at(0.0, katana.reach - 2.0), SMALL);
        // Off the cut's path, and past its end.
        spawn_target(&mut app, Team::Horde, at(60.0, 20.0), SMALL);
        spawn_target(&mut app, Team::Horde, at(0.0, katana.reach + SMALL + LANDING_MARGIN + 12.0), SMALL);
        app.update();

        assert_eq!(struck(&mut app), vec![near, far]);
        // Hemmed in on the line, she holds her ground and cuts.
        assert!(app.world_mut().resource_mut::<Messages<Lunge>>().drain().next().is_none());

        // With the way clear, the cut carries her its whole reach.
        for target in [near, far] {
            app.world_mut().despawn(target);
        }
        app.world_mut().resource_mut::<SwingCooldown>().remaining = 0.0;
        app.update();
        let lunges = app.world_mut().resource_mut::<Messages<Lunge>>().drain().collect::<Vec<_>>();
        assert_eq!(lunges, vec![Lunge { direction: Vec2::X, distance: katana.reach }]);
    }

    /// A cut never carries her into what she is backing away from (#468).
    #[test]
    fn a_katana_cuts_without_a_lunge_while_backing_away() {
        for (movement, lunges) in [(Vec2::NEG_X, 0), (Vec2::new(-0.6, 0.8), 0), (Vec2::Y, 1), (Vec2::X, 1)] {
            let mut app = app();
            as_duelist(&mut app, WeaponId::Katana);
            let near = spawn_target(&mut app, Team::Horde, at(0.0, 18.0), SMALL);
            app.world_mut().resource_mut::<PlayerIntent>().movement = movement;
            app.update();
            assert_eq!(struck(&mut app), vec![near], "she cuts all the same");
            let written = app.world_mut().resource_mut::<Messages<Lunge>>().drain().count();
            assert_eq!(written, lunges, "moving {movement}");
        }
    }

    #[test]
    fn throwing_knives_fan_three_knives_around_the_aim() {
        let mut app = app();
        as_duelist(&mut app, WeaponId::ThrowingKnives);
        let knives = Roster::shipped().weapons[&WeaponId::ThrowingKnives];
        app.update();

        let shots = app.world_mut().resource_mut::<Messages<SpawnProjectile>>().drain().collect::<Vec<_>>();
        assert_eq!(shots.len(), 3);
        assert!(shots.iter().all(|knife| knife.sprite == SpriteId::Knife && knife.team == Team::Hero));
        let headings: Vec<Vec2> = shots.iter().map(|knife| knife.velocity.normalize()).collect();
        assert!(headings[1].distance(Vec2::X) < 1e-5, "the middle knife flies along the aim");
        let apart = headings[0].angle_to(headings[1]).to_degrees().abs();
        assert!((apart - knives.fan).abs() < 1e-3, "{apart}");
        assert!(app.world_mut().resource_mut::<Messages<Lunge>>().drain().next().is_none(), "no lunge");
    }

    #[test]
    fn every_third_greatsword_swing_slams_all_around_and_hits_harder() {
        let mut app = app();
        wield(&mut app, WeaponId::Greatsword);
        let ahead = spawn_target(&mut app, Team::Horde, at(0.0, 20.0), SMALL);
        let behind = spawn_target(&mut app, Team::Horde, at(180.0, 20.0), SMALL);
        let mut blows = Vec::new();
        for _ in 0..3 {
            app.world_mut().resource_mut::<SwingCooldown>().remaining = 0.0;
            app.update();
            blows.push(app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect::<Vec<_>>());
        }
        let targets = |swing: &Vec<DamageRequest>| swing.iter().map(|blow| blow.target).collect::<Vec<_>>();
        assert_eq!(targets(&blows[0]), vec![ahead]);
        assert_eq!(targets(&blows[1]), vec![ahead]);
        assert_eq!(targets(&blows[2]), vec![ahead, behind]);
        let swing = blows[0][0].attack;
        let slam = blows[2][0].attack;
        assert!(slam.damage > swing.damage && slam.knockback > swing.knockback);
    }

    #[test]
    fn a_longbow_looses_a_piercing_arrow_along_the_aim_and_strikes_nothing_itself() {
        let mut app = app();
        let tuning = app.world().resource::<Tuning>().clone();
        let ranger = HeroState::new(&tuning, emberbound_domain::profile::HeroId::Ranger, WeaponId::Longbow);
        *app.world_mut().resource_mut::<HeroState>() = ranger;
        // Right next to the hero: a sword would hit it, an arrow has to reach it.
        spawn_target(&mut app, Team::Horde, at(0.0, 5.0), SMALL);
        app.update();

        assert!(struck(&mut app).is_empty());
        let shots = app.world_mut().resource_mut::<Messages<SpawnProjectile>>().drain().collect::<Vec<_>>();
        let longbow = Roster::shipped().weapons[&WeaponId::Longbow];
        assert_eq!(shots.len(), 1);
        let arrow = shots[0];
        assert_eq!((arrow.team, arrow.sprite, arrow.pierce), (Team::Hero, SpriteId::Arrow, 1));
        assert_eq!(arrow.velocity, Vec2::X * longbow.speed);
        // Paced to the view (#396), it covers its reach on the ground.
        let stretch = emberbound_core::ViewAngle::get().stretch(Vec2::X);
        assert!(
            (arrow.lifetime * longbow.speed * stretch - longbow.reach).abs() < 1e-3,
            "it flies as far as the bow reaches"
        );
        assert_eq!(arrow.attack.damage, longbow.attack.damage);
    }

    #[test]
    fn a_crossbow_bolt_bursts_and_a_glaive_flies_out_and_back() {
        let roster = Roster::shipped();
        let attack = AttackProfile::flat(1.0, 0.0);
        let fly = |weapon: WeaponId| {
            let spec = roster.weapons[&weapon];
            let shot = shot(Vec2::ZERO, Vec2::X, attack, (weapon, &spec), spec.reach, &Patterns::default());
            // Paced to the view (#396): its reach is on the ground.
            let stretch = emberbound_core::ViewAngle::get().stretch(Vec2::X);
            (shot.sprite, shot.flight, shot.lifetime * spec.speed * stretch / spec.reach, shot.pierce)
        };
        let close = |a: f32, b: f32| (a - b).abs() < 1e-4;

        let (sprite, flight, legs, _) = fly(WeaponId::Longbow);
        assert_eq!((sprite, flight), (SpriteId::Arrow, ShotFlight::Straight));
        assert!(close(legs, 1.0));

        let (sprite, flight, legs, pierce) = fly(WeaponId::Crossbow);
        let burst = roster.weapons[&WeaponId::Crossbow].burst;
        assert_eq!((sprite, flight, pierce), (SpriteId::Bolt, ShotFlight::Burst { radius: burst }, 0));
        assert!(close(legs, 1.0));

        let (sprite, flight, legs, _) = fly(WeaponId::Glaive);
        assert_eq!((sprite, flight), (SpriteId::Glaive, ShotFlight::Return));
        assert!(close(legs, 2.0), "its reach out, and as far back");

        let (sprite, flight, legs, pierce) = fly(WeaponId::EmberStaff);
        let homing = ShotFlight::Homing { seek: HOMING_SEEK, turn: HOMING_TURN };
        assert_eq!((sprite, flight, pierce), (SpriteId::FireOrb, homing, 0));
        assert!(close(legs, 1.0));
    }

    #[test]
    fn a_crescent_wave_from_a_bow_leaves_from_the_hero() {
        let mut app = app();
        let tuning = app.world().resource::<Tuning>().clone();
        let mut ranger =
            HeroState::new(&tuning, emberbound_domain::profile::HeroId::Ranger, WeaponId::Longbow);
        ranger.stats.wave_every = 1;
        *app.world_mut().resource_mut::<HeroState>() = ranger;
        app.update();

        let shots = app.world_mut().resource_mut::<Messages<SpawnProjectile>>().drain().collect::<Vec<_>>();
        let sprites = shots.iter().map(|shot| shot.sprite).collect::<Vec<_>>();
        assert_eq!(sprites, vec![SpriteId::SlashWave, SpriteId::Arrow]);
        assert_eq!(shots[0].position, Vec2::X * SHOT_OFFSET, "not half the bow's reach out");
    }

    #[test]
    fn a_flame_tome_burns_a_cone_ahead() {
        let mut app = app();
        wield(&mut app, WeaponId::FlameTome);
        let ahead = spawn_target(&mut app, Team::Horde, at(10.0, 20.0), SMALL);
        // Inside a sword's arc, but outside the cone.
        spawn_target(&mut app, Team::Horde, at(70.0, 20.0), SMALL);
        spawn_target(&mut app, Team::Horde, at(180.0, 8.0), SMALL);
        app.update();

        assert_eq!(struck(&mut app), vec![ahead]);
    }

    #[test]
    fn a_shield_bash_strikes_a_short_wide_cone_ahead_and_never_behind() {
        let mut app = app();
        let tuning = app.world().resource::<Tuning>().clone();
        *app.world_mut().resource_mut::<HeroState>() =
            HeroState::new(&tuning, emberbound_domain::profile::HeroId::Bastion, WeaponId::ShieldMace);
        let shield = Roster::shipped().weapons[&WeaponId::ShieldMace];
        let ahead = spawn_target(&mut app, Team::Horde, at(0.0, 15.0), SMALL);
        let flank = spawn_target(&mut app, Team::Horde, at(50.0, 15.0), SMALL);
        // Close, but behind the shield; and ahead, past its reach.
        spawn_target(&mut app, Team::Horde, at(180.0, 12.0), SMALL);
        spawn_target(&mut app, Team::Horde, at(0.0, shield.reach + SMALL + 2.0), SMALL);
        app.update();

        let blows = app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect::<Vec<_>>();
        assert_eq!(blows.iter().map(|blow| blow.target).collect::<Vec<_>>(), vec![ahead, flank]);
        assert!(
            blows.iter().all(|blow| blow.attack.knockback == shield.attack.knockback),
            "thrown back hard"
        );
        assert_eq!(cone_sprite(WeaponId::ShieldMace), SpriteId::ShieldBash, "a shockwave, not flames");
        assert_eq!(cone_sprite(WeaponId::FlameTome), SpriteId::FlameCone);
    }

    #[test]
    fn a_meteor_rod_strikes_nothing_at_once_and_calls_a_meteor_down_ahead() {
        let mut app = app();
        wield(&mut app, WeaponId::MeteorRod);
        // Behind the hero, out of the aim: the blow lands at full reach ahead.
        spawn_target(&mut app, Team::Horde, at(180.0, 10.0), SMALL);
        app.update();

        assert!(struck(&mut app).is_empty(), "the blow lands later");
        let world = app.world_mut();
        let marks: Vec<Vec2> = world
            .query_filtered::<&Transform, With<meteor::GroundBlow>>()
            .iter(world)
            .map(|transform| transform.translation.truncate())
            .collect();
        let reach = Roster::shipped().weapons[&WeaponId::MeteorRod].reach;
        assert_eq!(marks, vec![Vec2::X * reach]);
    }

    #[test]
    fn a_meteor_lands_on_the_nearest_foe_along_the_aim() {
        let mut app = app();
        wield(&mut app, WeaponId::MeteorRod);
        spawn_target(&mut app, Team::Horde, at(0.0, 40.0), SMALL);
        spawn_target(&mut app, Team::Horde, at(10.0, 25.0), SMALL);
        app.update();

        let world = app.world_mut();
        let marks: Vec<Vec2> = world
            .query_filtered::<&Transform, With<meteor::GroundBlow>>()
            .iter(world)
            .map(|transform| transform.translation.truncate())
            .collect();
        assert_eq!(marks.len(), 1);
        assert!(marks[0].distance(at(10.0, 25.0)) < 1e-3, "{marks:?}");
    }

    #[test]
    fn a_meteor_leads_a_moving_foe_by_no_more_than_its_impact() {
        assert_eq!(lead(Vec2::X * 40.0, Vec2::Y * 30.0, 0.5, 24.0), Vec2::new(40.0, 15.0));
        assert_eq!(lead(Vec2::X * 40.0, Vec2::Y * 300.0, 0.5, 24.0), Vec2::new(40.0, 24.0));
        assert_eq!(lead(Vec2::X * 40.0, Vec2::ZERO, 0.5, 24.0), Vec2::X * 40.0);

        let roster = Roster::shipped();
        let seconds = roster.patterns.ground.meteor_seconds;
        let rod = roster.weapons[&WeaponId::MeteorRod];
        let mark = |foe_at: Vec2, velocity: Vec2| {
            let mut app = app();
            wield(&mut app, WeaponId::MeteorRod);
            let foe = spawn_target(&mut app, Team::Horde, foe_at, SMALL);
            app.world_mut().entity_mut(foe).insert(Velocity(velocity));
            app.update();
            let world = app.world_mut();
            let mut marks = world.query_filtered::<&Transform, With<meteor::GroundBlow>>();
            marks.single(world).unwrap().translation.truncate()
        };
        let step = emberbound_core::ViewAngle::get().pace(Vec2::Y * 15.0) * seconds;
        let landed = mark(at(0.0, 40.0), Vec2::Y * 15.0);
        assert!(landed.distance(at(0.0, 40.0) + step) < 1e-3, "{landed}");
        // Off the aim and backing out of reach: the meteor keeps to the foe,
        // as far as the rod reaches, and not to the aim's line.
        let foe = at(30.0, rod.reach - 5.0);
        let landed = mark(foe, foe.normalize() * 60.0);
        assert!(landed.distance(foe.normalize() * rod.reach) < 1e-3, "{landed}");
    }

    /// Long Reach (+20% reach) widens a meteor's impact and a crossbow
    /// bolt's burst by as much; without it they keep the roster's radius.
    #[test]
    fn long_reach_widens_a_meteors_impact_and_a_bolts_burst() {
        let roster = Roster::shipped();
        let impact = |longer: f32| {
            let mut app = app();
            wield(&mut app, WeaponId::MeteorRod);
            app.world_mut().resource_mut::<HeroState>().stats.attack_reach *= longer;
            app.update();
            let world = app.world_mut();
            let radii: Vec<f32> =
                world.query::<&meteor::GroundBlow>().iter(world).map(|blow| blow.radius).collect();
            radii
        };
        let rod = roster.weapons[&WeaponId::MeteorRod];
        assert_eq!(impact(1.0), vec![rod.spread]);
        let wide = impact(1.2);
        assert_eq!(wide.len(), 1);
        assert!((wide[0] - rod.spread * 1.2).abs() < 1e-4, "{wide:?}");

        let attack = AttackProfile::flat(1.0, 0.0);
        let crossbow = roster.weapons[&WeaponId::Crossbow];
        let burst = |reach: f32| match shot(
            Vec2::ZERO,
            Vec2::X,
            attack,
            (WeaponId::Crossbow, &crossbow),
            reach,
            &Patterns::default(),
        )
        .flight
        {
            ShotFlight::Burst { radius } => radius,
            other => panic!("{other:?}"),
        };
        assert_eq!(burst(crossbow.reach), crossbow.burst);
        assert!((burst(crossbow.reach * 1.2) - crossbow.burst * 1.2).abs() < 1e-4);
    }

    #[test]
    fn a_chain_flails_blow_strikes_nothing_itself_but_counts_and_looses_crescents() {
        let mut app = app();
        wield(&mut app, WeaponId::ChainFlail);
        app.world_mut().resource_mut::<HeroState>().stats.wave_every = 1;
        spawn_target(&mut app, Team::Horde, at(0.0, 0.5), SMALL);
        app.update();

        assert!(struck(&mut app).is_empty(), "the ball strikes, not the blow");
        let shots = app.world_mut().resource_mut::<Messages<SpawnProjectile>>().drain().collect::<Vec<_>>();
        assert_eq!(shots.len(), 1, "a Crescent Wave");
        assert_eq!(shots[0].sprite, SpriteId::SlashWave);
        assert!(
            app.world_mut().resource_mut::<Messages<GameCue>>().drain().any(|cue| cue == GameCue::SwordSwing)
        );
        assert_eq!(app.world().resource::<SwingCooldown>().swings, 1);
    }

    #[test]
    fn a_dragon_whistle_strikes_nothing_not_even_a_crescent() {
        let mut app = app();
        wield(&mut app, WeaponId::DragonWhistle);
        app.world_mut().resource_mut::<HeroState>().stats.wave_every = 1;
        spawn_target(&mut app, Team::Horde, at(0.0, 0.5), SMALL);
        app.update();

        assert!(struck(&mut app).is_empty());
        assert!(app.world_mut().resource_mut::<Messages<SpawnProjectile>>().drain().next().is_none());
        assert!(app.world_mut().resource_mut::<Messages<GameCue>>().drain().next().is_none(), "no swing");
        assert_eq!(app.world().resource::<SwingCooldown>().swings, 0);
    }

    #[test]
    fn a_warhammer_slams_down_just_ahead_without_a_mark() {
        let mut app = app();
        wield(&mut app, WeaponId::Warhammer);
        // Behind the hero, out of the aim: the blow lands at full reach ahead.
        spawn_target(&mut app, Team::Horde, at(180.0, 10.0), SMALL);
        app.update();

        assert!(struck(&mut app).is_empty(), "the hammer comes down a moment later");
        let world = app.world_mut();
        let slams: Vec<(Vec2, bool)> = world
            .query_filtered::<(&Transform, Has<Sprite>), With<meteor::GroundBlow>>()
            .iter(world)
            .map(|(transform, marked)| (transform.translation.truncate(), marked))
            .collect();
        let hammer = Roster::shipped().weapons[&WeaponId::Warhammer];
        assert_eq!(slams, vec![(Vec2::X * hammer.reach, false)], "no meteor mark");
        assert!(hammer.spread > hammer.reach, "the shockwave reaches back around the hero");
    }

    #[test]
    fn a_halberd_spin_strikes_all_around_within_its_reach() {
        let mut app = app();
        let tuning = app.world().resource::<Tuning>().clone();
        *app.world_mut().resource_mut::<HeroState>() =
            HeroState::new(&tuning, emberbound_domain::profile::HeroId::Bastion, WeaponId::Halberd);
        let halberd = Roster::shipped().weapons[&WeaponId::Halberd];
        let around: Vec<Entity> = [0.0, 90.0, 180.0, 270.0]
            .into_iter()
            .map(|degrees| spawn_target(&mut app, Team::Horde, at(degrees, halberd.reach - 2.0), SMALL))
            .collect();
        spawn_target(&mut app, Team::Horde, at(135.0, halberd.reach + SMALL + 2.0), SMALL);
        app.update();

        let mut hit = struck(&mut app);
        hit.sort();
        let mut expected = around;
        expected.sort();
        assert_eq!(hit, expected, "every side, but not past the reach");
        let roster = Roster::shipped();
        assert!(spins(&roster.weapons[&WeaponId::Halberd]));
        assert!(!spins(&roster.weapons[&WeaponId::Longsword]));
        // Any arc that sweeps the whole way round spins, whatever the weapon.
        let full_circle = WeaponSpec { spread: 180.0, ..roster.weapons[&WeaponId::Greatsword] };
        assert!(spins(&full_circle));
    }

    #[test]
    fn a_swing_follows_the_aim() {
        let mut app = app();
        let hero = app.world_mut().query_filtered::<Entity, With<Player>>().single(app.world()).unwrap();
        // Facing right, aiming left.
        app.world_mut().entity_mut(hero).insert(Aim { direction: Vec2::NEG_X, ..Aim::default() });
        let behind = spawn_target(&mut app, Team::Horde, at(180.0, 20.0), SMALL);
        spawn_target(&mut app, Team::Horde, at(0.0, 20.0), SMALL);
        app.update();

        assert_eq!(struck(&mut app), vec![behind]);
    }

    /// The swings of a held attack, one per update: what each struck, with
    /// what blow, and whether it was a finisher.
    fn chain_of_swings(app: &mut App, swings: usize) -> Vec<(Vec<DamageRequest>, bool)> {
        (0..swings)
            .map(|_| {
                app.world_mut().resource_mut::<SwingCooldown>().remaining = 0.0;
                app.update();
                let blows = app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect();
                let finished = app
                    .world_mut()
                    .resource_mut::<Messages<GameCue>>()
                    .drain()
                    .any(|cue| cue == GameCue::ComboFinisher);
                (blows, finished)
            })
            .collect()
    }

    /// #349: every third blow in a row is a finisher, harder and further,
    /// drawn as the white-hot crescent with its flash.
    #[test]
    fn every_third_blow_in_a_row_is_a_harder_longer_finisher() {
        let mut app = app();
        let combo = app.world().resource::<Tuning>().roster.patterns.combo;
        assert_eq!(combo.every, 3);
        let near = spawn_target(&mut app, Team::Horde, at(0.0, 15.0), SMALL);
        // Past the arc's reach, within a finisher's.
        let far = spawn_target(&mut app, Team::Horde, at(0.0, REACH * 1.1 + SMALL), SMALL);
        assert!(REACH * combo.reach > REACH * 1.1);

        let swings = chain_of_swings(&mut app, 6);
        let finishers: Vec<bool> = swings.iter().map(|(_, finished)| *finished).collect();
        assert_eq!(finishers, [false, false, true, false, false, true]);
        let targets = |blows: &Vec<DamageRequest>| blows.iter().map(|blow| blow.target).collect::<Vec<_>>();
        assert_eq!(targets(&swings[0].0), vec![near]);
        assert_eq!(targets(&swings[2].0), vec![near, far], "the finisher reaches further");
        let (plain, finisher) = (swings[0].0[0].attack, swings[2].0[0].attack);
        assert_eq!(finisher.damage, plain.damage * combo.damage);
        assert_eq!(finisher.knockback, plain.knockback * combo.knockback);

        let world = app.world_mut();
        let [combo_arc, burst, slash] = {
            let library = world.resource::<SpriteLibrary>();
            [SpriteId::ComboArc, SpriteId::ComboBurst, SpriteId::SlashArc].map(|id| library.image(id).id())
        };
        let mut drawn = world.query::<&Sprite>();
        let images: Vec<_> = drawn.iter(world).map(|sprite| sprite.image.id()).collect();
        let count = |id| images.iter().filter(|image| **image == id).count();
        assert_eq!(count(combo_arc), 2, "one white-hot crescent a finisher");
        assert_eq!(count(burst), 2);
        assert_eq!(count(slash), 4);
    }

    /// #349: a pause in attacking, with the weapon ready, starts the chain
    /// again.
    #[test]
    fn a_pause_in_attacking_breaks_the_combo() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;

        let mut app = app();
        let combo = app.world().resource::<Tuning>().roster.patterns.combo;
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            combo.break_seconds * 0.4,
        )));
        // The first update starts the clock: no time has passed in it.
        app.update();
        assert_eq!(app.world().resource::<SwingCooldown>().combo_blows(), 1);
        chain_of_swings(&mut app, 1);
        assert_eq!(app.world().resource::<SwingCooldown>().combo_blows(), 2);
        // Ready, but the attack let go for longer than the break.
        app.world_mut().resource_mut::<PlayerIntent>().attack = false;
        // Ready again within the cooldown, then idle past the break.
        for _ in 0..8 {
            app.update();
        }
        assert_eq!(app.world().resource::<SwingCooldown>().combo_blows(), 0, "the chain went cold");
        app.world_mut().resource_mut::<PlayerIntent>().attack = true;
        let swings = chain_of_swings(&mut app, 3);
        assert_eq!(swings.iter().map(|(_, finished)| *finished).collect::<Vec<_>>(), [false, false, true]);
    }
}
