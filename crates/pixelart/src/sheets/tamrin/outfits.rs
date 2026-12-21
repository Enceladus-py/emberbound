//! Tamrin's outfits (see [`crate::Outfit`]): each drawn by hand from all
//! eight sides over his own legs, grips and moves, so a skin turns, walks
//! and strikes exactly as he does and holds the same weapons.

use super::{Cloth, Dress, Wear};
use crate::canvas::{Rgba, rgb};
use crate::palette::{BARK, BARK_DARK, GOLD, NAVY, SKIN, SKY, STEEL};

// --- Ashsteppe Rider -----------------------------------------------------
//
// A tall pointed bronze helm with an ember tassel falling down its back, a
// teal hood framing the face, a fur collar and brim, bronze lamellar over a
// teal coat girt with an ember sash, and the coat's fur-hemmed skirt flaring
// over riding boots. The tassel and the skirt sway and trail as he moves.

const BRONZE_LIGHT: Rgba = rgb(0xd9a048);
const BRONZE: Rgba = rgb(0xa0652c);
const BRONZE_DARK: Rgba = rgb(0x5e3a1c);
const TEAL_LIGHT: Rgba = rgb(0x4fa8a8);
const TEAL: Rgba = rgb(0x2f8090);
const TEAL_DEEP: Rgba = rgb(0x1f5560);
const FUR: Rgba = rgb(0xefe2c4);
const FUR_SHADE: Rgba = rgb(0xb8a27e);

const STEPPE_KEY: [(char, Rgba); 8] = [
    ('A', BRONZE_LIGHT),
    ('a', BRONZE),
    ('q', BRONZE_DARK),
    ('C', TEAL_LIGHT),
    ('c', TEAL),
    ('d', TEAL_DEEP),
    ('F', FUR),
    ('x', FUR_SHADE),
];

/// The coat's skirt from the front or the back: teal, flaring to a fur hem
/// over the tops of the boots.
const SKIRT: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "....cCccccdd....",
        "...xFFFFFFFFx...",
    ],
    front: true,
    head: false,
    give: 0.6,
};

/// The skirt side on, facing right: it flares out behind him.
const SKIRT_EAST: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....dcCccc.....",
        "...xFFFFFFF.....",
    ],
    front: true,
    head: false,
    give: 0.6,
};

/// The skirt side on, facing left.
const SKIRT_WEST: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....cCcccd.....",
        ".....xFFFFFFx...",
    ],
    front: true,
    head: false,
    give: 0.6,
};

/// The tassel peeking out behind the helm on the right of the screen.
const TASSEL_RIGHT: Cloth = Cloth {
    rows: &[
        "................",
        "..........O.....",
        "...........O....",
        "............r...",
        "............O...",
        "............O...",
        "............r...",
    ],
    front: false,
    head: true,
    give: 1.0,
};

/// The tassel peeking out behind the helm on the left of the screen.
const TASSEL_LEFT: Cloth = Cloth {
    rows: &[
        "................",
        ".....O..........",
        "....O...........",
        "...r............",
        "...O............",
        "...O............",
        "...r............",
    ],
    front: false,
    head: true,
    give: 1.0,
};

/// The tassel falling down his back, side on and facing right.
const TASSEL_EAST: Cloth = Cloth {
    rows: &[
        "................",
        ".....O..........",
        "....O...........",
        "...r............",
        "....O...........",
        "....O...........",
        "....r...........",
        "....O...........",
    ],
    front: false,
    head: true,
    give: 1.0,
};

/// The tassel falling down his back, side on and facing left.
const TASSEL_WEST: Cloth = Cloth {
    rows: &[
        "................",
        "..........O.....",
        "...........O....",
        "............r...",
        "...........O....",
        "...........O....",
        "...........r....",
        "...........O....",
    ],
    front: false,
    head: true,
    give: 1.0,
};

/// The tassel seen from behind: over the helm from its tip and down his
/// back to the waist.
const fn tassel_back(rows: &'static [&'static str]) -> Cloth {
    Cloth { rows, front: true, head: true, give: 1.0 }
}

