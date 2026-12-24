//! Draws the web version's icons from the Android app's, so there is one
//! picture of it: Kivo with embers round him, over the steppe at night.
//! Trunk runs it after a build (`Trunk.toml`), as the repository keeps no
//! image files.
//!
//! `cargo run -p emberbound_pixelart --example icon -- dist`

use std::path::Path;

/// Where the Android app draws it, a grid of whole pixels a side, back first.
const LAYERS: [&str; 2] = [
    include_str!("../../../mobile/android/app/src/main/res/drawable/ic_launcher_background.xml"),
    include_str!("../../../mobile/android/app/src/main/res/drawable/ic_launcher_foreground.xml"),
];
const GRID: usize = 30;

/// File, pixels a side, how many of them one pixel of the drawing takes, and
/// the row of the drawing in the middle. The middle 20 of the grid are what a
/// phone's launcher shows of it; the browser's tab, being tiny, gets Kivo
/// with less of the sky.
const ICONS: [(&str, usize, usize, i32); 4] = [
    // Android and desktop browsers ask for these two to install the game.
    ("icon-192.png", 192, 9, 15),
    ("icon-512.png", 512, 25, 15),
    // An iPhone's home screen.
    ("apple-touch-icon.png", 180, 9, 15),
    ("favicon.png", 64, 4, 18),
];

type Rgb = [u8; 3];

fn main() {
    let folder = std::env::args().nth(1).expect("the folder to write into, dist");
    let mut grid = [[None; GRID]; GRID];
    for layer in LAYERS {
        draw(layer, &mut grid);
    }
    let grid = grid.map(|row| row.map(|color| color.expect("the background covers the icon")));
    for (name, side, scale, middle_row) in ICONS {
        // Centred, with the outermost pixels carried on to the edge.
        let cell = |at: usize, middle: i32| {
            let from_middle = (at as i32 - side as i32 / 2).div_euclid(scale as i32);
            (from_middle + middle).clamp(0, GRID as i32 - 1) as usize
        };
        let png = png(side, |x, y| grid[cell(y, middle_row)][cell(x, GRID as i32 / 2)]);
        std::fs::write(Path::new(&folder).join(name), png).expect("a file to write");
    }
    println!("drew the icons");
}

/// Fills the paths of a vector drawable, one over the other.
fn draw(xml: &str, grid: &mut [[Option<Rgb>; GRID]; GRID]) {
    for path in xml.split("<path").skip(1) {
        let color = u32::from_str_radix(&attribute(path, "fillColor")[1..], 16).expect("a #rrggbb colour");
        let [_, rgb @ ..] = color.to_be_bytes();
        let edges = upright_edges(attribute(path, "pathData"));
        for (y, row) in grid.iter_mut().enumerate() {
            for (x, pixel) in row.iter_mut().enumerate() {
                // Inside, when the edges to its left don't cancel out.
                let turns: i32 = edges
                    .iter()
                    .filter(|edge| edge.x <= x as i32)
                    .map(|edge| {
                        let y = y as i32;
                        i32::from(edge.from <= y && y < edge.to) - i32::from(edge.to <= y && y < edge.from)
                    })
                    .sum();
                if turns != 0 {
                    *pixel = Some(rgb);
                }
            }
        }
    }
}

fn attribute<'a>(path: &'a str, name: &str) -> &'a str {
    let (_, rest) = path.split_once(&format!("android:{name}=\"")).expect("a path's attribute");
    rest.split_once('"').expect("a closing quote").0
}

struct Edge {
    x: i32,
    from: i32,
    to: i32,
}

