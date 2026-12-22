//! The Hearth camp (#424): its people and what stands beside each of them.
//!
//! The people are 16x16 like the heroes, told apart by the shape of their
//! head and what they hold: the Smith, bald and broad, with a hammer; the
//! Quartermaster under a fur cap, a ledger in hand; the Alchemist in a tall
//! green hat, stirring; the Tailor, a rose headscarf and a bolt of cloth; the
//! Chronicler, white-bearded over an open book; and the Dragon keeper, in a
//! horned hood, holding up a fish. Each idles at their work and, spoken to,
//! gestures while they talk. The props are outlined like them.

use crate::canvas::{Canvas, Rgba, rgb};
use crate::palette::{
    BARK, BARK_DARK, COAL, CREAM, GOLD, GREEN, MAROON, ORANGE, OUTLINE, RED, SAND, SAND_LIGHT, SKY, STONE,
    STONE_DARK, STONE_LIGHT, TAN, VIOLET, WHITE, art, outlined_art,
};

fn figures(frames: &[[&str; 16]]) -> Vec<Canvas> {
    frames.iter().map(|rows| outlined_art(rows)).collect()
}

/// The Smith: bald, a great brown beard, a leather apron over a red shirt.
/// He weighs his hammer, up and down.
pub fn smith_idle() -> Vec<Canvas> {
    let low = [
        "................",
        ".....ffff.......",
        "....ffffff......",
        "....ffokfok.....",
        "....bfffff......",
        "...bbBBBBBb.....",
        "...rbBBBBBr.....",
        "..rrrBBBBrrr....",
        "..rrttBBttrr....",
        "..rrttttttfB444.",
        "..ffttttttfB343.",
        "...bttttttb.343.",
        "...bbbbybbb.....",
        "...btttttt......",
        "....kkk.kkk.....",
        "................",
    ];
    let high = [
        "................",
        ".....ffff...444.",
        "....ffffff..343.",
        "....ffokfok.343.",
        "....bfffff..B...",
        "...bbBBBBBb.B...",
        "...rbBBBBBrrf...",
        "..rrrBBBBrrr....",
        "..rrttBBttr.....",
        "..rrtttttt......",
        "..ffttttttb.....",
        "...bttttttb.....",
        "...bbbbybbb.....",
        "...btttttt......",
        "....kkk.kkk.....",
        "................",
    ];
    figures(&[low, low, high, low])
}

pub fn smith_talk() -> Vec<Canvas> {
    let open = [
        "................",
        ".....ffff.......",
        "....ffffff......",
        "....ffokfok.....",
        "....bfffff......",
        "...bbBmmBBb.....",
        "...rbBBBBBr..f..",
        "..rrrBBBBrrrrf..",
        "..rrttBBttrr....",
        "..rrtttttt......",
        "..ffttttttb.....",
        "...bttttttb.....",
        "...bbbbybbb.....",
        "...btttttt......",
        "....kkk.kkk.....",
        "................",
    ];
    let shut = [
        "................",
        "................",
        ".....ffff.......",
        "....ffffff......",
        "....ffokfok.....",
        "....bfffff......",
        "...bbBBBBBb.....",
        "..rrbBBBBBrr....",
        "..rrtBBBBtrr....",
        "..rrttttttrff...",
        "..ffttttttb.....",
        "...bttttttb.....",
        "...bbbbybbb.....",
        "...btttttt......",
        "....kkk.kkk.....",
        "................",
    ];
    figures(&[open, shut])
}

/// The Quartermaster: a fur cap, a black moustache and a blue coat, going
/// through a ledger.
pub fn quartermaster_idle() -> Vec<Canvas> {
    let reads = [
        "................",
        ".....BBBBB......",
        "....BtBtBtB.....",
        "....bBbBbBb.....",
        "....kffoffo.....",
        "....kfkkkkf.....",
        ".....ffffff.....",
        "...nnuuyuun.....",
        "..nnuuuyuuun....",
        "..nnuuuyffSSSB..",
        "..nnuuuyffS3SB..",
        "...nuuuyuuSSSB..",
        "...bbbbybbb.....",
        "...nnuuuuun.....",
        "....kkk.kkk.....",
        "................",
    ];
    let looks = [
        "................",
        ".....BBBBB......",
        "....BtBtBtB.....",
        "....bBbBbBb.....",
        "....kfoffof.....",
        "....kfkkkkf.....",
        ".....ffffff.....",
        "...nnuuyuun.....",
        "..nnuuuyuuun....",
        "..nnuuuyuffSSB..",
        "..nnuuuyuffS3B..",
        "...nuuuyuu.SSB..",
        "...bbbbybbb.....",
        "...nnuuuuun.....",
        "....kkk.kkk.....",
        "................",
    ];
    figures(&[reads, reads, looks, reads])
}

