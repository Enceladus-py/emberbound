//! The ground in 3D: the realm's own tile art on flat ground, lit by the
//! sun and shaded by what stands on it; trees, rocks and ruins as voxel
//! models of their own sprites, standing still so the eye can rest; tufts
//! of grass and flowers that bend away from the hero; and water
//! lying a step below its banks, rippling and catching the light. In a
//! realm of molten ground (Kulzar) the water is lava, which glows of
//! itself, and so do the hot reds and oranges of its banks and cracks.
//!
//! Streamed in chunks around the camera like the flat ground, from the
//! same baked chunk images ([`emberbound_core::ground`]), with the edges
//! between kinds of ground rounded off and wandering instead of following
//! the tile grid. There are no ledges or raised blocks: the hero never
//! jumps, so the ground is flat.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use emberbound_core::ground::{
    CHUNK_TILES, GroundLook, bake_chunk, chunks_over, chunks_to_bake, shade_relief, tile_hash, view_area,
};
use emberbound_core::{
    GameState, Halls, HeroState, MainCamera, Player, PlayerProfile, SpriteId, SpriteLibrary, Terrain, Tuning,
    ViewAngle, WORLD_SCREENS,
};
use emberbound_domain::world::{TILE_SIZE, Tile, TileSource, WorldMap};

use crate::light::Mood;
use crate::voxel::{self, Builder, Puff};
use crate::{COS_PITCH, FEET_Y, ground_direction, main_view, to_3d};

/// Chunks drawn beyond the edge of the view, and kept until this far.
const DRAW_MARGIN: i32 = 1;
const KEEP_MARGIN: i32 = 2;
/// Grass within this many world units of the hero bends away.
const BEND_REACH: f32 = 14.0;
/// How far grass right at the hero's feet leans, in radians.
const BEND_MOST: f32 = 0.9;
/// How far below the banks the water lies.
const WATER_DEPTH: f32 = 1.5;
/// Half the side of the water plane, in world units: wider than any view.
const WATER_HALF: f32 = 512.0;
/// Seconds each frame of the water's ripple shows.
const WATER_FRAME: f32 = 0.3;

/// Stands a model up: heights are stretched so they show at the art's own
/// size (see the crate docs).
fn upright() -> Vec3 {
    Vec3::new(1.0, 1.0 / COS_PITCH, 1.0)
}

/// The flat quad every chunk's ground is drawn on, one chunk wide, its
/// bottom-left corner at the origin.
#[derive(Resource, Debug)]
pub(crate) struct ChunkQuad(Handle<Mesh>);

impl FromWorld for ChunkQuad {
    fn from_world(world: &mut World) -> Self {
        Self(world.resource_mut::<Assets<Mesh>>().add(chunk_quad()))
    }
}

/// A flat patch of 2D ground in 3D: from `corner` along the 2D world's `x`
/// and `y` by `side`, laid as the ground is (see [`to_3d`]), its texture
/// laid `repeat` times each way, the image's top row along the far edge.
fn ground_patch(corner: Vec2, side: f32, repeat: f32) -> Mesh {
    let at = |x: f32, y: f32| (to_3d(corner, 0.0) + ground_direction(Vec2::new(x, y))).to_array();
    let positions = vec![at(0.0, 0.0), at(side, 0.0), at(side, side), at(0.0, side)];
    let uvs = vec![[0.0, repeat], [repeat, repeat], [repeat, 0.0], [0.0, 0.0]];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 4])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]))
}

/// One chunk of ground lying flat, from its bottom-left corner at the
/// origin, so that, seen at [`crate::PITCH`], it covers its chunk of the 2D
/// world: stretched into the screen, and turned into a diamond in an
/// isometric view (#339).
fn chunk_quad() -> Mesh {
    let side = CHUNK_TILES as f32 * TILE_SIZE;
    ground_patch(Vec2::ZERO, side, 1.0)
}

/// The voxel models of the realm's obstacles and grass, and the material
/// they share, kept for the whole session.
#[derive(Resource)]
pub(crate) struct Models {
    /// `None` for a frame with nothing in it.
    obstacles: HashMap<(SpriteId, usize), Option<Handle<Mesh>>>,
    /// A tuft of grass, and one in flower, for each kind of tall grass.
    tufts: HashMap<(SpriteId, bool), Handle<Mesh>>,
    /// White and rough: the models carry their colours in their vertices.
    lit: Handle<StandardMaterial>,
}

impl FromWorld for Models {
    fn from_world(world: &mut World) -> Self {
        let lit = world.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial {
            perceptual_roughness: 0.95,
            reflectance: 0.1,
            ..default()
        });
        Self { obstacles: HashMap::new(), tufts: HashMap::new(), lit }
    }
}

impl Models {
    fn obstacle(
        &mut self,
        id: SpriteId,
        frame: usize,
        sprites: &SpriteLibrary,
        meshes: &mut Assets<Mesh>,
    ) -> Option<Handle<Mesh>> {
        let frame = frame % sprites.frames(id).max(1);
        self.obstacles
            .entry((id, frame))
            .or_insert_with(|| {
                let size = sprites.size(id).as_uvec2();
                let pixels = voxel::peel_outline(sprites.pixels(id, frame), size.x, size.y);
                let model = voxel::model(&pixels, size.x, size.y, false, Puff::for_size(size.x, size.y));
                (!model.is_empty()).then(|| meshes.add(model.never_turned().mesh()))
            })
            .clone()
    }

