//! The night sky past the Hearth camp's cliff (#447): stars, a crescent moon
//! and far wooded ridges, drawn in code pixel by pixel, a pixel to a world
//! unit like all other art, behind the ground the cliff's edge cuts away
//! (`terrain::cut_sky`).
//!
//! One quad facing the camera at the far end of its view, unlit: a draw
//! call. It follows the camera and lags a little behind it, in whole texels
//! of the image, so the sky is far away and its pixels keep their shape.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use emberbound_core::ground::tile_hash;
use emberbound_core::{GameState, MainCamera, PlayerProfile, Terrain, Tuning, ViewAngle};

use crate::{CAMERA_DISTANCE, CAMERA_FAR, Detail, facing_camera, to_3d};

/// The sky's picture: wider and taller than any view, lag and all.
const SIZE: UVec2 = UVec2::new(640, 300);
/// How far from the camera it hangs.
const DEPTH: f32 = CAMERA_FAR - 15.0;
/// How much of the camera's way the sky lags behind it, and at most how far.
const LAG: f32 = 0.12;
const LAG_MOST: Vec2 = Vec2::new(60.0, 24.0);
/// The camera's middle over the ledge's when the hero stands there, from
/// which the lag is counted.
const LOOK: f32 = 46.0;
/// The picture's row the far ridges stand on, down from its middle.
const HORIZON: i32 = 34;
/// One pixel in this many is a star (and on Low graphics quality).
const STARS: u32 = 115;
const STARS_LOW: u32 = 330;
/// The pictures the stars twinkle through, and how long each shows.
const TWINKLES: u32 = 4;
const TWINKLE_SECONDS: f32 = 0.55;

/// The night, from overhead down to the horizon.
const NIGHT: [[u8; 3]; 6] =
    [[30, 33, 56], [34, 39, 66], [40, 48, 78], [49, 60, 92], [62, 73, 106], [82, 90, 120]];
/// The far ridge, the near one, and the mist in the valley under them.
const RIDGE_FAR: [u8; 3] = [38, 46, 78];
const RIDGE_NEAR: [u8; 3] = [23, 29, 52];
const MIST: [u8; 3] = [30, 37, 63];
/// The stars' colours: most are pale blue, some white, a few warm.
const STAR_PALE: [u8; 3] = [150, 170, 220];
const STAR_WHITE: [u8; 3] = [240, 244, 255];
const STAR_WARM: [u8; 3] = [255, 222, 170];
const MOON: [u8; 3] = [250, 243, 214];
const MOON_DARK: [u8; 3] = [40, 48, 86];
/// Where the moon hangs, from the picture's middle, and how large it is.
const MOON_AT: (i32, i32) = (112, -12);
const MOON_RADIUS: f32 = 8.0;

/// The sky's pictures, drawn once a session for each graphics quality.
#[derive(Resource, Debug, Default)]
pub(crate) struct Skies([Vec<Handle<Image>>; 2]);

/// The quad the sky is on, and the pictures it goes through.
#[derive(Component, Debug)]
pub(crate) struct Sky {
    frames: Vec<Handle<Image>>,
    showing: usize,
}

/// Hangs the sky behind the camp.
pub(crate) fn set_up(
    mut commands: Commands,
    profile: Res<PlayerProfile>,
    mut skies: ResMut<Skies>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let low = profile.settings.graphics.is_low();
    let frames = &mut skies.0[usize::from(low)];
    if frames.is_empty() {
        // On Low the stars stand still: one picture.
        let count = if low { 1 } else { TWINKLES };
        frames.extend((0..count).map(|frame| images.add(picture(frame, low))));
    }
    commands.spawn((
        Sky { frames: frames.clone(), showing: 0 },
        Mesh3d(meshes.add(Rectangle::new(SIZE.x as f32, SIZE.y as f32))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: frames.first().cloned(),
            unlit: true,
            ..default()
        })),
        Transform::from_rotation(facing_camera()),
        NotShadowCaster,
        NotShadowReceiver,
        DespawnOnExit(GameState::Hearth),
    ));
}

