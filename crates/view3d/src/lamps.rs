//! Lights in the dark realms (#283): the hero's own lantern, and lamp posts
//! along the way. And in every realm, a faint ember ring on the ground under
//! the hero, so the player finds them at a glance in the thick of a horde on
//! a small phone screen.
//!
//! Sazkara's bog and Kulzar's basalt are dark of themselves, so the sun
//! alone leaves the hero and the creatures round them hard to see. There the
//! hero carries a warm lantern that lights them and whatever comes close,
//! and lamps stand here and there on the walkable ground (lanterns on posts
//! in the bog, braziers in the caldera), so the field never goes black and
//! the player sees where they are going. A realm whose [`Mood`] asks for
//! neither gets neither.
//!
//! Cheap on purpose: a lantern and a handful of lamps near the view, as
//! point lights without shadows, each lamp two shared cubes. Lamps stand
//! where a hash of the world puts them, so the same ground always has the
//! same lamps, and only those near the view exist.

use std::collections::HashMap;

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use emberbound_core::ground::tile_hash;
use emberbound_core::{GameState, HeroState, MainCamera, Player, Terrain, TorchLight, TorchTint, Tuning};
use emberbound_domain::world::{Tile, WorldMap};

use crate::light::Mood;
use crate::{ground_view, to_3d};

/// How high over the hero their lantern hangs, and how far it is held
/// towards the camera, so it lights the faces the player sees.
const LANTERN_HEIGHT: f32 = 34.0;
const LANTERN_FORWARD: f32 = 18.0;
/// How far the lantern's light reaches, in world units.
const LANTERN_RANGE: f32 = 170.0;
/// The side of the square of the world each lamp may stand in.
const LAMP_CELL: f32 = 140.0;
/// The share, out of 1000, of cells that have a lamp.
const LAMP_CHANCE: usize = 600;
/// How high a lamp's flame burns, and how far its light reaches.
const LAMP_HEIGHT: f32 = 18.0;
const LAMP_RANGE: f32 = 110.0;
/// The side of the flame's cube in a lamp's lantern.
const FLAME_SIDE: f32 = 5.0;
/// How far past the view lamps are kept, so they light the edge before
/// they come into it.
const LAMP_MARGIN: f32 = 40.0;
/// The lantern's and the lamps' light: warm, like the game's embers.
const FLAME: Color = Color::srgb(1.0, 0.78, 0.52);
/// The ring under the hero: its radii on the ground, how far below the
/// hero's middle their feet are, and its colour.
const RING_INNER: f32 = 8.5;
const RING_OUTER: f32 = 11.0;
const RING_DROP: f32 = 7.0;
const RING: Color = Color::srgba(1.0, 0.7, 0.35, 0.6);

/// A point light's power, in lumens, that lights `lux` at `distance`.
fn lumens(lux: f32, distance: f32) -> f32 {
    lux * 4.0 * std::f32::consts::PI * distance * distance
}

/// The power of the lantern in this light.
pub(crate) fn lantern_light(mood: &Mood) -> f32 {
    lumens(mood.lantern, LANTERN_HEIGHT)
}

/// The hero's lantern.
#[derive(Component, Debug)]
pub(crate) struct Lantern;

/// The ember ring on the ground under the hero.
#[derive(Component, Debug)]
pub(crate) struct HeroRing;

/// A lamp post, in the cell of the world it stands in.
#[derive(Component, Debug)]
pub(crate) struct Lamp;

/// The run's lamps: how they look, how bright they are and which cells
/// have one standing.
#[derive(Resource, Debug)]
pub(crate) struct Lamps {
    post: Handle<Mesh>,
    head: Handle<Mesh>,
    wood: Handle<StandardMaterial>,
    flame: Handle<StandardMaterial>,
    lux: f32,
    standing: HashMap<IVec2, Entity>,
}

/// A lamp's wood, its foot at the origin: the post, and round the flame a
/// lantern's sill, corner bars, roof and knob. One mesh, so a lamp costs no
/// more to draw than a bare post.
fn lamp_post() -> Mesh {
    let mut lamp =
        Mesh::from(Cuboid::new(2.0, LAMP_HEIGHT, 2.0)).translated_by(Vec3::new(0.0, LAMP_HEIGHT / 2.0, 0.0));
    let top = LAMP_HEIGHT + FLAME_SIDE;
    let bar = FLAME_SIDE / 2.0;
    let mut parts = vec![
        (Vec3::new(6.0, 1.0, 6.0), Vec3::new(0.0, LAMP_HEIGHT - 0.5, 0.0)),
        (Vec3::new(6.0, 1.0, 6.0), Vec3::new(0.0, top + 0.5, 0.0)),
        (Vec3::new(2.0, 1.5, 2.0), Vec3::new(0.0, top + 1.75, 0.0)),
    ];
    for (x, z) in [(-bar, -bar), (-bar, bar), (bar, -bar), (bar, bar)] {
        parts.push((Vec3::new(1.0, FLAME_SIDE, 1.0), Vec3::new(x, LAMP_HEIGHT + FLAME_SIDE / 2.0, z)));
    }
    for (size, at) in parts {
        let part = Mesh::from(Cuboid::from_size(size)).translated_by(at);
        lamp.merge(&part).expect("cuboids have the same attributes");
    }
    lamp
}