    fn tuft(
        &mut self,
        look: GroundLook,
        flowering: bool,
        sprites: &SpriteLibrary,
        meshes: &mut Assets<Mesh>,
    ) -> Handle<Mesh> {
        let grass = look.ground(Tile::TallGrass);
        self.tufts
            .entry((grass, flowering))
            .or_insert_with(|| {
                let [dark, light] = grass_colors(sprites.pixels(grass, 0));
                let bloom = flowering.then(|| bloom_color(sprites.pixels(look.ground(Tile::Flowers), 0)));
                meshes.add(tuft(dark, light, bloom).mesh())
            })
            .clone()
    }
}

/// How bright a pixel is.
fn luma(pixel: &[u8; 4]) -> f32 {
    0.2126 * pixel[0] as f32 + 0.7152 * pixel[1] as f32 + 0.0722 * pixel[2] as f32
}

/// The opaque pixels of an RGBA8 image.
fn opaque(pixels: &[u8]) -> Vec<[u8; 4]> {
    pixels.as_chunks::<4>().0.iter().copied().filter(|p| p[3] > 127).collect()
}

/// A darker and a lighter colour of a grass tile, for its tufts.
fn grass_colors(pixels: &[u8]) -> [[u8; 4]; 2] {
    let mut opaque = opaque(pixels);
    if opaque.is_empty() {
        return [[40, 90, 50, 255], [90, 160, 80, 255]];
    }
    opaque.sort_by(|a, b| luma(a).total_cmp(&luma(b)));
    let pick = |at: f32| {
        let p = opaque[((opaque.len() - 1) as f32 * at) as usize];
        [p[0], p[1], p[2], 255]
    };
    // The tile is mostly open field, so reach for its rarer roots and tips.
    [pick(0.08), pick(0.97)]
}

/// The most colourful pixel of a flower tile, for the blooms on its tufts.
fn bloom_color(pixels: &[u8]) -> [u8; 4] {
    let saturation = |p: &[u8; 4]| {
        let (most, least) = (p[0].max(p[1]).max(p[2]), p[0].min(p[1]).min(p[2]));
        most as i32 - least as i32
    };
    opaque(pixels)
        .into_iter()
        .max_by_key(saturation)
        .map_or([230, 120, 160, 255], |p| [p[0], p[1], p[2], 255])
}

/// A tuft of grass, two crossed cards of a few blades each, with blooms on
/// top when `bloom` is given. Stands on `y = 0`, centred.
fn tuft(dark: [u8; 4], light: [u8; 4], bloom: Option<[u8; 4]>) -> Builder {
    const BLADES: [&str; 5] = [".L.B.", ".L.L.", "DL.LD", "DDLD.", ".DDD."];
    let (w, h) = (5, BLADES.len() as u32);
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for row in BLADES {
        for c in row.chars() {
            pixels.extend(match c {
                'D' => dark,
                'L' => light,
                'B' => bloom.unwrap_or(light),
                _ => [0, 0, 0, 0],
            });
        }
    }
    let card = voxel::model(&pixels, w, h, false, Puff::FLAT);
    let mut out = Builder::default();
    out.add(&card, Transform::IDENTITY);
    out.add(&card, Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)));
    out
}

/// The chunks drawn right now, each one entity with everything on it as
/// children.
#[derive(Resource, Debug, Default)]
pub(crate) struct Shown(HashMap<(i32, i32), Entity>);

/// A tree, rock or ruin standing on the ground: it sinks low while it
/// stands in front of the hero, so a forest never hides them (#348).
#[derive(Component, Debug)]
pub(crate) struct Prop {
    /// Where its foot stands, in 3D.
    foot: Vec3,
    /// How tall it stands now: 1 in full, down to [`CUT_HEIGHT`].
    height: f32,
    /// How tall and how wide its model is, in 3D.
    size: Vec2,
}

/// The part of the ground props must stand on for their shadows to be seen,
/// in 3D: what the camera shows, and as far towards it and towards the sun
/// as a prop of some size reaches in.
#[derive(Debug, Clone, Copy)]
struct ShadeView {
    /// The middle of what the camera shows of the ground, and half its size.
    middle: Vec2,
    half: Vec2,
}

impl ShadeView {
    /// What the 2D camera shows, `centre` and `view` as [`main_view`] gives.
    fn of((centre, view): (Vec2, Vec2)) -> Self {
        let middle = to_3d(centre, 0.0);
        Self { middle: Vec2::new(middle.x, middle.z), half: view * Vec2::new(0.5, 0.5 / crate::SIN_PITCH) }
    }

    /// Whether the shadow of a prop of `size` standing at `foot` can fall on
    /// anything the camera shows.
    fn sees_shadow_of(self, foot: Vec3, size: Vec2) -> bool {
        let travel = Mood::WOODS.travel;
        // The furthest its shadow falls, along the ground, from its foot.
        let fall = Vec2::new(travel.x, travel.z) * (size.y / -travel.y);
        // It may fall on something as tall standing below the screen's edge,
        // whose top still shows.
        let below = size.y * COS_PITCH / crate::SIN_PITCH;
        let spare = size.x * 0.5 + SHADE_SPARE;
        let from = self.middle - self.half - fall.max(Vec2::ZERO) - spare;
        let to = self.middle + self.half - fall.min(Vec2::ZERO) + Vec2::Y * below + spare;
        (from.x..=to.x).contains(&foot.x) && (from.y..=to.y).contains(&foot.z)
    }
}

/// Room round the view for the camera to move before a prop's shadow is
/// needed (world units): it is given one a frame after it comes near.
const SHADE_SPARE: f32 = 12.0;

