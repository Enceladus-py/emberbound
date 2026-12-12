//! A small Yarpak Woods clearing: tiled ground with raised ledges and a pond,
//! a dirt path, pines, round trees, bushes, rocks, grass tufts and the hearth fire.

use crate::lowpoly::{LowPoly, hex};
use crate::{OUTLINE_TEXELS, Outline, PIXELS_PER_UNIT};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

// The game's palette (crates/pixelart/src/palette.rs).
pub const OUTLINE: [u8; 3] = hex(0x2b1b33);
pub const COAL: [u8; 3] = hex(0x1d1a24);
pub const STONE_DARK: [u8; 3] = hex(0x45414f);
pub const STONE: [u8; 3] = hex(0x73738a);
pub const STONE_LIGHT: [u8; 3] = hex(0xa3a8b8);
pub const STEEL: [u8; 3] = hex(0xd3d9e2);
pub const RED: [u8; 3] = hex(0xc23a3e);
pub const MAROON: [u8; 3] = hex(0x7c2238);
pub const ORANGE: [u8; 3] = hex(0xf5932e);
pub const GOLD: [u8; 3] = hex(0xfacd4e);
pub const CREAM: [u8; 3] = hex(0xfdf1b0);
pub const BARK_DARK: [u8; 3] = hex(0x54362e);
pub const BARK: [u8; 3] = hex(0x8a5a3a);
pub const SAND: [u8; 3] = hex(0xdcc084);
pub const SKIN: [u8; 3] = hex(0xf2bd96);
pub const GREEN_DEEP: [u8; 3] = hex(0x1e5440);
pub const GREEN: [u8; 3] = hex(0x38824a);
pub const GRASS_SHADE: [u8; 3] = hex(0x4f9c4a);
pub const GRASS: [u8; 3] = hex(0x5aa84e);
pub const LIME: [u8; 3] = hex(0x98d660);
pub const NAVY: [u8; 3] = hex(0x263468);
pub const BLUE: [u8; 3] = hex(0x3b6cba);
pub const SKY: [u8; 3] = hex(0x5fafe4);

/// Tiles per side of the clearing.
const SIZE: i32 = 48;
/// The height of one ledge step, in world units (16 texels make a unit).
const STEP: f32 = 0.75;
/// How deep the pond's water sits below the grass.
const WATER_DEPTH: f32 = 0.2;
/// Where the hearth fire burns.
pub const HEARTH: Vec2 = Vec2::new(2.2, -1.4);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ground {
    Grass,
    Path,
    Water,
}

/// The ground the hero walks on, and what stands on it.
#[derive(Resource)]
pub struct Woods {
    /// Ledge tier of each tile (0 is the clearing floor).
    tiers: Vec<i32>,
    ground: Vec<Ground>,
    /// Trunks, rocks and the hearth: a centre and a radius each.
    pub obstacles: Vec<(Vec2, f32)>,
}

/// A deterministic hash of a tile, in `[0, 1)`.
fn hash(x: i32, z: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (z as u32).wrapping_mul(0xd816_3841)
        ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0x00ff_ffff) as f32 / 16_777_216.0
}

/// Smooth value noise with cells of `cell` tiles.
fn noise(x: f32, z: f32, cell: f32, seed: u32) -> f32 {
    let (fx, fz) = (x / cell, z / cell);
    let (ix, iz) = (fx.floor() as i32, fz.floor() as i32);
    let (tx, tz) = (fx - ix as f32, fz - iz as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sz) = (s(tx), s(tz));
    let a = hash(ix, iz, seed) + (hash(ix + 1, iz, seed) - hash(ix, iz, seed)) * sx;
    let b = hash(ix, iz + 1, seed) + (hash(ix + 1, iz + 1, seed) - hash(ix, iz + 1, seed)) * sx;
    a + (b - a) * sz
}