/// Lights the hero with a lantern and readies the lamps, where the run's
/// realm asks for them.
pub(crate) fn set_up(
    mut commands: Commands,
    hero: Res<HeroState>,
    screen: Res<State<GameState>>,
    tuning: Res<Tuning>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mood = Mood::on(*screen.get(), &hero, &tuning);
    commands.remove_resource::<Lamps>();
    // Flat on the ground: the annulus turned from upright to lying down,
    // and drawn out in depth as the ground is (see `to_3d`): a circle on
    // the ground, which an isometric view squashes (#339).
    let squash = emberbound_core::ViewAngle::get().squash;
    let ring = Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
        .with_scale(Vec3::new(1.0, squash / crate::SIN_PITCH, 1.0));
    // None in the ember vale: it says where the hero's feet are, and there a
    // dragon flies high over it. Players flew the ring to the embers, and past them.
    if *screen.get() != GameState::EmberVale {
        commands.spawn((
            Mesh3d(meshes.add(Annulus::new(RING_INNER, RING_OUTER))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: RING,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
            ring,
            NotShadowCaster,
            NotShadowReceiver,
            HeroRing,
            DespawnOnExit(*screen.get()),
        ));
    }
    // In a run it is lit once the night falls (#619), if not before. The camp
    // has its fire.
    if *screen.get() != GameState::Hearth {
        commands.spawn((
            PointLight {
                intensity: lantern_light(&mood),
                range: LANTERN_RANGE,
                color: FLAME,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::default(),
            crate::light::lantern_shows(&mood),
            Lantern,
            DespawnOnExit(*screen.get()),
        ));
    }
    if mood.lamps > 0.0 {
        commands.insert_resource(Lamps {
            post: meshes.add(lamp_post()),
            head: meshes.add(Cuboid::from_length(FLAME_SIDE)),
            wood: materials.add(StandardMaterial {
                base_color: Color::srgb(0.32, 0.24, 0.2),
                perceptual_roughness: 0.9,
                ..default()
            }),
            flame: materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.82, 0.5),
                unlit: true,
                ..default()
            }),
            lux: mood.lamps,
            standing: HashMap::new(),
        });
    }
}

/// The great fire of the Hearth camp (#424), which lights the camp's night.
#[derive(Component, Debug)]
pub(crate) struct FireLight;

/// How high over the ground the fire's light hangs, held a little towards the
/// camera so it lights the faces the player sees; how far it reaches; and how
/// strongly it lights the ground a [`FIRE_LIT`] away, in lux.
const FIRE_HEIGHT: f32 = 60.0;
const FIRE_FORWARD: f32 = 34.0;
const FIRE_RANGE: f32 = 420.0;
const FIRE_LUX: f32 = 1_300.0;
const FIRE_LIT: f32 = 90.0;
const FIRE_COLOR: Color = Color::srgb(1.0, 0.62, 0.3);
/// How much the fire's light flickers.
const FLICKER: f32 = 0.09;

