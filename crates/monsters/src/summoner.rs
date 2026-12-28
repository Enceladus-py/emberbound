//! Summoner bosses: the AI of the `Summoner` boss pattern (Sazkara's Bog
//! witch and Leech mother, #194; Buzkar's Frost shaman, #192, whose ice
//! walls are `ice_wall`'s).
//!
//! A summoner keeps its distance: it backs away from a hero who comes too
//! close, drifts in towards one who strays far, and between the two circles
//! the hero, wading through reeds and water rather than around them. It
//! throws fans of bolts at the hero, and when its rest is over it stands
//! still and chants (it rears up, swells and shrinks), then raises lesser
//! monsters round itself, its two kinds in turn, so long as fewer than its
//! cap of the ones it raised itself are alive (another summoner's count
//! against that one's cap); pack hunters it raises together (the shaman's
//! snow wolves) hunt as one pack. What it raises is marked [`Raised`]: it
//! gives no embers and counts as no kill or hunt, so the fight can't be
//! farmed. Below its enrage threshold it does all of it faster and raises
//! more at a time. A summoner with fog ([`Fog`], given at spawn) veils the
//! valley while it lives; one that feeds on leeches heals for each leech
//! clinging to the hero, up to its `feed_cap` of them.
//!
//! A summoner with `portals` (Kulzar's Imp lord, #195) opens a ring of
//! them round the hero when it arrives, and every so often, while it
//! drifts, steps into one and out of another: the one (not the one it
//! stands at) whose distance to the hero is closest to the distance it
//! keeps. A hero who leaves the ring far behind finds it torn open again
//! round them. Its portals close when it falls.
//!
//! Every number that matters for balance comes from the domain's
//! [`BossSpec`] and its [`SummonerPattern`]; this module only adds
//! presentation.

use emberbound_domain::math;
use std::f32::consts::TAU;

use bevy::prelude::*;
use emberbound_core::{
    Announce, Dragon, FxKind, FxRequest, GameCue, GameState, Health, Language, Raised, ScreenShake,
    ShotFlight, SpawnProjectile, SpriteId, SpriteLibrary, Team, Tuning, Velocity, layer,
};
use emberbound_domain::bestiary::{
    BossKind, BossSpec, DragonPhase, MonsterSpec, SummonerPattern, SummonerRules,
};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::lexicon::{Key, fill, text};

use crate::AiStep;
use crate::ai::Latcher;
use crate::director::RunDirector;
use crate::hero::{HeroPos, hero_alive};
use crate::posture::{REARING_FRAME, STRIKING_FRAME, Turns};
use crate::spawning::Spawner;

// How the bolts fly, how a summoner keeps its distance, where the raised
// come up and when the hero has left its portals behind are data:
// `boss_rules.summoner` in `assets/data/bestiary.ron`
// (`emberbound_domain::bestiary::SummonerRules`).

const ENRAGE_SHAKE: f32 = 0.5;
/// How far round a raising spot its dust is scattered.
const RAISE_DUST: f32 = 4.0;
/// While chanting, the body swells and shrinks by this share, this many
/// times a second.
const CHANT_SWELL: f32 = 0.08;
const CHANT_PULSE: f32 = 6.0;
/// How long (seconds) it holds the pose of its call after a chant.
const CALLS: f32 = 0.4;
/// A portal lies on the ground, under everything standing on it.
const PORTAL_Z: f32 = layer::SHADOW + 0.3;
const PORTAL_FPS: f32 = 6.0;
/// How large a portal is drawn, against its 16-pixel sprite.
const PORTAL_SCALE: f32 = 2.0;
/// How far round a portal its smoke is scattered when the summoner steps
/// through.
const PORTAL_SMOKE: f32 = 8.0;

/// What a summoner is doing right now.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Action {
    /// Keeping its distance and throwing bolts, resting until it may
    /// raise again.
    Drift,
    /// Standing still and chanting; raises when `left` runs out.
    Chant { left: f32 },
}

