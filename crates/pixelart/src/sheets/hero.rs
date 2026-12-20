//! The six heroes, 16x16 and facing right, each told apart at a glance by
//! the shape of their head and what they hold. Tamrin, the Wyrmwarden: an
//! open steel helm with a red crest, a red cloak and a blue tunic, with a
//! sword, a greatsword or a spear. Tozgun, the Ranger: a peaked teal hood
//! and a red-fletched quiver, with a longbow, a crossbow or a glaive. Odhan,
//! the Emberseer: a tall violet hat flopping back over its brim, a white
//! beard and a bell-shaped robe, with an ember staff, a tome or a meteor
//! rod. Yildra, the Duelist: a snug charcoal hood and a sky-blue scarf
//! streaming behind, with daggers, a katana or throwing knives. Taskurt,
//! the Bastion: a flat steel great helm with a gold fin, a gold tabard and
//! a grey cloak, with a round shield and mace, a warhammer or a halberd.
//! Evrenya, the Wyrmcaller: a jade hood with two horns sweeping back and a
//! long sand robe, with a dragon-skull staff, a whistle or a flail.
//!
//! Each look is a body, a weapon drawn over it (with the arm that holds
//! it) and the legs, painted in the hero's own colours (see [`Look`]).

use crate::canvas::{Canvas, Rgba, rgb};
use crate::palette::{
    BLUE, GREEN, GREEN_DEEP, LIME, MAROON, OUTLINE, PLUM, RED, SKY, STONE, STONE_DARK, VIOLET, art,
};

/// The Ranger's hood and cloak: a deep forest teal, so the hero never melts
/// into the grass.
const HOOD: Rgba = rgb(0x256b78);
const HOOD_DEEP: Rgba = rgb(0x173f4c);
/// The sunlit edge of the Ranger's hood, so its peak stands out on grass.
const HOOD_LIGHT: Rgba = rgb(0x62bdb8);
/// The Wyrmcaller's hood: a bright dragon jade.
const JADE: Rgba = rgb(0x45b39a);
const JADE_DEEP: Rgba = rgb(0x2a7a6a);

/// The colours of `id`'s cloth that a dye recolours, each with the shade of
/// the dye it takes (0 light, 1 deep), if `id` is one of the heroes:
/// Tamrin's cloak, crest and tunic, Tozgun's hood and mantle, Odhan's hat
/// and robe, Yildra's scarf and sash, Taskurt's cloak and shield face,
/// Evrenya's hood and mantle. The first two are the
/// hero's own colours, light then deep.
pub fn cloth_parts(id: crate::SpriteId) -> Option<&'static [(Rgba, usize)]> {
    use crate::SpriteId::*;
    match id {
        HeroIdle | HeroWalk | HeroStrike | HeroIdleGreatsword | HeroWalkGreatsword | HeroStrikeGreatsword
        | HeroIdleSpear | HeroWalkSpear | HeroStrikeSpear => {
            Some(&[(RED, 0), (MAROON, 1), (SKY, 0), (BLUE, 1)])
        }
        HeroIdleRanger
        | HeroWalkRanger
        | HeroStrikeRanger
        | HeroTumbleRanger
        | HeroIdleRangerCrossbow
        | HeroWalkRangerCrossbow
        | HeroStrikeRangerCrossbow
        | HeroTumbleRangerCrossbow
        | HeroIdleRangerGlaive
        | HeroWalkRangerGlaive
        | HeroStrikeRangerGlaive
        | HeroTumbleRangerGlaive => Some(&[(HOOD, 0), (HOOD_DEEP, 1), (HOOD_LIGHT, 0)]),
        HeroIdleEmberseer
        | HeroWalkEmberseer
        | HeroStrikeEmberseer
        | HeroIdleEmberseerTome
        | HeroWalkEmberseerTome
        | HeroStrikeEmberseerTome
        | HeroIdleEmberseerRod
        | HeroWalkEmberseerRod
        | HeroStrikeEmberseerRod => Some(&[(VIOLET, 0), (PLUM, 1)]),
        HeroIdleDuelist
        | HeroWalkDuelist
        | HeroStrikeDuelist
        | HeroIdleDuelistKatana
        | HeroWalkDuelistKatana
        | HeroStrikeDuelistKatana
        | HeroIdleDuelistKnives
        | HeroWalkDuelistKnives
        | HeroStrikeDuelistKnives => Some(&[(SKY, 0), (BLUE, 1)]),
        HeroIdleBastion
        | HeroWalkBastion
        | HeroStrikeBastion
        | HeroIdleBastionHammer
        | HeroWalkBastionHammer
        | HeroStrikeBastionHammer
        | HeroIdleBastionHalberd
        | HeroWalkBastionHalberd
        | HeroStrikeBastionHalberd => Some(&[(STONE, 0), (STONE_DARK, 1)]),
        HeroIdleWyrmcaller
        | HeroWalkWyrmcaller
        | HeroStrikeWyrmcaller
        | HeroIdleWyrmcallerWhistle
        | HeroWalkWyrmcallerWhistle
        | HeroStrikeWyrmcallerWhistle
        | HeroIdleWyrmcallerFlail
        | HeroWalkWyrmcallerFlail
        | HeroStrikeWyrmcallerFlail => Some(&[(JADE, 0), (JADE_DEEP, 1)]),
        _ => None,
    }
}

