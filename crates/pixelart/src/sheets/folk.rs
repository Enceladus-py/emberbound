//! The people of the Hearth camp (#424), drawn from all eight sides of the
//! isometric view (see [`crate::FACINGS`]), 16x16 like the heroes they stand
//! beside, their eyes and belts on the heroes' rows.
//!
//! They are told apart by the shape of their head and what they hold: the
//! Smith, bald and brown-bearded, swinging a hammer; the Quartermaster under
//! a fur cap, going down a ledger; the Alchemist in a tall green hat,
//! stirring with a ladle, a flask at hand; the Tailor in a coral headscarf,
//! shaking out a cloth; the Chronicler, violet-capped and white-bearded, writing in a
//! book; the Storyteller, a feather in his blue cap, playing a lute; and the
//! Dragon keeper in a horned hood, a fish in their one big glove. Spoken to,
//! each talks with a hand.
//!
//! A body is drawn by hand from five sides; the three that look left are
//! those that look right, mirrored, their light and dark tones changed over
//! so that the sun stays on the left. What moves (the arms, what they hold, a
//! plait, a feather) is posed once in three dimensions, `[forward, left,
//! up]` in pixels from between the feet, and lands before or behind the body
//! as each side sees it.

use crate::FACINGS;
use crate::canvas::{Canvas, Rgba, rgb};
use crate::palette::{
    BARK, BARK_DARK, BLUE, COAL, CORAL, CREAM, GOLD, GREEN, GREEN_DEEP, ICE, MAROON, NAVY, ORANGE, OUTLINE,
    PLUM, RED, SAND, SAND_LIGHT, SKIN, SKY, STEEL, STONE, STONE_DARK, STONE_LIGHT, TAN, VIOLET, WHITE,
    art_keyed,
};

/// How many frames an idle and a talking gesture last.
pub const IDLE: usize = 8;
pub const TALK: usize = 4;

/// The size of a frame, and the room round it a figure is drawn with, so that
/// a test sees whatever would reach out of the frame.
const SIZE: i32 = 16;
const ROOM: i32 = 4;

/// A violet lighter than the shared palette's, for the Chronicler's lit side.
pub(super) const VIOLET_LIGHT: Rgba = rgb(0xbd7ccc);

/// Colours beside the shared key's: `X` and `T` are a belt's and a boot's
/// dark and a cheek's shade, which stay as they are in a mirror.
const KEYS: [(char, Rgba); 12] = [
    ('V', VIOLET_LIGHT),
    ('X', BARK_DARK),
    ('T', TAN),
    ('D', TAN),
    ('q', STONE_LIGHT),
    ('Q', STONE),
    ('A', GOLD),
    ('a', RED),
    ('H', SAND_LIGHT),
    ('j', SAND),
    ('W', WHITE),
    ('z', STONE_LIGHT),
];
/// The light and the dark tone of each cloth, which change places in a mirror.
const TONES: [(char, char); 7] =
    [('R', 'm'), ('t', 'b'), ('U', 'n'), ('V', 'p'), ('l', 'g'), ('S', 'D'), ('A', 'a')];

