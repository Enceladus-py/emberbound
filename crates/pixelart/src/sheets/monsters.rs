//! The lesser monsters of the valley.

use crate::canvas::Canvas;
use crate::palette::outlined_art;

pub fn slime() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            "......UUUU......",
            ".....UiiUUU.....",
            "....UiwUUUUu....",
            "....UiUUUUUu....",
            "...UUUoUUoUuu...",
            "...UUUoUUoUuu...",
            "...UUUUUUUUuu...",
            "...UUuUUUUuuu...",
            "...uUUuuuuuun...",
            "....uuuuuunn....",
            "................",
            "................",
        ]),
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            "................",
            "................",
            ".....UUUUUU.....",
            "...UUiiUUUUUu...",
            "..UUiwUUUUUUuu..",
            "..UUUoUUUoUUuu..",
            "..UUUoUUUoUUuu..",
            "..UuUUUUUUUuuu..",
            "..uuUuuuuuuuun..",
            "...uuuuuuunnn...",
            "................",
            "................",
        ]),
    ]
}

pub fn bat() -> Vec<Canvas> {
    bat_rows().iter().map(|rows| outlined_art(rows)).collect()
}

/// The dusk bat's two frames, before they are coloured and outlined.
fn bat_rows() -> [[&'static str; 16]; 2] {
    [
        [
            "................",
            "................",
            ".P............P.",
            ".PP..........PP.",
            ".pPP..P..P..PPp.",
            ".pPPP.PPPP.PPPp.",
            "..pPPPPPPPPPPp..",
            "..pPPPyPPyPPPp..",
            "...pPPPPPPPPp...",
            "...p.pPwwPp.p...",
            "......pPPp......",
            ".......pp.......",
            "................",
            "................",
            "................",
            "................",
        ],
        [
            "................",
            "................",
            "................",
            "................",
            "......P..P......",
            "......PPPP......",
            "...ppPPPPPPpp...",
            "..pPPPyPPyPPPp..",
            ".pPPPPPPPPPPPPp.",
            ".pPPp.PwwP.pPPp.",
            ".pPp..pPPp..pPp.",
            ".pp....pp....pp.",
            ".p............p.",
            "................",
            "................",
            "................",
        ],
    ]
}

pub fn goblin() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "................",
            "..........2.....",
            ".........b......",
            "....LLLL.b......",
            ".L.LLLLLLb......",
            ".LLLLoLoLLL.....",
            "..GLLLLLLL.b....",
            "...GLLwwL..b....",
            "....BttttLLb....",
            "...LBtttt.......",
            "...L.Bttt.......",
            ".....BBBB.......",
            ".....G..G.......",
            "....GG..GG......",
            "................",
            "................",
        ]),
        outlined_art(&[
            "................",
            "................",
            "................",
            "....LLLL........",
            ".L.LLLLLL.......",
            ".LLLLoLoLLL.....",
            "..GLLLLLLL......",
            "...GLLwwL.......",
            "....BttttLL.....",
            "...LBtttt.Lbbb2.",
            "...L.Bttt.......",
            ".....BBBB.......",
            "....G....G......",
            "...GG....GG.....",
            "................",
            "................",
        ]),
    ]
}

pub fn wyrmling() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            ".........y.y....",
            ".L........LLGG..",
            ".LG......LGwoGG.",
            ".Gg.y.y.yLGGGGG.",
            ".GGLLLLLLLGGwYw.",
            "..GGGGGGGGGYY...",
            "..gGGGGGGGYYY...",
            "...gGGggGGGY....",
            "...gG...gG......",
            "...yy...yy......",
            "................",
            "................",
        ]),
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            ".........y.y....",
            "..........LLGG..",
            ".L.......LGwoGG.",
            ".LG.y.y.yLGGGGG.",
            ".gGLLLLLLLGGwYw.",
            "..GGGGGGGGGYY...",
            "..gGGGGGGGYYY...",
            "...gGGggGGGY....",
            "..gG.....gG.....",
            "..yy.....yy.....",
            "................",
            "................",
        ]),
    ]
}

