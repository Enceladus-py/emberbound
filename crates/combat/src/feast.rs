//! How the dragon friend is seen to eat and to grow (#581). While the hero
//! stands by a morsel it swoops down and bites; the last bite is gulped down,
//! its belly swells, and the meal's colour spreads over it as sparks of it are
//! drawn in. Growing, it swells and flickers between its old shape and its
//! new one before it bursts into the new.
//!
//! Presentation only: it reads the run and the flight, and moves nothing the
//! gameplay sees. The dragon is drawn away from its place after the frame's
//! fixed steps ([`swoop`]) and put back before the next ([`settle`]), as
//! `core::interpolate` does with its blends.

use std::f32::consts::{PI, TAU};

use bevy::app::RunFixedMainLoopSystems;
use bevy::color::Mix as _;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::{
    Companion, GameState, Heading, HeroState, Player, Riding, RunSetup, RunStats, SpriteAnim, SpriteId,
    SpriteLibrary, Tuning, ViewAngle, companion_sprite, fed_tint, layer, meal_tint,
};
use emberbound_domain::companion::GrowthStage;
use emberbound_domain::hunt::{LairState, Meal};
use emberbound_domain::math;
use emberbound_domain::world::WorldMap;

use crate::companion::{Flight, RALLY_TINT};

/// Seconds to swoop down to a morsel, and to fly back.
const SWOOP: f32 = 0.3;
const RETURN: f32 = 0.45;
/// Where it sits by the morsel, on the screen: this far aside and up.
const ASIDE: Vec2 = Vec2::new(10.0, 5.0);
/// Bites taken while the hero stands there, and how far each nods.
const BITES: f32 = 3.0;
const NOD: f32 = 3.0;
/// Seconds the last bite takes to go down, the first [`HOLD`] of them by the den.
const GULP: f32 = 0.9;
const HOLD: f32 = 0.35;
/// How much its belly swells.
const SWELL: f32 = 0.4;
/// Seconds of growing, how often its shape flickers, and how far it swells
/// before it bursts out.
const GROW: f32 = 1.1;
const BURST_AT: f32 = 0.7;
const FLICKERS: f32 = 5.0;
const GROW_SWELL: f32 = 0.35;
const GROW_TINT: Color = Color::srgb(1.0, 0.85, 0.4);
/// Sparks drawn in round it, from how far, and the turn they make.
const SPARKS: usize = 10;
const SPARKS_FROM: f32 = 30.0;
const SPARKS_TURN: f32 = 0.6 * TAU;
/// Seconds to grow into carrying the hero, and how much larger it is then.
const SPREAD: f32 = 0.25;
const CARRY_SWELL: f32 = 0.35;
/// Steps between two colours: each is a material the 3D view keeps.
const TINT_STEPS: f32 = 6.0;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Feast>()
        .add_systems(OnEnter(GameState::InRun), reset.in_set(RunSetup::Reset))
        .add_systems(PreUpdate, settle)
        .add_systems(
            RunFixedMainLoop,
            (watch, swoop)
                .chain()
                .after(RunFixedMainLoopSystems::AfterFixedMainLoop)
                .run_if(in_state(GameState::InRun)),
        )
        .add_systems(Update, (show, draw_in).chain().run_if(in_state(GameState::InRun)));
}

/// What the dragon friend is seen to be at.
#[derive(Resource, Debug, Default)]
pub(crate) struct Feast {
    /// The lair it eats at, last seen ready.
    lair: Option<usize>,
    /// Where that morsel lies.
    at: Vec2,
    /// The side of it the dragon sits on, on the screen: -1 left, 1 right.
    side: f32,
    /// How far down it has swooped: 0 at the hero's side, 1 at the morsel.
    down: f32,
    /// How much of the morsel is eaten, 0 to 1.
    eaten: f32,
    /// The meal going down, seconds into it, and what it held before.
    gulp: Option<(Meal, f32)>,
    before: Vec<Meal>,
    held: Vec<Meal>,
    /// The shape it was seen in, and seconds into growing out of it.
    shape: Option<GrowthStage>,
    growing: Option<(GrowthStage, f32)>,
    /// How far it has spread its wings to carry the hero (#591), 0 to 1.
    carries: f32,
    /// How high it flies with them.
    up: f32,
    /// Its true place and where it was drawn instead.
    moved: Option<(Vec3, Vec3)>,
}

