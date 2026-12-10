//! A radiant breath (Aurelion's): in place of bolts, a beam of light swept
//! through an arc centred on the dragon's target. It strikes every foe it
//! touches once per sweep, pushing them away from the dragon, and fades once
//! the sweep is done.

use bevy::prelude::*;
use emberbound_core::{
    Body, DamageRequest, FxKind, FxRequest, GameState, Health, Invulnerable, SpriteId, SpriteLibrary, Team,
    layer,
};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::companion::Beam;

const BEAM_FPS: f32 = 12.0;
/// The beam sprite's length in pixels; it is stretched to the beam's reach.
const SPRITE_LENGTH: f32 = 32.0;

/// A beam being swept.
#[derive(Component, Debug)]
pub struct Sweep {
    /// Where it shines from: the dragon's muzzle when it breathed. It stays
    /// put for the short sweep rather than following the dragon.
    origin: Vec2,
    /// The angle it starts at, and how far it turns (signed, radians).
    from: f32,
    turn: f32,
    reach: f32,
    width: f32,
    seconds: f32,
    elapsed: f32,
    /// The angle it reached by the previous step.
    angle: f32,
    attack: AttackProfile,
    /// Foes already struck by this sweep.
    struck: Vec<Entity>,
}

impl Sweep {
    /// A sweep of `beam` from `origin`, centred on `aim`, for a volley of
    /// `bolts`: it turns `bolts` times its arc, in as many times its time.
    pub fn new(origin: Vec2, aim: Vec2, beam: Beam, bolts: u32, attack: AttackProfile) -> Self {
        let turn = beam.arc * bolts as f32;
        let from = aim.to_angle() - turn / 2.0;
        Self {
            origin,
            from,
            turn,
            reach: beam.reach,
            width: beam.width,
            seconds: beam.seconds * bolts as f32,
            elapsed: 0.0,
            angle: from,
            attack,
            struck: Vec::new(),
        }
    }

    fn transform(&self, angle: f32) -> Transform {
        let heading = Vec2::from_angle(angle);
        Transform::from_translation((self.origin + heading * self.reach / 2.0).extend(layer::PROJECTILE))
            .with_rotation(Quat::from_rotation_z(angle))
            .with_scale(Vec3::new(self.reach / SPRITE_LENGTH, 1.0, 1.0))
    }

    /// Whether a foe `radius` wide at `at` is touched by the beam as it
    /// turned from `before` to `after`: either it lies inside the slice of
    /// circle swept between them, or the beam's body covers it now.
    fn touches(&self, at: Vec2, radius: f32, before: f32, after: f32) -> bool {
        let offset = at - self.origin;
        let distance = offset.length();
        if distance > self.reach + radius {
            return false;
        }
        let heading = Vec2::from_angle(after);
        // Distance from the beam's line segment.
        let along = offset.dot(heading).clamp(0.0, self.reach);
        if offset.distance(heading * along) <= self.width / 2.0 + radius {
            return true;
        }
        // Inside the slice swept this step (signed angles from `before`).
        let swept = after - before;
        let into = Vec2::from_angle(before).angle_to(offset);
        if swept >= 0.0 { (0.0..=swept).contains(&into) } else { (swept..=0.0).contains(&into) }
    }
}

/// Starts a sweep: the beam appears at its first angle.
pub(crate) fn kindle(commands: &mut Commands, library: &SpriteLibrary, sweep: Sweep) {
    commands.spawn((
        library.animated(SpriteId::SunBeam, BEAM_FPS),
        sweep.transform(sweep.from),
        sweep,
        DespawnOnExit(GameState::InRun),
    ));
}