// --- Buzkar's monsters (#191) ---

/// A pale slime of packed snow with ice crystals on its crown.
pub fn frost_slime() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "................",
            "................",
            "................",
            ".......I........",
            "......IiI..I....",
            ".....iIIIiiIi...",
            "....iIwIIIIIiU..",
            "....iIIIIIIIiU..",
            "...iIIInIInIiUU.",
            "...iIIInIInIiUU.",
            "...iIIIIIIIIiUU.",
            "...iiUiIIIIiUUU.",
            "...UiiUUUUUUUUu.",
            "....UUUUUUUUuu..",
            "................",
            "................",
        ]),
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            "................",
            ".......I...I....",
            ".....iiIiiiIi...",
            "...iiIwIIIIIIiU.",
            "..iiIIIIIIIIIIUU",
            "..iIInIIIInIIIUU",
            "..iIInIIIInIIUUU",
            "..iUiIIIIIIIiUUU",
            "..UUiUUUUUUUUUUu",
            "...UUUUUUUUUuuu.",
            "................",
            "................",
        ]),
    ]
}

/// The dusk bat in Buzkar's colours: ice-pale wings, navy eyes.
pub fn ice_bat() -> Vec<Canvas> {
    let recolour = |c: char| match c {
        'P' => 'i',
        'p' => 'U',
        'y' => 'n',
        other => other,
    };
    bat_rows()
        .iter()
        .map(|rows| {
            let rows: Vec<String> = rows.iter().map(|row| row.chars().map(recolour).collect()).collect();
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            outlined_art(&rows)
        })
        .collect()
}

/// A grey snow wolf trotting right, ice-blue eyed.
pub fn snow_wolf() -> Vec<Canvas> {
    vec![
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            "...........2.2..",
            "...........323..",
            ".2........3www3.",
            ".32.......3wUwk.",
            "..3233333wwwwww.",
            "...3wwwwwwwwI3..",
            "...3wwwwwwwww...",
            "...23w3333w3w...",
            "...2.3.....3.2..",
            "..22.k.....k.kk.",
            "................",
            "................",
        ]),
        outlined_art(&[
            "................",
            "................",
            "................",
            "................",
            "...........2.2..",
            "...........323..",
            "..........3www3.",
            ".2........3wUwk.",
            ".3233333333wwww.",
            "...3wwwwwwwwI3..",
            "...3wwwwwwwww...",
            "...23w3333w3w...",
            "....3.2...2.3...",
            "...kk.kk.kk.kk..",
            "................",
            "................",
        ]),
    ]
}

/// The yeti brute: a hulk of white fur with an ice-blue face, bigger than
/// the other lesser monsters (20x20).
pub fn yeti() -> Vec<Canvas> {
    const TOP: [&str; 15] = [
        "....................",
        "....................",
        ".......3wwwww3......",
        "......3wIIIIIw3.....",
        "......wIiiiiiIw.....",
        "......wiikiikiw.....",
        "......wiiiiiiiw.....",
        ".....3wiikkkiiw3....",
        "....3wwwiYiYiwww3...",
        "...3wIIIwwwwwIIIw3..",
        "..3wIIIIIIIIIIIIIw..",
        "..wII3wIIIIIIIw3IIw.",
        "..wI3.wIIIIIIIw.3Iw.",
        "..iii.wIIIIIIIw.iii.",
        "......wIIIIIIIw.....",
    ];
    let legs: [[&str; 5]; 2] = [
        [
            "......3wII3IIw3.....",
            "......3wI3.3Iw3.....",
            ".....33ww3.3ww33....",
            ".....iiii...iiii....",
            "....................",
        ],
        [
            "......3wII3IIw3.....",
            ".....3wI3...3Iw3....",
            "....33ww3...3ww33...",
            "....iiii.....iiii...",
            "....................",
        ],
    ];
    legs.iter()
        .map(|legs| {
            let rows: Vec<&str> = TOP.iter().chain(legs.iter()).copied().collect();
            outlined_art(&rows)
        })
        .collect()
}
