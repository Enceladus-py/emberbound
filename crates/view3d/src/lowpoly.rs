//! A tiny low-poly mesh builder: flat-shaded triangles with a colour each, and
//! the "inverted hull" that draws a one-texel outline around them.
//!
//! Everything is built in code (the game has no asset files): boxes, prisms,
//! cones and icosahedrons, each face lit as one flat colour. Shapes are built
//! one tile to a unit and scaled up where they are placed.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Mesh, PrimitiveTopology};
use bevy::prelude::*;
use std::collections::HashMap;

/// An sRGB colour from the game's palette (`crates/pixelart/src/palette.rs`).
pub const fn hex(rgb: u32) -> [u8; 3] {
    [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8]
}

/// The colour written into a vertex: linear RGBA, as the shader expects.
fn linear(rgb: [u8; 3]) -> [f32; 4] {
    Color::srgb_u8(rgb[0], rgb[1], rgb[2]).to_linear().to_f32_array()
}

/// Flat-shaded triangles, each with its own colour.
#[derive(Default, Clone)]
pub struct LowPoly {
    positions: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
}

impl LowPoly {
    /// Adds a triangle whose front faces `outward`, whatever order its corners come in.
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, outward: Vec3, color: [u8; 3]) {
        let normal = (b - a).cross(c - a);
        let (b, c) = if normal.dot(outward) < 0.0 { (c, b) } else { (b, c) };
        let color = linear(color);
        self.positions.extend([a, b, c]);
        self.colors.extend([color; 3]);
    }

    /// Adds a quad (corners in order around its edge) facing `outward`.
    pub fn quad(&mut self, corners: [Vec3; 4], outward: Vec3, color: [u8; 3]) {
        self.tri(corners[0], corners[1], corners[2], outward, color);
        self.tri(corners[0], corners[2], corners[3], outward, color);
    }

    /// An axis-aligned box.
    pub fn cuboid(&mut self, center: Vec3, half: Vec3, color: [u8; 3]) {
        let corner = |sx: f32, sy: f32, sz: f32| center + half * Vec3::new(sx, sy, sz);
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            for sign in [-1.0, 1.0] {
                let n = axis * sign;
                // Two axes across the face.
                let (u, v) = if axis == Vec3::X {
                    (Vec3::Y, Vec3::Z)
                } else if axis == Vec3::Y {
                    (Vec3::X, Vec3::Z)
                } else {
                    (Vec3::X, Vec3::Y)
                };
                let at = |a: f32, b: f32| {
                    let p = n + u * a + v * b;
                    corner(p.x, p.y, p.z)
                };
                self.quad([at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)], n, color);
            }
        }
    }

    /// A prism with `sides` sides standing on `base` (a low-poly cylinder).
    pub fn prism(&mut self, base: Vec3, radius: f32, height: f32, sides: u32, turn: f32, color: [u8; 3]) {
        let ring = |y: f32| -> Vec<Vec3> {
            (0..sides)
                .map(|i| {
                    let a = turn + i as f32 / sides as f32 * std::f32::consts::TAU;
                    base + Vec3::new(a.cos() * radius, y, a.sin() * radius)
                })
                .collect()
        };
        let (low, high) = (ring(0.0), ring(height));
        for i in 0..sides as usize {
            let j = (i + 1) % sides as usize;
            let out = (low[i] + low[j]) * 0.5 - base;
            self.quad([low[i], low[j], high[j], high[i]], out, color);
            self.tri(base + Vec3::Y * height, high[i], high[j], Vec3::Y, color);
            self.tri(base, low[i], low[j], -Vec3::Y, color);
        }
    }

    /// A cone with `sides` sides standing on `base`.
    pub fn cone(&mut self, base: Vec3, radius: f32, height: f32, sides: u32, turn: f32, color: [u8; 3]) {
        let tip = base + Vec3::Y * height;
        let ring: Vec<Vec3> = (0..sides)
            .map(|i| {
                let a = turn + i as f32 / sides as f32 * std::f32::consts::TAU;
                base + Vec3::new(a.cos() * radius, 0.0, a.sin() * radius)
            })
            .collect();
        for i in 0..sides as usize {
            let j = (i + 1) % sides as usize;
            let out = (ring[i] + ring[j]) * 0.5 - base + Vec3::Y * radius * radius / height;
            self.tri(ring[i], ring[j], tip, out, color);
            self.tri(base, ring[i], ring[j], -Vec3::Y, color);
        }
    }

    /// An icosahedron (20 faces), stretched by `scale` and turned by `rotation`.
    pub fn ico(&mut self, center: Vec3, scale: Vec3, rotation: Quat, color: [u8; 3]) {
        let t = (1.0 + 5.0_f32.sqrt()) / 2.0;
        let raw = [
            (-1.0, t, 0.0),
            (1.0, t, 0.0),
            (-1.0, -t, 0.0),
            (1.0, -t, 0.0),
            (0.0, -1.0, t),
            (0.0, 1.0, t),
            (0.0, -1.0, -t),
            (0.0, 1.0, -t),
            (t, 0.0, -1.0),
            (t, 0.0, 1.0),
            (-t, 0.0, -1.0),
            (-t, 0.0, 1.0),
        ];
        let v: Vec<Vec3> = raw
            .iter()
            .map(|&(x, y, z)| center + rotation * (Vec3::new(x, y, z).normalize() * scale))
            .collect();
        const FACES: [[usize; 3]; 20] = [
            [0, 11, 5],
            [0, 5, 1],
            [0, 1, 7],
            [0, 7, 10],
            [0, 10, 11],
            [1, 5, 9],
            [5, 11, 4],
            [11, 10, 2],
            [10, 7, 6],
            [7, 1, 8],
            [3, 9, 4],
            [3, 4, 2],
            [3, 2, 6],
            [3, 6, 8],
            [3, 8, 9],
            [4, 9, 5],
            [2, 4, 11],
            [6, 2, 10],
            [8, 6, 7],
            [9, 8, 1],
        ];
        for [a, b, c] in FACES {
            let out = (v[a] + v[b] + v[c]) / 3.0 - center;
            self.tri(v[a], v[b], v[c], out, color);
        }
    }

    /// The flat-shaded mesh: one normal per face, colours in `ATTRIBUTE_COLOR`.
    pub fn mesh(&self) -> Mesh {
        let normals: Vec<[f32; 3]> = self
            .positions
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|t| {
                let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero().to_array();
                [n; 3]
            })
            .collect();
        let positions: Vec<[f32; 3]> = self.positions.iter().map(|p| p.to_array()).collect();
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors.clone())
    }

    /// The outline shell: the same triangles pushed out by `thickness` along the
    /// normal averaged over every face that meets at a corner. Drawn with only its
    /// back faces, it shows as a dark rim around the silhouette.
    pub fn hull(&self, thickness: f32) -> Mesh {
        let key = |p: Vec3| ((p * 1000.0).round().as_ivec3()).to_array();
        let mut sum: HashMap<[i32; 3], Vec3> = HashMap::new();
        for t in self.positions.as_chunks::<3>().0 {
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
            for p in t {
                *sum.entry(key(*p)).or_default() += n;
            }
        }
        let positions: Vec<[f32; 3]> = self
            .positions
            .iter()
            .map(|p| (*p + sum[&key(*p)].normalize_or_zero() * thickness).to_array())
            .collect();
        let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    }
}
