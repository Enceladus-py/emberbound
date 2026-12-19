//! The Ash Lord's fire: the falling ash meteors and the lava floor of
//! Kulhan's true form (#195), Kulzar's last boss.
//!
//! A dragon whose pattern has [`Meteors`] or a [`LavaFloor`] is given an
//! [`AshBrain`] at spawn. Every so often (faster once enraged) it calls a
//! volley of ash meteors down: each one's landing shows on the ground first
//! (the first under the hero, the others round them), and when it lands it
//! bursts into flame and burns the hero inside it.
//!
//! Below its lava floor's threshold the ground itself turns on the hero for
//! the rest of the fight, announced anew: every so often rings of cool
//! stone show round the hero while the ground glows, then the floor floods
//! with lava and the hero standing outside every ring is burned as on
//! Kulzar's molten banks (a flat blow through `combat`, once per mercy
//! window), until the lava sinks back. The rings are on open ground where
//! there is some, and one is always within reach.
//!
//! Every number that matters for balance comes from the domain's
//! [`BossSpec`] and its [`DragonPattern`]; this module only adds pacing and
//! presentation.

use std::f32::consts::TAU;

use bevy::prelude::*;
use emberbound_core::{
    Announce, Body, DamageRequest, Dragon, FxKind, FxRequest, GameCue, GameState, Health, Language, Monster,
    Player, ScreenShake, SpriteId, SpriteLibrary, Tuning, layer,
};
use emberbound_domain::bestiary::{BossSpec, DragonPattern, LavaFloor, Meteors};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::lexicon::{Key, fill, text};

use super::DragonBrain;
use crate::spawning::Spawner;

// How far a meteor throws the hero back and how far each volley's ring
// turns from the last are data: `boss_rules.dragon` in
// `assets/data/bestiary.ron` (`emberbound_domain::bestiary::DragonRules`).

const MARK_FPS: f32 = 6.0;
const IMPACT_FPS: f32 = 14.0;
/// Marks lie on the ground; the flood under them, the rings over it.
const FLOOD_Z: f32 = layer::SHADOW + 0.2;
const RING_Z: f32 = layer::SHADOW + 0.4;
const MARK_Z: f32 = layer::SHADOW + 0.5;
/// How far the flood is drawn round the hero: past the edge of the view.
const FLOOD_DRAWN: f32 = 220.0;
/// How the flood shows while the ground glows, and while it burns.
const FLOOD_WARN_ALPHA: f32 = 0.3;
const FLOOD_BURN_ALPHA: f32 = 0.8;
const FLOOD_FPS: f32 = 4.0;
const RING_FPS: f32 = 4.0;
const FLOOD_SHAKE: f32 = 0.6;
const IMPACT_SHAKE: f32 = 0.15;

/// A flood of the lava floor under way: the rings of cool stone, and how
/// long it glows and then burns.
#[derive(Debug, Clone, PartialEq)]
struct Flood {
    islands: Vec<Vec2>,
    warn_left: f32,
    burn_left: f32,
}

impl Flood {
    fn burns(&self) -> bool {
        self.warn_left <= 0.0
    }
}

/// The Ash Lord's meteors and lava floor.
#[derive(Component, Debug, Clone)]
pub(crate) struct AshBrain {
    spec: BossSpec,
    meteors: Option<Meteors>,
    floor: Option<LavaFloor>,
    /// Seconds before the next volley.
    meteor_in: f32,
    /// How far the next volley's ring is turned.
    volley_turn: f32,
    /// Set once the lava floor has risen, for the rest of the fight.
    flooding: bool,
    /// Seconds before the next flood, and the flood under way.
    flood_in: f32,
    flood: Option<Flood>,
}

impl AshBrain {
    /// The meteors and lava floor of a dragon whose pattern has either.
    pub(crate) fn of(spec: BossSpec, pattern: DragonPattern) -> Option<Self> {
        if pattern.meteors.is_none() && pattern.lava_floor.is_none() {
            return None;
        }
        Some(Self {
            spec,
            meteors: pattern.meteors,
            floor: pattern.lava_floor,
            // The first volley comes soon after it arrives.
            meteor_in: pattern.meteors.map_or(0.0, |meteors| meteors.every * 0.5),
            volley_turn: 0.0,
            flooding: false,
            // The first flood comes soon after the floor rises.
            flood_in: pattern.lava_floor.map_or(0.0, |floor| floor.every * 0.5),
            flood: None,
        })
    }
}

/// One ash meteor falling where its mark shows.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct AshMeteor {
    owner: Entity,
    left: f32,
    radius: f32,
    damage: f32,
}

/// Part of a flood's look: the lava round the hero, or a ring of stone.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) enum FloodPart {
    Lava { owner: Entity },
    Ring { owner: Entity },
}

