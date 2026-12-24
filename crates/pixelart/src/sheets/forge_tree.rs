//! The Forge's skill tree (#423): a picture for every node, the medallions
//! they are set in and the emblem behind each branch.
//!
//! The pictures are 16x16, one for each node in the tree's order. A medallion
//! is two layers: its stone, by the kind of node (a round coin, an eight-sided
//! seal, a spiked star, the hearthstone), and its rim, drawn in greys to be
//! tinted in the branch's colour.

use crate::canvas::{Canvas, Rgba, rgb};
use crate::palette::{OUTLINE, outlined_art};

/// The nodes' pictures, 12x12 inside a 16x16 frame.
const PICTURES: [[&str; 12]; 30] = [
    // Hearthstone: a flame on a stone.
    [
        ".....y......",
        "....yy......",
        "....yYy.y...",
        "...yYYy.yy..",
        "..yyYYyyYy..",
        "..OYYwYYyO..",
        "..OYwwwYYO..",
        "..rOYwYYOr..",
        "...rOOOOr...",
        ".3333333333.",
        "322222222221",
        ".1111111111.",
    ],
    // Honed Edge: a sword.
    [
        ".........www",
        "........w44w",
        ".......w443.",
        "......w443..",
        ".....w443...",
        "....w443....",
        ".y.w443.....",
        ".yy443......",
        "..yy3.......",
        ".bByy.......",
        "bBb..y......",
        "bb..........",
    ],
    // Quick Hand: a blade's edge and the wind of it.
    [
        "..w......w..",
        "..4w.....4w.",
        "...4w.....4w",
        "R...4w.....4",
        ".RR..4w.....",
        "...R.44w....",
        "...R.44w....",
        ".RR..4w.....",
        "R...4w.....4",
        "...4w.....4w",
        "..4w.....4w.",
        "..w......w..",
    ],
    // Keen Point: a spearhead.
    [
        ".....ww.....",
        "....w44w....",
        "....w43w....",
        "...w4433w...",
        "...w4433w...",
        "..w444333w..",
        "..w444333w..",
        "...3443 3...",
        "....yyyy....",
        "....rBBr....",
        ".....BB.....",
        ".....BB.....",
    ],
    // Whetstone: a wheel throwing sparks.
    [
        "...3333...y.",
        "..344443.y..",
        ".34333343..Y",
        ".43.22.34y..",
        ".43222234.y.",
        ".43222234...",
        ".43.22.34...",
        ".34333343...",
        "..344443....",
        ".BB3333BB...",
        ".B......B...",
        "BB......BB..",
    ],
    // Sharp Eye.
    [
        "............",
        "............",
        "...RRRRRR...",
        ".RRwwwwwwRR.",
        "Rwwwkrrwwwwr",
        "wwwrkkkrwwwr",
        "wwwrkwkrwwwr",
        "Rwwwrrrwwwwr",
        ".rrwwwwwwrr.",
        "...rrrrrr...",
        "............",
        "............",
    ],
    // Long Arm: a lance, from corner to corner.
    [
        "......wwwww.",
        ".......w444.",
        "......wR444.",
        ".....wRRw44.",
        "....BBR..ww.",
        "...tBR...w..",
        "..tBB.......",
        "..BB........",
        ".tBB........",
        "tBB.........",
        "BB..........",
        "............",
    ],
    // Duelist's Eye: crossed blades.
    [
        "ww........ww",
        "w4w......w4w",
        ".w4w....w4w.",
        "..w4w..w4w..",
        "...w4ww4w...",
        "....w44w....",
        "....w44w....",
        ".y.w4ww4w.y.",
        "..y4w..w4y..",
        "..By....yB..",
        ".BB.y..y.BB.",
        "BB........BB",
    ],
    // Deep Bite: fangs.
    [
        ".rrrrrrrrrr.",
        "rRRRRRRRRRRr",
        "rRwwRRRRwwRr",
        "rrwwrwwrwwrr",
        "..ww.ww.ww..",
        "..w3.w3.w3..",
        "..w......w..",
        "............",
        "...3w.w3....",
        "..rwwrwwrr..",
        ".rRRRRRRRRr.",
        "..rrrrrrrr..",
    ],
    // Glass Ember: a cracked crystal with fire in it.
    [
        ".....ii.....",
        "....iIIi....",
        "...iIyyIi...",
        "..iIyYYyIi..",
        "..iyYwYkIi..",
        ".iIyYwkYyIi.",
        ".iIOYYkYOIi.",
        "..iIOkYOIi..",
        "..iIIkOIIi..",
        "...iIIkIi...",
        "....iIIi....",
        ".....ii.....",
    ],
    // Vigor: a heart.
    [
        "............",
        "..rr...rr...",
        ".rRRr.rRRr..",
        "rRwRRrRRRRr.",
        "rRwRRRRRRRr.",
        "rRRRRRRRRRr.",
        ".rRRRRRRRr..",
        "..rRRRRRr...",
        "...rRRRr....",
        "....rRr.....",
        ".....r......",
        "............",
    ],
    // Thick Hide.
    [
        ".B........B.",
        "BtB..BB..BtB",
        ".BtBBttBBtB.",
        "..BttttttB..",
        "..BtssssttB.",
        "..BtssssttB.",
        "..BtsssstB..",
        "..BttssttB..",
        ".BttttttttB.",
        "BttBBttBBttB",
        ".BB..BB..BB.",
        "............",
    ],
    // Hearth Root: a sprout and what holds it.
    [
        "....LL......",
        "...LlLl.LL..",
        "...lLll.lLl.",
        "....lG.lll..",
        ".....GGl....",
        ".....G......",
        "BBBBBBBBBBBB",
        "..t..tt..t..",
        ".t..t.t...t.",
        "t..t..tt...t",
        "..t..t..t...",
        ".....t...t..",
    ],
    // Stout Heart: a heart bound in iron.
    [
        "..rr....rr..",
        ".rRRr..rRRr.",
        "rRwRRrrRRRRr",
        "rRwRRRRRRRRr",
        "344444444443",
        "3y3333333y32",
        "322222222221",
        ".rRRRRRRRRr.",
        "..rRRRRRRr..",
        "...rRRRRr...",
        "....rRRr....",
        ".....rr.....",
    ],
    // Hearth Warmth: a kettle on the boil.
    [
        "..w...w.....",
        "...w...w....",
        "..w...w.....",
        "............",
        "..22222222..",
        ".2333333332.",
        "233333333321",
        "233333333321",
        ".2333333321.",
        "..11111111..",
        "..OyOyOyOy..",
        ".BBBBBBBBBB.",
    ],
    // Iron Plate.
    [
        ".33......33.",
        "3443....3443",
        "344443344443",
        "344444444432",
        ".3444yy4432.",
        ".3444yy4432.",
        "..34444432..",
        "..34444432..",
        "..33333332..",
        "..34444432..",
        "..34433432..",
        "..22....22..",
    ],
    // Kindled Blood: a burning drop.
    [
        ".....y......",
        "....yy......",
        "....rry.....",
        "...rRRr.y...",
        "...rRRRry...",
        "..rRwRRRr...",
        "..rRwRRRr...",
        ".rRwRRRRRr..",
        ".rRRRRRROr..",
        ".rRRRRROOr..",
        "..rRROOOr...",
        "...rrrrr....",
    ],
    // Strong Marrow: a bone.
    [
        ".........SS.",
        "........SwwS",
        "........SwwS",
        ".......SwwwS",
        "......Sww.S.",
        ".....Swws...",
        "....Swws....",
        ".S.Swws.....",
        "SwwSws......",
        "SwwwS.......",
        "SwwS........",
        ".SS.........",
    ],
    // Iron Hearth: a shield with a hearth on it.
    [
        "333333333333",
        "344444444442",
        "34222222 242",
        "34222y222242",
        "3422yy222242",
        "3422yYy22242",
        "342yYwYy2242",
        ".342OYO2242.",
        ".3422222242.",
        "..34222242..",
        "...344442...",
        ".....22.....",
    ],
    // Spark.
    [
        ".....Y......",
        ".....Y....y.",
        ".y..yYy.....",
        "....yYy.....",
        "..yyYwYyy...",
        "YYYYwwwYYYY.",
        "..yyYwYyy...",
        "....yYy.....",
        ".....Y...y..",
        ".....Y......",
        "..y.........",
        "............",
    ],
    // Lodestone: a magnet.
    [
        ".rrr....rrr.",
        ".rRr....rRr.",
        ".rRr....rRr.",
        ".rRr....rRr.",
        ".rRr....rRr.",
        ".rRRr..rRRr.",
        "..rRRrrRRr..",
        "...rRRRRr...",
        "....rrrr....",
        "............",
        ".y..y..y..y.",
        "...y..y..y..",
    ],
    // Coin Purse: a coin.
    [
        "...yyyyyy...",
        "..yYYYYYYy..",
        ".yYyyyyyyOy.",
        "yYyyOYYOyyOy",
        "yYyOYyyOOyOy",
        "yYyOYyyyyyOy",
        "yYyOYyyyyyOy",
        "yYyOYyyOOyOy",
        "yYyyOYYOyyOy",
        ".yYyyyyyyOy.",
        "..yOOOOOOy..",
        "...yyyyyy...",
    ],
    // Wyrm Bond: a dragon's eye.
    [
        "...OOOOOO...",
        ".OOyyyyyyOO.",
        "OyyYYkkYYyyO",
        "OyYYYkkYYYyO",
        "yYYYkkkkYYYy",
        "yYYYkkkkYYYy",
        "yYYYkkkkYYYy",
        "OyYYYkkYYYyO",
        "OyyYYkkYYyyO",
        ".OOyyyyyyOO.",
        "...OOOOOO...",
        "............",
    ],
    // Ember Lore: a book.
    [
        "............",
        ".rr.....rr..",
        "rSSSr.rSSSr.",
        "rSkSSrSSkSr.",
        "rSSSSrSSSSr.",
        "rSkkSrSkkSr.",
        "rSSSSrSSSSr.",
        "rSkSSrSSkSr.",
        "rSSSSrSSSSr.",
        ".rrrSrSrrr..",
        "....rrr.....",
        "............",
    ],
    // Heavy Purse.
    [
        "...tt..tt...",
        "....tBBt....",
        ".....yy.....",
        "....BttB....",
        "...BttttB...",
        "..BtttyttB..",
        ".BttyyyyttB.",
        ".BttytttttB.",
        ".BttyyyyttB.",
        ".BtttyttttB.",
        "..BttttttB..",
        "...BBBBBB...",
    ],
    // Dragon Hoard: a chest of gold.
    [
        "............",
        "...y..Y.....",
        "..yYyyYyy.y.",
        ".yYYyYYYyYy.",
        "BBBBBBBBBBBB",
        "BttttyyttttB",
        "BttttyyttttB",
        "bbbbbyybbbbb",
        "BttttttttttB",
        "BttttttttttB",
        "BttttttttttB",
        "bbbbbbbbbbbb",
    ],
    // Ember Wing.
    [
        "O...........",
        "OO.......OO.",
        "OyO....OOyO.",
        "OyyO.OOyyO..",
        "OyyyOyyyO...",
        ".OyyyyyyyOO.",
        ".OyyyyyyyyyO",
        "..OyyyyyOO..",
        "..OOyyyyyyO.",
        "....OyyOOO..",
        ".....OyyyO..",
        "......OOO...",
    ],
    // Dragon's Pact: a dragon's head.
    [
        "S........S..",
        "SS......SS..",
        ".SrrrrrrS...",
        "..rRRRRRr...",
        ".rRyRRRyRr..",
        ".rRkRRRkRr..",
        ".rRRRRRRRrr.",
        "..rRRRRRRRRr",
        "..rRRRkRRkRr",
        "...rRRRRRRr.",
        "...rwrwrwr..",
        "....OyyO....",
    ],
    // Steel and Hearth: a hammer.
    [
        "...333333...",
        "..34444443..",
        ".3444444442.",
        ".3333333332.",
        ".2222222221.",
        "....BtB.....",
        "....BtB.....",
        "....BtB.....",
        "....BtB.....",
        "....rrr.....",
        "....BtB.....",
        "....BBB.....",
    ],
    // Ash Road: a lantern on the way.
    [
        ".....33.....",
        "....3..3....",
        "....3333....",
        "...322223...",
        "..3yyyyyy2..",
        "..3yYwYyy2..",
        "..3yYwwYy2..",
        "..3yOYYOy2..",
        "...3yOOy2...",
        "...322222...",
        "..33333333..",
        "............",
    ],
];

