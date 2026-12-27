//! Floating damage numbers.
//!
//! Each number is a text to lay out and draw, and a sweep through a horde
//! hits dozens of monsters at once, so the numbers alive at once are capped
//! (#70), lower on Low graphics quality. Past the cap a blow on a monster
//! shows no number; a blow on the hero always does.

use bevy::prelude::*;
use bevy::sprite::Text2dShadow;
use emberbound_core::{ActorKind, DamageApplied, FxRng, GameState, PlayerProfile, ViewAngle, layer};
use emberbound_domain::ports::RandomSource;
use emberbound_domain::profile::GraphicsQuality;

use crate::theme;

const LIFETIME: f32 = 0.6;
/// World units a number rises over its life.
const RISE: f32 = 14.0;
/// Rasterised large and scaled down: world units are art pixels, so text
/// drawn at its natural size would be huge, and a tiny font would be blurry.
/// At [`SCALE`] one font pixel is one art pixel.
const FONT_SIZE: f32 = 40.0;
const SCALE: f32 = 0.2;
const CRITICAL_SCALE: f32 = 0.3;
/// Horizontal scatter so stacked hits stay legible.
const JITTER: f32 = 5.0;

/// Numbers on monsters alive at once, by graphics quality.
pub(crate) fn cap(quality: GraphicsQuality) -> usize {
    match quality {
        GraphicsQuality::Low => 24,
        GraphicsQuality::High => 80,
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (spawn_numbers.run_if(not(emberbound_core::catching_up)), float_numbers)
            .chain()
            .run_if(in_state(GameState::InRun)),
    );
}

#[derive(Component)]
struct DamageNumber {
    age: f32,
    origin: Vec2,
    scale: f32,
}

fn spawn_numbers(
    mut commands: Commands,
    mut hits: MessageReader<DamageApplied>,
    mut rng: ResMut<FxRng>,
    profile: Res<PlayerProfile>,
    numbers: Query<(), With<DamageNumber>>,
) {
    let cap = cap(profile.settings.graphics);
    let mut live = numbers.iter().count();
    for hit in hits.read() {
        if live >= cap && hit.victim != ActorKind::Hero {
            continue;
        }
        live += 1;
        let amount = hit.amount.round().max(1.0);
        let (text, color, scale) = match (hit.victim, hit.critical) {
            (ActorKind::Hero, _) => (format!("{amount:.0}"), theme::HEALTH, SCALE),
            (_, true) => (format!("{amount:.0}!"), theme::XP, CRITICAL_SCALE),
            (_, false) => (format!("{amount:.0}"), Color::WHITE, SCALE),
        };
        // Above the blow on the screen, however the world is turned (#339).
        let origin = hit.position + ViewAngle::get().to_ground(Vec2::new(rng.range(-JITTER, JITTER), 6.0));
        commands.spawn((
            DespawnOnExit(GameState::InRun),
            DamageNumber { age: 0.0, origin, scale },
            Text2d::new(text),
            theme::text_font(FONT_SIZE),
            TextColor(color),
            Text2dShadow { offset: Vec2::new(5.0, -5.0), color: Color::BLACK.with_alpha(0.85) },
            upright(origin.extend(layer::FX + 1.0), scale),
        ));
    }
}

/// A number at `at`, `scale` times its size, standing square on the screen
/// however the camera turns and squashes the world (#339).
fn upright(at: Vec3, scale: f32) -> Transform {
    let (rotation, squash) = ViewAngle::get().camera();
    Transform { translation: at, rotation, scale: squash * scale }
}

fn float_numbers(
    time: Res<Time>,
    mut commands: Commands,
    mut numbers: Query<(Entity, &mut DamageNumber, &mut Transform, &mut TextColor, &mut Text2dShadow)>,
) {
    for (entity, mut number, mut transform, mut color, mut shadow) in &mut numbers {
        number.age += time.delta_secs();
        let t = number.age / LIFETIME;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        // Rise quickly, then hang; pop in slightly oversized.
        let rise = RISE * (1.0 - (1.0 - t).powi(2));
        let pop = 1.0 + 0.35 * (1.0 - t * 5.0).max(0.0);
        let alpha = (1.0 - (t - 0.5).max(0.0) * 2.0).clamp(0.0, 1.0);
        let at = number.origin + ViewAngle::get().to_ground(Vec2::Y * rise);
        *transform = upright(at.extend(transform.translation.z), number.scale * pop);
        color.0.set_alpha(alpha);
        shadow.color.set_alpha(0.85 * alpha);
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::bestiary::MonsterKind;

    use super::*;

    fn hit(victim: ActorKind) -> DamageApplied {
        DamageApplied {
            target: Entity::PLACEHOLDER,
            victim,
            amount: 3.0,
            critical: false,
            position: Vec2::ZERO,
            fatal: false,
        }
    }

    #[test]
    fn a_sweep_through_a_horde_shows_no_more_numbers_than_the_cap_but_every_blow_on_the_hero() {
        for quality in GraphicsQuality::ALL {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, StatesPlugin))
                .init_resource::<Assets<Image>>()
                .init_resource::<Assets<TextureAtlasLayout>>()
                .add_plugins((CorePlugin, plugin));
            app.world_mut().resource_mut::<PlayerProfile>().settings.graphics = quality;
            app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
            app.update();
            for _ in 0..200 {
                app.world_mut().write_message(hit(ActorKind::Monster(MonsterKind::Slime)));
            }
            app.world_mut().write_message(hit(ActorKind::Hero));
            app.update();
            let world = app.world_mut();
            let shown = world.query::<&DamageNumber>().iter(world).count();
            assert_eq!(shown, cap(quality) + 1, "{quality:?}: the cap, and the hero's own blow");
        }
    }
}
