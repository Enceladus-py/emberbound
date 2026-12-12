//! Ground blows: the Meteor Rod's meteors and the Warhammer's slams.
//! [`crate::sword`] calls a meteor down where the hero aims and marks the
//! spot on the ground; a moment later it lands and burns everything of the
//! horde around the impact, pushing it away. A warhammer's slam is the same
//! blow, charged for a shorter moment while the hammer comes down, with no
//! mark and a shockwave of dust and stone instead of fire.

use bevy::prelude::*;
use emberbound_core::{
    Body, DamageRequest, FxKind, FxRequest, GameState, Health, SpriteId, SpriteLibrary, Team, Tuning, layer,
};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::powers::SKYFALL_RADIUS;
use emberbound_domain::roster::{GroundPattern, WeaponId};

const MARK_FPS: f32 = 6.0;
const IMPACT_FPS: f32 = 16.0;
/// The mark lies on the ground, under everything standing on it.
const MARK_Z: f32 = layer::SHADOW + 0.5;

/// How a ground blow comes down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fall {
    /// A meteor from the sky, its landing marked on the ground (the Meteor Rod).
    Meteor,
    /// A warhammer's charged slam: quicker, unmarked, a shockwave of dust.
    Slam,
}

impl Fall {
    /// How `weapon`'s ground blow comes down.
    pub(crate) fn of(weapon: WeaponId) -> Self {
        match weapon {
            WeaponId::Warhammer => Fall::Slam,
            _ => Fall::Meteor,
        }
    }

    /// Seconds between the call and the impact: a meteor's fall, a
    /// hammer's swing (the roster's `patterns.ground`).
    pub(crate) fn seconds(self, ground: &GroundPattern) -> f32 {
        match self {
            Fall::Meteor => ground.meteor_seconds,
            Fall::Slam => ground.hammer_seconds,
        }
    }

    fn impact(self) -> (SpriteId, FxKind) {
        match self {
            Fall::Meteor => (SpriteId::FlameNova, FxKind::EmberBurst),
            Fall::Slam => (SpriteId::HammerQuake, FxKind::DeathPuff),
        }
    }
}

/// A ground blow on its way down to where it sits.
#[derive(Component)]
pub struct GroundBlow {
    attack: AttackProfile,
    /// The impact's radius, in world units.
    pub(crate) radius: f32,
    kind: Fall,
    fall: Timer,
}

/// Calls a ground blow down at `at`, landing in `seconds` (its
/// [`Fall::seconds`]) with an impact of `radius` world units. A meteor marks
/// the spot.
pub(crate) fn call(
    commands: &mut Commands,
    library: &SpriteLibrary,
    at: Vec2,
    attack: AttackProfile,
    radius: f32,
    kind: Fall,
    seconds: f32,
) {
    let meteor = GroundBlow { attack, radius, kind, fall: Timer::from_seconds(seconds, TimerMode::Once) };
    let mut transform = Transform::from_translation(at.extend(MARK_Z));
    if kind == Fall::Meteor {
        let scale = 2.0 * radius / library.size(SpriteId::MeteorMark).x;
        transform.scale = Vec3::new(scale, scale, 1.0);
    }
    let mut entity = commands.spawn((transform, meteor, DespawnOnExit(GameState::InRun)));
    if kind == Fall::Meteor {
        entity.insert(library.animated(SpriteId::MeteorMark, MARK_FPS));
    }
}

/// Lands every meteor whose time has come. Run variety: first hangs the
/// stars Tengri's Wrath called this step (see [`crate::skyfall`]).
pub fn land(
    time: Res<Time>,
    library: Res<SpriteLibrary>,
    mut meteors: Query<(Entity, &Transform, &mut GroundBlow)>,
    targets: Query<(Entity, &Transform, &Team, &Health, &Body), Without<GroundBlow>>,
    mut commands: Commands,
    mut damage: MessageWriter<DamageRequest>,
    mut fx: MessageWriter<FxRequest>,
    mut stars: ResMut<crate::skyfall::Stars>,
    tuning: Res<Tuning>,
) {
    let falls = Fall::Meteor.seconds(&tuning.roster.patterns.ground);
    for (at, attack) in stars.0.drain(..) {
        call(&mut commands, &library, at, attack, SKYFALL_RADIUS, Fall::Meteor, falls);
    }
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
        let (sprite, burst) = meteor.kind.impact();
        let scale = 2.0 * meteor.radius / library.size(sprite).x;
        commands.spawn((
            library.one_shot(sprite, IMPACT_FPS),
            Transform::from_translation(impact.extend(layer::FX)).with_scale(Vec3::new(scale, scale, 1.0)),
            DespawnOnExit(GameState::InRun),
        ));
        fx.write(FxRequest::at(burst, impact));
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
    use emberbound_domain::roster::Roster;

    use super::*;

    const BODY: Body = Body { radius: 5.0, walks: true };
    const BLOW: AttackProfile = AttackProfile::flat(30.0, 100.0);

    /// The shipped falls: a meteor's, a hammer's.
    fn ground() -> GroundPattern {
        Roster::shipped().patterns.ground
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .init_resource::<crate::skyfall::Stars>()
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
        world.query::<&GroundBlow>().iter(world).count()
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
                call(
                    &mut commands,
                    &library,
                    impact,
                    BLOW,
                    20.0,
                    Fall::Meteor,
                    Fall::Meteor.seconds(&ground()),
                );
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
        assert!(frames >= (ground().meteor_seconds * 10.0).round() as u32, "after {frames} frames");
        let targets: Vec<Entity> = blows.iter().map(|blow| blow.target).collect();
        assert_eq!(targets, vec![centre, edge], "the horde in the impact, never the hero");
        assert!(blows.iter().all(|blow| blow.origin == impact && blow.attack.damage == BLOW.damage));
        assert_eq!(meteors(&mut app), 0, "a landed meteor is gone");

        app.update();
        assert!(hits(&mut app).is_empty(), "it lands once");
    }

    #[test]
    fn a_warhammer_slam_lands_sooner_than_a_meteor_and_burns_the_same_ring() {
        let ground = ground();
        assert!(
            Fall::of(WeaponId::Warhammer).seconds(&ground) < Fall::of(WeaponId::MeteorRod).seconds(&ground)
        );
        assert_eq!(Fall::of(WeaponId::MeteorRod), Fall::Meteor);
        let mut app = app();
        let impact = Vec2::new(-20.0, 10.0);
        let inside = spawn(&mut app, Team::Horde, impact + Vec2::new(30.0, 0.0));
        spawn(&mut app, Team::Horde, impact + Vec2::new(0.0, 30.0 + BODY.radius + 1.0));
        app.world_mut()
            .run_system_once(move |mut commands: Commands, library: Res<SpriteLibrary>| {
                call(&mut commands, &library, impact, BLOW, 30.0, Fall::Slam, Fall::Slam.seconds(&ground));
            })
            .unwrap();
        let mut frames = 0;
        let blows = loop {
            app.update();
            frames += 1;
            let blows = hits(&mut app);
            if !blows.is_empty() || frames > 20 {
                break blows;
            }
        };
        assert!(frames >= (ground.hammer_seconds * 10.0).round() as u32, "after {frames} frames");
        assert!(frames < (ground.meteor_seconds * 10.0).round() as u32, "after {frames} frames");
        assert_eq!(blows.iter().map(|blow| blow.target).collect::<Vec<_>>(), vec![inside]);
        assert_eq!(meteors(&mut app), 0);
    }
}