/// A body from one side: head, clothes and feet, without its arms.
type Body = [&'static str; 15];

/// Someone of the camp.
struct Person {
    /// Toward the camera, south-east, east, north-east and away.
    bodies: [Body; 5],
    /// The sleeves: lit, and in the shade.
    sleeve: [Rgba; 2],
}

#[rustfmt::skip]
const SMITH: Person = Person {
    bodies: [
        [
            "................",
            ".....ffffff.....",
            "....ffffffff....",
            "....ffffffff....",
            "....fffffffT....",
            "....Bfoffofb....",
            "....tBffffBb....",
            "....tBBBBBBb....",
            "...RrtBBBBbrm...",
            "....rtBBBBbr....",
            "....XXXyyXXX....",
            "....ttBBBBBb....",
            "....ttBBBBBb....",
            ".....tB..Bb.....",
            ".....XX..XX.....",
        ],
        [
            "................",
            ".....ffffff.....",
            "....ffffffff....",
            "....ffffffff....",
            "....Tfffffff....",
            "....BBTfofof....",
            "....tBBffffb....",
            ".....tBBBBBb....",
            "...RRrtBBBBb....",
            "....RrtBBBb.....",
            "....XXXXyyXX....",
            "....RrtBBBBb....",
            "....RrtBBBBb....",
            ".....BX..BX.....",
            ".....XXB.XXB....",
        ],
        [
            "................",
            ".....fffff......",
            "....fffffff.....",
            "....ffffffff....",
            "....ffffffff....",
            "....TBBTffof....",
            "....TBBBffff....",
            ".....tBBBBBb....",
            ".....RrtBBBb....",
            ".....RrrtBb.....",
            ".....XXXXyX.....",
            ".....RrtBBb.....",
            ".....RrtBBb.....",
            "......BXX.......",
            "......XXXB......",
        ],
        [
            "................",
            ".....ffffff.....",
            "....ffffffff....",
            "....ffffffff....",
            "....ffffffff....",
            "....fffffffT....",
            "....BBTffTBB....",
            ".....BBBBBBb....",
            "...RRBrrrBrrm...",
            "....RrBrBrrm....",
            "....XXXBXXXX....",
            "....RrrrrrBb....",
            "....RrrrrrBb....",
            ".....BX..BX.....",
            ".....XX..XX.....",
        ],
        [
            "................",
            ".....ffffff.....",
            "....ffffffff....",
            "....ffffffff....",
            "....ffffffff....",
            "....ffffffffT...",
            "....BTffffTB....",
            ".....BBBBBB.....",
            "...RRBrrrrBmm...",
            "....RrBrrBrm....",
            "....XXXBBXXX....",
            "....Rrrrrrrm....",
            "....Rrrrrrrm....",
            ".....BX..BX.....",
            ".....XX..XX.....",
        ],
    ],
    sleeve: [CORAL, RED],
};

#[rustfmt::skip]
const QUARTERMASTER: Person = Person {
    bodies: [
        [
            "................",
            ".....TBTBTb.....",
            "....TBTBTBbb....",
            "....tBBBBBbb....",
            "...TBTBTBTBbb...",
            "....BfoffofB....",
            "....ffkkkkff....",
            ".....ffffff.....",
            "...UttBBBBbbn...",
            "....Uuuyuuun....",
            "....XXXyyXXX....",
            "....Uuuyuuun....",
            "....UUuyuunn....",
            ".....BX..BX.....",
            ".....XX..XX.....",
        ],
        [
            "................",
            ".....TBTBTb.....",
            "....TBTBTBbb....",
            "....tBBBBBbb....",
            "....TBTBTBTBb...",
            "....BBffofof....",
            "....tBfkkkkf....",
            ".....Bfffff.....",
            "...UttBBBBbb....",
            "....UUuuyun.....",
            "....XXXXyyXX....",
            "....UUuuyunn....",
            "....UUuuyunn....",
            ".....BX..BX.....",
            ".....XXB.XXB....",
        ],
        [
            "................",
            ".....TBTBb......",
            "....TBTBTBb.....",
            "....tBBBBBb.....",
            "....TBTBTBTb....",
            "....BBBffof.....",
            "....tBBfkkkk....",
            ".....tBffff.....",
            ".....tBBBBb.....",
            ".....UUuuyn.....",
            ".....XXXXyX.....",
            ".....UUuuyn.....",
            ".....UUuuun.....",
            "......BXX.......",
            "......XXXB......",
        ],
        [
            "................",
            ".....TBTBTb.....",
            "....TBTBTBbb....",
            "....TBTBTBbb....",
            "...TBTBTBTBbb...",
            "....BTBTBBbf....",
            "....tBBBBBbf....",
            ".....tBBBbf.....",
            "...UttBBBBbbn...",
            "....UUuuuunn....",
            "....XXXXXXXX....",
            "....UUuunuun....",
            "....UUuunuun....",
            ".....BX..BX.....",
            ".....XX..XX.....",
        ],
        [
            "................",
            ".....TBTBTb.....",
            "....TBTBTBbb....",
            "....TBTBTBbb....",
            "...TBTBTBTBbb...",
            "....TBTBTBbb....",
            "....tBBBBBbb....",
            ".....tBBBBb.....",
            "...UttBBBBbbn...",
            "....UUuuuunn....",
            "....XXXXXXXX....",
            "....UUunnunn....",
            "....UUunnunn....",
            ".....BX..BX.....",
            ".....XX..XX.....",
        ],
    ],
    sleeve: [SKY, BLUE],
};

#[rustfmt::skip]
const ALCHEMIST: Person = Person {
    bodies: [
        [
            ".......lG.......",
            "......lGGg......",
            ".....lGGGGg.....",
            "....yyyyyyyO....",
            "...llGGGGGGgg...",
            "....qfoffofQ....",
            "....qffffffQ....",
            ".....qffffQ.....",
            "...llGGGGGGgg...",
            "....lGGLGGGg....",
            "....XXXyyXXX....",
            "....lGGLGGGg....",
            "...llGGGGGGgg...",
            "...llGGLGGGgg...",
            "....lGGGGGGg....",
        ],
        [
            "......lG........",
            ".....lGGGg......",
            ".....lGGGGg.....",
            "....yyyyyyyO....",
            "...llGGGGGGGg...",
            "....qqffofof....",
            "....qqffffff....",
            ".....qqfffQ.....",
            "...llGGGGGGg....",
            "....llGGLGg.....",
            "....XXXXyyXX....",
            "....llGGLGgg....",
            "...llGGGGGGgg...",
            "...llGGGLGGgg...",
            "....lGGGGGGg....",
        ],
        [
            ".....lG.........",
            ".....lGGg.......",
            ".....lGGGg......",
            "....yyyyyyO.....",
            "...llGGGGGGg....",
            "....qqqffof.....",
            "....qqqfffff....",
            ".....qqqff......",
            ".....lGGGGg.....",
            ".....lGGGLg.....",
            ".....XXXXyX.....",
            ".....lGGGLg.....",
            "....llGGGGgg....",
            "....llGGGLgg....",
            ".....lGGGGg.....",
        ],
        [
            "......lG........",
            ".....lGGGg......",
            ".....lGGGGg.....",
            "....yyyyyyyO....",
            "...llGGGGGGgg...",
            "....qqqqqqqf....",
            "....qqqqqqQf....",
            ".....qqqqqQ.....",
            "...llGqqQGGgg...",
            "....lGGqQGGg....",
            "....XXXqQXXX....",
            "....lGGqQGGg....",
            "...llGGGGGGgg...",
            "...llGGGGGGgg...",
            "....lGGGGGGg....",
        ],
        [
            ".......lG.......",
            "......lGGg......",
            ".....lGGGGg.....",
            "....yyyyyyyO....",
            "...llGGGGGGgg...",
            "....qqqqqqqQ....",
            "....qqqqqqqQ....",
            ".....qqqqqQ.....",
            "...llGqqQQGgg...",
            "....lGGqQGGg....",
            "....XXXqQXXX....",
            "....lGGqQGGg....",
            "...llGGGGGGgg...",
            "...llGGGGGGgg...",
            "....lGGGGGGg....",
        ],
    ],
    sleeve: [GREEN, GREEN_DEEP],
};

#[rustfmt::skip]
const TAILOR: Person = Person {
    bodies: [
        [
            "................",
            ".....RRrrrm.....",
            "....RRrrrrrm....",
            "....RRyrryrm....",
            "....Rrrrrrrm....",
            "....kfoffofk....",
            "....kffffffk....",
            ".....kffffk.....",
            "....SSsffsDD....",
            ".....SSsssD.....",
            ".....rrrrrr.....",
            "....SSssssDD....",
            "...SSSsssssDD...",
            "...SSSsssssDD...",
            "...RRrrrrrrmm...",
        ],
        [
            "................",
            ".....RRrrrm.....",
            "....RRrrrrrm....",
            "....RyrryrrY....",
            "....Rrrrrrrm....",
            "....rkffofof....",
            "....kkffffff....",
            ".....kkfff......",
            "....SSssffD.....",
            ".....SSsssD.....",
            ".....rrrrrr.....",
            "....SSssssDD....",
            "...SSSsssssDD...",
            "...SSSsssssDD...",
            "...RRrrrrrrmm...",
        ],
        [
            "................",
            ".....RRrrm......",
            "....RRrrrrm.....",
            "....Ryrryrrm....",
            "....Rrrrrrrm....",
            "....Rrkkfof.....",
            "....rkkfffff....",
            ".....kkkff......",
            "......SssD......",
            "......SsssD.....",
            "......rrrr......",
            ".....SSssDD.....",
            "....SSSsssDD....",
            "....SSSsssDD....",
            "....RRrrrrmm....",
        ],
        [
            "................",
            ".....RRrrrm.....",
            "....RRrrrrrm....",
            "....Ryrryrrm....",
            "....Rrrrrrrm....",
            "....Rrrrrrkf....",
            "....krrrrkkf....",
            ".....kkkkkk.....",
            "....SSskksDD....",
            ".....SSsssD.....",
            ".....rrrrrr.....",
            "....SSssssDD....",
            "...SSSsssssDD...",
            "...SSSsssssDD...",
            "...RRrrrrrrmm...",
        ],
        [
            "................",
            ".....RRrrrm.....",
            "....RRrrrrrm....",
            "....Ryrryrrm....",
            "....Rrrrrrrm....",
            "....Rrrrrrrm....",
            "....krrrrrrk....",
            ".....kkrrkk.....",
            "....SSskksDD....",
            ".....SSsssD.....",
            ".....rrrrrr.....",
            "....SSssssDD....",
            "...SSSsssssDD...",
            "...SSSsssssDD...",
            "...RRrrrrrrmm...",
        ],
    ],
    sleeve: [SAND_LIGHT, SAND],
};

#[rustfmt::skip]
const CHRONICLER: Person = Person {
    bodies: [
        [
            "................",
            "......VPPp......",
            ".....VPPPPp.....",
            "....VPyPPyPp....",
            "....yyyyyyyO....",
            "....Wfoffofz....",
            "....WWffff4z....",
            "....WWWWWW4z....",
            "...VPWWWW4zPp...",
            "....PWWWW4zP....",
            "....yyWWW4yO....",
            "....VPPW4PPp....",
            "...VVPPPPPPpp...",
            "...VVPPPPPPpp...",
            "....VPPPPPPp....",
        ],
        [
            "................",
            "......VPPp......",
            ".....VPPPPp.....",
            "....VyPPyPPp....",
            "....yyyyyyyO....",
            "....PWWfofof....",
            "....WWWffff4....",
            "....VWWWWWW4....",
            "...VVPWWWWW4....",
            "....VPWWWW4.....",
            "....yyyWWW4O....",
            "....VPPPW4Pp....",
            "...VVPPPPPPpp...",
            "...VVPPPPPPpp...",
            "....VPPPPPPp....",
        ],
        [
            "................",
            ".....VPPp.......",
            "....VPPPPp......",
            "....PyPPyPp.....",
            "....yyyyyyO.....",
            "....WWWffof.....",
            "....WWWWffff....",
            ".....PWWWWW4....",
            ".....VPWWWW4....",
            ".....VPPWWW4....",
            ".....yyyyW4.....",
            ".....VPPPPp.....",
            "....VVPPPPpp....",
            "....VVPPPPpp....",
            ".....VPPPPp.....",
        ],
        [
            "................",
            "......VPPp......",
            ".....VPPPPp.....",
            "....VPyPPyPp....",
            "....yyyyyyyO....",
            "....WWWWWW4f....",
            "....WWWWWW4f....",
            ".....W4W4W4.....",
            "...VVPPPPPPpp...",
            "....VPPPPPPp....",
            "....yyyyyyyO....",
            "....VPPpPPPp....",
            "...VVPPpPPPpp...",
            "...VVPPpPPPpp...",
            "....VPPPPPPp....",
        ],
        [
            "................",
            "......VPPp......",
            ".....VPPPPp.....",
            "....VPyPPyPp....",
            "....yyyyyyyO....",
            "....WWWWWW4z....",
            "....WWWWWW4z....",
            ".....W4W4W4.....",
            "...VVPPPPPPpp...",
            "....VPPPPPPp....",
            "....yyyyyyyO....",
            "....VPPppPPp....",
            "...VVPPppPPpp...",
            "...VVPPppPPpp...",
            "....VPPPPPPp....",
        ],
    ],
    sleeve: [VIOLET, PLUM],
};

#[rustfmt::skip]
const STORYTELLER: Person = Person {
    bodies: [
        [
            "................",
            "......UUuun.....",
            ".....UUuuuun....",
            "....UUuuuuun....",
            "...UUuuuuuunn...",
            "....BfoffofB....",
            "....Bffffffb....",
            "....tBBBBBBb....",
            "...UutBBBBbun...",
            "....UutBBbun....",
            "....yyyyyyyO....",
            "....Uuuuuuun....",
            "...UUuuuuuunn...",
            "...UUuuuuuunn...",
            ".....XX..XX.....",
        ],
        [
            "................",
            ".....UUuun......",
            "....UUuuuun.....",
            "....UUuuuuun....",
            "....UUuuuuunn...",
            "....BBffofof....",
            "....tBBffffb....",
            ".....tBBBBBb....",
            "...UUutBBBb.....",
            "....UUutBbn.....",
            "....yyyyyyyO....",
            "....UUuuuuun....",
            "...UUuuuuuunn...",
            "...UUuuuuuunn...",
            ".....XXB.XXB....",
        ],
        [
            "................",
            ".....UUun.......",
            "....UUuuun......",
            "....UUuuuun.....",
            "....UUuuuuunn...",
            "....BBBffof.....",
            "....tBBBffff....",
            ".....tBBBBBb....",
            ".....UutBBBb....",
            ".....UuutBb.....",
            ".....yyyyyO.....",
            ".....Uuuuun.....",
            "....UUuuuunn....",
            "....UUuuuunn....",
            "......XXXB......",
        ],
        [
            "................",
            ".....UUuun......",
            "....UUuuuun.....",
            "....UUuuuuun....",
            "...UUuuuuuunn...",
            "....BBBBBBBf....",
            "....tBBBBBbB....",
            ".....tBBBBb.....",
            "...UUuuuuuunn...",
            "....UUuuuunn....",
            "....yyyyyyyO....",
            "....UUuunuun....",
            "...UUuuunuunn...",
            "...UUuuunuunn...",
            ".....XX..XX.....",
        ],
        [
            "................",
            "......UUuun.....",
            ".....UUuuuun....",
            "....UUuuuuun....",
            "...UUuuuuuunn...",
            "....BBBBBBBb....",
            "....tBBBBBBb....",
            ".....tBBBBb.....",
            "...UUuuuuuunn...",
            "....UUuuuunn....",
            "....yyyyyyyO....",
            "....UUunnuun....",
            "...UUuunnuunn...",
            "...UUuunnuunn...",
            ".....XX..XX.....",
        ],
    ],
    sleeve: [SKY, BLUE],
};

#[rustfmt::skip]
const KEEPER: Person = Person {
    bodies: [
        [
            "...H........j...",
            "...HHAOOOOjj....",
            "....AOOOOOOa....",
            "....AOaOOaOa....",
            "....AOOOOOOa....",
            "....Ofoffofa....",
            "....Offffffa....",
            ".....OffffO.....",
            "...tAOOOOOOab...",
            "....tBAOOaBb....",
            "....rrryyrrr....",
            "....tBBtBBBb....",
            "....tBBtBBBb....",
            ".....tB..Bb.....",
            ".....XX..XX.....",
        ],
        [
            "....H......j....",
            "....HAOOOOj.....",
            "....AOOOOOOa....",
            "....AaOOaOOa....",
            "....AOOOOOOO....",
            "....AOOfofof....",
            "....AOOffffa....",
            ".....AOOfff.....",
            "...tAOOOOOOa....",
            "....tBAOOab.....",
            "....rrrryyrr....",
            "....tBBBtBBb....",
            "....tBBBtBBb....",
            ".....BX..BX.....",
            ".....XXB.XXB....",
        ],
        [
            "...H............",
            "...HHAOOO.......",
            "....AOOOOOa.....",
            "....AaOaOOOa....",
            "....AOOOOOOa....",
            "....AOOOfof.....",
            "....aOOOffff....",
            ".....AOOOff.....",
            ".....AOOOOa.....",
            ".....tBOOab.....",
            ".....rrrryr.....",
            ".....tBBtBb.....",
            ".....tBBtBb.....",
            "......BXX.......",
            "......XXXB......",
        ],
        [
            "....H......j....",
            "....HAOOOOj.....",
            "....AOOaOOOa....",
            "....AaOOaOOa....",
            "....AOOaOOOa....",
            "....AaOOaOOf....",
            "....AOOaOOaf....",
            ".....AOOOOa.....",
            "...tAOOaOOOab...",
            "....tBAOOaBb....",
            "....rrrrrrrr....",
            "....tBBBBBBb....",
            "....tBBBbBBb....",
            ".....BX..BX.....",
            ".....XX..XX.....",
        ],
        [
            "...H........j...",
            "...HHAOOOOjj....",
            "....AOOaaOOa....",
            "....AaOOOOaa....",
            "....AOOaaOOa....",
            "....AaOOOOaa....",
            "....AOOaaOOa....",
            ".....AOOOOa.....",
            "...tAOOaaOOab...",
            "....tBAOOaBb....",
            "....rrrrrrrr....",
            "....tBBBBBBb....",
            "....tBBbBBBb....",
            ".....BX..BX.....",
            ".....XX..XX.....",
        ],
    ],
    sleeve: [BARK, BARK_DARK],
};

/// A point of a figure: forward, left, up.
type Point = [f32; 3];

const HALF: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// The sine and cosine of each facing's turn from the camera.
const TURNS: [(f32, f32); FACINGS] = [
    (0.0, 1.0),
    (HALF, HALF),
    (1.0, 0.0),
    (HALF, -HALF),
    (0.0, -1.0),
    (-HALF, -HALF),
    (-1.0, 0.0),
    (-HALF, HALF),
];
/// How far down the screen a pixel toward the camera is.
const TILT: f32 = 0.35;
/// The row a body's feet stand on, and the height of its shoulders.
const GROUND: f32 = 15.0;
const SHOULDER: f32 = 6.4;

/// The point `reach` pixels from `at`, by the sine and cosine of the angle
/// from straight up toward forward.
fn swung(at: Point, (sin, cos): (f32, f32), reach: f32) -> Point {
    [at[0] + sin * reach, at[1], at[2] + cos * reach]
}

/// One frame of a figure, seen from one side.
struct Scene<'a> {
    who: &'a Person,
    side: usize,
    /// What the body hides, and what is in front of it.
    behind: Canvas,
    front: Canvas,
    /// Whether they are speaking, and which way they glance.
    mouth: bool,
    glance: i32,
}