/// The hero's own cloth colours, light then deep (see [`cloth_parts`]).
pub fn cloth(id: crate::SpriteId) -> Option<[Rgba; 2]> {
    cloth_parts(id).map(|parts| [parts[0].0, parts[1].0])
}

/// Tamrin, without his sword arm: an open steel helm with a nasal guard and
/// a red crest running back over it, a red cloak, steel pauldron, blue
/// tunic and gold-buckled belt.
const KNIGHT: [&str; 11] = [
    ".....rrrr.......",
    "...rr2344w......",
    "...r2233443.....",
    "....12233332....",
    "....12fofof.....",
    "...m11ffff......",
    "..mrr1uUu23.....",
    "..mrruUUu32.....",
    "..mrruuUuu......",
    "..mmrbbybbb.....",
    "..mm.uuUuuu.....",
];

/// His sword held upright before him, a broad blade with a gold guard.
const SWORD: [&str; 11] = [
    "...........4....",
    "...........w3...",
    "...........w3...",
    "...........w3...",
    "...........w3...",
    "...........w3...",
    "...........w3...",
    "..........yyyy..",
    ".........uff....",
    "...........y....",
    "................",
];

/// Strike: the sword swept forward, level with the belt.
const SWORD_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "...........y....",
    ".........ufywwww",
    "...........y3333",
    "................",
];

/// A greatsword held upright, its wide blade above the helm.
const GREATSWORD: [&str; 11] = [
    "...........w4...",
    "..........w443..",
    "..........w443..",
    "..........w443..",
    "..........w443..",
    "..........w443..",
    "..........w443..",
    ".........yyyyyy.",
    ".........uffb...",
    "...........fb...",
    "............y...",
];

/// Strike: the greatsword brought round in a wide, heavy sweep.
const GREATSWORD_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    ".............ww.",
    "...........ww444",
    "..........w44433",
    "..........y4433.",
    ".........uffy3..",
    "...........b....",
    "................",
];

/// A spear held upright: a steel leaf head and a red tassel on the haft.
const SPEAR: [&str; 11] = [
    "............w...",
    "...........w43..",
    "...........w43..",
    "............3...",
    "...........rBr..",
    "............B...",
    "............B...",
    "............B...",
    ".........uffB...",
    "............B...",
    "............b...",
];

/// Strike: the spear thrust out level, its head past his reach.
const SPEAR_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "..............w.",
    "..........r..w4.",
    ".........uffBBw4",
    "..........r...3.",
    "................",
];

/// Tozgun, without his bow arm: a peaked teal hood over a short mantle, a
/// quiver of red-fletched arrows over the back shoulder, a brown jerkin lit
/// tan down the front and a gold-buckled belt. Drawn in the art's greens,
/// turned teal (see [`RANGER_LOOK`]).
const RANGER: [&str; 11] = [
    "......gL........",
    ".....gGGL.......",
    "....gGGGGL......",
    "..Rw.gGGGGL.....",
    "..wRgGfofof.....",
    "...BggGffff.....",
    "...BggGGGGG.....",
    "...BBgBtttB.....",
    "....BBttttB.....",
    "....bbbbyb......",
    "....BtttBB......",
];

