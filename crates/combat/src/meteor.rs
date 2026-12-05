//! The Meteor Rod's meteors: [`crate::sword`] calls one down where the hero
//! aims and marks the spot on the ground; a moment later it lands and burns
//! everything of the horde around the impact, pushing it away.

use bevy::prelude::*;
use emberbound_core::{
    Body, DamageRequest, FxKind, FxRequest, GameState, Health, SpriteId, SpriteLibrary, Team, layer,
};
use emberbound_domain::combat::AttackProfile;

/// Seconds between the call and the impact.
pub(crate) const FALL_SECONDS: f32 = 0.6;
const MARK_FPS: f32 = 6.0;
const IMPACT_FPS: f32 = 16.0;
/// The mark lies on the ground, under everything standing on it.
const MARK_Z: f32 = layer::SHADOW + 0.5;

/// A meteor on its way down to where it sits.
#[derive(Component)]
pub struct Meteor {
    attack: AttackProfile,
    radius: f32,
    fall: Timer,
}

/// Calls a meteor down at `at`, landing in [`FALL_SECONDS`] with an impact
/// of `radius` world units.
pub(crate) fn call(
    commands: &mut Commands,
    library: &SpriteLibrary,
    at: Vec2,
    attack: AttackProfile,
    radius: f32,
) {
    let scale = 2.0 * radius / library.size(SpriteId::MeteorMark).x;
    commands.spawn((
        library.animated(SpriteId::MeteorMark, MARK_FPS),
        Transform::from_translation(at.extend(MARK_Z)).with_scale(Vec3::new(scale, scale, 1.0)),
        Meteor { attack, radius, fall: Timer::from_seconds(FALL_SECONDS, TimerMode::Once) },
        DespawnOnExit(GameState::InRun),
    ));
}

/// Lands every meteor whose time has come.
pub fn land(
    time: Res<Time>,
    library: Res<SpriteLibrary>,
    mut meteors: Query<(Entity, &Transform, &mut Meteor)>,
    targets: Query<(Entity, &Transform, &Team, &Health, &Body), Without<Meteor>>,
    mut commands: Commands,
    mut damage: MessageWriter<DamageRequest>,
    mut fx: MessageWriter<FxRequest>,
) {
    for (entity, transform, mut meteor) in &mut meteors {
        if !meteor.fall.tick(time.delta()).is_finished() {
            continue;
        }
        let impact = transform.translation.truncate();
        for (target, at, team, health, body) in &targets {
            let caught = at.translation.truncate().distance(impact) <= meteor.radius + body.radius;
            if *team == Team::Horde && !health.is_dead() && caught {
                damage.write(DamageRequest { target, attack: meteor.attack, origin: impact });
            }
        }
        let scale = 2.0 * meteor.radius / library.size(SpriteId::FlameNova).x;
        commands.spawn((
            library.one_shot(SpriteId::FlameNova, IMPACT_FPS),
            Transform::from_translation(impact.extend(layer::FX)).with_scale(Vec3::new(scale, scale, 1.0)),
            DespawnOnExit(GameState::InRun),
        ));
        fx.write(FxRequest::at(FxKind::EmberBurst, impact));
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::ecs::system::RunSystemOnce;
    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;

    use super::*;

    const BODY: Body = Body { radius: 5.0, walks: true };
    const BLOW: AttackProfile = AttackProfile::flat(30.0, 100.0);

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .add_systems(Update, land);
        app
    }

    fn spawn(app: &mut App, team: Team, at: Vec2) -> Entity {
        let transform = Transform::from_translation(at.extend(0.0));
        app.world_mut().spawn((team, Health::full(50.0), BODY, transform)).id()
    }

    fn hits(app: &mut App) -> Vec<DamageRequest> {
        app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().collect()
    }

    fn meteors(app: &mut App) -> usize {
        let world = app.world_mut();
        world.query::<&Meteor>().iter(world).count()
    }

    #[test]
    fn a_meteor_lands_after_a_moment_and_burns_what_is_around_the_impact() {
        let mut app = app();
        let impact = Vec2::new(50.0, 0.0);
        let centre = spawn(&mut app, Team::Horde, impact);
        let edge = spawn(&mut app, Team::Horde, impact + Vec2::new(0.0, 20.0 + BODY.radius));
        spawn(&mut app, Team::Horde, impact + Vec2::new(0.0, 20.0 + BODY.radius + 1.0));
        spawn(&mut app, Team::Hero, impact);
        app.world_mut()
            .run_system_once(move |mut commands: Commands, library: Res<SpriteLibrary>| {
                call(&mut commands, &library, impact, BLOW, 20.0);
            })
            .unwrap();
        assert_eq!(meteors(&mut app), 1);

        // 100 ms a frame (the first frames may have no time): it falls for
        // a while, then lands all at once.
        let mut frames = 0;
        let blows = loop {
            app.update();
            frames += 1;
            let blows = hits(&mut app);
            if !blows.is_empty() || frames > 20 {
                break blows;
            }
            assert_eq!(meteors(&mut app), 1, "still falling");
        };
        assert!(frames >= (FALL_SECONDS * 10.0).round() as u32, "after {frames} frames");
        let targets: Vec<Entity> = blows.iter().map(|blow| blow.target).collect();
        assert_eq!(targets, vec![centre, edge], "the horde in the impact, never the hero");
        assert!(blows.iter().all(|blow| blow.origin == impact && blow.attack.damage == BLOW.damage));
        assert_eq!(meteors(&mut app), 0, "a landed meteor is gone");

        app.update();
        assert!(hits(&mut app).is_empty(), "it lands once");
    }
}
