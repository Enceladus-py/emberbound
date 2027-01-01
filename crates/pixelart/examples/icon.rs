//! Draws the web version's icons, or the iOS app's, from the Android app's, so there is one
//! picture of it: Tamrin and Kivo on a cliff at sunset, a great dragon in the
//! clouds.
//! Trunk runs it after a build (`Trunk.toml`), as the repository keeps no
//! image files.
//!
//! `cargo run -p emberbound_pixelart --example icon -- dist`, and with `ios`
//! after the folder for the app's (`scripts/ios-app.sh`).

#[path = "support/png.rs"]
mod png;

use std::path::Path;

/// Where the Android app draws it, back first, on a grid whose units are half
/// a pixel of the picture.
const LAYERS: [&str; 2] = [
    include_str!("../../../mobile/android/app/src/main/res/drawable/ic_launcher_background.xml"),
    include_str!("../../../mobile/android/app/src/main/res/drawable/ic_launcher_foreground.xml"),
];
const GRID: usize = 192;

/// File, pixels a side, how much of the drawing a side of it shows, and the
/// drawing's point in its middle. The middle 128 of the grid are what a
/// phone's launcher shows; the browser's tab, being tiny, gets Tamrin's
/// helm alone.
type Icon = (&'static str, usize, usize, (usize, usize));
const MIDDLE: (usize, usize) = (96, 96);
const WEB: [Icon; 4] = [
    // Android and desktop browsers ask for these two to install the game.
    ("icon-192.png", 192, 128, MIDDLE),
    ("icon-512.png", 512, 128, MIDDLE),
    // An iPhone's home screen.
    ("apple-touch-icon.png", 180, 128, MIDDLE),
    ("favicon.png", 64, 40, (74, 78)),
];
/// The iOS app's, named as `mobile/ios/Info.plist` and iOS look for them: an
/// iPhone's at two densities, an iPad's and a large iPad's.
const IOS: [Icon; 4] = [
    ("AppIcon60x60@2x.png", 120, 128, MIDDLE),
    ("AppIcon60x60@3x.png", 180, 128, MIDDLE),
    ("AppIcon76x76@2x~ipad.png", 152, 128, MIDDLE),
    ("AppIcon83.5x83.5@2x~ipad.png", 167, 128, MIDDLE),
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
    for (name, side, span, middle) in icons {
        let (left, top) = (middle.0 - span / 2, middle.1 - span / 2);
        let png = png::png((side, side), |x, y| {
            let (across, down) = (shares(x, side, span), shares(y, side, span));
            let mut sum = [0; 3];
            for &(row, tall) in &down {
                for &(column, wide) in &across {
                    for (sum, part) in sum.iter_mut().zip(grid[top + row][left + column]) {
                        *sum += usize::from(part) * tall * wide;
                    }
                }
            }
            sum.map(|sum| ((sum + span * span / 2) / (span * span)) as u8)
        });
        std::fs::write(Path::new(&folder).join(name), png).expect("a file to write");
    }
    println!("drew the icons");
}

/// Which of `span` units of the drawing lie under pixel `at` of `side`, and
/// how much of it each covers, in parts that add up to `span`: one alone where
/// the sizes divide, else a little of each, so nothing is drawn wider than its like.
fn shares(at: usize, side: usize, span: usize) -> Vec<(usize, usize)> {
    let (from, to) = (at * span, (at + 1) * span);
    (from / side..to.div_ceil(side)).map(|i| (i, to.min((i + 1) * side) - from.max(i * side))).collect()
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
/// and `z` are all it may use.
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
