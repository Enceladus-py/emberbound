//! The name the credits thank, in lettering of its own: storybook letters
//! glowing from cream through ember to rose, the last one's tail swept back
//! under the word, and a small red heart at its top right.

use crate::canvas::{Canvas, Rgba, rgb};

/// Each letter of the name: the row its art begins on, and the art. They
/// stand on the thirteenth row.
#[rustfmt::skip]
const LETTERS: [(i32, &[&str]); 9] = [E, D, A, L, U, P, T, U, S];
const E: (i32, &[&str]) =
    (5, &["..####.", ".##..##", "##...##", "##..##.", "#####..", "##.....", "##...##", ".#####."]);
const D: (i32, &[&str]) = (
    0,
    &[
        ".###....", "#..##...", "....##..", ".....##.", ".....##.", "..#####.", ".##..##.", "##...##.",
        "##...##.", "##...##.", "##...##.", ".##.###.", "..###.##",
    ],
);
const A: (i32, &[&str]) =
    (5, &["..###.##", ".##.###.", "##...##.", "##...##.", "##...##.", "##...##.", ".##.###.", "..###.##"]);
const L: (i32, &[&str]) = (
    0,
    &[".##.", "###.", ".##.", ".##.", ".##.", ".##.", ".##.", ".##.", ".##.", ".##.", ".##.", ".##.", "..##"],
);
const U: (i32, &[&str]) =
    (5, &["###..##.", ".##..##.", ".##..##.", ".##..##.", ".##..##.", ".##..##.", ".##.###.", "..###.##"]);
const P: (i32, &[&str]) = (
    5,
    &[
        "##.###..", ".###.##.", ".##...##", ".##...##", ".##...##", ".##...##", ".###.##.", ".##.##..",
        ".##.....", ".##.....", "##......", "#.......",
    ],
);
const T: (i32, &[&str]) =
    (2, &["..#..", ".##..", ".##..", "#####", ".##..", ".##..", ".##..", ".##..", ".##..", ".##.#", "..##."]);
const S: (i32, &[&str]) =
    (5, &["..####.", ".##..##", ".##....", "..###..", "....##.", ".....##", "##...##", ".#####."]);

/// The tail of the last letter, from under the P to its foot: `(row, from,
/// to)` across the word, both ends included.
const TAIL: [(i32, i32, i32); 6] =
    [(12, 72, 72), (13, 71, 72), (14, 61, 71), (15, 41, 69), (16, 49, 62), (14, 70, 71)];

const HEART: [&str; 6] = [".##.##.", "#o####r", "#o####r", ".####r.", "..##r..", "...r..."];
const HEART_COLORS: [(char, Rgba); 3] = [('#', rgb(0xec263e)), ('o', rgb(0xffaab2)), ('r', rgb(0xa81230))];

/// The letters' colour, a row each from the top.
const GLOW: [Rgba; 17] = [
    rgb(0xfff4c8),
    rgb(0xffecaa),
    rgb(0xffe08a),
    rgb(0xffd26c),
    rgb(0xffc456),
    rgb(0xffb648),
    rgb(0xffa640),
    rgb(0xff963c),
    rgb(0xfc863c),
    rgb(0xf8763e),
    rgb(0xf36844),
    rgb(0xee5c4c),
    rgb(0xea5256),
    rgb(0xe64c60),
    rgb(0xe24868),
    rgb(0xde4670),
    rgb(0xd84478),
];

/// Where the word's top left lies on the canvas: room for the heart's top
/// and for an outline.
const AT: (i32, i32) = (1, 2);

/// The name and its heart, without an outline.
pub(crate) fn name() -> Canvas {
    let mut canvas = Canvas::new(78, 20);
    let mut ink = |x: i32, y: i32| canvas.set(AT.0 + x, AT.1 + y, GLOW[y as usize]);
    let mut left = 0;
    for (top, rows) in LETTERS {
        for (y, row) in rows.iter().enumerate() {
            for (x, _) in row.bytes().enumerate().filter(|&(_, px)| px == b'#') {
                ink(left + x as i32, top + y as i32);
            }
        }
        left += rows[0].len() as i32 + 1;
    }
    for (y, from, to) in TAIL {
        (from..=to).for_each(|x| ink(x, y));
    }
    canvas.blit(&Canvas::from_art(&HEART, &HEART_COLORS), 70, 1);
    canvas
}

/// As the settings show it, dark round the edge.
pub(super) fn sheet() -> Vec<Canvas> {
    vec![name().outlined(rgb(0x3a1028))]
}