/// Lets only the props whose shadows can be seen throw one. The sun's shadow
/// map covers far more than the screen, so without this the camp's forest is
/// drawn into it several times over what shows (most of the camp's frame on
/// a phone). On Low graphics the camp's forest, dark at its feet anyway,
/// throws none.
pub(crate) fn throw_shadows(
    mut commands: Commands,
    screen: Res<State<GameState>>,
    profile: Res<PlayerProfile>,
    camera: Query<(&Transform, &Projection), With<MainCamera>>,
    props: Query<(Entity, &Prop, Has<NotShadowCaster>)>,
) {
    let Ok(camera) = camera.single() else { return };
    let view = ShadeView::of(main_view(camera));
    let none = *screen.get() == GameState::Hearth && profile.settings.graphics.is_low();
    for (entity, prop, dark) in &props {
        let throws = !none && view.sees_shadow_of(prop.foot, prop.size);
        if throws && dark {
            commands.entity(entity).remove::<NotShadowCaster>();
        } else if !throws && !dark {
            commands.entity(entity).insert(NotShadowCaster);
        }
    }
}

/// How low a prop in front of the hero sinks, as a share of its height.
const CUT_HEIGHT: f32 = 0.3;
/// How far either side of the hero, and how far in front of them on the
/// screen, a prop sinks (world units on the screen).
const CUT_SIDE: f32 = 14.0;
const CUT_FRONT: f32 = 36.0;
/// How quickly a prop sinks and rises again (higher is quicker).
const CUT_RATE: f32 = 12.0;

/// Sinks the props that stand in front of the hero, between them and the
/// camera, and raises them again once the hero has passed.
pub(crate) fn cut_away(
    time: Res<Time>,
    hero: Query<&Transform, (With<Player>, Without<Prop>)>,
    mut props: Query<(&mut Prop, &mut Transform)>,
) {
    let Ok(hero) = hero.single() else { return };
    let feet = to_3d(hero.translation.truncate(), 0.0);
    let ease = 1.0 - (-CUT_RATE * time.delta_secs()).exp();
    for (mut prop, mut transform) in &mut props {
        // In front: nearer the camera, lower on the screen than the hero.
        let ahead = (prop.foot.z - feet.z) * crate::SIN_PITCH;
        let beside = (prop.foot.x - feet.x).abs();
        let goal = if ahead > 0.0 && ahead < CUT_FRONT && beside < CUT_SIDE { CUT_HEIGHT } else { 1.0 };
        if (prop.height - goal).abs() < 0.002 {
            continue;
        }
        prop.height += (goal - prop.height) * ease;
        if (prop.height - goal).abs() < 0.002 {
            prop.height = goal;
        }
        transform.scale = upright() * Vec3::new(1.0, prop.height, 1.0);
    }
}

/// A tuft or flower that bends away from the hero.
#[derive(Component, Debug)]
pub(crate) struct Grass {
    /// Where it grows, in 3D.
    at: Vec3,
    /// Its turn about the vertical, standing straight.
    turn: Quat,
}

/// The camp's ground as baked (#424), chunk by chunk, and the undercity's by how
/// many of its halls are open (0 is the camp): these maps never change,
/// so coming back from a screen lays it again without baking a pixel.
#[derive(Resource, Default)]
pub(crate) struct CampGround(HashMap<(usize, i32, i32), Handle<StandardMaterial>>);