/// A longbow taller than he is, held out in front, its string towards him.
const LONGBOW: [&str; 11] = [
    "...........B....",
    "...........tB...",
    "...........t.B..",
    "...........t.B..",
    "...........t.B..",
    "..........ffBb..",
    "...........t.B..",
    "...........t.B..",
    "...........t.B..",
    "...........tB...",
    "...........B....",
];

/// Strike: the bow at full draw, the string pulled back to the cheek and an
/// arrow nocked.
const LONGBOW_BLOW: [&str; 11] = [
    "............B...",
    "...........t.B..",
    "..........t...B.",
    ".........t....B.",
    "........t.....B.",
    "........fftttfb4",
    "........t.....B.",
    ".........t....B.",
    "..........t...B.",
    "...........t.B..",
    "............B...",
];

/// A crossbow levelled at the hip: a dark stock, a steel prod standing
/// upright at its front and a bolt laid on top.
const CROSSBOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    ".............4..",
    ".............3..",
    "........fBBBBB4.",
    ".........fb..3..",
    ".............2..",
    "................",
];

/// Strike: the crossbow kicking up as it looses, a flash at the prod.
const CROSSBOW_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "..............Y.",
    ".............4YY",
    "............BYwY",
    "..........BBB3Y.",
    "........fBb..2..",
    ".........f......",
    "................",
    "................",
];

/// A glaive raised over the shoulder, ready to throw: a four-bladed steel
/// disc with a dark hub, held high.
const GLAIVE: [&str; 11] = [
    "...........4....",
    "..........34w...",
    "...........k43..",
    "..........w43...",
    "...........f....",
    "...........f....",
    "..........f.....",
    "................",
    "................",
    "................",
    "................",
];

/// Strike: the arm flung forward, the glaive just thrown.
const GLAIVE_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "..........ffff..",
    "................",
    "................",
    "................",
    "................",
];

/// Odhan, without his staff arm: a tall violet hat whose tip flops back
/// over a wide brim and a gold band, a white beard over a violet robe
/// that widens to a bell, and a gold sash. The robe falls to his
/// feet (see [`EMBERSEER_LOOK`]).
const EMBERSEER: [&str; 11] = [
    "...pp...........",
    "....pP..........",
    "....pPP.........",
    "...ppyyy........",
    "..pppPPPPPP.....",
    "....wwfofof.....",
    "...pPwwwwww.....",
    "..pPPPPwwwP.....",
    "..pPPPPPwPP.....",
    "..ppPyyyyyPP....",
    "..ppPPPPyPPP....",
];

/// A tall staff held out in front, an ember burning in its crook.
const EMBER_STAFF: [&str; 11] = [
    "...........yO...",
    "..........OYyO..",
    "...........Oy...",
    "...........bB...",
    "............B...",
    "............B...",
    "............B...",
    "..........ffB...",
    "............B...",
    "............B...",
    "............b...",
];

/// Strike: the staff thrust forward, its ember flaring.
const EMBER_STAFF_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "..............O.",
    ".............yYO",
    "............OYYy",
    "..........ffBbYO",
    ".............Oy.",
    "................",
    "................",
];

/// An open red tome held out in front, a flame dancing over its pages.
const TOME: [&str; 11] = [
    "................",
    "................",
    "................",
    "............O...",
    "...........OyO..",
    "...........yYO..",
    "..........mSSSm.",
    "..........mrrrm.",
    ".........ff.....",
    "................",
    "................",
];

/// Strike: the tome's flame roaring out of its pages.
const TOME_BLOW: [&str; 11] = [
    "................",
    "...........O.O..",
    "...........yOyO.",
    "..........OYyYO.",
    "...........yYYyO",
    "...........OyYO.",
    "..........mSSSm.",
    "..........mrrrm.",
    ".........ff.....",
    "................",
    "................",
];

/// A meteor rod held up: a staff crowned with a cracked, glowing rock.
const METEOR_ROD: [&str; 11] = [
    "...........12...",
    "..........1O21..",
    "..........2yO1..",
    "...........12...",
    "............B...",
    "............B...",
    "............B...",
    "..........ffB...",
    "............B...",
    "............B...",
    "............b...",
];

