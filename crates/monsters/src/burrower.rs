//! Burrower bosses: the AI of the `Burrower` boss pattern (Kumsar's Sahrak,
//! the Sand serpent, #193). It is the sand wurm's way of hunting
//! (`ai::burrow`), grown into a boss fight.
//!
//! A burrower arrives under the sand: a great mound that goes straight for
//! the hero, under cacti, rocks and water alike, out of reach of every blow
//! ([`Invulnerable`]) and with its bite put away (no [`ContactDamage`]).
//! Once beneath the hero (or after `max_under` seconds, wherever it is) it
//! stops and the mound trembles; then it bursts up and leaps on in an arc
//! the way it was going, biting whatever it lands on, and at the top of
//! the arc spits a fan of sand at the hero. It lies above the sand a while
//! after, open to blows, crawling at the hero and spitting sand now and
//! then, before it dives again. A hero who keeps moving through the tremble
//! is gone when it bursts up; the time it lies above the sand is the time
//! to strike. Below its enrage threshold it tunnels, trembles and spits
//! faster and stays up for less.
//!
//! Every number that matters for balance comes from the domain's
//! [`BossSpec`] and its [`BurrowerPattern`]; this module only adds
//! presentation.

use emberbound_domain::math;
use std::f32::consts::PI;

use bevy::prelude::*;
use emberbound_core::{
    Announce, ContactDamage, Dragon, FxKind, FxRequest, GameCue, Health, Invulnerable, Language, ScreenShake,
    ShotFlight, SpawnProjectile, SpriteAnim, SpriteId, SpriteLibrary, Team, Tuning, Velocity,
};
use emberbound_domain::bestiary::{BossSpec, BurrowerPattern, BurrowerRules, DragonPhase};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::lexicon::{Key, fill, text};

use crate::AiStep;
use crate::hero::{HeroPos, hero_alive};
use crate::posture::{REARING_FRAME, STRIKING_FRAME, Turns};

// How the spit flies and how near the hero a burrower breaks out and stops
// are data: `boss_rules.burrower` in `assets/data/bestiary.ron`
// (`emberbound_domain::bestiary::BurrowerRules`).

const ENRAGE_SHAKE: f32 = 0.5;
const BREACH_SHAKE: f32 = 0.4;
/// How far round the breach its sand is thrown.
const BREACH_DUST: f32 = 14.0;
/// Its shield under the sand outlasts any dive; it is taken off when it
/// bursts up.
const UNDER_SHIELD: f32 = 1.0e6;
/// The mound is drawn this many times the size of a sand wurm's.
const MOUND_SCALE: f32 = 1.7;
/// Tremble of the mound before the burst.
const TREMBLE: f32 = 0.12;
const TREMBLE_RATE: f32 = 50.0;
/// At the top of its arc the serpent is drawn this much larger.
const ARC_RISE: f32 = 0.35;
/// Its frame past those of its strike, clear of the sand.
const LEAPING_FRAME: usize = 8;
/// How long (seconds) it draws back before it spits, and hisses after.
const DRAWS_BACK: f32 = 0.4;
const HISSES: f32 = 0.35;

/// Where a burrower is in its cycle.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    /// A mound under the sand, closing in; it comes up anyway after `left`.
    Under { left: f32 },
    /// Still under, trembling: bursts up in `left` seconds.
    Windup { left: f32 },
    /// Leaping along `direction` for `left` more seconds; spits once, at
    /// the top.
    Arc { left: f32, direction: Vec2, spat: bool },
    /// Above the sand for `left` more seconds, spitting in `spit_in`.
    Surfaced { left: f32, spit_in: f32 },
}

/// A burrower's state machine and timers (all in seconds).
#[derive(Component, Debug, Clone)]
pub(crate) struct BurrowerBrain {
    spec: BossSpec,
    /// How it tunnels, leaps and spits: the spec's `Burrower` pattern.
    pattern: BurrowerPattern,
    phase: Phase,
    /// Set once health drops below the spec's enrage threshold.
    enraged: bool,
    /// The way the mound was last going, which the arc carries on.
    heading: Vec2,
    /// Seconds since it last spat, for the look of it.
    since_spit: f32,
}

