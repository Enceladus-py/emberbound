//! Fingers: a thumb-stick on the left and a sword stick on the right (hold
//! to swing, slide to aim), each anchored where its finger lands, with a
//! dash button, and taps to press menu buttons and resume from pause.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{
    AIM_DEAD_ZONE, GameState, MapButton, ObjectivesButton, OpenMap, PadLayout, PauseButton, PlayerProfile,
    RunPhase, Stick, ToggleObjectives, TouchPad,
};

use super::TouchIntent;

/// Stick deflection (as a fraction of its radius) that is still ignored.
const DEAD_ZONE: f32 = 0.18;
/// A touch that slides further than this (logical pixels) is not a tap.
const TAP_SLOP: f32 = 24.0;
/// A touch that slides at least this far (logical pixels), mostly sideways,
/// is a swipe.
const SWIPE_DISTANCE: f32 = 60.0;

/// The screen a touch began on. Taps only count where they began, so
/// thumbs still down from the fight cannot pick a boon or restart a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Screen(GameState, Option<RunPhase>);

impl Screen {
    fn is_menu(self) -> bool {
        self.1 != Some(RunPhase::Fighting)
    }
}

/// Where a stick sits for one press. Its ring is drawn around `base`, but
/// input is measured from `landing`, where the finger came down: they differ
/// only when the ring had to be moved in from the screen edge, and a finger
/// held still must still neither move nor aim.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Anchor {
    base: Vec2,
    landing: Vec2,
}

/// Which finger is doing what.
#[derive(Resource, Default)]
pub(super) struct Fingers {
    /// The stick finger and where the stick is anchored for this press.
    stick: Option<(u64, Anchor)>,
    /// Sword fingers and where each one's stick is anchored; the first aims.
    sword: Vec<(u64, Anchor)>,
    dash: Option<u64>,
    /// Touches that began on a menu, and on which one.
    taps: Vec<(u64, Screen)>,
    pub(super) intent: TouchIntent,
}

/// Which way a finger that travelled `travel` swiped: +1 to the next item
/// (it moved left), -1 to the previous, 0 if it was no sideways flick.
fn swipe(travel: Vec2) -> i32 {
    if travel.x.abs() >= SWIPE_DISTANCE && travel.x.abs() > 2.0 * travel.y.abs() {
        -travel.x.signum() as i32
    } else {
        0
    }
}