pub fn quartermaster_talk() -> Vec<Canvas> {
    let open = [
        "................",
        ".....BBBBB......",
        "....BtBtBtB.....",
        "....bBbBbBb.....",
        "....kffoffo.....",
        "....kfkkkkf.....",
        ".....ffmmff..f..",
        "...nnuuyuun.nf..",
        "..nnuuuyuuunn...",
        "..nnuuuyuuun....",
        ".SSffuuyuuu.....",
        ".S3SuuuyuuU.....",
        ".SSbbbbybbb.....",
        "...nnuuuuun.....",
        "....kkk.kkk.....",
        "................",
    ];
    let shut = [
        "................",
        ".....BBBBB......",
        "....BtBtBtB.....",
        "....bBbBbBb.....",
        "....kffoffo.....",
        "....kfkkkkf.....",
        ".....ffffff.....",
        "...nnuuyuun.....",
        "..nnuuuyuuunn...",
        "..nnuuuyuuunnff.",
        ".SSffuuyuuu.....",
        ".S3SuuuyuuU.....",
        ".SSbbbbybbb.....",
        "...nnuuuuun.....",
        "....kkk.kkk.....",
        "................",
    ];
    figures(&[open, shut])
}

/// The Alchemist: a tall green hat, a grey plait and a long green robe,
/// stirring with a ladle.
pub fn alchemist_idle() -> Vec<Canvas> {
    let left = [
        "......gG........",
        ".....gGGG.......",
        ".....gGGG.......",
        "....yyyyyy......",
        "...gGGGGGGG.....",
        "....3ffoffo.....",
        "....3fffff......",
        "...33GffGG......",
        "...3gGGGGGG.....",
        "..ggGGLGGGffB...",
        "..ggGGGGGG..B...",
        "..gGGGLGGG...B..",
        "..gGGGGGGG...B..",
        "..gGGGLGGGG..4..",
        "..ggggggggg.....",
        "................",
    ];
    let right = [
        "......gG........",
        ".....gGGG.......",
        ".....gGGG.......",
        "....yyyyyy......",
        "...gGGGGGGG.....",
        "....3ffoffo.....",
        "....3fffff......",
        "...33GffGG......",
        "...3gGGGGGG.....",
        "..ggGGLGGGGffB..",
        "..ggGGGGGG..B...",
        "..gGGGLGGG..B...",
        "..gGGGGGGG.B....",
        "..gGGGLGGGG4....",
        "..ggggggggg.....",
        "................",
    ];
    figures(&[left, right])
}

pub fn alchemist_talk() -> Vec<Canvas> {
    let open = [
        "......gG........",
        ".....gGGG.......",
        ".....gGGG.......",
        "....yyyyyy......",
        "...gGGGGGGG.....",
        "....3ffoffo.i...",
        "....3ffmmf..R...",
        "...33GffGG.RRR..",
        "...3gGGGGG.RRR..",
        "..ggGGLGGGGff...",
        "..ggGGGGGG......",
        "..gGGGLGGG......",
        "..gGGGGGGG......",
        "..gGGGLGGGG.....",
        "..ggggggggg.....",
        "................",
    ];
    let shut = [
        "......gG........",
        ".....gGGG.......",
        ".....gGGG.......",
        "....yyyyyy......",
        "...gGGGGGGG.....",
        "....3ffoffo.....",
        "....3fffff..i...",
        "...33GffGG..R...",
        "...3gGGGGG.RRR..",
        "..ggGGLGGG.RRR..",
        "..ggGGGGGGGff...",
        "..gGGGLGGG......",
        "..gGGGGGGG......",
        "..gGGGLGGGG.....",
        "..ggggggggg.....",
        "................",
    ];
    figures(&[open, shut])
}