impl BurrowerBrain {
    /// It arrives under the sand.
    pub(crate) fn new(spec: BossSpec, pattern: BurrowerPattern) -> Self {
        Self {
            spec,
            pattern,
            phase: Phase::Under { left: pattern.max_under },
            enraged: false,
            heading: Vec2::X,
            since_spit: f32::INFINITY,
        }
    }

    /// How much quicker it is than when calm: 1.0, or its enraged haste.
    fn haste(&self) -> f32 {
        if self.enraged { self.pattern.enraged_haste } else { 1.0 }
    }

    /// Its bite above the sand.
    fn bite(&self) -> ContactDamage {
        ContactDamage::new(self.spec.contact_damage)
    }
}

/// The shield a burrower under the sand bears (it arrives under, its bite
/// put away until it bursts up).
pub(crate) fn arrives_under() -> Invulnerable {
    Invulnerable::seconds(UNDER_SHIELD)
}

/// A fan of sand from `origin`, centred on `to_hero`.
fn spit(
    spec: &BossSpec,
    pattern: &BurrowerPattern,
    rules: &BurrowerRules,
    origin: Vec2,
    to_hero: Vec2,
    projectiles: &mut MessageWriter<SpawnProjectile>,
) {
    let count = pattern.spit_shots.max(1);
    let spread = pattern.spit_spread_degrees.to_radians();
    let step = if count > 1 { spread / (count - 1) as f32 } else { 0.0 };
    let first = to_hero.to_angle() - step * (count - 1) as f32 * 0.5;
    let attack = AttackProfile::flat(pattern.spit_damage, rules.spit_knockback);
    projectiles.write_batch((0..count).map(|i| {
        let heading = Vec2::from_angle(first + step * i as f32);
        SpawnProjectile {
            team: Team::Horde,
            sprite: SpriteId::SandSpit,
            position: origin + heading * spec.radius * 0.5,
            velocity: heading * pattern.spit_speed,
            attack,
            radius: rules.spit_radius,
            lifetime: rules.spit_lifetime,
            pierce: 0,
            flight: ShotFlight::Straight,
            chill: None,
            curse: None,
        }
    }));
}

type Burrower<'a> = (
    Entity,
    &'a Transform,
    &'a Health,
    &'a mut BurrowerBrain,
    &'a mut Velocity,
    Option<&'a mut Sprite>,
    Option<&'a mut SpriteAnim>,
);

/// Enrages, tunnels, trembles, bursts up, leaps, lies above the sand and
/// spits, and dives again. Sets velocity only; `world` moves the burrower.
#[allow(clippy::too_many_arguments)]
/// The leap's velocity: its arc in its seconds, slowed by the view's
/// stretch so that, paced to the view, it still lands `arc_distance` away.
fn arc_velocity(direction: Vec2, pattern: &BurrowerPattern) -> Vec2 {
    let stretch = emberbound_core::ViewAngle::get().stretch(direction);
    direction * pattern.arc_distance / pattern.arc_seconds / stretch
}