/// A spark on its way into the dragon, by its place in the ring.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Drawn(usize);

fn reset(mut feast: ResMut<Feast>) {
    *feast = Feast::default();
}

/// Puts the dragon back where the gameplay has it.
fn settle(mut feast: ResMut<Feast>, mut dragon: Query<&mut Transform, With<Companion>>) {
    let Some((place, drawn)) = feast.moved.take() else { return };
    if let Ok(mut dragon) = dragon.single_mut()
        && dragon.translation == drawn
    {
        dragon.translation = place;
    }
}

/// Smooth at both ends.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Follows the run: a morsel being eaten, a meal swallowed, a new shape.
fn watch(
    time: Res<Time<Virtual>>,
    run: Res<RunStats>,
    tuning: Res<Tuning>,
    dragon: Query<&Flight, With<Companion>>,
    hero: Query<(&Transform, Option<&Riding>), With<Player>>,
    mut feast: ResMut<Feast>,
) {
    let Ok(flight) = dragon.single() else { return };
    let dt = time.delta_secs();
    let feast = &mut *feast;
    let hunt = &run.hunt;

    let eating = hunt.lairs.iter().enumerate().find_map(|(index, lair)| match lair.state {
        LairState::Ready { beside } if beside > 0.0 => Some((index, beside / tuning.hunt.stand)),
        _ => None,
    });
    if let Some((index, eaten)) = eating {
        if feast.lair != Some(index) {
            feast.down = 0.0;
            feast.at = WorldMap::tile_center(hunt.lairs[index].at.0, hunt.lairs[index].at.1).into();
            // Across from the hero, and there it stays until it has eaten.
            let hero = hero.single().map_or(Vec2::ZERO, |(hero, _)| hero.translation.truncate() - feast.at);
            feast.side = if ViewAngle::get().to_screen(hero).x < 0.0 { 1.0 } else { -1.0 };
        }
        feast.lair = Some(index);
        feast.eaten = eaten.min(1.0);
    }

    // Swallowed: the newest power is the last one held.
    if feast.held != hunt.held {
        let before = std::mem::replace(&mut feast.held, hunt.held.clone());
        if let Some(&meal) = hunt.held.last().filter(|&meal| before.last() != Some(meal)) {
            feast.before = before;
            feast.gulp = Some((meal, 0.0));
        }
    }
    if let Some((_, since)) = &mut feast.gulp {
        *since += dt;
        if *since >= GULP {
            feast.gulp = None;
        }
    }

    let riding = hero.single().ok().and_then(|(_, riding)| riding);
    feast.up = tuning.progression.ride.climbs(feast.up, riding.map(|riding| riding.over), dt);
    let spread = dt / SPREAD;
    feast.carries = (feast.carries + if flight.carries() { spread } else { -spread }).clamp(0.0, 1.0);

    let stays = eating.is_some() || feast.gulp.is_some_and(|(_, since)| since < HOLD);
    feast.down = if stays { feast.down + dt / SWOOP } else { feast.down - dt / RETURN }.clamp(0.0, 1.0);
    if feast.down <= 0.0 {
        feast.lair = None;
        feast.eaten = 0.0;
    }

    match feast.shape.replace(flight.stage()) {
        Some(old) if old != flight.stage() => feast.growing = Some((old, 0.0)),
        _ => {}
    }
    if let Some((_, since)) = &mut feast.growing {
        *since += dt;
        if *since >= GROW {
            feast.growing = None;
        }
    }
}