/// Keeps the sky behind the view, a little slower than the camera, and its
/// stars twinkling.
pub(crate) fn follow(
    detail: Res<Detail>,
    time: Res<Time>,
    tuning: Res<Tuning>,
    terrain: Res<Terrain>,
    main: Query<&Transform, (With<MainCamera>, Without<Sky>)>,
    mut sky: Query<(&mut Sky, &mut Transform, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (Ok(main), Ok((mut sky, mut transform, material))) = (main.single(), sky.single_mut()) else {
        return;
    };
    let angle = ViewAngle::get();
    // Snapped as the 3D camera is, so the two share a grid.
    let middle = detail.snap(angle.to_screen(main.translation.truncate()));
    let fire = angle.to_screen(Vec2::from(terrain.tiles().spawn_point()));
    let rest = Vec2::from(tuning.hub.trail.ledge) + Vec2::Y * LOOK;
    let lag = ((rest - (middle - fire)) * LAG).clamp(-LAG_MOST, LAG_MOST);
    let lag = detail.snap(lag);
    let turn = facing_camera();
    let eye = to_3d(angle.to_ground(middle), 0.0) + turn * Vec3::Z * CAMERA_DISTANCE;
    transform.translation = eye + turn * lag.extend(-DEPTH);
    if sky.frames.len() > 1 {
        let showing = (time.elapsed_secs() / TWINKLE_SECONDS) as usize % sky.frames.len();
        if showing != sky.showing {
            sky.showing = showing;
            if let Some(mut material) = materials.get_mut(&material.0) {
                material.base_color_texture = Some(sky.frames[showing].clone());
            }
        }
    }
}

/// How high a ridge of far pines stands at column `x`: slow hills, with the
/// trees' tips along them.
fn ridge(x: i32, height: f32, wide: f32, seed: f32) -> i32 {
    let t = x as f32 / wide + seed;
    let hill = (t.sin() * 0.6 + (t * 2.3 + 1.0).sin() * 0.4 + 1.0) * 0.5;
    // A pine every few columns: up to its tip and down again.
    let pine = 4 - (x.rem_euclid(7) - 3).abs();
    let tall = (tile_hash(x.div_euclid(7), 0, seed.to_bits()) % 3) as i32;
    (height * (0.45 + hill)) as i32 + (pine + tall - 2).max(0)
}

/// Picture `frame` of the sky, its top row first.
fn picture(frame: u32, low: bool) -> Image {
    let (w, h) = (SIZE.x as i32, SIZE.y as i32);
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for row in 0..h {
        for column in 0..w {
            let [r, g, b] = pixel(column - w / 2, row - h / 2, frame, low);
            pixels.extend_from_slice(&[r, g, b, 255]);
        }
    }
    let mut image = Image::new(
        Extent3d { width: SIZE.x, height: SIZE.y, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}

/// The sky at `x` right of and `y` below its middle.
fn pixel(x: i32, y: i32, frame: u32, low: bool) -> [u8; 3] {
    let over = HORIZON - y;
    if over <= ridge(x, 9.0, 41.0, 0.7) - 6 {
        // The valley, its mist thinning upwards in a checker of pixels.
        let deep = -over;
        return if deep > 14 || (deep > 4 && (x + y) % 2 == 0) { MIST } else { RIDGE_NEAR };
    }
    if over <= ridge(x, 15.0, 67.0, 2.9) {
        return RIDGE_FAR;
    }
    if let Some(moon) = moon(x, y) {
        return moon;
    }
    star(x, y, frame, low).unwrap_or_else(|| night(x, y))
}

/// The night behind the stars, in even steps that mix along their seams.
fn night(x: i32, y: i32) -> [u8; 3] {
    let height = (HORIZON - y) as f32 / (HORIZON + SIZE.y as i32 / 2) as f32;
    let step = (1.0 - height.clamp(0.0, 1.0)).powf(2.2) * (NIGHT.len() - 1) as f32;
    let (whole, part) = (step.floor(), step.fract());
    // An ordered 2x2 pattern: a quarter, half, then three quarters mixed.
    let order = [[0.2, 0.7], [0.95, 0.45]][y.rem_euclid(2) as usize][x.rem_euclid(2) as usize];
    let at = whole as usize + usize::from(part > order);
    NIGHT[at.min(NIGHT.len() - 1)]
}

fn moon(x: i32, y: i32) -> Option<[u8; 3]> {
    let (dx, dy) = ((x - MOON_AT.0) as f32 + 0.5, (y - MOON_AT.1) as f32 + 0.5);
    if dx.hypot(dy) > MOON_RADIUS {
        return None;
    }
    // The dark of it is a disc off to its upper right.
    let lit = (dx - 3.6).hypot(dy + 2.4) > MOON_RADIUS - 0.6;
    Some(if lit { MOON } else { MOON_DARK })
}

/// The star at `(x, y)`, or an arm of a bright one next to it.
fn star(x: i32, y: i32, frame: u32, low: bool) -> Option<[u8; 3]> {
    // Thicker along a band across the sky, thinner in the haze low down.
    let band = ((y as f32 + 48.0) + x as f32 * 0.28).abs();
    let one_in = |x: i32, y: i32| {
        let every = if low { STARS_LOW } else { STARS };
        let every = if band < 24.0 { every / 2 } else { every };
        let every = if HORIZON - y < 34 { every * 3 } else { every };
        let hash = tile_hash(x, y, 0x57a2);
        hash.is_multiple_of(every as usize).then_some(hash / every as usize)
    };
    // How bright each is just now: one in five twinkles.
    let shine = |hash: usize| {
        let twinkles = hash.is_multiple_of(5) && !low;
        if twinkles { [1.0, 0.75, 0.5, 0.75][((hash / 5) as u32 + frame) as usize % 4] } else { 1.0 }
    };
    let bright = |hash: usize| hash % 100 < 5;
    let scaled = |color: [u8; 3], by: f32| {
        let sky = night(x, y);
        std::array::from_fn(|i| (f32::from(sky[i]) + (f32::from(color[i]) - f32::from(sky[i])) * by) as u8)
    };
    if let Some(hash) = one_in(x, y) {
        let (color, by) = match hash % 100 {
            0..5 => (STAR_WHITE, 1.0),
            5..16 => (STAR_WARM, 0.85),
            16..40 => (STAR_WHITE, 0.7),
            40..70 => (STAR_PALE, 0.75),
            _ => (STAR_PALE, 0.42),
        };
        return Some(scaled(color, by * shine(hash)));
    }
    [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .find_map(|(dx, dy)| one_in(x + dx, y + dy).filter(|&hash| bright(hash)))
        .map(|hash| scaled(STAR_PALE, 0.5 * shine(hash)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stars(frame: u32, low: bool) -> Vec<(i32, i32)> {
        let (w, h) = (SIZE.x as i32 / 2, SIZE.y as i32 / 2);
        (-h..HORIZON - 30)
            .flat_map(|y| (-w..w).map(move |x| (x, y)))
            .filter(|&(x, y)| star(x, y, frame, low).is_some())
            .collect()
    }

    #[test]
    fn the_sky_is_full_of_stars_and_low_graphics_has_fewer() {
        let (high, low) = (stars(0, false).len(), stars(0, true).len());
        assert!((600..4_000).contains(&high), "{high}");
        assert!(low * 3 < high * 2 && low > 200, "{low} of {high}");
        assert_eq!(stars(0, false), stars(1, false), "they twinkle where they stand");
        let changed = (-150..0)
            .flat_map(|y| (-320..320).map(move |x| (x, y)))
            .filter(|&(x, y)| pixel(x, y, 0, false) != pixel(x, y, 1, false))
            .count();
        assert!(changed > 50 && changed < high / 2, "{changed} of {high} twinkle");
    }

    /// Wherever the camera is, the sky fills the widest view.
    #[test]
    fn the_sky_covers_every_view() {
        let spare = SIZE.as_vec2() * 0.5 - LAG_MOST;
        assert!(spare.x >= 250.0 && spare.y >= 110.0, "{spare}");
        const { assert!(DEPTH < CAMERA_FAR) };
    }
}
