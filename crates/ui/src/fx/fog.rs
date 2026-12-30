//! The fog a boss veils the valley in (Sazkara's Bog witch, [`Fog`]), and the
//! mist that rolls in by itself (#608): while such a boss lives or it lasts, mist closes in round the hero until only its
//! `view` can be seen, and when it falls the mist lifts. Purely cosmetic:
//! it reads gameplay, never changes it.

use bevy::prelude::*;
use emberbound_core::{Dragon, Fog, GameState, Health, Player, RunStats, SpriteId, SpriteLibrary, layer};
use emberbound_domain::weather::WeatherKind;
use emberbound_pixelart::FOG_CLEAR;

/// Seconds the fog takes to close in, or to lift.
const FADE_SECONDS: f32 = 1.5;
/// Above every actor, projectile and effect in the world (the HUD stays
/// above it).
const FOG_Z: f32 = layer::FX + 5.0;

/// Under the fog.
const HAZE_Z: f32 = FOG_Z - 0.5;
/// Wider than any view of the world.
const HAZE_SIDE: f32 = 4_000.0;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Update, (veil, haze).run_if(in_state(GameState::InRun)));
}

/// The tint the weather lays over the view, over the actors and under the
/// mist.
#[derive(Component, Debug)]
struct Haze;

/// How the light changes at a weather's full strength.
fn tint(kind: WeatherKind) -> Color {
    match kind {
        WeatherKind::Thunderstorm => Color::srgba(0.05, 0.08, 0.2, 0.34),
        WeatherKind::Blizzard => Color::srgba(0.82, 0.88, 1.0, 0.12),
        // Browner than the sand: a pale one washes the outlines out.
        WeatherKind::Sandstorm => Color::srgba(0.42, 0.22, 0.06, 0.3),
        WeatherKind::Mist => Color::NONE,
        WeatherKind::EmberRain => Color::srgba(0.6, 0.12, 0.04, 0.16),
    }
}

/// Lays the weather's tint over the view, as strong as the weather is.
fn haze(
    stats: Res<RunStats>,
    hero: Query<&Transform, (With<Player>, Without<Haze>)>,
    mut hazes: Query<(Entity, &mut Sprite, &mut Transform), With<Haze>>,
    mut commands: Commands,
) {
    let Ok(hero) = hero.single() else { return };
    let at = hero.translation.truncate().extend(HAZE_Z);
    match (stats.weather.now, hazes.single_mut()) {
        (Some(now), Ok((_, mut sprite, mut transform))) => {
            let full = tint(now.spec.kind);
            sprite.color = full.with_alpha(full.alpha() * now.strength());
            transform.translation = at;
        }
        (Some(_), Err(_)) => {
            commands.spawn((
                Haze,
                Sprite::from_color(Color::NONE, Vec2::splat(HAZE_SIDE)),
                Transform::from_translation(at),
                DespawnOnExit(GameState::InRun),
            ));
        }
        (None, Ok((entity, ..))) => commands.entity(entity).despawn(),
        (None, Err(_)) => {}
    }
}

/// The fog sprite, `thickness` from 0 (lifted) to 1 (closed in).
#[derive(Component, Debug)]
struct Veil {
    thickness: f32,
}

