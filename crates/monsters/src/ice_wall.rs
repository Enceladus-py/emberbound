//! Ice walls: what Buzkar's Frost shaman (#192) raises besides its wolves.
//!
//! A summoner with `ice_walls` in its pattern is given a [`WallRaiser`] at
//! spawn. Every so often (sooner once enraged) a short wall of ice pillars
//! rises across the hero's way, halfway between the hero and the summoner
//! and square to the line between them, so a hero who chases it has to go
//! round. Each pillar is an [`IceWall`] (`world` stops walkers at it) and
//! melts after a few seconds. The walls draw nothing from `GameRng`.
//!
//! Every number that matters for balance comes from the domain's
//! [`IceWalls`]; this module only adds presentation.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::{
    Dragon, FxKind, FxRequest, GameState, Health, IceWall, SpriteId, SpriteLibrary, Tuning, YSort,
};
use emberbound_domain::bestiary::{BossSpec, DragonPhase, IceWalls, SummonerPattern};

use crate::AiStep;
use crate::hero::{HeroPos, hero_alive};
use crate::spawning::actor_transform;

// How near the summoner the hero stops its walls rising (in gaps between
// pillars) is data: `boss_rules.summoner.wall_near_gaps` in
// `assets/data/bestiary.ron` (`emberbound_domain::bestiary::SummonerRules`).
/// How far round a pillar its dust is scattered as it rises or melts.
const PILLAR_DUST: f32 = 3.0;
const GLINT_FPS: f32 = 2.0;

/// A summoner that raises ice walls, and when it raises the next.
#[derive(Component, Debug, Clone)]
pub(crate) struct WallRaiser {
    spec: BossSpec,
    walls: IceWalls,
    /// Enraged, it raises walls this many times as often.
    enraged_haste: f32,
    raise_in: f32,
}

impl WallRaiser {
    /// The raiser for a summoner whose pattern has ice walls.
    pub(crate) fn of(spec: BossSpec, pattern: &SummonerPattern) -> Option<Self> {
        let walls = pattern.ice_walls?;
        // The first wall rises soon after it arrives.
        Some(Self { spec, walls, enraged_haste: pattern.enraged_haste, raise_in: walls.every * 0.5 })
    }
}

/// A pillar's time left before it melts.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Melting {
    left: f32,
}

/// The centres of a wall of `walls.pillars` pillars, `walls.gap` apart,
/// halfway from the hero to the summoner and square to the line between
/// them; none when the hero is already close.
fn wall_between(hero: Vec2, summoner: Vec2, walls: &IceWalls, near_gaps: f32) -> Vec<Vec2> {
    let offset = summoner - hero;
    let distance = offset.length();
    if distance < walls.gap * near_gaps {
        return Vec::new();
    }
    let middle = hero + offset * 0.5;
    let across = (offset / distance).perp();
    let first = (walls.pillars - 1) as f32 * -0.5;
    (0..walls.pillars).map(|i| middle + across * walls.gap * (first + i as f32)).collect()
}

/// Counts down to each summoner's next wall and raises it.
fn raise(
    time: Res<Time>,
    tuning: Res<Tuning>,
    hero: HeroPos,
    sprites: Res<SpriteLibrary>,
    mut raisers: Query<(&Transform, &Health, &mut WallRaiser), With<Dragon>>,
    mut fx: MessageWriter<FxRequest>,
    mut commands: Commands,
) {
    let hero_pos = hero.translation.truncate();
    for (transform, health, mut raiser) in &mut raisers {
        let enraged = raiser.spec.phase(health.fraction()) == DragonPhase::Enraged;
        raiser.raise_in -= time.delta_secs() * if enraged { raiser.enraged_haste } else { 1.0 };
        if raiser.raise_in > 0.0 {
            continue;
        }
        let walls = raiser.walls;
        raiser.raise_in = walls.every;
        // The pillar's foot sits at the bottom of the disc that blocks.
        let foot = -0.5 + walls.radius / sprites.size(SpriteId::IcePillar).y;
        let near_gaps = tuning.bestiary.boss_rules.summoner.wall_near_gaps;
        for spot in wall_between(hero_pos, transform.translation.truncate(), &walls, near_gaps) {
            commands.spawn((
                IceWall { radius: walls.radius },
                Melting { left: walls.seconds },
                sprites.animated(SpriteId::IcePillar, GLINT_FPS),
                Anchor(Vec2::new(0.0, foot)),
                actor_transform(spot),
                YSort,
                DespawnOnExit(GameState::InRun),
            ));
            fx.write(FxRequest { kind: FxKind::DeathPuff, position: spot, spread: PILLAR_DUST, to: None });
        }
    }
}