/// Bakes and lays the chunks coming into view, and drops those well out
/// of it.
pub(crate) fn stream(
    mut commands: Commands,
    terrain: Res<Terrain>,
    sprites: Res<SpriteLibrary>,
    hero: Res<HeroState>,
    screen: Res<State<GameState>>,
    profile: Res<PlayerProfile>,
    quad: Res<ChunkQuad>,
    mut models: ResMut<Models>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut shown: ResMut<Shown>,
    mut camp: ResMut<CampGround>,
    camera: Query<(&Transform, &Projection), With<MainCamera>>,
    (tuning, halls): (Res<Tuning>, Option<Res<Halls>>),
) {
    let in_camp = *screen.get() == GameState::Hearth;
    // The undercity, and how many of its halls are open: the more, the more floor.
    let halls = halls.filter(|_| *screen.get() == GameState::Undercity);
    let place = if in_camp { Some(0) } else { halls.as_ref().map(|halls| halls.0.halls.len()) };
    let tiles = terrain.tiles();
    let look = GroundLook::on(*screen.get(), hero.realm);
    let lava = Mood::on(*screen.get(), &hero, &tuning).lava;
    let low = profile.settings.graphics.is_low();
    let view = view_area(camera.single().ok(), Vec2::from(tiles.spawn_point()));
    let (keep_min, keep_max) = chunks_over(view, KEEP_MARGIN);
    shown.0.retain(|&(x, y), chunk| {
        let keep = (keep_min.x..=keep_max.x).contains(&x) && (keep_min.y..=keep_max.y).contains(&y);
        if !keep {
            commands.entity(*chunk).despawn();
        }
        keep
    });
    for (chunk_x, chunk_y) in
        chunks_to_bake(&terrain, view, DRAW_MARGIN, |chunk| shown.0.contains_key(&chunk))
    {
        let (left, bottom) = (chunk_x * CHUNK_TILES, chunk_y * CHUNK_TILES);
        let baked = place.and_then(|place| camp.0.get(&(place, chunk_x, chunk_y)).cloned());
        let material = baked.unwrap_or_else(|| {
            let mut image = bake_chunk(tiles, &sprites, look, left, bottom);
            // Where two kinds of ground meet, the edge wanders and rounds off
            // instead of following the tile grid.
            let water =
                blend_borders(&mut image, |x, y| ground_at(tiles, &sprites, look, x, y), left, bottom);
            // Dunes catch the sun on one side and fall into shade on the other.
            shade_relief(&mut image, tiles, left, bottom);
            // Water shows through holes in the ground, from below.
            let mut wet = cut_water(&mut image, |x, y| water[y as usize * SIDE + x as usize]);
            // Past the camp's cliff there is only sky (#447).
            if in_camp {
                let fire = Vec2::from(tiles.spawn_point());
                let past = |at: Vec2| tuning.hub.trail.past_rim(ViewAngle::get().to_screen(at - fire).into());
                wet |= cut_off(&mut image, past, left, bottom);
            }
            // And round the undercity's halls only the dark.
            if let Some(halls) = &halls {
                wet |= cut_off(&mut image, |at| halls.0.off(Halls::from_world(at).into()), left, bottom);
            }
            // Molten ground glows where it is hot, even in the shade.
            let glow = (lava > 0.0).then(|| images.add(glow_mask(&image)));
            materials.add(StandardMaterial {
                base_color_texture: Some(images.add(image)),
                perceptual_roughness: 1.0,
                reflectance: 0.0,
                alpha_mode: if wet { AlphaMode::Mask(0.5) } else { AlphaMode::Opaque },
                emissive: if glow.is_some() { LinearRgba::rgb(lava, lava, lava) } else { LinearRgba::BLACK },
                emissive_texture: glow,
                ..default()
            })
        });
        if let Some(place) = place {
            camp.0.entry((place, chunk_x, chunk_y)).or_insert_with(|| material.clone());
        }
        let corner = Vec2::new(left as f32, bottom as f32) * TILE_SIZE;
        let origin = to_3d(corner, 0.0);
        let chunk = commands
            .spawn((
                Mesh3d(quad.0.clone()),
                MeshMaterial3d(material),
                Transform::from_translation(origin),
                NotShadowCaster,
                DespawnOnExit(*screen.get()),
            ))
            .id();
        for y in bottom..bottom + CHUNK_TILES {
            for x in left..left + CHUNK_TILES {
                let tile = tiles.tile(x, y);
                dress_tile(
                    &mut commands,
                    &mut models,
                    &sprites,
                    &mut meshes,
                    look,
                    chunk,
                    origin,
                    tile,
                    x,
                    y,
                    low,
                );
            }
        }
        shown.0.insert((chunk_x, chunk_y), chunk);
    }
}

/// Makes the water of a baked chunk see-through; `water(x, y)` says
/// whether pixel `(x, y)` of the image (from its top left) is water.
/// Whether there was any.
fn cut_water(image: &mut Image, water: impl Fn(u32, u32) -> bool) -> bool {
    let Some(data) = image.data.as_mut() else { return false };
    let mut any = false;
    for row in 0..SIDE {
        for column in 0..SIDE {
            if water(column as u32, row as u32) {
                data[(row * SIDE + column) * 4 + 3] = 0;
                any = true;
            }
        }
    }
    any
}

/// The stone along the cliff's edge, from its lip inwards: how far each
/// reaches in from the edge, and its colour.
const RIM_STONE: [(f32, [u8; 3]); 4] =
    [(1.2, [163, 168, 184]), (3.4, [115, 115, 138]), (5.0, [84, 82, 98]), (6.2, [58, 54, 66])];
/// How far the edge wanders in and out, in world units.
const RIM_WANDER: f32 = 5.0;

/// Cuts away the ground past an edge (the camp's cliff, the undercity's
/// floor) in the baked chunk whose bottom-left tile is `(left, bottom)`, and
/// lays bare stone along it. `off` is how far past it a point of the world is,
/// below zero on the ground. Whether any was cut.
fn cut_off(image: &mut Image, off: impl Fn(Vec2) -> f32, left: i32, bottom: i32) -> bool {
    let corner = Vec2::new(left as f32, bottom as f32) * TILE_SIZE;
    let past = |at: Vec2| off(corner + at);
    let side = SIDE as f32;
    // Most chunks are nowhere near it: the edge is a line, so look coarsely.
    let steps = || (0..=8).map(|step| step as f32 / 8.0 * side);
    if steps().all(|x| steps().all(|y| past(Vec2::new(x, y)) < -40.0)) {
        return false;
    }
    let Some(data) = image.data.as_mut() else { return false };
    let mut any = false;
    for (index, pixel) in data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (column, row) = ((index % SIDE) as i32, (SIDE - 1 - index / SIDE) as i32);
        let (x, y) = (left * TILE_SIZE as i32 + column, bottom * TILE_SIZE as i32 + row);
        let out = past(Vec2::new(column as f32 + 0.5, row as f32 + 0.5)) + (wander(x, y) - 1.0) * RIM_WANDER;
        if out > 0.0 {
            pixel[3] = 0;
            any = true;
        } else if let Some((_, stone)) = RIM_STONE.iter().find(|(reach, _)| -out < *reach) {
            pixel[..3].copy_from_slice(stone);
        }
    }
    any
}

/// Whether a pixel is hot: a bright, fiery red, orange or gold, like
/// lava and the glowing cracks of molten ground.
fn is_hot(pixel: [u8; 4]) -> bool {
    let [r, g, b, a] = pixel.map(i32::from);
    a > 127 && r >= 150 && r - g >= 45 && r - b >= 100
}