/// The upright edges of a path of whole-pixel steps: `M`, `H`, `V`, `h`, `v`
/// and `z` are all the icon uses.
fn upright_edges(data: &str) -> Vec<Edge> {
    let mut edges = Vec::new();
    let (mut at, mut start) = ((0, 0), (0, 0));
    let mut rest = data;
    while let Some(step) = rest.chars().next() {
        let end = rest[1..].find(|c: char| c.is_ascii_alphabetic()).map_or(rest.len(), |end| end + 1);
        let numbers: Vec<i32> = rest[1..end]
            .split([',', ' '])
            .filter(|number| !number.is_empty())
            .map(|number| number.parse().expect("a whole number"))
            .collect();
        let to = match (step, numbers[..].as_ref()) {
            ('M', &[x, y]) => (x, y),
            ('H', &[x]) => (x, at.1),
            ('V', &[y]) => (at.0, y),
            ('h', &[x]) => (at.0 + x, at.1),
            ('v', &[y]) => (at.0, at.1 + y),
            ('z', &[]) => start,
            _ => panic!("the icon has a step this cannot draw: {}", &rest[..end]),
        };
        if step == 'M' {
            start = to;
        } else if to.1 != at.1 {
            assert_eq!(to.0, at.0, "a slanted line in the icon");
            edges.push(Edge { x: at.0, from: at.1, to: to.1 });
        }
        at = to;
        rest = &rest[end..];
    }
    edges
}

/// A square PNG. Big flat pixels, so runs are all the packing it needs.
fn png(side: usize, color: impl Fn(usize, usize) -> Rgb) -> Vec<u8> {
    let mut raw = Vec::new();
    let mut above = vec![0; side * 3];
    for y in 0..side {
        // Each row as what changed from the one above (PNG's filter 2):
        // mostly nothing.
        let row: Vec<u8> = (0..side).flat_map(|x| color(x, y)).collect();
        raw.push(2);
        raw.extend(row.iter().zip(&above).map(|(now, before)| now.wrapping_sub(*before)));
        above = row;
    }
    let size = (side as u32).to_be_bytes();
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    // Eight bits a channel, RGB.
    chunk(&mut out, b"IHDR", &[&size[..], &size, &[8, 2, 0, 0, 0]].concat());
    chunk(&mut out, b"IDAT", &zlib(&raw));
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    let body = [&kind[..], data].concat();
    out.extend(&body);
    let mut crc = u32::MAX;
    for byte in body {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
        }
    }
    out.extend((!crc).to_be_bytes());
}

/// Deflate with its fixed codes and one kind of match: the pixel before, over
/// and over.
fn zlib(raw: &[u8]) -> Vec<u8> {
    let mut bits = Bits { out: vec![0x78, 0x01], held: 0, count: 0 };
    bits.low_first(0b011, 3);
    let mut at = 0;
    while at < raw.len() {
        let run = (at..raw.len().min(at + 258)).take_while(|&i| i >= 3 && raw[i] == raw[i - 3]).count();
        if run == 258 {
            bits.high_first(0b1100_0101, 8);
            bits.high_first(2, 5);
            at += 258;
        } else if run >= 3 {
            // Length 3, distance 3.
            bits.high_first(1, 7);
            bits.high_first(2, 5);
            at += 3;
        } else {
            match u32::from(raw[at]) {
                byte @ 0..144 => bits.high_first(0x30 + byte, 8),
                byte => bits.high_first(0x190 + byte - 144, 9),
            }
            at += 1;
        }
    }
    bits.high_first(0, 7);
    bits.low_first(0, 7);
    let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), &byte| {
        let a = (a + u32::from(byte)) % 65521;
        (a, (b + a) % 65521)
    });
    bits.out.extend((b << 16 | a).to_be_bytes());
    bits.out
}

struct Bits {
    out: Vec<u8>,
    held: u32,
    count: u32,
}

impl Bits {
    fn low_first(&mut self, value: u32, count: u32) {
        for bit in 0..count {
            self.held |= (value >> bit & 1) << self.count;
            self.count += 1;
            if self.count == 8 {
                self.out.push(self.held as u8);
                (self.held, self.count) = (0, 0);
            }
        }
    }

    /// Deflate's codes go in from their highest bit.
    fn high_first(&mut self, code: u32, count: u32) {
        for bit in (0..count).rev() {
            self.low_first(code >> bit & 1, 1);
        }
    }
}