impl<'a> Scene<'a> {
    fn new(who: &'a Person, side: usize) -> Self {
        let blank = || Canvas::new((SIZE + 2 * ROOM) as u32, (SIZE + 2 * ROOM) as u32);
        Self { who, side, behind: blank(), front: blank(), mouth: false, glance: 0 }
    }

    /// Where `point` is seen: right, down, and how near the camera.
    fn seen(&self, [forward, left, up]: Point) -> (i32, i32, f32) {
        let (sin, cos) = TURNS[self.side];
        let near = forward * cos - left * sin;
        let across = 8.0 + forward * sin + left * cos;
        // A hair off the border between two pixels, so both sides round alike.
        ((across - 0.01).floor() as i32, (GROUND - up + near * TILT).floor() as i32, near)
    }

    fn layer(&mut self, near: f32) -> &mut Canvas {
        if near < -0.3 { &mut self.behind } else { &mut self.front }
    }

    fn dot(&mut self, at: Point, color: Rgba) {
        let (x, y, near) = self.seen(at);
        self.layer(near).set(x + ROOM, y + ROOM, color);
    }

    fn line(&mut self, from: Point, to: Point, color: Rgba) {
        for step in 0..=24 {
            let t = step as f32 / 24.0;
            self.dot([0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * t), color);
        }
    }

