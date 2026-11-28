//! Fingers: a thumb-stick on the left and a sword stick on the right (hold
//! to swing, slide to aim), each anchored where its finger lands, with a
//! dash button, and taps to get past the title, pause and end screens.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{AIM_DEAD_ZONE, GameState, PadLayout, RunPhase, Stick, TouchPad};

use super::TouchIntent;

/// Stick deflection (as a fraction of its radius) that is still ignored.
const DEAD_ZONE: f32 = 0.18;
/// A touch that slides further than this (logical pixels) is not a tap.
const TAP_SLOP: f32 = 24.0;

/// The screen a touch began on. Taps only count where they began, so
/// thumbs still down from the fight cannot pick a boon or restart a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Screen(GameState, Option<RunPhase>);

impl Screen {
    fn is_menu(self) -> bool {
        self.1 != Some(RunPhase::Fighting)
    }
}

/// Which finger is doing what.
#[derive(Resource, Default)]
pub(super) struct Fingers {
    /// The stick finger and where the stick is anchored for this press.
    stick: Option<(u64, Vec2)>,
    /// Sword fingers and where each one's stick is anchored; the first aims.
    sword: Vec<(u64, Vec2)>,
    dash: Option<u64>,
    /// Touches that began on a menu, and on which one.
    taps: Vec<(u64, Screen)>,
    pub(super) intent: TouchIntent,
}

pub(super) fn read_touches(
    touches: Res<Touches>,
    window: Single<&Window, With<PrimaryWindow>>,
    state: Res<State<GameState>>,
    phase: Option<Res<State<RunPhase>>>,
    mut fingers: ResMut<Fingers>,
    mut pad: ResMut<TouchPad>,
) {
    let layout = PadLayout::for_window(window.size());
    let screen = Screen(*state.get(), phase.map(|phase| *phase.get()));
    let mut intent = TouchIntent::default();

    for touch in touches.iter_just_pressed() {
        let (id, position) = (touch.id(), touch.position());
        // Where a stick appears if this finger turns out to hold one.
        let base = anchor(position, window.size(), layout.stick_radius);
        if screen.is_menu() {
            fingers.taps.push((id, screen));
        }
        if position.x < layout.stick_zone_right {
            if fingers.stick.is_none() {
                fingers.stick = Some((id, base));
            }
        } else if layout.hits_dash(position) {
            fingers.dash = Some(id);
            intent.dash = true;
        } else {
            fingers.sword.push((id, base));
        }
    }

    let lifted = touches.iter_just_released().map(|touch| (touch, true));
    let canceled = touches.iter_just_canceled().map(|touch| (touch, false));
    for (touch, lifted) in lifted.chain(canceled) {
        let id = touch.id();
        let began_here = fingers.taps.iter().any(|&(tap, on)| tap == id && on == screen);
        if lifted && began_here && touch.start_position().distance(touch.position()) <= TAP_SLOP {
            intent.tap = Some(touch.position());
        }
        fingers.taps.retain(|&(tap, _)| tap != id);
        fingers.sword.retain(|&(sword, _)| sword != id);
        if fingers.dash == Some(id) {
            fingers.dash = None;
        }
        if fingers.stick.is_some_and(|(stick, _)| stick == id) {
            fingers.stick = None;
        }
    }

    // Both sticks stay where their finger landed for the whole press; a
    // finger past the rim only keeps the direction.
    let stick = fingers.stick.and_then(|(id, origin)| {
        let touch = touches.get_pressed(id)?;
        Some((origin, touch.position()))
    });
    if let Some((origin, finger)) = stick {
        intent.movement = steer(finger - origin, layout.stick_radius);
    }

    intent.confirm = intent.tap.is_some() && screen.0 != GameState::InRun;
    intent.attack = !fingers.sword.is_empty();
    let aim_stick = fingers.sword.first().and_then(|&(id, origin)| {
        let touch = touches.get_pressed(id)?;
        Some((origin, touch.position()))
    });
    if let Some((origin, finger)) = aim_stick {
        intent.aim = sword_aim(finger - origin, layout.stick_radius);
    }
    fingers.intent = intent;
    let drawn =
        |(origin, finger): (Vec2, Vec2)| Stick { origin, knob: knob(origin, finger, layout.stick_radius) };
    pad.set_if_neq(TouchPad {
        stick: stick.map(drawn),
        aim: aim_stick.map(drawn),
        attack_held: intent.attack,
        dash_held: fingers.dash.is_some(),
    });
}

