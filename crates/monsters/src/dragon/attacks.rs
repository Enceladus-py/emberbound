//! Dragon attacks: breath fans, enraged novas and calling in minions.

use std::f32::consts::TAU;

use bevy::prelude::*;
use emberbound_core::{
    Announce, Dragon, GameCue, Health, Language, Monster, ScreenShake, ShotFlight, SpawnProjectile, SpriteId,
    Team,
};
use emberbound_domain::bestiary::{BossKind, BossSpec, DragonPattern, DragonPhase};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::lexicon::{Key, fill, text};
use emberbound_domain::ports::RandomSource;

use super::{Action, DragonBrain};
use crate::director::RunDirector;
use crate::spawning::Spawner;

const PROJECTILE_KNOCKBACK: f32 = 90.0;
const PROJECTILE_RADIUS: f32 = 4.0;
const PROJECTILE_LIFETIME: f32 = 3.0;
/// Novas fly a little slower than breath so the ring can be threaded.
const NOVA_SPEED_FACTOR: f32 = 0.85;
const NOVA_SHAKE: f32 = 0.2;
const ENRAGE_SHAKE: f32 = 0.5;
/// Seconds between calls for minions while enraged.
const SUMMON_EVERY: f32 = 7.0;
/// No minions are called while this many lesser monsters are alive.
const SUMMON_CAP: usize = 10;
/// Minions appear this far from the dragon.
const SUMMON_RING: (f32, f32) = (28.0, 56.0);

fn projectile_of(kind: BossKind) -> SpriteId {
    match kind {
        BossKind::MossWyrm => SpriteId::VenomSpit,
        BossKind::FrostDrake | BossKind::FrostDrakeTrue => SpriteId::FrostShard,
        BossKind::AshenTyrant | BossKind::AshenTyrantTrue => SpriteId::AshFlame,
        // Not dragons; their shards and bolts are their own (`brute`,
        // `summoner`).
        BossKind::YetiChieftain | BossKind::FrostShaman => SpriteId::FrostShard,
        BossKind::DrownedCaptain | BossKind::BogWitch | BossKind::LeechMother => SpriteId::MireDrop,
        // Its heads spit their own (`hydra`).
        BossKind::Hydra => SpriteId::VenomSpit,
        // Kumsar's: their venom, beams and sand are their own (`brute`,
        // `sentinel`, `burrower`).
        BossKind::ScorpionQueen => SpriteId::VenomSpit,
        BossKind::TombGuardian | BossKind::SandSerpent => SpriteId::SandSpit,
        // Kulzar's: their shards, fire and ash are their own (`brute`,
        // `summoner`, `sentinel`).
        BossKind::ObsidianColossus | BossKind::ImpLord | BossKind::WraithQueen => SpriteId::AshFlame,
    }
}

/// Launches one projectile per angle (radians) from `origin`.
pub(super) fn volley(
    spec: &BossSpec,
    pattern: &DragonPattern,
    origin: Vec2,
    speed: f32,
    angles: impl Iterator<Item = f32>,
    projectiles: &mut MessageWriter<SpawnProjectile>,
) {
    projectiles.write_batch(angles.map(|angle| SpawnProjectile {
        team: Team::Horde,
        sprite: projectile_of(spec.kind),
        position: origin,
        velocity: Vec2::from_angle(angle) * speed,
        attack: AttackProfile::flat(pattern.breath_damage, PROJECTILE_KNOCKBACK),
        radius: PROJECTILE_RADIUS,
        lifetime: PROJECTILE_LIFETIME,
        pierce: 0,
        flight: ShotFlight::Straight,
        chill: None,
        curse: None,
    }));
}

/// A fan of projectiles centred on the hero, from the mouth side of the body.
pub(super) fn breathe(
    spec: &BossSpec,
    pattern: &DragonPattern,
    position: Vec2,
    to_hero: Vec2,
    projectiles: &mut MessageWriter<SpawnProjectile>,
) {
    let mouth = position + Vec2::new(to_hero.x.signum() * spec.radius * 0.8, spec.radius * 0.2);
    let centre = to_hero.to_angle();
    let count = pattern.breath_projectiles.max(1);
    let spread = pattern.breath_spread_degrees.to_radians();
    let step = if count > 1 { spread / (count - 1) as f32 } else { 0.0 };
    let first = centre - step * (count - 1) as f32 * 0.5;
    let angles = (0..count).map(|i| first + step * i as f32);
    volley(spec, pattern, mouth, pattern.projectile_speed, angles, projectiles);
}

