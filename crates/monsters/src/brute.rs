//! Brute bosses: the AI of the `Brute` boss pattern (Buzkar's Yeti
//! chieftain, #192, and Sazkara's Drowned captain, #194).
//!
//! A brute strides straight at the hero, too big for the terrain to stop
//! it: it wades through pines and over frozen ponds, so a boss never ends
//! up stuck where the hero cannot reach it. When its rest is over it
//! attacks: a hero close by is slammed (it rears up, then sends rings of
//! ice shards out over the ground, one after another, each turned half a
//! gap from the last), and one farther off is charged (it stands still while a line on
//! the ground shows exactly where it will go, then rushes along it, and a
//! touch on the way throws the hero back). Below its enrage threshold it
//! walks, winds up and rests faster, and each slam sends more rings. A
//! brute with a shield ([`Shielded`], given at spawn) raises it along its
//! line while it winds up and charges, so the blows that come at it head
//! on are turned aside; the rest of the time it is down.
//!
//! A brute may also leave pools of venom where it walks and charges (the
//! Scorpion queen's `venom_pools`: the hero standing in one is poisoned,
//! as in a bog toad's puddle), and call lesser monsters up round itself
//! every so often (her `calls`), so long as fewer than its cap of the ones
//! it called are alive. What it calls is [`Raised`], like a summoner's: it
//! gives no rewards.
//!
//! A brute with `lava_cracks` (Kulzar's Obsidian colossus, #195) splits
//! the ground as it slams: cracks of lava run out from it, the first
//! towards the hero and the others spread evenly round, glow for a moment
//! and then burn the hero standing on one as Kulzar's molten banks do (a
//! flat blow through `combat`, once per mercy window) until they cool.
//!
//! Every number that matters for balance comes from the domain's
//! [`BossSpec`] and its [`BrutePattern`]; this module only adds
//! presentation.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::{
    Announce, Body, ContactDamage, DamageRequest, Dragon, FxKind, FxRequest, GameCue, GameState, Health,
    Language, Monster, Player, Raised, ScreenShake, Shielded, ShotFlight, SpawnProjectile, SpriteId,
    SpriteLibrary, Team, Tuning, Velocity, layer,
};
use emberbound_domain::bestiary::{BossKind, BossSpec, BrutePattern, BruteRules, DragonPhase, LavaCracks};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::lexicon::{Key, fill, text};

use crate::AiStep;
use crate::ai::spill;
use crate::director::RunDirector;
use crate::hero::{HeroPos, hero_alive};
use crate::posture::{REARING_FRAME, STRIKING_FRAME, Turns};
use crate::sentinel::beam_touches;
use crate::spawning::Spawner;

// How the shards fly, where the called come up and how long a crack glows
// before it burns are data: `boss_rules.brute` in `assets/data/bestiary.ron`
// (`emberbound_domain::bestiary::BruteRules`).

const ENRAGE_SHAKE: f32 = 0.5;
const SLAM_SHAKE: f32 = 0.3;
/// How far round the brute a slam's dust is scattered.
const SLAM_DUST: f32 = 10.0;
/// Rearing up before a slam: the body stretches up and narrows.
const SLAM_REAR: f32 = 0.22;
/// Stretch along the ground while charging.
const CHARGE_STRETCH: Vec3 = Vec3::new(1.1, 0.92, 1.0);
/// The charge lane lies on the ground under the brute, below its shadow.
const LANE_Z: f32 = -4.5;
/// How wide the lane is drawn, as a share of the body's width.
const LANE_WIDTH: f32 = 1.0;
/// Frames per second of the lane's marching chevrons.
const LANE_FPS: f32 = 8.0;
/// The size of the [`SpriteId::ChargeLane`] sprite, in pixels.
const LANE_SPRITE: Vec2 = Vec2::new(32.0, 8.0);
/// How far round a calling spot its dust is scattered.
const CALL_DUST: f32 = 4.0;
/// A lava crack lies on the ground, under everything standing on it.
const CRACK_Z: f32 = layer::SHADOW + 0.3;
const CRACK_FPS: f32 = 6.0;
/// The size of the [`SpriteId::LavaCrack`] sprite, in pixels.
const CRACK_SPRITE: Vec2 = Vec2::new(32.0, 8.0);
/// How a crack shows while it glows before it burns.
const CRACK_OPENING_ALPHA: f32 = 0.45;
/// Alpha steps of a crack's cooling over the last third of its life.
const CRACK_FADE_STEPS: f32 = 6.0;

/// What a brute is doing right now.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Action {
    /// Walking at the hero, resting until the next attack.
    Stalk,
    /// Standing still while its line shows; charges along `direction` when
    /// `left` runs out.
    ChargeWindup { left: f32, direction: Vec2 },
    /// Rushing along `direction` for `left` more seconds.
    Charge { left: f32, direction: Vec2 },
    /// Rearing up; slams when `left` runs out.
    SlamWindup { left: f32 },
    /// Slamming: `rings_left` rings still to send, the next in `next_in`.
    Slam { rings_left: u32, next_in: f32 },
}

/// A brute's state machine and attack timers (all in seconds).
#[derive(Component, Debug, Clone)]
pub(crate) struct BruteBrain {
    spec: BossSpec,
    /// How it charges and slams: the spec's `Brute` pattern.
    pattern: BrutePattern,
    action: Action,
    /// Set once health drops below the spec's enrage threshold.
    enraged: bool,
    /// Rest left before the next attack may start.
    attack_in: f32,
    /// Start angle of the next ring of shards, turned after each one.
    ring_angle: f32,
    /// Seconds of moving left before it leaves its next pool of venom.
    pool_in: f32,
    /// Seconds left before it next calls monsters in.
    call_in: f32,
    /// Where the slam that just landed splits the ground, and towards
    /// which angle its first crack runs (set when a slam lands).
    cracks_at: Option<(Vec2, f32)>,
}

