//! Obstacles that stand on top of a ground tile, anchored bottom-centre.
//!
//! The ground's obstacles (trees, rocks, ruins and their kin in each realm)
//! are drawn for the 3D view in the world's colours, lit from above
//! and with no dark outline: each shape ends in its own darkest shade.

use super::hash;
use crate::canvas::{Canvas, Rgba};
use crate::palette::{
    BARK, BARK_DARK, COAL, CORAL, CREAM, DRIFT, DRIFT_DEEP, DRIFT_SHADE, DUNE, DUNE_CREST, DUNE_TROUGH, GOLD,
    GRASS, GREEN, GREEN_DEEP, LEAF, LEAF_DEEP, LEAF_LIGHT, LEAF_TIP, MAROON, MEADOW_LIGHT, NEEDLE,
    NEEDLE_DEEP, NEEDLE_LIGHT, ORANGE, OUTLINE, PATH_DARK, PEBBLE, PEBBLE_DARK, PEBBLE_LIGHT, PEBBLE_TOP,
    RED, SAND, SAND_LIGHT, STEEL, STONE, STONE_DARK, STONE_LIGHT, TAN, TRUNK, TRUNK_DARK, TRUNK_LIGHT, WHITE,
    art, outlined_art,
};

fn trunk(top: i32) -> Canvas {
    let mut trunk = Canvas::new(16, 32);
    trunk.fill_rect(6, top, 4, 31 - top, TRUNK);
    trunk.fill_rect(5, 29, 6, 2, TRUNK);
    trunk.fill_rect(9, top, 1, 31 - top, TRUNK_DARK);
    trunk.fill_rect(10, 29, 1, 2, TRUNK_DARK);
    for y in (top..29).step_by(3) {
        trunk.set(6, y, TRUNK_LIGHT);
    }
    trunk
}

/// A round oak: leaf clumps lit from the top-left.
fn oak() -> Canvas {
    const CLUMPS: [(f32, f32, f32); 7] = [
        (8.0, 18.5, 3.6),
        (5.0, 16.5, 3.9),
        (11.0, 16.5, 3.9),
        (8.0, 13.0, 5.5),
        (4.8, 11.0, 3.8),
        (11.2, 11.0, 3.8),
        (8.0, 7.5, 6.0),
    ];
    let mut tree = trunk(20);
    for (x, y, r) in CLUMPS {
        tree.disc(x, y, r, LEAF_DEEP);
        tree.disc(x - 0.3, y - 0.6, r - 0.8, LEAF);
        tree.disc(x - 0.9, y - 1.4, r - 2.1, LEAF_LIGHT);
    }
    for y in 0..24 {
        for x in 0..16 {
            if tree.get(x, y) == LEAF_LIGHT && hash(x as u32, y as u32, 5).is_multiple_of(5) {
                tree.set(x, y, LEAF_TIP);
            }
        }
    }
    tree
}

/// A birch: a pale trunk with dark nicks under a tall, airy crown in
/// spring green, a few leaves already turning gold. With the oak it makes
/// Yarpak a wood of broad leaves, unlike Buzkar's pines (#269).
fn birch() -> Canvas {
    let mut tree = Canvas::new(16, 32);
    tree.fill_rect(7, 14, 3, 17, STONE_LIGHT);
    tree.fill_rect(7, 14, 1, 17, WHITE);
    tree.fill_rect(9, 14, 1, 17, STONE);
    tree.fill_rect(6, 29, 5, 2, STONE_LIGHT);
    for (y, x) in [(16, 8), (19, 7), (22, 9), (25, 8), (27, 7)] {
        tree.set(x, y, COAL);
    }
    const CLUMPS: [(f32, f32, f32); 6] = [
        (8.0, 17.0, 3.2),
        (5.2, 13.5, 3.4),
        (10.8, 13.5, 3.4),
        (8.0, 10.0, 4.6),
        (6.0, 5.5, 3.4),
        (10.0, 6.0, 3.0),
    ];
    for (x, y, r) in CLUMPS {
        tree.disc(x, y, r, GREEN);
        tree.disc(x - 0.3, y - 0.6, r - 0.8, GRASS);
        tree.disc(x - 0.9, y - 1.4, r - 2.0, MEADOW_LIGHT);
    }
    for y in 0..22 {
        for x in 0..16 {
            let leaf = tree.get(x, y);
            if (leaf == GRASS || leaf == MEADOW_LIGHT) && hash(x as u32, y as u32, 11).is_multiple_of(9) {
                tree.set(x, y, GOLD);
            }
        }
    }
    tree
}