/// The glow of a baked chunk: its hot pixels as they are, everything else
/// black.
fn glow_mask(image: &Image) -> Image {
    let mut mask = image.clone();
    if let Some(data) = mask.data.as_mut() {
        for pixel in data.as_chunks_mut::<4>().0 {
            if !is_hot(*pixel) {
                *pixel = [0, 0, 0, 255];
            }
        }
    }
    mask
}

/// A chunk's side, in pixels.
const SIDE: usize = CHUNK_TILES as usize * TILE_SIZE as usize;
/// How far, in pixels, one kind of ground reaches over its neighbour's
/// edge at most.
const BLEND_REACH: f32 = 5.0;

/// What ground tile `(x, y)` shows: its kind, how strongly it spreads over
/// its neighbours, and its pixels.
#[derive(Clone, Copy)]
struct Ground<'a> {
    kind: SpriteId,
    rank: u8,
    pixels: &'a [u8],
}

/// The ground of tile `(x, y)`. Grass spreads over paths and sand, sand
/// over water, and the grass's own tall tufts and blooms over grass, so
/// paths, shores and meadows round off into each other.
fn ground_at<'a>(
    tiles: &dyn TileSource,
    sprites: &'a SpriteLibrary,
    look: GroundLook,
    x: i32,
    y: i32,
) -> Ground<'a> {
    let tile = tiles.tile(x, y);
    let rank = match tile {
        Tile::Water => 0,
        Tile::Dirt => 1,
        Tile::Sand => 2,
        Tile::Grass | Tile::Tree | Tile::Rock | Tile::Ruin => 3,
        Tile::TallGrass => 4,
        Tile::Flowers => 5,
    };
    let kind = look.ground(tile);
    Ground { kind, rank, pixels: sprites.pixels(kind, tile_hash(x, y, 0)) }
}

/// Smooth noise in `[0, 1)` over the ground, changing over a few pixels,
/// so edges wander instead of fraying.
fn wander(x: i32, y: i32) -> f32 {
    const CELL: i32 = 4;
    let (cx, cy) = (x.div_euclid(CELL), y.div_euclid(CELL));
    let (fx, fy) = (x.rem_euclid(CELL) as f32 / CELL as f32, y.rem_euclid(CELL) as f32 / CELL as f32);
    let at = |dx: i32, dy: i32| (tile_hash(cx + dx, cy + dy, 0xB1E2) % 1024) as f32 / 1024.0;
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (ease(fx), ease(fy));
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * fx;
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * fx;
    top + (bottom - top) * fy
}

/// Lets each kind of ground reach a few wandering pixels over the edge of
/// a neighbour it outranks, with round corners, in the baked chunk whose
/// bottom-left tile is `(left, bottom)`. Returns, pixel by pixel from the
/// image's top left, whether it still shows water.
fn blend_borders<'a>(
    image: &mut Image,
    ground: impl Fn(i32, i32) -> Ground<'a>,
    left: i32,
    bottom: i32,
) -> Vec<bool> {
    let tile_px = TILE_SIZE as i32;
    let mut water = vec![false; SIDE * SIDE];
    let Some(data) = image.data.as_mut() else { return water };
    for ty in 0..CHUNK_TILES {
        for tx in 0..CHUNK_TILES {
            let (x, y) = (left + tx, bottom + ty);
            let here = ground(x, y);
            let around: Vec<((i32, i32), Ground)> =
                [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)]
                    .into_iter()
                    .map(|(dx, dy)| ((dx, dy), ground(x + dx, y + dy)))
                    .filter(|(_, other)| other.rank > here.rank && other.kind != here.kind)
                    .collect();
            // Images are stored top row first while world y grows upwards.
            let top = (CHUNK_TILES - 1 - ty) as usize * tile_px as usize;
            let column0 = tx as usize * tile_px as usize;
            for row in 0..tile_px {
                for column in 0..tile_px {
                    let index = (top + row as usize) * SIDE + column0 + column as usize;
                    // This pixel's place in the world, in pixels, y up.
                    let (wx, wy) = (x * tile_px + column, y * tile_px + (tile_px - 1 - row));
                    let reach = BLEND_REACH * (0.35 + 0.65 * wander(wx, wy));
                    // The neighbour that reaches over this pixel, if any:
                    // the highest ranked, then the nearest.
                    let mut over: Option<(u8, f32, Ground)> = None;
                    for ((dx, dy), other) in &around {
                        // Distance from the pixel's centre to the
                        // neighbour tile's square: round at the corners.
                        let (px, py) = (column as f32 + 0.5, (tile_px - 1 - row) as f32 + 0.5);
                        let gap = |p: f32, d: i32| match d {
                            -1 => p,
                            1 => tile_px as f32 - p,
                            _ => 0.0,
                        };
                        let distance = gap(px, *dx).hypot(gap(py, *dy));
                        if distance < reach
                            && over.is_none_or(|(rank, near, _)| (other.rank, -distance) > (rank, -near))
                        {
                            over = Some((other.rank, distance, *other));
                        }
                    }
                    let shown = over.map_or(here, |(_, _, other)| other);
                    if over.is_some() {
                        let source = (row * tile_px + column) as usize * 4;
                        data[index * 4..index * 4 + 4].copy_from_slice(&shown.pixels[source..source + 4]);
                    }
                    water[index] = shown.rank == 0;
                }
            }
        }
    }
    water
}

/// A number in `[0, 1)` for a tile, steady from run to run.
fn roll(x: i32, y: i32, salt: u32) -> f32 {
    (tile_hash(x, y, salt) % 1024) as f32 / 1024.0
}