impl Woods {
    fn generate() -> Self {
        let n = (SIZE * SIZE) as usize;
        let mut tiers = vec![0; n];
        let mut ground = vec![Ground::Grass; n];
        for j in 0..SIZE {
            for i in 0..SIZE {
                let c = tile_center(i, j);
                let k = (j * SIZE + i) as usize;
                let from_middle = c.length();
                let rim = c.x.abs().max(c.y.abs());
                let ledge = noise(c.x, c.y, 7.0, 1) + 0.25 * (rim / 24.0).powi(2);
                let on_path = (c.x - 2.6 * (c.y * 0.33).sin()).abs() < 0.9;
                if on_path {
                    ground[k] = Ground::Path;
                } else if from_middle > 6.0 {
                    if ledge > 0.88 {
                        tiers[k] = 2;
                    } else if ledge > 0.7 {
                        tiers[k] = 1;
                    } else if noise(c.x, c.y, 6.0, 2) < 0.22 {
                        ground[k] = Ground::Water;
                    }
                }
            }
        }
        Self { tiers, ground, obstacles: vec![(HEARTH, 0.6)] }
    }

    fn index(&self, p: Vec2) -> Option<usize> {
        let (i, j) = ((p.x + SIZE as f32 / 2.0).floor() as i32, (p.y + SIZE as f32 / 2.0).floor() as i32);
        ((0..SIZE).contains(&i) && (0..SIZE).contains(&j)).then(|| (j * SIZE + i) as usize)
    }

    fn top(&self, i: i32, j: i32) -> f32 {
        if !(0..SIZE).contains(&i) || !(0..SIZE).contains(&j) {
            return 0.0;
        }
        let k = (j * SIZE + i) as usize;
        match self.ground[k] {
            Ground::Water => -WATER_DEPTH,
            _ => self.tiers[k] as f32 * STEP,
        }
    }

    /// Height of the ground under a point.
    pub fn height(&self, p: Vec2) -> f32 {
        let i = (p.x + SIZE as f32 / 2.0).floor() as i32;
        let j = (p.y + SIZE as f32 / 2.0).floor() as i32;
        self.top(i, j)
    }

    /// Whether a hero of radius `r` may stand at `p`: on the clearing floor, out
    /// of the water, clear of trunks and rocks and inside the woods.
    pub fn walkable(&self, p: Vec2, r: f32) -> bool {
        let limit = SIZE as f32 / 2.0 - 3.0;
        if p.x.abs() > limit || p.y.abs() > limit {
            return false;
        }
        for corner in [Vec2::new(-r, -r), Vec2::new(r, -r), Vec2::new(-r, r), Vec2::new(r, r)] {
            let Some(k) = self.index(p + corner * 0.7) else { return false };
            if self.tiers[k] != 0 || self.ground[k] == Ground::Water {
                return false;
            }
        }
        self.obstacles.iter().all(|(c, radius)| c.distance(p) > radius + r)
    }
}

fn tile_center(i: i32, j: i32) -> Vec2 {
    Vec2::new(i as f32 - SIZE as f32 / 2.0 + 0.5, j as f32 - SIZE as f32 / 2.0 + 0.5)
}

