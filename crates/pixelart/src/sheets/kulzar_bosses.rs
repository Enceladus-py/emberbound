//! Kulzar's bosses (#195): Kordag, the Obsidian colossus, and the cracks of
//! lava its slams split; Cinkagan, the Imp lord, and the portals he steps
//! between; Yeltun, the Ash wraith queen, and the gales of ash she sweeps;
//! and the floor of lava Kulhan's true form calls up, with the rings of
//! cool stone that stay safe in it. Kulhan himself is drawn with the other
//! dragons (`dragons::ashen_true`).

use crate::canvas::Canvas;
use crate::palette::{
    COAL, CREAM, GOLD, MAROON, ORANGE, PLUM, RED, STONE, STONE_LIGHT, VIOLET, outlined_art,
};

/// A colour at a given opacity.
fn alpha(color: [u8; 4], a: u8) -> [u8; 4] {
    [color[0], color[1], color[2], a]
}

/// Kordag, the Obsidian colossus (32x32), facing the hero: a hulking
/// giant of black volcanic glass on two thick pillars of legs, its top
/// planes catching the light, shards of obsidian jutting from its
/// shoulders, a small head sunk between them with two ember eyes, a molten
/// core in its chest and veins of lava running from it. Its fists hang at
/// its sides; in its second frame it raises both over its head to slam and
/// its veins and core flare.
pub fn obsidian_colossus() -> Vec<Canvas> {
    const BRACED: [&str; 32] = [
        "................................",
        "................................",
        ".....2....................2.....",
        ".....32..................23.....",
        "....232.3................232....",
        "....23212..............31232....",
        "...1222121....2332....1212221...",
        "...11211.....213312.....11211...",
        ".............1O11O1.............",
        "........23322k1111k.............",
        ".1221.223333223333322.....1221..",
        ".12221333221111223332....12221..",
        ".k122132O111kk1111232.OO.1221k..",
        ".k112121Ok11kpp1k1121.O..1211k..",
        ".k1121111Okkpyyp11111O...1211k..",
        ".k1121k11Okpyyyyp11k1O...1211k..",
        ".k1111k11OOkpOOp111k1O....111k..",
        "..12211k1O111pp1111k1O....1221..",
        ".123321kkO1111111kk1.O...123321.",
        ".1k22k11kOk11OOkkO11..O..1k22k1.",
        ".1kO1k111kkkkOkkkO1......1k1Ok1.",
        "..kkkk..11111O111O........kkkk..",
        ".........1111O111.O.............",
        "........k1221k...k1221k.........",
        "........k1111k...k1111k.........",
        "........k1O11k...k11O1k.........",
        "........k1111k...k1111k.........",
        "........k1111k...k1111k.........",
        "........kkkkkkk..kkkkkkk........",
        "................................",
        "................................",
        "................................",
    ];
    const SLAMMING: [&str; 32] = [
        "................................",
        "................................",
        ".....2....................2.....",
        ".....32..................23.....",
        ".122132.3................231221.",
        "123321212..............312123321",
        "1ky2k12121....2332....12121k2yk1",
        "1k11k111.....213312.....111k11k1",
        ".kkkk........1y11y1........kkkk.",
        ".k1221..23322k1111k.......1221k.",
        ".k1221223333223333322.....1221k.",
        ".k1122333221111223332......211k.",
        ".....232y111kk1111232.yy........",
        ".....121yk11kpp1k1121.y.........",
        ".....1111ykkpyyp11111y..........",
        ".....1k11ykpYYYYp11k1y..........",
        ".....1k11yykpyyp111k1y..........",
        ".....11k1y111pp1111k1y..........",
        "......1kky1111111kk1.y..........",
        "......11kyk11yykky11..y.........",
        ".......11kkkkykkky1.............",
        "........11111y111y..............",
        ".........1111y111.y.............",
        "........k1221k...k1221k.........",
        "........k1111k...k1111k.........",
        "........k1O11k...k11O1k.........",
        "........k1111k...k1111k.........",
        "........k1111k...k1111k.........",
        "........kkkkkkk..kkkkkkk........",
        "................................",
        "................................",
        "................................",
    ];
    vec![outlined_art(&BRACED), outlined_art(&SLAMMING)]
}

