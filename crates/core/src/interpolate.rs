//! Render-side smoothing of fixed-step motion.
//!
//! Gameplay moves things in `FixedUpdate` at [`FIXED_HZ`], so on a 120 Hz
//! screen an actor would only move every other frame. Each [`Interpolated`]
//! entity remembers where it stood before and after the latest fixed step,
//! and between steps its `Transform` shows the blend of the two (by
//! `Time<Fixed>::overstep_fraction`). Before the next steps run, the true
//! position is put back, so gameplay only ever sees fixed-step positions.
//!
//! Only `x` and `y` are touched; `z` belongs to y-sorting and layers. A
//! `Transform` moved by anything outside the fixed steps (spawning in a
//! state transition, a cheat, a test) is taken as a teleport: it is kept and
//! not blended.

use bevy::ecs::lifecycle::HookContext;
use bevy::ecs::world::DeferredWorld;
use bevy::prelude::*;

/// Gameplay steps per second.
pub const FIXED_HZ: f64 = 60.0;

/// Smooths this entity's on-screen motion between fixed steps. Required by
/// [`crate::Velocity`]; add it by hand to things moved some other way.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
#[component(on_add = start_at_transform)]
pub struct Interpolated {
    /// Position before the latest fixed step.
    previous: Vec2,
    /// Position after the latest fixed step: the gameplay truth.
    current: Vec2,
    /// What was last written to the `Transform` for display.
    shown: Vec2,
}

impl Interpolated {
    fn at(position: Vec2) -> Self {
        Self { previous: position, current: position, shown: position }
    }

    /// Where gameplay has the entity after the latest fixed step; its
    /// `Transform` may show a blend on the way there.
    pub fn position(&self) -> Vec2 {
        self.current
    }

    /// Call from a fixed step that moves the entity to `to` in one jump (set
    /// the `Transform` too): it is drawn there at once instead of sliding
    /// across the screen.
    pub fn teleport(&mut self, to: Vec2) {
        *self = Self::at(to);
    }
}

fn start_at_transform(mut world: DeferredWorld, context: HookContext) {
    let Some(position) = world.get::<Transform>(context.entity).map(|t| t.translation.truncate()) else {
        return;
    };
    if let Some(mut interpolated) = world.get_mut::<Interpolated>(context.entity) {
        *interpolated = Interpolated::at(position);
    }
}

/// Puts the gameplay position back before any fixed step runs.
fn restore(mut query: Query<(&mut Transform, &mut Interpolated)>) {
    for (mut transform, mut interpolated) in &mut query {
        let position = transform.translation.truncate();
        if position != interpolated.shown {
            // Moved outside the fixed steps: a teleport, not motion.
            *interpolated = Interpolated::at(position);
        } else if position != interpolated.current {
            // Only written when it differs, so things standing still are
            // not marked changed (y-sorting visits changed transforms).
            transform.translation = interpolated.current.extend(transform.translation.z);
        }
    }
}

fn record_previous(mut query: Query<(&Transform, &mut Interpolated)>) {
    for (transform, mut interpolated) in &mut query {
        interpolated.previous = transform.translation.truncate();
    }
}

fn record_current(mut query: Query<(&Transform, &mut Interpolated)>) {
    for (transform, mut interpolated) in &mut query {
        interpolated.current = transform.translation.truncate();
    }
}

/// Shows each entity part of the way into its latest fixed step.
fn blend(time: Res<Time<Fixed>>, mut query: Query<(&mut Transform, &mut Interpolated)>) {
    let alpha = time.overstep_fraction();
    for (mut transform, mut interpolated) in &mut query {
        // `lerp` is not exact for equal ends; still things stay put.
        let shown = if interpolated.previous == interpolated.current {
            interpolated.current
        } else {
            interpolated.previous.lerp(interpolated.current, alpha)
        };
        interpolated.shown = shown;
        if transform.translation.truncate() != shown {
            transform.translation = shown.extend(transform.translation.z);
        }
    }
}