fn act(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: HeroPos,
    language: Res<Language>,
    sprites: Res<SpriteLibrary>,
    mut burrowers: Query<Burrower, With<Dragon>>,
    mut projectiles: MessageWriter<SpawnProjectile>,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
    mut fx: MessageWriter<FxRequest>,
    mut shake: ResMut<ScreenShake>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let rules = &tuning.bestiary.boss_rules.burrower;
    let hero_pos = hero.translation.truncate();
    let lang = language.0;
    for (entity, transform, health, mut brain, mut velocity, sprite, anim) in &mut burrowers {
        if !brain.enraged && brain.spec.phase(health.fraction()) == DragonPhase::Enraged {
            brain.enraged = true;
            announce.write(Announce {
                title: fill(lang, Key::DragonEnrages, &[&text(lang, Key::DragonName(brain.spec.kind))]),
                subtitle: fill(lang, Key::DragonDefiant, &[&text(lang, Key::DragonEpithet(brain.spec.kind))]),
            });
            shake.add(ENRAGE_SHAKE);
            cues.write(GameCue::DragonRoar);
        }

        let position = transform.translation.truncate();
        let offset = hero_pos - position;
        let distance = offset.length();
        let to_hero = offset.normalize_or_zero();
        let pattern = brain.pattern;
        let haste = brain.haste();
        brain.since_spit += dt;
        // The sheet to show, when it changes.
        let mut show = None;

        brain.phase = match brain.phase {
            Phase::Under { left } if distance <= rules.strike_distance || left <= 0.0 => {
                velocity.0 = Vec2::ZERO;
                Phase::Windup { left: pattern.windup / haste }
            }
            Phase::Under { left } => {
                if to_hero != Vec2::ZERO {
                    brain.heading = to_hero;
                }
                velocity.0 = to_hero * pattern.burrow_speed * haste;
                Phase::Under { left: left - dt }
            }
            Phase::Windup { left } if left <= dt => {
                // Burst: whatever stands on the mound is bitten.
                commands.entity(entity).remove::<Invulnerable>().insert(brain.bite());
                show = Some(SpriteId::SandSerpent);
                shake.add(BREACH_SHAKE);
                fx.write(FxRequest { kind: FxKind::DeathPuff, position, spread: BREACH_DUST, to: None });
                let direction = brain.heading;
                velocity.0 = arc_velocity(direction, &pattern);
                Phase::Arc { left: pattern.arc_seconds, direction, spat: false }
            }
            Phase::Windup { left } => {
                velocity.0 = Vec2::ZERO;
                Phase::Windup { left: left - dt }
            }
            Phase::Arc { left, .. } if left <= 0.0 => {
                velocity.0 = Vec2::ZERO;
                Phase::Surfaced { left: pattern.surface_seconds / haste, spit_in: pattern.spit_every / haste }
            }
            Phase::Arc { left, direction, spat } => {
                let top = left <= pattern.arc_seconds * 0.5;
                if top && !spat && to_hero != Vec2::ZERO {
                    brain.since_spit = 0.0;
                    spit(&brain.spec, &pattern, rules, position, to_hero, &mut projectiles);
                }
                velocity.0 = arc_velocity(direction, &pattern);
                Phase::Arc { left: left - dt, direction, spat: spat || top }
            }
            Phase::Surfaced { left, .. } if left <= 0.0 => {
                // Dive: shielded, harmless, a mound.
                commands.entity(entity).remove::<ContactDamage>().insert(arrives_under());
                show = Some(SpriteId::SandMound);
                velocity.0 = Vec2::ZERO;
                Phase::Under { left: pattern.max_under }
            }
            Phase::Surfaced { left, spit_in } => {
                let spit_in = if spit_in <= 0.0 && to_hero != Vec2::ZERO {
                    brain.since_spit = 0.0;
                    spit(&brain.spec, &pattern, rules, position, to_hero, &mut projectiles);
                    pattern.spit_every / haste
                } else {
                    spit_in - dt
                };
                velocity.0 = if distance > rules.arrive_distance {
                    to_hero * brain.spec.speed * haste
                } else {
                    Vec2::ZERO
                };
                Phase::Surfaced { left: left - dt, spit_in }
            }
        };

        if let (Some(id), Some(mut sprite), Some(mut anim)) = (show, sprite, anim) {
            sprites.switch(&mut sprite, &mut anim, id);
        }
    }
}