/// Melts every pillar whose time is up.
fn melt(
    time: Res<Time>,
    mut pillars: Query<(Entity, &Transform, &mut Melting), With<IceWall>>,
    mut fx: MessageWriter<FxRequest>,
    mut commands: Commands,
) {
    for (pillar, transform, mut melting) in &mut pillars {
        melting.left -= time.delta_secs();
        if melting.left <= 0.0 {
            commands.entity(pillar).despawn();
            let position = transform.translation.truncate();
            fx.write(FxRequest { kind: FxKind::DeathPuff, position, spread: PILLAR_DUST, to: None });
        }
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(FixedUpdate, melt.in_set(AiStep::Walls));
    app.add_systems(FixedUpdate, raise.run_if(hero_alive).in_set(AiStep::Walls).after(melt));
}

#[cfg(test)]
mod tests {
    use emberbound_domain::bestiary::{Bestiary, BossKind, BossPattern};

    use super::*;
    use crate::dragon::test_support::{DT, app};

    fn shaman() -> (BossSpec, SummonerPattern) {
        let spec = Bestiary::shipped().dragon(BossKind::FrostShaman);
        let BossPattern::Summoner(pattern) = spec.pattern else { panic!("the shaman is a summoner") };
        (spec, pattern)
    }

    /// Spawns a shaman's raiser at `position`, its first wall due at once.
    fn spawn(app: &mut App, position: Vec2) -> Entity {
        let (spec, pattern) = shaman();
        let mut raiser = WallRaiser::of(spec, &pattern).expect("the shaman raises walls");
        raiser.raise_in = 0.0;
        app.world_mut()
            .spawn((
                Dragon { kind: spec.kind, xp_reward: spec.xp_reward },
                Transform::from_translation(position.extend(0.0)),
                Health::full(spec.max_health),
                raiser,
            ))
            .id()
    }

    /// Where the pillars standing are.
    fn pillars(app: &mut App) -> Vec<Vec2> {
        let world = app.world_mut();
        world
            .query_filtered::<&Transform, With<IceWall>>()
            .iter(world)
            .map(|t| t.translation.truncate())
            .collect()
    }

    #[test]
    fn a_wall_rises_across_the_way_halfway_to_the_shaman_then_melts() {
        let mut app = app((melt, raise).chain());
        let (_, pattern) = shaman();
        let walls = pattern.ice_walls.unwrap();
        spawn(&mut app, Vec2::new(pattern.keep_away, 0.0));
        app.update();
        let wall = pillars(&mut app);
        assert_eq!(wall.len(), walls.pillars as usize);
        for pillar in &wall {
            assert!((pillar.x - pattern.keep_away * 0.5).abs() < 1e-3, "halfway: {pillar}");
        }
        let (low, high) = wall.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)));
        let span = walls.gap * (walls.pillars - 1) as f32;
        assert!((high - low - span).abs() < 1e-3 && (high + low).abs() < 1e-3, "square across the way");
        assert!(walls.gap < walls.radius * 2.0 + 10.0, "the hero cannot squeeze between the pillars");

        // They melt after their time, and the next wall is not due before.
        let frames = (walls.seconds / DT).round() as usize;
        for _ in 0..frames - 2 {
            app.update();
        }
        assert_eq!(pillars(&mut app).len(), walls.pillars as usize, "still standing");
        for _ in 0..4 {
            app.update();
        }
        assert!(pillars(&mut app).is_empty(), "melted");
    }

    #[test]
    fn no_wall_rises_once_the_hero_is_close() {
        let mut app = app((melt, raise).chain());
        let walls = shaman().1.ice_walls.unwrap();
        let near_gaps = emberbound_domain::bestiary::SummonerRules::default().wall_near_gaps;
        let shaman = spawn(&mut app, Vec2::new(walls.gap * near_gaps - 1.0, 0.0));
        app.update();
        assert!(pillars(&mut app).is_empty());
        let raiser = app.world().get::<WallRaiser>(shaman).unwrap();
        assert!((raiser.raise_in - walls.every).abs() < 1e-3, "it waits for its next wall");
    }

    #[test]
    fn an_enraged_shaman_raises_walls_sooner() {
        let mut app = app((melt, raise).chain());
        let (spec, _) = shaman();
        let calm = spawn(&mut app, Vec2::new(500.0, 0.0));
        let angry = spawn(&mut app, Vec2::new(-500.0, 0.0));
        let wound = spec.max_health * (1.0 - spec.enrage_below) + 1.0;
        app.world_mut().get_mut::<Health>(angry).unwrap().damage(wound);
        app.update();
        for _ in 0..10 {
            app.update();
        }
        let left = |app: &App, boss: Entity| app.world().get::<WallRaiser>(boss).unwrap().raise_in;
        assert!(left(&app, angry) < left(&app, calm));
    }
}
