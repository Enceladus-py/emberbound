//! Kinematics: integrates [`Velocity`] and [`Knockback`] and keeps walkers
//! out of water, trees, rocks and ruins, and out of the pillars of an ice
//! wall ([`IceWall`]).

use bevy::prelude::*;
use emberbound_core::{
    Body, Chilled, Dazed, GameSet, IceWall, Knockback, Owner, Player, Riding, RunStats, Terrain, Tuning,
    Velocity, ViewAngle,
};
use emberbound_domain::math;
use emberbound_domain::world::{TileSource, slide};

/// Knockback slower than this (units per second) is dropped.
const KNOCKBACK_REST_SPEED: f32 = 1.0;
/// Moves a walker by `delta` ([`slide`]: one axis at a time, in steps
/// short enough not to tunnel, moving freely out of an obstacle it
/// overlaps), kept out of the terrain and the ice pillars standing (`walls`:
/// centre, radius). `assist` eases it towards an opening it pushes past (the
/// hero's corner assist).
fn walk(
    map: &dyn TileSource,
    walls: &[(Vec2, f32)],
    position: Vec2,
    delta: Vec2,
    radius: f32,
    assist: f32,
) -> Vec2 {
    let open = |x: f32, y: f32| {
        map.is_walkable_at(x, y, radius)
            && walls.iter().all(|&(centre, reach)| {
                centre.distance_squared(Vec2::new(x, y)) >= (reach + radius) * (reach + radius)
            })
    };
    Vec2::from(slide(open, position.into(), delta.into(), assist))
}

/// Applies `(velocity + knockback) * dt` to everything that has a velocity,
/// the velocity slowed while [`Chilled`] and gone while [`Dazed`] (knockback is not), each step
/// paced to the view ([`ViewAngle::pace`]) so that a speed looks the same
/// on the screen whichever way it goes. Only bodies
/// on foot collide with the terrain and with ice walls; the hero alone is
/// eased into gaps (the roster's `corner_assist`). The weather (#608) slows
/// and pushes everybody with a body, but not a hero on dragonback.
fn integrate_velocities(
    time: Res<Time>,
    terrain: Res<Terrain>,
    tuning: Res<Tuning>,
    stats: Option<Res<RunStats>>,
    hero: Query<Entity, With<Player>>,
    walls: Query<(&Transform, &IceWall)>,
    mut movers: Query<
        (
            &mut Transform,
            &Velocity,
            Option<&Knockback>,
            Option<&Body>,
            Option<&Chilled>,
            Has<Dazed>,
            Has<Player>,
            Has<Riding>,
        ),
        Without<IceWall>,
    >,
) {
    let dt = time.delta_secs();
    let walls: Vec<(Vec2, f32)> =
        walls.iter().map(|(transform, wall)| (transform.translation.truncate(), wall.radius)).collect();
    let corner_assist = tuning.roster.movement.corner_assist;
    let view = ViewAngle::get();
    let weather = stats.map(|stats| stats.weather).filter(|weather| weather.now.is_some());
    let hero_at = hero
        .single()
        .ok()
        .and_then(|hero| movers.get(hero).ok())
        .map_or(Vec2::ZERO, |(transform, ..)| transform.translation.truncate());
    for (mut transform, velocity, knockback, body, chilled, dazed, hero, riding) in &mut movers {
        let pace = if dazed { 0.0 } else { chilled.map_or(1.0, |chill| 1.0 - chill.slow) };
        let (pace, push) = match weather.filter(|_| body.is_some() && !riding) {
            Some(weather) => {
                let at = transform.translation.truncate();
                (pace * weather.pace(at.into(), hero_at.into(), hero), Vec2::from(weather.push()))
            }
            None => (pace, Vec2::ZERO),
        };
        let delta = view.pace((velocity.0 * pace + push + knockback.map_or(Vec2::ZERO, |k| k.0)) * dt);
        if delta == Vec2::ZERO {
            continue;
        }
        let position = transform.translation.truncate();
        let moved = match body {
            // The dragon friend carries the hero over all of it.
            Some(body) if body.walks && !riding => {
                let assist = if hero { corner_assist } else { 0.0 };
                walk(terrain.tiles(), &walls, position, delta, body.radius, assist)
            }
            _ => position + delta,
        };
        if moved != position {
            transform.translation = moved.extend(transform.translation.z);
        }
    }
}