pub fn pictures() -> Vec<Canvas> {
    PICTURES
        .iter()
        .map(|rows| {
            let blank = "................".to_owned();
            let rows: Vec<String> = [blank.clone(), blank.clone()]
                .into_iter()
                .chain(rows.iter().map(|row| format!("..{}..", row.replace(' ', "."))))
                .chain([blank.clone(), blank])
                .collect();
            outlined_art(&rows.iter().map(String::as_str).collect::<Vec<_>>())
        })
        .collect()
}

const SIDE: u32 = 40;
const MIDDLE: f32 = 20.0;

/// How far the medallion of `kind` (0 small, 1 notable, 2 keystone, 3 start)
/// reaches from its middle in the direction of `(x, y)`.
fn reach(kind: usize, x: f32, y: f32) -> f32 {
    let angle = y.atan2(x);
    match kind {
        0 => 11.6,
        // Eight sides.
        1 => {
            let eighth = std::f32::consts::FRAC_PI_4;
            let within = (angle + eighth * 0.5).rem_euclid(eighth) - eighth * 0.5;
            14.0 / within.cos()
        }
        // A star of eight points, the four straight ones longest.
        2 => {
            let turn = (angle * 4.0).cos().max(0.0).powi(3);
            let long = (angle * 2.0).cos().powi(2);
            13.6 + turn * (1.8 + 4.0 * long)
        }
        _ => 15.6,
    }
}

