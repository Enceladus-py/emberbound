//! Pixel art turned into voxel models.
//!
//! Every sprite frame of the game becomes a small model: each opaque pixel
//! a column of voxels, thicker towards the middle of the shape and thinner
//! at its edges ("puffed"), so a hero, a goblin or a tree keeps its pixel
//! art face on but gets a body that catches the sun, casts a real shadow
//! and shows stepped sides and tops as it moves. Every frame of every
//! animation is turned, so the 3D view animates exactly like the flat one.
//!
//! Models are built in their own space: `x` to the right, `y` up from the
//! sprite's bottom edge, `z` towards the viewer, one unit a pixel. The
//! pixel art's face looks along `+z`.
//!
//! Two choices keep them clean and cheap:
//!
//! - The world's sprites (trees, rocks, shots, effects) have their dark
//!   outline peeled off first ([`peel_outline`]): in 3D the light and the
//!   shadow draw their edges. Dark pixels inside the shape (eyes, seams)
//!   stay. Bodies (heroes, creatures, bosses, pickups) keep the rim, so
//!   they stand out from the world around them (#338).
//! - Only faces the camera or the sun can ever see are built: the front,
//!   the tops and the sides. The camera never turns and always looks down,
//!   and the sun stays in front, so backs and undersides would only cost
//!   triangles. Equal pixels side by side share a quad, on every side: the
//!   camp's forest alone is hundreds of trees, drawn again for the shadows,
//!   and a phone's GPU pays for every corner.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// How a model is puffed out of its pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Puff {
    /// Thickness of a pixel on the edge of the shape, in pixels.
    pub edge: f32,
    /// Extra thickness for each pixel further in from the edge.
    pub per_step: f32,
    /// The most a pixel is thick.
    pub most: f32,
}

impl Puff {
    /// For a sprite `w` by `h` pixels: small ones stay chunky, big ones
    /// (an elder dragon, a boss) get proportionally deeper bodies.
    pub(crate) fn for_size(w: u32, h: u32) -> Self {
        let small = w.min(h) as f32;
        Self { edge: 2.0, per_step: 1.0, most: (small * 0.35).clamp(4.0, 14.0) }
    }

    /// A flat cut-out, one pixel thick (grass, effects lying on the ground).
    pub(crate) const FLAT: Self = Self { edge: 1.0, per_step: 0.0, most: 1.0 };
}

/// Triangles with a normal and a colour at every corner, gathered quad by
/// quad.
#[derive(Debug, Default, Clone)]
pub(crate) struct Builder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Builder {
    /// A quad from four corners in counter-clockwise order seen from where
    /// `normal` points.
    pub(crate) fn quad(&mut self, corners: [Vec3; 4], normal: Vec3, color: [f32; 4]) {
        let first = self.positions.len() as u32;
        for corner in corners {
            self.positions.push(corner.to_array());
            self.normals.push(normal.to_array());
            self.colors.push(color);
        }
        self.indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }

