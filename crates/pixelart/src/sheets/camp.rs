//! The Hearth camp (#424): its people and what stands beside each of them.
//!
//! The people are 16x16 like the heroes, told apart by the shape of their
//! head and what they hold: the Smith, bald and broad, with a hammer; the
//! Quartermaster under a fur cap, a ledger in hand; the Alchemist in a tall
//! green hat, stirring; the Tailor, a rose headscarf and a bolt of cloth; the
//! Chronicler, white-bearded over an open book; the Storyteller, blue-capped,
//! playing a lute; and the Dragon keeper, in a horned hood, holding up a
//! fish. Each idles at their work and, spoken to,
//! gestures while they talk. Like all that stands in
//! the world they have no dark outline: their own shades end them (#434).

use crate::canvas::{Canvas, Rgba, rgb};
use crate::palette::{
    BARK, BARK_DARK, COAL, CREAM, GOLD, GREEN, MAROON, ORANGE, RED, SAND, SAND_LIGHT, SKY, STONE, STONE_DARK,
    STONE_LIGHT, TAN, VIOLET, WHITE, art, art_keyed,
};

/// A violet lighter than the shared palette's, for the Chronicler's lit side.
const VIOLET_LIGHT: Rgba = rgb(0xbd7ccc);

/// Something laid over a body: its art, and where its top left corner goes.
type Part<'a> = (&'a [&'a str], i32, i32);

/// One frame: a body with `parts` (an arm, what it holds, a mouth) over it.
/// Like the heroes, each body is lit from the left: a light, a middle and a
/// dark tone across it, with the face and the belt on the heroes' rows.
fn figure(body: &[&str; 16], parts: &[Part]) -> Canvas {
    let key = [('V', VIOLET_LIGHT)];
    let mut c = art_keyed(body, &key);
    for (rows, x, y) in parts {
        c.blit(&art_keyed(rows, &key), *x, *y);
    }
    c
}

/// An open mouth, on the row under the eyes.
const MOUTH: Part = (&["mm"], 7, 5);
/// Eyes turned to one side: both a pixel over, laid over the face's own.
const GLANCE: Part = (&["offoff"], 5, 4);

/// The Smith: bald, a great brown beard, a leather apron over a red shirt.
const SMITH: [&str; 16] = [
    "................",
    ".....ffffff.....",
    "....ffffffff....",
    "....ffffffff....",
    "....Bfoffofb....",
    "....tBffffBb....",
    "....tBBBBBBb....",
    "...RtBBBBBbbm...",
    "..RRrtBBBbrrm...",
    "..RRtttBBBrrm...",
    "..RrtttBBBrm....",
    "..ffbbbyybbb....",
    "...rtttBBBBr....",
    "....tttBBBB.....",
    "....bbb.bbb.....",
    "................",
];

/// He weighs his hammer, up and down.
pub fn smith_idle() -> Vec<Canvas> {
    let low: Part = (&["rm...", "ffBB4", "...44", "...32"], 11, 9);
    let high: Part = (&["443", "432", ".B.", ".B.", "ff.", "rm.", "m.."], 12, 3);
    [low, low, high, low].iter().map(|&arm| figure(&SMITH, &[arm])).collect()
}

pub fn smith_talk() -> Vec<Canvas> {
    let mouth: Part = (&["mm"], 7, 6);
    vec![
        figure(&SMITH, &[mouth, (&["..f", ".ff", "rm.", "m.."], 12, 6)]),
        figure(&SMITH, &[(&["rrff", "mm.."], 12, 8)]),
    ]
}

/// The Quartermaster: a fur cap, a black moustache and a blue coat, going
/// through a ledger.
const QUARTERMASTER: [&str; 16] = [
    "................",
    ".....tBtBtb.....",
    "....tBtBtBbb....",
    "....BbBbBbbb....",
    "....kfoffofk....",
    "....ffkkkkff....",
    ".....ffffff.....",
    "...tttByBbbb....",
    "..UUUuuyuunnn...",
    "..UUUuuyuunnn...",
    "..UUuuuyuunn....",
    "..ffbbbyybbb....",
    "...UUuuyuunn....",
    "...UUuu.unnn....",
    "....bbb.bbb.....",
    "................",
];

pub fn quartermaster_idle() -> Vec<Canvas> {
    let reads: Part = (&["BSSSbSSsb", "BS3SbS3sb", "fS3SbS3sf", "BBBBbBBBb"], 5, 8);
    let turns: Part = (&["BSSSSs.sb", "BS3SSS3sb", "fS3SbS3sf", "BBBBbBBBb"], 5, 8);
    vec![
        figure(&QUARTERMASTER, &[reads]),
        figure(&QUARTERMASTER, &[reads]),
        figure(&QUARTERMASTER, &[turns, GLANCE]),
        figure(&QUARTERMASTER, &[reads]),
    ]
}

pub fn quartermaster_talk() -> Vec<Canvas> {
    let ledger: Part = (&["BSSb", "BS3b", "fSSb", "BBBb"], 1, 9);
    vec![
        figure(&QUARTERMASTER, &[ledger, (&["mm"], 7, 6), (&["..f", ".ff", "un.", "n.."], 12, 6)]),
        figure(&QUARTERMASTER, &[ledger, (&["unff", "nn.."], 12, 8)]),
    ]
}

/// The Alchemist: a tall green hat, a grey plait and a long green robe,
/// stirring with a ladle. The greens turn to jade in the world.
const ALCHEMIST: [&str; 16] = [
    "......lG........",
    ".....lGGg.......",
    ".....lGGGg......",
    "....yyyyyyyO....",
    "...llGGGGGGgg...",
    "....3foffof2....",
    "....3ffffff2....",
    "....33ffff2.....",
    "...3llGGGGgg....",
    "..l3lGGLGGggg...",
    "..l3GGGGGGgg....",
    "..ffbbbyybbb....",
    "...lGGGLGGgg....",
    "..llGGGGGGggg...",
    "..llGGGLGGggg...",
    "................",
];

pub fn alchemist_idle() -> Vec<Canvas> {
    vec![
        figure(&ALCHEMIST, &[(&["gff.", "..B.", "..B.", "...B", "...B", "..44"], 11, 9)]),
        figure(&ALCHEMIST, &[(&["ggff", "...B", "..B.", "..B.", ".B..", "44.."], 11, 9)]),
    ]
}

pub fn alchemist_talk() -> Vec<Canvas> {
    let flask: &[&str] = &["..i.", "..i.", ".RRr", ".Rrr", "gff.", "g..."];
    vec![figure(&ALCHEMIST, &[(&["mm"], 7, 6), (flask, 11, 4)]), figure(&ALCHEMIST, &[(flask, 11, 5)])]
}

/// The Tailor: a coral headscarf over dark hair, a cream dress with a red
/// sash, and a bolt of blue cloth over her arm.
const TAILOR: [&str; 16] = [
    "................",
    ".....RRRrrr.....",
    "....RRRRrrrm....",
    "....RRyRryrm....",
    "....kfoffofm....",
    "....kffffffm....",
    ".....kffffk.....",
    "....SSffffs.....",
    "...SSSSSSsst....",
    "..SSSSSSSssst...",
    "..SSSSSSSsst....",
    "..ffrrrrrrmm....",
    "...SSSSSSsst....",
    "..SSSSSSSssst...",
    "..RRRRrrrrmmm...",
    "................",
];

pub fn tailor_idle() -> Vec<Canvas> {
    let cloth: &[&str] = &["UUuun", "UiUun", "UUuin", "UiUun", "UUuun"];
    let holds = figure(&TAILOR, &[(cloth, 10, 9), (&["ff"], 9, 11)]);
    let eyes = figure(&TAILOR, &[(cloth, 10, 8), (&["ff"], 9, 10)]);
    vec![holds.clone(), holds.clone(), eyes, holds]
}

pub fn tailor_talk() -> Vec<Canvas> {
    let cloth: Part = (&["UUun", "UiUn", "UUun", "UiUn"], 0, 9);
    let hand: Part = (&["ff"], 2, 11);
    vec![
        figure(&TAILOR, &[cloth, hand, MOUTH, (&["..f", ".ff", "st.", "t.."], 12, 6)]),
        figure(&TAILOR, &[cloth, hand, (&["stff", "tt.."], 12, 8)]),
    ]
}

/// The Chronicler: a round violet cap, a white beard to his belt and a
/// violet robe, writing in an open book.
const CHRONICLER: [&str; 16] = [
    "................",
    ".....VPPPPp.....",
    "....VyPPyPyp....",
    "....VPPPPPpp....",
    "....wfoffof3....",
    "....wwffff43....",
    "....wwwwww43....",
    "...VPwwww43p....",
    "..VVPwwww4ppp...",
    "..VVPwwww4ppp...",
    "..VPPPww4Ppp....",
    "..ffyyyyyyOp....",
    "...VPPPPPPpp....",
    "..VVPPPPPPppp...",
    "..VVPPPPPPppp...",
    "................",
];

pub fn chronicler_idle() -> Vec<Canvas> {
    let book: Part = (&["SSSbSSs", "S3SbS3s", "BBBbBBb"], 8, 11);
    let writes = figure(&CHRONICLER, &[book, (&["..ww", "pw3.", "ff.."], 11, 8)]);
    let thinks = figure(&CHRONICLER, &[book, GLANCE, (&["..w", ".w3", "ff.", "pp.", "p.."], 12, 5)]);
    vec![writes.clone(), writes.clone(), thinks, writes]
}

pub fn chronicler_talk() -> Vec<Canvas> {
    let book: Part = (&["BBBb", "BSyb", "fySb", "BBBb"], 1, 9);
    vec![
        figure(&CHRONICLER, &[book, (&["mm"], 7, 5), (&["..f", ".ff", "Pp.", "p.."], 12, 6)]),
        figure(&CHRONICLER, &[book, (&["Ppff", "pp.."], 12, 8)]),
    ]
}

/// The Storyteller (#548): a blue cap with a red feather, a brown beard and
/// a long blue coat, playing a lute.
const STORYTELLER: [&str; 16] = [
    "................",
    "......UUUUu..R..",
    ".....UUuuuunRr..",
    "....UUuuuuuun...",
    "....BfoffofB....",
    "....bffffffb....",
    "....bBBBBBBb....",
    "...UuBBBBbun....",
    "..UUutBBbuunn...",
    "..UUuuuuuuunn...",
    "..UUuuuuuuun....",
    "..UuuyyyyOnn....",
    "...Uuuuuuunn....",
    "..UUuuuuuuunn...",
    "..UUuuuuuuunn...",
    "................",
];
/// The lute across the lap, its neck up to the right.
const LUTE: Part = (
    &["........bk", ".......bb.", "..tt..fbf.", ".tsst.b...", "tskktb....", "tsskb.....", ".tttb....."],
    3,
    7,
);

pub fn storyteller_idle() -> Vec<Canvas> {
    let down: Part = (&["ff", ".f"], 5, 11);
    let up: Part = (&["ff", "f."], 6, 9);
    vec![
        figure(&STORYTELLER, &[LUTE, up]),
        figure(&STORYTELLER, &[LUTE, down]),
        figure(&STORYTELLER, &[GLANCE, LUTE, up]),
        figure(&STORYTELLER, &[GLANCE, LUTE, down]),
    ]
}

pub fn storyteller_talk() -> Vec<Canvas> {
    let raised: Part = (&["f..", "ff.", ".Uu", "..u"], 1, 6);
    vec![figure(&STORYTELLER, &[LUTE, MOUTH, raised]), figure(&STORYTELLER, &[LUTE, (&["ff"], 6, 10)])]
}

/// The Dragon keeper: a scaled orange hood with two horns, a scarred leather
/// coat and one big glove, tempting the dragons with a fish.
const KEEPER: [&str; 16] = [
    "...S........s...",
    "...SSyOOOOss....",
    "....yOOOOOrr....",
    "....yOrOOrOr....",
    "....Ofoffofr....",
    "....Offffffr....",
    ".....Offffr.....",
    "...tBOOOOrrb....",
    "..ttBBOOrBbbb...",
    "..ttBBtBBbbbb...",
    "..tBBBtBBbbb....",
    "..ffrrryyrrr....",
    "...tBBBBBbbb....",
    "...ttBB.Bbbb....",
    "....111.111.....",
    "................",
];

pub fn keeper_idle() -> Vec<Canvas> {
    let low: Part = (&["b22.", ".21.", ".UU.", "UiUu", ".UU.", ".uu.", "U..u"], 12, 8);
    let high: Part = (&["U..u", ".uu.", ".UU.", "UiUu", ".UU.", ".22.", "b21.", "b..."], 12, 1);
    [low, low, high, high].iter().map(|&arm| figure(&KEEPER, &[arm])).collect()
}

pub fn keeper_talk() -> Vec<Canvas> {
    vec![
        figure(&KEEPER, &[MOUTH, (&[".22", ".21", "bb.", "b.."], 12, 5)]),
        figure(&KEEPER, &[(&["b22", "b21"], 12, 8)]),
    ]
}

/// 32x32 great camp fire: a ring of stones, crossed logs and a tall flame.
/// Four frames.
pub fn fire() -> Vec<Canvas> {
    // How far the flame's tip and its two side tongues lean and rise.
    const FLICKER: [(f32, f32, f32, f32); 4] =
        [(0.0, 0.0, 0.0, 2.0), (1.5, 1.0, 2.0, 0.0), (0.5, 2.0, 1.0, 1.0), (-1.5, 0.5, 0.0, 3.0)];
    FLICKER
        .iter()
        .map(|&(lean, drop, left, right)| {
            let mut c = Canvas::new(32, 32);
            // The far stones, the logs, the flame, then the near stones.
            for (x, y) in [(6.0, 23.5), (11.0, 22.0), (16.0, 21.5), (21.0, 22.0), (26.0, 23.5)] {
                stone(&mut c, x, y, 2.4);
            }
            c.line((7.0, 27.0), (23.0, 21.0), 3.0, BARK_DARK);
            c.line((25.0, 27.0), (9.0, 21.0), 3.0, BARK);
            let tongue = |c: &mut Canvas, x: f32, top: f32, wide: f32, lean: f32, color: Rgba| {
                c.polygon(
                    &[
                        (x - wide, 23.0),
                        (x - wide * 0.8, 17.0 + top * 0.3),
                        (x + lean, top),
                        (x + wide * 0.9, 17.0 + top * 0.3),
                        (x + wide, 23.0),
                        (x, 26.0),
                    ],
                    color,
                );
            };
            tongue(&mut c, 11.5, 11.0 + left, 4.0, -1.0, RED);
            tongue(&mut c, 20.5, 11.0 + right, 4.0, 1.0, RED);
            tongue(&mut c, 16.0, 2.0 + drop, 7.0, lean, RED);
            tongue(&mut c, 12.5, 14.0 + left, 3.0, -0.5, ORANGE);
            tongue(&mut c, 19.5, 14.0 + right, 3.0, 0.5, ORANGE);
            tongue(&mut c, 16.0, 6.0 + drop, 5.0, lean, ORANGE);
            tongue(&mut c, 16.0, 11.0 + drop, 3.4, lean * 0.6, GOLD);
            tongue(&mut c, 16.0, 16.0 + drop * 0.5, 2.2, lean * 0.3, CREAM);
            c.line((9.0, 28.0), (22.0, 24.0), 2.0, BARK_DARK);
            for (x, y) in [(5.0, 26.0), (9.0, 28.0), (14.0, 29.0), (19.0, 29.0), (23.5, 28.0), (27.0, 26.0)] {
                stone(&mut c, x, y, 2.6);
            }
            c
        })
        .collect()
}

fn stone(c: &mut Canvas, x: f32, y: f32, r: f32) {
    c.disc(x, y, r, STONE_DARK);
    c.disc(x - 0.3, y - 0.5, r - 0.7, STONE);
    c.disc(x - 0.8, y - 1.0, r - 1.6, STONE_LIGHT);
}

/// 16x16 anvil on its stump, a blade across it: cold, then glowing in the
/// colour of the Forge's branches (the Blade's red, the Hearth's green, the
/// Ember's gold). Four frames.
pub fn anvil() -> Vec<Canvas> {
    let rows = [
        "................",
        "................",
        "................",
        "................",
        "...eeeeeeeeeEb..",
        ".4444444444444..",
        ".3333333333332..",
        "..322222222......",
        "....32222.......",
        "....32221.......",
        "...3322221......",
        "...BBBBBBB......",
        "...tBtBtBb......",
        "...tBtBtBb......",
        "...bBbBbBb......",
        "................",
    ];
    let rows: Vec<String> = rows.iter().map(|row| row.chars().take(16).collect()).collect();
    [("4", "w"), ("R", "Y"), ("L", "Y"), ("y", "Y")]
        .iter()
        .map(|(edge, tip)| {
            let rows: Vec<String> = rows.iter().map(|row| row.replace('e', edge).replace('E', tip)).collect();
            art(&rows.iter().map(String::as_str).collect::<Vec<_>>())
        })
        .collect()
}

/// 32x20 trestle table with a cloth over it, where the gear worn lies.
pub fn rack() -> Vec<Canvas> {
    let mut c = Canvas::new(32, 20);
    c.fill_rect(3, 9, 3, 9, BARK_DARK);
    c.fill_rect(26, 9, 3, 9, BARK_DARK);
    c.fill_rect(1, 5, 30, 4, BARK);
    c.fill_rect(1, 5, 30, 1, TAN);
    // The cloth: red, a gold hem, a zigzag down its front.
    c.fill_rect(5, 4, 22, 9, RED);
    c.fill_rect(5, 4, 22, 1, SAND_LIGHT);
    c.fill_rect(5, 12, 22, 1, GOLD);
    for x in 5..27 {
        c.set(x, if x % 4 < 2 { 9 + x % 4 } else { 12 - x % 4 }, SAND);
        if x % 2 == 0 {
            c.set(x, 13, GOLD);
        }
    }
    c.fill_rect(5, 5, 1, 7, MAROON);
    c.fill_rect(26, 5, 1, 7, MAROON);
    vec![c]
}

/// 20x20 cauldron over embers, bubbling. Three frames.
pub fn cauldron() -> Vec<Canvas> {
    const BUBBLES: [[(i32, i32); 3]; 3] =
        [[(7, 5), (12, 4), (10, 2)], [(8, 4), (13, 5), (6, 2)], [(11, 5), (7, 3), (13, 1)]];
    const BREW: Rgba = rgb(0x98d660);
    const BREW_LIGHT: Rgba = rgb(0xcff257);
    BUBBLES
        .iter()
        .enumerate()
        .map(|(frame, bubbles)| {
            let mut c = Canvas::new(20, 20);
            for (i, x) in (4..16).step_by(2).enumerate() {
                c.fill_rect(
                    x,
                    16 - ((i + frame) % 3) as i32,
                    2,
                    3,
                    if (i + frame) % 2 == 0 { ORANGE } else { GOLD },
                );
            }
            c.line((3.0, 18.0), (16.0, 17.0), 1.5, BARK_DARK);
            c.disc(10.0, 11.0, 6.6, COAL);
            c.disc(9.0, 10.5, 4.6, STONE_DARK);
            c.ellipse(10.0, 6.5, 7.0, 2.2, STONE);
            c.ellipse(10.0, 6.5, 5.6, 1.5, BREW);
            for &(x, y) in bubbles {
                c.set(x, y, BREW_LIGHT);
                c.set(x + 1, y, BREW);
            }
            c.fill_rect(4, 9, 1, 3, STONE_LIGHT);
            c
        })
        .collect()
}

/// 28x16 dye vats: three tubs of coloured water, blue, rose and gold.
pub fn vats() -> Vec<Canvas> {
    let mut c = Canvas::new(28, 16);
    for (x, dye) in [(5.5, SKY), (22.5, GOLD), (14.0, rgb(0xd85c86))] {
        let front = if x == 14.0 { 2.0 } else { 0.0 };
        c.fill_rect((x - 4.0) as i32, 4 + front as i32, 9, 7, BARK);
        c.ellipse(x + 0.5, 11.0 + front, 4.5, 1.8, BARK);
        c.fill_rect((x - 4.0) as i32, 7 + front as i32, 9, 1, STONE);
        for plank in [-2, 1, 4] {
            c.fill_rect(x as i32 + plank, 5 + front as i32, 1, 6, BARK_DARK);
        }
        c.ellipse(x + 0.5, 4.5 + front, 4.5, 2.0, TAN);
        c.ellipse(x + 0.5, 4.5 + front, 3.4, 1.2, dye);
    }
    vec![c]
}

/// 16x20 lectern: a stand of dark wood with a great open book and a candle.
/// Two frames: the candle flickers.
pub fn lectern() -> Vec<Canvas> {
    let flames = [["............y...", "............Y..."], ["............Y...", "............O..."]];
    flames
        .iter()
        .map(|flame| {
            let stand = [
                "............w...",
                "...SSSS.SSSSw...",
                "..SkkSStSkkSS...",
                "..SSSSStSSSSS...",
                "..SkkkStSkkkS...",
                ".rrrrrrrrrrrrr..",
                "..BBBBBBBBBBB...",
                "...bbbbbbbbb....",
                "......BBb.......",
                "......BBb.......",
                "......BBb.......",
                "......BBb.......",
                "......BBb.......",
                ".....BBBbb......",
                "...BBBBBBbbb....",
            ];
            let blank = "................";
            let rows: Vec<&str> = [blank]
                .iter()
                .chain(flame)
                .chain(stand.iter())
                .chain([blank, blank].iter())
                .copied()
                .collect();
            art(&rows)
        })
        .collect()
}

/// 24x24 dragons' roost: a perch of old wood over a nest of straw with two
/// eggs.
pub fn roost() -> Vec<Canvas> {
    let mut c = Canvas::new(24, 24);
    c.fill_rect(4, 5, 2, 16, BARK_DARK);
    c.fill_rect(18, 5, 2, 16, BARK_DARK);
    c.fill_rect(1, 4, 22, 3, BARK);
    c.fill_rect(1, 4, 22, 1, TAN);
    for x in [7, 11, 15] {
        c.fill_rect(x, 6, 1, 2, BARK_DARK);
    }
    c.ellipse(9.0, 14.5, 2.8, 3.8, ORANGE);
    c.ellipse(8.3, 13.5, 1.2, 1.8, GOLD);
    c.ellipse(15.0, 15.0, 2.6, 3.4, SKY);
    c.ellipse(14.4, 14.0, 1.0, 1.6, WHITE);
    c.ellipse(12.0, 19.0, 9.0, 3.0, SAND);
    c.ellipse(12.0, 20.0, 8.0, 2.0, TAN);
    for x in (4..21).step_by(3) {
        c.line((x as f32, 17.0), (x as f32 + 2.0, 20.0), 1.0, SAND_LIGHT);
    }
    vec![c]
}

/// 16x20 signpost: a pointed board on a post, its arm to the right.
pub fn sign() -> Vec<Canvas> {
    let mut c = Canvas::new(16, 20);
    c.fill_rect(6, 2, 3, 17, BARK);
    c.fill_rect(8, 2, 1, 17, BARK_DARK);
    c.polygon(&[(1.0, 4.0), (12.0, 4.0), (15.5, 7.0), (12.0, 10.0), (1.0, 10.0)], TAN);
    c.fill_rect(1, 4, 11, 1, SAND);
    c.fill_rect(1, 9, 11, 1, BARK);
    c.fill_rect(3, 7, 7, 1, BARK_DARK);
    c.fill_rect(5, 17, 5, 2, STONE);
    c.fill_rect(5, 18, 5, 1, STONE_DARK);
    vec![c]
}

/// 40x32 trader's stall: a striped awning on two poles over a table of
/// bottles, cloth and fruit.
pub fn stall() -> Vec<Canvas> {
    let mut c = Canvas::new(40, 32);
    for x in [3, 35] {
        c.fill_rect(x, 8, 2, 23, BARK_DARK);
    }
    // The shade behind, then the table.
    c.fill_rect(5, 12, 30, 9, BARK_DARK);
    c.fill_rect(4, 20, 32, 3, TAN);
    c.fill_rect(4, 20, 32, 1, SAND);
    c.fill_rect(5, 23, 30, 8, BARK);
    for x in [12, 20, 28] {
        c.fill_rect(x, 23, 1, 8, BARK_DARK);
    }
    // The wares.
    for (x, color) in [(7, RED), (11, SKY), (15, GREEN)] {
        c.fill_rect(x, 17, 3, 3, color);
        c.fill_rect(x + 1, 15, 1, 2, SAND_LIGHT);
    }
    c.fill_rect(20, 17, 6, 3, VIOLET);
    c.fill_rect(20, 17, 6, 1, VIOLET_LIGHT);
    for x in [28, 30, 32] {
        c.ellipse(x as f32 + 0.5, 18.5, 1.3, 1.3, ORANGE);
    }
    // The awning, scalloped along its edge.
    for stripe in 0..10 {
        let (x, color) = (stripe * 4, if stripe % 2 == 0 { RED } else { CREAM });
        c.fill_rect(x, 2, 4, 9, color);
        c.fill_rect(x + 1, 11, 2, 1, color);
    }
    c.fill_rect(0, 2, 40, 1, SAND_LIGHT);
    c.fill_rect(0, 9, 40, 1, MAROON);
    vec![c]
}

/// 20x14 bale of hay, bound twice.
pub fn hay() -> Vec<Canvas> {
    let mut c = Canvas::new(20, 14);
    c.ellipse(10.0, 8.0, 9.0, 5.5, GOLD);
    c.fill_rect(2, 7, 16, 6, SAND);
    c.fill_rect(2, 11, 16, 2, TAN);
    for x in (3..18).step_by(3) {
        c.line((x as f32, 5.0), (x as f32 + 1.0, 11.0), 1.0, SAND_LIGHT);
    }
    for x in [6, 13] {
        c.fill_rect(x, 3, 1, 10, BARK);
    }
    vec![c]
}

/// 40x48 realm gate: a great arch of old stones carved with tamgas that
/// glow. Two frames: the marks pulse.
pub fn gate() -> Vec<Canvas> {
    [GOLD, CREAM]
        .iter()
        .map(|&glow| {
            let mut c = Canvas::new(40, 48);
            // The ring of the arch, block by block, on two pillars.
            for step in 0..=8 {
                let angle = std::f32::consts::PI * step as f32 / 8.0;
                let (x, y) = (20.0 - angle.cos() * 14.5, 18.0 - angle.sin() * 13.5);
                c.disc(x, y, 4.2, STONE_DARK);
                c.disc(x - 0.4, y - 0.6, 3.4, STONE);
                c.disc(x - 1.0, y - 1.4, 1.9, STONE_LIGHT);
            }
            for left in [2, 30] {
                for (i, y) in (18..46).step_by(7).enumerate() {
                    let nudge = (i % 2) as i32;
                    c.fill_rect(left + nudge, y, 8 - nudge, 6, STONE);
                    c.fill_rect(left + nudge, y, 8 - nudge, 1, STONE_LIGHT);
                    c.fill_rect(left + 7, y, 1, 6, STONE_DARK);
                    c.fill_rect(left, y + 6, 8, 1, STONE_DARK);
                }
                c.fill_rect(left - 1, 43, 10, 4, STONE_DARK);
                c.fill_rect(left - 1, 43, 10, 1, STONE);
                // A tamga on each pillar.
                for (x, y) in [(3, 27), (4, 26), (5, 27), (4, 28), (4, 29), (3, 31), (4, 30), (5, 31)] {
                    c.set(left + x, y, glow);
                }
            }
            // The keystone's sun.
            for (x, y) in [(19, 3), (20, 3), (18, 4), (21, 4), (18, 5), (21, 5), (19, 6), (20, 6)] {
                c.set(x, y, glow);
            }
            c
        })
        .collect()
}

/// 24x24 notice board under a little roof, for the daily challenge: a fresh
/// scroll with a red seal, then once today's is played a stamped one. Two
/// frames.
pub fn board() -> Vec<Canvas> {
    [false, true]
        .into_iter()
        .map(|done| {
            let mut c = Canvas::new(24, 24);
            for x in [3, 19] {
                c.fill_rect(x, 6, 2, 17, BARK_DARK);
            }
            c.fill_rect(2, 7, 20, 11, BARK);
            for y in [10, 14] {
                c.fill_rect(2, y, 20, 1, BARK_DARK);
            }
            c.polygon(&[(1.0, 7.0), (5.0, 2.0), (19.0, 2.0), (23.0, 7.0)], MAROON);
            c.fill_rect(5, 2, 14, 1, RED);
            // Old notes either side, today's scroll in the middle.
            c.fill_rect(3, 9, 4, 5, SAND);
            c.fill_rect(17, 10, 4, 5, SAND);
            c.fill_rect(8, 8, 8, 9, SAND_LIGHT);
            c.fill_rect(8, 8, 8, 1, WHITE);
            for y in [10, 12] {
                c.fill_rect(9, y, 6, 1, TAN);
            }
            if done {
                // A green tick across it.
                for (x, y) in [(9, 12), (10, 13), (11, 14), (12, 13), (13, 12), (14, 11), (15, 10)] {
                    c.set(x, y, GREEN);
                    c.set(x, y + 1, GREEN);
                }
            } else {
                c.fill_rect(11, 14, 3, 3, RED);
                c.set(12, 15, GOLD);
            }
            c
        })
        .collect()
}

/// 24x34 light in the realm gate, drawn in greys to be tinted by the realm it
/// leads to. Four frames of slow swirl.
pub fn portal() -> Vec<Canvas> {
    (0..4)
        .map(|frame| {
            let mut c = Canvas::new(24, 34);
            let turn = frame as f32 / 4.0;
            for y in 0..34 {
                for x in 0..24 {
                    let (dx, dy) =
                        ((x as f32 - 11.5) / 11.5, if y < 12 { (y as f32 - 12.0) / 12.0 } else { 0.0 });
                    let edge = (dx * dx + dy * dy).sqrt();
                    if edge >= 1.0 {
                        continue;
                    }
                    let (cx, cy) = (x as f32 - 11.5, (y as f32 - 16.0) * 0.8);
                    let swirl =
                        (cx.hypot(cy) * 0.55 + cy.atan2(cx) * 2.0 - turn * std::f32::consts::TAU).sin();
                    let level =
                        (70.0 + 45.0 * swirl + 90.0 * (1.0 - edge)).clamp(30.0, 230.0) as u8 / 24 * 24;
                    c.set(x, y, [level, level, level, 255]);
                }
            }
            c
        })
        .collect()
}

/// 40x32 yurt: felt walls bound with a red band, a door and a smoke hole.
pub fn yurt() -> Vec<Canvas> {
    const FELT: Rgba = rgb(0xd9cfbd);
    const FELT_SHADE: Rgba = rgb(0xb5a893);
    let mut c = Canvas::new(40, 32);
    c.polygon(&[(2.0, 16.0), (15.0, 4.0), (25.0, 4.0), (38.0, 16.0)], FELT);
    c.polygon(&[(25.0, 4.0), (38.0, 16.0), (29.0, 16.0), (21.0, 4.0)], FELT_SHADE);
    c.fill_rect(3, 16, 34, 13, FELT);
    c.fill_rect(29, 16, 8, 13, FELT_SHADE);
    c.ellipse(20.0, 29.0, 17.0, 2.0, FELT_SHADE);
    // The smoke hole, the ropes and the bands.
    c.fill_rect(16, 2, 8, 3, BARK);
    c.fill_rect(16, 2, 8, 1, TAN);
    for (top, foot) in [(17.0, 9.0), (23.0, 31.0)] {
        c.line((top, 5.0), (foot, 15.0), 1.0, BARK);
    }
    c.fill_rect(3, 16, 34, 3, RED);
    for x in 3..37 {
        c.set(x, 17 + i32::from(x % 4 < 2), GOLD);
    }
    c.fill_rect(3, 26, 34, 1, BARK);
    // The door.
    c.fill_rect(15, 18, 10, 12, BARK_DARK);
    c.fill_rect(16, 19, 8, 11, MAROON);
    c.fill_rect(17, 20, 6, 10, VIOLET);
    c.fill_rect(19, 20, 1, 10, GOLD);
    vec![c]
}

/// 10x26 torch on a post, its head bound in cloth: unlit, or with the flame
/// of `frame` (0 to 3).
pub fn torch(frame: Option<usize>) -> Canvas {
    const POST: [&str; 17] = [
        "..BttB....",
        "..1331....",
        "..BBtB....",
        "..bBBb....",
        "...BB.....",
        "...Bb.....",
        "...BB.....",
        "...tb.....",
        "...BB.....",
        "...Bb.....",
        "...BB.....",
        "...Bb.....",
        "...Bb.....",
        "...tb.....",
        "...Bb.....",
        "..2Bb2....",
        ".122121...",
    ];
    const FLAMES: [[&str; 10]; 4] = [
        [
            "....r.....",
            "....rr....",
            "...rOr....",
            "..rrOO....",
            "..rOOyr...",
            ".rOOyyO...",
            ".rOyYyO...",
            ".rOyYYO...",
            "..OyYy....",
            "...yy.....",
        ],
        [
            "..........",
            "...r......",
            "...rr.....",
            "..rOrr....",
            "..rOOOr...",
            ".rOOyOr...",
            ".rOyyyO...",
            ".rOyYyO...",
            "..OYYy....",
            "...yy.....",
        ],
        [
            "...r......",
            "....r.....",
            "...rr.....",
            "..rOOr....",
            ".rOOOr....",
            ".rOyOOr...",
            ".OyyyOr...",
            ".OyYyOr...",
            "..yYYO....",
            "...yy.....",
        ],
        [
            "..........",
            ".....r....",
            "...rrr....",
            "...rOr....",
            "..rOOrr...",
            ".rOyOO....",
            ".rOyyOr...",
            ".rOYyyO...",
            "..OYYy....",
            "...yy.....",
        ],
    ];
    let mut c = Canvas::new(10, 26);
    c.blit(&art(&POST), 1, 9);
    if let Some(frame) = frame {
        c.blit(&art(&FLAMES[frame % FLAMES.len()]), 1, 0);
    }
    c
}

/// 8x10 potion bottles, one frame for each potion (healing red, shielding
/// blue, swift green, fury orange, magnet violet).
pub fn bottles() -> Vec<Canvas> {
    let rows = [
        "...tt...", "...ii...", "...ii...", "..icci..", ".icYcci.", ".icccci.", ".icccci.", "..iiii..",
        "........",
    ];
    ['r', 'u', 'G', 'O', 'P']
        .iter()
        .map(|&liquid| {
            let blank = "........".to_owned();
            let rows: Vec<String> = std::iter::once(blank)
                .chain(rows.iter().map(|row| row.replace('c', &liquid.to_string())))
                .collect();
            art(&rows.iter().map(String::as_str).collect::<Vec<_>>())
        })
        .collect()
}

/// 32x28 stairs down to the undercity (#549): a stone arch over steps going
/// down into the dark, a lamp either side. Two frames of the lamps' flicker.
pub fn stairs() -> Vec<Canvas> {
    (0..2)
        .map(|frame| {
            let mut c = Canvas::new(32, 28);
            // The arch, lit from the left, its keystone a carved eye.
            c.ellipse(15.5, 11.0, 13.0, 10.5, STONE);
            c.fill_rect(3, 11, 26, 17, STONE);
            c.fill_rect(3, 11, 2, 17, STONE_LIGHT);
            c.fill_rect(27, 11, 2, 17, STONE_DARK);
            for y in [15, 20, 25] {
                c.fill_rect(3, y, 26, 1, STONE_DARK);
            }
            // The way down: the nearest step is the lightest.
            c.ellipse(15.5, 12.0, 8.5, 7.0, COAL);
            c.fill_rect(7, 12, 18, 16, COAL);
            for (y, inset, tread, riser) in [
                (14, 5, NIGHT_STEP, COAL),
                (17, 3, STONE_DARK, NIGHT_STEP),
                (20, 2, STONE, STONE_DARK),
                (24, 0, STONE_LIGHT, STONE),
            ] {
                c.fill_rect(7 + inset, y, 18 - 2 * inset, 1, tread);
                c.fill_rect(7 + inset, y + 1, 18 - 2 * inset, if y > 20 { 3 } else { 2 }, riser);
            }
            c.fill_rect(14, 1, 4, 5, STONE_LIGHT);
            c.fill_rect(15, 3, 2, 1, GOLD);
            for x in [1, 28] {
                c.fill_rect(x, 14, 3, 1, BARK_DARK);
                c.fill_rect(x, 11, 3, 3, ORANGE);
                c.set(x + 1, 12, CREAM);
                c.set(x + 1, 10 - frame, GOLD);
                c.set(x + 1, 10, GOLD);
            }
            c
        })
        .collect()
}

/// The last step to be seen in the dark of the stairs.
const NIGHT_STEP: Rgba = rgb(0x2f2b38);

/// 36x14 foot of a statue: a slab, a block and a wider slab under it.
pub fn plinth() -> Vec<Canvas> {
    let mut c = Canvas::new(36, 14);
    for (x, y, w, h) in [(3, 0, 30, 3), (5, 3, 26, 7), (0, 10, 36, 4)] {
        c.fill_rect(x, y, w, h, STONE);
        c.fill_rect(x, y, w, 1, STONE_LIGHT);
        c.fill_rect(x + w - 2, y + 1, 2, h - 1, STONE_DARK);
    }
    c.fill_rect(5, 3, 26, 1, STONE_DARK);
    vec![c]
}

/// 24x30 cloth hanging over a statue: a rounded top, folds, a ragged hem.
pub fn cloth() -> Vec<Canvas> {
    let mut c = Canvas::new(24, 30);
    c.ellipse(11.5, 8.0, 7.5, 7.5, MAROON);
    c.polygon(&[(4.0, 8.0), (19.0, 8.0), (23.0, 28.0), (1.0, 28.0)], MAROON);
    for (from, to) in [((8.0, 5.0), (5.0, 27.0)), ((13.0, 9.0), (12.0, 27.0))] {
        c.line(from, to, 1.0, RED);
    }
    for (from, to) in [((16.0, 7.0), (19.0, 27.0)), ((10.0, 13.0), (9.0, 27.0))] {
        c.line(from, to, 1.0, CLOTH_SHADE);
    }
    for x in (2..23).step_by(4) {
        c.fill_rect(x, 28, 2, 1, MAROON);
    }
    vec![c]
}

const CLOTH_SHADE: Rgba = rgb(0x551a30);

/// The undercity's stone: its faces, the light along their tops and the dark
/// between them.
const HALL_FACE: [Rgba; 3] = [rgb(0x5a5568), rgb(0x635d72), rgb(0x514c5f)];
const HALL_EDGE: Rgba = rgb(0x7d7690);
const HALL_JOINT: Rgba = rgb(0x322e3d);

/// 48x48 of the undercity's wall: four courses of dark dressed stone, each
/// set half a block over from the last, so it tiles both ways.
pub fn hall_wall() -> Vec<Canvas> {
    let mut c = Canvas::filled(48, 48, HALL_JOINT);
    for course in 0..4 {
        for block in -1..2_i32 {
            let (x, y) = (block * 24 + course % 2 * 12, course * 12);
            // The two halves of a block cut by the edge are one stone.
            let face = HALL_FACE[((block.rem_euclid(2) + course * 2) % 3) as usize];
            c.fill_rect(x, y, 23, 11, face);
            c.fill_rect(x, y, 23, 1, HALL_EDGE);
        }
    }
    vec![c]
}

/// 48x48 gate in the undercity's wall: an arch of dressed stone, barred with
/// iron, then open, the way through it clear.
pub fn hall_gate() -> Vec<Canvas> {
    const CLEAR: Rgba = [0, 0, 0, 0];
    const IRON: Rgba = rgb(0x8a8798);
    const IRON_DARK: Rgba = rgb(0x474455);
    [true, false]
        .into_iter()
        .map(|shut| {
            let mut c = hall_wall().remove(0);
            // The arch round the way through, its keystone a carved eye.
            c.ellipse(23.5, 20.0, 17.0, 16.0, STONE);
            c.fill_rect(7, 20, 34, 28, STONE);
            c.fill_rect(7, 20, 2, 28, STONE_LIGHT);
            c.fill_rect(39, 20, 2, 28, STONE_DARK);
            for y in [26, 33, 40] {
                c.fill_rect(7, y, 34, 1, STONE_DARK);
            }
            let inside = if shut { HALL_JOINT } else { CLEAR };
            for y in 9..48_i32 {
                for x in 12..36_i32 {
                    let (dx, dy) = (x as f32 - 23.5, (y as f32 - 20.0).min(0.0));
                    if dx * dx + dy * dy <= 12.0 * 12.0 {
                        c.set(x, y, inside);
                    }
                }
            }
            c.fill_rect(21, 3, 6, 7, STONE_LIGHT);
            c.fill_rect(23, 5, 2, 2, GOLD);
            if shut {
                for x in [14, 19, 24, 29, 33] {
                    let top = if x == 14 || x == 33 { 14 } else { 10 };
                    c.fill_rect(x, top, 2, 48 - top, IRON);
                    c.fill_rect(x + 1, top, 1, 48 - top, IRON_DARK);
                }
                for y in [20, 34] {
                    c.fill_rect(12, y, 24, 2, IRON);
                    c.fill_rect(12, y + 1, 24, 1, IRON_DARK);
                }
            }
            c
        })
        .collect()
}