/// 40x40 stones of the medallions: small, notable, keystone and start, first
/// dull (not yet to be had), then polished. Eight frames.
pub fn stones() -> Vec<Canvas> {
    (0..8)
        .map(|frame| {
            let (polished, kind) = (frame >= 4, frame % 4);
            let shades: [Rgba; 4] = if polished {
                [rgb(0x2b2440), rgb(0x3a3156), rgb(0x4b4070), rgb(0x1f1a30)]
            } else {
                [rgb(0x1e1b2a), rgb(0x262235), rgb(0x2f2b42), rgb(0x171522)]
            };
            let mut c = Canvas::new(SIDE, SIDE);
            for y in 0..SIDE as i32 {
                for x in 0..SIDE as i32 {
                    let (dx, dy) = (x as f32 + 0.5 - MIDDLE, y as f32 + 0.5 - MIDDLE);
                    let inside = reach(kind, dx, dy) - dx.hypot(dy);
                    if inside < 0.0 {
                        continue;
                    }
                    // Hollowed: dark at the upper left of the bowl, lit low.
                    let lit = (dx + dy) / 24.0;
                    let grain = super::hash(x as u32, y as u32, 7 + kind as u32).is_multiple_of(9);
                    let shade = if lit > 0.45 || (grain && lit > -0.2) {
                        2
                    } else if lit > 0.0 {
                        1
                    } else if lit > -0.5 {
                        0
                    } else {
                        3
                    };
                    c.set(x, y, shades[shade]);
                }
            }
            c
        })
        .collect()
}