pub fn tree() -> Vec<Canvas> {
    vec![oak(), birch()]
}

pub fn rock() -> Vec<Canvas> {
    [
        art(&[
            "................",
            "................",
            "................",
            "................",
            ".....3333.......",
            "...334443322....",
            "..3344433322....",
            "..34433332221...",
            ".3343333222211..",
            ".3333332222211..",
            ".33332222221111.",
            ".23322222211111.",
            ".22222221111111.",
            "..222211111111..",
            "................",
            "................",
        ]),
        art(&[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            ".......lGl......",
            "......34G32.....",
            ".....3443322....",
            "..33.34333221...",
            ".3432333322211..",
            ".33223332222111.",
            ".32212222221111.",
            "..211.2211111l..",
            "................",
            "................",
        ]),
    ]
    .iter()
    .map(stone)
    .collect()
}

/// Rock art in the world's light greys, its moss fresh, its cracks soft.
fn stone(canvas: &Canvas) -> Canvas {
    canvas
        .recolored(STONE_DARK, PEBBLE_DARK)
        .recolored(STONE, PEBBLE)
        .recolored(STONE_LIGHT, PEBBLE_LIGHT)
        .recolored(STEEL, PEBBLE_TOP)
        .recolored(OUTLINE, PEBBLE_DARK)
        .recolored(GRASS, MEADOW_LIGHT)
        .recolored(GREEN, LEAF)
}

pub fn ruin() -> Vec<Canvas> {
    vec![stone(&art(&[
        "................",
        "................",
        ".....3..........",
        "....343..33.....",
        "....3433.343....",
        "....34333332....",
        "....3433l322....",
        "....343lGl22....",
        "....3433G221....",
        "....34332221....",
        "....3o332221....",
        "....34o32221....",
        "....34332221....",
        "....34332o21....",
        "....3433o221....",
        "...lG4332221....",
        "...Gl4332221....",
        "....34332221....",
        "...3444433222...",
        "..344444332221..",
        "..333333222211..",
        ".lG3322222211Gl.",
        ".GlGG1111111lGG.",
        "................",
    ]))]
}

/// Snow settled on a prop: every pixel open to the sky turns to snow, and
/// now and then the one below it too, so each ledge carries a cap. Moss
/// and grass on it are snowed under as well.
fn snowed_over(prop: &Canvas, seed: u32) -> Canvas {
    let mut out =
        prop.recolored(MEADOW_LIGHT, DRIFT).recolored(LEAF_LIGHT, DRIFT).recolored(LEAF, DRIFT_SHADE);
    let is_body = |color: Rgba| color[3] > 0;
    for y in 0..prop.height() as i32 {
        for x in 0..prop.width() as i32 {
            if is_body(prop.get(x, y)) && !is_body(prop.get(x, y - 1)) {
                out.set(x, y, DRIFT);
                if is_body(prop.get(x, y + 1)) && hash(x as u32, y as u32, seed).is_multiple_of(3) {
                    out.set(x, y + 1, DRIFT_SHADE);
                }
            }
        }
    }
    out
}

/// One of Buzkar's pines: three stacked tiers in deep green, each with a
/// cool shadow on its right flank and under its skirt, and snow on every
/// shoulder. `tall` raises the top tier.
fn dark_pine(tall: bool) -> Canvas {
    let mut tree = trunk(24);
    let peak = if tall { 0.0 } else { 2.0 };
    for (top, bottom, half) in [(13.0, 26.0, 7.0), (7.0, 19.0, 5.6), (peak, 12.0, 4.2_f32)] {
        tree.polygon(&[(8.0, top), (8.0 + half, bottom), (8.0 - half, bottom)], NEEDLE);
        tree.polygon(&[(8.5, top + 3.0), (8.0 + half, bottom), (5.5 + half, bottom)], NEEDLE_DEEP);
        tree.line((7.5, top + 2.0), (9.5 - half * 0.8, bottom - 2.0), 1.0, NEEDLE_LIGHT);
        // The skirt's hem: snow caught on the needles.
        for x in (8.0 - half) as i32 + 1..(8.0 + half) as i32 {
            tree.set(x, bottom as i32 - 1, DRIFT_DEEP);
        }
    }
    snowed_over(&tree, 9)
}