/// The world direction a sword stick aims, from the finger's offset from
/// the stick's centre; nothing inside the dead zone. Screen y grows
/// downwards, world y upwards.
fn sword_aim(offset: Vec2, radius: f32) -> Option<Vec2> {
    (offset.length() > radius * AIM_DEAD_ZONE).then(|| Vec2::new(offset.x, -offset.y).normalize())
}

/// Where a stick is anchored for a finger landing at `touch`: right there,
/// unless that is so close to the screen edge that part of the ring would be
/// off-screen, in which case it is moved inward just enough.
fn anchor(touch: Vec2, screen: Vec2, radius: f32) -> Vec2 {
    let clamp_axis = |value: f32, size: f32| {
        if size > radius * 2.0 { value.clamp(radius, size - radius) } else { size * 0.5 }
    };
    Vec2::new(clamp_axis(touch.x, screen.x), clamp_axis(touch.y, screen.y))
}

/// Where a stick's knob is drawn: under the finger, but never past the rim.
fn knob(origin: Vec2, finger: Vec2, radius: f32) -> Vec2 {
    origin + (finger - origin).clamp_length_max(radius)
}

/// World movement for a finger's offset from the stick's base: full
/// strength at the rim and beyond, nothing inside the dead zone. Screen y
/// grows downwards, world y upwards.
fn steer(offset: Vec2, radius: f32) -> Vec2 {
    let deflection = (offset / radius).clamp_length_max(1.0);
    if deflection.length() < DEAD_ZONE { Vec2::ZERO } else { Vec2::new(deflection.x, -deflection.y) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RADIUS: f32 = 50.0;

    #[test]
    fn a_sword_finger_held_still_does_not_aim() {
        assert_eq!(sword_aim(Vec2::ZERO, RADIUS), None);
        assert_eq!(sword_aim(Vec2::new(RADIUS * AIM_DEAD_ZONE * 0.9, 0.0), RADIUS), None);
    }

    #[test]
    fn sliding_the_sword_finger_aims_that_way_in_the_world() {
        assert_eq!(sword_aim(Vec2::new(40.0, 0.0), RADIUS), Some(Vec2::X));
        // Sliding up the screen aims up in the world.
        assert_eq!(sword_aim(Vec2::new(0.0, -40.0), RADIUS), Some(Vec2::Y));
    }

    #[test]
    fn the_knob_stays_on_the_rim() {
        let base = Vec2::new(100.0, 100.0);
        assert_eq!(knob(base, Vec2::new(110.0, 95.0), RADIUS), Vec2::new(110.0, 95.0));
        assert_eq!(knob(base, Vec2::new(400.0, 100.0), RADIUS), Vec2::new(100.0 + RADIUS, 100.0));
        let far = knob(base, Vec2::new(-200.0, 500.0), RADIUS);
        assert!((far.distance(base) - RADIUS).abs() < 1e-3);
    }

    #[test]
    fn movement_saturates_at_the_rim_and_ignores_the_dead_zone() {
        assert_eq!(steer(Vec2::ZERO, RADIUS), Vec2::ZERO);
        assert_eq!(steer(Vec2::new(RADIUS * DEAD_ZONE * 0.9, 0.0), RADIUS), Vec2::ZERO);
        assert_eq!(steer(Vec2::new(RADIUS * 0.5, 0.0), RADIUS), Vec2::new(0.5, 0.0));
        // Up the screen is up in the world; past the rim stays at full strength.
        assert_eq!(steer(Vec2::new(0.0, -RADIUS * 4.0), RADIUS), Vec2::Y);
    }

    #[test]
    fn a_stick_near_the_edge_is_moved_inward_once() {
        let screen = Vec2::new(800.0, 400.0);
        assert_eq!(anchor(Vec2::new(300.0, 200.0), screen, RADIUS), Vec2::new(300.0, 200.0));
        assert_eq!(anchor(Vec2::new(5.0, 390.0), screen, RADIUS), Vec2::new(RADIUS, 400.0 - RADIUS));
        assert_eq!(anchor(Vec2::new(799.0, 0.0), screen, RADIUS), Vec2::new(800.0 - RADIUS, RADIUS));
    }

    /// Drives [`read_touches`] with real touch events on an 800x400 window.
    mod fingers {
        use bevy::input::InputPlugin;
        use bevy::input::touch::{TouchInput, TouchPhase};
        use bevy::state::app::StatesPlugin;
        use bevy::window::WindowResolution;

        use super::*;

        const SIZE: Vec2 = Vec2::new(800.0, 400.0);

        fn app() -> App {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, StatesPlugin, InputPlugin))
                .init_state::<GameState>()
                .init_resource::<Fingers>()
                .init_resource::<TouchPad>()
                .add_systems(PreUpdate, read_touches.after(bevy::input::InputSystems));
            app.world_mut().spawn((
                Window { resolution: WindowResolution::new(SIZE.x as u32, SIZE.y as u32), ..default() },
                PrimaryWindow,
            ));
            app
        }

        fn touch(app: &mut App, id: u64, phase: TouchPhase, position: Vec2) {
            let window =
                app.world_mut().query_filtered::<Entity, With<PrimaryWindow>>().single(app.world()).unwrap();
            app.world_mut().write_message(TouchInput { phase, position, window, force: None, id });
            app.update();
        }

        fn pad(app: &App) -> TouchPad {
            *app.world().resource::<TouchPad>()
        }

        fn radius() -> f32 {
            PadLayout::for_window(SIZE).stick_radius
        }

        #[test]
        fn the_movement_stick_stays_where_the_thumb_landed() {
            let mut app = app();
            let landed = Vec2::new(150.0, 250.0);
            touch(&mut app, 1, TouchPhase::Started, landed);
            touch(&mut app, 1, TouchPhase::Moved, landed + Vec2::new(radius() * 3.0, 0.0));
            let stick = pad(&app).stick.unwrap();
            assert_eq!(stick.origin, landed, "the base never follows the finger");
            assert_eq!(stick.knob, landed + Vec2::new(radius(), 0.0));
            assert_eq!(app.world().resource::<Fingers>().intent.movement, Vec2::X);

            // Coming back past the base reverses at once, from the same base.
            touch(&mut app, 1, TouchPhase::Moved, landed + Vec2::new(-radius() * 0.5, 0.0));
            assert_eq!(pad(&app).stick.unwrap().origin, landed);
            assert_eq!(app.world().resource::<Fingers>().intent.movement, Vec2::new(-0.5, 0.0));

            touch(&mut app, 1, TouchPhase::Ended, landed);
            assert_eq!(pad(&app).stick, None);
            assert_eq!(app.world().resource::<Fingers>().intent.movement, Vec2::ZERO);
        }

        #[test]
        fn the_sword_stick_stays_where_the_finger_landed() {
            let mut app = app();
            let landed = Vec2::new(500.0, 150.0);
            touch(&mut app, 2, TouchPhase::Started, landed);
            assert_eq!(app.world().resource::<Fingers>().intent.aim, None, "holding still swings unaimed");
            touch(&mut app, 2, TouchPhase::Moved, landed + Vec2::new(0.0, -radius() * 5.0));
            let aim = pad(&app).aim.unwrap();
            assert_eq!(aim.origin, landed);
            assert_eq!(aim.knob, landed + Vec2::new(0.0, -radius()));
            assert_eq!(app.world().resource::<Fingers>().intent.aim, Some(Vec2::Y));

            // A small move back across the base aims the other way at once.
            touch(&mut app, 2, TouchPhase::Moved, landed + Vec2::new(0.0, radius() * 0.5));
            assert_eq!(pad(&app).aim.unwrap().origin, landed);
            assert_eq!(app.world().resource::<Fingers>().intent.aim, Some(Vec2::NEG_Y));

            touch(&mut app, 2, TouchPhase::Ended, landed);
            assert_eq!(pad(&app).aim, None);
        }

        #[test]
        fn sticks_landing_at_the_edge_stay_fully_on_screen() {
            let mut app = app();
            touch(&mut app, 1, TouchPhase::Started, Vec2::new(2.0, SIZE.y - 1.0));
            touch(&mut app, 2, TouchPhase::Started, Vec2::new(SIZE.x * 0.6, 1.0));
            let r = radius();
            assert_eq!(pad(&app).stick.unwrap().origin, Vec2::new(r, SIZE.y - r));
            assert_eq!(pad(&app).aim.unwrap().origin, Vec2::new(SIZE.x * 0.6, r));
        }
    }
}
