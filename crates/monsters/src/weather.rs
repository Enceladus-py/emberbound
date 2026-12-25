//! Weather (#608): rolls in over the realm between bosses and changes the
//! fight, for the hero and the foes alike. What comes when is the domain's
//! (`emberbound_domain::weather`); this lights its fire, marks where
//! something will come down and strikes there. The wind and the slowing are
//! `world`'s, which moves everyone.

use bevy::prelude::*;
use emberbound_core::{
    Announce, Armor, Body, DamageRequest, Dragon, FxKind, FxRequest, GameCue, GameRng, GameState, Health,
    HeroState, Language, Monster, Player, RunSeed, RunStats, ScreenShake, SpriteId, SpriteLibrary, Terrain,
    Tuning, YSort, layer,
};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::lexicon::{Key, fill, text};
use emberbound_domain::math;
use emberbound_domain::ports::RandomSource;
use emberbound_domain::weather::{Strikes, WEATHER_SALT, WeatherEvent, WeatherKind};

use crate::director::RunDirector;
use crate::hero::HeroPos;
use crate::spawning::actor_transform;

const MARK_FPS: f32 = 6.0;
const IMPACT_FPS: f32 = 14.0;
const FIRE_FPS: f32 = 6.0;
/// Marks lie on the ground, under everything standing in them.
const MARK_Z: f32 = layer::SHADOW + 0.5;
/// How hard a bolt shakes the screen; an ember does not.
const BOLT_SHAKE: f32 = 0.1;
/// Ways tried for a fire that burns on open ground.
const FIRE_TRIES: usize = 12;
/// The room a fire needs, so a hero can stand by it.
const FIRE_ROOM: f32 = 8.0;

/// Something on its way down onto this spot.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Falling {
    left: f32,
    strikes: Strikes,
    kind: WeatherKind,
}

/// The fire that keeps a blizzard off, for as long as it lasts.
#[derive(Component, Debug)]
pub(crate) struct WeatherFire;

/// Moves the run's weather on by a step.
#[allow(clippy::too_many_arguments)]
pub(crate) fn roll_in(
    time: Res<Time>,
    seed: Res<RunSeed>,
    tuning: Res<Tuning>,
    terrain: Res<Terrain>,
    language: Res<Language>,
    sprites: Res<SpriteLibrary>,
    director: Res<RunDirector>,
    hero_state: Res<HeroState>,
    hero: HeroPos,
    bosses: Query<(&Dragon, &Health)>,
    fires: Query<Entity, With<WeatherFire>>,
    mut stats: ResMut<RunStats>,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
    mut commands: Commands,
) {
    let held = director.tide().is_some() || director.breathing();
    let at = hero.translation.truncate();
    // The clock is mixed in, so no two steps throw the same.
    let mut rng = GameRng::new(seed.current ^ WEATHER_SALT ^ u64::from(stats.elapsed.to_bits()));
    let (rules, realm) = (&tuning.weather, hero_state.realm);
    // The boss hurt the most calls its weather down (#617).
    let boss = bosses
        .iter()
        .map(|(boss, health)| (boss.kind, health.0.fraction()))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let events =
        stats.weather.step(time.delta_secs(), rules, realm, boss.map(|(_, share)| share), held, &mut rng);
    for event in events {
        match event {
            WeatherEvent::Rises(kind) => {
                let lang = language.0;
                announce.write(Announce {
                    title: match boss {
                        Some((boss, _)) => {
                            fill(lang, Key::BossCallsWeather, &[&text(lang, Key::DragonName(boss))])
                        }
                        None => text(lang, Key::WeatherName(kind)).into(),
                    },
                    subtitle: text(lang, Key::WeatherHint(kind)).into(),
                });
                cues.write(GameCue::Weather(kind));
                if let Some(now) = &mut stats.weather.now
                    && let Some(fire) = now.spec.fire
                {
                    now.fire = (0..FIRE_TRIES).find_map(|_| {
                        let way = rng.range(0.0, std::f32::consts::TAU);
                        let spot = at + Vec2::new(math::cos(way), math::sin(way)) * fire.away;
                        terrain.tiles().is_walkable_at(spot.x, spot.y, FIRE_ROOM).then_some((spot.x, spot.y))
                    });
                    if let Some(fire) = now.fire {
                        commands.spawn((
                            WeatherFire,
                            YSort,
                            sprites.animated(SpriteId::CampFire, FIRE_FPS),
                            actor_transform(fire.into()),
                            DespawnOnExit(GameState::InRun),
                        ));
                    }
                }
            }
            WeatherEvent::Strike(off) => {
                let Some(now) = stats.weather.now else { continue };
                let Some(strikes) = now.spec.strikes else { continue };
                let scale = 2.0 * strikes.radius / sprites.size(SpriteId::MeteorMark).x;
                commands.spawn((
                    Falling { left: strikes.warning, strikes, kind: now.spec.kind },
                    sprites.animated(SpriteId::MeteorMark, MARK_FPS),
                    Transform::from_translation((at + Vec2::from(off)).extend(MARK_Z))
                        .with_scale(Vec3::new(scale, scale, 1.0)),
                    DespawnOnExit(GameState::InRun),
                ));
            }
            WeatherEvent::Clears => {
                for fire in &fires {
                    commands.entity(fire).despawn();
                }
            }
        }
    }
}