/// The ground as one mesh: a flat top per tile, and cliff walls wherever a
/// neighbour sits lower.
fn ground_mesh(woods: &Woods) -> LowPoly {
    let mut lp = LowPoly::default();
    for j in 0..SIZE {
        for i in 0..SIZE {
            let k = (j * SIZE + i) as usize;
            let c = tile_center(i, j);
            let y = woods.top(i, j);
            let tier = woods.tiers[k];
            let color = match woods.ground[k] {
                Ground::Path => SAND,
                Ground::Water => {
                    if hash(i, j, 8) > 0.85 {
                        SKY
                    } else {
                        BLUE
                    }
                }
                Ground::Grass => {
                    // Higher ledges catch more sun; patches of deeper grass on the floor.
                    if tier > 0 {
                        GRASS
                    } else if noise(c.x, c.y, 5.0, 3) > 0.6 {
                        GRASS_SHADE
                    } else {
                        GRASS
                    }
                }
            };
            let (x0, x1, z0, z1) = (c.x - 0.5, c.x + 0.5, c.y - 0.5, c.y + 0.5);
            lp.quad(
                [Vec3::new(x0, y, z0), Vec3::new(x1, y, z0), Vec3::new(x1, y, z1), Vec3::new(x0, y, z1)],
                Vec3::Y,
                color,
            );
            // Walls down to each lower neighbour.
            for (di, dj, out) in [(1, 0, Vec3::X), (-1, 0, -Vec3::X), (0, 1, Vec3::Z), (0, -1, -Vec3::Z)] {
                let low = woods.top(i + di, j + dj);
                if low >= y {
                    continue;
                }
                let edge = Vec3::new(c.x, 0.0, c.y) + out * 0.5;
                let along = Vec3::new(out.z, 0.0, out.x) * 0.5;
                let wall = if woods.ground[k] == Ground::Water {
                    BARK_DARK
                } else if tier == 2 {
                    STONE
                } else {
                    BARK
                };
                // A strip of darker grass along the lip, then the earth below it.
                let lip = (y - 1.0 / PIXELS_PER_UNIT).max(low);
                let at = |a: f32, h: f32| edge + along * a + Vec3::Y * h;
                lp.quad([at(-1.0, lip), at(1.0, lip), at(1.0, y), at(-1.0, y)], out, GREEN);
                lp.quad([at(-1.0, low), at(1.0, low), at(1.0, lip), at(-1.0, lip)], out, wall);
            }
        }
    }
    lp
}

/// The kinds of standing prop. Each is built once and shared by every copy,
/// so all copies of one draw as one batch.
#[derive(Clone, Copy)]
enum Prop {
    Pine,
    Oak,
    Bush,
    Rock,
    Pebble,
}

fn prop_mesh(prop: Prop) -> LowPoly {
    let mut lp = LowPoly::default();
    match prop {
        Prop::Pine => {
            lp.prism(Vec3::ZERO, 0.12, 0.5, 5, 0.3, BARK_DARK);
            lp.cone(Vec3::Y * 0.35, 0.72, 0.9, 6, 0.0, GREEN_DEEP);
            lp.cone(Vec3::Y * 0.85, 0.56, 0.8, 6, 0.5, GREEN);
            lp.cone(Vec3::Y * 1.3, 0.38, 0.7, 6, 0.0, GRASS_SHADE);
        }
        Prop::Oak => {
            lp.prism(Vec3::ZERO, 0.14, 0.75, 5, 0.0, BARK);
            lp.ico(Vec3::Y * 1.15, Vec3::new(0.7, 0.6, 0.7), Quat::from_rotation_y(0.4), GREEN);
            lp.ico(Vec3::new(0.25, 1.45, 0.15), Vec3::splat(0.38), Quat::from_rotation_x(0.6), GRASS);
        }
        Prop::Bush => {
            lp.ico(Vec3::Y * 0.22, Vec3::new(0.42, 0.3, 0.38), Quat::from_rotation_y(0.9), GREEN);
            lp.ico(Vec3::new(0.12, 0.4, 0.05), Vec3::splat(0.18), Quat::IDENTITY, GRASS);
        }
        Prop::Rock => {
            lp.ico(Vec3::Y * 0.18, Vec3::new(0.48, 0.32, 0.38), Quat::from_rotation_y(0.3), STONE);
            lp.ico(Vec3::new(0.3, 0.1, 0.25), Vec3::splat(0.16), Quat::from_rotation_z(0.5), STONE_LIGHT);
        }
        Prop::Pebble => {
            lp.ico(Vec3::Y * 0.06, Vec3::new(0.16, 0.1, 0.13), Quat::from_rotation_y(1.1), STONE_LIGHT);
        }
    }
    lp
}

/// Materials shared by the whole scene.
#[derive(Resource, Clone)]
pub struct Palette {
    /// Lit, rough, no shine: the colour comes from each vertex.
    pub lit: Handle<StandardMaterial>,
    /// The outline shell: unlit plum, only back faces.
    pub outline: Handle<StandardMaterial>,
}

