//! Hydra bosses: the AI of the `Hydra` boss pattern (Sazkara's Yedra,
//! #194).
//!
//! A hydra is a body and its heads. The body, too heavy for any blow to
//! throw back, wades slowly at the hero through reeds and water until its
//! heads can reach (once none stands, right up to the hero, to crush them),
//! its heads swaying on their long necks in a fan in front of it, towards
//! the hero. Each head is
//! a target of its own ([`HydraHead`], with its own health): it bites what
//! it touches and spits a bolt of venom at the hero now and then, in turn
//! with the others. The body can't be hurt while a head stands (it is
//! [`Invulnerable`] then), so the heads must fall first.
//!
//! A head that falls leaves a stump. The stump grows a new head, at full
//! health, after the pattern's `regrow_seconds`, unless blows worth its
//! `stump_health` land on it first: that burns it shut, and a scar is all
//! that is left. So a head cut and left alone comes back, and the body is
//! open only while no head stands. Below its enrage threshold the hydra's
//! heads spit and regrow faster. The run is won when every head is down
//! and the body falls; its heads go with it.
//!
//! Blows carry no element yet, so any blow burns a stump; fire is not told
//! apart from steel.
//!
//! Every number that matters for balance comes from the domain's
//! [`BossSpec`] and its [`HydraPattern`]; this module only adds
//! presentation.

use bevy::prelude::*;
use emberbound_core::{
    Announce, Body, ContactDamage, Dragon, GameCue, GameState, Health, HydraHead, Interpolated, Invulnerable,
    Language, Player, ScreenShake, ShotFlight, SpawnProjectile, SpriteAnim, SpriteId, SpriteLibrary, Team,
    Tuning, Velocity, YSort,
};
use emberbound_domain::bestiary::{BossKind, BossSpec, DragonPhase, HydraPattern, HydraRules};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::lexicon::{Key, fill, text};
use emberbound_domain::math;

use crate::AiStep;
use crate::hero::{HeroPos, hero_alive};
use crate::posture::{REARING_FRAME, STRIKING_FRAME, Turns};
use crate::spawning::actor_transform;

// How the heads' spit flies and how far beyond their reach the body stops
// are data: `boss_rules.hydra` in `assets/data/bestiary.ron`
// (`emberbound_domain::bestiary::HydraRules`).

const ENRAGE_SHAKE: f32 = 0.5;
/// How long the body's guard is laid on for: it is lifted by hand when
/// no head stands, so it never runs out on its own.
const GUARD_SECONDS: f32 = 1.0e6;
const HEAD_FPS: f32 = 7.0;
/// How long (seconds) a head draws back before it spits, and gapes after.
const DRAWS_BACK: f32 = 0.4;
const GAPES: f32 = 0.35;

/// What a neck carries now.
#[derive(Debug, Clone, Copy, PartialEq)]
enum NeckState {
    /// A head that bites and spits.
    Head,
    /// A cut head's stump; a new head grows from it when `left` runs out.
    Stump { left: f32 },
    /// A stump burned shut: nothing grows from it again.
    Scar,
}

/// One of a hydra's necks, and what it carries. Lives on the head's
/// entity, beside its [`HydraHead`].
#[derive(Component, Debug, Clone)]
pub(crate) struct Neck {
    /// Its place in the fan of necks, from the left.
    index: u32,
    state: NeckState,
    /// Rest left before it spits again.
    spit_in: f32,
    /// Seconds since it last spat, for the look of it.
    since_spit: f32,
}

impl Neck {
    fn new(index: u32, pattern: &HydraPattern) -> Self {
        // The heads spit in turn, the first a little after the hydra rises.
        let turn = index as f32 / pattern.heads.max(1) as f32;
        let spit_in = pattern.spit_cooldown * (1.0 + turn);
        Self { index, state: NeckState::Head, spit_in, since_spit: f32::INFINITY }
    }

    /// The frame it holds: drawn back about to spit (it spits `haste` times as
    /// fast as when calm), or gaping after; none while it only sways.
    fn deed(&self, haste: f32) -> Option<usize> {
        match self.state {
            NeckState::Head if self.since_spit < GAPES => Some(STRIKING_FRAME),
            NeckState::Head if self.spit_in < DRAWS_BACK * haste => Some(REARING_FRAME),
            _ => None,
        }
    }
}