    /// A small picture facing the camera whichever way they turn, its middle
    /// at `at`.
    fn stamp(&mut self, at: Point, rows: &[&str]) {
        let art = art_keyed(rows, &KEYS);
        let (x, y, near) = self.seen(at);
        let corner = (x + ROOM - art.width() as i32 / 2, y + ROOM - art.height() as i32 / 2);
        self.layer(near).blit(&art, corner.0, corner.1);
    }

    /// An arm from its shoulder (`side` 1 the left, -1 the right) to `hand`.
    fn arm(&mut self, side: f32, hand: Point) {
        self.gloved(side, hand, SKIN);
    }

    /// An arm whose hand is `glove`.
    fn gloved(&mut self, side: f32, hand: Point, glove: Rgba) {
        let shoulder = [0.0, 3.9 * side, SHOULDER];
        let elbow = [
            (hand[0] - 1.0) * 0.45,
            (shoulder[1] + hand[1]) * 0.5 + 0.7 * side,
            (shoulder[2] + hand[2]) * 0.5 - 0.6,
        ];
        let [lit, shade] = self.who.sleeve;
        for (from, to) in [(shoulder, elbow), (elbow, hand)] {
            for (drop, color) in [(1.0, shade), (0.0, lit)] {
                let lower = |[x, y, z]: Point| [x, y, z - drop];
                self.line(lower(from), lower(to), color);
            }
        }
        // The hand, two pixels wide, over the cuff.
        let (x, y, near) = self.seen(hand);
        let inward = if x >= SIZE / 2 { -1 } else { 1 };
        let layer = self.layer(near);
        layer.set(x + ROOM, y + ROOM, glove);
        layer.set(x + inward + ROOM, y + ROOM, glove);
    }