    /// Adds everything `other` holds, moved by `transform`.
    pub(crate) fn add(&mut self, other: &Builder, transform: Transform) {
        let first = self.positions.len() as u32;
        let matrix = transform.to_matrix();
        let turn = transform.rotation;
        self.positions
            .extend(other.positions.iter().map(|p| matrix.transform_point3(Vec3::from(*p)).to_array()));
        self.normals
            .extend(other.normals.iter().map(|n| (turn * Vec3::from(*n)).normalize_or_zero().to_array()));
        self.colors.extend(other.colors.iter().copied());
        self.indices.extend(other.indices.iter().map(|i| i + first));
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// Without the faces turned to the right: on a model that never turns or
    /// leans, the camera sees them edge on and the sun, always to the left
    /// (see [`crate::light::Mood`]), never lights them, so they are never
    /// drawn, not even in a shadow.
    pub(crate) fn never_turned(mut self) -> Self {
        let normals = std::mem::take(&mut self.normals);
        let kept: Vec<u32> = std::mem::take(&mut self.indices)
            .into_iter()
            .filter(|&corner| normals[corner as usize] != [1.0, 0.0, 0.0])
            .collect();
        // Corners no face uses any more go too.
        let mut moved: Vec<Option<u32>> = vec![None; normals.len()];
        let mut out = Builder::default();
        for corner in kept {
            let old = corner as usize;
            let new = *moved[old].get_or_insert_with(|| {
                out.positions.push(self.positions[old]);
                out.normals.push(normals[old]);
                out.colors.push(self.colors[old]);
                out.positions.len() as u32 - 1
            });
            out.indices.push(new);
        }
        out
    }

    #[cfg(test)]
    pub(crate) fn quads(&self) -> usize {
        self.indices.len() / 6
    }

    /// The mesh, for the GPU alone: a boss's frames are tens of megabytes, and
    /// nothing reads them back once they are uploaded.
    pub(crate) fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// An sRGB pixel as a linear colour for a vertex.
pub(crate) fn linear(pixel: &[u8]) -> [f32; 4] {
    let srgb = Color::srgba_u8(pixel[0], pixel[1], pixel[2], 255);
    srgb.to_linear().to_f32_array()
}

/// A pixel more solid than this is part of the shape; what is fainter is
/// left out (a stray blur at a blade's edge).
const SOLID: u8 = 127;

/// Whether a frame is faint all through: hardly a pixel of it is solid. A
/// wisp or an imp fading out is, the glow round a dragon, the last of a slam's
/// ring. Such a frame is drawn as see-through as its art, where any
/// other is solid.
pub(crate) fn is_faint(pixels: &[u8]) -> bool {
    let alphas = || pixels.as_chunks::<4>().0.iter().map(|pixel| pixel[3]);
    let seen = alphas().filter(|&alpha| alpha > 0).count();
    let solid = alphas().filter(|&alpha| alpha > SOLID).count();
    solid * 10 < seen
}

/// The flat art's outline colour (`pixelart`'s `OUTLINE`, a deep plum).
const OUTLINE: [u8; 3] = [0x2b, 0x1b, 0x33];

/// A copy of an RGBA8 image with its outline peeled off: every outline
/// coloured pixel that touches the outside (a transparent pixel or the
/// border) becomes transparent.
pub(crate) fn peel_outline(pixels: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (w, h) = (w as i32, h as i32);
    let opaque =
        |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && pixels[((y * w + x) * 4 + 3) as usize] > 127;
    let mut out = pixels.to_vec();
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            let rim = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dx, dy)| !opaque(x + dx, y + dy));
            if opaque(x, y) && rim && pixels[i..i + 3] == OUTLINE {
                out[i + 3] = 0;
            }
        }
    }
    out
}

/// How thick each pixel of an RGBA8 image `w` by `h` (top row first) is,
/// row-major from the top: 0 where it is transparent, else puffed by how
/// many steps it is from the nearest transparent pixel or the border. In a
/// frame faint all through ([`is_faint`]) every pixel that shows counts.
pub(crate) fn thickness(pixels: &[u8], w: u32, h: u32, puff: Puff) -> Vec<f32> {
    let (w, h) = (w as i32, h as i32);
    let least = if is_faint(pixels) { 0 } else { SOLID };
    let opaque =
        |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && pixels[((y * w + x) * 4 + 3) as usize] > least;
    // Steps from the outside, by a two-pass chamfer (4-neighbour) distance.
    let far = (w + h) as u32;
    let mut steps = vec![0u32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if !opaque(x, y) {
                continue;
            }
            let left = if x > 0 { steps[i - 1] } else { 0 };
            let up = if y > 0 { steps[i - w as usize] } else { 0 };
            steps[i] = (left.min(up) + 1).min(far);
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = (y * w + x) as usize;
            if steps[i] == 0 {
                continue;
            }
            let right = if x + 1 < w { steps[i + 1] } else { 0 };
            let down = if y + 1 < h { steps[i + w as usize] } else { 0 };
            steps[i] = steps[i].min(right.min(down) + 1);
        }
    }
    steps
        .iter()
        .map(
            |&s| {
                if s == 0 { 0.0 } else { (puff.edge + (s - 1) as f32 * puff.per_step).min(puff.most).round() }
            },
        )
        .collect()
}