/// A summoner's state machine and timers (all in seconds).
#[derive(Component, Debug, Clone)]
pub(crate) struct SummonerBrain {
    spec: BossSpec,
    /// How it raises and throws: the spec's `Summoner` pattern.
    pattern: SummonerPattern,
    action: Action,
    /// Set once health drops below the spec's enrage threshold.
    enraged: bool,
    /// Rest left before the next chant may start, and before the next fan
    /// of bolts.
    raise_in: f32,
    bolt_in: f32,
    /// Monsters to raise this step (set when a chant ends).
    to_raise: u32,
    /// Which of its two kinds it raises next.
    next_kind: usize,
    /// How long it has chanted, for the swell.
    chanted: f32,
    /// Seconds since a chant of its ended, for the pose of its call.
    since_call: f32,
    /// Seconds left before it next steps through a portal, if it has them.
    hop_in: f32,
}

impl SummonerBrain {
    pub(crate) fn new(spec: BossSpec, pattern: SummonerPattern) -> Self {
        Self {
            spec,
            pattern,
            action: Action::Drift,
            enraged: false,
            // The first raising comes soon after it arrives.
            raise_in: pattern.raise_cooldown * 0.5,
            bolt_in: pattern.bolt_cooldown,
            to_raise: 0,
            next_kind: 0,
            chanted: 0.0,
            since_call: f32::MAX,
            hop_in: pattern.portals.map_or(0.0, |portals| portals.every),
        }
    }

    /// How much quicker it is than when calm: 1.0, or its enraged haste.
    fn haste(&self) -> f32 {
        if self.enraged { self.pattern.enraged_haste } else { 1.0 }
    }

    /// Monsters raised at a time.
    fn raise_count(&self) -> u32 {
        if self.enraged { self.pattern.enraged_raise_count } else { self.pattern.raise_count }
    }
}

/// What a summoner throws: the Bog witch venom, the Frost shaman ice
/// shards, the Imp lord fire, the Leech mother black marsh water.
fn bolt_of(kind: BossKind) -> SpriteId {
    match kind {
        BossKind::BogWitch => SpriteId::VenomSpit,
        BossKind::FrostShaman => SpriteId::IceShard,
        BossKind::ImpLord => SpriteId::Firebolt,
        _ => SpriteId::MireDrop,
    }
}

/// A fan of bolts from `origin`, centred on `to_hero`.
fn throw(
    spec: &BossSpec,
    pattern: &SummonerPattern,
    rules: &SummonerRules,
    origin: Vec2,
    to_hero: Vec2,
    projectiles: &mut MessageWriter<SpawnProjectile>,
) {
    let count = pattern.bolts.max(1);
    let spread = pattern.bolt_spread_degrees.to_radians();
    let step = if count > 1 { spread / (count - 1) as f32 } else { 0.0 };
    let first = to_hero.to_angle() - step * (count - 1) as f32 * 0.5;
    let attack = AttackProfile::flat(pattern.bolt_damage, rules.bolt_knockback);
    projectiles.write_batch((0..count).map(|i| {
        let heading = Vec2::from_angle(first + step * i as f32);
        SpawnProjectile {
            team: Team::Horde,
            sprite: bolt_of(spec.kind),
            position: origin + heading * spec.radius * 0.5,
            velocity: heading * pattern.bolt_speed,
            attack,
            radius: rules.bolt_radius,
            lifetime: rules.bolt_lifetime,
            pierce: 0,
            flight: ShotFlight::Straight,
            chill: None,
            curse: None,
        }
    }));
}