/// A hydra body's state and clock (in seconds).
#[derive(Component, Debug, Clone)]
pub(crate) struct HydraBrain {
    spec: BossSpec,
    /// Its heads: the spec's `Hydra` pattern.
    pattern: HydraPattern,
    /// Set once health drops below the spec's enrage threshold.
    enraged: bool,
    /// Whether the body's guard is laid on (some head stands).
    guarded: bool,
    /// Time since it rose, for its heads' sway.
    clock: f32,
}

impl HydraBrain {
    pub(crate) fn new(spec: BossSpec, pattern: HydraPattern) -> Self {
        Self { spec, pattern, enraged: false, guarded: true, clock: 0.0 }
    }

    /// How much quicker its heads spit and regrow than when calm.
    fn haste(&self) -> f32 {
        if self.enraged { self.pattern.enraged_haste } else { 1.0 }
    }
}

/// The guard laid on a hydra's body while a head stands.
pub(crate) fn guard() -> Invulnerable {
    Invulnerable::seconds(GUARD_SECONDS)
}

/// Where head `index` of `count` sways, round a body at `body` (at `clock`
/// seconds since it rose), towards a hero at `hero`.
fn head_spot(
    pattern: &HydraPattern,
    rules: &HydraRules,
    index: u32,
    body: Vec2,
    hero: Vec2,
    clock: f32,
) -> Vec2 {
    let toward = (hero - body).try_normalize().unwrap_or(Vec2::X);
    let count = pattern.heads.max(1);
    let share = if count > 1 { index as f32 / (count - 1) as f32 - 0.5 } else { 0.0 };
    let sway = rules.sway * math::sin(clock * rules.sway_rate * std::f32::consts::TAU + index as f32 * 2.1);
    let angle = toward.to_angle() + pattern.neck_spread_degrees.to_radians() * share + sway;
    body + Vec2::from_angle(angle) * pattern.neck
}

/// A head on neck `index` of the hydra `hydra` (of `kind`), standing at
/// `at`: a target of its own that bites.
pub(crate) fn head(
    sprites: &SpriteLibrary,
    hydra: Entity,
    kind: BossKind,
    pattern: &HydraPattern,
    index: u32,
    at: Vec2,
) -> impl Bundle {
    (
        (HydraHead { hydra, kind }, Neck::new(index, pattern)),
        (Health::full(pattern.head_health), Team::Horde, ContactDamage::new(pattern.bite_damage)),
        (Body { radius: pattern.head_radius, walks: false }, Interpolated::default(), YSort),
        (sprites.animated(SpriteId::HydraHead, HEAD_FPS), Turns::showing(SpriteId::HydraHead)),
        actor_transform(at),
        DespawnOnExit(GameState::InRun),
    )
}

/// Spawns every head of a hydra that has just risen at `body`, fanned
/// towards the hero at `hero`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_heads(
    commands: &mut Commands,
    sprites: &SpriteLibrary,
    hydra: Entity,
    spec: &BossSpec,
    pattern: &HydraPattern,
    rules: &HydraRules,
    body: Vec2,
    hero: Vec2,
) {
    for index in 0..pattern.heads {
        let at = head_spot(pattern, rules, index, body, hero, 0.0);
        commands.spawn(head(sprites, hydra, spec.kind, pattern, index, at));
    }
}

/// The bolt a head spits at the hero from `origin`.
fn spit(pattern: &HydraPattern, rules: &HydraRules, origin: Vec2, to_hero: Vec2) -> SpawnProjectile {
    SpawnProjectile {
        team: Team::Horde,
        sprite: SpriteId::VenomSpit,
        position: origin,
        velocity: to_hero * pattern.spit_speed,
        attack: AttackProfile::flat(pattern.spit_damage, rules.spit_knockback),
        radius: rules.spit_radius,
        lifetime: rules.spit_lifetime,
        pierce: 0,
        flight: ShotFlight::Straight,
        chill: None,
        curse: None,
    }
}