/// Puts on tile `(x, y)` what stands or grows there, as a child of its
/// chunk (whose origin is `origin` in 3D).
fn dress_tile(
    commands: &mut Commands,
    models: &mut Models,
    sprites: &SpriteLibrary,
    meshes: &mut Assets<Mesh>,
    look: GroundLook,
    chunk: Entity,
    origin: Vec3,
    tile: Tile,
    x: i32,
    y: i32,
    low: bool,
) {
    let centre = Vec2::from(WorldMap::tile_center(x, y));
    if let Some(id) = look.obstacle(tile) {
        // Its foot half a tile down the screen from its tile's middle, as
        // a hero's or a creature's is from theirs, so it covers the same
        // pixels as the flat one and blocks where it is drawn, however the
        // ground is turned (#339).
        let foot = to_3d(centre, 0.0) + crate::on_screen(-Vec2::Y * TILE_SIZE * 0.5);
        let Some(mesh) = models.obstacle(id, tile_hash(x, y, 1), sprites, meshes) else { return };
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(models.lit.clone()),
            Transform::from_translation(foot - origin).with_scale(upright()),
            Prop { foot, height: 1.0, size: sprites.size(id) * Vec2::new(1.0, 1.0 / COS_PITCH) },
            // Until [`throw_shadows`] finds its shadow can be seen.
            NotShadowCaster,
            ChildOf(chunk),
        ));
        return;
    }
    // Somewhere on the tile, away from its edges.
    let spot = |salt: u32| {
        let jitter = Vec2::new(roll(x, y, salt) - 0.5, roll(x, y, salt + 1) - 0.5) * TILE_SIZE * 0.7;
        to_3d(centre + jitter, 0.0)
    };
    let mut grow = |flowering: bool, at: Vec3, salt: u32| {
        let mesh = models.tuft(look, flowering, sprites, meshes);
        let turn = Quat::from_rotation_y(roll(x, y, salt) * std::f32::consts::TAU);
        let size = 0.85 + roll(x, y, salt + 1) * 0.3;
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(models.lit.clone()),
            Transform::from_translation(at - origin).with_rotation(turn).with_scale(upright() * size),
            Grass { at, turn },
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(chunk),
        ));
    };
    // On Low graphics quality, one tuft where two would grow and none
    // scattered over plain grass: far fewer cards to draw and bend.
    match tile {
        Tile::TallGrass => {
            grow(false, spot(10), 12);
            if !low {
                grow(false, spot(14), 16);
            }
        }
        Tile::Flowers => grow(true, spot(20), 22),
        // Plain grass stays plain: the field under the fight stays calm.
        _ => {}
    }
}

/// Grass near the hero leans away from them, more the nearer it is, and
/// stands straight again once they have passed.
pub(crate) fn bend_grass(
    hero: Query<&Transform, (With<Player>, Without<Grass>)>,
    mut grass: Query<(&Grass, &mut Transform)>,
) {
    let Ok(hero) = hero.single() else { return };
    // The hero's feet, on the 3D ground.
    let feet = to_3d(hero.translation.truncate(), 0.0) + crate::on_screen(Vec2::Y * FEET_Y);
    for (blade, mut transform) in &mut grass {
        let away = (blade.at - feet).with_y(0.0);
        let distance = away.length();
        let lean = if distance < BEND_REACH && distance > 0.01 {
            let axis = Vec3::Y.cross(away / distance);
            Quat::from_axis_angle(axis, BEND_MOST * (1.0 - distance / BEND_REACH)) * blade.turn
        } else {
            blade.turn
        };
        if transform.rotation != lean {
            transform.rotation = lean;
        }
    }
}

/// The water under the ground: one plane following the view, its ripple
/// animated.
#[derive(Resource, Debug)]
pub(crate) struct Water {
    material: Handle<StandardMaterial>,
    frames: Vec<Handle<Image>>,
    showing: usize,
    /// Whether it is lava, glowing in the frame it shows.
    glows: bool,
}

/// The plane the water is drawn on.
#[derive(Component, Debug)]
pub(crate) struct WaterPlane;

/// The texture of one frame of the water's ripple, laid tile after tile.
fn water_frame(pixels: &[u8], size: UVec2) -> Image {
    let mut image = Image::new(
        Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels.to_vec(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::nearest()
    });
    image
}

/// Lays the run's water under the ground.
pub(crate) fn set_up_water(
    mut commands: Commands,
    hero: Res<HeroState>,
    screen: Res<State<GameState>>,
    sprites: Res<SpriteLibrary>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // The camp has no water, and past its cliff the sky shows from below, as the
    // dark does round the undercity.
    if !matches!(screen.get(), GameState::InRun | GameState::EmberVale) {
        commands.remove_resource::<Water>();
        return;
    }
    let id = GroundLook::of(hero.realm).water();
    let lava = Mood::of(hero.realm).lava;
    let glows = lava > 0.0;
    let size = sprites.size(id).as_uvec2();
    let frames: Vec<_> = (0..sprites.frames(id))
        .map(|frame| images.add(water_frame(sprites.pixels(id, frame), size)))
        .collect();
    let material = materials.add(if glows {
        // Lava: a crusted, rough flow that lights itself, its own frame
        // glowing.
        StandardMaterial {
            base_color_texture: frames.first().cloned(),
            emissive_texture: frames.first().cloned(),
            emissive: LinearRgba::rgb(lava, lava, lava),
            perceptual_roughness: 0.8,
            reflectance: 0.1,
            ..default()
        }
    } else {
        StandardMaterial {
            base_color_texture: frames.first().cloned(),
            // Smoother than the ground: it catches the sun.
            perceptual_roughness: 0.35,
            reflectance: 0.35,
            ..default()
        }
    });
    // Centred on the origin, the texture repeating every tile of the 2D
    // ground, turned as the ground is.
    let side = WATER_HALF * 2.0;
    commands.spawn((
        Mesh3d(meshes.add(ground_patch(-Vec2::splat(WATER_HALF), side, side / TILE_SIZE))),
        MeshMaterial3d(material.clone()),
        Transform::default(),
        NotShadowCaster,
        WaterPlane,
        DespawnOnExit(*screen.get()),
    ));
    commands.insert_resource(Water { material, frames, showing: 0, glows });
}