impl FloodPart {
    fn owner(self) -> Entity {
        match self {
            Self::Lava { owner } | Self::Ring { owner } => owner,
        }
    }
}

type AshHero<'w, 's> = Single<
    'w,
    's,
    (Entity, &'static Transform, &'static Body),
    (With<Player>, Without<Monster>, Without<Dragon>, Without<FloodPart>),
>;

/// Calls the volleys of ash meteors down, and lands the ones whose time
/// has come: each burns the hero inside it.
#[allow(clippy::too_many_arguments)]
pub(super) fn rain(
    time: Res<Time>,
    tuning: Res<Tuning>,
    sprites: Res<SpriteLibrary>,
    hero: AshHero,
    mut dragons: Query<(Entity, &Health, &DragonBrain, &mut AshBrain), With<Dragon>>,
    mut meteors: Query<(Entity, &Transform, &mut AshMeteor), Without<Dragon>>,
    mut damage: MessageWriter<DamageRequest>,
    mut fx: MessageWriter<FxRequest>,
    mut shake: ResMut<ScreenShake>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let rules = &tuning.bestiary.boss_rules.dragon;
    let (hero, hero_at, hero_body) = *hero;
    let feet = hero_at.translation.truncate();
    for (dragon, health, dragon_brain, mut brain) in &mut dragons {
        let Some(volley) = brain.meteors else { continue };
        if health.is_dead() {
            continue;
        }
        let haste = if dragon_brain.enraged { volley.enraged_haste } else { 1.0 };
        brain.meteor_in -= dt * haste;
        if brain.meteor_in > 0.0 {
            continue;
        }
        brain.meteor_in = volley.every;
        let turn = brain.volley_turn;
        brain.volley_turn = (turn + rules.meteor_turn) % TAU;
        let others = volley.count.saturating_sub(1).max(1);
        let scale = 2.0 * volley.radius / sprites.size(SpriteId::MeteorMark).x;
        for index in 0..volley.count {
            // The first under the hero, the others round them.
            let at = if index == 0 {
                feet
            } else {
                feet + Vec2::from_angle(turn + TAU * (index - 1) as f32 / others as f32) * volley.spread
            };
            commands.spawn((
                AshMeteor { owner: dragon, left: volley.warn, radius: volley.radius, damage: volley.damage },
                sprites.animated(SpriteId::MeteorMark, MARK_FPS),
                Transform::from_translation(at.extend(MARK_Z)).with_scale(Vec3::new(scale, scale, 1.0)),
                DespawnOnExit(GameState::InRun),
            ));
        }
    }
    for (entity, transform, mut meteor) in &mut meteors {
        // The sky clears when the Ash Lord falls.
        if !dragons.contains(meteor.owner) {
            commands.entity(entity).try_despawn();
            continue;
        }
        meteor.left -= dt;
        if meteor.left > 0.0 {
            continue;
        }
        let impact = transform.translation.truncate();
        if impact.distance(feet) <= meteor.radius + hero_body.radius {
            damage.write(DamageRequest {
                target: hero,
                attack: AttackProfile::flat(meteor.damage, rules.meteor_knockback),
                origin: impact,
            });
        }
        let scale = 2.0 * meteor.radius / sprites.size(SpriteId::FlameNova).x;
        commands.spawn((
            sprites.one_shot(SpriteId::FlameNova, IMPACT_FPS),
            Transform::from_translation(impact.extend(layer::FX)).with_scale(Vec3::new(scale, scale, 1.0)),
            DespawnOnExit(GameState::InRun),
        ));
        fx.write(FxRequest::at(FxKind::EmberBurst, impact));
        shake.add(IMPACT_SHAKE);
        commands.entity(entity).try_despawn();
    }
}