/// Buzkar's trees: dark pines under snow.
pub fn snow_pine() -> Vec<Canvas> {
    vec![dark_pine(false), dark_pine(true)]
}

/// Buzkar's rocks: the woods' rocks under snow.
pub fn snow_rock() -> Vec<Canvas> {
    rock().iter().map(|rock| snowed_over(rock, 3)).collect()
}

/// Buzkar's ruins: the woods' broken pillar under snow.
pub fn snow_ruin() -> Vec<Canvas> {
    ruin().iter().map(|ruin| snowed_over(ruin, 4)).collect()
}

/// A ribbed column of cactus `width` wide from `top` down to `bottom`, lit
/// on its left and shaded on its right, with a rounded crown.
fn cactus_column(canvas: &mut Canvas, left: i32, top: i32, bottom: i32, width: i32) {
    let centre = left as f32 + (width as f32 - 1.0) / 2.0;
    canvas.disc(centre, top as f32 + width as f32 / 2.0 - 0.5, width as f32 / 2.0, LEAF);
    canvas.fill_rect(left, top + width / 2, width, bottom - top - width / 2 + 1, LEAF);
    for y in top + 1..=bottom {
        canvas.set(left + width - 1, y, LEAF_DEEP);
        if width > 2 {
            canvas.set(left, y, LEAF_LIGHT);
        }
    }
}

/// One of Kumsar's cacti (16x32): a ribbed trunk with arms, spines and,
/// on the short one, a coral flower.
fn cactus(tall: bool) -> Canvas {
    let mut plant = Canvas::new(16, 32);
    let top = if tall { 3 } else { 10 };
    cactus_column(&mut plant, 6, top, 30, 4);
    // Arms: an elbow out of the trunk, then up.
    let arms: &[(i32, i32, i32)] = if tall { &[(3, 16, 11), (11, 13, 7)] } else { &[(11, 20, 15)] };
    for &(left, elbow, arm_top) in arms {
        let (from, to) = if left < 6 { (left, 6) } else { (10, left + 3) };
        canvas_row(&mut plant, from, to, elbow, LEAF);
        canvas_row(&mut plant, from, to, elbow + 1, LEAF_DEEP);
        cactus_column(&mut plant, left, arm_top, elbow + 1, 3);
    }
    // Spines catch the sun along the ribs.
    for y in top + 2..30 {
        for x in 5..12 {
            if plant.get(x, y) == LEAF && hash(x as u32, y as u32, 23).is_multiple_of(7) {
                plant.set(x, y, CREAM);
            }
        }
    }
    if !tall {
        plant.set(7, top - 1, CORAL);
        plant.set(8, top - 1, CORAL);
        plant.set(7, top, GOLD);
    }
    // A little drift of sand round its foot.
    for (x, y) in [(5, 30), (10, 30), (4, 31), (5, 31), (10, 31), (11, 31)] {
        plant.set(x, y, DUNE);
    }
    plant
}

fn canvas_row(canvas: &mut Canvas, from: i32, to: i32, y: i32, color: Rgba) {
    for x in from..to {
        canvas.set(x, y, color);
    }
}

/// Kumsar's trees: a tall saguaro and a short one in flower.
pub fn cactus_sheet() -> Vec<Canvas> {
    vec![cactus(true), cactus(false)]
}

/// Kumsar's rocks: the woods' rocks in sun-baked sandstone, their moss
/// dried to dust.
pub fn sand_rock() -> Vec<Canvas> {
    rock()
        .iter()
        .map(|rock| {
            rock.recolored(PEBBLE_DARK, PATH_DARK)
                .recolored(PEBBLE, DUNE_TROUGH)
                .recolored(PEBBLE_LIGHT, DUNE)
                .recolored(PEBBLE_TOP, DUNE_CREST)
                .recolored(MEADOW_LIGHT, DUNE_CREST)
                .recolored(LEAF, DUNE_TROUGH)
        })
        .collect()
}