/// Strike: the meteor rod brought down level, the glowing rock in front.
const METEOR_ROD_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    ".............12.",
    "............1yO1",
    ".........ffBBOY2",
    "............1O21",
    ".............1..",
    "................",
];

/// Yildra, without her blade arm: a snug charcoal hood lit grey on the
/// crown, a sky-blue scarf pulled up over the chin, its two tails streaming
/// out behind, a dark leather jerkin and a blue sash.
const DUELIST: [&str; 11] = [
    ".....k12........",
    "....k11222......",
    "...k11112223....",
    "...k11fffff2....",
    "...k11fofof.....",
    "UUuUUUUUUUu.....",
    ".Uu.kuUUuB......",
    "....kbBBBb......",
    "....kbBtBBb.....",
    "....kuUUuuk.....",
    "....kbBBBbb.....",
];

/// One dagger raised in the front hand, its twin worn at the hip.
const DAGGERS: [&str; 11] = [
    "................",
    "................",
    "............w...",
    "............w3..",
    "............w3..",
    "............w3..",
    "...........yyy..",
    "..........fff...",
    "................",
    "..........3.....",
    "..........w.....",
];

/// Strike: a lunge, the dagger stabbed out level.
const DAGGERS_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "............y...",
    "..........ffyww4",
    "............y33.",
    "..........3.....",
    "..........w.....",
];

/// A katana held high across the body, its black scabbard at the hip.
const KATANA: [&str; 11] = [
    "..............w.",
    ".............w3.",
    "............w3..",
    "...........w3...",
    "..........w3....",
    ".........w3.....",
    "........yy......",
    ".........ff.....",
    "..........k.....",
    "..........k.....",
    "..........k.....",
];

/// Strike: the katana cut through level, a streak of frost behind it.
const KATANA_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "...........IIII.",
    "............IIII",
    "..........ffywww",
    "............y333",
    "..........k.....",
    "..........k.....",
];

/// Three throwing knives fanned out in the front hand.
const KNIVES: [&str; 11] = [
    "................",
    "................",
    "...........w.w..",
    "..........w.w.w.",
    "...........4w4..",
    "...........yyy..",
    "..........fff...",
    "................",
    "................",
    "..........3.....",
    "..........w.....",
];

/// Strike: the arm flung out level, the knives just thrown.
const KNIVES_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "..........ffff..",
    "................",
    "..........3.....",
    "..........w.....",
];

/// Taskurt, without his weapon arm: a flat-topped steel great helm with an
/// eye slit, a gold ridge down its face and a gold fin on top, broad steel pauldrons, a gold tabard and a
/// stone-grey cloak (the stone greys are what a dye recolours).
const BASTION: [&str; 11] = [
    "......yy........",
    "....3334w3......",
    "...333444w......",
    "...33kkkkk......",
    "...3334y43......",
    "..1.333y333.....",
    "..1243yyy34.....",
    "..121yYyyyt.....",
    "..121yYyyt......",
    "..121bbybb......",
    "..12.yYyty......",
];

/// A big round shield held in front, steel-rimmed with a gold boss, and a
/// flanged mace raised above it.
const MACE_SHIELD: [&str; 11] = [
    ".............3..",
    "............343.",
    ".............3..",
    ".............B..",
    ".............B..",
    "..........4433..",
    ".........422223.",
    ".........42yy23.",
    ".........32yy23.",
    ".........322223.",
    "..........3333..",
];

/// Strike: the shield driven out in a bash, the mace drawn back.
const MACE_SHIELD_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "...........4433.",
    "..........422223",
    ".........f42yy23",
    ".........f32yy23",
    "..........322223",
    "...........3333.",
];

/// A two-handed warhammer held upright beside him, its steel head above
/// his shoulder.
const WARHAMMER: [&str; 11] = [
    "...........3444.",
    "...........3kk4.",
    "...........3334.",
    ".............B..",
    ".............B..",
    ".............B..",
    ".............B..",
    "...........ffB..",
    ".............B..",
    ".............B..",
    ".............b..",
];

