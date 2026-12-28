//! Sentinel bosses: the AI of the `Sentinel` boss pattern (Kumsar's Tomb
//! guardian, #193, and Kulzar's Ash wraith queen, #195, whose beams are
//! gales of ash rather than light).
//!
//! A sentinel plods straight at the hero, too slow to catch one who keeps
//! moving, wading through cacti and oases rather than round them. When its
//! rest is over it stands still and its beams show faintly on the ground
//! where they will start: the first `sweep_degrees / 2` to one side of the
//! hero, the others spread evenly round it. Then it sweeps them all the
//! same way across `sweep_degrees`, and the hero a beam crosses is burned
//! (a blow through `combat`, so the hero's mercy window keeps one beam from
//! burning them every step). The next sweep turns the other way. A hero
//! can step out of a beam's reach, close in under it to strike, or keep
//! ahead of it. Below its enrage threshold it sweeps more beams and does
//! everything faster.
//!
//! Every number that matters for balance comes from the domain's
//! [`BossSpec`] and its [`SentinelPattern`]; this module only adds
//! presentation.

use std::f32::consts::TAU;

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::{
    Announce, Body, DamageRequest, Dragon, GameCue, Health, Language, Monster, Player, ScreenShake, SpriteId,
    SpriteLibrary, Tuning, Velocity,
};
use emberbound_domain::bestiary::{Beam as Look, BossSpec, DragonPhase, MAX_BEAMS, SentinelPattern};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::lexicon::{Key, fill, text};

use crate::AiStep;
use crate::hero::hero_alive;
use crate::posture::{REARING_FRAME, STRIKING_FRAME, Turns};

// How far a beam throws the hero back is data: `boss_rules.sentinel` in
// `assets/data/bestiary.ron` (`emberbound_domain::bestiary::SentinelRules`).

const ENRAGE_SHAKE: f32 = 0.5;
/// Beams lie just above the sentinel, over what they sweep across.
const BEAM_Z: f32 = 0.5;
const BEAM_FPS: f32 = 10.0;
/// How faintly a beam shows while it winds up, and while it burns.
const WINDUP_ALPHA: f32 = 0.35;
const SWEEP_ALPHA: f32 = 1.0;
/// The size of the [`SpriteId::TombBeam`] sprite, in pixels.
const BEAM_SPRITE: Vec2 = Vec2::new(32.0, 8.0);

/// What a sentinel is doing right now.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Action {
    /// Plodding at the hero, resting until the next sweep.
    Plod,
    /// Standing still, its beams showing faintly from angle `start`;
    /// sweeps when `left` runs out.
    Windup { left: f32, start: f32 },
    /// Sweeping its beams from `start` for `left` more of its `seconds`,
    /// kept as they were when it began: rage must not move the beams.
    Sweep { left: f32, seconds: f32, start: f32 },
}

/// A sentinel's state machine and timers (all in seconds).
#[derive(Component, Debug, Clone)]
pub(crate) struct SentinelBrain {
    spec: BossSpec,
    /// How it sweeps: the spec's `Sentinel` pattern.
    pattern: SentinelPattern,
    action: Action,
    /// Set once health drops below the spec's enrage threshold.
    enraged: bool,
    /// Rest left before the next sweep may start.
    sweep_in: f32,
    /// `1.0` sweeps counter-clockwise, `-1.0` clockwise; turned after each
    /// sweep.
    turn: f32,
    /// Beams in the current (or next) sweep.
    beams: u32,
}

impl SentinelBrain {
    pub(crate) fn new(spec: BossSpec, pattern: SentinelPattern) -> Self {
        Self {
            spec,
            pattern,
            action: Action::Plod,
            enraged: false,
            sweep_in: pattern.sweep_cooldown,
            turn: 1.0,
            beams: pattern.beams,
        }
    }

    /// How much quicker it is than when calm: 1.0, or its enraged haste.
    fn haste(&self) -> f32 {
        if self.enraged { self.pattern.enraged_haste } else { 1.0 }
    }