/// Shows what is coming: the mound (drawn larger than a wurm's) trembles
/// before the burst, and the serpent swells as it rises through its arc
/// and shrinks as it falls (through its scale, never its tint, which
/// belongs to the hit flash).
fn telegraph(mut burrowers: Query<(&BurrowerBrain, &mut Transform), With<Dragon>>) {
    for (brain, mut transform) in &mut burrowers {
        let scale = match brain.phase {
            Phase::Under { .. } => Vec3::new(MOUND_SCALE, MOUND_SCALE, 1.0),
            Phase::Windup { left } => {
                let tremble = math::sin(left * TREMBLE_RATE) * TREMBLE;
                Vec3::new(MOUND_SCALE * (1.0 + tremble), MOUND_SCALE * (1.0 - tremble * 0.5), 1.0)
            }
            Phase::Arc { left, .. } => {
                let progress = (1.0 - left / brain.pattern.arc_seconds.max(f32::EPSILON)).clamp(0.0, 1.0);
                let rise = 1.0 + ARC_RISE * math::sin(progress * PI);
                Vec3::new(rise, rise, 1.0)
            }
            Phase::Surfaced { .. } => Vec3::ONE,
        };
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

/// Turns the mound under the sand unseen, leaps along its arc, and above the
/// sand draws back before it spits and hisses as it does.
fn pose(mut burrowers: Query<(&BurrowerBrain, &mut Turns), With<Dragon>>) {
    for (brain, mut turns) in &mut burrowers {
        let (shown, deed, looks) = match brain.phase {
            // A mound is the same from every side.
            Phase::Under { .. } | Phase::Windup { .. } => (SpriteId::SandMound, None, None),
            Phase::Arc { direction, .. } => (SpriteId::SandSerpent, Some(LEAPING_FRAME), Some(direction)),
            Phase::Surfaced { spit_in, .. } => {
                let deed = if brain.since_spit < HISSES {
                    Some(STRIKING_FRAME)
                } else {
                    (spit_in < DRAWS_BACK).then_some(REARING_FRAME)
                };
                (SpriteId::SandSerpent, deed, None)
            }
        };
        turns.show(shown);
        (turns.deed, turns.looks) = (deed, looks);
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(FixedUpdate, (act, telegraph, pose).chain().run_if(hero_alive).in_set(AiStep::Burrower));
}

#[cfg(test)]
mod tests {
    use emberbound_core::Player;
    use emberbound_domain::bestiary::{Bestiary, BossKind, BossPattern};

    use super::*;
    use crate::dragon::test_support::{DT, app, shots};

    /// Sahrak's body and pattern.
    fn serpent() -> (BossSpec, BurrowerPattern) {
        let spec = Bestiary::shipped().dragon(BossKind::SandSerpent);
        let BossPattern::Burrower(pattern) = spec.pattern else { panic!("Sahrak is a burrower") };
        (spec, pattern)
    }

    /// Moves everything by its velocity, as `world` would (without terrain).
    fn walk(time: Res<Time>, mut movers: Query<(&mut Transform, &Velocity), Without<Player>>) {
        for (mut transform, velocity) in &mut movers {
            transform.translation += (velocity.0 * time.delta_secs()).extend(0.0);
        }
    }

    fn burrower_app() -> App {
        app((walk, act, telegraph).chain())
    }

    /// Spawns Sahrak under the sand at `position`, as `spawn_dragon` does.
    fn spawn(app: &mut App, position: Vec2) -> Entity {
        let (spec, pattern) = serpent();
        let look = app.world().resource::<SpriteLibrary>().animated(SpriteId::SandMound, 3.0);
        app.world_mut()
            .spawn((
                Dragon { kind: spec.kind, xp_reward: spec.xp_reward },
                Transform::from_translation(position.extend(0.0)),
                Health::full(spec.max_health),
                Velocity::default(),
                BurrowerBrain::new(spec, pattern),
                arrives_under(),
                look,
            ))
            .id()
    }

    fn brain(app: &App, serpent: Entity) -> BurrowerBrain {
        app.world().get::<BurrowerBrain>(serpent).unwrap().clone()
    }

    fn open_to_blows(app: &App, serpent: Entity) -> bool {
        app.world().get::<Invulnerable>(serpent).is_none()
    }

    fn bites(app: &App, serpent: Entity) -> bool {
        app.world().get::<ContactDamage>(serpent).is_some()
    }

    #[test]
    fn under_the_sand_it_hunts_the_hero_out_of_reach_and_harmless() {
        let mut app = burrower_app();
        let (_, pattern) = serpent();
        let serpent = spawn(&mut app, Vec2::new(120.0, 0.0));
        for _ in 0..5 {
            app.update();
            assert!(!open_to_blows(&app, serpent) && !bites(&app, serpent));
        }
        let velocity = app.world().get::<Velocity>(serpent).unwrap().0;
        assert!(velocity.normalize().x < -0.99, "the mound heads for the hero: {velocity}");
        assert!((velocity.length() - pattern.burrow_speed).abs() < 1e-3);
        let scale = app.world().get::<Transform>(serpent).unwrap().scale;
        assert_eq!(scale.x, MOUND_SCALE, "drawn as a great mound");
        assert!(shots(&mut app).is_empty());
    }

    #[test]
    fn beneath_the_hero_it_trembles_then_bursts_up_in_an_arc_and_spits() {
        let mut app = burrower_app();
        let (_, pattern) = serpent();
        let serpent = spawn(&mut app, Vec2::new(BurrowerRules::default().strike_distance * 0.5, 0.0));
        app.update();
        assert!(matches!(brain(&app, serpent).phase, Phase::Windup { .. }));
        let mut frames = 0;
        while !matches!(brain(&app, serpent).phase, Phase::Arc { .. }) {
            assert!(!open_to_blows(&app, serpent), "still shielded as it trembles");
            app.update();
            frames += 1;
            assert!(frames < 100);
        }
        assert!((frames as f32 * DT - pattern.windup).abs() <= DT * 1.5, "trembled {frames} frames");
        app.update();
        assert!(open_to_blows(&app, serpent) && bites(&app, serpent), "it bursts up and bites");

        let mut fans = Vec::new();
        let mut arced = 1;
        while matches!(brain(&app, serpent).phase, Phase::Arc { .. }) {
            let fan = shots(&mut app);
            if !fan.is_empty() {
                fans.push(fan);
            }
            app.update();
            arced += 1;
            assert!(arced < 100);
        }
        assert!((arced as f32 * DT - pattern.arc_seconds).abs() <= DT * 2.0, "arced {arced} frames");
        assert_eq!(fans.len(), 1, "one fan at the top of the arc");
        assert_eq!(fans[0].len(), pattern.spit_shots as usize);
        assert!(fans[0].iter().all(|clot| clot.sprite == SpriteId::SandSpit && clot.team == Team::Horde));
        assert!(matches!(brain(&app, serpent).phase, Phase::Surfaced { .. }));
    }

    #[test]
    fn above_the_sand_it_spits_then_dives_again() {
        let mut app = burrower_app();
        let (_, pattern) = serpent();
        let serpent = spawn(&mut app, Vec2::new(80.0, 0.0));
        app.world_mut().get_mut::<BurrowerBrain>(serpent).unwrap().phase =
            Phase::Surfaced { left: pattern.surface_seconds, spit_in: pattern.spit_every };
        app.world_mut().entity_mut(serpent).remove::<Invulnerable>();
        let mut fans: usize = 0;
        let mut frames = 0;
        while matches!(brain(&app, serpent).phase, Phase::Surfaced { .. }) {
            assert!(open_to_blows(&app, serpent));
            app.update();
            if !shots(&mut app).is_empty() {
                fans += 1;
            }
            frames += 1;
            assert!(frames < 400);
        }
        let expected = (pattern.surface_seconds / pattern.spit_every).floor() as usize;
        assert!(fans.abs_diff(expected) <= 1, "{fans} fans in {frames} frames");
        app.update();
        assert!(matches!(brain(&app, serpent).phase, Phase::Under { .. }));
        assert!(!open_to_blows(&app, serpent) && !bites(&app, serpent), "dived out of reach");
    }

    /// The mound keeps to its own frames; it leaps looking along its arc, turns
    /// to the hero above the sand, draws back before it spits and hisses as
    /// it does.
    #[test]
    fn it_leaps_turns_draws_back_and_hisses() {
        use crate::posture::face_hero;
        use emberbound_core::{Facing, ViewAngle, facing_toward};

        let mut app = app((walk, act, telegraph, pose, face_hero).chain());
        let (_, pattern) = serpent();
        let serpent = spawn(&mut app, Vec2::new(60.0, 0.0));
        app.world_mut().entity_mut(serpent).insert((Turns::showing(SpriteId::SandMound), Facing::default()));
        let library = app.world().resource::<SpriteLibrary>();
        let id = SpriteId::SandSerpent;
        let (per, mound) = (library.frames(id) / library.facings(id), library.frames(SpriteId::SandMound));
        assert_eq!((library.cycle(id), per), (REARING_FRAME, LEAPING_FRAME + 1));
        let index = |app: &App| {
            let sprite = app.world().get::<Sprite>(serpent).unwrap();
            assert!(!sprite.flip_x);
            sprite.texture_atlas.as_ref().unwrap().index
        };
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..((pattern.max_under + pattern.arc_seconds + pattern.surface_seconds) / DT) as usize {
            app.update();
            match brain(&app, serpent).phase {
                Phase::Under { .. } | Phase::Windup { .. } if seen.is_empty() => {
                    assert!(index(&app) < mound, "the mound's own frames");
                }
                // It dived again.
                Phase::Under { .. } | Phase::Windup { .. } => {
                    assert!(index(&app) < mound);
                    break;
                }
                Phase::Arc { direction, .. } => {
                    let along = facing_toward(ViewAngle::get().to_screen(direction));
                    assert_eq!((index(&app) / per, index(&app) % per), (along, LEAPING_FRAME));
                    seen.insert(LEAPING_FRAME);
                }
                Phase::Surfaced { .. } => {
                    seen.insert(index(&app) % per);
                    if !shots(&mut app).is_empty() {
                        assert_eq!(index(&app) % per, STRIKING_FRAME, "it hisses as it spits");
                    }
                }
            }
        }
        for frame in [LEAPING_FRAME, REARING_FRAME, STRIKING_FRAME] {
            assert!(seen.contains(&frame), "{frame} not in {seen:?}");
        }
        assert!(seen.iter().any(|&frame| frame < REARING_FRAME), "and it sways between: {seen:?}");
    }

    #[test]
    fn a_hero_it_cannot_catch_sees_it_come_up_all_the_same() {
        let mut app = burrower_app();
        let (_, pattern) = serpent();
        // Far off and running: the mound never reaches them.
        let serpent = spawn(&mut app, Vec2::new(5000.0, 0.0));
        let frames = (pattern.max_under / DT) as usize + 3;
        for _ in 0..frames {
            app.update();
        }
        assert!(matches!(brain(&app, serpent).phase, Phase::Windup { .. }));
    }

    #[test]
    fn an_enraged_burrower_trembles_and_spits_faster() {
        let mut app = burrower_app();
        let (spec, pattern) = serpent();
        let serpent = spawn(&mut app, Vec2::new(200.0, 0.0));
        let wound = spec.max_health * (1.0 - spec.enrage_below) + 1.0;
        app.world_mut().get_mut::<Health>(serpent).unwrap().damage(wound);
        app.update();
        assert!(brain(&app, serpent).enraged);
        assert_eq!(app.world_mut().resource_mut::<Messages<Announce>>().drain().count(), 1);
        let velocity = app.world().get::<Velocity>(serpent).unwrap().0;
        assert!((velocity.length() - pattern.burrow_speed * pattern.enraged_haste).abs() < 1e-3);
    }
}