    /// A flat thing about `middle`, from -1 to 1 along `across` and `along`,
    /// coloured by where on it.
    fn sheet(&mut self, middle: Point, across: Point, along: Point, color: impl Fn(f32, f32) -> Rgba) {
        for v in -8..=8 {
            for u in -8..=8 {
                let (u, v) = (u as f32 / 8.0, v as f32 / 8.0);
                self.dot([0, 1, 2].map(|i| middle[i] + across[i] * u + along[i] * v), color(u, v));
            }
        }
    }

    /// An open book held out at `middle`, bound in `cover`, its page `turned`
    /// from the right (0) to the left (1).
    fn book(&mut self, middle: Point, cover: Rgba, turned: Option<f32>) {
        let (across, along) = ([0.0, 3.0, 0.0], [1.5, 0.0, -0.8]);
        let under = [middle[0], middle[1], middle[2] - 1.0];
        self.sheet(under, across, along, |_, _| cover);
        self.sheet(middle, across, along, |u, v| match () {
            () if u.abs() < 0.2 => SAND,
            () if u.abs() < 0.8 && v.abs() < 0.4 => STONE_LIGHT,
            () => SAND_LIGHT,
        });
        if let Some(turned) = turned {
            let lean = (turned * 2.0 - 1.0) * 2.0;
            let top = middle[2] + 2.2 - lean.abs() * 0.5;
            for forward in [-1.0, 0.0, 1.0] {
                let foot = [middle[0] + forward, 0.0, middle[2] + 0.6 - forward * 0.5];
                self.line(foot, [foot[0], lean, top - forward * 0.5], WHITE);
            }
        }
    }

    /// The body as this side sees it.
    fn body(&self) -> Canvas {
        let mirrored = self.side > FACINGS / 2;
        let from = if mirrored { FACINGS - self.side } else { self.side };
        let rows = self.who.bodies[from].iter().map(|row| {
            if !mirrored {
                return (*row).to_string();
            }
            let turned = |c: char| {
                TONES
                    .iter()
                    .find_map(|&(lit, dark)| match c {
                        _ if c == lit => Some(dark),
                        _ if c == dark => Some(lit),
                        _ => None,
                    })
                    .unwrap_or(c)
            };
            row.chars().rev().map(turned).collect()
        });
        let rows: Vec<String> = rows.collect();
        let mut body = art_keyed(&rows.iter().map(String::as_str).collect::<Vec<_>>(), &KEYS);
        self.face(&mut body);
        body
    }

    /// Opens the mouth and turns the eyes, where the face shows.
    fn face(&self, body: &mut Canvas) {
        const EYES: i32 = 5;
        let eyes: Vec<i32> = (0..SIZE).filter(|&x| body.get(x, EYES) == OUTLINE).collect();
        let Some((&first, &last)) = eyes.first().zip(eyes.last()) else { return };
        if self.mouth {
            let ahead = match self.side {
                1 | 7 => [first + 1, first + 1],
                _ if eyes.len() == 1 => [first, first],
                _ => [first + 1, last - 1],
            };
            for x in ahead {
                body.set(x, EYES + 2, MAROON);
            }
        }
        // Both or neither: only over skin, and never onto the face's edge.
        let free =
            |x: i32| body.get(x + self.glance, EYES) == SKIN && body.get(x + 2 * self.glance, EYES)[3] > 0;
        if self.glance != 0 && eyes.iter().all(|&x| free(x)) {
            for &x in &eyes {
                body.set(x, EYES, SKIN);
            }
            for &x in &eyes {
                body.set(x + self.glance, EYES, OUTLINE);
            }
        }
    }

    /// The whole figure, with [`ROOM`] round it.
    fn finish(self) -> Canvas {
        let body = self.body();
        let mut whole = self.behind;
        whole.blit(&body, ROOM, ROOM);
        whole.blit(&self.front, 0, 0);
        whole
    }
}

/// The frames of `person` from every side, `per` a side, each posed by `pose`,
/// with [`ROOM`] round them.
fn roomy(person: &Person, per: usize, pose: fn(&mut Scene, usize)) -> Vec<Canvas> {
    (0..FACINGS)
        .flat_map(|side| {
            (0..per).map(move |frame| {
                let mut scene = Scene::new(person, side);
                pose(&mut scene, frame);
                scene.finish()
            })
        })
        .collect()
}