const STEPPE_SOUTH: Dress = Dress {
    body: [
        ".......Aa.......",
        "......AAaq......",
        ".....AAaaaq.....",
        "....xFFFFFFx....",
        "....cfoffofd....",
        "....cffffffd....",
        ".....dffffd.....",
        "...xFFFFFFFFx...",
        "....qaAaqaAad...",
        "....rOOyOOOrf...",
        "....cCcccccd....",
    ],
    cloths: &[TASSEL_RIGHT, SKIRT],
};

const STEPPE_SOUTH_EAST: Dress = Dress {
    body: [
        ".......Aa.......",
        "......AAaq......",
        ".....AAaaaq.....",
        "....xFFFFFFFx...",
        "....dccfofofd...",
        "....ddcfffffd...",
        ".....dddfffd....",
        "...xFFFFFFFFFx..",
        "....qaAaqaAad...",
        "....rOOOyOOrf...",
        "....cCccccdd....",
    ],
    cloths: &[TASSEL_LEFT, SKIRT],
};

const STEPPE_EAST: Dress = Dress {
    body: [
        ".......Aa.......",
        "......AAaq......",
        ".....AAaaaq.....",
        "....xFFFFFFFF...",
        ".....dccCfof....",
        ".....ddccfff....",
        "......dddff.....",
        ".....xFFFFFx....",
        ".....qaAaAa.....",
        ".....rOOyOr.....",
        ".....dcCccc.....",
    ],
    cloths: &[TASSEL_EAST, SKIRT_EAST],
};

const STEPPE_NORTH_EAST: Dress = Dress {
    body: [
        ".......Aa.......",
        "......AAaq......",
        ".....AAaaaq.....",
        "....xFFFFFFF....",
        "....cCcccccf....",
        "....ccccccdf....",
        ".....dccccd.....",
        "...xFFFFFFFFx...",
        "...dqaAaqaAaq...",
        "...mmmmmmmmr....",
        "....dccccccd....",
    ],
    cloths: &[
        tassel_back(&[
            "................",
            ".......O........",
            "......Or........",
            "......Or........",
            "......Or........",
            "......Or........",
            "......Or........",
            ".....Or.........",
            ".....Or.........",
        ]),
        SKIRT,
    ],
};

const STEPPE_NORTH: Dress = Dress {
    body: [
        ".......Aa.......",
        "......AAaq......",
        ".....AAaaaq.....",
        "....xFFFFFFx....",
        "....cCcccccd....",
        "....cccccccd....",
        ".....dccccd.....",
        "...xFFFFFFFFx...",
        "...dqaAaqaAaq...",
        "...fmmmmmmmmr...",
        "....dccccccd....",
    ],
    cloths: &[
        tassel_back(&[
            "................",
            ".......Or.......",
            ".......Or.......",
            ".......Or.......",
            ".......Or.......",
            ".......Or.......",
            ".......Or.......",
            ".......Or.......",
            ".......Or.......",
        ]),
        SKIRT,
    ],
};

const STEPPE_NORTH_WEST: Dress = Dress {
    body: [
        ".......Aa.......",
        "......AAaq......",
        ".....AAaaaq.....",
        "....xFFFFFFx....",
        "....fCcccccd....",
        "....fccccccd....",
        ".....dccccd.....",
        "...xFFFFFFFFx...",
        "...dqaAaqaAa....",
        "...frmmmmmmm....",
        "....dccccccd....",
    ],
    cloths: &[
        tassel_back(&[
            "................",
            "........O.......",
            "........Or......",
            "........Or......",
            "........Or......",
            "........Or......",
            "........Or......",
            ".........Or.....",
            ".........Or.....",
        ]),
        SKIRT,
    ],
};

const STEPPE_WEST: Dress = Dress {
    body: [
        ".......Aa.......",
        "......AAaq......",
        ".....AAaaaq.....",
        "...xFFFFFFFx....",
        "....fofcccd.....",
        "....fffccdd.....",
        ".....ffddd......",
        ".....xFFFFF.....",
        ".....AaadAq.....",
        ".....rOyfOr.....",
        ".....cCcccd.....",
    ],
    cloths: &[TASSEL_WEST, SKIRT_WEST],
};