/// The voxel model of one frame: `pixels` RGBA8, `w` by `h`, top row first;
/// mirrored left to right when `flip`. Centred on `x = 0` and on `z = 0`,
/// standing on `y = 0`. Its colours are solid, but for a frame faint all
/// through ([`is_faint`]), whose corners carry its pixels' own alpha.
pub(crate) fn model(pixels: &[u8], w: u32, h: u32, flip: bool, puff: Puff) -> Builder {
    let deep = thickness(pixels, w, h, puff);
    let faint = is_faint(pixels);
    let (wi, hi) = (w as i32, h as i32);
    // Pixel (x, y) of the image, mirrored if asked.
    let at = |x: i32, y: i32| -> Option<(f32, [f32; 4])> {
        if x < 0 || y < 0 || x >= wi || y >= hi {
            return None;
        }
        let sx = if flip { wi - 1 - x } else { x };
        let i = (y * wi + sx) as usize;
        let t = deep[i];
        (t > 0.0).then(|| {
            let mut color = linear(&pixels[i * 4..i * 4 + 4]);
            if faint {
                color[3] = pixels[i * 4 + 3] as f32 / 255.0;
            }
            (t, color)
        })
    };
    let half_w = w as f32 * 0.5;
    // Model space corner of pixel column x, row y (rows count down from the top).
    let px = |x: i32| x as f32 - half_w;
    let py = |y: i32| (hi - y) as f32;
    let mut out = Builder::default();
    // Front faces: one quad for each rectangle of equal pixels, as wide and
    // then as tall as it goes.
    let mut drawn = vec![false; (w * h) as usize];
    for y in 0..hi {
        for x in 0..wi {
            let Some((t, color)) = at(x, y) else { continue };
            let free = |drawn: &[bool], x: i32, y: i32| {
                at(x, y) == Some((t, color)) && !drawn[(y * wi + x) as usize]
            };
            if !free(&drawn, x, y) {
                continue;
            }
            let right = (x..wi).find(|&x| !free(&drawn, x, y)).unwrap_or(wi);
            let below = (y..hi).find(|&y| !(x..right).all(|x| free(&drawn, x, y))).unwrap_or(hi);
            for row in y..below {
                drawn[(row * wi + x) as usize..(row * wi + right) as usize].fill(true);
            }
            let (l, r, top, bottom, z) = (px(x), px(right), py(y), py(below), t * 0.5);
            out.quad(
                [
                    Vec3::new(l, bottom, z),
                    Vec3::new(r, bottom, z),
                    Vec3::new(r, top, z),
                    Vec3::new(l, top, z),
                ],
                Vec3::Z,
                color,
            );
        }
    }
    // Sides and tops (never undersides): wherever a neighbour is thinner,
    // the step between them shows. Equal steps in a line share a quad.
    type Step = (f32, f32, [f32; 4]);
    let step = |x: i32, y: i32, dx: i32, dy: i32| -> Option<Step> {
        let (t, color) = at(x, y)?;
        let next = at(x + dx, y + dy).map_or(0.0, |(next, _)| next);
        (next < t).then_some((next, t, color))
    };
    // The bands from the neighbour's face out to the pixel's, in front and
    // behind (one band through when there is no neighbour).
    let bands = |next: f32, t: f32| {
        let behind = (next > 0.0).then_some((-t * 0.5, -next * 0.5));
        let front = if next == 0.0 { (-t * 0.5, t * 0.5) } else { (next * 0.5, t * 0.5) };
        std::iter::once(front).chain(behind)
    };
    for y in 0..hi {
        for (from, to, (next, t, color)) in runs(wi, |x| step(x, y, 0, -1)) {
            let (l, r, top) = (px(from), px(to), py(y));
            for (z0, z1) in bands(next, t) {
                let corners = [
                    Vec3::new(l, top, z1),
                    Vec3::new(r, top, z1),
                    Vec3::new(r, top, z0),
                    Vec3::new(l, top, z0),
                ];
                out.quad(corners, Vec3::Y, color);
            }
        }
    }
    for x in 0..wi {
        for side in [-1, 1] {
            for (from, to, (next, t, color)) in runs(hi, |y| step(x, y, side, 0)) {
                let (top, bottom) = (py(from), py(to));
                for (z0, z1) in bands(next, t) {
                    // Wound to face its own way: the left side runs back to
                    // front, the right side front to back.
                    let (edge, near, far) = if side < 0 { (px(x), z0, z1) } else { (px(x + 1), z1, z0) };
                    let corners = [
                        Vec3::new(edge, bottom, near),
                        Vec3::new(edge, bottom, far),
                        Vec3::new(edge, top, far),
                        Vec3::new(edge, top, near),
                    ];
                    out.quad(corners, Vec3::X * side as f32, color);
                }
            }
        }
    }
    out
}