/// The same, each cut to its frame.
fn turned(person: &Person, per: usize, pose: fn(&mut Scene, usize)) -> Vec<Canvas> {
    roomy(person, per, pose)
        .iter()
        .map(|whole| {
            let mut frame = Canvas::new(SIZE as u32, SIZE as u32);
            frame.blit(whole, -ROOM, -ROOM);
            frame
        })
        .collect()
}

/// The talking hand: out to the side, up, and down again. `side` as in
/// [`Scene::arm`].
fn gesture(frame: usize, side: f32) -> Point {
    let (forward, out, up) = [(3.4, 5.0, 7.0), (3.0, 5.6, 8.6), (3.6, 5.0, 7.4), (4.0, 3.8, 5.2)][frame];
    [forward, out * side, up]
}

/// The mouth goes with the hand.
fn speak(scene: &mut Scene, frame: usize) {
    scene.mouth = frame.is_multiple_of(2);
}

/// The Smith's hammer in `hand`, its shaft leaning by the sine and cosine
/// `lean` from upright.
fn hammer(scene: &mut Scene, hand: Point, lean: (f32, f32)) {
    let head = swung(hand, lean, 3.6);
    scene.line(swung(hand, lean, -1.0), head, BARK_DARK);
    let across = (lean.1, -lean.0);
    for (out, face) in [(0.0, STONE), (1.0, STEEL)] {
        let middle = swung(head, lean, out);
        scene.line(swung(middle, across, -1.4), swung(middle, across, 1.4), face);
    }
    scene.dot(swung(head, across, 1.4), STONE_DARK);
}

/// He lifts his hammer, brings it down on the hot iron he holds, twice, and
/// rests.
fn smith_works(scene: &mut Scene, frame: usize) {
    // How far the hand is raised, and the shaft's lean.
    const LOW: (f32, (f32, f32)) = (4.6, (0.95, 0.3));
    const HALFWAY: (f32, (f32, f32)) = (6.2, (0.6, 0.8));
    const HIGH: (f32, (f32, f32)) = (8.4, (-0.9, 0.44));
    const STROKES: [(f32, (f32, f32)); IDLE] = [LOW, HALFWAY, HIGH, HIGH, LOW, HALFWAY, HIGH, LOW];
    let (up, lean) = STROKES[frame];
    let left = [3.4, 2.6, 4.0];
    scene.arm(1.0, left);
    scene.line([4.4, 1.8, 3.6], [5.6, -1.0, 3.4], ORANGE);
    scene.dot([5.6, -1.0, 3.4], CREAM);
    let hand = [2.2, -3.6, up];
    hammer(scene, hand, lean);
    scene.arm(-1.0, hand);
    if frame == 4 || frame == 7 {
        for (at, color) in [([6.0, 1.4, 5.6], GOLD), ([6.6, -1.6, 6.4], CREAM), ([5.6, 3.0, 4.6], ORANGE)] {
            scene.dot(at, color);
        }
    }
}

fn smith_talks(scene: &mut Scene, frame: usize) {
    speak(scene, frame);
    let hand = [1.6, -4.2, 4.4];
    hammer(scene, hand, (0.95, 0.3));
    scene.arm(-1.0, hand);
    scene.arm(1.0, gesture(frame, 1.0));
}

/// The Quartermaster goes down the list with a finger, then turns the page.
fn quartermaster_works(scene: &mut Scene, frame: usize) {
    let turned = [None, None, None, None, None, Some(0.0), Some(0.5), Some(1.0)][frame];
    scene.glance = [-1, -1, 0, 0, 0, 0, 0, 0][frame];
    scene.arm(1.0, [3.4, 3.4, 4.4]);
    scene.book([4.6, 0.0, 5.2], BARK_DARK, turned);
    let hand = [
        [4.0, -1.6, 6.2],
        [4.4, -1.6, 6.0],
        [4.8, -1.6, 5.8],
        [5.2, -1.6, 5.4],
        [4.6, -2.6, 5.4],
        [4.4, -2.2, 6.6],
        [4.0, -0.6, 7.8],
        [4.4, -2.6, 5.6],
    ][frame];
    scene.arm(-1.0, hand);
}

fn quartermaster_talks(scene: &mut Scene, frame: usize) {
    speak(scene, frame);
    // The ledger shut, under the arm.
    scene.arm(1.0, [2.4, 3.8, 3.6]);
    scene.sheet([2.6, 4.2, 4.6], [1.8, 0.0, 0.0], [0.0, 0.0, 1.8], |u, v| {
        if v > 0.7 || u > 0.8 { SAND_LIGHT } else { BARK_DARK }
    });
    scene.arm(-1.0, gesture(frame, -1.0));
}

/// The Alchemist's plait, over the left shoulder, its end `swayed`.
fn plait(scene: &mut Scene, swayed: f32) {
    let links = [[2.0, 3.0, 8.0], [2.8, 3.0, 7.0], [3.2, 2.9, 6.0], [3.2, 2.8, 5.0], [3.2, 2.7, 4.0]];
    for (i, link) in links.into_iter().enumerate() {
        let drift = swayed * i as f32 * 0.25;
        scene.dot([link[0], link[1] + drift, link[2]], if i % 2 == 0 { STONE_LIGHT } else { STONE });
    }
}

const FLASK: [[&str; 4]; 2] = [[".i.", ".i.", "RRr", "rrm"], [".R.", ".i.", "RYr", "rrm"]];

/// The Alchemist stirs round and round.
fn alchemist_works(scene: &mut Scene, frame: usize) {
    let (sin, cos) = [
        (0.0, 1.0),
        (0.7, 0.7),
        (1.0, 0.0),
        (0.7, -0.7),
        (0.0, -1.0),
        (-0.7, -0.7),
        (-1.0, 0.0),
        (-0.7, 0.7),
    ][frame];
    scene.arm(1.0, [2.2, 4.2, 4.6]);
    scene.stamp([2.8, 4.6, 6.4], &FLASK[frame / 2 % 2]);
    plait(scene, sin);
    let hand = [3.4 + cos * 0.6, -3.0 + sin * 0.9, 6.0];
    let bowl = [5.4 + cos * 1.2, -2.8 + sin * 2.2, 2.4];
    scene.line([hand[0] - 0.6, hand[1], 8.0], bowl, BARK);
    scene.dot(bowl, STEEL);
    scene.dot([bowl[0], bowl[1] + 1.0, bowl[2]], STONE_LIGHT);
    scene.arm(-1.0, hand);
}