/// Enrages, keeps its distance, throws bolts and chants. Sets velocity
/// only; `world` moves the summoner.
#[allow(clippy::too_many_arguments)]
fn act(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: HeroPos,
    language: Res<Language>,
    raised: Query<&Raised>,
    mut summoners: Query<(Entity, &Transform, &Health, &mut SummonerBrain, &mut Velocity), With<Dragon>>,
    mut projectiles: MessageWriter<SpawnProjectile>,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
    mut shake: ResMut<ScreenShake>,
) {
    let dt = time.delta_secs();
    let rules = &tuning.bestiary.boss_rules.summoner;
    let hero_pos = hero.translation.truncate();
    let lang = language.0;
    for (summoner, transform, health, mut brain, mut velocity) in &mut summoners {
        // Only the ones it raised itself count against its cap.
        let alive = raised.iter().filter(|raised| raised.by == summoner).count() as u32;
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

        brain.action = match brain.action {
            Action::Drift => {
                brain.raise_in -= dt * haste;
                brain.bolt_in -= dt * haste;
                if brain.bolt_in <= 0.0 && to_hero != Vec2::ZERO {
                    throw(&brain.spec, &pattern, rules, position, to_hero, &mut projectiles);
                    brain.bolt_in = pattern.bolt_cooldown;
                }
                if brain.raise_in <= 0.0 && alive < pattern.minion_cap {
                    velocity.0 = Vec2::ZERO;
                    brain.chanted = 0.0;
                    Action::Chant { left: pattern.raise_windup / haste }
                } else {
                    let speed = brain.spec.speed * haste;
                    velocity.0 = if distance < pattern.keep_away - rules.keep_slack {
                        -to_hero * speed
                    } else if distance > pattern.keep_away + rules.keep_slack {
                        to_hero * speed
                    } else {
                        to_hero.perp() * speed * rules.circle_pace
                    };
                    Action::Drift
                }
            }
            Action::Chant { left } if left <= dt => {
                velocity.0 = Vec2::ZERO;
                // Never past its cap, counting the ones alive now.
                brain.to_raise = brain.raise_count().min(pattern.minion_cap.saturating_sub(alive));
                brain.raise_in = pattern.raise_cooldown;
                brain.since_call = 0.0;
                Action::Drift
            }
            Action::Chant { left } => {
                velocity.0 = Vec2::ZERO;
                brain.chanted += dt;
                Action::Chant { left: left - dt }
            }
        };
    }
}

/// Raises the monsters a chant has called for, round the summoner, its
/// two kinds in turn. One with no room near it is skipped. The pack
/// hunters raised at once hunt as one pack, starting from the summoner's
/// side of the hero.
fn raise(
    director: Res<RunDirector>,
    hero: HeroPos,
    mut summoners: Query<(Entity, &Transform, &mut SummonerBrain), With<Dragon>>,
    mut fx: MessageWriter<FxRequest>,
    mut spawner: Spawner,
) {
    for (summoner, transform, mut brain) in &mut summoners {
        if brain.to_raise == 0 {
            continue;
        }
        let lair = transform.translation.truncate();
        let mut packs: Vec<(MonsterSpec, Vec<Entity>)> = Vec::new();
        for _ in 0..std::mem::take(&mut brain.to_raise) {
            let kind = brain.pattern.raises[brain.next_kind];
            brain.next_kind = (brain.next_kind + 1) % brain.pattern.raises.len();
            let spec = spawner.tuning.bestiary.monster(kind, director.difficulty());
            let walks = !spec.flies;
            let SummonerRules { raise_ring, raise_ring_wide, .. } =
                spawner.tuning.bestiary.boss_rules.summoner;
            let spot = spawner
                .spot_around(lair, raise_ring, spec.radius, walks)
                .or_else(|| spawner.spot_around(lair, raise_ring_wide, spec.radius, walks));
            let Some(spot) = spot else { continue };
            let raised = spawner.spawn_monster(&spec, spot);
            spawner.commands.entity(raised).insert(Raised { by: summoner });
            fx.write(FxRequest { kind: FxKind::DeathPuff, position: spot, spread: RAISE_DUST, to: None });
            if spec.behavior.pack_size().is_some() {
                match packs.iter_mut().find(|(pack, _)| pack.kind == kind) {
                    Some((_, members)) => members.push(raised),
                    None => packs.push((spec, vec![raised])),
                }
            }
        }
        let facing = (lair - hero.translation.truncate()).to_angle();
        for (spec, members) in packs {
            spawner.form_pack(&spec, &members, facing);
        }
    }
}

/// A summoner that feeds on leeches heals for each one clinging to the
/// hero, counting at most its `feed_cap`, so leeches of the waves can't
/// keep it alive for ever.
fn feed(
    time: Res<Time>,
    leeches: Query<&Latcher>,
    mut summoners: Query<(&SummonerBrain, &mut Health), With<Dragon>>,
) {
    let latched = leeches.iter().filter(|latcher| latcher.latched()).count();
    if latched == 0 {
        return;
    }
    for (brain, mut health) in &mut summoners {
        let fed = latched.min(brain.pattern.feed_cap as usize);
        let amount = brain.pattern.heal_per_latched * fed as f32 * time.delta_secs();
        if amount > 0.0 && !health.is_dead() && health.current() < health.max() {
            health.heal(amount);
        }
    }
}

