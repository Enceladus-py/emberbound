//! A foe knocked into something (#556): dust where they met and two sparks
//! circling the head of whoever is dazed. The dragon duet (#557): a golden
//! ring under the foe the dragon marked, and the burst's ring of fire (the
//! word over it is `pickup_text`'s). Purely cosmetic.

use std::f32::consts::TAU;

use bevy::prelude::*;
use emberbound_core::{
    Body, Crashed, Dazed, DuetMark, DuetStruck, FxKind, FxRequest, GameState, SpriteId, SpriteLibrary,
    Tuning, layer,
};

use crate::theme;

/// How far crash dust scatters, in world units.
const DUST_SPREAD: f32 = 4.0;
/// Sparks round a dazed head, their turns a second, and their path.
const STARS: usize = 2;
const STAR_TURNS: f32 = 1.4;
const STAR_PATH: Vec2 = Vec2::new(6.0, 2.0);
/// How far above the middle of a body of radius 1 they circle.
const STAR_HEIGHT: f32 = 1.8;
/// The mark's ring: its size for a body of radius 1 and its pulses a second.
const RING_SCALE: f32 = 0.24;
const RING_PULSE: f32 = 2.5;
const RING_FPS: f32 = 18.0;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (kick_up_dust, burst, (light_marked, crown_dazed).chain())
            .run_if(in_state(GameState::InRun))
            .run_if(not(emberbound_core::catching_up)),
    );
}

fn kick_up_dust(mut crashed: MessageReader<Crashed>, mut fx: MessageWriter<FxRequest>) {
    for crash in crashed.read() {
        fx.write(FxRequest::at(FxKind::HitSpark, crash.position));
        fx.write(FxRequest::scattered(FxKind::DeathPuff, crash.position, DUST_SPREAD));
    }
}

fn burst(
    mut duets: MessageReader<DuetStruck>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    mut fx: MessageWriter<FxRequest>,
    mut commands: Commands,
) {
    let radius = tuning.progression.duet.radius;
    for duet in duets.read() {
        let scale = 2.0 * radius / library.size(SpriteId::FlameNova).x;
        commands.spawn((
            DespawnOnExit(GameState::InRun),
            library.one_shot(SpriteId::FlameNova, RING_FPS),
            Transform::from_translation(duet.position.extend(layer::FX)).with_scale(Vec3::splat(scale)),
        ));
        fx.write(FxRequest::at(FxKind::EmberBurst, duet.position));
    }
}

/// The ring under the marked foe, a child so that it follows it.
#[derive(Component)]
struct MarkRing;

fn light_marked(
    time: Res<Time>,
    library: Res<SpriteLibrary>,
    marked: Query<(Entity, &Body), With<DuetMark>>,
    mut rings: Query<(Entity, &ChildOf, &mut Sprite), With<MarkRing>>,
    mut commands: Commands,
) {
    let pulse = 0.5 + 0.5 * (time.elapsed_secs() * RING_PULSE * TAU).sin();
    let color = theme::XP.with_alpha(0.7 + 0.3 * pulse);
    let mut lit = Vec::new();
    for (ring, parent, mut sprite) in &mut rings {
        if marked.contains(parent.parent()) {
            lit.push(parent.parent());
            sprite.color = color;
        } else {
            commands.entity(ring).despawn();
        }
    }
    for (foe, body) in marked.iter().filter(|(foe, _)| !lit.contains(foe)) {
        commands.entity(foe).with_child((
            MarkRing,
            Sprite { color, ..library.sprite(SpriteId::SafeRing) },
            Transform::from_xyz(0.0, 0.0, -0.5).with_scale(Vec3::splat(RING_SCALE * body.radius)),
        ));
    }
}

/// One of the sparks round a dazed head, by where on the circle it began.
#[derive(Component)]
struct DazeStar(f32);

fn crown_dazed(
    time: Res<Time>,
    library: Res<SpriteLibrary>,
    dazed: Query<(Entity, &Body), With<Dazed>>,
    mut stars: Query<(Entity, &ChildOf, &DazeStar, &mut Transform)>,
    mut commands: Commands,
) {
    let place = |phase: f32, body: &Body| {
        let turn = Vec2::from_angle((phase + time.elapsed_secs() * STAR_TURNS) * TAU);
        (turn * STAR_PATH + Vec2::Y * STAR_HEIGHT * body.radius).extend(0.5)
    };
    let mut crowned = Vec::new();
    for (star, parent, phase, mut transform) in &mut stars {
        if let Ok((foe, body)) = dazed.get(parent.parent()) {
            crowned.push(foe);
            transform.translation = place(phase.0, body);
        } else {
            commands.entity(star).despawn();
        }
    }
    for (foe, body) in dazed.iter().filter(|(foe, _)| !crowned.contains(foe)) {
        for star in 0..STARS {
            let phase = star as f32 / STARS as f32;
            commands.entity(foe).with_child((
                DazeStar(phase),
                Sprite { color: theme::XP, ..library.sprite(SpriteId::Spark) },
                Transform::from_translation(place(phase, body)),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    #[test]
    fn a_mark_and_a_daze_show_once_and_go_with_their_time() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, plugin));
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        let parts = (Transform::default(), Body { radius: 5.0, walks: true });
        let foe = app.world_mut().spawn((parts, DuetMark { remaining: 1.0 }, Dazed { remaining: 1.0 })).id();
        let shown = |app: &mut App| {
            app.update();
            app.update();
            let world = app.world_mut();
            let rings = world.query::<&MarkRing>().iter(world).count();
            (rings, world.query::<&DazeStar>().iter(world).count())
        };
        assert_eq!(shown(&mut app), (1, STARS));
        app.world_mut().entity_mut(foe).remove::<(DuetMark, Dazed)>();
        assert_eq!(shown(&mut app), (0, 0));
    }
}