/// Spawns a mesh with its outline shell as a child.
pub fn spawn_outlined(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &Palette,
    lp: &LowPoly,
    transform: Transform,
) -> Entity {
    let thickness = OUTLINE_TEXELS / PIXELS_PER_UNIT / transform.scale.max_element();
    let hull = meshes.add(lp.hull(thickness));
    let body = meshes.add(lp.mesh());
    spawn_with_hull(commands, palette, body, hull, transform)
}

fn spawn_with_hull(
    commands: &mut Commands,
    palette: &Palette,
    body: Handle<Mesh>,
    hull: Handle<Mesh>,
    transform: Transform,
) -> Entity {
    commands
        .spawn((Mesh3d(body), MeshMaterial3d(palette.lit.clone()), transform))
        .with_child((Mesh3d(hull), MeshMaterial3d(palette.outline.clone()), NotShadowCaster, Outline))
        .id()
}

/// Marks the flames, which flicker.
#[derive(Component)]
pub struct Flame {
    pub phase: f32,
}

/// Marks the hearth's light, which flickers with the flames.
#[derive(Component)]
pub struct HearthLight;

pub fn spawn_woods(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let palette = Palette {
        lit: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 1.0,
            reflectance: 0.0,
            ..default()
        }),
        outline: materials.add(StandardMaterial {
            base_color: Color::srgb_u8(OUTLINE[0], OUTLINE[1], OUTLINE[2]),
            unlit: true,
            cull_mode: Some(bevy::render::render_resource::Face::Front),
            ..default()
        }),
    };
    let mut woods = Woods::generate();

    commands.spawn((Mesh3d(meshes.add(ground_mesh(&woods).mesh())), MeshMaterial3d(palette.lit.clone())));

    // One mesh and one shell per kind of prop, shared by every copy.
    let kinds = [Prop::Pine, Prop::Oak, Prop::Bush, Prop::Rock, Prop::Pebble];
    let shared: Vec<(Handle<Mesh>, Handle<Mesh>)> = kinds
        .iter()
        .map(|&k| {
            let lp = prop_mesh(k);
            (meshes.add(lp.mesh()), meshes.add(lp.hull(OUTLINE_TEXELS / PIXELS_PER_UNIT)))
        })
        .collect();
    let mut tuft = LowPoly::default();
    for (dx, dz, h) in [(-0.05, 0.0, 0.16), (0.04, 0.03, 0.22), (0.0, -0.05, 0.13)] {
        tuft.cone(Vec3::new(dx, 0.0, dz), 0.05, h, 3, dx * 9.0, LIME);
    }
    let tuft = meshes.add(tuft.mesh());

    for j in 0..SIZE {
        for i in 0..SIZE {
            let k = (j * SIZE + i) as usize;
            if woods.ground[k] != Ground::Grass {
                continue;
            }
            let c = tile_center(i, j);
            if c.length() < 4.5 {
                continue;
            }
            let rim = c.x.abs().max(c.y.abs());
            let forest = 0.1 + 0.6 * ((rim - 15.0) / 6.0).clamp(0.0, 1.0);
            let roll = hash(i, j, 11);
            let jitter = Vec2::new(hash(i, j, 12) - 0.5, hash(i, j, 13) - 0.5) * 0.5;
            let at = c + jitter;
            let y = woods.top(i, j);
            let turn = Quat::from_rotation_y(hash(i, j, 14) * std::f32::consts::TAU);
            let size = 0.85 + hash(i, j, 15) * 0.4;
            let pick = if roll < forest {
                Some(if hash(i, j, 16) < 0.6 { 0 } else { 1 })
            } else if roll < forest + 0.05 {
                Some(2)
            } else if roll < forest + 0.08 {
                Some(3)
            } else if roll < forest + 0.11 {
                Some(4)
            } else {
                None
            };
            if let Some(p) = pick {
                let (body, hull) = shared[p].clone();
                let transform =
                    Transform::from_xyz(at.x, y, at.y).with_rotation(turn).with_scale(Vec3::splat(size));
                spawn_with_hull(&mut commands, &palette, body, hull, transform);
                if woods.tiers[k] == 0 && p != 4 {
                    let r = [0.22, 0.25, 0.3, 0.4, 0.0][p] * size;
                    woods.obstacles.push((at, r));
                }
            } else if hash(i, j, 17) < 0.45 {
                let t = Vec2::new(hash(i, j, 18) - 0.5, hash(i, j, 19) - 0.5) * 0.8;
                commands.spawn((
                    Mesh3d(tuft.clone()),
                    MeshMaterial3d(palette.lit.clone()),
                    Transform::from_xyz(c.x + t.x, y, c.y + t.y).with_rotation(turn),
                    NotShadowCaster,
                ));
            }
        }
    }

    spawn_hearth(&mut commands, &mut meshes, &mut materials, &palette);
    commands.insert_resource(palette);
    commands.insert_resource(woods);
}