/// Strike: the warhammer brought down in front of him, its head on the
/// ground.
const WARHAMMER_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "..........ff....",
    "...........fB...",
    "............B444",
    "............3kk4",
    "............3334",
];

/// A halberd held upright beside him: an axe blade and a spike above his
/// helm on a long haft.
const HALBERD: [&str; 11] = [
    ".............4..",
    ".............4w3",
    ".............B43",
    ".............B3.",
    ".............B..",
    ".............B..",
    ".............B..",
    "...........ffB..",
    ".............B..",
    ".............B..",
    ".............b..",
];

/// Strike: the halberd swept out level at his side, mid-spin.
const HALBERD_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "..............34",
    "...........ffBBw",
    "..............34",
    "..............3.",
    "................",
    "................",
];

/// The legs, drawn under the body in each hero's own colours: `A` is the
/// near leg and `Z` the far one (a shade darker, so the feet can be told
/// apart as they take turns), `X` and `Q` their boots, and `H` and `J` the
/// light and deep cloth of a robe or cloak hanging over them. The top row is
/// the hips, only seen when the body lifts.
const STAND: [&str; 3] = ["....ZZZAAAA.....", ".....ZZ..AA.....", ".....QQQ.XXX...."];
/// The strike's lunge: the near foot thrust far ahead, the far foot braced
/// behind.
const STRIDE_A: [&str; 3] = ["....ZZZAAAA.....", "...ZZ......AA...", "..QQ.......XXX.."];
/// The walk: the near foot planted ahead as the far foot pushes off behind,
/// the legs passing under the body with it a pixel up, then the far foot
/// ahead. The two legs are told apart by their shade, so each foot takes
/// its turn and the hero walks instead of hopping on both feet.
const CONTACT_A: [&str; 3] = ["....ZZZAAAA.....", "....ZZ...AA.....", "...QQ....XXX...."];
const PASS: [&str; 3] = ["....ZZZAAAA.....", ".....ZZAA.......", ".....QQXXX......"];
const CONTACT_B: [&str; 3] = ["....ZZZAAAA.....", "....AA...ZZ.....", "...XX....QQQ...."];

/// The same steps under a long robe: the hem sways a pixel forward and back
/// as the feet peek out from under it in turn.
const ROBE_STAND: [&str; 3] = ["...JJHHHHHH.....", "...JJHHHHHHH....", "....QQQ.XXX....."];
const ROBE_STRIDE_A: [&str; 3] = ["...JJHHHHHH.....", "..JJHHHHHHHHH...", "..QQ.......XXX.."];
const ROBE_CONTACT_A: [&str; 3] = ["...JJHHHHHH.....", "...JJHHHHHHHH...", "...QQ.....XXX..."];
const ROBE_PASS: [&str; 3] = ["...JJHHHHHH.....", "....JJHHHHHH....", ".....QQXXX......"];
const ROBE_CONTACT_B: [&str; 3] = ["...JJHHHHHH.....", "..JJHHHHHHH.....", "...XX.....QQQ..."];

/// How a hero wears the legs: the palette letters the leg templates are
/// painted in, whether a robe hangs over them, and the colours the whole
/// sprite is turned into afterwards (the hoods drawn in the art's greens).
struct Look {
    near: char,
    far: char,
    boot: char,
    boot_far: char,
    hem: char,
    hem_deep: char,
    robe: bool,
    recolor: &'static [(Rgba, Rgba)],
}

impl Look {
    fn legs(&self, rows: &[&str; 3]) -> Canvas {
        let rows: Vec<String> = rows
            .iter()
            .map(|row| {
                row.chars()
                    .map(|c| match c {
                        'A' => self.near,
                        'Z' => self.far,
                        'X' => self.boot,
                        'Q' => self.boot_far,
                        'H' => self.hem,
                        'J' => self.hem_deep,
                        c => c,
                    })
                    .collect()
            })
            .collect();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        art(&rows)
    }

    fn stand(&self) -> &'static [&'static str; 3] {
        if self.robe { &ROBE_STAND } else { &STAND }
    }

    fn stride(&self) -> &'static [&'static str; 3] {
        if self.robe { &ROBE_STRIDE_A } else { &STRIDE_A }
    }

    fn steps(&self) -> [&'static [&'static str; 3]; 4] {
        if self.robe {
            [&ROBE_CONTACT_A, &ROBE_PASS, &ROBE_CONTACT_B, &ROBE_PASS]
        } else {
            [&CONTACT_A, &PASS, &CONTACT_B, &PASS]
        }
    }
}

