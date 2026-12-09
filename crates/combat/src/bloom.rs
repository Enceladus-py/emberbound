//! Mossback's healing moss: where one of his spores lands (on a foe, or at
//! the end of its flight; see [`crate::projectile::fizzle`]) a patch of moss
//! grows for a while. The hero standing in any patch heals; patches that
//! overlap don't add up.

use bevy::prelude::*;
use emberbound_core::{Body, GameState, Health, Player, SpriteId, SpriteLibrary, layer};
use emberbound_domain::companion::Bloom;

const PATCH_FPS: f32 = 3.0;
/// Moss lies on the ground, under everything standing on it.
const PATCH_Z: f32 = layer::SHADOW + 0.4;
/// Alpha steps of the fade-out over the last third of a patch's life (few
/// steps keep the `Sprite` unchanged on most frames, see `wake`).
const FADE_STEPS: f32 = 6.0;

/// One patch of healing moss.
#[derive(Component, Debug)]
pub struct MossPatch {
    bloom: Bloom,
    life: Timer,
}

/// Grows a patch of `bloom` at `at`, drawn as wide as it heals.
pub(crate) fn sprout(commands: &mut Commands, library: &SpriteLibrary, at: Vec2, bloom: Bloom) {
    let scale = 2.0 * bloom.radius / library.size(SpriteId::MossPatch).x;
    commands.spawn((
        library.animated(SpriteId::MossPatch, PATCH_FPS),
        Transform::from_translation(at.extend(PATCH_Z)).with_scale(Vec3::new(scale, scale, 1.0)),
        MossPatch { bloom, life: Timer::from_seconds(bloom.seconds, TimerMode::Once) },
        DespawnOnExit(GameState::InRun),
    ));
}

/// Heals the hero standing in moss, by the strongest patch they stand in,
/// then ages every patch, fading it over its last third and removing it
/// once it is gone. `heal` never revives, so a fallen hero stays down.
pub fn mend(
    time: Res<Time>,
    mut patches: Query<(Entity, &Transform, &mut MossPatch, Option<&mut Sprite>)>,
    mut hero: Single<(&Transform, &Body, &mut Health), (With<Player>, Without<MossPatch>)>,
    mut commands: Commands,
) {
    let (at, body, health) = &mut *hero;
    let feet = at.translation.truncate();
    let heal = patches
        .iter()
        .filter(|(_, patch_at, patch, _)| {
            patch_at.translation.truncate().distance(feet) <= patch.bloom.radius + body.radius
        })
        .map(|(_, _, patch, _)| patch.bloom.heal)
        .fold(0.0_f32, f32::max);
    if heal > 0.0 {
        health.heal(heal * time.delta_secs());
    }
    for (entity, _, mut patch, sprite) in &mut patches {
        if patch.life.tick(time.delta()).is_finished() {
            commands.entity(entity).try_despawn();
            continue;
        }
        let left = patch.life.remaining_secs() / patch.bloom.seconds;
        let alpha = ((left * 3.0).min(1.0) * FADE_STEPS).ceil() / FADE_STEPS;
        if let Some(mut sprite) = sprite
            && sprite.color.alpha() != alpha
        {
            sprite.color.set_alpha(alpha);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    const BLOOM: Bloom = Bloom { radius: 10.0, seconds: 1.0, heal: 5.0 };

    fn app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .add_systems(Update, mend);
        let mut health = Health::full(100.0);
        health.damage(50.0);
        let hero = app
            .world_mut()
            .spawn((Player, Body { radius: 4.0, walks: true }, health, Transform::default()))
            .id();
        // The first update only starts the clock.
        app.update();
        (app, hero)
    }

    fn grow(app: &mut App, at: Vec2, bloom: Bloom) {
        app.world_mut().spawn((
            Transform::from_translation(at.extend(0.0)),
            MossPatch { bloom, life: Timer::from_seconds(bloom.seconds, TimerMode::Once) },
        ));
    }

    fn health(app: &App, hero: Entity) -> f32 {
        app.world().get::<Health>(hero).unwrap().current()
    }

    fn patches(app: &mut App) -> usize {
        app.world_mut().query::<&MossPatch>().iter(app.world()).count()
    }

    #[test]
    fn the_hero_heals_standing_in_moss_by_the_strongest_patch_only() {
        let (mut app, hero) = app();
        grow(&mut app, Vec2::new(13.0, 0.0), BLOOM);
        grow(&mut app, Vec2::new(-5.0, 0.0), Bloom { heal: 2.0, ..BLOOM });
        app.update();
        assert!((health(&app, hero) - 50.5).abs() < 1e-4, "{}", health(&app, hero));
    }

    #[test]
    fn moss_out_of_reach_heals_nothing_and_withers_away() {
        let (mut app, hero) = app();
        grow(&mut app, Vec2::new(15.0, 0.0), BLOOM);
        for _ in 0..9 {
            app.update();
        }
        assert_eq!(health(&app, hero), 50.0);
        assert_eq!(patches(&mut app), 1, "still growing");
        app.update();
        app.update();
        assert_eq!(patches(&mut app), 0, "gone after its seconds");
    }

    #[test]
    fn moss_never_revives_a_fallen_hero() {
        let (mut app, hero) = app();
        app.world_mut().get_mut::<Health>(hero).unwrap().damage(1_000.0);
        grow(&mut app, Vec2::ZERO, BLOOM);
        app.update();
        assert!(app.world().get::<Health>(hero).unwrap().is_dead());
    }
}