/// 40x40 rims of the medallions, one for each kind, in greys to be tinted:
/// bevelled, lit from the upper left, with studs on a notable's corners and a
/// keystone's points.
pub fn rims() -> Vec<Canvas> {
    (0..4)
        .map(|kind| {
            let mut c = Canvas::new(SIDE, SIDE);
            let width = [2.4, 3.0, 3.2, 3.4][kind];
            for y in 0..SIDE as i32 {
                for x in 0..SIDE as i32 {
                    let (dx, dy) = (x as f32 + 0.5 - MIDDLE, y as f32 + 0.5 - MIDDLE);
                    let inside = reach(kind, dx, dy) - dx.hypot(dy);
                    if !(0.0..width).contains(&inside) {
                        continue;
                    }
                    let facing = -(dx + dy) / dx.hypot(dy).max(1.0);
                    // The outer half faces out, the inner half in.
                    let facing = if inside < width * 0.5 { facing } else { -facing * 0.7 };
                    let level = (168.0 + facing * 58.0) as u8;
                    c.set(x, y, [level, level, level, 255]);
                }
            }
            let studs: &[(f32, f32)] = match kind {
                1 => &[
                    (0.92, 0.38),
                    (0.38, 0.92),
                    (-0.38, 0.92),
                    (-0.92, 0.38),
                    (-0.92, -0.38),
                    (-0.38, -0.92),
                    (0.38, -0.92),
                    (0.92, -0.38),
                ],
                2 => &[(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)],
                3 => &[(0.71, 0.71), (-0.71, 0.71), (-0.71, -0.71), (0.71, -0.71)],
                _ => &[],
            };
            for &(x, y) in studs {
                let far = reach(kind, x, y) - 1.8;
                let (px, py) = (MIDDLE + x * far, MIDDLE + y * far);
                c.disc(px, py, 2.0, [150, 150, 150, 255]);
                c.disc(px - 0.4, py - 0.4, 1.0, [255, 255, 255, 255]);
            }
            c.outlined(OUTLINE)
        })
        .collect()
}

/// 56x56 glow round a medallion the player can buy next, in white to be tinted
/// and pulsed: soft bands.
pub fn halo() -> Vec<Canvas> {
    let mut c = Canvas::new(56, 56);
    for y in 0..56 {
        for x in 0..56 {
            let away = (x as f32 - 27.5).hypot(y as f32 - 27.5);
            let glow = 1.0 - (away - 10.0) / 17.0;
            if glow > 0.0 {
                let alpha = ((glow * 5.0).ceil() / 5.0 * 150.0).min(150.0) as u8;
                c.set(x, y, [255, 255, 255, alpha]);
            }
        }
    }
    vec![c]
}