/// A crack of lava split in the ground (32x8), running along +x from where
/// the colossus' fist fell: a jagged seam of white-hot lava in a band of
/// orange glow and black crust. It seethes: the glow along it shifts
/// between the two frames.
pub fn lava_crack() -> Vec<Canvas> {
    (0..2_i32)
        .map(|frame| {
            let mut crack = Canvas::new(32, 8);
            for x in 0..32_i32 {
                // The seam wanders up and down as it runs.
                let mid = 3 + [0, 1, 1, 0, -1, -1, 0, 1][(x / 4) as usize % 8];
                let seethe = (x / 3 + frame) % 2 == 0;
                crack.set(x, mid - 2, alpha(COAL, 150));
                crack.set(x, mid - 1, alpha(RED, if seethe { 220 } else { 170 }));
                crack.set(x, mid, alpha(if seethe { CREAM } else { GOLD }, 250));
                crack.set(x, mid + 1, alpha(ORANGE, 230));
                crack.set(x, mid + 2, alpha(MAROON, 150));
            }
            crack
        })
        .collect()
}

/// Cinkagan, the Imp lord (32x32), facing the hero: a fat red imp with a
/// coral pot belly and a gold belt, a wide grin of fangs, great horns
/// sweeping out from under a crown of fire, bat wings spread behind him, an
/// arrow-tipped tail and a gold sceptre crowned with a fire orb. In his
/// second frame he lifts the sceptre, its orb and his crown blaze and his
/// goat legs step.
pub fn imp_lord() -> Vec<Canvas> {
    const BECKONING: [&str; 32] = [
        "................................",
        "................................",
        ".....YY......O.O.O.......YY.....",
        ".....SYY.....OyOyO......YYS.....",
        "......SYYY..yyyyyyy...YYYrOr....",
        ".......SSYYm.mmmmmm.mYYSrOyOr...",
        "k...........mrrrrrrm....OyYyO..k",
        "mk.........mrrrrrrrrm...rOyOr.km",
        "rmk...k....mrykrrkyrm....rOr.kmr",
        "rrmk.km....mrrrrrrrrm....mb.kmrr",
        "Rrrmkmrk...mrkwkwkwrm...krykmrrR",
        ".Rrrmrrmk...mrkkkkrm...kmrbmrrR.",
        ".RrrrmRrmk...mmmmmm...kmrRyrrrR.",
        "..RrrrmRrm.mrrrrrrrrm.mmmmbrrR..",
        "..k.RrmmmmmrrrRRRRrrrmmrmfyR.k..",
        "....k.mrmmrrRRRRRRRRrrmrrmbk....",
        "......kmrmrRRRRRRRRRRrmRmry.....",
        "........mmrRRRRRRRRRRrm...b.....",
        ".........mrRRRRRRRRRRrm...y.....",
        ".........myyyyyOyyyyyym...b.....",
        "..........mrrRRRRRRrrm....y.....",
        "...........mmrrrrrrmm.....b.....",
        "...r.........mmmmmm.......y.....",
        "..rmr.....................b.....",
        "..mmm......mmm...mmm......y.....",
        "....m......mrm...mrm......b.....",
        ".....m...mmmmm...mm.......y.....",
        "......mmmm.mm.....mm......b.....",
        ".......m...kk.....kk......y.....",
        "..........................b.....",
        "................................",
        "................................",
    ];
    const BLAZING: [&str; 32] = [
        "................................",
        "................................",
        ".....YY.....O.y.y.O.....rYO.r...",
        ".....SYY.....yYyYy......YOyO....",
        "......SYYY..yyyyyyy...YYOyYYy...",
        ".......SSYYm.mmmmmm.mYYSSOyO....",
        "k...........mrrrrrrm....r.O.r..k",
        "mk.........mrrrrrrrrm.....b...km",
        "rmk...k....mrykrrkyrm....ky..kmr",
        "rrmk.km....mrrrrrrrrm....mb.kmrr",
        "Rrrmkmrk...mrkwkwkwrm...krykmrrR",
        ".Rrrmrrmk...mrkkkkrm...mmrbmrrR.",
        ".RrrrmRrmk...mmmmmm...krmfyrrrR.",
        "..RrrrmRrm.mrrrrrrrrm.mrrmbrrR..",
        "..k.RrmmmmmrrrRRRRrrrmmRmryR.k..",
        "....k.mrmmrrRRRRRRRRrrmrrRbk....",
        "......kmrmrRRRRRRRRRRrmR.ky.....",
        "........mmrRRRRRRRRRRrm...b.....",
        ".........mrRRRRRRRRRRrm...y.....",
        ".........myyyyyOyyyyyym...b.....",
        "..........mrrRRRRRRrrm....y.....",
        "...........mmrrrrrrmm.....b.....",
        "...r.........mmmmmm.......y.....",
        "..rmr.....................b.....",
        "..mmm......mmm...mmm......y.....",
        "....m......mrm...mrm......b.....",
        ".....m...mmmm.....mm......y.....",
        "......mmmm..mm...mm.......b.....",
        ".......m....kk...kk.............",
        "................................",
        "................................",
        "................................",
    ];
    vec![outlined_art(&BECKONING), outlined_art(&BLAZING)]
}