    /// How long a sweep that begins now takes.
    fn sweep_seconds(&self) -> f32 {
        self.pattern.sweep_seconds / self.haste()
    }

    /// Where beam `index` points (radians) in a sweep that started at
    /// `start` and has come `progress` of its way (0 to 1).
    fn beam_angle(&self, start: f32, progress: f32, index: u32) -> f32 {
        let turned = self.pattern.sweep_degrees.to_radians() * progress * self.turn;
        start + turned + TAU * index as f32 / self.beams.max(1) as f32
    }

    /// Where each beam points now, if it shows: faintly while winding up,
    /// burning while sweeping.
    fn beams_now(&self) -> Option<(f32, impl Iterator<Item = f32> + '_)> {
        let (start, progress, alpha) = match self.action {
            Action::Plod => return None,
            Action::Windup { start, .. } => (start, 0.0, WINDUP_ALPHA),
            Action::Sweep { left, seconds, start } => (start, swept(left, seconds), SWEEP_ALPHA),
        };
        Some((alpha, (0..self.beams).map(move |index| self.beam_angle(start, progress, index))))
    }
}

/// How much of a sweep of `seconds` is behind it with `left` to go, 0 to 1.
fn swept(left: f32, seconds: f32) -> f32 {
    ((seconds - left) / seconds.max(f32::EPSILON)).clamp(0.0, 1.0)
}

/// Whether a beam from `origin` along `angle`, `reach` long and `width`
/// wide, touches a body of `radius` at `target`.
pub(crate) fn beam_touches(
    origin: Vec2,
    angle: f32,
    reach: f32,
    width: f32,
    target: Vec2,
    radius: f32,
) -> bool {
    let along = Vec2::from_angle(angle);
    let offset = target - origin;
    let ahead = offset.dot(along);
    if ahead < 0.0 || ahead > reach + radius {
        return false;
    }
    (offset - along * ahead).length() <= width * 0.5 + radius
}

/// One of a sentinel's beams: a child of it, hidden until it winds up.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Beam {
    index: u32,
}

/// The beams to spawn as children of a sentinel: as many as it may ever
/// sweep, hidden, each drawn from its left edge, which sits on the
/// sentinel.
pub(crate) fn beams(sprites: &SpriteLibrary, look: Look) -> Vec<impl Bundle> {
    let id = match look {
        Look::Light => SpriteId::TombBeam,
        Look::Ash => SpriteId::AshGale,
    };
    (0..MAX_BEAMS)
        .map(|index| {
            (
                Beam { index },
                sprites.animated(id, BEAM_FPS),
                Anchor(Vec2::new(-0.5, 0.0)),
                Transform::from_xyz(0.0, 0.0, BEAM_Z),
                Visibility::Hidden,
            )
        })
        .collect()
}

type Hero<'w, 's> = Single<
    'w,
    's,
    (Entity, &'static Transform, &'static Body),
    (With<Player>, Without<Monster>, Without<Dragon>),
>;

