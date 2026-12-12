//! The fog a boss veils the valley in (Sazkara's Bog witch, [`Fog`]):
//! while such a boss lives, mist closes in round the hero until only its
//! `view` can be seen, and when it falls the mist lifts. Purely cosmetic:
//! it reads gameplay, never changes it.

use bevy::prelude::*;
use emberbound_core::{Dragon, Fog, GameState, Health, Player, SpriteId, SpriteLibrary, layer};
use emberbound_pixelart::FOG_CLEAR;

/// Seconds the fog takes to close in, or to lift.
const FADE_SECONDS: f32 = 1.5;
/// Above every actor, projectile and effect in the world (the HUD stays
/// above it).
const FOG_Z: f32 = layer::FX + 5.0;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Update, veil.run_if(in_state(GameState::InRun)));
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
    bosses: Query<(&Fog, &Health), With<Dragon>>,
    hero: Query<&Transform, (With<Player>, Without<Veil>)>,
    mut veils: Query<(Entity, &mut Veil, &mut Sprite, &mut Transform)>,
    mut commands: Commands,
) {
    // The narrowest view of the fogging bosses alive.
    let view =
        bosses.iter().filter(|(_, health)| !health.is_dead()).map(|(fog, _)| fog.view).min_by(f32::total_cmp);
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