/// 64x64 emblems behind the branches, in greys to be tinted: the Blade's
/// sword over an anvil, the Hearth's shield with a flame, the Ember's dragon
/// coiled round a coal. Three frames.
pub fn emblems() -> Vec<Canvas> {
    let grey = |level: u8| -> Rgba { [level, level, level, 255] };
    let (light, mid, dark) = (grey(255), grey(200), grey(140));
    let blade = {
        let mut c = Canvas::new(64, 64);
        c.polygon(&[(32.0, 1.0), (37.0, 9.0), (37.0, 40.0), (27.0, 40.0), (27.0, 9.0)], mid);
        c.polygon(&[(32.0, 1.0), (32.0, 40.0), (27.0, 40.0), (27.0, 9.0)], light);
        c.fill_rect(31, 10, 2, 28, dark);
        c.polygon(
            &[(16.0, 39.0), (20.0, 37.0), (44.0, 37.0), (48.0, 39.0), (46.0, 43.0), (18.0, 43.0)],
            light,
        );
        c.fill_rect(18, 42, 28, 2, dark);
        c.fill_rect(29, 44, 6, 9, mid);
        for y in [46, 49, 52] {
            c.fill_rect(29, y, 6, 1, dark);
        }
        c.disc(32.0, 56.0, 4.5, light);
        c.disc(32.0, 56.0, 2.0, dark);
        // Wings of steel either side.
        for side in [-1.0f32, 1.0] {
            for (i, long) in [20.0f32, 17.0, 13.0].into_iter().enumerate() {
                let y = 14.0 + i as f32 * 7.0;
                let from = 32.0 + side * 9.0;
                c.polygon(
                    &[
                        (from, y),
                        (from + side * long, y - 6.0),
                        (from + side * (long - 5.0), y + 1.0),
                        (from, y + 5.0),
                    ],
                    if i == 1 { mid } else { light },
                );
            }
        }
        c
    };
    let hearth = {
        let mut c = Canvas::new(64, 64);
        c.polygon(&[(8.0, 8.0), (32.0, 2.0), (56.0, 8.0), (54.0, 38.0), (32.0, 62.0), (10.0, 38.0)], light);
        c.polygon(&[(13.0, 12.0), (32.0, 7.0), (51.0, 12.0), (49.0, 36.0), (32.0, 56.0), (15.0, 36.0)], dark);
        c.polygon(
            &[(16.0, 14.5), (32.0, 10.5), (48.0, 14.5), (46.5, 35.0), (32.0, 52.0), (17.5, 35.0)],
            grey(90),
        );
        // The flame and its stones.
        c.polygon(
            &[
                (32.0, 14.0),
                (40.0, 26.0),
                (41.0, 34.0),
                (36.0, 40.0),
                (28.0, 40.0),
                (23.0, 34.0),
                (25.0, 27.0),
                (28.0, 29.0),
            ],
            light,
        );
        c.polygon(&[(32.0, 24.0), (36.0, 31.0), (35.0, 38.0), (29.0, 38.0), (28.0, 32.0)], dark);
        for x in [22.0, 28.5, 35.5, 42.0] {
            c.disc(x, 43.0, 3.2, mid);
        }
        c
    };
    let ember = {
        let mut c = Canvas::new(64, 64);
        // The coil, thick to thin, round the coal.
        for step in 0..150 {
            let t = step as f32 / 149.0;
            let angle = -1.9 + t * 5.6;
            let (x, y) = (32.0 + angle.cos() * 22.0, 35.0 + angle.sin() * 21.0);
            c.disc(x, y, 6.0 - t * 4.6, if step % 14 < 7 { light } else { mid });
        }
        // The head, looking in over the coal, with horns and an eye.
        c.polygon(&[(20.0, 7.0), (33.0, 9.0), (43.0, 17.0), (41.0, 23.0), (30.0, 22.0), (19.0, 20.0)], light);
        c.polygon(&[(22.0, 9.0), (10.0, 1.0), (19.0, 14.0)], mid);
        c.polygon(&[(28.0, 9.0), (21.0, 0.0), (33.0, 10.0)], mid);
        c.fill_rect(29, 13, 3, 3, grey(60));
        c.line((32.0, 21.0), (41.0, 20.0), 1.0, dark);
        c.disc(32.0, 38.0, 8.0, mid);
        c.disc(31.0, 37.0, 5.0, light);
        c.polygon(&[(32.0, 24.0), (36.0, 32.0), (28.0, 32.0)], light);
        c
    };
    vec![blade, hearth, ember]
}