pub(crate) fn register(app: &mut App) {
    app.insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
        .add_systems(RunFixedMainLoop, restore.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop))
        .add_systems(FixedFirst, record_previous)
        .add_systems(FixedLast, record_current)
        .add_systems(RunFixedMainLoop, blend.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop));
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    /// Moves every interpolated entity 60 units per second in fixed steps
    /// and logs the positions gameplay saw.
    #[derive(Resource, Default)]
    struct Seen(Vec<f32>);

    fn walk(time: Res<Time>, mut seen: ResMut<Seen>, mut query: Query<&mut Transform, With<Interpolated>>) {
        for mut transform in &mut query {
            seen.0.push(transform.translation.x);
            transform.translation.x += 60.0 * time.delta_secs();
        }
    }

    fn app(frame: f64) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Seen>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(frame)))
            .add_systems(FixedUpdate, walk);
        register(&mut app);
        let entity =
            app.world_mut().spawn((Transform::from_xyz(0.0, 0.0, 7.0), Interpolated::default())).id();
        (app, entity)
    }

    fn x(app: &App, entity: Entity) -> f32 {
        app.world().get::<Transform>(entity).unwrap().translation.x
    }

    #[test]
    fn starts_where_it_was_spawned() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let entity =
            app.world_mut().spawn((Transform::from_xyz(3.0, 4.0, 0.0), Interpolated::default())).id();
        assert_eq!(*app.world().get::<Interpolated>(entity).unwrap(), Interpolated::at(Vec2::new(3.0, 4.0)));
    }

    #[test]
    fn a_fast_screen_sees_smooth_motion_and_gameplay_sees_whole_steps() {
        // 240 Hz frames over 60 Hz steps.
        let (mut app, entity) = app(1.0 / 240.0);
        let mut shown = Vec::new();
        for _ in 0..40 {
            app.update();
            shown.push(x(&app, entity));
        }
        // On screen the position never goes backwards and moves on most
        // frames, not only once every four.
        assert!(shown.windows(2).all(|w| w[1] >= w[0]), "{shown:?}");
        let moving = shown.windows(2).filter(|w| w[1] > w[0]).count();
        assert!(moving > 30, "only {moving} of 39 frames moved: {shown:?}");
        // Gameplay only ever saw whole steps of one unit.
        let seen = &app.world().resource::<Seen>().0;
        assert!(seen.len() >= 8);
        for (step, x) in seen.iter().enumerate() {
            assert!((x - step as f32).abs() < 1e-3, "step {step} saw {x}");
        }
        // z is left alone.
        assert_eq!(app.world().get::<Transform>(entity).unwrap().translation.z, 7.0);
    }

    /// Jumps from x = 100 to x = -100 in the fourth step.
    fn jump(mut steps: Local<u32>, mut query: Query<(&mut Transform, &mut Interpolated)>) {
        *steps += 1;
        if *steps == 4 {
            for (mut transform, mut interpolated) in &mut query {
                transform.translation.x = -100.0;
                interpolated.teleport(Vec2::new(-100.0, transform.translation.y));
            }
        }
    }

    #[test]
    fn a_teleport_inside_a_step_is_never_drawn_in_between() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 240.0)))
            .add_systems(FixedUpdate, jump);
        register(&mut app);
        let entity =
            app.world_mut().spawn((Transform::from_xyz(100.0, 0.0, 0.0), Interpolated::default())).id();
        for _ in 0..40 {
            app.update();
            let x = x(&app, entity);
            assert!(x == 100.0 || x == -100.0, "drawn mid-jump at {x}");
        }
        assert_eq!(x(&app, entity), -100.0);
    }

    #[test]
    fn a_move_outside_the_fixed_steps_is_a_teleport() {
        let (mut app, entity) = app(1.0 / 240.0);
        for _ in 0..10 {
            app.update();
        }
        app.world_mut().get_mut::<Transform>(entity).unwrap().translation.x = 500.0;
        app.update();
        let after = x(&app, entity);
        assert!((500.0..502.0).contains(&after), "kept the teleport, got {after}");
        let seen = &app.world().resource::<Seen>().0;
        assert!(seen.iter().all(|x| *x < 20.0 || *x >= 500.0), "gameplay never saw a blend: {seen:?}");
    }
}