/// Enrages, plods, winds up and sweeps, and burns the hero a beam crosses.
/// Sets velocity only; `world` moves the sentinel.
#[allow(clippy::too_many_arguments)]
fn act(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: Hero,
    language: Res<Language>,
    mut sentinels: Query<(&Transform, &Health, &mut SentinelBrain, &mut Velocity), With<Dragon>>,
    mut damage: MessageWriter<DamageRequest>,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
    mut shake: ResMut<ScreenShake>,
) {
    let dt = time.delta_secs();
    let (hero, hero_at, hero_body) = *hero;
    let hero_pos = hero_at.translation.truncate();
    let lang = language.0;
    for (transform, health, mut brain, mut velocity) in &mut sentinels {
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
        let to_hero = (hero_pos - position).normalize_or_zero();
        let pattern = brain.pattern;
        let haste = brain.haste();

        brain.action = match brain.action {
            Action::Plod => {
                brain.sweep_in -= dt * haste;
                if brain.sweep_in <= 0.0 {
                    velocity.0 = Vec2::ZERO;
                    brain.beams = if brain.enraged { pattern.enraged_beams } else { pattern.beams };
                    let aim = if to_hero == Vec2::ZERO { 0.0 } else { to_hero.to_angle() };
                    let start = aim - pattern.sweep_degrees.to_radians() * 0.5 * brain.turn;
                    Action::Windup { left: pattern.sweep_windup / haste, start }
                } else {
                    velocity.0 = to_hero * brain.spec.speed * haste;
                    Action::Plod
                }
            }
            Action::Windup { left, start } if left <= dt => {
                velocity.0 = Vec2::ZERO;
                let seconds = brain.sweep_seconds();
                Action::Sweep { left: seconds, seconds, start }
            }
            Action::Windup { left, start } => {
                velocity.0 = Vec2::ZERO;
                Action::Windup { left: left - dt, start }
            }
            Action::Sweep { left, .. } if left <= 0.0 => {
                brain.sweep_in = pattern.sweep_cooldown;
                brain.turn = -brain.turn;
                Action::Plod
            }
            Action::Sweep { left, seconds, start } => {
                velocity.0 = Vec2::ZERO;
                Action::Sweep { left: left - dt, seconds, start }
            }
        };

        if let Action::Sweep { left, seconds, start } = brain.action {
            let progress = swept(left, seconds);
            let burned = (0..brain.beams).any(|index| {
                let angle = brain.beam_angle(start, progress, index);
                beam_touches(
                    position,
                    angle,
                    pattern.beam_reach,
                    pattern.beam_width,
                    hero_pos,
                    hero_body.radius,
                )
            });
            if burned {
                damage.write(DamageRequest {
                    target: hero,
                    attack: AttackProfile::flat(
                        pattern.beam_damage,
                        tuning.bestiary.boss_rules.sentinel.beam_knockback,
                    ),
                    origin: position,
                });
            }
        }
    }
}

/// Shows the beams: faint where they will start while it winds up, then
/// burning as they sweep, each as long and wide as it reaches.
fn telegraph(
    sentinels: Query<&SentinelBrain, With<Dragon>>,
    mut beams: Query<(&ChildOf, &Beam, &mut Transform, &mut Visibility, &mut Sprite)>,
) {
    for (parent, beam, mut transform, mut visibility, mut sprite) in &mut beams {
        let Ok(brain) = sentinels.get(parent.parent()) else { continue };
        let shown = brain
            .beams_now()
            .and_then(|(alpha, mut angles)| angles.nth(beam.index as usize).map(|angle| (alpha, angle)));
        let Some((alpha, angle)) = shown else {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            continue;
        };
        transform.rotation = Quat::from_rotation_z(angle);
        transform.scale = Vec3::new(
            brain.pattern.beam_reach / BEAM_SPRITE.x,
            brain.pattern.beam_width / BEAM_SPRITE.y,
            1.0,
        );
        if sprite.color.alpha() != alpha {
            sprite.color.set_alpha(alpha);
        }
        if *visibility != Visibility::Inherited {
            *visibility = Visibility::Inherited;
        }
    }
}

