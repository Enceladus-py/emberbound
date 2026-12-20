//! Yedra, Sazkara's Hydra (#194): its body, the heads it fights with, and
//! what is left of a head once it is cut.

use crate::canvas::Canvas;
use crate::palette::outlined_art;

/// The Hydra's body (32x32): a great mound of deep blue scales rising
/// out of black water, a ridge of venom-bright spines along its back, a
/// pale belly at the waterline and three thick necks curving up from it
/// (its heads sway on their own, closer to the hero). It heaves as it
/// breathes: the mound and necks rise in its second frame and the ripples
/// round it spread.
pub fn body() -> Vec<Canvas> {
    const SETTLED: [&str; 32] = [
        "..............nnnn..............",
        "..............nuun..............",
        "...nnnn.......nuUnn......nnnn...",
        "...nuunn......nuuun.....nnuun...",
        "...nuUunn.....nuuun....nnuuUn...",
        "...nnuuun.....nnuun....nuuunn...",
        "....nuuunn....nuuun...nnuuun....",
        "....nnuuun...nnuuun...nuuunn....",
        ".....nnuun...nuuunn...nuunn.....",
        ".....nuuun...nuuun....nuuun.....",
        ".....nuuun...nvunn....nuuun.....",
        ".....nuunn...nuuvn....nnuun.....",
        ".....nvuunnvuuuuvunnnvnuvun.....",
        ".....nnunuuvuuuuuuuuuvnnunn.....",
        "......nvuUUUUUUUUUUuuuunnv......",
        ".....nuvUUUUUUUUUUUUuuuunvn.....",
        ".....uuuUUUUUUUUUUUUuuuuunn.....",
        "....nuunuUnUUnUUnUUnuunuunnn....",
        "....nuuuuuuuuuuuuuuuuuuuunnn....",
        "....nnuuuunuunuunuunuununnnn....",
        "....nnnuuuuuuuuuuuuuuuunnnnn....",
        ".....nnnnuunuunuunuunnnnnnn.....",
        ".....nnnnnnnuuuuuunnnnnnnnn.....",
        "......nnnYYYYYYYYYYYYYYnnn......",
        "......gYYYYYYYYYYYYYYYYYYg......",
        "...gggggkSYSYSYSYSYSYSYSggggg...",
        "..gggkkkkkkkkkkkkkkkkkkkkkkggg..",
        "..gGGGGkkkkkkkkkkkkkkkkkkkkggg..",
        "...gggggkkkkkkkkkkkkkkkkgGGGG...",
        "......gggggggggggggggggggg......",
        "................................",
        "................................",
    ];
    const HEAVING: [&str; 32] = [
        "..............nuun..............",
        "...nnnn.......nuUnn......nnnn...",
        "...nuunn......nuuun.....nnuun...",
        "...nuUunn.....nuuun....nnuuUn...",
        "...nnuuun.....nnuun....nuuunn...",
        "....nuuunn....nuuun...nnuuun....",
        "....nnuuun...nnuuun...nuuunn....",
        ".....nnuun...nuuunn...nuunn.....",
        ".....nuuun...nuuun....nuuun.....",
        ".....nuuun...nvunn....nuuun.....",
        ".....nuunn...nuuvn....nnuun.....",
        ".....nvuunnvuuuuvunnnvnuvun.....",
        ".....nuunuuvuuuuuuuuuvnnuun.....",
        ".....nnvuUUUUUUUUUUuuuunnvn.....",
        ".....nuvUUUUUUUUUUUUuuuunvn.....",
        ".....uuuUUUUUUUUUUUUuuuuunn.....",
        "....nuunuUnUUnUUnUUnuunuunnn....",
        "....nuuuuuuuuuuuuuuuuuuuunnn....",
        "....nnuuuunuunuunuunuununnnn....",
        "....nnnuuuuuuuuuuuuuuuunnnnn....",
        ".....nnnnuunuunuunuunnnnnnn.....",
        ".....nnnnnnnuuuuuunnnnnnnnn.....",
        "......nnnYYYYYYYYYYYYYYnnn......",
        ".......YYYYYYYYYYYYYYYYYY.......",
        "......gggSYSYSYSYSYSYSYSgg......",
        "..gggggkkkkkkkkkkkkkkkkkkggggg..",
        ".gggkkkkkkkkkkkkkkkkkkkkkkkkggg.",
        ".gGGGGkkkkkkkkkkkkkkkkkkkkkkggg.",
        "..gggggkkkkkkkkkkkkkkkkkkgGGGG..",
        "......gggggggggggggggggggg......",
        "................................",
        "................................",
    ];
    vec![outlined_art(&SETTLED), outlined_art(&HEAVING)]
}

/// One of the Hydra's heads (16x16), facing right on its long neck: a
/// blue serpent's head with a gold eye, a pale jaw and a venom drip, the
/// neck curling down to the left. Its jaws gape in its second frame,
/// showing a red maw and fangs.
pub fn head() -> Vec<Canvas> {
    const SHUT: [&str; 16] = [
        "................",
        "................",
        "........nnnn....",
        ".......nuuuunn..",
        "......nuUyuuuUn.",
        "......nuukuuUUUn",
        ".....nuuuvvuuuUn",
        ".....nuSSSSSwwn.",
        "....nunnnnnnnnn.",
        "...nuun.v.......",
        "..nuun..........",
        "..nUn...........",
        ".nuun...........",
        ".nUn............",
        ".nun............",
        "................",
    ];
    const GAPING: [&str; 16] = [
        "................",
        "........nnnn....",
        ".......nuuuunn..",
        "......nuUyuuuUn.",
        "......nuukuuUUUn",
        ".....nuuvuuuwnn.",
        ".....nuurrrr....",
        ".....nurrmrr....",
        ".....nurrrrw....",
        "....nunSSSSSwn..",
        "...nuunnnnnnnn..",
        "..nuun..........",
        "..nUn...........",
        ".nuun...........",
        ".nUn............",
        "................",
    ];
    vec![outlined_art(&SHUT), outlined_art(&GAPING)]
}

/// What is left of a cut head (16x16): the blue neck's raw stump, red where it
/// was cut. It bleeds in its second frame. Unless it is burned shut, a new
/// head grows from it.
pub fn stump() -> Vec<Canvas> {
    const RAW: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....mmrrm......",
        "....mRrrRrm.....",
        "....nmrrrmn.....",
        "....nuuuuun.....",
        "...nuuUuuun.....",
        "...nuuuUuun.....",
        "..nuuuuuuuun....",
        "..nnnnnnnnnnn...",
        "................",
    ];
    const BLEEDING: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".......r........",
        ".....mrRrm......",
        "....mRrrrrm.....",
        "....nmrrrmr.....",
        "....nuuuuur.....",
        "...nuuUuuun.....",
        "...nuuuUuun.....",
        "..nuuuuuuuun....",
        "..nnnnnnnnnnn...",
        "................",
    ];
    vec![outlined_art(&RAW), outlined_art(&BLEEDING)]
}

/// A stump burned shut (16x16): charred black and grey, a last ember
/// glowing in the scar. No head grows from it again.
pub fn scar() -> Vec<Canvas> {
    const SEARED: [&str; 16] = [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....kk1k.......",
        "....k1OkO1k.....",
        "....nk1k1kn.....",
        "....nukuuun.....",
        "...nuuUukun.....",
        "...nuuuUuun.....",
        "..nuuuuuuuun....",
        "..nnnnnnnnnnn...",
        "................",
    ];
    vec![outlined_art(&SEARED)]
}