/// Raises the lava floor once the dragon is wounded enough, then floods
/// it every so often: rings of stone show round the hero while the ground
/// glows, then the hero outside every ring burns until the lava sinks.
#[allow(clippy::too_many_arguments)]
pub(super) fn flood(
    time: Res<Time>,
    language: Res<Language>,
    hero: AshHero,
    mut dragons: Query<(Entity, &Health, &mut AshBrain), With<Dragon>>,
    mut parts: Query<(Entity, &FloodPart, &mut Transform, &mut Sprite), Without<Dragon>>,
    mut damage: MessageWriter<DamageRequest>,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
    mut shake: ResMut<ScreenShake>,
    mut spawner: Spawner,
) {
    let dt = time.delta_secs();
    let (hero, hero_at, _) = *hero;
    let feet = hero_at.translation.truncate();
    let lang = language.0;
    for (dragon, health, mut brain) in &mut dragons {
        let Some(floor) = brain.floor else { continue };
        if health.is_dead() {
            continue;
        }
        if !brain.flooding {
            if health.fraction() >= floor.below {
                continue;
            }
            brain.flooding = true;
            announce.write(Announce {
                title: text(lang, Key::LavaFloorRises).into(),
                subtitle: fill(lang, Key::LavaFloorFlows, &[&text(lang, Key::DragonName(brain.spec.kind))]),
            });
            shake.add(FLOOD_SHAKE);
            cues.write(GameCue::DragonRoar);
        }
        match brain.flood.take() {
            None => {
                brain.flood_in -= dt;
                if brain.flood_in <= 0.0 {
                    brain.flood_in = floor.every;
                    let islands = islands(&mut spawner, &floor, feet);
                    open_flood(&mut spawner, dragon, &floor, &islands, feet);
                    brain.flood = Some(Flood { islands, warn_left: floor.warn, burn_left: floor.seconds });
                }
            }
            Some(mut flood) => {
                if flood.burns() {
                    flood.burn_left -= dt;
                } else {
                    flood.warn_left -= dt;
                }
                let safe = flood.islands.iter().any(|island| island.distance(feet) <= floor.island_radius);
                if flood.burns() && !safe {
                    damage.write(DamageRequest {
                        target: hero,
                        attack: AttackProfile::flat(floor.damage, 0.0),
                        origin: feet,
                    });
                }
                if flood.burn_left > 0.0 {
                    brain.flood = Some(flood);
                }
            }
        }
    }
    // Shows the flood under way round the hero, and clears it once the lava
    // has sunk (or the Ash Lord has fallen).
    for (entity, part, mut transform, mut sprite) in &mut parts {
        let Ok((_, _, brain)) = dragons.get(part.owner()) else {
            spawner.commands.entity(entity).try_despawn();
            continue;
        };
        let Some(flood) = &brain.flood else {
            spawner.commands.entity(entity).try_despawn();
            continue;
        };
        if let FloodPart::Lava { .. } = part {
            transform.translation.x = feet.x;
            transform.translation.y = feet.y;
            let alpha = if flood.burns() { FLOOD_BURN_ALPHA } else { FLOOD_WARN_ALPHA };
            if sprite.color.alpha() != alpha {
                sprite.color.set_alpha(alpha);
            }
        }
    }
}

/// Where the rings of stone of a flood go: on open ground round the hero,
/// within reach; the first, if no ground fits, right under the hero.
fn islands(spawner: &mut Spawner, floor: &LavaFloor, hero: Vec2) -> Vec<Vec2> {
    let reach = (floor.island_radius, floor.reach.max(floor.island_radius));
    let mut islands: Vec<Vec2> = (0..floor.islands.max(1))
        .filter_map(|_| spawner.spot_around(hero, reach, floor.island_radius, true))
        .collect();
    if islands.is_empty() {
        islands.push(hero);
    }
    islands
}

/// Shows a flood: the lava round the hero (faint while it glows) and its
/// rings of stone.
fn open_flood(spawner: &mut Spawner, owner: Entity, floor: &LavaFloor, islands: &[Vec2], hero: Vec2) {
    let Spawner { commands, sprites, .. } = spawner;
    let lava = 2.0 * FLOOD_DRAWN / sprites.size(SpriteId::LavaFlood).x;
    let mut sprite = sprites.animated(SpriteId::LavaFlood, FLOOD_FPS);
    sprite.0.color.set_alpha(FLOOD_WARN_ALPHA);
    commands.spawn((
        FloodPart::Lava { owner },
        sprite,
        Transform::from_translation(hero.extend(FLOOD_Z)).with_scale(Vec3::new(lava, lava, 1.0)),
        DespawnOnExit(GameState::InRun),
    ));
    let ring = 2.0 * floor.island_radius / sprites.size(SpriteId::SafeRing).x;
    for island in islands {
        commands.spawn((
            FloodPart::Ring { owner },
            sprites.animated(SpriteId::SafeRing, RING_FPS),
            Transform::from_translation(island.extend(RING_Z)).with_scale(Vec3::new(ring, ring, 1.0)),
            DespawnOnExit(GameState::InRun),
        ));
    }
}

#[cfg(test)]
mod tests {
    use emberbound_core::{GameRng, Velocity};
    use emberbound_domain::bestiary::{Bestiary, BossKind, BossPattern};

    use super::super::test_support::{DT, app};
    use super::*;

    fn ash_lord() -> (BossSpec, DragonPattern) {
        let spec = Bestiary::shipped().dragon(BossKind::AshenTyrantTrue);
        let BossPattern::Dragon(pattern) = spec.pattern else { panic!("the Ash Lord is a dragon") };
        (spec, pattern)
    }