/// The runs of equal values in `0..end`, each from, up to and what;
/// places without a value are in none.
fn runs<T: PartialEq + Copy>(end: i32, value: impl Fn(i32) -> Option<T>) -> Vec<(i32, i32, T)> {
    let mut runs: Vec<(i32, i32, T)> = Vec::new();
    for at in 0..end {
        let Some(here) = value(at) else { continue };
        match runs.last_mut() {
            Some((_, to, last)) if *to == at && *last == here => *to = at + 1,
            _ => runs.push((at, at + 1, here)),
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame drawn faint all through keeps every pixel, as see-through as
    /// it is drawn; a faint pixel in a solid frame is left out.
    #[test]
    fn a_faint_frame_is_built_as_see_through_as_its_art() {
        let faint = [[200, 80, 40, 70], [200, 80, 40, 110]].concat();
        assert!(is_faint(&faint));
        let built = model(&faint, 2, 1, false, Puff::FLAT);
        let alphas: Vec<u8> = built.colors.iter().map(|color| (color[3] * 255.0).round() as u8).collect();
        assert!(alphas.contains(&70) && alphas.contains(&110), "{alphas:?}");

        let blurred = [[200, 80, 40, 255], [200, 80, 40, 110]].concat();
        assert!(!is_faint(&blurred));
        assert_eq!(thickness(&blurred, 2, 1, Puff::FLAT), [1.0, 0.0]);
        assert!(model(&blurred, 2, 1, false, Puff::FLAT).colors.iter().all(|color| color[3] == 1.0));
        assert!(!is_faint(&[0; 8]), "nothing to see is not faint");
    }

    /// A `w` by `h` image with the pixels marked `#` opaque red.
    fn image(rows: &[&str]) -> (Vec<u8>, u32, u32) {
        let (w, h) = (rows[0].len() as u32, rows.len() as u32);
        let mut pixels = Vec::new();
        for row in rows {
            for c in row.chars() {
                pixels.extend(if c == '#' { [200, 40, 40, 255] } else { [0, 0, 0, 0] });
            }
        }
        (pixels, w, h)
    }

    #[test]
    fn edges_are_thin_and_the_middle_puffs_up() {
        let (pixels, w, h) = image(&["#####", "#####", "#####", "#####", "#####"]);
        let t = thickness(&pixels, w, h, Puff { edge: 2.0, per_step: 1.0, most: 10.0 });
        assert_eq!(t[0], 2.0);
        assert_eq!(t[2 * 5 + 2], 4.0);
        let capped = thickness(&pixels, w, h, Puff { edge: 2.0, per_step: 1.0, most: 3.0 });
        assert_eq!(capped[2 * 5 + 2], 3.0);
    }

    #[test]
    fn transparent_pixels_make_nothing() {
        let (pixels, w, h) = image(&["...", "...", "..."]);
        assert!(model(&pixels, w, h, false, Puff::FLAT).is_empty());
    }

    /// One pixel: a front, a top and two sides (no back, no underside).
    #[test]
    fn a_lone_pixel_shows_four_faces() {
        let (pixels, w, h) = image(&["#"]);
        let cube = model(&pixels, w, h, false, Puff::FLAT);
        assert_eq!(cube.quads(), 4);
        let (min, max) = cube
            .positions
            .iter()
            .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(Vec3::from(*p)), hi.max(Vec3::from(*p))));
        assert_eq!(min, Vec3::new(-0.5, 0.0, -0.5));
        assert_eq!(max, Vec3::new(0.5, 1.0, 0.5));
    }

    /// A row of equal pixels shares one front quad.
    #[test]
    fn runs_of_equal_pixels_merge() {
        let (pixels, w, h) = image(&["####"]);
        let bar = model(&pixels, w, h, false, Puff::FLAT);
        // One front, two ends and a top.
        assert_eq!(bar.quads(), 1 + 2 + 1);
        // And a block of them, whose tops and sides are one each.
        let (pixels, w, h) = image(&["###", "###"]);
        assert_eq!(model(&pixels, w, h, false, Puff::FLAT).quads(), 1 + 2 + 1);
        // A model that never turns keeps no right side, nor its corners.
        let still = model(&pixels, w, h, false, Puff::FLAT).never_turned();
        assert_eq!((still.quads(), still.positions.len()), (3, 12));
    }

    /// Sharing quads changes nothing seen: each way, the faces cover as much
    /// as one for each pixel would.
    #[test]
    fn shared_faces_cover_what_each_pixel_showed() {
        let (mut pixels, w, h) =
            image(&[".####...", "######..", "########", ".######.", "..####..", "..#..#.."]);
        // Some pixels of another colour, so not everything is shared.
        for i in [9, 10, 18, 20, 21, 28] {
            pixels[i * 4 + 1] = 200;
        }
        let puff = Puff { edge: 2.0, per_step: 1.0, most: 4.0 };
        let deep = thickness(&pixels, w, h, puff);
        let at = |x: i32, y: i32| {
            let inside = x >= 0 && y >= 0 && x < w as i32 && y < h as i32;
            if inside { deep[(y * w as i32 + x) as usize] } else { 0.0 }
        };
        let expected = |dx: i32, dy: i32| -> f32 {
            (0..h as i32)
                .flat_map(|y| (0..w as i32).map(move |x| (x, y)))
                .map(|(x, y)| (at(x, y) - at(x + dx, y + dy)).max(0.0))
                .sum()
        };
        let built = model(&pixels, w, h, false, puff);
        let area = |normal: Vec3| -> f32 {
            built
                .indices
                .chunks(3)
                .filter(|tri| Vec3::from(built.normals[tri[0] as usize]) == normal)
                .map(|tri| {
                    let [a, b, c] = [tri[0], tri[1], tri[2]].map(|k| Vec3::from(built.positions[k as usize]));
                    (b - a).cross(c - a).length() * 0.5
                })
                .sum()
        };
        let solid = deep.iter().filter(|&&t| t > 0.0).count() as f32;
        for (normal, wanted) in [
            (Vec3::Z, solid),
            (Vec3::Y, expected(0, -1)),
            (Vec3::X, expected(1, 0)),
            (Vec3::NEG_X, expected(-1, 0)),
        ] {
            assert!((area(normal) - wanted).abs() < 1e-3, "{normal}: {} for {wanted}", area(normal));
        }
    }

    #[test]
    fn the_outline_is_peeled_but_dark_details_inside_stay() {
        let o = OUTLINE;
        let red = [200, 40, 40];
        // A 3 by 3 block of outline colour with red in the middle, and an
        // outline pixel in the middle of a 5 by 5 red block.
        let mut ring = Vec::new();
        for i in 0..9 {
            let c = if i == 4 { red } else { o };
            ring.extend([c[0], c[1], c[2], 255]);
        }
        let peeled = peel_outline(&ring, 3, 3);
        assert_eq!(peeled[3], 0, "the rim goes");
        assert_eq!(peeled[4 * 4 + 3], 255, "the middle stays");
        let mut block = Vec::new();
        for i in 0..25 {
            let c = if i == 12 { o } else { red };
            block.extend([c[0], c[1], c[2], 255]);
        }
        assert_eq!(peel_outline(&block, 5, 5), block, "an eye inside the shape stays");
    }

    #[test]
    fn a_flipped_model_is_mirrored() {
        let (pixels, w, h) = image(&["#.."]);
        let left = model(&pixels, w, h, false, Puff::FLAT);
        let right = model(&pixels, w, h, true, Puff::FLAT);
        let centre = |b: &Builder| b.positions.iter().map(|p| p[0]).sum::<f32>() / b.positions.len() as f32;
        assert!(centre(&left) < 0.0);
        assert!((centre(&left) + centre(&right)).abs() < 1e-5);
    }

    /// Every face points away from the inside of its voxel.
    #[test]
    fn faces_wind_towards_their_normals() {
        let (pixels, w, h) = image(&[".#.", "###", ".#."]);
        let m = model(&pixels, w, h, false, Puff { edge: 1.0, per_step: 1.0, most: 3.0 });
        for (i, tri) in m.indices.chunks(3).enumerate() {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|k| Vec3::from(m.positions[k as usize]));
            let n = Vec3::from(m.normals[tri[0] as usize]);
            assert!((b - a).cross(c - a).dot(n) > 0.0, "triangle {i} winds away from its normal");
        }
    }
}