const STEPPE_SOUTH_WEST: Dress = Dress {
    body: [
        ".......Aa.......",
        "......AAaq......",
        ".....AAaaaq.....",
        "...xFFFFFFFx....",
        "...cfofofccd....",
        "...cffffcccd....",
        "....cfffddd.....",
        "..xFFFFFFFFFx...",
        "....qaAaqaAad...",
        "....rOOOyOOrf...",
        "....cCccccdd....",
    ],
    cloths: &[TASSEL_RIGHT, SKIRT],
};

pub(super) const ASHSTEPPE: Wear = Wear {
    key: &STEPPE_KEY,
    dresses: Some([
        STEPPE_SOUTH,
        STEPPE_SOUTH_EAST,
        STEPPE_EAST,
        STEPPE_NORTH_EAST,
        STEPPE_NORTH,
        STEPPE_NORTH_WEST,
        STEPPE_WEST,
        STEPPE_SOUTH_WEST,
    ]),
    sleeve: TEAL,
    hand: SKIN,
    guard: BRONZE,
    legs: &[(NAVY, TEAL_DEEP), (BARK, BARK), (BARK_DARK, BARK_DARK)],
};

// --- Ashen Bastion -------------------------------------------------------
//
// A knight in blackened, warm-toned iron: a great helm with a visor slit
// glowing ember-gold (a mail aventail at its back), great round pauldrons
// rimmed in gold, an ember seam in the breastplate, a gilt belt and a
// short red tabard, gold at its hem, that swings between his greaves.

const IRON_DARK: Rgba = rgb(0x4a3d44);
const IRON: Rgba = rgb(0x837479);
const IRON_LIGHT: Rgba = rgb(0xae9f9f);
const IRON_SHINE: Rgba = rgb(0xe0d6d2);
const GOLD_DEEP: Rgba = rgb(0xb8862e);

const BASTION_KEY: [(char, Rgba); 5] =
    [('K', IRON_DARK), ('H', IRON), ('W', IRON_LIGHT), ('X', IRON_SHINE), ('D', GOLD_DEEP)];

/// The tabard from the front or the back, narrowing to a gold hem.
const TABARD: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "......rRrm......",
        "......rRrm......",
        ".......yD.......",
    ],
    front: true,
    head: false,
    give: 0.7,
};

/// The tabard's back panel, seen from behind.
const TABARD_BACK: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "......mrrm......",
        "......mrrm......",
        ".......Dy.......",
    ],
    front: true,
    head: false,
    give: 0.7,
};

/// The tabard's front panel, side on and facing right.
const TABARD_EAST: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "........rRr.....",
        "........rRm.....",
        ".........yD.....",
    ],
    front: true,
    head: false,
    give: 0.7,
};

/// The tabard's front panel, side on and facing left.
const TABARD_WEST: Cloth = Cloth {
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....rRr........",
        ".....rRm........",
        "......yD........",
    ],
    front: true,
    head: false,
    give: 0.7,
};

const BASTION_SOUTH: Dress = Dress {
    body: [
        ".....XWWHHK.....",
        "....XWWHHHHK....",
        "....WHHHHHHK....",
        "....KOYYYYOK....",
        "....WHHKHHHK....",
        "....HHHKHHKK....",
        ".....KHHHHK.....",
        "..XWHKWWHHKXWH..",
        ".XWHHKWOOHKXWHK.",
        ".DyDDKHDDHKDyDD.",
        ".....KrRrmK.W...",
    ],
    cloths: &[TABARD],
};

const BASTION_SOUTH_EAST: Dress = Dress {
    body: [
        ".....XWWHHK.....",
        "....XWWHHHHK....",
        "....WHHHHHHK....",
        "....WHKOYYOK....",
        "....WHHHHKHK....",
        "....HHHHHKKK....",
        ".....KHHHHK.....",
        "..XWHKWWHHKXH...",
        ".XWHHKWHOOKXHK..",
        ".DyDDKHDDHKDyD..",
        ".....KrRrmK.W...",
    ],
    cloths: &[TABARD],
};