/// One of a summoner's portals.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct ImpPortal {
    owner: Entity,
}

/// Opens `count` portals evenly round `centre`, `ring` from it, the first
/// on the side of `towards`.
fn open_portals(
    commands: &mut Commands,
    sprites: &SpriteLibrary,
    owner: Entity,
    count: u32,
    ring: f32,
    centre: Vec2,
    towards: Vec2,
) {
    let first = (towards - centre).normalize_or(Vec2::X).to_angle();
    let count = count.max(1);
    for index in 0..count {
        let at = centre + Vec2::from_angle(first + TAU * index as f32 / count as f32) * ring;
        commands.spawn((
            ImpPortal { owner },
            sprites.animated(SpriteId::ImpPortal, PORTAL_FPS),
            Transform::from_translation(at.extend(PORTAL_Z)).with_scale(Vec3::new(
                PORTAL_SCALE,
                PORTAL_SCALE,
                1.0,
            )),
            DespawnOnExit(GameState::InRun),
        ));
    }
}

/// Opens a summoner's portals round the hero (when it has none, or the
/// hero has left them far behind), steps it through one when its rest is
/// over, and closes the portals of one that has fallen.
fn portals(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: HeroPos,
    sprites: Res<SpriteLibrary>,
    mut summoners: Query<(Entity, &mut Transform, &mut SummonerBrain), With<Dragon>>,
    gates: Query<(Entity, &ImpPortal, &Transform), Without<Dragon>>,
    mut fx: MessageWriter<FxRequest>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let hero_pos = hero.translation.truncate();
    for (entity, portal, _) in &gates {
        if !summoners.contains(portal.owner) {
            commands.entity(entity).try_despawn();
        }
    }
    for (summoner, mut transform, mut brain) in &mut summoners {
        let Some(pattern) = brain.pattern.portals else { continue };
        let position = transform.translation.truncate();
        let own: Vec<(Entity, Vec2)> = gates
            .iter()
            .filter(|(_, portal, _)| portal.owner == summoner)
            .map(|(entity, _, at)| (entity, at.translation.truncate()))
            .collect();
        let far = tuning.bestiary.boss_rules.summoner.portal_left_behind;
        let left_behind = own.iter().all(|(_, at)| at.distance(hero_pos) > pattern.ring * far);
        if own.is_empty() || left_behind {
            for (entity, _) in &own {
                commands.entity(*entity).try_despawn();
            }
            open_portals(&mut commands, &sprites, summoner, pattern.count, pattern.ring, hero_pos, position);
            continue;
        }
        if brain.action != Action::Drift {
            continue;
        }
        brain.hop_in -= dt * brain.haste();
        if brain.hop_in > 0.0 {
            continue;
        }
        brain.hop_in = pattern.every;
        // Not the portal it stands at: the one nearest it.
        let here = own
            .iter()
            .map(|(_, at)| *at)
            .min_by(|a, b| a.distance(position).total_cmp(&b.distance(position)));
        let keep_away = brain.pattern.keep_away;
        let fit = |at: &Vec2| (at.distance(hero_pos) - keep_away).abs();
        let Some(to) = own
            .iter()
            .map(|(_, at)| *at)
            .filter(|at| Some(*at) != here)
            .min_by(|a, b| fit(a).total_cmp(&fit(b)).then(a.x.total_cmp(&b.x)).then(a.y.total_cmp(&b.y)))
        else {
            continue;
        };
        fx.write(FxRequest { kind: FxKind::DeathPuff, position, spread: PORTAL_SMOKE, to: None });
        fx.write(FxRequest { kind: FxKind::DeathPuff, position: to, spread: PORTAL_SMOKE, to: None });
        transform.translation.x = to.x;
        transform.translation.y = to.y;
    }
}