impl BruteBrain {
    pub(crate) fn new(spec: BossSpec, pattern: BrutePattern) -> Self {
        Self {
            spec,
            pattern,
            action: Action::Stalk,
            enraged: false,
            attack_in: pattern.attack_cooldown,
            ring_angle: 0.0,
            pool_in: pattern.venom_pools.map_or(0.0, |pools| pools.every),
            // The first call comes soon after it arrives.
            call_in: pattern.calls.map_or(0.0, |calls| calls.every * 0.5),
            cracks_at: None,
        }
    }

    /// How much quicker it is than when calm: 1.0, or its enraged haste.
    fn haste(&self) -> f32 {
        if self.enraged { self.pattern.enraged_haste } else { 1.0 }
    }

    /// Rings of shards in one slam.
    fn rings(&self) -> u32 {
        if self.enraged { self.pattern.enraged_rings } else { self.pattern.rings }
    }

    /// The rest after an attack before the next one.
    fn rest(&self) -> f32 {
        self.pattern.attack_cooldown / self.haste()
    }
}

/// The line on the ground under a brute that shows where its charge will
/// go. Hidden until the brute winds up a charge.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct ChargeLane;

/// The lane to spawn as a child of a brute: hidden, lying on the ground.
pub(crate) fn charge_lane(sprites: &SpriteLibrary) -> impl Bundle {
    (
        ChargeLane,
        sprites.animated(SpriteId::ChargeLane, LANE_FPS),
        // Drawn from its left edge, which sits under the brute.
        Anchor(Vec2::new(-0.5, 0.0)),
        Transform::from_xyz(0.0, 0.0, LANE_Z),
        Visibility::Hidden,
    )
}

/// What a brute's slam sends flying: ice for the Yeti chieftain, black
/// marsh water for the Drowned captain, venom for the Scorpion queen,
/// burning ash for the Obsidian colossus.
fn shard_of(kind: BossKind) -> SpriteId {
    match kind {
        BossKind::DrownedCaptain => SpriteId::MireDrop,
        BossKind::ScorpionQueen => SpriteId::VenomSpit,
        BossKind::ObsidianColossus => SpriteId::AshFlame,
        _ => SpriteId::FrostShard,
    }
}

/// The shield a brute that bears one (`shield_arc`) is given at spawn:
/// down, facing nowhere, until it winds up a charge.
pub(crate) fn brute_shield(pattern: &BrutePattern) -> Option<Shielded> {
    // Nothing gets past it: it is up for a wind-up and a charge only.
    let shield = |arc: f32| Shielded { facing: Vec2::ZERO, arc: arc.to_radians(), turn: 0.0, through: 0.0 };
    pattern.shield_arc.map(shield)
}

/// Sends one ring of shards out from `origin`, starting at `angle`.
fn ring(
    spec: &BossSpec,
    pattern: &BrutePattern,
    rules: &BruteRules,
    origin: Vec2,
    angle: f32,
    projectiles: &mut MessageWriter<SpawnProjectile>,
) {
    let count = pattern.ring_shards.max(1);
    let step = TAU / count as f32;
    let attack = AttackProfile::flat(pattern.shard_damage, rules.shard_knockback);
    projectiles.write_batch((0..count).map(|i| SpawnProjectile {
        team: Team::Horde,
        sprite: shard_of(spec.kind),
        // From the rim of the body, so the brute's own bulk does not hide them.
        position: origin + Vec2::from_angle(angle + step * i as f32) * spec.radius * 0.5,
        velocity: Vec2::from_angle(angle + step * i as f32) * pattern.shard_speed,
        attack,
        radius: rules.shard_radius,
        lifetime: rules.shard_lifetime,
        pierce: 0,
        flight: ShotFlight::Straight,
        chill: None,
        curse: None,
    }));
}