/// A body with a weapon (and the arm that holds it) painted over it: the
/// weapon's `_` clears the body under it.
fn armed(body: &[&str; 11], weapon: &[&str; 11]) -> Canvas {
    let mut upper = art(body);
    upper.blit(&art(weapon), 0, 0);
    for (y, row) in weapon.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '_' {
                upper.set(x as i32, y as i32, crate::canvas::CLEAR);
            }
        }
    }
    upper
}

/// Stacks the upper body (raised by `lift` pixels) on a leg pose.
fn pose(upper: &Canvas, look: &Look, legs: &[&str; 3], lift: i32) -> Canvas {
    let mut frame = Canvas::new(16, 16);
    frame.blit(&look.legs(legs), 0, 12);
    frame.blit(upper, 0, 2 - lift);
    let frame = look.recolor.iter().fold(frame, |frame, &(from, to)| frame.recolored(from, to));
    frame.outlined(OUTLINE)
}

fn idle_of(upper: &Canvas, look: &Look) -> Vec<Canvas> {
    vec![pose(upper, look, look.stand(), 0), pose(upper, look, look.stand(), 1)]
}

/// The strike pose a weapon is held in for a moment after each blow: the
/// upper body mid-blow over a lunging stride.
fn strike_of(upper: &Canvas, look: &Look) -> Vec<Canvas> {
    vec![pose(upper, look, look.stride(), 0)]
}

fn walk_of(upper: &Canvas, look: &Look) -> Vec<Canvas> {
    look.steps().iter().enumerate().map(|(i, legs)| pose(upper, look, legs, i as i32 % 2)).collect()
}

/// Evrenya, without her staff arm: a jade hood with two pale horns sweeping
/// back from it, a jade mantle, a long sand robe with a gold-clasped belt.
/// Drawn in the art's greens, turned jade (see [`WYRMCALLER_LOOK`]).
const WYRMCALLER: [&str; 11] = [
    "SY....SY........",
    ".SSY...SSY......",
    "...SgGGGGS......",
    "...gGGGGGGG.....",
    "...ggGfofof.....",
    "...gGGffff......",
    "..gGGGGGGGG.....",
    "..ggSSStSSs.....",
    "..gsSSStSSss....",
    "..ssbbybbbss....",
    "..ssSStSSSss....",
];

/// A bone staff held upright, a dragon's skull on its tip; its shaft is
/// old, darkened bone, so it stands apart from her pale robe.
const SKULL_STAFF: [&str; 11] = [
    "...........SSww.",
    "...........Swkww",
    "............ssS.",
    "............t...",
    "............t...",
    "............t...",
    "............t...",
    "..........fft...",
    "............t...",
    "............t...",
    "............B...",
];

/// Strike: the bone staff poked out level, its skull at the tip.
const SKULL_STAFF_BLOW: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "............SSww",
    "..........ffSkww",
    "............sSs.",
    "................",
    "................",
];

/// A dragon whistle: a small bone whistle held up in her front hand.
const WHISTLE: [&str; 11] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "..........ff....",
    "...........fwS..",
    "................",
    "................",
    "................",
];

/// Strike: the whistle at her lips, notes rising from it.
const WHISTLE_BLOW: [&str; 11] = [
    "............Y...",
    ".............Y..",
    "............Y.Y.",
    "..............Y.",
    "..........wS....",
    "..........ff....",
    "................",
    "................",
    "................",
    "................",
    "................",
];

/// A chain flail: a short haft in her front hand, its chain trailing up
/// and away (the ball itself circles her on its own).
const FLAIL: [&str; 11] = [
    "................",
    "................",
    "................",
    "..............3.",
    ".............3..",
    "............3...",
    "...........b....",
    "..........fb....",
    "................",
    "................",
    "................",
];

/// Strike: the haft raised high, the chain whirling overhead.
const FLAIL_BLOW: [&str; 11] = [
    "...........3.3..",
    "..........3...3.",
    "...............3",
    "............b.3.",
    "............b...",
    "...........f....",
    "..........f.....",
    "................",
    "................",
    "................",
    "................",
];