/// Kumsar's ruins: the bleached, horned skull of a great beast, half
/// buried in a drift of sand.
pub fn bleached_bones() -> Vec<Canvas> {
    vec![bone(&art(&[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".w............w.",
        ".Yw..........wY.",
        "..Yw........wY..",
        "..4Yw......wY4..",
        "...4YwwwwwwY4...",
        "...YwwwwwwwwY...",
        "..4wwwwwwwwww4..",
        "..4wkkwwwwkkw4..",
        "..4wkkkwwkkkw4..",
        "..44wkwwwwkw44..",
        "...4wwwwwwww4...",
        "....4wwkkww4....",
        "....4wwwwww4....",
        ".....4wYYw4.....",
        "...ss4wwww4ss...",
        "..sSSs4YY4sSSs..",
        ".sSSSSssssSSSSs.",
        "................",
    ]))]
}

/// Bone art in soft creams, its hollows a warm grey, half sunk in dune sand.
fn bone(canvas: &Canvas) -> Canvas {
    canvas
        .recolored(STEEL, PEBBLE_LIGHT)
        .recolored(crate::palette::COAL, PEBBLE_DARK)
        .recolored(SAND, DUNE_TROUGH)
        .recolored(SAND_LIGHT, DUNE)
}

/// Moss grown over a prop: every pixel open to the sky turns to moss, now
/// and then the one below it too, and its stone darkens with the damp.
fn mossed_over(prop: &Canvas, seed: u32) -> Canvas {
    let mut out = prop
        .recolored(PEBBLE_DARK, DAMP_STONE)
        .recolored(PEBBLE, PEBBLE_DARK)
        .recolored(PEBBLE_LIGHT, PEBBLE)
        .recolored(PEBBLE_TOP, PEBBLE_LIGHT)
        .recolored(MEADOW_LIGHT, LEAF)
        .recolored(LEAF, LEAF_DEEP);
    let is_body = |x: i32, y: i32| prop.get(x, y)[3] > 0;
    for y in 0..prop.height() as i32 {
        for x in 0..prop.width() as i32 {
            if is_body(x, y) && !is_body(x, y - 1) {
                out.set(x, y, LEAF);
                if is_body(x, y + 1) && hash(x as u32, y as u32, seed).is_multiple_of(2) {
                    out.set(x, y + 1, LEAF_DEEP);
                }
            }
        }
    }
    out
}

/// Stone soaked dark in the marsh.
const DAMP_STONE: Rgba = crate::canvas::rgb(0x3c3d4c);
/// The line the bog water left on a sunken stone.
const WATERLINE: Rgba = crate::canvas::rgb(0x4d5a52);

/// One of Sazkara's drowned trees (16x32): a dark, leaning trunk standing
/// in black water, bare branches, and on the willow long strands of weed
/// hanging down.
fn drowned_tree(willow: bool) -> Canvas {
    let mut tree = trunk(12).recolored(BARK_DARK, COAL).recolored(BARK, BARK_DARK).recolored(TAN, BARK);
    let branches: &[((f32, f32), (f32, f32))] = if willow {
        &[
            ((8.0, 13.0), (2.0, 6.0)),
            ((8.0, 12.0), (14.0, 5.0)),
            ((8.0, 12.0), (8.0, 3.0)),
            ((5.0, 9.0), (3.0, 3.0)),
        ]
    } else {
        &[
            ((8.0, 16.0), (2.0, 9.0)),
            ((8.0, 13.0), (13.0, 7.0)),
            ((8.0, 12.0), (9.0, 4.0)),
            ((12.0, 9.0), (14.0, 6.0)),
        ]
    };
    for &(from, to) in branches {
        tree.line(from, to, 1.0, BARK_DARK);
    }
    if willow {
        // Weed hangs from the crown in strands of uneven length.
        for (x, top, len) in [(2, 6, 12), (4, 4, 9), (6, 4, 14), (10, 4, 11), (12, 5, 15), (14, 5, 8)] {
            for y in top..top + len {
                let color = if (y + x) % 3 == 0 { GREEN } else { GREEN_DEEP };
                tree.set(x, y, color);
            }
        }
    }
    tree = tree.outlined(OUTLINE);
    // The foot spreads into dark, wet roots that grip the bog; the bog
    // itself is the ground's to draw.
    for x in 4..12 {
        tree.set(x, 30, COAL);
    }
    for x in [3, 4, 6, 9, 11, 12] {
        tree.set(x, 31, BARK_DARK);
    }
    tree
}