/// Brings the fog in while a fogging boss lives, follows the hero with
/// it, and lifts it once none is left.
fn veil(
    time: Res<Time<Real>>,
    library: Res<SpriteLibrary>,
    stats: Res<RunStats>,
    bosses: Query<(&Fog, &Health), With<Dragon>>,
    hero: Query<&Transform, (With<Player>, Without<Veil>)>,
    mut veils: Query<(Entity, &mut Veil, &mut Sprite, &mut Transform)>,
    mut commands: Commands,
) {
    // The narrowest view of the fogging bosses alive and the mist about.
    let mist = stats.weather.now.filter(|now| now.left > FADE_SECONDS).and_then(|now| now.spec.sight);
    let view = bosses
        .iter()
        .filter(|(_, health)| !health.is_dead())
        .map(|(fog, _)| fog.view)
        .chain(mist)
        .min_by(f32::total_cmp);
    let Ok(hero) = hero.single() else { return };
    let at = hero.translation.truncate().extend(FOG_Z);
    let step = time.delta_secs() / FADE_SECONDS;
    let Ok((entity, mut veil, mut sprite, mut transform)) = veils.single_mut() else {
        if let Some(view) = view {
            commands.spawn((
                Veil { thickness: 0.0 },
                Sprite { color: Color::WHITE.with_alpha(0.0), ..library.sprite(SpriteId::FogVeil) },
                Transform::from_translation(at).with_scale(Vec3::splat(view / FOG_CLEAR)),
                DespawnOnExit(GameState::InRun),
            ));
        }
        return;
    };
    veil.thickness =
        if view.is_some() { veil.thickness + step } else { veil.thickness - step }.clamp(0.0, 1.0);
    if veil.thickness <= 0.0 && view.is_none() {
        commands.entity(entity).despawn();
        return;
    }
    sprite.color = Color::WHITE.with_alpha(veil.thickness);
    transform.translation = at;
    if let Some(view) = view {
        transform.scale = Vec3::splat(view / FOG_CLEAR);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;
    use emberbound_domain::bestiary::BossKind;

    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, plugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)));
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.world_mut().spawn((Player, Transform::from_xyz(40.0, 30.0, 0.0)));
        app.update();
        app
    }

    fn veil(app: &mut App) -> Option<(f32, Vec3, Vec3)> {
        let world = app.world_mut();
        let mut veils = world.query::<(&Veil, &Transform)>();
        veils.iter(world).next().map(|(veil, at)| (veil.thickness, at.translation, at.scale))
    }

    #[test]
    fn the_weather_tints_the_view_while_it_lasts() {
        use emberbound_core::GameRng;
        use emberbound_domain::profile::RealmId;
        use emberbound_domain::weather::WeatherRules;
        let mut app = app();
        let hazes = |app: &mut App| {
            app.update();
            app.update();
            let world = app.world_mut();
            world
                .query_filtered::<&Sprite, With<Haze>>()
                .iter(world)
                .map(|haze| haze.color.alpha())
                .collect::<Vec<_>>()
        };
        assert!(hazes(&mut app).is_empty());
        let (rules, mut rng) = (WeatherRules::shipped(), GameRng::new(3));
        let mut step = |app: &mut App, dt: f32| {
            let mut stats = app.world_mut().resource_mut::<RunStats>();
            stats.weather.step(dt, &rules, RealmId::Sunscar, None, false, &mut rng);
        };
        step(&mut app, rules.after.1);
        step(&mut app, rules.lasts / 2.0);
        assert_eq!(hazes(&mut app), [tint(WeatherKind::Sandstorm).alpha()]);
        step(&mut app, rules.lasts);
        assert!(hazes(&mut app).is_empty(), "gone with it");
    }

    #[test]
    fn fog_closes_in_round_the_hero_while_a_fogging_boss_lives_and_lifts_after() {
        let mut app = app();
        for _ in 0..3 {
            app.update();
        }
        assert!(veil(&mut app).is_none(), "no fog without a boss that brings it");

        let witch = app
            .world_mut()
            .spawn((
                Dragon { kind: BossKind::BogWitch, xp_reward: 0 },
                Fog { view: 64.0 },
                Health::full(100.0),
            ))
            .id();
        for _ in 0..12 {
            app.update();
        }
        let (thickness, at, scale) = veil(&mut app).expect("the fog closes in");
        assert_eq!(thickness, 1.0);
        assert_eq!(at.truncate(), Vec2::new(40.0, 30.0), "round the hero");
        assert_eq!(scale.x, 64.0 / FOG_CLEAR, "its clear hole is the boss's view");

        app.world_mut().despawn(witch);
        for _ in 0..12 {
            app.update();
        }
        assert!(veil(&mut app).is_none(), "the fog lifts once the boss is gone");
    }
}