/// Draws the dragon on its way down to the morsel, or nodding over it.
fn swoop(mut feast: ResMut<Feast>, mut dragon: Query<&mut Transform, With<Companion>>) {
    if feast.down <= 0.0 {
        return;
    }
    let Ok(mut dragon) = dragon.single_mut() else { return };
    let view = ViewAngle::get();
    let place = dragon.translation;
    let side = feast.side;
    let nod = if feast.gulp.is_none() { math::sin(feast.eaten * BITES * PI).abs() * NOD } else { 0.0 };
    let sits = Vec2::new(ASIDE.x * side - nod * side, ASIDE.y - nod);
    let to = feast.at + view.to_ground(sits);
    dragon.translation = place.truncate().lerp(to, ease(feast.down)).extend(place.z);
    feast.moved = Some((place, dragon.translation));
}

/// How wide and how tall it is drawn, `t` of the way through its gulp: the
/// belly swells as the bite goes down, twice, the second time less.
fn belly(t: f32) -> Vec2 {
    let swell = math::sin(t * 2.0 * PI).abs() * (1.0 - t) * SWELL;
    Vec2::new(1.0 + swell, 1.0 + swell * 0.5)
}

/// Its size `t` of the way through growing: it gathers itself, then bursts
/// out and settles.
fn growth(t: f32) -> f32 {
    if t < BURST_AT {
        1.0 + GROW_SWELL * ease(t / BURST_AT)
    } else {
        let left = 1.0 - (t - BURST_AT) / (1.0 - BURST_AT);
        1.0 + GROW_SWELL * 1.4 * left * left
    }
}

/// Whether the old shape shows `t` of the way through growing: it flickers,
/// faster and faster, until it bursts.
fn shows_old(t: f32) -> bool {
    t < BURST_AT && ((t / BURST_AT).powi(2) * FLICKERS).fract() < 0.6
}

/// `t` of the way from one colour to the other, in [`TINT_STEPS`] steps.
fn between(from: Color, to: Color, t: f32) -> Color {
    from.mix(&to, (t.clamp(0.0, 1.0) * TINT_STEPS).round() / TINT_STEPS)
}

/// Gives the dragon its size, shape, facing and colour: a rallied one glows warm, and
/// one that has eaten takes the colours of its meals.
pub(crate) fn show(
    time: Res<Time>,
    feast: Res<Feast>,
    hero: Res<HeroState>,
    library: Res<SpriteLibrary>,
    mut dragon: Query<
        (&mut Transform, &mut Sprite, &mut Anchor, &mut SpriteAnim, &mut Heading, &Flight),
        With<Companion>,
    >,
) {
    let Ok((mut transform, mut sprite, mut anchor, mut anim, mut heading, flight)) = dragon.single_mut()
    else {
        return;
    };
    let mut scale = Vec2::splat(1.0 + CARRY_SWELL * ease(feast.carries));
    let mut tint = fed_tint(&feast.held);
    if let Some((meal, since)) = feast.gulp {
        let t = since / GULP;
        scale *= belly(t);
        // Its own colour, the meal's in full, then what it keeps of it.
        tint = if t < 0.5 {
            between(fed_tint(&feast.before), meal_tint(meal), t * 2.0)
        } else {
            between(meal_tint(meal), tint, t * 2.0 - 1.0)
        };
    } else if flight.rallied() {
        tint = RALLY_TINT;
    }
    let mut shape = flight.stage();
    if let Some((old, since)) = feast.growing {
        let t = since / GROW;
        scale *= growth(t);
        if shows_old(t) {
            shape = old;
        }
        tint = between(GROW_TINT, tint, (t - BURST_AT) / (1.0 - BURST_AT));
    }
    // Does nothing while it is in that shape already.
    let id = companion_sprite(hero.dragon, shape);
    library.switch(&mut sprite, &mut anim, id);
    // Down at a morsel it looks at its meal.
    let eats = feast.down > 0.5;
    let looks = if eats { Vec2::NEG_X * feast.side } else { ViewAngle::get().to_screen(flight.looks()) };
    let breath = flight.breath_frame().filter(|_| !eats);
    library.face(&mut sprite, &mut anim, id, heading.turn(looks, time.delta_secs()), breath);
    if breath.is_some() {
        // The breath sets the frame, not the animator.
        anim.timer.reset();
    }
    if sprite.color != tint {
        sprite.color = tint;
    }
    let tall = library.size(id).y * scale.y;
    let up = Anchor(Vec2::new(0.0, -feast.up / tall));
    if *anchor != up {
        *anchor = up;
    }
    let scale = scale.extend(1.0);
    if transform.scale != scale {
        transform.scale = scale;
    }
}