/// A hero look's three sheets: idle, walk and strike, the body holding
/// `held` at rest and `blow` mid-strike.
macro_rules! look {
    ($idle:ident, $walk:ident, $strike:ident, $look:expr, $body:expr, $held:expr, $blow:expr) => {
        pub fn $idle() -> Vec<Canvas> {
            idle_of(&armed($body, $held), $look)
        }

        pub fn $walk() -> Vec<Canvas> {
            walk_of(&armed($body, $held), $look)
        }

        pub fn $strike() -> Vec<Canvas> {
            strike_of(&armed($body, $blow), $look)
        }
    };
}

/// Tamrin's legs: navy breeches over brown boots, the far leg in shadow.
const KNIGHT_LOOK: Look = Look {
    near: 'n',
    far: 'k',
    boot: 'b',
    boot_far: 'k',
    hem: 'r',
    hem_deep: 'm',
    robe: false,
    recolor: &[],
};

look!(idle, walk, strike, &KNIGHT_LOOK, &KNIGHT, &SWORD, &SWORD_BLOW);
look!(
    idle_greatsword,
    walk_greatsword,
    strike_greatsword,
    &KNIGHT_LOOK,
    &KNIGHT,
    &GREATSWORD,
    &GREATSWORD_BLOW
);
look!(idle_spear, walk_spear, strike_spear, &KNIGHT_LOOK, &KNIGHT, &SPEAR, &SPEAR_BLOW);

/// Tozgun's legs: brown breeches and dark boots; the hood is drawn in the
/// art's greens and turned teal.
const RANGER_LOOK: Look = Look {
    near: 'B',
    far: 'b',
    boot: 'b',
    boot_far: 'k',
    hem: 'G',
    hem_deep: 'g',
    robe: false,
    recolor: &[(GREEN, HOOD), (GREEN_DEEP, HOOD_DEEP), (LIME, HOOD_LIGHT)],
};

look!(idle_ranger, walk_ranger, strike_ranger, &RANGER_LOOK, &RANGER, &LONGBOW, &LONGBOW_BLOW);
look!(
    idle_ranger_crossbow,
    walk_ranger_crossbow,
    strike_ranger_crossbow,
    &RANGER_LOOK,
    &RANGER,
    &CROSSBOW,
    &CROSSBOW_BLOW
);
look!(
    idle_ranger_glaive,
    walk_ranger_glaive,
    strike_ranger_glaive,
    &RANGER_LOOK,
    &RANGER,
    &GLAIVE,
    &GLAIVE_BLOW
);

/// Odhan's robe falls to his feet.
const EMBERSEER_LOOK: Look =
    Look { near: 'b', far: 'k', boot: 'b', boot_far: 'k', hem: 'P', hem_deep: 'p', robe: true, recolor: &[] };

look!(
    idle_emberseer,
    walk_emberseer,
    strike_emberseer,
    &EMBERSEER_LOOK,
    &EMBERSEER,
    &EMBER_STAFF,
    &EMBER_STAFF_BLOW
);
look!(
    idle_emberseer_tome,
    walk_emberseer_tome,
    strike_emberseer_tome,
    &EMBERSEER_LOOK,
    &EMBERSEER,
    &TOME,
    &TOME_BLOW
);
look!(
    idle_emberseer_rod,
    walk_emberseer_rod,
    strike_emberseer_rod,
    &EMBERSEER_LOOK,
    &EMBERSEER,
    &METEOR_ROD,
    &METEOR_ROD_BLOW
);

/// Yildra's legs: charcoal breeches and soft dark boots.
const DUELIST_LOOK: Look = Look {
    near: '1',
    far: 'k',
    boot: 'b',
    boot_far: 'k',
    hem: 'U',
    hem_deep: 'u',
    robe: false,
    recolor: &[],
};

look!(idle_duelist, walk_duelist, strike_duelist, &DUELIST_LOOK, &DUELIST, &DAGGERS, &DAGGERS_BLOW);
look!(
    idle_duelist_katana,
    walk_duelist_katana,
    strike_duelist_katana,
    &DUELIST_LOOK,
    &DUELIST,
    &KATANA,
    &KATANA_BLOW
);
look!(
    idle_duelist_knives,
    walk_duelist_knives,
    strike_duelist_knives,
    &DUELIST_LOOK,
    &DUELIST,
    &KNIVES,
    &KNIVES_BLOW
);