/// Turns every beam on and strikes each foe it touches for the first time;
/// a beam whose sweep is done goes out.
pub fn sweep(
    time: Res<Time>,
    mut beams: Query<(Entity, &mut Sweep, &mut Transform)>,
    targets: Query<(Entity, &Transform, &Team, &Health, &Body, Has<Invulnerable>), Without<Sweep>>,
    mut damage: MessageWriter<DamageRequest>,
    mut fx: MessageWriter<FxRequest>,
    mut commands: Commands,
) {
    for (entity, mut sweep, mut transform) in &mut beams {
        sweep.elapsed += time.delta_secs();
        let done = sweep.elapsed >= sweep.seconds;
        let before = sweep.angle;
        let after = sweep.from + sweep.turn * (sweep.elapsed / sweep.seconds).min(1.0);
        for (target, at, team, health, body, invulnerable) in &targets {
            let at = at.translation.truncate();
            if *team != Team::Horde
                || health.is_dead()
                || invulnerable
                || sweep.struck.contains(&target)
                || !sweep.touches(at, body.radius, before, after)
            {
                continue;
            }
            damage.write(DamageRequest { target, attack: sweep.attack, origin: sweep.origin });
            fx.write(FxRequest::at(FxKind::HitSpark, at));
            sweep.struck.push(target);
        }
        sweep.angle = after;
        *transform = sweep.transform(after);
        if done {
            commands.entity(entity).try_despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;
    use std::time::Duration;

    use bevy::ecs::system::RunSystemOnce;
    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;

    use super::*;

    const FRAME: Duration = Duration::from_millis(50);
    const BEAM: Beam = Beam { reach: 80.0, width: 6.0, arc: 0.6, seconds: 0.3 };
    const BLOW: AttackProfile = AttackProfile::flat(5.0, 20.0);
    const BODY: Body = Body { radius: 6.0, walks: true };

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
            .add_systems(Update, sweep);
        app.update();
        app
    }

    fn breathe(app: &mut App, aim: Vec2, bolts: u32) {
        app.world_mut()
            .run_system_once(move |mut commands: Commands, library: Res<SpriteLibrary>| {
                kindle(&mut commands, &library, Sweep::new(Vec2::ZERO, aim, BEAM, bolts, BLOW));
            })
            .unwrap();
    }

    fn spawn(app: &mut App, at: Vec2, team: Team) -> Entity {
        let transform = Transform::from_translation(at.extend(0.0));
        app.world_mut().spawn((transform, team, Health::full(20.0), BODY)).id()
    }

    fn hits(app: &mut App) -> Vec<Entity> {
        app.world_mut().resource_mut::<Messages<DamageRequest>>().drain().map(|hit| hit.target).collect()
    }

    fn beams(app: &mut App) -> usize {
        app.world_mut().query::<&Sweep>().iter(app.world()).count()
    }

    #[test]
    fn a_sweep_strikes_every_foe_in_its_arc_once_then_goes_out() {
        let mut app = app();
        // Within the arc (0.6 rad around +x), near and far; one beyond
        // reach, one outside the arc, and a friend.
        let near = spawn(&mut app, Vec2::new(20.0, -4.0), Team::Horde);
        let far = spawn(&mut app, Vec2::from_angle(0.25) * 75.0, Team::Horde);
        let beyond = spawn(&mut app, Vec2::X * 100.0, Team::Horde);
        let aside = spawn(&mut app, Vec2::Y * 40.0, Team::Horde);
        let friend = spawn(&mut app, Vec2::X * 30.0, Team::Hero);
        breathe(&mut app, Vec2::X, 1);
        let mut struck = Vec::new();
        for _ in 0..10 {
            app.update();
            struck.extend(hits(&mut app));
        }
        struck.sort();
        let mut expected = vec![near, far];
        expected.sort();
        assert_eq!(struck, expected, "each foe in the arc exactly once");
        assert!(![beyond, aside, friend].iter().any(|e| struck.contains(e)));
        assert_eq!(beams(&mut app), 0, "the beam went out");
    }

    #[test]
    fn a_grown_dragon_sweeps_wider() {
        // 50 degrees off the aim: outside a hatchling's 0.6 rad, inside a
        // drake's 1.8 rad.
        for (bolts, reached) in [(1, false), (3, true)] {
            let mut app = app();
            let off = spawn(&mut app, Vec2::from_angle(0.85) * 40.0, Team::Horde);
            breathe(&mut app, Vec2::X, bolts);
            let mut struck = Vec::new();
            for _ in 0..30 {
                app.update();
                struck.extend(hits(&mut app));
            }
            assert_eq!(struck.contains(&off), reached, "{bolts} bolts");
        }
    }

    #[test]
    fn a_fast_sweep_never_skips_a_foe_between_steps() {
        let mut app = app();
        // A foe at the tip, where one step turns the beam furthest.
        let tip = spawn(&mut app, Vec2::from_angle(FRAC_PI_2 * 0.1) * 78.0, Team::Horde);
        app.world_mut().get_mut::<Body>(tip).unwrap().radius = 0.5;
        app.world_mut()
            .run_system_once(|mut commands: Commands, library: Res<SpriteLibrary>| {
                // Turns 2 rad in one step: far more than the beam is wide.
                let beam = Beam { arc: 2.0, seconds: 0.05, ..BEAM };
                kindle(&mut commands, &library, Sweep::new(Vec2::ZERO, Vec2::X, beam, 1, BLOW));
            })
            .unwrap();
        app.update();
        assert_eq!(hits(&mut app), vec![tip]);
    }
}