/// Sazkara's trees: a drowned willow hung with weed and a bare snag.
pub fn drowned_tree_sheet() -> Vec<Canvas> {
    vec![drowned_tree(true), drowned_tree(false)]
}

/// Sazkara's rocks: the woods' rocks dark with damp and grown over with
/// moss.
pub fn marsh_rock() -> Vec<Canvas> {
    rock().iter().map(|rock| mossed_over(rock, 5)).collect()
}

/// Sazkara's ruins: the woods' broken pillar, mossed over, its lower
/// part stained dark where the bog water stood.
pub fn sunken_ruin() -> Vec<Canvas> {
    ruin()
        .iter()
        .map(|ruin| {
            let mut sunk = mossed_over(ruin, 7);
            for y in 19..23 {
                for x in 0..16 {
                    if sunk.get(x, y)[3] > 0 {
                        sunk.set(x, y, if y == 19 { WATERLINE } else { DAMP_STONE });
                    }
                }
            }
            sunk
        })
        .collect()
}

/// Burnt over: a prop's stone goes black (basalt and soot), its green
/// burns away to ash, and here and there an ember still glows in it.
fn burnt(prop: &Canvas, seed: u32) -> Canvas {
    let mut out = prop
        .recolored(PEBBLE_DARK, COAL)
        .recolored(PEBBLE, STONE_DARK)
        .recolored(PEBBLE_LIGHT, STONE)
        .recolored(PEBBLE_TOP, STONE_LIGHT)
        .recolored(MEADOW_LIGHT, STONE)
        .recolored(LEAF, STONE_DARK);
    for y in 0..prop.height() as i32 {
        for x in 0..prop.width() as i32 {
            let color = out.get(x, y);
            if color == COAL && hash(x as u32, y as u32, seed).is_multiple_of(9) {
                out.set(x, y, if hash(y as u32, x as u32, seed).is_multiple_of(2) { RED } else { ORANGE });
            }
        }
    }
    out
}

/// One of Kulzar's charred trees (16x32): a black trunk, its bark split
/// by glowing cracks, and bare, burnt branches; the snag still smoulders
/// at its tips.
fn charred_tree(snag: bool) -> Canvas {
    let mut tree = trunk(if snag { 14 } else { 10 })
        .recolored(TRUNK_DARK, COAL)
        .recolored(TRUNK, STONE_DARK)
        .recolored(TRUNK_LIGHT, MAROON);
    let branches: &[((f32, f32), (f32, f32))] = if snag {
        &[((8.0, 16.0), (3.0, 10.0)), ((8.0, 15.0), (13.0, 9.0)), ((8.0, 14.0), (9.0, 6.0))]
    } else {
        &[
            ((8.0, 14.0), (2.0, 7.0)),
            ((8.0, 12.0), (14.0, 6.0)),
            ((8.0, 11.0), (7.0, 2.0)),
            ((4.0, 10.0), (2.0, 4.0)),
            ((12.0, 9.0), (13.0, 3.0)),
        ]
    };
    for &(from, to) in branches {
        tree.line(from, to, 1.0, COAL);
    }
    let tips: &[(i32, i32)] = if snag { &[(3, 10), (13, 9), (9, 6)] } else { &[(7, 2), (13, 3)] };
    for &(x, y) in tips {
        tree.set(x, y, ORANGE);
    }
    // Embers glow in the cracks of the trunk.
    for y in [18, 23, 27] {
        tree.set(7, y, RED);
    }
    tree
}

/// Kulzar's trees: a burnt tree with its crown of bare branches, and a
/// smouldering snag.
pub fn charred_tree_sheet() -> Vec<Canvas> {
    vec![charred_tree(false), charred_tree(true)]
}

/// Kulzar's rocks: the woods' rocks in black basalt, embers glowing in
/// their cracks.
pub fn basalt_rock() -> Vec<Canvas> {
    rock().iter().map(|rock| burnt(rock, 11)).collect()
}