fn alchemist_talks(scene: &mut Scene, frame: usize) {
    speak(scene, frame);
    plait(scene, [0.0, 1.0, 0.0, -1.0][frame]);
    // The ladle at rest, and the flask held up and shaken.
    let rest = [2.0, 4.0, 4.4];
    scene.line([2.4, 4.2, 1.4], [1.8, 4.0, 7.0], BARK);
    scene.dot([2.4, 4.4, 1.4], STEEL);
    scene.arm(1.0, rest);
    let hand = gesture(frame, -1.0);
    scene.stamp([hand[0], hand[1], hand[2] + 2.0], &FLASK[frame % 2]);
    scene.arm(-1.0, hand);
}

/// The ends of the Tailor's headscarf, tied behind.
fn scarf(scene: &mut Scene, swayed: f32) {
    scene.line([-3.6, 0.4, 9.4], [-4.8, 1.0 + swayed, 6.6], CORAL);
    scene.line([-3.6, -0.4, 9.4], [-4.4, -0.8 + swayed, 7.4], RED);
}

/// A width of blue cloth hung between two hands, its hem `blown` forward.
fn cloth(scene: &mut Scene, [left, right]: [Point; 2], blown: f32) {
    let middle = [0, 1, 2].map(|i| (left[i] + right[i]) * 0.5);
    let across = [0, 1, 2].map(|i| (left[i] - right[i]) * 0.5);
    for row in 0..=7 {
        let down = row as f32 * 0.5;
        let at = [middle[0] + blown * down * 0.3, middle[1], middle[2] - down];
        scene.sheet(at, across, [0.0; 3], |u, _| match () {
            () if row == 6 => ICE,
            () if row > 6 => NAVY,
            () if (u * 2.0 + down * 0.5).rem_euclid(1.6) < 0.5 => BLUE,
            () => SKY,
        });
    }
}

/// The Tailor holds up a cloth, shakes it out and looks it over.
fn tailor_works(scene: &mut Scene, frame: usize) {
    let (lift, blown) =
        [(0.0, 0.0), (0.6, 0.0), (1.4, 0.2), (1.8, 0.8), (0.6, 1.3), (0.0, 0.6), (0.0, -0.3), (0.0, 0.0)]
            [frame];
    scene.glance = [0, 1, 0, 0, 0, 0, -1, -1][frame];
    scarf(scene, blown);
    let hands = [[3.0, 3.6, 5.6 + lift], [4.8, -3.0, 5.6 + lift]];
    cloth(scene, hands, blown);
    scene.arm(1.0, hands[0]);
    scene.arm(-1.0, hands[1]);
}

fn tailor_talks(scene: &mut Scene, frame: usize) {
    speak(scene, frame);
    scarf(scene, [0.0, 0.8, 0.0, -0.8][frame]);
    // The cloth over the arm.
    scene.arm(1.0, [3.4, 3.6, 5.0]);
    cloth(scene, [[2.0, 4.6, 4.8], [4.0, 3.0, 4.8]], 0.0);
    scene.arm(-1.0, gesture(frame, -1.0));
}

/// A blue quill in `hand`.
fn quill(scene: &mut Scene, hand: Point) {
    scene.line([hand[0], hand[1], hand[2] + 1.0], [hand[0] - 2.4, hand[1] - 1.6, hand[2] + 2.6], SKY);
}

/// The Chronicler writes a line, and looks up for the next.
fn chronicler_works(scene: &mut Scene, frame: usize) {
    scene.glance = [0, 0, 0, 0, 0, 1, 1, 0][frame];
    scene.arm(1.0, [3.4, 3.4, 4.4]);
    scene.book([4.6, 0.0, 5.0], MAROON, None);
    let hand = [
        [4.6, -0.2, 5.8],
        [4.6, -0.9, 6.2],
        [4.6, -1.6, 5.8],
        [4.6, -2.3, 6.2],
        [4.0, -3.4, 6.6],
        [3.0, -4.0, 7.6],
        [3.0, -4.0, 8.0],
        [4.2, -2.4, 7.0],
    ][frame];
    quill(scene, hand);
    scene.arm(-1.0, hand);
}

fn chronicler_talks(scene: &mut Scene, frame: usize) {
    speak(scene, frame);
    scene.arm(1.0, [2.4, 3.8, 3.6]);
    scene.sheet([2.6, 4.2, 4.6], [1.8, 0.0, 0.0], [0.0, 0.0, 1.8], |u, v| match () {
        () if v > 0.7 || u > 0.8 => SAND_LIGHT,
        () if u.abs() < 0.3 && v.abs() < 0.3 => GOLD,
        () => MAROON,
    });
    let hand = gesture(frame, -1.0);
    quill(scene, hand);
    scene.arm(-1.0, hand);
}

/// The feather in the Storyteller's cap, its tip `swayed`.
fn feather(scene: &mut Scene, swayed: f32) {
    let foot = [-1.4, 2.6, 11.0];
    let tip = [-3.4 + swayed * 0.6, 4.2, 12.8 - swayed.abs() * 0.4];
    scene.line(foot, tip, RED);
    scene.dot([foot[0] - 1.0, foot[1] + 0.2, foot[2] + 1.6], CORAL);
    scene.dot(tip, CORAL);
}

/// The lute across the lap, its neck up to the left.
fn lute(scene: &mut Scene) {
    let (belly, head) = ([3.6, -1.4, 4.4], [2.8, 5.4, 7.6]);
    scene.line(belly, head, BARK_DARK);
    scene.dot(head, COAL);
    let rows: &[&str] = if TURNS[scene.side].1 > 0.1 {
        &[".tt..", "tsst.", "tsks.", "tsst.", ".tt.."]
    } else {
        &[".tB.", "tBBb", "tBBb", ".Bb."]
    };
    scene.stamp(belly, rows);
}