/// A portal of the Imp lord (16x16) lying on the ground: a ring of violet
/// fire round a hole of dark, its flames turning between the two frames.
pub fn imp_portal() -> Vec<Canvas> {
    (0..2_i32)
        .map(|frame| {
            let mut portal = Canvas::new(16, 16);
            for y in 0..16_i32 {
                for x in 0..16_i32 {
                    let (dx, dy) = (x as f32 - 7.5, y as f32 - 7.5);
                    let distance = (dx * dx + dy * dy).sqrt();
                    let turn =
                        ((dy.atan2(dx) * 3.0 / std::f32::consts::PI).floor() as i32 + frame).rem_euclid(2);
                    let color = if distance < 4.5 {
                        Some(alpha(PLUM, 200))
                    } else if distance < 6.0 {
                        Some(if turn == 0 { alpha(VIOLET, 240) } else { alpha(ORANGE, 230) })
                    } else if distance < 7.5 && turn == 0 {
                        Some(alpha(VIOLET, 140))
                    } else {
                        None
                    };
                    if let Some(color) = color {
                        portal.set(x, y, color);
                    }
                }
            }
            portal
        })
        .collect()
}

/// Yeltun, the Ash wraith queen (32x32), facing the hero: a tall shade
/// in a gown of pale ash that darkens and frays to tatters at its hem,
/// embers drifting up from it, wide ragged sleeves draped from her
/// shoulders to bony hands, a gold clasp at her throat, and under a crown
/// of embers a hood with only dark and two burning eyes in it. In her
/// second frame she raises her arms to call the wind, her hem sways and her
/// eyes flare.
pub fn wraith_queen() -> Vec<Canvas> {
    const HOVERING: [&str; 32] = [
        "................................",
        "............O.y.O...............",
        "...........yOyOyOy..............",
        "...........yyyyyyy..............",
        ".............3443...............",
        "............344443..............",
        "...........34kkkk43.............",
        "...........3kykkyk3.............",
        "...........3kkkkkk3.............",
        "...........34kOOk43.............",
        "........344334kk43..3443........",
        "......3444334344322.334443......",
        "....3344433.43yy322..3344433....",
        "..334443332443Oy3232.233344433..",
        ".3444333221443233232.1223334443.",
        "34433222.143432332342.1.22233443",
        "3w32.21.1.43432332342..1.12.23w3",
        "w3.1..1..4334323323432...1..1.3w",
        "..1......4334323323432.......1..",
        "........433343233234322.........",
        "........43334323323432O.........",
        ".......43333432332343232........",
        ".......43O33432332343232........",
        "......4333334323323432332.......",
        "......2222224222222422221.......",
        ".....222222222222222O22221......",
        ".....2222222O2222222222221......",
        "....21.11111.11111.11111.11.....",
        "....21.11.11.11.11.11.11.11.....",
        ".......1..1..1..1..1..1..1......",
        "................................",
        "................................",
    ];
    const SWEEPING: [&str; 32] = [
        "................................",
        "...........O.y.y.O..............",
        "...........yOyYyOy..............",
        "...........yyyyyyy..............",
        ".............3443...............",
        "............344443..............",
        "...........34kkkk43.............",
        "...........3kYkkYk3.............",
        "..3........3kkkkkk3..........3..",
        "..33....34434kOOk43.3443....33..",
        "..343.34443334kk43..334443.343..",
        "...3443443..4344322...3443443...",
        "....3443332243yy322.22333443....",
        "....3332.21443Oy3232.12.2333....",
        "....2.2.1..443233232...1.2.2....",
        "....1..1..43432332342...1..1....",
        "..........43432332342...........",
        ".........4334323323432..........",
        ".........4334323323432..........",
        "........43334323323432O.........",
        "........433343233234322.........",
        ".......43O33432332343232........",
        ".......43333432332343232........",
        "......4333334323323432332.......",
        "......22222242222224O2221.......",
        ".....2222222O2222222222221......",
        ".....222222222222222222221......",
        "....2.11111.11111.11111.111.....",
        "....2.11.11.11.11.11.11.11......",
        "......1..1..1..1..1..1..1.......",
        "................................",
        "................................",
    ];
    vec![outlined_art(&HOVERING), outlined_art(&SWEEPING)]
}