/// The Tailor: a coral headscarf over dark hair, a cream dress with a red
/// sash, and a bolt of blue cloth over her arm.
pub fn tailor_idle() -> Vec<Canvas> {
    let holds = [
        "................",
        ".....RRRR.......",
        "....RRYRRR......",
        "...rRRRRRRR.....",
        "...rkffoffo.....",
        "...rkfffff......",
        "...rkkfff.......",
        "....SSffSS......",
        "...SSSSSSSS.....",
        "..sSSSSSffUUUU..",
        "..ffSSSSffUuUu..",
        "...rrrrrrrUUUU..",
        "...sSSSSSSuUuU..",
        "..sSSSSSSSUUUU..",
        "..RRRRRRRRR.....",
        "....BB..BB......",
    ];
    let eyes = [
        "................",
        ".....RRRR.......",
        "....RRYRRR......",
        "...rRRRRRRR.....",
        "...rkffoffo.....",
        "...rkfffff......",
        "...rkkfff.......",
        "....SSffSS......",
        "...SSSSSSSUUUU..",
        "..sSSSSSffUuUu..",
        "..ffSSSSffUUUU..",
        "...rrrrrrruUuU..",
        "...sSSSSSSUUUU..",
        "..sSSSSSSSS.....",
        "..RRRRRRRRR.....",
        "....BB..BB......",
    ];
    figures(&[holds, holds, eyes, holds])
}

pub fn tailor_talk() -> Vec<Canvas> {
    let open = [
        "................",
        ".....RRRR.......",
        "....RRYRRR......",
        "...rRRRRRRR.....",
        "...rkffoffo.....",
        "...rkffmff..ff..",
        "...rkkfff...S...",
        "....SSffSS.SS...",
        "...SSSSSSSSS....",
        "UUUfSSSSSS......",
        "uUuffSSSSS......",
        "UUUrrrrrrr......",
        "uUuSSSSSSS......",
        "..sSSSSSSSS.....",
        "..RRRRRRRRR.....",
        "....BB..BB......",
    ];
    let shut = [
        "................",
        ".....RRRR.......",
        "....RRYRRR......",
        "...rRRRRRRR.....",
        "...rkffoffo.....",
        "...rkfffff......",
        "...rkkfff.......",
        "....SSffSS......",
        "...SSSSSSSSSff..",
        "UUUfSSSSSS......",
        "uUuffSSSSS......",
        "UUUrrrrrrr......",
        "uUuSSSSSSS......",
        "..sSSSSSSSS.....",
        "..RRRRRRRRR.....",
        "....BB..BB......",
    ];
    figures(&[open, shut])
}

/// The Chronicler: a round violet cap, a white beard to his belt and a
/// violet robe, writing in an open book.
pub fn chronicler_idle() -> Vec<Canvas> {
    let writes = [
        "................",
        ".....PPPP.......",
        "....PyPyPy......",
        "....pPPPPP......",
        "....wffoffo.....",
        "....wwffff......",
        "....wwwwww......",
        "...pPwwwwwP.....",
        "..ppPwwwwPPP.w..",
        "..ppPPwwwPffw...",
        "..ppPPwwPPSSkSS.",
        "..pPPPPwPBSSBSSB",
        "..pPPPPPPPBBBBB.",
        "..pPPPPPPPP.....",
        "..ppppppppp.....",
        "................",
    ];
    let thinks = [
        "................",
        ".....PPPP.......",
        "....PyPyPy......",
        "....pPPPPP......",
        "....wfoffof.....",
        "....wwffff......",
        "....wwwwww..w...",
        "...pPwwwwwPw....",
        "..ppPwwwwPff....",
        "..ppPPwwwPP.....",
        "..ppPPwwPPSSkSS.",
        "..pPPPPwPBSSBSSB",
        "..pPPPPPPPBBBBB.",
        "..pPPPPPPPP.....",
        "..ppppppppp.....",
        "................",
    ];
    figures(&[writes, writes, thinks, writes])
}