/// Lets knockback die away exponentially, independent of the frame rate,
/// halving every `knockback_half_life` (the roster's movement).
fn decay_knockback(time: Res<Time>, tuning: Res<Tuning>, mut knockbacks: Query<&mut Knockback>) {
    let keep = math::powf(0.5f32, time.delta_secs() / tuning.roster.movement.knockback_half_life);
    for mut knockback in &mut knockbacks {
        if knockback.0 == Vec2::ZERO {
            continue;
        }
        let decayed = knockback.0 * keep;
        knockback.0 = if decayed.length() < KNOCKBACK_REST_SPEED { Vec2::ZERO } else { decayed };
    }
}

/// Last line of defence: whatever happens, the hero stays on the map (if it
/// has an edge).
fn confine_hero(terrain: Res<Terrain>, mut hero: Single<(&mut Transform, &Body), With<Player>>) {
    let Some((width, height)) = terrain.tiles().bounds() else { return };
    let (transform, body) = &mut *hero;
    let min = Vec2::splat(body.radius);
    let max = (Vec2::new(width, height) - min).max(min);
    let position = transform.translation.truncate();
    let confined = position.clamp(min, max);
    if confined != position {
        transform.translation = confined.extend(transform.translation.z);
    }
}

pub(crate) fn register(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (integrate_velocities, decay_knockback, confine_hero)
            .chain()
            .in_set(GameSet::Movement.of(Owner::World)),
    );
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use emberbound_domain::world::{TILE_SIZE, Tile, WorldMap};

    use super::*;

    const RADIUS: f32 = 5.0;

    /// A map drawn in text, top row first: `.` is grass, `#` is rock.
    fn map(rows: &[&str]) -> WorldMap {
        let width = rows[0].len() as u32;
        let tiles = rows
            .iter()
            .rev()
            .flat_map(|row| row.chars().map(|c| if c == '#' { Tile::Rock } else { Tile::Grass }))
            .collect();
        WorldMap::from_tiles(width, rows.len() as u32, tiles)
    }

    /// World position of the centre of a tile.
    fn at(x: i32, y: i32) -> Vec2 {
        Vec2::from(WorldMap::tile_center(x, y))
    }

    const OPEN: &[&str] = &["......", "......", "......", "......", "......", "......"];

    /// Column 3 is a one-tile-thick wall across the whole map.
    const WALL: &[&str] =
        &["...#....", "...#....", "...#....", "...#....", "...#....", "...#....", "...#....", "...#...."];

    #[test]
    fn walking_on_open_ground_moves_by_the_full_delta() {
        let map = map(OPEN);
        let start = at(2, 2);
        let delta = Vec2::new(13.0, -9.5);
        assert_eq!(walk(&map, &[], start, delta, RADIUS, 0.0), start + delta);
    }

    #[test]
    fn walking_diagonally_into_a_wall_slides_along_it() {
        let map = map(WALL);
        let start = at(2, 3);
        let moved = walk(&map, &[], start, Vec2::new(20.0, 20.0), RADIUS, 0.0);
        assert!(moved.x < 3.0 * TILE_SIZE - RADIUS + 0.01, "x stops at the wall: {moved}");
        assert_eq!(moved.y, start.y + 20.0, "the free axis keeps moving");
        assert!(map.is_walkable_at(moved.x, moved.y, RADIUS));
    }

    #[test]
    fn a_huge_step_cannot_tunnel_through_a_thin_wall() {
        let map = map(WALL);
        let start = at(1, 3);
        for distance in [TILE_SIZE, 3.0 * TILE_SIZE, 6.0 * TILE_SIZE, 40.0 * TILE_SIZE] {
            let moved = walk(&map, &[], start, Vec2::new(distance, 0.0), RADIUS, 0.0);
            assert!(moved.x < 3.0 * TILE_SIZE, "{distance} units went through the wall to {moved}");
            assert_eq!(moved.y, start.y);
        }
    }

    #[test]
    fn walkers_on_the_endless_world_stop_at_obstacles_and_unloaded_ground() {
        use emberbound_domain::chunk::{CHUNK_SIZE, ChunkedWorld};
        let mut world = ChunkedWorld::new(4, 16);
        world.load_around(0, 0, 1);
        let start = Vec2::from(world.spawn_point());
        let edge = 2.0 * CHUNK_SIZE as f32 * TILE_SIZE;
        for angle in 0..16 {
            let delta = Vec2::from_angle(angle as f32 * std::f32::consts::TAU / 16.0) * 4.0 * edge;
            let moved = walk(&world, &[], start, delta, RADIUS, 0.0);
            assert!(world.is_walkable_at(moved.x, moved.y, RADIUS), "ended on blocked ground at {moved}");
            assert!(moved.abs().max_element() < edge, "walked off the loaded chunks to {moved}");
        }
    }

    #[test]
    fn a_walker_stuck_in_an_obstacle_can_walk_out() {
        let map = map(WALL);
        let start = at(3, 3);
        assert!(!map.is_walkable_at(start.x, start.y, RADIUS));
        let moved = walk(&map, &[], start, Vec2::new(2.0 * TILE_SIZE, 0.0), RADIUS, 0.0);
        assert_eq!(moved, start + Vec2::new(2.0 * TILE_SIZE, 0.0));
        assert!(map.is_walkable_at(moved.x, moved.y, RADIUS));
    }

    fn app(rows: &[&str]) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(20)))
            .insert_resource(Terrain::Valley(map(rows)))
            .init_resource::<Tuning>()
            .add_systems(Update, (integrate_velocities, decay_knockback).chain());
        // The first update only starts the clock.
        app.update();
        app
    }

    /// The shipped knockback half-life.
    fn half_life() -> f32 {
        Tuning::default().roster.movement.knockback_half_life
    }

    fn position(app: &App, entity: Entity) -> Vec2 {
        app.world().get::<Transform>(entity).unwrap().translation.truncate()
    }

    #[test]
    fn walkers_are_stopped_by_terrain_but_flyers_cross_it() {
        let mut app = app(WALL);
        let start = at(1, 3);
        let mover = |walks| {
            (
                Transform::from_translation(start.extend(0.0)),
                Velocity(Vec2::X * 200.0),
                Body { radius: RADIUS, walks },
            )
        };
        let walker = app.world_mut().spawn(mover(true)).id();
        let flyer = app.world_mut().spawn(mover(false)).id();
        let unbodied = app
            .world_mut()
            .spawn((Transform::from_translation(start.extend(0.0)), Velocity(Vec2::X * 200.0)))
            .id();
        for _ in 0..30 {
            app.update();
        }
        assert!(position(&app, walker).x < 3.0 * TILE_SIZE, "the walker stays west of the wall");
        assert!(position(&app, flyer).x > 4.0 * TILE_SIZE, "the flyer passes over it");
        assert!(position(&app, unbodied).x > 4.0 * TILE_SIZE, "no body, no collision");
    }

    /// An ice pillar (#192) stops walkers as a tree would, lets flyers
    /// over, and lets a walker it rose round walk out.
    #[test]
    fn ice_pillars_stop_walkers_but_not_flyers() {
        let mut app = app(OPEN);
        let start = at(0, 2);
        let pillar = start + Vec2::X * TILE_SIZE * 2.0;
        app.world_mut().spawn((Transform::from_translation(pillar.extend(0.0)), IceWall { radius: 6.0 }));
        let mover = |at: Vec2, walks| {
            (
                Transform::from_translation(at.extend(0.0)),
                Velocity(Vec2::X * 200.0),
                Body { radius: RADIUS, walks },
            )
        };
        let walker = app.world_mut().spawn(mover(start, true)).id();
        let flyer = app.world_mut().spawn(mover(start, false)).id();
        let caught = app.world_mut().spawn(mover(pillar, true)).id();
        for _ in 0..20 {
            app.update();
        }
        assert!(position(&app, walker).x <= pillar.x - 6.0 - RADIUS + 0.01, "the walker stops at the pillar");
        assert!(position(&app, flyer).x > pillar.x + TILE_SIZE, "the flyer passes over it");
        assert!(position(&app, caught).x > pillar.x + 6.0 + RADIUS, "the caught walker walks out");
        let pillar_moved = app.world_mut().query::<(&Transform, &IceWall)>().single(app.world()).unwrap().0;
        assert_eq!(pillar_moved.translation.truncate(), pillar, "a pillar stands still");
    }

    /// A one-tile gap in a wall (#369: a sand tile between water): the hero,
    /// a few units off its centre, is eased in and walks through; a
    /// monster as far off is not, and stays on its side.
    #[test]
    fn the_hero_is_eased_into_a_one_tile_gap_and_a_monster_is_not() {
        let mut app = app(&["...#.#...", "...#.#...", ".........", "........."]);
        let start = at(4, 0) + Vec2::new(6.0, 0.0);
        let mover = || {
            (
                Transform::from_translation(start.extend(0.0)),
                Velocity(Vec2::Y * 70.0),
                Body { radius: RADIUS, walks: true },
            )
        };
        let hero = app.world_mut().spawn((Player, mover())).id();
        let monster = app.world_mut().spawn(mover()).id();
        for _ in 0..150 {
            app.update();
        }
        assert!(position(&app, hero).y > 3.0 * TILE_SIZE, "the hero went through: {}", position(&app, hero));
        assert!(
            position(&app, monster).y < 2.0 * TILE_SIZE,
            "the monster stayed: {}",
            position(&app, monster)
        );
    }

    #[test]
    fn a_chilled_mover_walks_slower_but_is_knocked_back_as_far() {
        let mut app = app(OPEN);
        let start = at(1, 1);
        let mut walker = |chilled: bool, velocity: Vec2, knockback: Vec2| {
            let transform = Transform::from_translation(start.extend(0.0));
            let mut walker = app.world_mut().spawn((transform, Velocity(velocity), Knockback(knockback)));
            if chilled {
                walker.insert(Chilled { slow: 0.3, remaining: 9.0 });
            }
            walker.id()
        };
        let plain = walker(false, Vec2::X * 50.0, Vec2::ZERO);
        let chilled = walker(true, Vec2::X * 50.0, Vec2::ZERO);
        let shoved = walker(true, Vec2::ZERO, Vec2::Y * 50.0);
        app.update();
        let walked = |entity| position(&app, entity) - start;
        // Each step is paced to the view: one unit across the plane, as long on the screen.
        let paced = |way: Vec2| ViewAngle::get().pace(way).length();
        let (across, up) = (paced(Vec2::X), paced(Vec2::Y));
        assert!((walked(plain).x - across).abs() < 1e-4, "{}", walked(plain));
        assert!((walked(chilled).x - 0.7 * across).abs() < 1e-4, "30% slower: {}", walked(chilled));
        assert!((walked(shoved).y - up).abs() < 1e-4, "knockback is not slowed: {}", walked(shoved));
    }

    #[test]
    fn a_sandstorm_pushes_everyone_and_a_blizzard_slows_them() {
        use emberbound_core::GameRng;
        use emberbound_domain::profile::RealmId;
        use emberbound_domain::weather::WeatherRules;
        let walked = |realm: RealmId, velocity: Vec2| {
            let mut app = app(OPEN);
            app.init_resource::<RunStats>();
            let (rules, mut rng) = (WeatherRules::shipped(), GameRng::new(3));
            let half = rules.lasts / 2.0;
            for dt in [rules.after.1, half] {
                let mut stats = app.world_mut().resource_mut::<RunStats>();
                stats.weather.step(dt, &rules, realm, None, false, &mut rng);
            }
            let (start, body) = (at(1, 1), Body { radius: 1.0, walks: false });
            let walker = app.world_mut().spawn((
                Transform::from_translation(start.extend(0.0)),
                Velocity(velocity),
                body,
            ));
            let walker = walker.id();
            app.update();
            (position(&app, walker) - start).length()
        };
        assert!(walked(RealmId::Sunscar, Vec2::ZERO) > 0.3, "blown along where it stands");
        assert_eq!(walked(RealmId::Frostfang, Vec2::ZERO), 0.0);
        let (cold, calm) =
            (walked(RealmId::Frostfang, Vec2::X * 50.0), ViewAngle::get().pace(Vec2::X * 50.0));
        assert!(cold < 0.65 * calm.length(), "{cold}");
    }

    /// Walking right and walking down the screen at one speed cover the
    /// same distance on the screen, and so does every way between: the
    /// view squashes steps up and down the screen, and the pace undoes it.
    #[test]
    fn a_speed_looks_the_same_on_the_screen_every_way() {
        let mut app = app(OPEN);
        let view = ViewAngle::get();
        let start = at(3, 3);
        let ways: Vec<Vec2> =
            (0..8).map(|n| Vec2::from_angle(n as f32 * std::f32::consts::FRAC_PI_4)).collect();
        let walkers: Vec<Entity> = ways
            .iter()
            .map(|&stick| {
                let transform = Transform::from_translation(start.extend(0.0));
                app.world_mut().spawn((transform, Velocity(view.steer(stick) * 50.0))).id()
            })
            .collect();
        app.update();
        for (stick, walker) in ways.iter().zip(walkers) {
            let shown = view.to_screen(position(&app, walker) - start);
            assert!((shown.length() - 1.0).abs() < 1e-3, "{stick} went {} on the screen", shown.length());
            assert!(shown.normalize().dot(*stick) > 0.999, "{stick} went {shown}");
        }
    }

    #[test]
    fn knockback_halves_every_half_life_then_rests() {
        let mut app = app(OPEN);
        // Advance by exactly one half-life per update.
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(half_life())));
        let entity = app.world_mut().spawn(Knockback(Vec2::new(64.0, 0.0))).id();
        let knockback = |app: &App| app.world().get::<Knockback>(entity).unwrap().0;

        app.update();
        assert!((knockback(&app).x - 32.0).abs() < 0.5, "{}", knockback(&app));
        app.update();
        assert!((knockback(&app).x - 16.0).abs() < 0.5, "{}", knockback(&app));

        for _ in 0..10 {
            app.update();
        }
        assert_eq!(knockback(&app), Vec2::ZERO, "slow knockback snaps to rest");
    }

    #[test]
    fn knockback_just_above_rest_speed_snaps_to_zero_once_below_it() {
        let mut app = app(OPEN);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(half_life())));
        let entity = app.world_mut().spawn(Knockback(Vec2::new(0.0, KNOCKBACK_REST_SPEED * 1.5))).id();
        app.update();
        assert_eq!(app.world().get::<Knockback>(entity).unwrap().0, Vec2::ZERO);
    }

    #[test]
    fn the_hero_is_kept_on_the_map() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Terrain::Valley(map(OPEN)))
            .add_systems(Update, confine_hero);
        let (width, height) = (6.0 * TILE_SIZE, 6.0 * TILE_SIZE);
        let body = Body { radius: RADIUS, walks: true };
        let cases = [
            (Vec2::new(-50.0, -50.0), Vec2::splat(RADIUS)),
            (Vec2::new(width + 30.0, 40.0), Vec2::new(width - RADIUS, 40.0)),
            (Vec2::new(40.0, height + 1.0), Vec2::new(40.0, height - RADIUS)),
            (Vec2::new(40.0, 50.0), Vec2::new(40.0, 50.0)),
        ];
        let hero = app.world_mut().spawn((Player, Transform::from_xyz(0.0, 0.0, 7.0), body)).id();
        for (placed, expected) in cases {
            app.world_mut().get_mut::<Transform>(hero).unwrap().translation = placed.extend(7.0);
            app.update();
            let transform = app.world().get::<Transform>(hero).unwrap();
            assert_eq!(transform.translation.truncate(), expected, "placed at {placed}");
            assert_eq!(transform.translation.z, 7.0, "depth is kept");
        }
    }
}