/// Flags the dragon as enraged the first time its health crosses the
/// threshold, with a banner and a rumble.
pub(super) fn enrage(
    mut dragons: Query<(&Health, &mut DragonBrain), With<Dragon>>,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
    mut shake: ResMut<ScreenShake>,
    language: Res<Language>,
) {
    let lang = language.0;
    for (health, mut brain) in &mut dragons {
        if brain.enraged || brain.spec.phase(health.fraction()) != DragonPhase::Enraged {
            continue;
        }
        brain.enraged = true;
        announce.write(Announce {
            title: fill(lang, Key::DragonEnrages, &[&text(lang, Key::DragonName(brain.spec.kind))]),
            subtitle: fill(lang, Key::DragonDefiant, &[&text(lang, Key::DragonEpithet(brain.spec.kind))]),
        });
        shake.add(ENRAGE_SHAKE);
        cues.write(GameCue::DragonRoar);
    }
}

/// While enraged and circling: a radial burst, rotated every time so the
/// gaps move.
pub(super) fn nova(
    time: Res<Time>,
    mut dragons: Query<(&Transform, &mut DragonBrain), With<Dragon>>,
    mut projectiles: MessageWriter<SpawnProjectile>,
    mut shake: ResMut<ScreenShake>,
) {
    for (transform, mut brain) in &mut dragons {
        if !brain.enraged || brain.action != Action::Orbit {
            continue;
        }
        brain.nova_in -= time.delta_secs();
        if brain.nova_in > 0.0 {
            continue;
        }
        brain.nova_in = brain.pattern.nova_cooldown;
        let count = brain.pattern.nova_projectiles.max(1);
        let step = TAU / count as f32;
        let start = brain.nova_angle;
        brain.nova_angle = (start + step * 0.5) % TAU;
        let speed = brain.pattern.projectile_speed * NOVA_SPEED_FACTOR;
        let angles = (0..count).map(|i| start + step * i as f32);
        volley(
            &brain.spec,
            &brain.pattern,
            transform.translation.truncate(),
            speed,
            angles,
            &mut projectiles,
        );
        shake.add(NOVA_SHAKE);
    }
}

