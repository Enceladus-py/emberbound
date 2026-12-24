//! How a dye recolours each outfit: which of its colours are its cloth, and
//! what shade of the dye each becomes. Skin, steel and gold keep their own
//! colours, so a dyed outfit still reads as the same outfit. Furs and
//! plates are only tinted, so they stay fur and plate.

use crate::Outfit;
use crate::canvas::{Rgba, rgb};
use crate::palette::{BLUE, CORAL, ICE, MAROON, NAVY, RED, SKY};

/// A shade of a dye, made from its two colours.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Shade {
    /// Its light colour, lit.
    Lit,
    Light,
    Deep,
    /// Its deep colour, in shadow.
    Dark,
}
use Shade::{Dark, Deep, Light, Lit};

/// A colour of an outfit's cloth: the shade a dye gives it, and how much of
/// the dye it takes, in percent.
pub(crate) type Part = (Rgba, Shade, u8);

/// `from` with `percent` of `to` in it.
fn blend(from: Rgba, to: Rgba, percent: u8) -> Rgba {
    let part = u32::from(percent.min(100));
    let mix = |a: u8, b: u8| ((u32::from(a) * (100 - part) + u32::from(b) * part + 50) / 100) as u8;
    [mix(from[0], to[0]), mix(from[1], to[1]), mix(from[2], to[2]), from[3]]
}

/// The colours to swap to dress `outfit` in `dye` (light, deep).
pub(super) fn swaps(outfit: Outfit, dye: [Rgba; 2]) -> Vec<(Rgba, Rgba)> {
    let shade = |shade| match shade {
        Lit => blend(dye[0], rgb(0xffffff), 25),
        Light => dye[0],
        Deep => dye[1],
        Dark => blend(dye[1], rgb(0x140e1c), 35),
    };
    parts(outfit).into_iter().map(|(from, tone, percent)| (from, blend(from, shade(tone), percent))).collect()
}

/// The colours of `outfit`'s own cloth, light then deep: the first two of
/// its [`parts`].
pub(super) fn own(outfit: Outfit) -> [Rgba; 2] {
    let parts = parts(outfit);
    [parts[0].0, parts[1].0]
}

/// The cloth of `outfit`, its main light and deep colours first.
pub(crate) fn parts(outfit: Outfit) -> Vec<Part> {
    match outfit {
        // The coat and hood; the ember tassel and sash stay.
        Outfit::Ashsteppe => {
            vec![(rgb(0x2f8090), Light, 100), (rgb(0x1f5560), Deep, 100), (rgb(0x4fa8a8), Lit, 100)]
        }
        // The tabard and seams, and a lacquer over the iron.
        Outfit::AshenBastion => vec![
            (RED, Light, 100),
            (MAROON, Deep, 100),
            (CORAL, Lit, 100),
            (rgb(0xae9f9f), Lit, 30),
            (rgb(0x837479), Light, 45),
            (rgb(0x4a3d44), Deep, 45),
        ],
        // The tunic, and a tint in the pelt.
        Outfit::SkyWolf => vec![
            (SKY, Light, 100),
            (BLUE, Deep, 100),
            (NAVY, Dark, 100),
            (rgb(0xbac2d4), Lit, 25),
            (rgb(0x7b849e), Light, 35),
            (rgb(0x464b66), Deep, 45),
        ],
        // The leathers and the veil, and the shade of the white furs.
        Outfit::Snowveil => vec![
            (rgb(0x5a86ba), Light, 100),
            (rgb(0x3a5a8e), Deep, 100),
            (rgb(0x86b2dc), Lit, 100),
            (rgb(0x283d68), Dark, 100),
            (rgb(0xb6cfe6), Lit, 70),
            (rgb(0x819fc4), Light, 70),
            (rgb(0xc4d1e3), Lit, 25),
            (rgb(0x8c9fc0), Light, 40),
            (rgb(0x4f5d86), Deep, 60),
            (rgb(0xa9b8d0), Lit, 30),
        ],
        // The mantle, band and veil; the ivory wrap and indigo coat stay.
        Outfit::DuneFalconer => {
            vec![(rgb(0xb4492a), Light, 100), (rgb(0x7a2c1c), Deep, 100), (rgb(0xe07848), Lit, 100)]
        }
        // The hide robe; the antlers, feathers and bells stay.
        Outfit::StormKam => {
            vec![(rgb(0xa85a32), Light, 90), (rgb(0x6a3526), Deep, 90), (rgb(0x40283a), Dark, 60)]
        }
        // The night of the hat and robe; the silver and the stars stay.
        Outfit::Starweaver => {
            vec![(rgb(0x3d4fb0), Light, 100), (rgb(0x2a3478), Deep, 100), (NAVY, Dark, 100)]
        }
        // The fox, and its jerkin a shade deeper.
        Outfit::CrimsonFox => vec![
            (rgb(0xdc5a2a), Light, 100),
            (rgb(0x9c3424), Deep, 100),
            (rgb(0xf48a42), Lit, 100),
            (rgb(0xb4523a), Light, 75),
            (rgb(0x8c3a2c), Deep, 85),
            (rgb(0x5e2624), Dark, 90),
        ],
        // The mask scarf, and a sheen on the jerkin.
        Outfit::Moonblade => vec![
            (rgb(0x70348e), Light, 100),
            (rgb(0x4c2266), Deep, 100),
            (rgb(0x9a56bc), Lit, 100),
            (rgb(0x5a5274), Deep, 45),
            (rgb(0x3c3652), Dark, 45),
        ],
        // The fur cloak and the war paint, and a tint in the bear's head.
        Outfit::CaveBear => vec![
            (rgb(0x6a4030), Light, 90),
            (rgb(0x4a2c20), Deep, 90),
            (rgb(0x2e1b14), Dark, 80),
            (rgb(0x9c3426), Light, 100),
            (rgb(0x9c6238), Light, 40),
            (rgb(0x70412a), Deep, 45),
            (rgb(0x43261b), Dark, 45),
        ],
        // The ice of the helm, shield and rime.
        Outfit::FrostWarden => vec![
            (rgb(0x6cb4dc), Light, 100),
            (rgb(0x3c7ab4), Deep, 100),
            (rgb(0x2a4f8a), Dark, 100),
            (ICE, Lit, 80),
            (rgb(0xc4d2e6), Lit, 30),
            (rgb(0x8ea2c4), Light, 40),
        ],
        // The hood, and a tint in the black robe; the flames stay.
        Outfit::EmberPriestess => vec![
            (RED, Light, 100),
            (MAROON, Deep, 100),
            (CORAL, Lit, 100),
            (rgb(0x5c5468), Deep, 45),
            (rgb(0x3d3748), Deep, 35),
            (rgb(0x2e2937), Dark, 35),
        ],
        // The mantle and its scales, and a tint in the pale robe; the silver
        // hood and pearl horns stay.
        Outfit::MoonWyrm => vec![
            (rgb(0x26316c), Light, 100),
            (rgb(0x18204e), Deep, 100),
            (rgb(0x4a5ba0), Lit, 100),
            (rgb(0xb4c6ee), Lit, 45),
            (rgb(0xe3e9f3), Lit, 35),
            (rgb(0xb0bbd2), Light, 45),
        ],
    }
}