type Necks<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static HydraHead,
        &'static mut Neck,
        &'static mut Transform,
        Option<&'static mut Health>,
        &'static mut Sprite,
        &'static mut SpriteAnim,
        &'static mut Turns,
    ),
    (Without<Dragon>, Without<Player>),
>;

/// Sways every head round its body towards the hero, lets the standing
/// ones spit, turns a fallen head into a stump, a stump struck down into a
/// scar, and grows a new head from a stump whose time is up. A head whose
/// body is gone goes with it.
#[allow(clippy::too_many_arguments)]
fn grow(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: HeroPos,
    sprites: Res<SpriteLibrary>,
    bodies: Query<(&Transform, &HydraBrain), With<Dragon>>,
    mut necks: Necks,
    mut projectiles: MessageWriter<SpawnProjectile>,
    mut cues: MessageWriter<GameCue>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let hero_pos = hero.translation.truncate();
    for (entity, head, mut neck, mut transform, health, mut sprite, mut anim, mut turns) in &mut necks {
        let Ok((body, brain)) = bodies.get(head.hydra) else {
            commands.entity(entity).try_despawn();
            continue;
        };
        let pattern = brain.pattern;
        let rules = &tuning.bestiary.boss_rules.hydra;
        let spot = head_spot(&pattern, rules, neck.index, body.translation.truncate(), hero_pos, brain.clock);
        transform.translation.x = spot.x;
        transform.translation.y = spot.y;
        let haste = brain.haste();
        let Some(mut health) = health else { continue };
        neck.since_spit += dt;
        neck.state = match neck.state {
            NeckState::Head if health.is_dead() => {
                *health = Health::full(pattern.stump_health);
                commands.entity(entity).try_remove::<ContactDamage>();
                sprites.switch(&mut sprite, &mut anim, SpriteId::HydraStump);
                NeckState::Stump { left: pattern.regrow_seconds }
            }
            NeckState::Head => {
                neck.spit_in -= dt * haste;
                if neck.spit_in <= 0.0
                    && let Some(to_hero) = (hero_pos - spot).try_normalize()
                {
                    projectiles.write(spit(&pattern, &tuning.bestiary.boss_rules.hydra, spot, to_hero));
                    neck.spit_in = pattern.spit_cooldown;
                    neck.since_spit = 0.0;
                }
                NeckState::Head
            }
            // Struck down while open: burned shut for good, and no longer
            // a target.
            NeckState::Stump { .. } if health.is_dead() => {
                commands.entity(entity).try_remove::<(Health, Team)>();
                sprites.switch(&mut sprite, &mut anim, SpriteId::HydraScar);
                NeckState::Scar
            }
            NeckState::Stump { left } if left <= dt * haste => {
                *health = Health::full(pattern.head_health);
                commands.entity(entity).try_insert(ContactDamage::new(pattern.bite_damage));
                sprites.switch(&mut sprite, &mut anim, SpriteId::HydraHead);
                neck.spit_in = pattern.spit_cooldown;
                cues.write(GameCue::DragonRoar);
                NeckState::Head
            }
            NeckState::Stump { left } => NeckState::Stump { left: left - dt * haste },
            NeckState::Scar => NeckState::Scar,
        };
        turns.deed = neck.deed(haste);
        // A stump and a scar are the same from every side.
        if neck.state == NeckState::Head {
            turns.face(&sprites, &mut sprite, &mut anim, hero_pos - spot, dt);
        }
    }
}