/// Where a spark is from the dragon, `t` of the way in.
fn spark_at(index: usize, t: f32) -> Vec2 {
    let turn = TAU * index as f32 / SPARKS as f32 + SPARKS_TURN * t;
    Vec2::from_angle(turn) * SPARKS_FROM * (1.0 - ease(t))
}

/// Draws sparks into the dragon: the meal's colour as it goes down, golden
/// ones while it gathers itself to grow.
fn draw_in(
    feast: Res<Feast>,
    library: Res<SpriteLibrary>,
    dragon: Query<&Transform, (With<Companion>, Without<Drawn>)>,
    mut sparks: Query<(Entity, &Drawn, &mut Transform, &mut Sprite)>,
    mut commands: Commands,
) {
    let growing = feast.growing.map(|(_, since)| (GROW_TINT, since / GROW / BURST_AT));
    let gulping = feast.gulp.map(|(meal, since)| (meal_tint(meal), since / GULP * 1.6));
    let wanted = growing.filter(|(_, t)| *t < 1.0).or(gulping.filter(|(_, t)| *t < 1.0));
    let (Some((tint, t)), Ok(dragon)) = (wanted, dragon.single()) else {
        for (spark, ..) in &sparks {
            commands.entity(spark).try_despawn();
        }
        return;
    };
    let at = |index| (dragon.translation.truncate() + spark_at(index, t)).extend(layer::FX);
    if sparks.is_empty() {
        for index in 0..SPARKS {
            let mut sprite = library.sprite_frame(SpriteId::Spark, 0);
            sprite.color = tint;
            commands.spawn((
                Drawn(index),
                sprite,
                Transform::from_translation(at(index)),
                DespawnOnExit(GameState::InRun),
            ));
        }
    }
    for (_, &Drawn(index), mut transform, mut sprite) in &mut sparks {
        transform.translation = at(index);
        if sprite.color != tint {
            sprite.color = tint;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;
    use emberbound_domain::hunt::{Challenge, Hunt, Lair};

    use super::*;
    use crate::companion;

    const MORSEL: (i32, i32) = (20, 20);

    fn app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins((CorePlugin, plugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(20)))
            .add_systems(OnEnter(GameState::InRun), companion::spawn.in_set(RunSetup::Spawn));
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        app.update();
        let dragon = app.world_mut().query_filtered::<Entity, With<Companion>>().single(app.world()).unwrap();
        (app, dragon)
    }

    fn place(app: &App, dragon: Entity) -> Transform {
        *app.world().get::<Transform>(dragon).unwrap()
    }

    fn sparks(app: &mut App) -> usize {
        app.world_mut().query::<&Drawn>().iter(app.world()).count()
    }

    fn lair(app: &mut App, state: LairState, held: &[Meal]) {
        let lairs =
            vec![Lair { meal: Meal::Bat, challenge: Challenge::Giant, den: MORSEL, at: MORSEL, state }];
        app.world_mut().resource_mut::<RunStats>().hunt = Hunt { lairs, held: held.to_vec(), ..default() };
    }

    #[test]
    fn it_swoops_to_the_morsel_swallows_it_and_comes_back_to_where_it_was() {
        let (mut app, dragon) = app();
        let home = place(&app, dragon);
        let morsel = Vec2::from(WorldMap::tile_center(MORSEL.0, MORSEL.1));
        lair(&mut app, LairState::Ready { beside: 0.4 }, &[]);
        for _ in 0..25 {
            app.update();
        }
        let near = place(&app, dragon).translation.truncate().distance(morsel);
        assert!(near < 16.0, "it sits by its meal: {near}");

        // Its place by the hero drifts past the morsel: it stays on its side.
        let sat = place(&app, dragon).translation;
        for aside in [-60.0, 60.0] {
            let place = morsel + ViewAngle::get().to_ground(Vec2::X * aside);
            app.world_mut().resource_mut::<Feast>().moved = None;
            app.world_mut().get_mut::<Transform>(dragon).unwrap().translation =
                place.extend(home.translation.z);
            app.update();
            app.update();
            let now = self::place(&app, dragon).translation;
            assert!(now.truncate().distance(sat.truncate()) < 1.0, "{sat} then {now}");
        }
        app.world_mut().resource_mut::<Feast>().moved = None;
        *app.world_mut().get_mut::<Transform>(dragon).unwrap() = home;

        lair(&mut app, LairState::Quiet, &[Meal::Bat]);
        for _ in 0..8 {
            app.update();
        }
        assert!(place(&app, dragon).scale.x > 1.1, "its belly swells");
        assert_eq!(sparks(&mut app), SPARKS);
        for _ in 0..80 {
            app.update();
        }
        assert_eq!(place(&app, dragon), home, "back at its place, its own size");
        assert_eq!(sparks(&mut app), 0);
        assert_eq!(app.world().get::<Sprite>(dragon).unwrap().color, fed_tint(&[Meal::Bat]));
    }

    #[test]
    fn the_gameplay_never_sees_it_away_from_its_place() {
        #[derive(Resource, Default)]
        struct Seen(Vec<Vec3>);
        let (mut app, dragon) = app();
        let home = place(&app, dragon).translation;
        app.init_resource::<Seen>().add_systems(
            FixedUpdate,
            |mut seen: ResMut<Seen>, dragon: Query<&Transform, With<Companion>>| {
                seen.0.extend(dragon.iter().map(|dragon| dragon.translation));
            },
        );
        lair(&mut app, LairState::Ready { beside: 0.4 }, &[]);
        for _ in 0..25 {
            app.update();
        }
        assert_ne!(place(&app, dragon).translation, home);
        let seen = &app.world().resource::<Seen>().0;
        assert!(seen.len() > 20 && seen.iter().all(|&at| at == home), "{seen:?}");
    }

    #[test]
    fn it_flickers_into_its_new_shape_and_keeps_it() {
        let (mut app, dragon) = app();
        let small = app.world().get::<Sprite>(dragon).unwrap().image.clone();
        app.world_mut().get_mut::<Flight>(dragon).unwrap().set_stage(GrowthStage::Drake);
        let mut seen = Vec::new();
        for _ in 0..70 {
            app.update();
            let image = app.world().get::<Sprite>(dragon).unwrap().image.clone();
            if seen.last() != Some(&image) {
                seen.push(image);
            }
        }
        assert!(seen.len() >= 6 && seen[0] == small, "it flickers: {}", seen.len());
        assert_ne!(seen.last(), Some(&small));
        assert_eq!(place(&app, dragon).scale, Vec3::ONE);
        assert_eq!(app.world().get::<Sprite>(dragon).unwrap().color, Color::WHITE);
    }

    #[test]
    fn it_ends_every_change_at_its_own_size() {
        assert!(belly(1.0).distance(Vec2::ONE) < 1e-3 && belly(0.0) == Vec2::ONE);
        assert!((growth(0.0) - 1.0).abs() < 1e-3 && (growth(1.0) - 1.0).abs() < 1e-3);
        assert!(shows_old(0.0) && !shows_old(BURST_AT));
        assert!(spark_at(3, 1.0).length() < 1e-3);
    }
}