/// Taskurt's legs: leather breeches and steel-capped boots.
const BASTION_LOOK: Look = Look {
    near: 'b',
    far: 'k',
    boot: '3',
    boot_far: 'k',
    hem: '2',
    hem_deep: '1',
    robe: false,
    recolor: &[],
};

look!(idle_bastion, walk_bastion, strike_bastion, &BASTION_LOOK, &BASTION, &MACE_SHIELD, &MACE_SHIELD_BLOW);
look!(
    idle_bastion_hammer,
    walk_bastion_hammer,
    strike_bastion_hammer,
    &BASTION_LOOK,
    &BASTION,
    &WARHAMMER,
    &WARHAMMER_BLOW
);
look!(
    idle_bastion_halberd,
    walk_bastion_halberd,
    strike_bastion_halberd,
    &BASTION_LOOK,
    &BASTION,
    &HALBERD,
    &HALBERD_BLOW
);

/// Evrenya's sand robe falls to her feet; the hood is drawn in the art's
/// greens and turned jade.
const WYRMCALLER_LOOK: Look = Look {
    near: 'b',
    far: 'k',
    boot: 'b',
    boot_far: 'k',
    hem: 'S',
    hem_deep: 's',
    robe: true,
    recolor: &[(GREEN, JADE), (GREEN_DEEP, JADE_DEEP)],
};

look!(
    idle_wyrmcaller,
    walk_wyrmcaller,
    strike_wyrmcaller,
    &WYRMCALLER_LOOK,
    &WYRMCALLER,
    &SKULL_STAFF,
    &SKULL_STAFF_BLOW
);
look!(
    idle_wyrmcaller_whistle,
    walk_wyrmcaller_whistle,
    strike_wyrmcaller_whistle,
    &WYRMCALLER_LOOK,
    &WYRMCALLER,
    &WHISTLE,
    &WHISTLE_BLOW
);
look!(
    idle_wyrmcaller_flail,
    walk_wyrmcaller_flail,
    strike_wyrmcaller_flail,
    &WYRMCALLER_LOOK,
    &WYRMCALLER,
    &FLAIL,
    &FLAIL_BLOW
);

/// A tumble: the look's standing frame turned a quarter turn left each
/// frame, head first backward, for the Volley Roll.
fn tumble(frames: Vec<Canvas>) -> Vec<Canvas> {
    let mut turn = frames[0].clone();
    (0..4)
        .map(|_| {
            let frame = turn.clone();
            turn = turn.turned_left();
            frame
        })
        .collect()
}

pub fn tumble_ranger() -> Vec<Canvas> {
    tumble(idle_ranger())
}

pub fn tumble_ranger_crossbow() -> Vec<Canvas> {
    tumble(idle_ranger_crossbow())
}

pub fn tumble_ranger_glaive() -> Vec<Canvas> {
    tumble(idle_ranger_glaive())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Volley Roll's tumble turns the look a quarter turn a frame.
    #[test]
    fn a_tumble_is_four_quarter_turns_of_the_look() {
        for (idle, tumble) in [
            (idle_ranger(), tumble_ranger()),
            (idle_ranger_crossbow(), tumble_ranger_crossbow()),
            (idle_ranger_glaive(), tumble_ranger_glaive()),
        ] {
            assert_eq!(tumble.len(), 4);
            assert_eq!(tumble[0], idle[0]);
            assert_eq!(tumble[1], tumble[0].turned_left());
            assert_eq!(tumble[3].turned_left(), tumble[0], "a full turn");
        }
    }

    #[test]
    fn a_quarter_turn_left_moves_the_top_row_to_the_left_column() {
        let mut c = Canvas::new(3, 2);
        c.set(2, 0, [1, 1, 1, 255]);
        let turned = c.turned_left();
        assert_eq!((turned.width(), turned.height()), (2, 3));
        assert_eq!(turned.get(0, 0), [1, 1, 1, 255]);
    }
}