/// Enrages, wades at the hero until its heads can reach (with none
/// standing, right up to them), and lays its guard on while a head stands
/// and lifts it while none does. Sets
/// velocity only; `world` moves the body.
#[allow(clippy::too_many_arguments)]
fn act(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: HeroPos,
    language: Res<Language>,
    necks: Query<(&HydraHead, &Neck)>,
    mut bodies: Query<(Entity, &Transform, &Health, &mut HydraBrain, &mut Velocity), With<Dragon>>,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
    mut shake: ResMut<ScreenShake>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let hero_pos = hero.translation.truncate();
    let lang = language.0;
    for (hydra, transform, health, mut brain, mut velocity) in &mut bodies {
        brain.clock += dt;
        if !brain.enraged && brain.spec.phase(health.fraction()) == DragonPhase::Enraged {
            brain.enraged = true;
            announce.write(Announce {
                title: fill(lang, Key::DragonEnrages, &[&text(lang, Key::DragonName(brain.spec.kind))]),
                subtitle: fill(lang, Key::DragonDefiant, &[&text(lang, Key::DragonEpithet(brain.spec.kind))]),
            });
            shake.add(ENRAGE_SHAKE);
            cues.write(GameCue::DragonRoar);
        }

        let standing = necks.iter().any(|(head, neck)| head.hydra == hydra && neck.state == NeckState::Head);
        if standing && !brain.guarded {
            commands.entity(hydra).try_insert(guard());
        } else if !standing && brain.guarded {
            commands.entity(hydra).try_remove::<Invulnerable>();
        }
        brain.guarded = standing;

        // With a head standing it keeps where its heads reach the hero;
        // with none, it comes on to crush them under its own bulk.
        let offset = hero_pos - transform.translation.truncate();
        let slack = tuning.bestiary.boss_rules.hydra.reach_slack;
        let reach = if standing { brain.pattern.neck + brain.pattern.head_radius + slack } else { 0.0 };
        velocity.0 =
            if offset.length() > reach { offset.normalize_or_zero() * brain.spec.speed } else { Vec2::ZERO };
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(FixedUpdate, (grow, act).chain().run_if(hero_alive).in_set(AiStep::Hydra));
}

#[cfg(test)]
mod tests {
    use emberbound_domain::bestiary::{Bestiary, BossPattern};

    use super::*;
    use crate::dragon::test_support::{DT, app, shots};

    /// The shipped Hydra's body and pattern.
    fn yedra() -> (BossSpec, HydraPattern) {
        let spec = Bestiary::shipped().dragon(BossKind::Hydra);
        let BossPattern::Hydra(pattern) = spec.pattern else { panic!("Yedra is a hydra") };
        (spec, pattern)
    }

    fn hydra_app() -> App {
        app((grow, act).chain())
    }

    /// Spawns Yedra at `position` with every head, the hero at the origin.
    /// Its heads are quiet unless a test says otherwise.
    fn spawn_hydra(app: &mut App, position: Vec2) -> (Entity, Vec<Entity>) {
        let (spec, pattern) = yedra();
        let body = app
            .world_mut()
            .spawn((
                Dragon { kind: spec.kind, xp_reward: spec.xp_reward },
                Transform::from_translation(position.extend(0.0)),
                Health::full(spec.max_health),
                Velocity::default(),
                HydraBrain::new(spec, pattern),
                guard(),
            ))
            .id();
        let heads: Vec<_> = (0..pattern.heads)
            .map(|index| {
                let at = head_spot(&pattern, &HydraRules::default(), index, position, Vec2::ZERO, 0.0);
                let bundle =
                    head(app.world().resource::<SpriteLibrary>(), body, spec.kind, &pattern, index, at);
                let head = app.world_mut().spawn(bundle).id();
                app.world_mut().get_mut::<Neck>(head).unwrap().spit_in = 100.0;
                head
            })
            .collect();
        (body, heads)
    }

    fn state(app: &App, head: Entity) -> NeckState {
        app.world().get::<Neck>(head).unwrap().state
    }

    fn position(app: &App, entity: Entity) -> Vec2 {
        app.world().get::<Transform>(entity).unwrap().translation.truncate()
    }

    fn guarded(app: &App, body: Entity) -> bool {
        app.world().get::<Invulnerable>(body).is_some()
    }

    /// Fells a head or a stump, as a blow through `combat` would.
    fn fell(app: &mut App, head: Entity) {
        let mut health = app.world_mut().get_mut::<Health>(head).unwrap();
        let left = health.current();
        health.damage(left);
    }

    #[test]
    fn its_heads_sway_round_the_body_towards_the_hero() {
        let mut app = hydra_app();
        let (_, pattern) = yedra();
        let at = Vec2::new(100.0, 0.0);
        let (body, heads) = spawn_hydra(&mut app, at);
        app.update();
        for &head in &heads {
            let spot = position(&app, head);
            assert!((spot.distance(at) - pattern.neck).abs() < 1e-3, "on its neck: {spot}");
            assert!(spot.x < at.x, "towards the hero: {spot}");
        }
        let spread = position(&app, heads[0]).distance(position(&app, heads[2]));
        assert!(spread > pattern.head_radius * 2.0, "fanned out: {spread}");
        let velocity = app.world().get::<Velocity>(body).unwrap().0;
        assert!(velocity.x < 0.0 && velocity.y.abs() < 1e-3, "it wades at the hero: {velocity}");
    }

    #[test]
    fn it_stops_where_its_heads_reach_the_hero() {
        let mut app = hydra_app();
        let (body, _) = spawn_hydra(&mut app, Vec2::new(20.0, 0.0));
        app.update();
        assert_eq!(app.world().get::<Velocity>(body).unwrap().0, Vec2::ZERO);
    }

    #[test]
    fn its_heads_spit_at_the_hero_in_turn() {
        let mut app = hydra_app();
        let (_, pattern) = yedra();
        let (_, heads) = spawn_hydra(&mut app, Vec2::new(0.0, 60.0));
        app.world_mut().get_mut::<Neck>(heads[1]).unwrap().spit_in = 0.0;
        app.update();
        let spat = shots(&mut app);
        assert_eq!(spat.len(), 1, "one head spat");
        assert_eq!(spat[0].team, Team::Horde);
        assert_eq!(spat[0].attack.damage, pattern.spit_damage);
        assert!(spat[0].velocity.normalize().distance(-spat[0].position.normalize()) < 0.05, "at the hero");
        for _ in 0..((pattern.spit_cooldown / DT) as usize - 2) {
            app.update();
            assert!(shots(&mut app).is_empty(), "one bolt every spit_cooldown");
        }
        // Fresh heads take turns: each waits a little longer than the last.
        let (_, pattern) = yedra();
        let waits: Vec<_> = (0..pattern.heads).map(|i| Neck::new(i, &pattern).spit_in).collect();
        assert!(waits.windows(2).all(|pair| pair[0] < pair[1]), "{waits:?}");
    }

    /// The body and its heads turn to the hero; a head draws back before it
    /// spits and gapes as it does; and its stump, the same from every
    /// side, keeps to its own frames.
    #[test]
    fn its_heads_turn_draw_back_and_gape() {
        use crate::posture::face_hero;
        use emberbound_core::{Facing, ViewAngle, facing_toward};

        let mut app = app((grow, act, face_hero).chain());
        let (body, heads) = spawn_hydra(&mut app, Vec2::new(0.0, 60.0));
        let library = app.world().resource::<SpriteLibrary>();
        let per = |id| library.frames(id) / library.facings(id);
        let (body_per, head_per) = (per(SpriteId::Hydra), per(SpriteId::HydraHead));
        assert_eq!((REARING_FRAME, STRIKING_FRAME), (library.cycle(SpriteId::HydraHead), head_per - 1));
        let stump_frames = library.frames(SpriteId::HydraStump);
        let look = library.animated(SpriteId::Hydra, 6.0);
        let turns = Turns::of(SpriteId::Hydra, library).expect("drawn from every side");
        app.world_mut().entity_mut(body).insert((look, turns, Facing::default()));
        let index = |app: &App, entity: Entity| {
            let sprite = app.world().get::<Sprite>(entity).unwrap();
            assert!(!sprite.flip_x);
            sprite.texture_atlas.as_ref().unwrap().index
        };
        let side =
            |app: &App, entity: Entity| facing_toward(ViewAngle::get().to_screen(-position(app, entity)));
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(index(&app, body) / body_per, side(&app, body), "the body looks at the hero");
        // A head lags a facing at most, as it sways.
        let head = heads[1];
        let off = (index(&app, head) / head_per).abs_diff(side(&app, head));
        assert!(off.min(8 - off) <= 1 && index(&app, head) % head_per < REARING_FRAME);

        app.world_mut().get_mut::<Neck>(head).unwrap().spit_in = DRAWS_BACK * 0.9;
        app.update();
        assert_eq!(index(&app, head) % head_per, REARING_FRAME, "drawn back");
        while shots(&mut app).is_empty() {
            assert_eq!(index(&app, head) % head_per, REARING_FRAME);
            app.update();
        }
        assert_eq!(index(&app, head) % head_per, STRIKING_FRAME, "gaping as it spits");
        for _ in 0..(GAPES / DT) as usize + 2 {
            app.update();
        }
        assert!(index(&app, head) % head_per < REARING_FRAME, "and it sways on");

        fell(&mut app, head);
        for _ in 0..5 {
            app.update();
            assert!(index(&app, head) < stump_frames, "a stump's own frames");
        }
    }

    #[test]
    fn the_body_cannot_be_hurt_while_a_head_stands() {
        let mut app = hydra_app();
        let (body, heads) = spawn_hydra(&mut app, Vec2::new(60.0, 0.0));
        app.update();
        assert!(guarded(&app, body));
        for &head in &heads[..2] {
            fell(&mut app, head);
        }
        app.update();
        assert!(guarded(&app, body), "one head still stands");
        fell(&mut app, heads[2]);
        app.update();
        assert!(heads.iter().all(|&head| matches!(state(&app, head), NeckState::Stump { .. })));
        assert!(!guarded(&app, body), "every head is down: the body is open");
    }

    #[test]
    fn a_cut_head_grows_back_unless_its_stump_is_burned() {
        let mut app = hydra_app();
        let (_, pattern) = yedra();
        let (body, heads) = spawn_hydra(&mut app, Vec2::new(60.0, 0.0));
        fell(&mut app, heads[0]);
        fell(&mut app, heads[1]);
        app.update();
        for &head in &heads[..2] {
            assert!(matches!(state(&app, head), NeckState::Stump { .. }));
            assert_eq!(app.world().get::<Health>(head).unwrap().current(), pattern.stump_health);
            assert!(app.world().get::<ContactDamage>(head).is_none(), "a stump does not bite");
        }
        // The second stump is struck down: burned shut, and no longer a target.
        fell(&mut app, heads[1]);
        app.update();
        assert_eq!(state(&app, heads[1]), NeckState::Scar);
        assert!(app.world().get::<Health>(heads[1]).is_none() && app.world().get::<Team>(heads[1]).is_none());

        let frames = (pattern.regrow_seconds / DT).ceil() as usize;
        for _ in 0..frames - 2 {
            app.update();
            assert!(matches!(state(&app, heads[0]), NeckState::Stump { .. }), "too soon");
        }
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(state(&app, heads[0]), NeckState::Head, "the first grew back");
        assert_eq!(app.world().get::<Health>(heads[0]).unwrap().current(), pattern.head_health);
        assert!(app.world().get::<ContactDamage>(heads[0]).is_some(), "and bites again");
        assert_eq!(state(&app, heads[1]), NeckState::Scar, "the burned one never does");
        assert!(guarded(&app, body));
    }

    #[test]
    fn an_enraged_hydra_regrows_faster_and_says_so_once() {
        let mut app = hydra_app();
        let (spec, pattern) = yedra();
        let (body, heads) = spawn_hydra(&mut app, Vec2::new(60.0, 0.0));
        let wound = spec.max_health * (1.0 - spec.enrage_below) + 1.0;
        app.world_mut().get_mut::<Health>(body).unwrap().damage(wound);
        fell(&mut app, heads[0]);
        app.update();
        assert_eq!(app.world_mut().resource_mut::<Messages<Announce>>().drain().count(), 1);
        let frames = (pattern.regrow_seconds / pattern.enraged_haste / DT).ceil() as usize + 1;
        for _ in 0..frames {
            app.update();
        }
        assert_eq!(state(&app, heads[0]), NeckState::Head);
        assert_eq!(app.world_mut().resource_mut::<Messages<Announce>>().drain().count(), 0);
    }

    #[test]
    fn its_heads_go_with_its_body() {
        let mut app = hydra_app();
        let (body, heads) = spawn_hydra(&mut app, Vec2::new(60.0, 0.0));
        app.update();
        app.world_mut().despawn(body);
        app.update();
        assert!(heads.iter().all(|&head| app.world().get_entity(head).is_err()));
    }
}