    /// An app running the Ash Lord's fire, with a hero (of radius 5) at the
    /// origin and the Ash Lord at `position`, whose brain `setup` adjusts.
    fn ash_app(position: Vec2, setup: impl FnOnce(&mut AshBrain)) -> (App, Entity, Entity) {
        let mut app = app((rain, flood).chain());
        let world = app.world_mut();
        let hero = world.query_filtered::<Entity, With<Player>>().single(world).unwrap();
        world.entity_mut(hero).insert(Body { radius: 5.0, walks: true });
        let (spec, pattern) = ash_lord();
        let mut brain = AshBrain::of(spec, pattern).expect("the Ash Lord has meteors and a lava floor");
        setup(&mut brain);
        let lord = app
            .world_mut()
            .spawn((
                Dragon { kind: spec.kind, xp_reward: 0 },
                Transform::from_translation(position.extend(0.0)),
                Health::full(spec.max_health),
                Velocity::default(),
                DragonBrain::new(spec, pattern, &Default::default(), &mut GameRng::new(5)),
                brain,
            ))
            .id();
        (app, hero, lord)
    }

    fn burns(app: &mut App) -> Vec<DamageRequest> {
        app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect()
    }

    fn falling(app: &mut App) -> Vec<Vec2> {
        let world = app.world_mut();
        world
            .query::<(&AshMeteor, &Transform)>()
            .iter(world)
            .map(|(_, at)| at.translation.truncate())
            .collect()
    }

    #[test]
    fn ash_meteors_show_where_they_fall_then_burn_the_hero_under_one() {
        let (_, pattern) = ash_lord();
        let meteors = pattern.meteors.unwrap();
        let (mut app, hero, _) = ash_app(Vec2::new(100.0, 0.0), |brain| brain.meteor_in = 0.0);
        app.update();
        let marks = falling(&mut app);
        assert_eq!(marks.len(), meteors.count as usize);
        assert_eq!(marks[0], Vec2::ZERO, "the first falls under the hero");
        for mark in &marks[1..] {
            assert!((mark.length() - meteors.spread).abs() < 1e-3, "the others round them: {mark}");
        }
        let mut landed = Vec::new();
        for _ in 0..(meteors.warn / DT) as usize + 2 {
            app.update();
            landed.extend(burns(&mut app));
        }
        assert!(falling(&mut app).is_empty(), "every meteor has landed");
        assert_eq!(landed.len(), 1, "only the one under the hero burns: {landed:?}");
        assert_eq!(landed[0].target, hero);
        assert_eq!(landed[0].attack.damage, meteors.damage);
    }

    #[test]
    fn the_lava_floor_rises_when_wounded_and_burns_the_hero_off_the_stone() {
        let (_, pattern) = ash_lord();
        let floor = pattern.lava_floor.unwrap();
        let (mut app, hero, lord) = ash_app(Vec2::new(100.0, 0.0), |brain| brain.meteor_in = 1000.0);
        for _ in 0..(floor.every / DT) as usize {
            app.update();
        }
        assert!(!app.world().get::<AshBrain>(lord).unwrap().flooding, "no floor while it is healthy");
        let mut health = app.world_mut().get_mut::<Health>(lord).unwrap();
        let cut = health.max() * (1.0 - floor.below + 0.05);
        health.damage(cut);
        app.update();
        assert!(app.world().get::<AshBrain>(lord).unwrap().flooding);
        assert_eq!(app.world_mut().resource_mut::<Messages<Announce>>().drain().count(), 1, "announced");
        // Wait for the flood's rings of stone to show.
        let mut frames = 0;
        let islands = loop {
            app.update();
            frames += 1;
            assert!(frames < 400, "no flood came");
            if let Some(flood) = &app.world().get::<AshBrain>(lord).unwrap().flood {
                break flood.islands.clone();
            }
        };
        assert!(!islands.is_empty() && islands.len() <= floor.islands as usize);
        assert!(islands.iter().all(|island| island.length() <= floor.reach + 1e-3), "within reach");
        // Off every ring the hero is burned once the ground floods, not before.
        let away =
            islands.iter().fold(Vec2::new(0.0, 0.0), |away, island| away - *island).normalize_or(Vec2::X)
                * (floor.reach + floor.island_radius * 3.0);
        app.world_mut().get_mut::<Transform>(hero).unwrap().translation = away.extend(0.0);
        burns(&mut app);
        app.update();
        assert!(burns(&mut app).is_empty(), "the ground only glows at first");
        let mut burned = 0;
        for _ in 0..(floor.warn / DT) as usize + 2 {
            app.update();
            burned += burns(&mut app).len();
        }
        assert!(burned > 0, "the flood burns the hero off the stone");
        // On a ring of stone the hero is safe.
        app.world_mut().get_mut::<Transform>(hero).unwrap().translation = islands[0].extend(0.0);
        burns(&mut app);
        app.update();
        assert!(burns(&mut app).is_empty(), "safe on the stone");
    }
}