/// One of the wraith queen's gales (32x8), lying along +x from her: a band
/// of grey ash with burning embers in its heart, its edges ragged and
/// shifting between the two frames.
pub fn ash_gale() -> Vec<Canvas> {
    (0..2_i32)
        .map(|frame| {
            let mut gale = Canvas::new(32, 8);
            for x in 0..32_i32 {
                let ragged = (x / 2 + frame) % 3 == 0;
                for y in 1..7_i32 {
                    let color = match y {
                        3 | 4 if (x + frame * 2) % 5 == 0 => alpha(GOLD, 240),
                        3 | 4 => alpha(ORANGE, 220),
                        2 | 5 => alpha(STONE_LIGHT, 200),
                        _ => alpha(STONE, if ragged { 180 } else { 120 }),
                    };
                    gale.set(x, y, color);
                }
                if ragged {
                    for y in [0, 7] {
                        gale.set(x, y, alpha(STONE, 110));
                    }
                }
            }
            gale
        })
        .collect()
}

/// The floor of lava Kulhan's true form calls up (32x32): molten rock in
/// slow swirls of orange and red, crusting black in places. Laid on the
/// ground and stretched wide; it churns between the two frames.
pub fn lava_flood() -> Vec<Canvas> {
    (0..2_i32)
        .map(|frame| {
            let mut flood = Canvas::new(32, 32);
            for y in 0..32_i32 {
                for x in 0..32_i32 {
                    let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
                    if dx * dx + dy * dy > 16.0 * 16.0 {
                        continue;
                    }
                    let swirl = ((x * 3 + y * 5 + frame * 7) / 6 + (x * y + frame) / 23) % 5;
                    let color = match swirl {
                        0 => alpha(GOLD, 230),
                        1 | 2 => alpha(ORANGE, 220),
                        3 => alpha(RED, 220),
                        _ => alpha(MAROON, 200),
                    };
                    flood.set(x, y, color);
                }
            }
            flood
        })
        .collect()
}

/// A ring of cool stone in the lava floor (16x16): a pale, steady ring that
/// stays safe while the ground round it burns.
pub fn safe_ring() -> Vec<Canvas> {
    let mut ring = Canvas::new(16, 16);
    for y in 0..16_i32 {
        for x in 0..16_i32 {
            let (dx, dy) = (x as f32 - 7.5, y as f32 - 7.5);
            let distance = (dx * dx + dy * dy).sqrt();
            if (6.0..7.6).contains(&distance) {
                ring.set(x, y, alpha(CREAM, 240));
            } else if (5.0..6.0).contains(&distance) {
                ring.set(x, y, alpha(STONE_LIGHT, 160));
            }
        }
    }
    vec![ring]
}