/// Enrages, walks, charges and slams. Sets velocity only; `world` moves the
/// brute.
#[allow(clippy::too_many_arguments)]
fn act(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: HeroPos,
    language: Res<Language>,
    mut brutes: Query<
        (&Transform, &Health, &mut BruteBrain, &mut Velocity, &mut ContactDamage, Option<&mut Shielded>),
        With<Dragon>,
    >,
    mut projectiles: MessageWriter<SpawnProjectile>,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
    mut fx: MessageWriter<FxRequest>,
    mut shake: ResMut<ScreenShake>,
) {
    let dt = time.delta_secs();
    let hero_pos = hero.translation.truncate();
    let lang = language.0;
    for (transform, health, mut brain, mut velocity, mut contact, shield) in &mut brutes {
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
            Action::Stalk => {
                brain.attack_in -= dt;
                let ready = brain.attack_in <= 0.0;
                if ready && distance <= pattern.slam_reach {
                    velocity.0 = Vec2::ZERO;
                    Action::SlamWindup { left: pattern.slam_windup / haste }
                } else if ready && distance <= pattern.charge_reach && to_hero != Vec2::ZERO {
                    // The line is locked as it is shown: stepping off it dodges.
                    velocity.0 = Vec2::ZERO;
                    Action::ChargeWindup { left: pattern.charge_windup / haste, direction: to_hero }
                } else {
                    velocity.0 = (hero_pos - position).normalize_or_zero() * brain.spec.speed * haste;
                    Action::Stalk
                }
            }
            Action::ChargeWindup { left, direction } if left <= dt => {
                velocity.0 = direction * pattern.charge_speed;
                // Paced to the view, it ends at the lane's end whichever way it goes.
                let speed = pattern.charge_speed * emberbound_core::ViewAngle::get().stretch(direction);
                Action::Charge { left: pattern.charge_distance / speed, direction }
            }
            Action::ChargeWindup { left, direction } => {
                velocity.0 = Vec2::ZERO;
                Action::ChargeWindup { left: left - dt, direction }
            }
            Action::Charge { left, .. } if left <= 0.0 => {
                velocity.0 = Vec2::ZERO;
                brain.attack_in = brain.rest();
                Action::Stalk
            }
            Action::Charge { left, direction } => {
                velocity.0 = direction * pattern.charge_speed;
                Action::Charge { left: left - dt, direction }
            }
            Action::SlamWindup { left } if left <= dt => {
                velocity.0 = Vec2::ZERO;
                if pattern.lava_cracks.is_some() {
                    let aim = if to_hero == Vec2::ZERO { 0.0 } else { to_hero.to_angle() };
                    brain.cracks_at = Some((position, aim));
                }
                Action::Slam { rings_left: brain.rings(), next_in: 0.0 }
            }
            Action::SlamWindup { left } => {
                velocity.0 = Vec2::ZERO;
                Action::SlamWindup { left: left - dt }
            }
            Action::Slam { rings_left: 0, .. } => {
                brain.attack_in = brain.rest();
                Action::Stalk
            }
            Action::Slam { rings_left, next_in } if next_in <= 0.0 => {
                velocity.0 = Vec2::ZERO;
                let angle = brain.ring_angle;
                ring(
                    &brain.spec,
                    &pattern,
                    &tuning.bestiary.boss_rules.brute,
                    position,
                    angle,
                    &mut projectiles,
                );
                brain.ring_angle = (angle + PI / pattern.ring_shards.max(1) as f32) % TAU;
                shake.add(SLAM_SHAKE);
                fx.write(FxRequest { kind: FxKind::DeathPuff, position, spread: SLAM_DUST, to: None });
                Action::Slam { rings_left: rings_left - 1, next_in: pattern.ring_every }
            }
            Action::Slam { rings_left, next_in } => {
                velocity.0 = Vec2::ZERO;
                Action::Slam { rings_left, next_in: next_in - dt }
            }
        };

        // A touch while charging throws the hero back.
        let shove = matches!(brain.action, Action::Charge { .. }).then_some(pattern.charge_knockback);
        if contact.shove != shove {
            contact.shove = shove;
        }
        // A shield is raised along the line it charges, and down otherwise.
        if let Some(mut shield) = shield {
            let facing = match brain.action {
                Action::ChargeWindup { direction, .. } | Action::Charge { direction, .. } => direction,
                _ => Vec2::ZERO,
            };
            if shield.facing != facing {
                shield.facing = facing;
            }
        }
    }
}

/// Leaves pools of venom where a brute with them goes, one every so many
/// seconds of moving (walking or charging; never while it stands), and
/// calls monsters up round one that calls them, so long as fewer than its
/// cap of the ones it called are alive; one with no room near it is
/// skipped. Enraged, it calls faster.
fn trail_and_call(
    time: Res<Time>,
    director: Res<RunDirector>,
    raised: Query<&Raised>,
    mut brutes: Query<(Entity, &Transform, &Velocity, &mut BruteBrain), With<Dragon>>,
    mut fx: MessageWriter<FxRequest>,
    mut spawner: Spawner,
) {
    let dt = time.delta_secs();
    for (brute, transform, velocity, mut brain) in &mut brutes {
        let at = transform.translation.truncate();
        if let Some(pools) = brain.pattern.venom_pools
            && velocity.0 != Vec2::ZERO
        {
            brain.pool_in -= dt;
            if brain.pool_in <= 0.0 {
                brain.pool_in += pools.every;
                let Spawner { commands, sprites, .. } = &mut spawner;
                spill(commands, sprites, at, pools.venom, pools.radius, pools.seconds);
            }
        }
        let Some(calls) = brain.pattern.calls else { continue };
        brain.call_in -= dt * brain.haste();
        if brain.call_in > 0.0 {
            continue;
        }
        brain.call_in = calls.every;
        let alive = raised.iter().filter(|raised| raised.by == brute).count() as u32;
        let spec = spawner.tuning.bestiary.monster(calls.kind, director.difficulty());
        let walks = !spec.flies;
        let BruteRules { call_ring, call_ring_wide, .. } = spawner.tuning.bestiary.boss_rules.brute;
        for _ in 0..calls.count.min(calls.cap.saturating_sub(alive)) {
            let spot = spawner
                .spot_around(at, call_ring, spec.radius, walks)
                .or_else(|| spawner.spot_around(at, call_ring_wide, spec.radius, walks));
            let Some(spot) = spot else { continue };
            let called = spawner.spawn_monster(&spec, spot);
            spawner.commands.entity(called).insert(Raised { by: brute });
            fx.write(FxRequest { kind: FxKind::DeathPuff, position: spot, spread: CALL_DUST, to: None });
        }
    }
}

/// One crack of lava a slam split open, running from `origin` along
/// `angle`.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct LavaCrack {
    origin: Vec2,
    angle: f32,
    cracks: LavaCracks,
    /// Seconds since it opened.
    age: f32,
}

impl LavaCrack {
    /// Whether it burns yet: past its opening glow, `opening` seconds.
    fn burns(&self, opening: f32) -> bool {
        self.age >= opening
    }
}