fn spawn_hearth(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    palette: &Palette,
) {
    let base = Vec3::new(HEARTH.x, 0.0, HEARTH.y);
    let mut ring = LowPoly::default();
    for i in 0..7 {
        let a = i as f32 / 7.0 * std::f32::consts::TAU;
        let p = Vec3::new(a.cos() * 0.42, 0.05, a.sin() * 0.42);
        let shade = if i % 2 == 0 { STONE } else { STONE_DARK };
        ring.ico(p, Vec3::new(0.12, 0.09, 0.1), Quat::from_rotation_y(a), shade);
    }
    // Two crossed logs and the coals.
    let mut logs = LowPoly::default();
    logs.cuboid(Vec3::new(0.0, 0.06, 0.0), Vec3::new(0.3, 0.05, 0.06), BARK);
    logs.cuboid(Vec3::new(0.0, 0.13, 0.0), Vec3::new(0.06, 0.05, 0.3), BARK_DARK);
    logs.cuboid(Vec3::new(0.0, 0.02, 0.0), Vec3::new(0.22, 0.02, 0.22), COAL);
    spawn_outlined(commands, meshes, palette, &ring, Transform::from_translation(base));
    spawn_outlined(commands, meshes, palette, &logs, Transform::from_translation(base));

    // Flames: unlit, so they glow whatever the light.
    for (offset, radius, height, color, phase) in [
        (Vec3::new(0.0, 0.12, 0.0), 0.2, 0.55, ORANGE, 0.0),
        (Vec3::new(0.05, 0.14, 0.03), 0.12, 0.42, GOLD, 1.7),
        (Vec3::new(-0.06, 0.13, -0.04), 0.08, 0.3, CREAM, 3.1),
    ] {
        let mut lp = LowPoly::default();
        lp.cone(Vec3::ZERO, radius, height, 4, phase, color);
        let material = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, ..default() });
        commands.spawn((
            Mesh3d(meshes.add(lp.mesh())),
            MeshMaterial3d(material),
            Transform::from_translation(base + offset),
            NotShadowCaster,
            Flame { phase },
        ));
    }
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(ORANGE[0], ORANGE[1], ORANGE[2]),
            intensity: 60_000.0,
            range: 7.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(base + Vec3::Y * 0.7),
        HearthLight,
    ));
}

pub fn flicker(
    time: Res<Time>,
    mut flames: Query<(&Flame, &mut Transform)>,
    mut light: Query<&mut PointLight, With<HearthLight>>,
) {
    let t = time.elapsed_secs();
    for (flame, mut transform) in &mut flames {
        let wobble = (t * 9.0 + flame.phase).sin() * 0.5 + (t * 23.0 + flame.phase * 2.0).sin() * 0.5;
        transform.scale = Vec3::new(1.0 - wobble * 0.08, 1.0 + wobble * 0.18, 1.0 - wobble * 0.08);
        transform.rotation = Quat::from_rotation_y(t * 2.0 + flame.phase);
    }
    for mut light in &mut light {
        light.intensity = 60_000.0 * (1.0 + 0.12 * (t * 11.0).sin() + 0.06 * (t * 29.0).sin());
    }
}
