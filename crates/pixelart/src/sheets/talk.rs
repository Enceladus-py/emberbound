//! The Hearth camp's Talk button ([`crate::TalkFace`]): a round token of
//! three boards in an iron rim, words carved into it. Near someone the carving
//! turns to bright bone, the rim to gold and the fire glows round it; once
//! they talk, the words turn into the way in. Pressed, its face sinks onto the
//! thick edge it stands on.

use crate::canvas::{Canvas, Rgba, rgb};
use crate::palette::*;
use crate::{TalkFace, talk_frame};

const SIZE: i32 = 40;
/// How far the face sinks when pressed, in pixels.
const SINK: i32 = 2;

/// The boards, dark and lit: their face, the light along their top edge.
const WOOD: [Rgba; 2] = [rgb(0x8f5c37), rgb(0xb27845)];
const WOOD_LIT: [Rgba; 2] = [rgb(0xa86c3e), rgb(0xd29458)];
const GRAIN: Rgba = rgb(0x744628);
const GROOVE: Rgba = rgb(0x4d2e24);
/// The rim's shade, face and light, in iron and in gold.
const IRON: [Rgba; 3] = [rgb(0x35313f), rgb(0x5a5668), rgb(0x8d8a9c)];
const GILT: [Rgba; 3] = [rgb(0xb8742a), GOLD, CREAM];
/// The thick edge under the lit token, and the dots of the lit words.
const EDGE_LIT: Rgba = rgb(0x7a4420);
const DOTS: Rgba = rgb(0xd0602a);

/// Words, and the way in: `x` the sign, `-` its dots.
const WORDS: [&str; 14] = [
    "..xxxxxxxxxxxxxx..",
    ".xxxxxxxxxxxxxxxx.",
    "xxxxxxxxxxxxxxxxxx",
    "xxxxxxxxxxxxxxxxxx",
    "xxx--xxx--xxx--xxx",
    "xxx--xxx--xxx--xxx",
    "xxxxxxxxxxxxxxxxxx",
    "xxxxxxxxxxxxxxxxxx",
    ".xxxxxxxxxxxxxxxx.",
    "..xxxxxxxxxxxxxx..",
    "....xxxxx.........",
    "....xxxx..........",
    "....xxx...........",
    "....xx............",
];
const WAY_IN: [&str; 14] = [
    "..................",
    "........xx........",
    "........xxxx......",
    "........xxxxxx....",
    ".xxxxxxxxxxxxxxx..",
    ".xxxxxxxxxxxxxxxx.",
    ".xxxxxxxxxxxxxxxxx",
    ".xxxxxxxxxxxxxxxxx",
    ".xxxxxxxxxxxxxxxx.",
    ".xxxxxxxxxxxxxxx..",
    "........xxxxxx....",
    "........xxxx......",
    "........xx........",
    "..................",
];

/// Every face, up and pressed, in the order [`talk_frame`] gives.
pub fn button() -> Vec<Canvas> {
    let mut frames = vec![Canvas::new(1, 1); TalkFace::ALL.len() * 2];
    for face in TalkFace::ALL {
        for pressed in [false, true] {
            frames[talk_frame(face, pressed)] = token(face, pressed);
        }
    }
    frames
}

/// Paints each pixel by its place about the middle of a disc centred at
/// height `cy`: how far from it, then right and down.
fn round(c: &mut Canvas, cy: f32, paint: impl Fn(f32, f32, f32) -> Option<Rgba>) {
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (dx, dy) = (x as f32 + 0.5 - SIZE as f32 / 2.0, y as f32 + 0.5 - cy);
            if let Some(color) = paint(dx.hypot(dy), dx, dy) {
                c.set(x, y, color);
            }
        }
    }
}

/// `rows` in `body`, its lowest pixels in `shade` and its dots in `dots`,
/// with its top left at `(x, y)`.
fn sign(c: &mut Canvas, rows: &[&str], (x, y): (i32, i32), body: Rgba, shade: Rgba, dots: Rgba) {
    let at = |column: usize, row: usize| rows.get(row).and_then(|line| line.as_bytes().get(column));
    for row in 0..rows.len() {
        for column in 0..rows[row].len() {
            let color = match at(column, row) {
                Some(b'x') if at(column, row + 1).is_none_or(|below| *below == b'.') => shade,
                Some(b'x') => body,
                Some(b'-') => dots,
                _ => continue,
            };
            c.set(x + column as i32, y + row as i32, color);
        }
    }
}

fn token(face: TalkFace, pressed: bool) -> Canvas {
    let lit = face != TalkFace::Quiet;
    let sink = if pressed { SINK } else { 0 };
    let mut c = Canvas::new(SIZE as u32, SIZE as u32);
    let glow = |a: u8| [ORANGE[0], ORANGE[1], ORANGE[2], a];
    if lit {
        round(&mut c, 20.0, |d, _, _| (d <= 20.0).then(|| glow(if d > 19.0 { 70 } else { 130 })));
    }
    // The thick edge it stands on, then its face.
    round(&mut c, 20.5, |d, _, _| (d <= 18.0).then_some(OUTLINE));
    round(&mut c, 19.5, |d, _, _| (d <= 17.0).then_some(if lit { EDGE_LIT } else { IRON[0] }));
    let rim = if lit { GILT } else { IRON };
    let [board, light] = if lit { WOOD_LIT } else { WOOD };
    round(&mut c, (18 + sink) as f32, |d, dx, dy| {
        let (x, y) = ((dx + 20.0) as i32, (dy + 14.0) as i32);
        Some(match d {
            d if d > 18.0 => return None,
            d if d > 17.0 => OUTLINE,
            // Lit from the top left.
            d if d > 14.6 && dx + dy < -12.0 => rim[2],
            d if d > 14.6 && dx + dy > 14.0 => rim[0],
            d if d > 14.6 => rim[1],
            d if d > 13.6 => GROOVE,
            // Boards ten pixels deep, with a groove and streaks of grain.
            _ if y % 10 == 9 => GROOVE,
            _ if y % 10 == 0 => light,
            _ if y % 10 == 4 && (x + y * 3) % 13 < 7 => GRAIN,
            _ if y % 10 == 7 && (x * 2 + y) % 11 < 4 => GRAIN,
            _ => board,
        })
    });
    let rows = if face == TalkFace::Open { &WAY_IN } else { &WORDS };
    let at = (11, 12 + sink);
    if lit {
        let mut bone = Canvas::new(SIZE as u32, SIZE as u32);
        sign(&mut bone, rows, at, WHITE, SAND_LIGHT, DOTS);
        c.blit(&bone.outlined(OUTLINE), 0, 0);
    } else {
        // Carved: a light lip under a dark cut.
        sign(&mut c, rows, (at.0, at.1 + 1), light, light, light);
        sign(&mut c, rows, at, GROOVE, GROOVE, board);
    }
    c
}