/// Kindles its eyes before a sweep and blazes through it, looking along its
/// first beam: where that shows first, then round with it.
fn pose(mut sentinels: Query<(&SentinelBrain, &mut Turns), With<Dragon>>) {
    for (brain, mut turns) in &mut sentinels {
        turns.looks = brain.beams_now().and_then(|(_, mut beams)| beams.next()).map(Vec2::from_angle);
        turns.deed = match brain.action {
            Action::Plod => None,
            Action::Windup { .. } => Some(REARING_FRAME),
            Action::Sweep { .. } => Some(STRIKING_FRAME),
        };
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(FixedUpdate, (act, telegraph, pose).chain().run_if(hero_alive).in_set(AiStep::Sentinel));
}

#[cfg(test)]
mod tests {
    use emberbound_domain::bestiary::{Bestiary, BossKind, BossPattern};

    use super::*;
    use crate::dragon::test_support::{DT, app};

    /// The shipped Tomb guardian's body and pattern.
    fn guardian() -> (BossSpec, SentinelPattern) {
        let spec = Bestiary::shipped().dragon(BossKind::TombGuardian);
        let BossPattern::Sentinel(pattern) = spec.pattern else { panic!("the guardian is a sentinel") };
        (spec, pattern)
    }

    /// An app running the sentinel's systems, with a hero (of radius 5) at
    /// the origin.
    fn sentinel_app() -> App {
        give_hero_a_body(app((act, telegraph).chain()))
    }

    fn give_hero_a_body(mut app: App) -> App {
        let world = app.world_mut();
        let hero = world.query_filtered::<Entity, With<Player>>().single(world).unwrap();
        world.entity_mut(hero).insert(Body { radius: 5.0, walks: true });
        app
    }

    /// Spawns a guardian at `position` (with its beams), whose brain
    /// `setup` adjusts. It rests for good unless a test says otherwise.
    fn spawn(app: &mut App, position: Vec2, setup: impl FnOnce(&mut SentinelBrain)) -> Entity {
        let (spec, pattern) = guardian();
        let mut brain = SentinelBrain::new(spec, pattern);
        brain.sweep_in = 100.0;
        setup(&mut brain);
        let beams = beams(app.world().resource::<SpriteLibrary>(), pattern.beam);
        let sentinel = app
            .world_mut()
            .spawn((
                Dragon { kind: spec.kind, xp_reward: spec.xp_reward },
                Transform::from_translation(position.extend(0.0)),
                Health::full(spec.max_health),
                Velocity::default(),
                brain,
            ))
            .id();
        for beam in beams {
            app.world_mut().spawn((beam, ChildOf(sentinel)));
        }
        sentinel
    }

    fn brain(app: &App, sentinel: Entity) -> SentinelBrain {
        app.world().get::<SentinelBrain>(sentinel).unwrap().clone()
    }

    fn burns(app: &mut App) -> Vec<DamageRequest> {
        app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect()
    }

    /// The beams that show: their rotation (radians) and alpha.
    fn shown_beams(app: &mut App) -> Vec<(f32, f32)> {
        let world = app.world_mut();
        let mut beams = world
            .query::<(&Beam, &Transform, &Visibility, &Sprite)>()
            .iter(world)
            .filter(|(_, _, visibility, _)| **visibility != Visibility::Hidden)
            .map(|(beam, transform, _, sprite)| {
                (beam.index, transform.rotation.to_euler(EulerRot::XYZ).2, sprite.color.alpha())
            })
            .collect::<Vec<_>>();
        beams.sort_by_key(|(index, ..)| *index);
        beams.into_iter().map(|(_, angle, alpha)| (angle, alpha)).collect()
    }

    #[test]
    fn a_resting_sentinel_plods_at_the_hero_and_shows_no_beam() {
        let mut app = sentinel_app();
        let sentinel = spawn(&mut app, Vec2::new(100.0, 0.0), |_| {});
        for _ in 0..5 {
            app.update();
        }
        let walk = app.world().get::<Velocity>(sentinel).unwrap().0;
        assert!(walk.normalize().x < -0.99, "it heads for the hero: {walk}");
        assert!((walk.length() - guardian().0.speed).abs() < 1e-3);
        assert!(shown_beams(&mut app).is_empty());
        assert!(burns(&mut app).is_empty());
    }

    #[test]
    fn a_beam_shows_faintly_first_then_sweeps_across_the_hero_and_burns() {
        let mut app = sentinel_app();
        let (_, pattern) = guardian();
        // The hero stands within reach, straight to the west.
        let distance = pattern.beam_reach * 0.5;
        let sentinel = spawn(&mut app, Vec2::new(distance, 0.0), |brain| brain.sweep_in = 0.0);
        app.update();
        let Action::Windup { start, .. } = brain(&app, sentinel).action else {
            panic!("it winds up: {:?}", brain(&app, sentinel).action)
        };
        let half = pattern.sweep_degrees.to_radians() * 0.5;
        let west = std::f32::consts::PI;
        assert!(((start + half) - west).abs() < 1e-4, "it starts half a sweep to one side: {start}");
        let beams = shown_beams(&mut app);
        assert_eq!(beams.len(), pattern.beams as usize, "every beam shows");
        assert!(beams.iter().all(|(_, alpha)| *alpha < 1.0), "faintly: {beams:?}");
        assert!(burns(&mut app).is_empty(), "no burn while it winds up");
        assert_eq!(app.world().get::<Velocity>(sentinel).unwrap().0, Vec2::ZERO);

        let mut frames = 0;
        let mut burned = Vec::new();
        loop {
            app.update();
            frames += 1;
            burned.extend(burns(&mut app));
            if brain(&app, sentinel).action == Action::Plod || frames > 400 {
                break;
            }
            if matches!(brain(&app, sentinel).action, Action::Sweep { .. }) {
                assert!(shown_beams(&mut app).iter().all(|(_, alpha)| *alpha == 1.0));
            }
        }
        let expected = pattern.sweep_windup + pattern.sweep_seconds;
        assert!((frames as f32 * DT - expected).abs() <= DT * 3.0, "{frames} frames");
        assert!(!burned.is_empty(), "the sweep crosses the hero");
        let hero = app.world_mut().query_filtered::<Entity, With<Player>>().single(app.world()).unwrap();
        assert!(burned.iter().all(|burn| burn.target == hero && burn.attack.damage == pattern.beam_damage));
        assert!(shown_beams(&mut app).is_empty(), "the beams go out");
        let after = brain(&app, sentinel);
        assert_eq!(after.turn, -1.0, "the next sweep turns the other way");
        assert!((after.sweep_in - pattern.sweep_cooldown).abs() < 1e-5);
    }

    /// It plods looking at the hero, kindles as it winds up, and turns with
    /// its first beam as it sweeps.
    #[test]
    fn it_turns_and_looks_along_its_first_beam() {
        use crate::posture::face_hero;
        use emberbound_core::{Facing, SpriteAnim, ViewAngle, facing_toward};

        let mut app = give_hero_a_body(app((act, telegraph, pose, face_hero).chain()));
        let sentinel = spawn(&mut app, Vec2::new(60.0, 0.0), |_| {});
        let id = SpriteId::TombGuardian;
        let library = app.world().resource::<SpriteLibrary>();
        let per = library.frames(id) / library.facings(id);
        assert_eq!((REARING_FRAME, STRIKING_FRAME), (library.cycle(id), per - 1));
        let look = library.animated(id, 6.0);
        let turns = Turns::of(id, library).expect("drawn from every side");
        app.world_mut().entity_mut(sentinel).insert((look, turns, Facing::default()));
        let shown = |app: &App| {
            let sprite = app.world().get::<Sprite>(sentinel).unwrap();
            assert!(!sprite.flip_x);
            let index = sprite.texture_atlas.as_ref().unwrap().index;
            (index / per, index % per, app.world().get::<SpriteAnim>(sentinel).unwrap().held)
        };
        let side = |ground: Vec2| facing_toward(ViewAngle::get().to_screen(ground));
        app.update();
        let (facing, frame, held) = shown(&app);
        assert!(facing == side(Vec2::NEG_X) && frame < REARING_FRAME && !held, "it plods at the hero");

        app.world_mut().get_mut::<SentinelBrain>(sentinel).unwrap().sweep_in = 0.0;
        app.update();
        let mut faced = std::collections::BTreeSet::new();
        let mut wound_up = false;
        while let Some(angle) = brain(&app, sentinel).beams_now().and_then(|(_, mut beams)| beams.next()) {
            let (facing, frame, held) = shown(&app);
            assert!(held);
            if matches!(brain(&app, sentinel).action, Action::Windup { .. }) {
                assert_eq!(frame, REARING_FRAME);
                wound_up = true;
            } else {
                assert_eq!(frame, STRIKING_FRAME);
                // At most a facing off: a heading lags a little at each turn.
                let off = facing.abs_diff(side(Vec2::from_angle(angle)));
                assert!(off.min(8 - off) <= 1, "{facing} for a beam at {angle}");
                faced.insert(facing);
            }
            app.update();
        }
        assert!(wound_up && faced.len() > 1, "it turns with the beam: {faced:?}");
        assert!(shown(&app).1 < REARING_FRAME, "and it plods on");
    }

    #[test]
    fn a_hero_beyond_the_beams_reach_is_never_burned() {
        let mut app = sentinel_app();
        let (_, pattern) = guardian();
        spawn(&mut app, Vec2::new(pattern.beam_reach + 20.0, 0.0), |brain| brain.sweep_in = 0.0);
        for _ in 0..200 {
            app.update();
            assert!(burns(&mut app).is_empty());
        }
    }

    /// Rage quickens the sweeps to come: one under way keeps its pace, so
    /// its beams never jump back over ground they have passed (#536).
    #[test]
    fn beams_do_not_jump_when_it_enrages_mid_sweep() {
        let mut app = sentinel_app();
        let (spec, pattern) = guardian();
        let sentinel = spawn(&mut app, Vec2::new(60.0, 0.0), |brain| brain.sweep_in = 0.0);
        let first_beam = |app: &App| brain(app, sentinel).beams_now().and_then(|(_, mut beams)| beams.next());
        while !matches!(brain(&app, sentinel).action, Action::Sweep { .. }) {
            app.update();
        }
        for _ in 0..(pattern.sweep_seconds * 0.5 / DT) as usize {
            app.update();
        }
        let step = pattern.sweep_degrees.to_radians() * DT / pattern.sweep_seconds;
        let mut before = first_beam(&app).expect("still sweeping");
        let wound = spec.max_health * (1.0 - spec.enrage_below) + 1.0;
        app.world_mut().get_mut::<Health>(sentinel).unwrap().damage(wound);
        app.update();
        assert!(brain(&app, sentinel).enraged);
        while let Some(now) = first_beam(&app) {
            assert!((0.0..=step * 1.5).contains(&(now - before)), "from {before} to {now}");
            before = now;
            app.update();
        }
    }

    #[test]
    fn beams_touch_along_their_line_only() {
        let origin = Vec2::ZERO;
        assert!(beam_touches(origin, 0.0, 100.0, 10.0, Vec2::new(50.0, 7.0), 3.0));
        assert!(!beam_touches(origin, 0.0, 100.0, 10.0, Vec2::new(50.0, 9.0), 3.0), "beside it");
        assert!(!beam_touches(origin, 0.0, 100.0, 10.0, Vec2::new(-20.0, 0.0), 3.0), "behind it");
        assert!(!beam_touches(origin, 0.0, 100.0, 10.0, Vec2::new(110.0, 0.0), 3.0), "past its reach");
    }

    #[test]
    fn an_enraged_sentinel_sweeps_more_beams_and_faster() {
        let mut app = sentinel_app();
        let (spec, pattern) = guardian();
        let sentinel = spawn(&mut app, Vec2::new(60.0, 0.0), |_| {});
        let wound = spec.max_health * (1.0 - spec.enrage_below) + 1.0;
        app.world_mut().get_mut::<Health>(sentinel).unwrap().damage(wound);
        app.update();
        assert!(brain(&app, sentinel).enraged);
        let announced = app.world_mut().resource_mut::<Messages<Announce>>().drain().count();
        assert_eq!(announced, 1);
        app.world_mut().get_mut::<SentinelBrain>(sentinel).unwrap().sweep_in = 0.0;
        app.update();
        assert_eq!(shown_beams(&mut app).len(), pattern.enraged_beams as usize);
        let mut frames = 0;
        while brain(&app, sentinel).action != Action::Plod {
            app.update();
            frames += 1;
            assert!(frames < 400);
        }
        let expected = (pattern.sweep_windup + pattern.sweep_seconds) / pattern.enraged_haste;
        assert!((frames as f32 * DT - expected).abs() <= DT * 3.0, "{frames} frames");
    }
}