/// While enraged: now and then a few minions answer the dragon's call,
/// unless the valley is already crowded.
pub(super) fn summon(
    time: Res<Time>,
    director: Res<RunDirector>,
    monsters: Query<(), With<Monster>>,
    mut dragons: Query<(&Transform, &mut DragonBrain), With<Dragon>>,
    mut spawner: Spawner,
) {
    for (transform, mut brain) in &mut dragons {
        if !brain.enraged {
            continue;
        }
        brain.summon_in -= time.delta_secs();
        if brain.summon_in > 0.0 {
            continue;
        }
        brain.summon_in = SUMMON_EVERY;
        let Some(kind) = brain.spec.summons else { continue };
        if monsters.iter().len() >= SUMMON_CAP {
            continue;
        }
        let spec = spawner.tuning.bestiary.monster(kind, director.difficulty());
        let lair = transform.translation.truncate();
        let pack = if spawner.rng.chance(0.5) { 3 } else { 2 };
        for _ in 0..pack {
            if let Some(spot) = spawner.spot_around(lair, SUMMON_RING, spec.radius, !spec.flies) {
                spawner.spawn_monster(&spec, spot);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::bestiary::MonsterKind;

    use super::super::test_support::*;
    use super::*;

    fn announcements(app: &mut App) -> usize {
        app.world_mut().resource_mut::<Messages<Announce>>().drain().count()
    }

    fn monsters(app: &mut App) -> usize {
        let world = app.world_mut();
        world.query_filtered::<(), With<Monster>>().iter(world).count()
    }

    #[test]
    fn enrage_fires_once_when_health_crosses_the_threshold() {
        let mut app = app(enrage);
        let dragon = spawn_dragon(&mut app, Vec2::new(80.0, 0.0), |_| {});
        for _ in 0..3 {
            app.update();
            assert_eq!(announcements(&mut app), 0);
        }
        assert!(!brain(&app, dragon).enraged);

        let max = app.world().get::<Health>(dragon).unwrap().max();
        let wound = max * (1.0 - brain(&app, dragon).spec.enrage_below) + 1.0;
        app.world_mut().get_mut::<Health>(dragon).unwrap().damage(wound);
        app.update();
        assert!(brain(&app, dragon).enraged);
        assert_eq!(announcements(&mut app), 1);

        app.world_mut().get_mut::<Health>(dragon).unwrap().damage(1.0);
        for _ in 0..5 {
            app.update();
            assert_eq!(announcements(&mut app), 0, "enraging is announced only once");
        }
    }

    #[test]
    fn nova_needs_rage_and_an_orbiting_dragon() {
        let mut app = app(nova);
        let calm = spawn_dragon(&mut app, Vec2::new(80.0, 0.0), |brain| brain.nova_in = 0.0);
        let busy = spawn_dragon(&mut app, Vec2::new(-80.0, 0.0), |brain| {
            brain.nova_in = 0.0;
            brain.enraged = true;
            brain.action = Action::BreathWindup { left: 100.0 };
        });
        for _ in 0..10 {
            app.update();
            assert!(shots(&mut app).is_empty());
        }
        assert_eq!(brain(&app, calm).nova_in, 0.0, "the timer only runs while enraged");
        assert_eq!(brain(&app, busy).nova_in, 0.0, "the timer only runs while orbiting");
    }

    #[test]
    fn each_nova_is_a_full_ring_rotated_from_the_last() {
        let mut app = app(nova);
        let dragon = spawn_dragon(&mut app, Vec2::new(80.0, 0.0), |brain| {
            brain.nova_in = 0.0;
            brain.enraged = true;
        });
        app.update();
        let first = shots(&mut app);
        let pattern = brain(&app, dragon).pattern;
        let count = pattern.nova_projectiles as usize;
        assert_eq!(first.len(), count);
        let step = TAU / count as f32;
        assert!(first[0].velocity.to_angle().abs() < 1e-4, "the first nova starts at angle 0");
        assert!(first.iter().all(|shot| shot.team == Team::Horde));
        assert!((brain(&app, dragon).nova_angle - step * 0.5).abs() < 1e-5);
        assert_eq!(brain(&app, dragon).nova_in, pattern.nova_cooldown);

        // Nothing more until the cooldown runs out.
        app.update();
        assert!(shots(&mut app).is_empty());
        brain_mut(&mut app, dragon).nova_in = 0.0;
        app.update();
        let second = shots(&mut app);
        assert_eq!(second.len(), count);
        let rotated = second[0].velocity.to_angle();
        assert!((rotated - step * 0.5).abs() < 1e-4, "second nova starts at {rotated}, not {}", step * 0.5);
    }

    #[test]
    fn an_enraged_dragon_calls_minions() {
        let mut app = app(summon);
        let dragon = spawn_dragon(&mut app, Vec2::new(80.0, 0.0), |brain| {
            brain.enraged = true;
            brain.summon_in = 0.0;
        });
        app.update();
        assert!(monsters(&mut app) > 0, "a pack answers the call");
        assert_eq!(brain(&app, dragon).summon_in, SUMMON_EVERY);
    }

    #[test]
    fn no_minions_without_rage() {
        let mut app = app(summon);
        spawn_dragon(&mut app, Vec2::new(80.0, 0.0), |brain| brain.summon_in = 0.0);
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(monsters(&mut app), 0);
    }

    #[test]
    fn no_minions_while_the_valley_is_crowded() {
        let mut app = app(summon);
        for i in 0..SUMMON_CAP {
            let monster = Monster { kind: MonsterKind::Slime, xp_reward: 1 };
            app.world_mut().spawn((monster, Transform::from_xyz(i as f32, 0.0, 0.0)));
        }
        spawn_dragon(&mut app, Vec2::new(80.0, 0.0), |brain| {
            brain.enraged = true;
            brain.summon_in = 0.0;
        });
        app.update();
        assert_eq!(monsters(&mut app), SUMMON_CAP);
    }

    #[test]
    fn no_minions_for_a_dragon_without_summons() {
        let mut app = app(summon);
        spawn_dragon(&mut app, Vec2::new(80.0, 0.0), |brain| {
            brain.enraged = true;
            brain.summon_in = 0.0;
            brain.spec.summons = None;
        });
        app.update();
        assert_eq!(monsters(&mut app), 0);
    }
}