/// The Storyteller strums, the fretting hand walking the neck.
fn storyteller_works(scene: &mut Scene, frame: usize) {
    scene.glance = [0, 0, 1, 1, 0, 0, -1, -1][frame];
    feather(scene, [0.0, 0.6, 1.0, 0.6, 0.0, -0.6, -1.0, -0.6][frame]);
    lute(scene);
    let along = [0.0, 0.0, 0.8, 0.8, 1.6, 1.6, 0.8, 0.8][frame];
    scene.arm(1.0, [3.4, 3.0 + along, 6.0 + along * 0.4]);
    scene.arm(-1.0, [4.4, -2.0, [6.0, 3.8, 6.0, 3.8, 6.0, 5.0, 3.8, 5.0][frame]]);
}

fn storyteller_talks(scene: &mut Scene, frame: usize) {
    speak(scene, frame);
    feather(scene, [0.0, 1.0, 0.0, -1.0][frame]);
    lute(scene);
    scene.arm(1.0, [3.4, 3.4, 6.2]);
    scene.arm(-1.0, gesture(frame, -1.0));
}

const FISH: [[&str; 6]; 2] =
    [["u.u", ".u.", ".U.", "UiU", "UkU", ".U."], ["uu.", ".u.", ".U.", "UiU", "UkU", "U.."]];

/// The Keeper dangles a fish by its tail, higher and higher, and lets it down.
fn keeper_works(scene: &mut Scene, frame: usize) {
    let up = [6.6, 7.2, 8.2, 9.4, 9.8, 9.4, 8.0, 7.0][frame];
    scene.glance = [0, 0, 0, -1, -1, -1, 0, 0][frame];
    scene.arm(1.0, [2.0, 4.0, 3.8]);
    let hand = [4.6, -3.4, up];
    scene.stamp([hand[0] + 0.2, hand[1], hand[2] - 3.0], &FISH[frame % 2]);
    scene.gloved(-1.0, hand, STONE);
}

fn keeper_talks(scene: &mut Scene, frame: usize) {
    speak(scene, frame);
    let hand = [3.4, -4.4, 6.6];
    scene.stamp([hand[0], hand[1], hand[2] - 3.0], &FISH[0]);
    scene.gloved(-1.0, hand, STONE);
    scene.arm(1.0, gesture(frame, 1.0));
}

pub fn smith_idle() -> Vec<Canvas> {
    turned(&SMITH, IDLE, smith_works)
}
pub fn smith_talk() -> Vec<Canvas> {
    turned(&SMITH, TALK, smith_talks)
}
pub fn quartermaster_idle() -> Vec<Canvas> {
    turned(&QUARTERMASTER, IDLE, quartermaster_works)
}
pub fn quartermaster_talk() -> Vec<Canvas> {
    turned(&QUARTERMASTER, TALK, quartermaster_talks)
}
pub fn alchemist_idle() -> Vec<Canvas> {
    turned(&ALCHEMIST, IDLE, alchemist_works)
}
pub fn alchemist_talk() -> Vec<Canvas> {
    turned(&ALCHEMIST, TALK, alchemist_talks)
}
pub fn tailor_idle() -> Vec<Canvas> {
    turned(&TAILOR, IDLE, tailor_works)
}
pub fn tailor_talk() -> Vec<Canvas> {
    turned(&TAILOR, TALK, tailor_talks)
}
pub fn chronicler_idle() -> Vec<Canvas> {
    turned(&CHRONICLER, IDLE, chronicler_works)
}
pub fn chronicler_talk() -> Vec<Canvas> {
    turned(&CHRONICLER, TALK, chronicler_talks)
}
pub fn storyteller_idle() -> Vec<Canvas> {
    turned(&STORYTELLER, IDLE, storyteller_works)
}
pub fn storyteller_talk() -> Vec<Canvas> {
    turned(&STORYTELLER, TALK, storyteller_talks)
}
pub fn keeper_idle() -> Vec<Canvas> {
    turned(&KEEPER, IDLE, keeper_works)
}
pub fn keeper_talk() -> Vec<Canvas> {
    turned(&KEEPER, TALK, keeper_talks)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever anyone holds, however high they raise it, stays inside the
    /// frame from every side.
    #[test]
    fn nothing_of_the_camps_people_is_cut_off() {
        type Act = (&'static str, &'static Person, usize, fn(&mut Scene, usize));
        let acts: [Act; 14] = [
            ("smith works", &SMITH, IDLE, smith_works),
            ("smith talks", &SMITH, TALK, smith_talks),
            ("quartermaster works", &QUARTERMASTER, IDLE, quartermaster_works),
            ("quartermaster talks", &QUARTERMASTER, TALK, quartermaster_talks),
            ("alchemist works", &ALCHEMIST, IDLE, alchemist_works),
            ("alchemist talks", &ALCHEMIST, TALK, alchemist_talks),
            ("tailor works", &TAILOR, IDLE, tailor_works),
            ("tailor talks", &TAILOR, TALK, tailor_talks),
            ("chronicler works", &CHRONICLER, IDLE, chronicler_works),
            ("chronicler talks", &CHRONICLER, TALK, chronicler_talks),
            ("storyteller works", &STORYTELLER, IDLE, storyteller_works),
            ("storyteller talks", &STORYTELLER, TALK, storyteller_talks),
            ("keeper works", &KEEPER, IDLE, keeper_works),
            ("keeper talks", &KEEPER, TALK, keeper_talks),
        ];
        let mut cut = Vec::new();
        for (name, person, per, pose) in acts {
            for (i, whole) in roomy(person, per, pose).iter().enumerate() {
                let inside = ROOM..ROOM + SIZE;
                let size = SIZE + 2 * ROOM;
                for (x, y) in (0..size).flat_map(|y| (0..size).map(move |x| (x, y))) {
                    if whole.get(x, y)[3] > 0 && !(inside.contains(&x) && inside.contains(&y)) {
                        cut.push(format!(
                            "{name}, side {}, frame {}: {},{}",
                            i / per,
                            i % per,
                            x - ROOM,
                            y - ROOM
                        ));
                    }
                }
            }
        }
        assert!(cut.is_empty(), "{cut:#?}");
    }
}