/// Splits the ground where a slam with cracks just landed: the first crack
/// towards the hero, the others spread evenly round, more when enraged.
fn split_ground(commands: &mut Commands, sprites: &SpriteLibrary, brain: &mut BruteBrain) {
    let Some((origin, aim)) = brain.cracks_at.take() else { return };
    let Some(cracks) = brain.pattern.lava_cracks else { return };
    let count = if brain.enraged { cracks.enraged_count } else { cracks.count }.max(1);
    let scale = Vec3::new(cracks.length / CRACK_SPRITE.x, cracks.width / CRACK_SPRITE.y, 1.0);
    for index in 0..count {
        let angle = aim + TAU * index as f32 / count as f32;
        let mut sprite = sprites.animated(SpriteId::LavaCrack, CRACK_FPS);
        sprite.0.color.set_alpha(CRACK_OPENING_ALPHA);
        commands.spawn((
            sprite,
            // Drawn from its left edge, which sits where the slam landed.
            Anchor(Vec2::new(-0.5, 0.0)),
            Transform::from_translation(origin.extend(CRACK_Z))
                .with_rotation(Quat::from_rotation_z(angle))
                .with_scale(scale),
            LavaCrack { origin, angle, cracks, age: 0.0 },
            DespawnOnExit(GameState::InRun),
        ));
    }
}

type CrackHero<'w, 's> = Single<
    'w,
    's,
    (Entity, &'static Transform, &'static Body),
    (With<Player>, Without<Monster>, Without<Dragon>, Without<LavaCrack>),
>;

/// Opens the cracks slams have split, burns the hero standing on one that
/// burns (once per step at most, however many cross; the mercy window
/// does the rest), and ages them: each glows faintly while it opens, then
/// cools over the last third of its life and closes.
fn crack(
    time: Res<Time>,
    tuning: Res<Tuning>,
    sprites: Res<SpriteLibrary>,
    hero: CrackHero,
    mut brutes: Query<&mut BruteBrain, With<Dragon>>,
    mut cracks: Query<(Entity, &mut LavaCrack, &mut Sprite)>,
    mut damage: MessageWriter<DamageRequest>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for mut brain in &mut brutes {
        if brain.cracks_at.is_some() {
            split_ground(&mut commands, &sprites, &mut brain);
        }
    }
    let (hero, hero_at, hero_body) = *hero;
    let feet = hero_at.translation.truncate();
    let opening = tuning.bestiary.boss_rules.brute.crack_opening;
    let mut burned: Option<(Vec2, f32)> = None;
    for (entity, mut crack, mut sprite) in &mut cracks {
        crack.age += dt;
        let LavaCracks { length, width, seconds, damage, .. } = crack.cracks;
        if crack.age >= seconds {
            commands.entity(entity).try_despawn();
            continue;
        }
        if crack.burns(opening)
            && burned.is_none()
            && beam_touches(crack.origin, crack.angle, length, width, feet, hero_body.radius)
        {
            burned = Some((crack.origin, damage));
        }
        let alpha = if crack.burns(opening) {
            let share = (seconds - crack.age) / seconds;
            ((share * 3.0).min(1.0) * CRACK_FADE_STEPS).ceil() / CRACK_FADE_STEPS
        } else {
            CRACK_OPENING_ALPHA
        };
        if sprite.color.alpha() != alpha {
            sprite.color.set_alpha(alpha);
        }
    }
    if let Some((_, amount)) = burned {
        // Like a molten bank: a flat burn, no shove.
        damage.write(DamageRequest { target: hero, attack: AttackProfile::flat(amount, 0.0), origin: feet });
    }
}