const BASTION_EAST: Dress = Dress {
    body: [
        "......XWWHK.....",
        ".....XWHHHHK....",
        ".....WHHHHHK....",
        ".....WHHHKOY....",
        ".....WHHHHHK....",
        ".....KHHHHKK....",
        "......KHHHK.....",
        "....XWWHHKHK....",
        "....WHHHHKOK....",
        "....DyyDDKDK....",
        "......KrRrK.....",
    ],
    cloths: &[TABARD_EAST],
};

const BASTION_NORTH_EAST: Dress = Dress {
    body: [
        ".....XWWHHK.....",
        "....XWWHHHHK....",
        "....WHHKHHHK....",
        "....WHHKHHHO....",
        "....HHHKHHKK....",
        "....KHHKHHKK....",
        ".....KHHHHK.....",
        "...XHKWWHHKXWH..",
        "..XWHKHHKHKXWHK.",
        "..DyDKHDDHKDyDD.",
        ".....KmrrmK.....",
    ],
    cloths: &[TABARD_BACK],
};

const BASTION_NORTH: Dress = Dress {
    body: [
        ".....XWWHHK.....",
        "....XWWHHHHK....",
        "....WHHHKHHK....",
        "....WHHHKHHK....",
        "....HHHHKHKK....",
        "....KHHHKHKK....",
        ".....KHHHHK.....",
        "..XWHKWWHHKXWH..",
        ".XWHHKHKKHKXWHK.",
        ".DyDDKHDDHKDyDD.",
        "...W.KmrrmK.....",
    ],
    cloths: &[TABARD_BACK],
};

const BASTION_NORTH_WEST: Dress = Dress {
    body: [
        ".....XWWHHK.....",
        "....XWWHHHHK....",
        "....WHHHHKHK....",
        "....OHHHHKHK....",
        "....HHHHHKKK....",
        "....KHHHHKKK....",
        ".....KHHHHK.....",
        "..XWHKWWHHKXH...",
        ".XWHHKHKKHKXHK..",
        ".DyDDKHDDHKDyD..",
        "...W.KmrrmK.....",
    ],
    cloths: &[TABARD_BACK],
};

const BASTION_WEST: Dress = Dress {
    body: [
        ".....XWWHK......",
        "....XWHHHHK.....",
        "....WHHHHHK.....",
        "....YOKHHHK.....",
        "....WHHHHHK.....",
        "....KHHHHKK.....",
        ".....KHHHK......",
        "....WKXWWHHK....",
        "....OKWHHHHK....",
        "....DKDyyDDK....",
        ".....KrRrWK.....",
    ],
    cloths: &[TABARD_WEST],
};

const BASTION_SOUTH_WEST: Dress = Dress {
    body: [
        ".....XWWHHK.....",
        "....XWWHHHHK....",
        "....WHHHHHHK....",
        "....KOYYOKHK....",
        "....WHKHHHHK....",
        "....HHKHHHKK....",
        ".....KHHHHK.....",
        "...XHKWWHHKXWH..",
        "..XWKWOOHHKXWHK.",
        "..DyDKHDDHKDyDD.",
        ".....KrRrmK.W...",
    ],
    cloths: &[TABARD],
};

pub(super) const ASHEN_BASTION: Wear = Wear {
    key: &BASTION_KEY,
    dresses: Some([
        BASTION_SOUTH,
        BASTION_SOUTH_EAST,
        BASTION_EAST,
        BASTION_NORTH_EAST,
        BASTION_NORTH,
        BASTION_NORTH_WEST,
        BASTION_WEST,
        BASTION_SOUTH_WEST,
    ]),
    sleeve: IRON,
    hand: IRON_LIGHT,
    guard: GOLD,
    legs: &[(NAVY, IRON_DARK), (BARK, IRON_LIGHT), (BARK_DARK, IRON)],
};

/// Every outfit's art, for the tests.
#[cfg(test)]
pub(super) const ALL: [&Wear; 3] = [&ASHSTEPPE, &ASHEN_BASTION, &SKY_WOLF];