pub fn chronicler_talk() -> Vec<Canvas> {
    let open = [
        "................",
        ".....PPPP.......",
        "....PyPyPy......",
        "....pPPPPP......",
        "....wffoffo.....",
        "....wwffff..ff..",
        "....wwmmww..P...",
        "...pPwwwwwPPP...",
        "..ppPwwwwPPP....",
        "..ppPPwwwPP.....",
        "BBBfPPwwPPP.....",
        "SSBfPPPwPPP.....",
        "BBBPPPPPPPP.....",
        "..pPPPPPPPP.....",
        "..ppppppppp.....",
        "................",
    ];
    let shut = [
        "................",
        ".....PPPP.......",
        "....PyPyPy......",
        "....pPPPPP......",
        "....wffoffo.....",
        "....wwffff......",
        "....wwwwww......",
        "...pPwwwwwP.....",
        "..ppPwwwwPPPPff.",
        "..ppPPwwwPP.....",
        "BBBfPPwwPPP.....",
        "SSBfPPPwPPP.....",
        "BBBPPPPPPPP.....",
        "..pPPPPPPPP.....",
        "..ppppppppp.....",
        "................",
    ];
    figures(&[open, shut])
}

/// The Dragon keeper: a scaled orange hood with two horns, a scarred leather
/// coat and one big glove, tempting the dragons with a fish.
pub fn keeper_idle() -> Vec<Canvas> {
    let low = [
        "................",
        "...S......S.....",
        "...SS.OO.SS.....",
        "....SOOOOS......",
        "....OOrOrOO.....",
        "....OffoffO.....",
        "....OfffffO.....",
        ".....OffOO......",
        "...bBOOOOBb.....",
        "..bbBBtBBBbkk...",
        "..bbBBtBBB.kk...",
        "..ffBBtBBB.U.U..",
        "...bbbybbb..U...",
        "...bBBBBBB.UiU..",
        "....kkk.kkkUiU..",
        "............U...",
    ];
    let high = [
        "................",
        "...S......S.U...",
        "...SS.OO.SSUiU..",
        "....SOOOOS.UiU..",
        "....OOrOrOO.U...",
        "....OffoffOU.U..",
        "....OfffffOkk...",
        ".....OffOO.kk...",
        "...bBOOOOBbb....",
        "..bbBBtBBBb.....",
        "..bbBBtBBB......",
        "..ffBBtBBB......",
        "...bbbybbb......",
        "...bBBBBBB......",
        "....kkk.kkk.....",
        "................",
    ];
    figures(&[low, low, high, high])
}

pub fn keeper_talk() -> Vec<Canvas> {
    let open = [
        "................",
        "...S......S.....",
        "...SS.OO.SS.....",
        "....SOOOOS......",
        "....OOrOrOO.....",
        "....OffoffO.kk..",
        "....OfmmmfO.kk..",
        ".....OffOO.bb...",
        "...bBOOOOBbb....",
        "..bbBBtBBBb.....",
        "..bbBBtBBB......",
        "..ffBBtBBB......",
        "...bbbybbb......",
        "...bBBBBBB......",
        "....kkk.kkk.....",
        "................",
    ];
    let shut = [
        "................",
        "...S......S.....",
        "...SS.OO.SS.....",
        "....SOOOOS......",
        "....OOrOrOO.....",
        "....OffoffO.....",
        "....OfffffO.....",
        ".....OffOO......",
        "...bBOOOOBb.....",
        "..bbBBtBBBbbkk..",
        "..bbBBtBBB..kk..",
        "..ffBBtBBB......",
        "...bbbybbb......",
        "...bBBBBBB......",
        "....kkk.kkk.....",
        "................",
    ];
    figures(&[open, shut])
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
            c.outlined(OUTLINE)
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
            outlined_art(&rows.iter().map(String::as_str).collect::<Vec<_>>())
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
    vec![c.outlined(OUTLINE)]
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
            c.outlined(OUTLINE)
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
    vec![c.outlined(OUTLINE)]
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
            outlined_art(&rows)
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
    vec![c.outlined(OUTLINE)]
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
            c.outlined(OUTLINE)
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
            c.outlined(OUTLINE)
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
    vec![c.outlined(OUTLINE)]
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
            art(&rows.iter().map(String::as_str).collect::<Vec<_>>()).outlined(OUTLINE)
        })
        .collect()
}