/// Shows a chant: the body swells and shrinks (through its scale, never
/// its tint, which belongs to the hit flash).
fn telegraph(mut summoners: Query<(&SummonerBrain, &mut Transform), With<Dragon>>) {
    for (brain, mut transform) in &mut summoners {
        let scale = match brain.action {
            Action::Chant { .. } => {
                let swell =
                    1.0 + CHANT_SWELL * math::sin(brain.chanted * CHANT_PULSE * std::f32::consts::TAU);
                Vec3::new(swell, swell, 1.0)
            }
            Action::Drift => Vec3::ONE,
        };
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

/// Rears up while it chants, and calls as the chant ends.
fn pose(time: Res<Time>, mut summoners: Query<(&mut SummonerBrain, &mut Turns), With<Dragon>>) {
    for (mut brain, mut turns) in &mut summoners {
        let calls = brain.since_call < CALLS;
        brain.since_call += time.delta_secs();
        turns.deed = match brain.action {
            Action::Chant { .. } => Some(REARING_FRAME),
            Action::Drift => calls.then_some(STRIKING_FRAME),
        };
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (act, raise, portals, feed, telegraph, pose).chain().run_if(hero_alive).in_set(AiStep::Summoner),
    );
}

#[cfg(test)]
mod tests {
    use emberbound_core::Monster;
    use emberbound_domain::bestiary::{Bestiary, BossPattern, MonsterKind};

    use super::*;
    use crate::dragon::test_support::{DT, app, shots};

    /// The shipped boss's body and summoner pattern.
    fn summoner(kind: BossKind) -> (BossSpec, SummonerPattern) {
        let spec = Bestiary::shipped().dragon(kind);
        let BossPattern::Summoner(pattern) = spec.pattern else { panic!("{kind:?} is a summoner") };
        (spec, pattern)
    }

    /// An app running the summoner's systems, with a hero at the origin.
    fn summoner_app() -> App {
        app((act, raise, feed, telegraph).chain())
    }

    /// Spawns a `kind` at `position`, whose brain `setup` adjusts. It
    /// neither raises nor throws unless a test says otherwise.
    fn spawn(
        app: &mut App,
        kind: BossKind,
        position: Vec2,
        setup: impl FnOnce(&mut SummonerBrain),
    ) -> Entity {
        let (spec, pattern) = summoner(kind);
        let mut brain = SummonerBrain::new(spec, pattern);
        brain.raise_in = 100.0;
        brain.bolt_in = 100.0;
        setup(&mut brain);
        app.world_mut()
            .spawn((
                Dragon { kind, xp_reward: spec.xp_reward },
                Transform::from_translation(position.extend(0.0)),
                Health::full(spec.max_health),
                Velocity::default(),
                brain,
            ))
            .id()
    }

    fn brain(app: &App, boss: Entity) -> SummonerBrain {
        app.world().get::<SummonerBrain>(boss).unwrap().clone()
    }

    fn velocity(app: &App, boss: Entity) -> Vec2 {
        app.world().get::<Velocity>(boss).unwrap().0
    }

    /// The lesser monsters alive, and how many of them were raised.
    fn minions(app: &mut App) -> (Vec<MonsterKind>, usize) {
        let world = app.world_mut();
        let mut kinds: Vec<_> = world.query::<&Monster>().iter(world).map(|monster| monster.kind).collect();
        kinds.sort_by_key(|kind| format!("{kind:?}"));
        let raised = world.query_filtered::<(), With<Raised>>().iter(world).count();
        (kinds, raised)
    }

    /// How many alive were raised by `boss`.
    fn raised_by(app: &mut App, boss: Entity) -> usize {
        let world = app.world_mut();
        world.query::<&Raised>().iter(world).filter(|raised| raised.by == boss).count()
    }

    fn portal_spots(app: &mut App) -> Vec<Vec2> {
        let world = app.world_mut();
        world
            .query::<(&ImpPortal, &Transform)>()
            .iter(world)
            .map(|(_, at)| at.translation.truncate())
            .collect()
    }

    /// Kulzar's Imp lord (#195) tears a ring of portals open round the
    /// hero, steps through them (never back into the one it stands at),
    /// opens them again round a hero who left them far behind, and its
    /// portals close when it falls.
    #[test]
    fn the_imp_lord_steps_between_its_portals_round_the_hero() {
        let mut app = app((act, portals).chain());
        let (_, pattern) = summoner(BossKind::ImpLord);
        let gates = pattern.portals.expect("the Imp lord opens portals");
        let lord = spawn(&mut app, BossKind::ImpLord, Vec2::new(pattern.keep_away, 0.0), |_| {});
        app.update();
        app.update();
        let spots = portal_spots(&mut app);
        assert_eq!(spots.len(), gates.count as usize);
        for spot in &spots {
            assert!((spot.length() - gates.ring).abs() < 1e-3, "on the ring round the hero: {spot}");
        }
        let mut hops = Vec::new();
        let mut at = app.world().get::<Transform>(lord).unwrap().translation.truncate();
        for _ in 0..((gates.every * 2.5) / DT) as usize {
            app.update();
            let now = app.world().get::<Transform>(lord).unwrap().translation.truncate();
            if now.distance(at) > 1.0 {
                assert!(spots.iter().any(|spot| spot.distance(now) < 1e-3), "out of a portal: {now}");
                hops.push(now);
                at = now;
            }
        }
        assert_eq!(hops.len(), 2, "a hop every {} s: {hops:?}", gates.every);
        assert_ne!(hops[0], hops[1], "never back into the portal it stands at");

        // The hero runs far off: the ring opens again round them.
        let far = Vec2::new(gates.ring * 5.0, 0.0);
        let mut hero = app.world_mut().query_filtered::<&mut Transform, With<emberbound_core::Player>>();
        hero.single_mut(app.world_mut()).unwrap().translation = far.extend(0.0);
        app.update();
        app.update();
        let spots = portal_spots(&mut app);
        assert_eq!(spots.len(), gates.count as usize);
        assert!(spots.iter().all(|spot| (spot.distance(far) - gates.ring).abs() < 1e-3), "{spots:?}");

        app.world_mut().despawn(lord);
        app.update();
        app.update();
        assert!(portal_spots(&mut app).is_empty(), "its portals close when it falls");
    }

    #[test]
    fn a_summoner_keeps_its_distance() {
        let (_, pattern) = summoner(BossKind::BogWitch);
        for (distance, expected) in [
            (pattern.keep_away * 0.4, Vec2::X),
            (pattern.keep_away * 2.0, Vec2::NEG_X),
            (pattern.keep_away, Vec2::NEG_Y),
        ] {
            let mut app = summoner_app();
            let boss = spawn(&mut app, BossKind::BogWitch, Vec2::new(distance, 0.0), |_| {});
            app.update();
            let heading = velocity(&app, boss).normalize();
            assert!(heading.distance(expected) < 1e-4, "at {distance}: {heading}, not {expected}");
        }
    }

    #[test]
    fn a_summoner_throws_fans_of_bolts_at_the_hero() {
        let mut app = summoner_app();
        let (_, pattern) = summoner(BossKind::BogWitch);
        spawn(&mut app, BossKind::BogWitch, Vec2::new(0.0, pattern.keep_away), |brain| brain.bolt_in = 0.0);
        app.update();
        let fan = shots(&mut app);
        assert_eq!(fan.len(), pattern.bolts as usize);
        assert!(fan.iter().all(|bolt| bolt.team == Team::Horde && bolt.attack.damage == pattern.bolt_damage));
        assert!(fan.iter().all(|bolt| bolt.sprite == SpriteId::VenomSpit), "the witch throws venom");
        let aim: Vec2 = fan.iter().map(|bolt| bolt.velocity.normalize()).sum::<Vec2>().normalize();
        assert!(aim.distance(Vec2::NEG_Y) < 1e-3, "centred on the hero: {aim}");
        let frames = (pattern.bolt_cooldown / DT).ceil() as usize;
        for _ in 0..frames - 2 {
            app.update();
            assert!(shots(&mut app).is_empty(), "one fan every bolt_cooldown");
        }
    }

    #[test]
    fn a_chant_raises_its_kinds_in_turn_up_to_its_cap() {
        let mut app = summoner_app();
        let (_, pattern) = summoner(BossKind::BogWitch);
        let boss = spawn(&mut app, BossKind::BogWitch, Vec2::new(pattern.keep_away, 0.0), |brain| {
            brain.raise_in = 0.0
        });
        app.update();
        assert!(matches!(brain(&app, boss).action, Action::Chant { .. }), "it chants first");
        assert_eq!(velocity(&app, boss), Vec2::ZERO, "standing still");
        assert_eq!(minions(&mut app).1, 0, "nothing raised before the chant ends");
        let mut frames = 0;
        while matches!(brain(&app, boss).action, Action::Chant { .. }) {
            app.update();
            frames += 1;
            assert!(frames < 100, "the chant never ends");
        }
        assert!((frames as f32 * DT - pattern.raise_windup).abs() <= DT * 1.5, "chanted {frames} frames");
        app.update();
        let (kinds, raised) = minions(&mut app);
        assert_eq!(raised, kinds.len());
        assert_eq!(raised, pattern.raise_count as usize, "{kinds:?}");
        assert_eq!(raised_by(&mut app, boss), raised, "each tagged with the one that raised it");
        assert!(kinds.contains(&MonsterKind::BogToad) && kinds.contains(&MonsterKind::Leech), "{kinds:?}");

        // At its cap, it chants no more.
        while raised_by(&mut app, boss) < pattern.minion_cap as usize {
            app.world_mut().spawn((Raised { by: boss }, Transform::default()));
        }
        app.world_mut().get_mut::<SummonerBrain>(boss).unwrap().raise_in = 0.0;
        for _ in 0..40 {
            app.update();
            assert_eq!(brain(&app, boss).action, Action::Drift, "no chant at the cap");
        }
    }

    /// Every summoner turns to the hero, never flips, rears up while it
    /// chants, calls as the chant ends, and drifts on.
    #[test]
    fn it_turns_rears_up_and_calls() {
        use crate::posture::face_hero;
        use emberbound_core::{Facing, SpriteAnim, boss_sprite, facing_toward};

        for kind in [
            BossKind::FrostShaman,
            BossKind::BogWitch,
            BossKind::LeechMother,
            BossKind::ImpLord,
            BossKind::GoblinKing,
            BossKind::CinderCaller,
        ] {
            let mut app = app((act, pose, face_hero).chain());
            let (_, pattern) = summoner(kind);
            let boss = spawn(&mut app, kind, Vec2::new(pattern.keep_away, 0.0), |_| {});
            let id = boss_sprite(kind);
            let library = app.world().resource::<SpriteLibrary>();
            let per = library.frames(id) / library.facings(id);
            assert_eq!((REARING_FRAME, STRIKING_FRAME), (library.cycle(id), per - 1), "{kind:?}");
            let look = library.animated(id, 6.0);
            let turns = Turns::of(id, library).expect("drawn from every side");
            app.world_mut().entity_mut(boss).insert((look, turns, Facing::default()));
            let shown = |app: &App| {
                let sprite = app.world().get::<Sprite>(boss).unwrap();
                assert!(!sprite.flip_x, "{kind:?}");
                let index = sprite.texture_atlas.as_ref().unwrap().index;
                (index / per, index % per)
            };
            let to_hero = facing_toward(emberbound_core::ViewAngle::get().to_screen(Vec2::NEG_X));

            app.update();
            let (side, frame) = shown(&app);
            assert!(side == to_hero && frame < REARING_FRAME, "{kind:?} drifts, looking at the hero");
            app.world_mut().get_mut::<SummonerBrain>(boss).unwrap().action = Action::Chant { left: DT * 2.5 };
            app.update();
            assert_eq!(shown(&app), (to_hero, REARING_FRAME), "{kind:?}");
            assert!(app.world().get::<SpriteAnim>(boss).unwrap().held);
            for _ in 0..2 {
                app.update();
            }
            assert_eq!(shown(&app).1, STRIKING_FRAME, "{kind:?} calls as the chant ends");
            for _ in 0..(CALLS / DT) as usize + 2 {
                app.update();
            }
            assert!(shown(&app).1 < REARING_FRAME, "{kind:?} drifts on");
        }
    }

    #[test]
    fn each_summoner_counts_only_its_own_raised_against_its_cap() {
        let mut app = summoner_app();
        let (_, pattern) = summoner(BossKind::LeechMother);
        // The witch has fallen, leaving a full brood of her own about.
        let witch = app.world_mut().spawn_empty().id();
        for _ in 0..pattern.minion_cap {
            app.world_mut().spawn((Raised { by: witch }, Transform::default()));
        }
        let mother = spawn(&mut app, BossKind::LeechMother, Vec2::new(pattern.keep_away, 0.0), |brain| {
            brain.raise_in = 0.0
        });
        app.update();
        assert!(matches!(brain(&app, mother).action, Action::Chant { .. }), "the witch's brood is not hers");
        for _ in 0..60 {
            app.update();
        }
        assert_eq!(raised_by(&mut app, mother), pattern.raise_count as usize);
        assert_eq!(raised_by(&mut app, witch), pattern.minion_cap as usize);
    }

    #[test]
    fn an_enraged_summoner_raises_more_and_says_so_once() {
        let mut app = summoner_app();
        let (spec, pattern) = summoner(BossKind::LeechMother);
        let boss = spawn(&mut app, BossKind::LeechMother, Vec2::new(pattern.keep_away, 0.0), |_| {});
        let wound = spec.max_health * (1.0 - spec.enrage_below) + 1.0;
        app.world_mut().get_mut::<Health>(boss).unwrap().damage(wound);
        app.update();
        assert!(brain(&app, boss).enraged);
        assert_eq!(app.world_mut().resource_mut::<Messages<Announce>>().drain().count(), 1);
        app.world_mut().get_mut::<SummonerBrain>(boss).unwrap().raise_in = 0.0;
        for _ in 0..60 {
            app.update();
        }
        assert_eq!(app.world_mut().resource_mut::<Messages<Announce>>().drain().count(), 0);
        let (kinds, raised) = minions(&mut app);
        assert!(raised > pattern.raise_count as usize, "raised {raised}");
        assert!(kinds.iter().all(|kind| *kind == MonsterKind::Leech), "{kinds:?}");
    }

    /// Buzkar's Frost shaman (#192) throws ice and calls in its snow
    /// wolves as one pack.
    #[test]
    fn the_frost_shaman_calls_in_snow_wolves_as_one_pack() {
        let mut app = summoner_app();
        let (_, pattern) = summoner(BossKind::FrostShaman);
        spawn(&mut app, BossKind::FrostShaman, Vec2::new(pattern.keep_away, 0.0), |brain| {
            brain.raise_in = 0.0;
            brain.bolt_in = 0.0;
        });
        app.update();
        assert!(shots(&mut app).iter().all(|bolt| bolt.sprite == SpriteId::IceShard));
        for _ in 0..40 {
            app.update();
        }
        let (kinds, raised) = minions(&mut app);
        assert_eq!(raised, pattern.raise_count as usize, "{kinds:?}");
        assert!(kinds.iter().all(|kind| *kind == MonsterKind::SnowWolf), "{kinds:?}");
        let world = app.world_mut();
        let hunts: Vec<crate::ai::PackHunt> =
            world.query::<&crate::ai::PackHunt>().iter(world).copied().collect();
        assert_eq!(hunts.len(), raised);
        assert!(hunts.iter().all(|hunt| hunt.pack == hunts[0].pack), "one pack: {hunts:?}");
    }

    #[test]
    fn the_leech_mother_feeds_on_the_leeches_clinging_to_the_hero() {
        let mut app = summoner_app();
        let (_, pattern) = summoner(BossKind::LeechMother);
        let mother = spawn(&mut app, BossKind::LeechMother, Vec2::new(pattern.keep_away, 0.0), |_| {});
        let witch = spawn(&mut app, BossKind::BogWitch, Vec2::new(-pattern.keep_away, 0.0), |_| {});
        for boss in [mother, witch] {
            app.world_mut().get_mut::<Health>(boss).unwrap().damage(100.0);
        }
        let health = |app: &App, boss: Entity| app.world().get::<Health>(boss).unwrap().current();
        let before = health(&app, mother);
        app.update();
        assert_eq!(health(&app, mother), before, "no leech clings yet");
        app.world_mut().spawn(crate::ai::Latcher::new());
        app.world_mut().spawn(crate::ai::Latcher::clinging());
        app.world_mut().spawn(crate::ai::Latcher::clinging());
        let (mother_before, witch_before) = (health(&app, mother), health(&app, witch));
        app.update();
        let healed = health(&app, mother) - mother_before;
        assert!((healed - pattern.heal_per_latched * 2.0 * DT).abs() < 1e-3, "healed {healed}");
        assert_eq!(health(&app, witch), witch_before, "the witch does not feed on leeches");

        // However many cling, she feeds on her `feed_cap` at most.
        for _ in 0..pattern.minion_cap {
            app.world_mut().spawn(crate::ai::Latcher::clinging());
        }
        let mother_before = health(&app, mother);
        app.update();
        let healed = health(&app, mother) - mother_before;
        let most = pattern.heal_per_latched * pattern.feed_cap as f32 * DT;
        assert!((healed - most).abs() < 1e-3, "healed {healed}, not {most}");
    }
}