// --- Sky Wolf ------------------------------------------------------------
//
// A grey wolf's head worn as a hood over an open steel helm: its ears up,
// its ice-blue eyes on his crown and its pale muzzle jutting over his brow.
// Its pelt hangs down his back for a cape, ragged and white at the hem,
// with a bushy white-tipped tail swinging behind his legs. Under it a
// sky-blue tunic, a navy belt set with silver studs, and fur-wrapped boots.

const WOLF_LIGHT: Rgba = rgb(0xbac2d4);
const WOLF: Rgba = rgb(0x7b849e);
const WOLF_DARK: Rgba = rgb(0x464b66);

const WOLF_KEY: [(char, Rgba); 3] = [('W', WOLF_LIGHT), ('H', WOLF), ('K', WOLF_DARK)];

/// The pelt or the tail: behind him, or (seen from behind) over his back.
const fn fur(rows: &'static [&'static str], front: bool) -> Cloth {
    Cloth { rows, front, head: false, give: 1.0 }
}

const WOLF_SOUTH: Dress = Dress {
    body: [
        "....K......K....",
        "...KWH....HWK...",
        "...WHHHHHHHHK...",
        "...KyHWwwWHyK...",
        "...K4HWKKWH4K...",
        "...K4fnffnf4K...",
        "....K3ffff3K....",
        "...HWHUUUUHWK...",
        "....UUUUUuuuu...",
        "....nn4nn4nnf...",
        "....UUUUUUuu....",
    ],
    cloths: &[
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "...WHHHHHHHHK...",
                "..WHHHHHHHHHHK..",
                "..WHHHHHHHHHHK..",
                "..WHHHHHHHHHHK..",
                "..WW.HHHHHH.KK..",
            ],
            false,
        ),
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "...........KH...",
                "...........HHK..",
                "...........WHK..",
                "...........wWH..",
                "............ww..",
            ],
            false,
        ),
    ],
};

const WOLF_SOUTH_EAST: Dress = Dress {
    body: [
        ".....K....K.....",
        "....KWH..HWK....",
        "....WHHHHHHHK...",
        "....KHyHHyWwwK..",
        "....K4HHHWKK....",
        "....KH4fnfnf3...",
        ".....KH4fff3....",
        "...HWHUUUUUuWK..",
        "....UUUUUuuuu...",
        "....nn4nn4nnf...",
        "....UUUUUUuu....",
    ],
    cloths: &[
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "...WHHHHHHHK....",
                "..WHHHHHHHHK....",
                "..WHHHHHHHHK....",
                "..WHHHHHHHHK....",
                "...WW.HHHHKK....",
            ],
            false,
        ),
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "...HK...........",
                "..HHK...........",
                "..WHH...........",
                "..wWH...........",
                "...ww...........",
            ],
            false,
        ),
    ],
};

const WOLF_EAST: Dress = Dress {
    body: [
        "......K.K.......",
        ".....KWHWH......",
        "....WHHHHHHHw...",
        "....KHHyHHWwwK..",
        "....KHH4ffnf....",
        ".....KHH4fff....",
        "......KHWff.....",
        ".....HWWUUU.....",
        ".....KUUUUu.....",
        ".....nnn4wn.....",
        ".....UUUUUu.....",
    ],
    cloths: &[
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "....WHK.........",
                "...WHHK.........",
                "...WHHH.........",
                "..WHHHK.........",
                "..WK.HK.........",
            ],
            false,
        ),
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "...HK...........",
                "..WHHK..........",
                "..wWHH..........",
                "...ww...........",
            ],
            false,
        ),
    ],
};

const WOLF_NORTH_EAST: Dress = Dress {
    body: [
        "......K....K....",
        ".....KHH..KHH...",
        "....WWHHHHHHH...",
        "....WHHHHHHHWwK.",
        "....WHHHHHHK4f..",
        ".....KHHHHK4f...",
        ".....WWWWWW.....",
        "...UUUUUUuuuK...",
        "...UUUUUUuuu....",
        "...nn4nn4nn4....",
        "....UUUUuuu.....",
    ],
    cloths: &[
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "....WHHHHK......",
                "...WHHHHHHK.....",
                "...WHHHHHHHK....",
                "...WHKHHKHHK....",
            ],
            true,
        ),
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                ".....WWK........",
                ".....WHHK.......",
                ".....WHHK.......",
                "......wwK.......",
            ],
            true,
        ),
    ],
};