pub(super) fn read_touches(
    touches: Res<Touches>,
    window: Single<&Window, With<PrimaryWindow>>,
    state: Res<State<GameState>>,
    phase: Option<Res<State<RunPhase>>>,
    profile: Res<PlayerProfile>,
    pause_button: Res<PauseButton>,
    objectives_button: Res<ObjectivesButton>,
    map_button: Res<MapButton>,
    mut fingers: ResMut<Fingers>,
    mut pad: ResMut<TouchPad>,
    mut toggles: MessageWriter<ToggleObjectives>,
    mut maps: MessageWriter<OpenMap>,
) {
    let layout = PadLayout::for_window_with(window.size(), &profile.settings);
    let screen = Screen(*state.get(), phase.map(|phase| *phase.get()));
    let mut intent = TouchIntent::default();

    for touch in touches.iter_just_pressed() {
        let (id, position) = (touch.id(), touch.position());
        // Where a stick appears if this finger turns out to hold one.
        let anchor =
            Anchor { base: ring_base(position, window.size(), layout.stick_radius), landing: position };
        if screen.is_menu() {
            fingers.taps.push((id, screen));
        }
        if !screen.is_menu() && pause_button.hits(position) {
            // Neither a stick nor a swing: the fight pauses.
            intent.pause = true;
        } else if !screen.is_menu() && objectives_button.hits(position) {
            // The objectives fold or open; the sword stays still.
            toggles.write(ToggleObjectives);
        } else if !screen.is_menu() && map_button.hits(position) {
            // The large map opens, and the fight waits.
            maps.write(OpenMap);
        } else if layout.in_stick_zone(position) || screen.0 == GameState::EmberVale {
            // Nothing but flying in the ember vale: the stick is wherever it is touched.
            if fingers.stick.is_none() {
                fingers.stick = Some((id, anchor));
            }
        } else if layout.hits_dash(position) {
            fingers.dash = Some(id);
            intent.dash = true;
        } else {
            fingers.sword.push((id, anchor));
        }
    }

    let lifted = touches.iter_just_released().map(|touch| (touch, true));
    let canceled = touches.iter_just_canceled().map(|touch| (touch, false));
    for (touch, lifted) in lifted.chain(canceled) {
        let id = touch.id();
        let began_here = fingers.taps.iter().any(|&(tap, on)| tap == id && on == screen);
        let travel = touch.position() - touch.start_position();
        if lifted && began_here && travel.length() <= TAP_SLOP {
            intent.tap = Some(touch.position());
        }
        // Another finger lifting in the same frame must not undo a swipe.
        if lifted && began_here && swipe(travel) != 0 {
            intent.swipe = swipe(travel);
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
    let stick = fingers.stick.and_then(|(id, anchor)| {
        let touch = touches.get_pressed(id)?;
        Some((anchor, touch.position() - anchor.landing))
    });
    if let Some((_, offset)) = stick {
        intent.movement = steer(offset, layout.stick_radius);
    }

    intent.attack = !fingers.sword.is_empty();
    let aim_stick = fingers.sword.first().and_then(|&(id, anchor)| {
        let touch = touches.get_pressed(id)?;
        Some((anchor, touch.position() - anchor.landing))
    });
    if let Some((_, offset)) = aim_stick {
        intent.aim = sword_aim(offset, layout.stick_radius);
    }
    fingers.intent = intent;
    let drawn = |(anchor, offset): (Anchor, Vec2)| Stick {
        origin: anchor.base,
        knob: knob(anchor.base, offset, layout.stick_radius),
    };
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

/// Where a stick's ring is drawn for a finger landing at `touch`: right there,
/// unless that is so close to the screen edge that part of the ring would be
/// off-screen, in which case it is moved inward just enough.
fn ring_base(touch: Vec2, screen: Vec2, radius: f32) -> Vec2 {
    let clamp_axis = |value: f32, size: f32| {
        if size > radius * 2.0 { value.clamp(radius, size - radius) } else { size * 0.5 }
    };
    Vec2::new(clamp_axis(touch.x, screen.x), clamp_axis(touch.y, screen.y))
}

/// Where a stick's knob is drawn for the finger's offset from where it
/// landed: that far from the base, but never past the rim.
fn knob(base: Vec2, offset: Vec2, radius: f32) -> Vec2 {
    base + offset.clamp_length_max(radius)
}

/// World movement for a finger's offset from where it landed: full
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
    fn a_long_sideways_flick_is_a_swipe() {
        assert_eq!(swipe(Vec2::new(-90.0, 10.0)), 1, "left: the next one");
        assert_eq!(swipe(Vec2::new(90.0, -10.0)), -1, "right: the previous one");
        assert_eq!(swipe(Vec2::new(30.0, 0.0)), 0, "too short");
        assert_eq!(swipe(Vec2::new(80.0, 70.0)), 0, "not sideways enough");
    }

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
        assert_eq!(knob(base, Vec2::new(10.0, -5.0), RADIUS), Vec2::new(110.0, 95.0));
        assert_eq!(knob(base, Vec2::new(300.0, 0.0), RADIUS), Vec2::new(100.0 + RADIUS, 100.0));
        let far = knob(base, Vec2::new(-300.0, 400.0), RADIUS);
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
        assert_eq!(ring_base(Vec2::new(300.0, 200.0), screen, RADIUS), Vec2::new(300.0, 200.0));
        assert_eq!(ring_base(Vec2::new(5.0, 390.0), screen, RADIUS), Vec2::new(RADIUS, 400.0 - RADIUS));
        assert_eq!(ring_base(Vec2::new(799.0, 0.0), screen, RADIUS), Vec2::new(800.0 - RADIUS, RADIUS));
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
                .init_resource::<PauseButton>()
                .init_resource::<ObjectivesButton>()
                .add_message::<ToggleObjectives>()
                .init_resource::<MapButton>()
                .add_message::<OpenMap>()
                .init_resource::<PlayerProfile>()
                // Ordered as in `InputPlugin`.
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

        /// Flying is all there is to do in the ember vale, so any thumb steers.
        #[test]
        fn a_finger_anywhere_flies_in_the_ember_vale() {
            let mut app = app();
            app.insert_state(GameState::EmberVale);
            app.update();
            let landed = Vec2::new(600.0, 150.0);
            assert!(!PadLayout::for_window(SIZE).in_stick_zone(landed));
            touch(&mut app, 1, TouchPhase::Started, landed);
            touch(&mut app, 1, TouchPhase::Moved, landed + Vec2::new(radius(), 0.0));
            assert_eq!(app.world().resource::<Fingers>().intent.movement, Vec2::X);
        }

        #[test]
        fn a_finger_on_the_minimap_opens_the_map_and_never_swings() {
            let mut app = app();
            app.insert_state(GameState::InRun);
            app.insert_state(RunPhase::Fighting);
            app.insert_resource(MapButton(Some(Rect::new(650.0, 100.0, 750.0, 200.0))));
            app.update();
            let opened = |app: &mut App| app.world_mut().resource_mut::<Messages<OpenMap>>().drain().count();
            touch(&mut app, 3, TouchPhase::Started, Vec2::new(700.0, 150.0));
            assert_eq!(opened(&mut app), 1);
            assert!(!app.world().resource::<Fingers>().intent.attack, "the sword stays still");
            touch(&mut app, 3, TouchPhase::Ended, Vec2::new(700.0, 150.0));
            assert_eq!(app.world().resource::<Fingers>().intent.tap, None, "nor does lifting it tap");
            touch(&mut app, 4, TouchPhase::Started, Vec2::new(600.0, 150.0));
            assert!(app.world().resource::<Fingers>().intent.attack, "beside it the sword swings");
            assert_eq!(opened(&mut app), 0);
        }

        #[test]
        fn the_sword_stick_stays_where_the_finger_landed() {
            let mut app = app();
            let landed = Vec2::new(500.0, 150.0);
            touch(&mut app, 2, TouchPhase::Started, landed);
            assert_eq!(app.world().resource::<Fingers>().intent.aim, None, "holding still swings unaimed");
            let nudge = landed + Vec2::new(radius() * AIM_DEAD_ZONE * 0.8, 0.0);
            touch(&mut app, 2, TouchPhase::Moved, nudge);
            assert_eq!(app.world().resource::<Fingers>().intent.aim, None, "a nudge inside the dead zone");
            assert_eq!(pad(&app).aim.unwrap().knob, nudge);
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

            // Held still, neither finger moves the hero or aims, and the
            // knobs sit at the centre of their moved-in rings.
            let intent = app.world().resource::<Fingers>().intent;
            assert_eq!(intent.movement, Vec2::ZERO);
            assert_eq!(intent.aim, None);
            assert!(intent.attack);
            assert_eq!(pad(&app).stick.unwrap().knob, Vec2::new(r, SIZE.y - r));

            // Sliding a radius up from where the thumb landed is full speed up.
            touch(&mut app, 1, TouchPhase::Moved, Vec2::new(2.0, SIZE.y - 1.0 - r));
            assert_eq!(app.world().resource::<Fingers>().intent.movement, Vec2::Y);
        }
    }
}