/// Lights the camp by its fire, which burns in the middle of its map.
pub(crate) fn light_fire(mut commands: Commands, terrain: Res<Terrain>) {
    let at = Vec2::from(terrain.tiles().spawn_point());
    commands.spawn((
        PointLight {
            intensity: lumens(FIRE_LUX, FIRE_LIT),
            range: FIRE_RANGE,
            color: FIRE_COLOR,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(to_3d(at, FIRE_HEIGHT) + Vec3::Z * FIRE_FORWARD),
        FireLight,
        DespawnOnExit(GameState::Hearth),
    ));
}

/// The fire's light wavers as the flame does.
pub(crate) fn flicker(time: Res<Time>, mut fires: Query<&mut PointLight, With<FireLight>>) {
    let t = time.elapsed_secs();
    // Incommensurate waves: it never repeats visibly.
    let wave = (t * 7.3).sin() * 0.5 + (t * 12.7 + 1.3).sin() * 0.3 + (t * 3.1 + 0.4).sin() * 0.2;
    for mut fire in &mut fires {
        fire.intensity = lumens(FIRE_LUX, FIRE_LIT) * (1.0 + FLICKER * wave);
    }
}

/// How high a torch's flame burns over its foot (#447), how far before it
/// its light is held, how far it reaches and how brightly it lights the
/// ground a [`TORCH_LIT`] away, in lux.
const TORCH_HEIGHT: f32 = 30.0;
const TORCH_FORWARD: f32 = 26.0;
const TORCH_RANGE: f32 = 130.0;
const TORCH_LUX: f32 = 1_100.0;
const TORCH_LIT: f32 = 30.0;

/// The light of the torch `.0`.
#[derive(Component, Debug)]
pub(crate) struct TorchLamp(Entity);

/// Gives each burning torch of the camp's path its light, as bright as it
/// has caught, wavering out of step with the others.
pub(crate) fn light_torches(
    mut commands: Commands,
    time: Res<Time>,
    torches: Query<(Entity, &TorchLight, &Transform, Option<&TorchTint>)>,
    screen: Res<State<GameState>>,
    mut lamps: Query<(&TorchLamp, &mut PointLight)>,
) {
    let t = time.elapsed_secs();
    let mut lit = Vec::new();
    for (lamp, mut light) in &mut lamps {
        lit.push(lamp.0);
        let glow = torches.get(lamp.0).map_or(0.0, |(_, torch, ..)| torch.0);
        let phase = lamp.0.index_u32() as f32 * 1.7;
        let wave = (t * 8.1 + phase).sin() * 0.6 + (t * 13.3 + phase * 2.0).sin() * 0.4;
        light.intensity = lumens(TORCH_LUX, TORCH_LIT) * glow * (1.0 + FLICKER * wave);
    }
    for (torch, light, foot, tint) in &torches {
        if light.0 <= 0.0 || lit.contains(&torch) {
            continue;
        }
        let at = to_3d(foot.translation.truncate(), TORCH_HEIGHT) + Vec3::Z * TORCH_FORWARD;
        commands.spawn((
            PointLight {
                intensity: 0.0,
                range: TORCH_RANGE,
                color: tint.map_or(FIRE_COLOR, |tint| tint.0),
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(at),
            TorchLamp(torch),
            DespawnOnExit(*screen.get()),
        ));
    }
}

/// Keeps the lantern over the hero and the ring under their feet.
pub(crate) fn follow_hero(
    detail: Res<crate::Detail>,
    player: Query<&Transform, (With<Player>, Without<Lantern>, Without<HeroRing>)>,
    mut lantern: Query<&mut Transform, (With<Lantern>, Without<HeroRing>)>,
    mut ring: Query<&mut Transform, (With<HeroRing>, Without<Lantern>)>,
) {
    let Ok(hero) = player.single() else { return };
    let at = hero.translation.truncate();
    if let Ok(mut lantern) = lantern.single_mut() {
        lantern.translation = to_3d(at, LANTERN_HEIGHT) + Vec3::Z * LANTERN_FORWARD;
    }
    if let Ok(mut ring) = ring.single_mut() {
        // A hair above the ground, so it never flickers into it, and moving
        // as the hero does.
        ring.translation = to_3d(at, 0.2) + crate::on_screen(-Vec2::Y * RING_DROP) + detail.step(at);
    }
}

/// Where the lamp of `cell` stands, if it has one: somewhere inside it,
/// steady for the same cell.
fn lamp_in(cell: IVec2) -> Option<Vec2> {
    let hash = tile_hash(cell.x, cell.y, 0x1a4b_9e37);
    if hash % 1000 >= LAMP_CHANCE {
        return None;
    }
    let roll = |shift: u32| ((hash >> shift) % 1000) as f32 / 1000.0;
    let inside = Vec2::new(0.15 + roll(10) * 0.7, 0.15 + roll(20) * 0.7);
    Some((cell.as_vec2() + inside) * LAMP_CELL)
}

/// Whether a lamp may stand at `at`: on open ground, not in water or lava,
/// a tree or a rock, nor on a burning bank.
fn open_ground(terrain: &Terrain, at: Vec2) -> bool {
    let (tx, ty) = WorldMap::tile_coords(at.x, at.y);
    matches!(terrain.tiles().tile(tx, ty), Tile::Grass | Tile::TallGrass | Tile::Flowers | Tile::Dirt)
}

/// Sets up the lamps near the view and takes down those that have left it.
pub(crate) fn place(
    mut commands: Commands,
    lamps: Option<ResMut<Lamps>>,
    terrain: Res<Terrain>,
    screen: Res<State<GameState>>,
    main: Query<(&Transform, &Projection), With<MainCamera>>,
) {
    let Some(mut lamps) = lamps else { return };
    let Ok(main) = main.single() else { return };
    let (centre, view) = ground_view(main);
    let half = view / 2.0 + Vec2::splat(LAMP_MARGIN);
    let low = ((centre - half) / LAMP_CELL).floor().as_ivec2();
    let high = ((centre + half) / LAMP_CELL).floor().as_ivec2();
    let near = |cell: IVec2| cell.cmpge(low).all() && cell.cmple(high).all();
    lamps.standing.retain(|&cell, &mut lamp| {
        let keep = near(cell);
        if !keep {
            commands.entity(lamp).try_despawn();
        }
        keep
    });
    for x in low.x..=high.x {
        for y in low.y..=high.y {
            let cell = IVec2::new(x, y);
            if lamps.standing.contains_key(&cell) {
                continue;
            }
            let Some(at) = lamp_in(cell).filter(|&at| open_ground(&terrain, at)) else { continue };
            let lamp = commands
                .spawn((
                    Transform::from_translation(to_3d(at, 0.0)),
                    Visibility::Visible,
                    Lamp,
                    DespawnOnExit(*screen.get()),
                    children![
                        (
                            Mesh3d(lamps.post.clone()),
                            MeshMaterial3d(lamps.wood.clone()),
                            Transform::default(),
                        ),
                        (
                            Mesh3d(lamps.head.clone()),
                            MeshMaterial3d(lamps.flame.clone()),
                            Transform::from_xyz(0.0, LAMP_HEIGHT + FLAME_SIDE / 2.0, 0.0),
                            NotShadowCaster,
                            NotShadowReceiver,
                        ),
                        (
                            PointLight {
                                intensity: lumens(lamps.lux, LAMP_HEIGHT + 4.0),
                                range: LAMP_RANGE,
                                color: FLAME,
                                shadow_maps_enabled: false,
                                ..default()
                            },
                            Transform::from_xyz(0.0, LAMP_HEIGHT + 4.0, 0.0),
                        ),
                    ],
                ))
                .id();
            lamps.standing.insert(cell, lamp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_light_is_as_bright_as_asked_where_asked() {
        let power = lumens(900.0, 20.0);
        let lux = power / (4.0 * std::f32::consts::PI * 20.0 * 20.0);
        assert!((lux - 900.0).abs() < 0.01);
    }

    /// Lamps stand inside their own cell, the same each time, and about
    /// as often as asked: enough to light the way, not a lamp everywhere.
    #[test]
    fn lamps_stand_steady_in_their_cells() {
        let mut count = 0;
        for x in -20..20 {
            for y in -20..20 {
                let cell = IVec2::new(x, y);
                assert_eq!(lamp_in(cell), lamp_in(cell));
                if let Some(at) = lamp_in(cell) {
                    count += 1;
                    let local = at / LAMP_CELL - cell.as_vec2();
                    assert!(local.cmpgt(Vec2::splat(0.1)).all() && local.cmplt(Vec2::splat(0.9)).all());
                }
            }
        }
        let share = count as f32 / 1600.0;
        assert!((0.5..0.7).contains(&share), "{share}");
    }

    #[test]
    fn a_torch_is_lit_once_and_as_brightly_as_it_burns() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .init_state::<GameState>()
            .add_systems(Update, light_torches);
        let dark = app.world_mut().spawn((TorchLight(0.0), Transform::default())).id();
        app.world_mut().spawn((TorchLight(1.0), Transform::from_xyz(50.0, 0.0, 0.0)));
        let lights = |app: &mut App| {
            (0..3).for_each(|_| app.update());
            let mut lights = app.world_mut().query::<&PointLight>();
            lights.iter(app.world()).map(|light| light.intensity).collect::<Vec<_>>()
        };
        let one = lights(&mut app);
        assert!(one.len() == 1 && one[0] > 0.0, "{one:?}");
        app.world_mut().get_mut::<TorchLight>(dark).unwrap().0 = 0.5;
        let two = lights(&mut app);
        assert!(two.len() == 2 && two[1] > 0.0 && two[1] < two[0], "{two:?}");
    }

    /// The lantern frames its flame and stands on the ground.
    #[test]
    fn a_lamp_stands_on_the_ground_and_roofs_its_flame() {
        use bevy::mesh::VertexAttributeValues;
        let mesh = lamp_post();
        let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("no positions")
        };
        let heights = || points.iter().map(|point| point[1]);
        assert_eq!(heights().fold(f32::MAX, f32::min), 0.0);
        assert!(heights().fold(f32::MIN, f32::max) > LAMP_HEIGHT + FLAME_SIDE);
    }

    /// A view on a phone in landscape has a few lamps near it, not dozens
    /// of point lights.
    #[test]
    fn only_a_few_lamps_light_a_view() {
        let half = Vec2::new(192.0, 108.0) + Vec2::splat(LAMP_MARGIN);
        let cells = ((half * 2.0 / LAMP_CELL).ceil() + Vec2::ONE).as_ivec2();
        assert!(cells.x * cells.y <= 20, "{cells}");
    }
}
