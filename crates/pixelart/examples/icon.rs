//! Draws the web version's icons, or the iOS app's, from the Android app's, so there is one
//! picture of it: Kivo with embers round him, over the steppe at night.
//! Trunk runs it after a build (`Trunk.toml`), as the repository keeps no
//! image files.
//!
//! `cargo run -p emberbound_pixelart --example icon -- dist`, and with `ios`
//! after the folder for the app's (`scripts/ios-app.sh`).

#[path = "support/png.rs"]
mod png;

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
type Icon = (&'static str, usize, usize, i32);
const WEB: [Icon; 4] = [
    // Android and desktop browsers ask for these two to install the game.
    ("icon-192.png", 192, 9, 15),
    ("icon-512.png", 512, 25, 15),
    // An iPhone's home screen.
    ("apple-touch-icon.png", 180, 9, 15),
    ("favicon.png", 64, 4, 18),
];
/// The iOS app's, named as `mobile/ios/Info.plist` and iOS look for them: an
/// iPhone's at two densities, an iPad's and a large iPad's.
const IOS: [Icon; 4] = [
    ("AppIcon60x60@2x.png", 120, 6, 15),
    ("AppIcon60x60@3x.png", 180, 9, 15),
    ("AppIcon76x76@2x~ipad.png", 152, 8, 15),
    ("AppIcon83.5x83.5@2x~ipad.png", 167, 8, 15),
];

use png::Rgb;

fn main() {
    let folder = std::env::args().nth(1).expect("the folder to write into, dist");
    let icons = if std::env::args().nth(2).as_deref() == Some("ios") { IOS } else { WEB };
    let mut grid = [[None; GRID]; GRID];
    for layer in LAYERS {
        draw(layer, &mut grid);
    }
    let grid = grid.map(|row| row.map(|color| color.expect("the background covers the icon")));
    for (name, side, scale, middle_row) in icons {
        // Centred, with the outermost pixels carried on to the edge.
        let cell = |at: usize, middle: i32| {
            let from_middle = (at as i32 - side as i32 / 2).div_euclid(scale as i32);
            (from_middle + middle).clamp(0, GRID as i32 - 1) as usize
        };
        let png = png::png((side, side), |x, y| grid[cell(y, middle_row)][cell(x, GRID as i32 / 2)]);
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