/// Kulzar's ruins: the woods' broken pillar, burnt black, standing in a
/// pool of glowing cinders.
pub fn ashen_ruin() -> Vec<Canvas> {
    ruin()
        .iter()
        .map(|ruin| {
            let mut ashen = burnt(ruin, 13);
            for x in 0..16 {
                if ashen.get(x, 22)[3] > 0 {
                    ashen.set(x, 22, if x % 3 == 0 { GOLD } else { ORANGE });
                }
            }
            ashen
        })
        .collect()
}

/// An achievement's badge: a gold medal, lit from the top-left, hanging
/// from a red ribbon. One frame; the UI tints it while locked.
pub fn badge() -> Vec<Canvas> {
    vec![outlined_art(&[
        "............",
        "...rR..Rr...",
        "....rRRr....",
        "....yyyy....",
        "...yYYYYy...",
        "..yYYwYYYy..",
        "..yYwYYYOy..",
        "..yYYYYOOy..",
        "..yYYYOOOy..",
        "...yOOOOy...",
        "....yyyy....",
        "............",
    ])]
}

/// The chest a slain boss leaves (12x12, three frames): an iron-bound
/// chest of dark wood with a gold lock, its lid's seam glowing with embers
/// that pulse brighter and dimmer.
pub fn boss_chest() -> Vec<Canvas> {
    let rows = |seam: &str| -> Vec<String> {
        vec![
            "............".to_string(),
            "............".to_string(),
            "..bBBBBBBb..".to_string(),
            ".bBtBBBBtBb.".to_string(),
            ".b4BBBBBB4b.".to_string(),
            seam.to_string(),
            ".b4BByyBB4b.".to_string(),
            ".bBBBYyBBBb.".to_string(),
            ".b4BBBBBB4b.".to_string(),
            ".bbbbbbbbbb.".to_string(),
            "..1......1..".to_string(),
            "............".to_string(),
        ]
    };
    [".44OOOOOO44.", ".44OyOOyO44.", ".44yYyyYy44."]
        .iter()
        .map(|seam| {
            let frame = rows(seam);
            let refs: Vec<&str> = frame.iter().map(String::as_str).collect();
            outlined_art(&refs)
        })
        .collect()
}

/// A lore scroll (#548): rolled parchment under a red ribbon, its two knobs
/// showing. Four frames: rest, then a gleam running along it.
pub fn lore_scroll() -> Vec<Canvas> {
    ["SSSrRSSS", "wYSrRSSS", "SSYrRwSS", "SSSrRYwS"]
        .iter()
        .map(|top| {
            let top = format!(".B{top}B.");
            outlined_art(&[
                "............",
                "............",
                "............",
                &top,
                "BtSSSrRSSStB",
                "BtSSSrRSSStB",
                ".BsssmrsssB.",
                "....rr.r....",
                "....r...r...",
                "............",
                "............",
                "............",
            ])
        })
        .collect()
}

/// The run's relic: an ember crystal on a stone plinth, glinting as it
/// waits to be taken. Four frames: rest, a glint top-right, the crystal's
/// heart flaring, a glint lower-left.
pub fn relic() -> Vec<Canvas> {
    let rest = outlined_art(&[
        "............",
        "............",
        ".....YY.....",
        "....yYwy....",
        "....OyYy....",
        "....OyyO....",
        "....rOOr....",
        ".....rr.....",
        "...334432...",
        "...322221...",
        "....1111....",
        "............",
    ]);
    let mut glint_high = rest.clone();
    for (x, y, color) in [(9, 1, WHITE), (8, 1, GOLD), (10, 1, GOLD), (9, 0, GOLD), (9, 2, GOLD)] {
        glint_high.set(x, y, color);
    }
    let mut flare = rest.clone();
    for (x, y) in [(5, 4), (6, 4), (5, 5), (6, 5)] {
        flare.set(x, y, CREAM);
    }
    flare.set(6, 3, WHITE);
    let mut glint_low = rest.clone();
    for (x, y, color) in [(2, 5, WHITE), (1, 5, GOLD), (2, 4, GOLD), (2, 6, GOLD)] {
        glint_low.set(x, y, color);
    }
    vec![rest, glint_high, flare, glint_low]
}