type Foe<'a> = (Entity, &'a Transform, &'a Body, &'a Health, &'a Armor);

/// Counts down what is on its way and strikes all who stand there.
#[allow(clippy::too_many_arguments)]
pub(crate) fn come_down(
    time: Res<Time>,
    sprites: Res<SpriteLibrary>,
    mut falling: Query<(Entity, &Transform, &mut Falling)>,
    hero: Query<(Entity, &Transform, &Body), With<Player>>,
    foes: Query<(Foe, Has<Dragon>), Or<(With<Monster>, With<Dragon>)>>,
    tuning: Res<Tuning>,
    mut damage: MessageWriter<DamageRequest>,
    mut fx: MessageWriter<FxRequest>,
    mut cues: MessageWriter<GameCue>,
    mut shake: ResMut<ScreenShake>,
    mut commands: Commands,
) {
    for (entity, transform, mut fall) in &mut falling {
        fall.left -= time.delta_secs();
        if fall.left > 0.0 {
            continue;
        }
        commands.entity(entity).despawn();
        let (at, strikes) = (transform.translation.truncate(), fall.strikes);
        let hit = |there: &Transform, body: &Body| {
            there.translation.truncate().distance(at) <= strikes.radius + body.radius
        };
        for (target, there, body) in &hero {
            if hit(there, body) {
                let attack = AttackProfile::flat(strikes.damage, strikes.knockback);
                damage.write(DamageRequest { target, attack, origin: at });
            }
        }
        for ((target, there, body, health, armor), boss) in &foes {
            if hit(there, body) && !health.is_dead() {
                let share = if boss { tuning.weather.fury.hurts } else { strikes.foes };
                let attack = AttackProfile::flat(health.0.max() * share + armor.0, strikes.knockback);
                damage.write(DamageRequest { target, attack, origin: at });
            }
        }
        if fall.kind == WeatherKind::Thunderstorm {
            fx.write(FxRequest::at(FxKind::SkyBolt, at));
            cues.write(GameCue::Thunder);
            shake.add(BOLT_SHAKE);
        } else {
            let scale = 2.0 * strikes.radius / sprites.size(SpriteId::FlameNova).x;
            commands.spawn((
                sprites.one_shot(SpriteId::FlameNova, IMPACT_FPS),
                Transform::from_translation(at.extend(layer::FX)).with_scale(Vec3::new(scale, scale, 1.0)),
                DespawnOnExit(GameState::InRun),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;
    use emberbound_domain::bestiary::MonsterKind;

    use super::*;

    #[test]
    fn what_comes_down_hurts_the_hero_and_the_foes_who_stand_there() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .add_systems(Update, come_down);
        let body = Body { radius: 5.0, walks: true };
        let hero = app.world_mut().spawn((Player, Transform::default(), body)).id();
        let foe = |app: &mut App, x: f32| {
            let monster = Monster { kind: MonsterKind::Bat, xp_reward: 1 };
            let there = Transform::from_xyz(x, 0.0, 0.0);
            app.world_mut().spawn((monster, there, body, Health::full(40.0), Armor(2.0))).id()
        };
        let (near, _far) = (foe(&mut app, 20.0), foe(&mut app, 90.0));
        let strikes = Strikes {
            every: 1.0,
            around: 10.0,
            warning: 0.25,
            radius: 24.0,
            damage: 9.0,
            foes: 0.5,
            knockback: 0.0,
        };
        let falling = Falling { left: 0.25, strikes, kind: WeatherKind::Thunderstorm };
        app.world_mut().spawn((falling, Transform::default()));
        let blows = |app: &mut App| -> Vec<(Entity, f32)> {
            let mut asked = app.world_mut().resource_mut::<Messages<DamageRequest>>();
            asked.drain().map(|blow| (blow.target, blow.attack.damage)).collect()
        };
        app.update();
        app.update();
        app.update();
        assert!(blows(&mut app).is_empty(), "the mark warns first");
        app.update();
        assert_eq!(blows(&mut app), [(hero, 9.0), (near, 22.0)], "half its health, past its armour");
        app.update();
        assert!(blows(&mut app).is_empty(), "once");
    }
}
