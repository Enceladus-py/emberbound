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
//!   triangles. Runs of equal pixels share one front quad.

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

    #[cfg(test)]
    pub(crate) fn quads(&self) -> usize {
        self.indices.len() / 6
    }

    pub(crate) fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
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
/// many steps it is from the nearest transparent pixel or the border.
pub(crate) fn thickness(pixels: &[u8], w: u32, h: u32, puff: Puff) -> Vec<f32> {
    let (w, h) = (w as i32, h as i32);
    let opaque =
        |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && pixels[((y * w + x) * 4 + 3) as usize] > 127;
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
/// standing on `y = 0`.
pub(crate) fn model(pixels: &[u8], w: u32, h: u32, flip: bool, puff: Puff) -> Builder {
    let deep = thickness(pixels, w, h, puff);
    let (wi, hi) = (w as i32, h as i32);
    // Pixel (x, y) of the image, mirrored if asked.
    let at = |x: i32, y: i32| -> Option<(f32, [f32; 4])> {
        if x < 0 || y < 0 || x >= wi || y >= hi {
            return None;
        }
        let sx = if flip { wi - 1 - x } else { x };
        let i = (y * wi + sx) as usize;
        let t = deep[i];
        (t > 0.0).then(|| (t, linear(&pixels[i * 4..i * 4 + 4])))
    };
    let half_w = w as f32 * 0.5;
    // Model space corner of pixel column x, row y (rows count down from the top).
    let px = |x: i32| x as f32 - half_w;
    let py = |y: i32| (hi - y) as f32;
    let mut out = Builder::default();
    for y in 0..hi {
        // Front faces: one quad for each run of equal pixels in the row.
        let mut x = 0;
        while x < wi {
            let Some((t, color)) = at(x, y) else {
                x += 1;
                continue;
            };
            let mut end = x + 1;
            while at(end, y) == Some((t, color)) {
                end += 1;
            }
            let (l, r, top, bottom, z) = (px(x), px(end), py(y), py(y + 1), t * 0.5);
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
            x = end;
        }
        // Sides and tops (never undersides): wherever a neighbour is
        // thinner, the step between them shows.
        for x in 0..wi {
            let Some((t, color)) = at(x, y) else { continue };
            let (l, r, top, bottom) = (px(x), px(x + 1), py(y), py(y + 1));
            let sides = [(at(x - 1, y), Vec3::NEG_X), (at(x + 1, y), Vec3::X), (at(x, y - 1), Vec3::Y)];
            for (neighbour, normal) in sides {
                let next = neighbour.map_or(0.0, |(n, _)| n);
                if next >= t {
                    continue;
                }
                // The band from the neighbour's face out to this pixel's,
                // in front and behind (one band through when it is empty).
                let bands: &[(f32, f32)] = if next == 0.0 {
                    &[(-t * 0.5, t * 0.5)]
                } else {
                    &[(next * 0.5, t * 0.5), (-t * 0.5, -next * 0.5)]
                };
                for &(z0, z1) in bands {
                    let corners = match normal {
                        n if n == Vec3::NEG_X => [
                            Vec3::new(l, bottom, z0),
                            Vec3::new(l, bottom, z1),
                            Vec3::new(l, top, z1),
                            Vec3::new(l, top, z0),
                        ],
                        n if n == Vec3::X => [
                            Vec3::new(r, bottom, z1),
                            Vec3::new(r, bottom, z0),
                            Vec3::new(r, top, z0),
                            Vec3::new(r, top, z1),
                        ],
                        _ => [
                            Vec3::new(l, top, z1),
                            Vec3::new(r, top, z1),
                            Vec3::new(r, top, z0),
                            Vec3::new(l, top, z0),
                        ],
                    };
                    out.quad(corners, normal, color);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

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
        // One front, two ends and a top for each pixel.
        assert_eq!(bar.quads(), 1 + 2 + 4);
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