const WOLF_NORTH: Dress = Dress {
    body: [
        "....K......K....",
        "...KHH....HHK...",
        "...WWHHHHHHHK...",
        "...WHHHHHHHHK...",
        "...WHHHHHHHKK...",
        "....KHHHHHHK....",
        ".....WWWWWW.....",
        "...UUUUUUuuuu...",
        "...2UUUUUUuu....",
        "...fnn4nn4nn....",
        "....UUUUuuuu....",
    ],
    cloths: &[
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                ".....WHHHHK.....",
                "....WHHHHHHK....",
                "...WHHHHHHHHK...",
                "...WHHKHHKHHK...",
            ],
            true,
        ),
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "......WWK.......",
                "......WHHK......",
                "......WHHK......",
                ".......wwK......",
            ],
            true,
        ),
    ],
};

const WOLF_NORTH_WEST: Dress = Dress {
    body: [
        "....K....K......",
        "...HHK..HHK.....",
        "...WWHHHHHHK....",
        ".KwWHHHHHHHK....",
        "..f4KHHHHHHK....",
        "...f4KHHHHK.....",
        ".....WWWWWW.....",
        "...KUUUUUUuu....",
        "...2UUUUUUuu....",
        "...fnn4nn4nn....",
        "....UUUUuuuu....",
    ],
    cloths: &[
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "......WHHHHK....",
                ".....WHHHHHHK...",
                "....WHHHHHHHHK..",
                "....WHHKHHKHHK..",
            ],
            true,
        ),
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "........WWK.....",
                "........WHHK....",
                "........WHHK....",
                ".........wwK....",
            ],
            true,
        ),
    ],
};

const WOLF_WEST: Dress = Dress {
    body: [
        ".......K.K......",
        "......HWHWK.....",
        "...wHHHHHHHK....",
        "..KwwWHHyHHK....",
        "....fnff4HHK....",
        "....fff4HHK.....",
        ".....ffWHK......",
        ".....UUWWH......",
        ".....UUuuUu.....",
        ".....n4nfnn.....",
        ".....UUuuuu.....",
    ],
    cloths: &[
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                ".........WHK....",
                ".........WHHK...",
                ".........HHHK...",
                ".........WHHHK..",
                ".........WH.WK..",
            ],
            false,
        ),
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "...........HK...",
                "..........WHHK..",
                "..........wWHH..",
                "...........ww...",
            ],
            false,
        ),
    ],
};

const WOLF_SOUTH_WEST: Dress = Dress {
    body: [
        ".....K....K.....",
        "....KWH..HWK....",
        "...WHHHHHHHK....",
        "..KwwWyHHyHK....",
        "....KKWHHH4K....",
        "...3fnfnf4HK....",
        "....3fff4HK.....",
        "..KWuUUUUUHWH...",
        "....UUUUUuuuu...",
        "....nn4nn4nnf...",
        "....UUUUUUuu....",
    ],
    cloths: &[
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "....WHHHHHHHK...",
                "....WHHHHHHHHK..",
                "....WHHHHHHHHK..",
                "....WHHHHHHHKK..",
                ".....WW.HHHKK...",
            ],
            false,
        ),
        fur(
            &[
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "................",
                "...........HK...",
                "...........HHK..",
                "...........WHH..",
                "...........wWH..",
                "...........ww...",
            ],
            false,
        ),
    ],
};

pub(super) const SKY_WOLF: Wear = Wear {
    key: &WOLF_KEY,
    dresses: Some([
        WOLF_SOUTH,
        WOLF_SOUTH_EAST,
        WOLF_EAST,
        WOLF_NORTH_EAST,
        WOLF_NORTH,
        WOLF_NORTH_WEST,
        WOLF_WEST,
        WOLF_SOUTH_WEST,
    ]),
    sleeve: SKY,
    hand: SKIN,
    guard: STEEL,
    legs: &[(BARK, WOLF), (BARK_DARK, WOLF_DARK)],
};