/// Keeps the water under the view, moved in whole tiles so its ripples
/// stay put on the ground, and steps its ripple on.
pub(crate) fn water(
    time: Res<Time>,
    water: Option<ResMut<Water>>,
    main: Query<(&Transform, &Projection), (With<MainCamera>, Without<WaterPlane>)>,
    mut plane: Query<&mut Transform, With<WaterPlane>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(mut water) = water else { return };
    let Ok(main) = main.single() else { return };
    let (centre, _) = main_view(main);
    if let Ok(mut plane) = plane.single_mut() {
        // Moved in whole tiles of the 2D ground, so its ripples stay put.
        let snapped = (centre / TILE_SIZE).round() * TILE_SIZE;
        let at = to_3d(snapped, -WATER_DEPTH);
        if plane.translation != at {
            plane.translation = at;
        }
    }
    if water.frames.len() > 1 {
        let showing = (time.elapsed_secs() / WATER_FRAME) as usize % water.frames.len();
        if showing != water.showing {
            water.showing = showing;
            let texture = water.frames[showing].clone();
            let glows = water.glows;
            if let Some(mut material) = materials.get_mut(&water.material) {
                if glows {
                    material.emissive_texture = Some(texture.clone());
                }
                material.base_color_texture = Some(texture);
            }
        }
    }
}

fn forget(mut shown: ResMut<Shown>, mut commands: Commands) {
    // The entities went with the screen's state.
    shown.0.clear();
    commands.remove_resource::<Water>();
}