/// Shows what is coming: the body rears up before a slam and stretches
/// while charging (through its scale, never its tint, which belongs to the
/// hit flash), and the lane on the ground shows a charge's line while the
/// brute winds it up.
fn telegraph(
    mut brutes: Query<(&BruteBrain, &mut Transform), With<Dragon>>,
    mut lanes: Query<(&ChildOf, &mut Transform, &mut Visibility), (With<ChargeLane>, Without<Dragon>)>,
) {
    for (brain, mut transform) in &mut brutes {
        let scale = match brain.action {
            Action::SlamWindup { left } => {
                let windup = brain.pattern.slam_windup / brain.haste();
                let progress = (1.0 - left / windup.max(f32::EPSILON)).clamp(0.0, 1.0);
                Vec3::new(1.0 - SLAM_REAR * progress * 0.5, 1.0 + SLAM_REAR * progress, 1.0)
            }
            Action::Charge { .. } => CHARGE_STRETCH,
            Action::Stalk | Action::ChargeWindup { .. } | Action::Slam { .. } => Vec3::ONE,
        };
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
    for (parent, mut lane, mut visibility) in &mut lanes {
        let Ok((brain, _)) = brutes.get(parent.parent()) else { continue };
        let shown = match brain.action {
            Action::ChargeWindup { direction, .. } => {
                let length = brain.pattern.charge_distance / LANE_SPRITE.x;
                let width = brain.spec.radius * 2.0 * LANE_WIDTH / LANE_SPRITE.y;
                lane.rotation = Quat::from_rotation_z(direction.to_angle());
                lane.scale = Vec3::new(length, width, 1.0);
                Visibility::Inherited
            }
            _ => Visibility::Hidden,
        };
        if *visibility != shown {
            *visibility = shown;
        }
    }
}

/// Raises its fists (or anchor, or sting) before a blow and brings them down
/// with it, looking along the line it charges.
fn pose(mut brutes: Query<(&BruteBrain, &mut Turns), With<Dragon>>) {
    for (brain, mut turns) in &mut brutes {
        (turns.deed, turns.looks) = match brain.action {
            Action::Stalk => (None, None),
            Action::SlamWindup { .. } => (Some(REARING_FRAME), None),
            Action::ChargeWindup { direction, .. } => (Some(REARING_FRAME), Some(direction)),
            Action::Charge { direction, .. } => (Some(STRIKING_FRAME), Some(direction)),
            Action::Slam { .. } => (Some(STRIKING_FRAME), None),
        };
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (act, trail_and_call, crack, telegraph, pose).chain().run_if(hero_alive).in_set(AiStep::Brute),
    );
}

#[cfg(test)]
mod tests {
    use emberbound_core::{Body, Player, SpriteLibrary};
    use emberbound_domain::bestiary::{Bestiary, BossKind, BossPattern};

    use super::*;
    use crate::dragon::test_support::{DT, app, shots};

    /// The shipped Yeti chieftain's body and pattern.
    fn chieftain() -> (BossSpec, BrutePattern) {
        let spec = Bestiary::shipped().dragon(BossKind::YetiChieftain);
        let BossPattern::Brute(pattern) = spec.pattern else { panic!("the chieftain is a brute") };
        (spec, pattern)
    }

    /// Moves everything by its velocity, as `world` would (without terrain).
    fn walk(time: Res<Time>, mut movers: Query<(&mut Transform, &Velocity)>) {
        for (mut transform, velocity) in &mut movers {
            transform.translation += (velocity.0 * time.delta_secs()).extend(0.0);
        }
    }

    /// An app running the brute's systems, with a hero at the origin.
    fn brute_app() -> App {
        app((walk, act, telegraph).chain())
    }

    /// Spawns a chieftain at `position` (with its lane), whose brain
    /// `setup` adjusts. It rests for good unless a test says otherwise.
    fn spawn_brute(app: &mut App, position: Vec2, setup: impl FnOnce(&mut BruteBrain)) -> Entity {
        let (spec, pattern) = chieftain();
        let mut brain = BruteBrain::new(spec, pattern);
        brain.attack_in = 100.0;
        setup(&mut brain);
        let lane = charge_lane(app.world().resource::<SpriteLibrary>());
        app.world_mut()
            .spawn((
                Dragon { kind: spec.kind, xp_reward: spec.xp_reward },
                Transform::from_translation(position.extend(0.0)),
                Health::full(spec.max_health),
                Velocity::default(),
                ContactDamage::new(spec.contact_damage),
                Body { radius: spec.radius, walks: false },
                brain,
                children![lane],
            ))
            .id()
    }

    fn brain(app: &App, brute: Entity) -> BruteBrain {
        app.world().get::<BruteBrain>(brute).unwrap().clone()
    }

    fn velocity(app: &App, brute: Entity) -> Vec2 {
        app.world().get::<Velocity>(brute).unwrap().0
    }

    fn shove(app: &App, brute: Entity) -> Option<f32> {
        app.world().get::<ContactDamage>(brute).unwrap().shove
    }

    /// The brute's lane: whether it shows, its rotation and its length.
    fn lane(app: &mut App) -> (bool, f32, f32) {
        let world = app.world_mut();
        let (transform, visibility) =
            world.query_filtered::<(&Transform, &Visibility), With<ChargeLane>>().single(world).unwrap();
        let angle = transform.rotation.to_euler(EulerRot::XYZ).2;
        (*visibility != Visibility::Hidden, angle, transform.scale.x * LANE_SPRITE.x)
    }

    fn announcements(app: &mut App) -> usize {
        app.world_mut().resource_mut::<Messages<Announce>>().drain().count()
    }

    /// Steps until `done` holds for the brain, at most `limit` frames, and
    /// returns how many it took.
    fn step_until(app: &mut App, brute: Entity, limit: usize, done: impl Fn(&BruteBrain) -> bool) -> usize {
        for frame in 1..=limit {
            app.update();
            if done(&brain(app, brute)) {
                return frame;
            }
        }
        panic!("not done in {limit} frames: {:?}", brain(app, brute).action);
    }

    /// It walks looking at the hero, raises its fists before a blow, brings
    /// them down with it, and looks along the line it charges.
    #[test]
    fn it_turns_and_raises_its_fists_for_a_blow() {
        use crate::posture::face_hero;
        use emberbound_core::{Facing, SpriteAnim, ViewAngle, facing_toward};

        let mut app = app((pose, face_hero).chain());
        let id = SpriteId::YetiChieftain;
        let brute = spawn_brute(&mut app, Vec2::new(60.0, 0.0), |_| ());
        let library = app.world().resource::<SpriteLibrary>();
        let per = library.frames(id) / library.facings(id);
        assert_eq!((REARING_FRAME, STRIKING_FRAME), (library.cycle(id), per - 1));
        let look = library.animated(id, 8.0);
        let turns = Turns::of(id, library).expect("drawn from every side");
        app.world_mut().entity_mut(brute).insert((look, turns, Facing::default()));
        let mut shown = |action: Action| {
            app.world_mut().get_mut::<BruteBrain>(brute).unwrap().action = action;
            // Long enough to turn right round.
            for _ in 0..60 {
                app.update();
            }
            let world = app.world();
            let index = world.get::<Sprite>(brute).unwrap().texture_atlas.as_ref().unwrap().index;
            (index / per, index % per, world.get::<SpriteAnim>(brute).unwrap().held)
        };
        let side = |ground: Vec2| facing_toward(ViewAngle::get().to_screen(ground));
        let hero = side(Vec2::NEG_X);

        let (facing, frame, held) = shown(Action::Stalk);
        assert!(facing == hero && frame < REARING_FRAME && !held, "it walks at the hero");
        assert_eq!(shown(Action::SlamWindup { left: 1.0 }), (hero, REARING_FRAME, true));
        assert_eq!(shown(Action::Slam { rings_left: 1, next_in: 1.0 }), (hero, STRIKING_FRAME, true));
        let along = side(Vec2::Y);
        assert_eq!(
            shown(Action::ChargeWindup { left: 1.0, direction: Vec2::Y }),
            (along, REARING_FRAME, true)
        );
        assert_eq!(shown(Action::Charge { left: 1.0, direction: Vec2::Y }), (along, STRIKING_FRAME, true));
        let (facing, frame, held) = shown(Action::Stalk);
        assert!(facing == hero && frame < REARING_FRAME && !held, "and walks on");
    }

    /// Kulzar's Obsidian colossus (#195): its slam splits lava cracks out
    /// over the ground, the first towards the hero, that glow a moment,
    /// then burn the hero standing on one until they cool and close.
    #[test]
    fn a_colossus_slam_splits_lava_cracks_that_burn_until_they_cool() {
        let mut app = app((act, crack).chain());
        let spec = Bestiary::shipped().dragon(BossKind::ObsidianColossus);
        let BossPattern::Brute(pattern) = spec.pattern else { panic!("the colossus is a brute") };
        let cracks = pattern.lava_cracks.expect("the colossus splits the ground");
        let world = app.world_mut();
        let hero = world.query_filtered::<Entity, With<Player>>().single(world).unwrap();
        world.entity_mut(hero).insert(Body { radius: 5.0, walks: true });
        // Within slam reach, straight above the hero.
        let at = Vec2::new(0.0, pattern.slam_reach * 0.5);
        let mut brain = BruteBrain::new(spec, pattern);
        brain.attack_in = 0.0;
        let colossus = app
            .world_mut()
            .spawn((
                Dragon { kind: spec.kind, xp_reward: 0 },
                Transform::from_translation(at.extend(0.0)),
                Health::full(spec.max_health),
                Velocity::default(),
                ContactDamage::new(spec.contact_damage),
                brain,
            ))
            .id();
        let open = |app: &mut App| {
            let world = app.world_mut();
            world.query::<&LavaCrack>().iter(world).copied().collect::<Vec<_>>()
        };
        let burns = |app: &mut App| app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().count();
        let mut frames = 0;
        while open(&mut app).is_empty() {
            app.update();
            frames += 1;
            assert!(frames < 200, "the slam never landed");
        }
        let split = open(&mut app);
        assert_eq!(split.len(), cracks.count as usize);
        assert!((split[0].angle + PI * 0.5).abs() < 1e-4, "the first runs at the hero: {}", split[0].angle);
        burns(&mut app);
        app.update();
        assert_eq!(burns(&mut app), 0, "a crack glows before it burns");
        let mut burned = 0;
        for _ in 0..((BruteRules::default().crack_opening + 0.5) / DT) as usize {
            app.update();
            burned += burns(&mut app);
        }
        assert!(burned > 0, "the hero standing on a crack is burned");
        // Stepping off every crack (between the first and its neighbour).
        let off = Vec2::from_angle(-PI * 0.5 + PI / cracks.count as f32) * cracks.length * 0.6;
        let world = app.world_mut();
        world.get_mut::<Transform>(hero).unwrap().translation = (at + off).extend(0.0);
        burns(&mut app);
        app.update();
        assert_eq!(burns(&mut app), 0, "off the cracks, no burn");
        // No more slams: the cracks it split outlast it.
        app.world_mut().despawn(colossus);
        for _ in 0..(cracks.seconds / DT) as usize + 2 {
            app.update();
        }
        assert!(open(&mut app).is_empty(), "the cracks cool and close");
    }

    #[test]
    fn a_resting_brute_walks_at_the_hero() {
        let mut app = brute_app();
        let brute = spawn_brute(&mut app, Vec2::new(120.0, 0.0), |_| {});
        for _ in 0..5 {
            app.update();
        }
        let walk = velocity(&app, brute);
        assert!(walk.x < 0.0 && walk.normalize().x < -0.9, "it heads for the hero: {walk}");
        assert!((walk.length() - chieftain().0.speed).abs() < 1e-3);
        assert_eq!(brain(&app, brute).action, Action::Stalk);
        assert!(shots(&mut app).is_empty());
    }

    #[test]
    fn a_charge_shows_its_line_then_rushes_along_it_and_shoves() {
        let mut app = brute_app();
        let (_, pattern) = chieftain();
        let distance = (pattern.slam_reach + pattern.charge_reach) * 0.5;
        let brute = spawn_brute(&mut app, Vec2::new(0.0, distance), |brain| brain.attack_in = 0.0);
        app.update();
        let Action::ChargeWindup { direction, .. } = brain(&app, brute).action else {
            panic!("a hero out of slam reach is charged: {:?}", brain(&app, brute).action)
        };
        assert!(direction.distance(Vec2::NEG_Y) < 1e-5, "aimed at the hero, got {direction}");
        let (shown, angle, length) = lane(&mut app);
        assert!(shown, "the line shows while it winds up");
        assert!((angle + PI * 0.5).abs() < 1e-4, "the line points at the hero: {angle}");
        assert!((length - pattern.charge_distance).abs() < 1e-3, "as long as the charge: {length}");
        assert_eq!(shove(&app, brute), None, "no shove before the rush");

        // The hero steps aside; the line stays where it was.
        let mut hero = app.world_mut().query_filtered::<&mut Transform, With<Player>>();
        hero.single_mut(app.world_mut()).unwrap().translation = Vec3::new(80.0, 0.0, 0.0);
        let frames = step_until(&mut app, brute, 100, |brain| matches!(brain.action, Action::Charge { .. }));
        assert!((frames as f32 * DT - pattern.charge_windup).abs() <= DT * 1.5, "wound up {frames} frames");
        assert!(!lane(&mut app).0, "the line is gone once it charges");

        let mut rushed = 0;
        while let Action::Charge { direction: now, .. } = brain(&app, brute).action {
            assert_eq!(now, direction);
            assert!((velocity(&app, brute) - direction * pattern.charge_speed).length() < 1e-3);
            assert_eq!(shove(&app, brute), Some(pattern.charge_knockback));
            app.update();
            rushed += 1;
            assert!(rushed < 200, "the charge never ends");
        }
        let stretch = emberbound_core::ViewAngle::get().stretch(direction);
        let seconds = pattern.charge_distance / (pattern.charge_speed * stretch);
        assert!((rushed as f32 * DT - seconds).abs() <= DT * 2.0, "rushed {rushed} frames");
        assert_eq!(shove(&app, brute), None, "the shove ends with the charge");
        assert!((brain(&app, brute).attack_in - pattern.attack_cooldown).abs() < 1e-5, "and it rests");
    }

    #[test]
    fn a_slam_rears_up_then_sends_rings_each_turned_from_the_last() {
        let mut app = brute_app();
        let (spec, pattern) = chieftain();
        let brute =
            spawn_brute(&mut app, Vec2::new(pattern.slam_reach * 0.5, 0.0), |brain| brain.attack_in = 0.0);
        app.update();
        assert!(matches!(brain(&app, brute).action, Action::SlamWindup { .. }));
        app.update();
        let reared = app.world().get::<Transform>(brute).unwrap().scale;
        assert!(reared.y > 1.0 && reared.x < 1.0, "it rears up: {reared}");
        assert!(shots(&mut app).is_empty(), "no shards before the slam");
        assert!(!lane(&mut app).0, "a slam shows no line");

        let mut rings = Vec::new();
        for _ in 0..200 {
            app.update();
            let ring = shots(&mut app);
            if !ring.is_empty() {
                rings.push(ring);
            }
            if brain(&app, brute).action == Action::Stalk {
                break;
            }
            assert_eq!(velocity(&app, brute), Vec2::ZERO, "it stands while slamming");
        }
        assert_eq!(rings.len(), pattern.rings as usize);
        let step = TAU / pattern.ring_shards as f32;
        for (i, ring) in rings.iter().enumerate() {
            assert_eq!(ring.len(), pattern.ring_shards as usize);
            assert!(ring.iter().all(|shard| shard.team == Team::Horde));
            assert!(ring.iter().all(|shard| (shard.velocity.length() - pattern.shard_speed).abs() < 1e-3));
            assert!(ring.iter().all(|shard| shard.attack.damage == pattern.shard_damage));
            let first = ring[0].velocity.to_angle().rem_euclid(TAU);
            let expected = (step * 0.5 * i as f32).rem_euclid(TAU);
            assert!((first - expected).abs() < 1e-4, "ring {i} starts at {first}, not {expected}");
            let from = ring[0].position.distance(Vec2::new(pattern.slam_reach * 0.5, 0.0));
            assert!((from - spec.radius * 0.5).abs() < 1e-3);
        }
        assert!((brain(&app, brute).attack_in - pattern.attack_cooldown).abs() < 1e-5);
    }

    #[test]
    fn an_enraged_brute_is_quicker_and_slams_more_rings() {
        let mut app = brute_app();
        let (spec, pattern) = chieftain();
        let brute = spawn_brute(&mut app, Vec2::new(120.0, 0.0), |_| {});
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(announcements(&mut app), 0);
        let calm = velocity(&app, brute).length();

        let wound = spec.max_health * (1.0 - spec.enrage_below) + 1.0;
        app.world_mut().get_mut::<Health>(brute).unwrap().damage(wound);
        app.update();
        assert!(brain(&app, brute).enraged);
        assert_eq!(announcements(&mut app), 1);
        let enraged = velocity(&app, brute).length();
        assert!((enraged - calm * pattern.enraged_haste).abs() < 1e-3, "{calm} calm, {enraged} enraged");
        app.world_mut().get_mut::<Health>(brute).unwrap().damage(1.0);
        for _ in 0..3 {
            app.update();
            assert_eq!(announcements(&mut app), 0, "enraging is announced only once");
        }

        // Up close it slams, with its enraged count of rings.
        let mut hero = app.world_mut().query_filtered::<&mut Transform, With<Player>>();
        let at = app.world().get::<Transform>(brute).unwrap().translation;
        hero.single_mut(app.world_mut()).unwrap().translation = at + Vec3::new(10.0, 0.0, 0.0);
        app.world_mut().get_mut::<BruteBrain>(brute).unwrap().attack_in = 0.0;
        let frames = step_until(&mut app, brute, 100, |brain| matches!(brain.action, Action::Slam { .. }));
        let windup = pattern.slam_windup / pattern.enraged_haste;
        // One frame to choose the slam, then the windup.
        assert!(((frames - 1) as f32 * DT - windup).abs() <= DT * 1.5, "wound up for {frames} frames");
        let mut rings = 0;
        for _ in 0..200 {
            if !shots(&mut app).is_empty() {
                rings += 1;
            }
            if brain(&app, brute).action == Action::Stalk {
                break;
            }
            app.update();
        }
        assert_eq!(rings, pattern.enraged_rings);
        assert!(
            (brain(&app, brute).attack_in - pattern.attack_cooldown / pattern.enraged_haste).abs() < 1e-5
        );
    }

    /// Sazkara's Drowned captain (#194) raises his shield along his line
    /// as he winds up a charge and keeps it there while he charges; it is
    /// down while he walks and slams, and his slams send marsh water.
    #[test]
    fn the_drowned_captain_charges_behind_his_shield() {
        let mut app = brute_app();
        let spec = Bestiary::shipped().dragon(BossKind::DrownedCaptain);
        let BossPattern::Brute(pattern) = spec.pattern else { panic!("the captain is a brute") };
        let shield = brute_shield(&pattern).expect("the captain bears a shield");
        assert!((shield.arc - pattern.shield_arc.unwrap().to_radians()).abs() < 1e-6);
        assert!(brute_shield(&chieftain().1).is_none(), "the chieftain bears none");
        let distance = (pattern.slam_reach + pattern.charge_reach) * 0.5;
        let captain = spawn_brute(&mut app, Vec2::new(distance, 0.0), |brain| {
            brain.spec = spec;
            brain.pattern = pattern;
        });
        app.world_mut().entity_mut(captain).insert(shield);
        let facing = |app: &App| app.world().get::<Shielded>(captain).unwrap().facing;
        app.update();
        assert_eq!(facing(&app), Vec2::ZERO, "down while he walks");

        app.world_mut().get_mut::<BruteBrain>(captain).unwrap().attack_in = 0.0;
        app.update();
        assert!(matches!(brain(&app, captain).action, Action::ChargeWindup { .. }));
        assert!(facing(&app).distance(Vec2::NEG_X) < 1e-5, "raised at the hero: {}", facing(&app));
        let at = app.world().get::<Transform>(captain).unwrap().translation.truncate();
        let shield_now = *app.world().get::<Shielded>(captain).unwrap();
        assert!(shield_now.blocks(at, at + Vec2::new(-20.0, 3.0)), "a blow head on is turned aside");
        assert!(!shield_now.blocks(at, at + Vec2::new(0.0, 20.0)), "one from the side lands");
        step_until(&mut app, captain, 100, |brain| matches!(brain.action, Action::Charge { .. }));
        assert!(facing(&app).distance(Vec2::NEG_X) < 1e-5, "and held up through the charge");
        step_until(&mut app, captain, 200, |brain| brain.action == Action::Stalk);
        assert_eq!(facing(&app), Vec2::ZERO, "down once the charge is spent");

        // Up close he slams, shield down, in rings of marsh water.
        let mut hero = app.world_mut().query_filtered::<&mut Transform, With<Player>>();
        let at = app.world().get::<Transform>(captain).unwrap().translation;
        hero.single_mut(app.world_mut()).unwrap().translation = at + Vec3::new(10.0, 0.0, 0.0);
        app.world_mut().get_mut::<BruteBrain>(captain).unwrap().attack_in = 0.0;
        shots(&mut app);
        step_until(&mut app, captain, 100, |brain| matches!(brain.action, Action::Slam { .. }));
        let mut ring = Vec::new();
        for _ in 0..20 {
            assert_eq!(facing(&app), Vec2::ZERO);
            ring.extend(shots(&mut app));
            app.update();
        }
        assert!(!ring.is_empty() && ring.iter().all(|shard| shard.sprite == SpriteId::MireDrop));
    }

    /// Kumsar's Scorpion queen (#193) leaves pools of venom as she walks
    /// (none while she stands), and calls dune scorpions up round herself,
    /// marked as hers, never more than her cap of them at once; the
    /// chieftain does neither.
    #[test]
    fn the_scorpion_queen_leaves_venom_and_calls_scorpions() {
        use emberbound_core::{Monster, Raised};
        use emberbound_domain::bestiary::MonsterKind;

        use crate::ai::Puddle;

        let mut app = app((walk, act, trail_and_call, telegraph).chain());
        let spec = Bestiary::shipped().dragon(BossKind::ScorpionQueen);
        let BossPattern::Brute(pattern) = spec.pattern else { panic!("the queen is a brute") };
        let (pools, calls) = (pattern.venom_pools.unwrap(), pattern.calls.unwrap());
        let queen =
            spawn_brute(&mut app, Vec2::new(120.0, 0.0), |brain| *brain = BruteBrain::new(spec, pattern));
        app.world_mut().get_mut::<BruteBrain>(queen).unwrap().attack_in = 100.0;
        let count = |app: &mut App| {
            let world = app.world_mut();
            let pools = world.query::<&Puddle>().iter(world).count();
            let called = world
                .query_filtered::<(&Monster, &Raised), With<Monster>>()
                .iter(world)
                .filter(|(monster, raised)| monster.kind == MonsterKind::DuneScorpion && raised.by == queen)
                .count();
            (pools, called)
        };
        let seconds = calls.every * 0.5 + DT * 2.0;
        for _ in 0..(seconds / DT) as usize {
            app.update();
        }
        let (left, called) = count(&mut app);
        let expected = (seconds / pools.every) as usize;
        assert!(left.abs_diff(expected) <= 1, "{left} pools in {seconds} s of walking");
        // One may find no room near her (the test valley's terrain is random).
        let first = called;
        assert!((1..=calls.count as usize).contains(&first), "her first call comes soon: {first}");

        // Standing, she leaves no pools; and she never calls past her cap.
        app.world_mut().get_mut::<BruteBrain>(queen).unwrap().attack_in = 0.0;
        let at = app.world().get::<Transform>(queen).unwrap().translation;
        let mut hero = app.world_mut().query_filtered::<&mut Transform, With<Player>>();
        hero.single_mut(app.world_mut()).unwrap().translation = at + Vec3::new(10.0, 0.0, 0.0);
        app.update();
        assert!(matches!(brain(&app, queen).action, Action::SlamWindup { .. }));
        let before = count(&mut app).0;
        app.update();
        assert_eq!(count(&mut app).0, before, "no pool while she stands");
        for _ in 0..((calls.every * 4.0) / DT) as usize {
            app.update();
        }
        let called = count(&mut app).1;
        assert!(called > first && called <= calls.cap as usize, "{called} called, at most {}", calls.cap);
    }

    #[test]
    fn a_hero_out_of_reach_is_neither_charged_nor_slammed() {
        let mut app = brute_app();
        let (_, pattern) = chieftain();
        let brute = spawn_brute(&mut app, Vec2::new(pattern.charge_reach + 40.0, 0.0), |brain| {
            brain.attack_in = 0.0;
        });
        for _ in 0..10 {
            app.update();
            assert_eq!(brain(&app, brute).action, Action::Stalk);
        }
        assert!(velocity(&app, brute).length() > 0.0, "it keeps closing in");
        assert!(shots(&mut app).is_empty());
    }
}