pub(crate) fn register(app: &mut App) {
    app.init_resource::<Shown>()
        .init_resource::<ChunkQuad>()
        .init_resource::<CampGround>()
        .init_resource::<Models>();
    for screen in WORLD_SCREENS {
        app.add_systems(OnExit(screen), forget);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A prop throws a shadow while any of it can show, and none well out of
    /// the view or behind the way the shadows fall.
    #[test]
    fn only_shadows_that_can_be_seen_are_thrown() {
        let view = ShadeView::of((Vec2::ZERO, Vec2::new(480.0, 216.0)));
        let tree = Vec2::new(32.0, 58.0);
        let sees = |x: f32, z: f32| view.sees_shadow_of(Vec3::new(x, 0.0, z), tree);
        let half = 108.0 / crate::SIN_PITCH;
        for (x, z) in [(0.0, 0.0), (239.0, -half), (-239.0, half)] {
            assert!(sees(x, z), "on the screen: {x}, {z}");
        }
        // The shadows fall to the right and away: from the left and from
        // below the screen they fall into it.
        assert!(sees(-280.0, 0.0) && sees(0.0, half + 100.0));
        assert!(!sees(300.0, 0.0) && !sees(0.0, -half - 60.0));
        assert!(!sees(-340.0, 0.0) && !sees(0.0, half + 180.0));
        // Every realm's sun shines the same way.
        for mood in [Mood::SNOW, Mood::DUNES, Mood::MARSH, Mood::CALDERA, Mood::CAMP] {
            assert_eq!(mood.travel, Mood::WOODS.travel);
        }
    }

    /// The chunk's ground, seen at the pitch, covers exactly its chunk of
    /// the 2D world.
    #[test]
    fn a_chunk_quad_covers_its_chunk() {
        let mesh = chunk_quad();
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions")
        };
        let side = CHUNK_TILES as f32 * TILE_SIZE;
        let far = Vec3::from(positions[2]);
        assert!((far - to_3d(Vec2::new(side, side), 0.0)).length() < 1e-3);
    }

    /// The ground ends at the cliff's edge: whole on the ledge, gone a few
    /// steps past it.
    #[test]
    fn the_ground_is_cut_away_past_the_cliff() {
        let hub = emberbound_domain::hub::HubTable::shipped();
        let angle = ViewAngle::get();
        let side = CHUNK_TILES as f32 * TILE_SIZE;
        let fire = Vec2::ZERO;
        let alpha = |camp: Vec2| {
            let at = fire + angle.to_ground(camp);
            let chunk = (at / side).floor();
            let mut image = Image::new(
                Extent3d { width: SIDE as u32, height: SIDE as u32, depth_or_array_layers: 1 },
                TextureDimension::D2,
                vec![255; SIDE * SIDE * 4],
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::RENDER_WORLD,
            );
            let (left, bottom) = (chunk.x as i32 * CHUNK_TILES, chunk.y as i32 * CHUNK_TILES);
            let past = |at: Vec2| hub.trail.past_rim(angle.to_screen(at - fire).into());
            cut_off(&mut image, past, left, bottom);
            let inside = at - chunk * side;
            let index = (SIDE - 1 - inside.y as usize) * SIDE + inside.x as usize;
            image.data.unwrap()[index * 4 + 3]
        };
        let ledge = Vec2::from(hub.trail.ledge);
        assert_eq!(alpha(ledge), 255);
        assert_eq!(alpha(ledge + Vec2::Y * 40.0), 0);
        assert_eq!(alpha(Vec2::new(0.0, 80.0)), 255, "none is cut in the camp");
    }

    #[test]
    fn rolls_are_steady_and_in_range() {
        for (x, y) in [(0, 0), (-5, 17), (1000, -3)] {
            let r = roll(x, y, 7);
            assert!((0.0..1.0).contains(&r));
            assert_eq!(r, roll(x, y, 7));
        }
    }

    #[test]
    fn water_tiles_are_cut_out_of_the_ground() {
        let side = CHUNK_TILES as u32 * TILE_SIZE as u32;
        let tile = TILE_SIZE as u32;
        let mut image = Image::new(
            Extent3d { width: side, height: side, depth_or_array_layers: 1 },
            TextureDimension::D2,
            vec![255; (side * side * 4) as usize],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        // Only the bottom-left tile is water.
        assert!(cut_water(&mut image, |x, y| x < tile && y >= side - tile));
        let data = image.data.as_ref().expect("pixels");
        let alpha = |column: u32, row: u32| data[((row * side + column) * 4 + 3) as usize];
        assert_eq!(alpha(0, side - 1), 0, "bottom left is water");
        assert_eq!(alpha(tile - 1, side - tile), 0);
        assert_eq!(alpha(tile, side - 1), 255, "its neighbour is not");
        assert_eq!(alpha(0, 0), 255);
        assert!(!cut_water(&mut image, |_, _| false));
    }

    /// Grass reaches a few wandering pixels over a lone path tile, rounding
    /// its corners, while the path's middle is left alone and nothing is
    /// marked as water.
    #[test]
    fn grass_rounds_off_a_lone_path() {
        let side = SIDE as u32;
        let tile = TILE_SIZE as usize;
        let mut image = Image::new(
            Extent3d { width: side, height: side, depth_or_array_layers: 1 },
            TextureDimension::D2,
            vec![0; SIDE * SIDE * 4],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        let grass = vec![200u8; tile * tile * 4];
        let path = vec![50u8; tile * tile * 4];
        let look = GroundLook::WOODS;
        let ground = |x: i32, y: i32| {
            if (x, y) == (3, 3) {
                Ground { kind: look.ground(Tile::Dirt), rank: 1, pixels: &path }
            } else {
                Ground { kind: look.ground(Tile::Grass), rank: 3, pixels: &grass }
            }
        };
        let water = blend_borders(&mut image, ground, 0, 0);
        assert!(water.iter().all(|&w| !w));
        let data = image.data.as_ref().expect("pixels");
        // Tile (3, 3) sits at columns 48.., rows from the top (8 - 1 - 3) * 16.
        let at = |column: usize, row: usize| data[(row * SIDE + column) * 4];
        let (left, top) = (3 * tile, (CHUNK_TILES as usize - 1 - 3) * tile);
        assert_eq!(at(left, top), 200, "the corner is grass");
        // The image starts blank, as no bake drew the path: its middle is left
        // as it was.
        assert_eq!(at(left + tile / 2, top + tile / 2), 0, "the middle keeps its own ground");
        let edge = (0..tile).filter(|&row| at(left, top + row) == 200).count();
        assert!(edge == tile, "grass covers the path's very edge");
    }

    #[test]
    fn tufts_are_two_crossed_cards_with_blooms() {
        let plain = tuft([10, 60, 20, 255], [60, 160, 70, 255], None);
        let flowering = tuft([10, 60, 20, 255], [60, 160, 70, 255], Some([230, 90, 140, 255]));
        assert!(!plain.is_empty());
        assert!(flowering.quads() >= plain.quads());
    }

    #[test]
    fn grass_colours_come_from_the_tile() {
        let pixels = [[20, 50, 20, 255], [40, 100, 40, 255], [90, 180, 90, 255], [0, 0, 0, 0]].concat();
        let [dark, light] = grass_colors(&pixels);
        assert!(luma(&dark) < luma(&light));
        assert_eq!(bloom_color(&[[100, 100, 100, 255], [230, 40, 120, 255]].concat()), [230, 40, 120, 255]);
    }

    /// Only the fiery colours of molten ground glow: lava, embers and hot
    /// cracks, not the black basalt, the grey ash or another realm's
    /// sand and flowers.
    #[test]
    fn only_hot_ground_glows() {
        let hot = [[0xf5, 0x93, 0x2e, 255], [0xfa, 0xcd, 0x4e, 255], [0xc2, 0x3a, 0x3e, 255]];
        let cold = [
            [0x1d, 0x1a, 0x24, 255],
            [0xa3, 0xa8, 0xb8, 255],
            [0x7c, 0x22, 0x38, 255],
            [0xcf, 0xa7, 0x66, 255],
            [0x4a, 0x70, 0x44, 255],
            [0xf5, 0x93, 0x2e, 0],
        ];
        assert!(hot.into_iter().all(is_hot));
        assert!(!cold.into_iter().any(is_hot));
        let image = Image::new(
            Extent3d { width: 2, height: 1, depth_or_array_layers: 1 },
            TextureDimension::D2,
            [hot[0], cold[0]].concat(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        let mask = glow_mask(&image);
        assert_eq!(mask.data.as_deref(), Some(&[hot[0], [0, 0, 0, 255]].concat()[..]));
    }
}
