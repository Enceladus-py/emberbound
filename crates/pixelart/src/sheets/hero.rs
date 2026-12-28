//! The six heroes, 16x16, each drawn from all eight sides of the
//! isometric view in a file of their own ([`super::tamrin`],
//! [`super::tozgun`], [`super::odhan`], [`super::yildra`],
//! [`super::taskurt`], [`super::evrenya`]), told apart at a glance by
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
pub(super) const HOOD: Rgba = rgb(0x256b78);
pub(super) const HOOD_DEEP: Rgba = rgb(0x173f4c);
/// The sunlit edge of the Ranger's hood, so its peak stands out on grass.
pub(super) const HOOD_LIGHT: Rgba = rgb(0x62bdb8);
/// The Wyrmcaller's hood: a bright dragon jade.
pub(super) const JADE: Rgba = rgb(0x45b39a);
pub(super) const JADE_DEEP: Rgba = rgb(0x2a7a6a);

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
        | HeroIdleSpear | HeroWalkSpear | HeroStrikeSpear | HeroDeed | HeroDeedGreatsword | HeroDeedSpear => {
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
        | HeroTumbleRangerGlaive
        | HeroDeedRanger
        | HeroDeedRangerCrossbow
        | HeroDeedRangerGlaive => Some(&[(HOOD, 0), (HOOD_DEEP, 1), (HOOD_LIGHT, 0)]),
        HeroIdleEmberseer
        | HeroWalkEmberseer
        | HeroStrikeEmberseer
        | HeroIdleEmberseerTome
        | HeroWalkEmberseerTome
        | HeroStrikeEmberseerTome
        | HeroIdleEmberseerRod
        | HeroWalkEmberseerRod
        | HeroStrikeEmberseerRod
        | HeroDeedEmberseer
        | HeroDeedEmberseerTome
        | HeroDeedEmberseerRod => Some(&[(VIOLET, 0), (PLUM, 1)]),
        HeroIdleDuelist
        | HeroWalkDuelist
        | HeroStrikeDuelist
        | HeroIdleDuelistKatana
        | HeroWalkDuelistKatana
        | HeroStrikeDuelistKatana
        | HeroIdleDuelistKnives
        | HeroWalkDuelistKnives
        | HeroStrikeDuelistKnives
        | HeroDeedDuelist
        | HeroDeedDuelistKatana
        | HeroDeedDuelistKnives => Some(&[(SKY, 0), (BLUE, 1)]),
        HeroIdleBastion
        | HeroWalkBastion
        | HeroStrikeBastion
        | HeroIdleBastionHammer
        | HeroWalkBastionHammer
        | HeroStrikeBastionHammer
        | HeroIdleBastionHalberd
        | HeroWalkBastionHalberd
        | HeroStrikeBastionHalberd
        | HeroDeedBastion
        | HeroDeedBastionHammer
        | HeroDeedBastionHalberd => Some(&[(STONE, 0), (STONE_DARK, 1)]),
        HeroIdleWyrmcaller
        | HeroWalkWyrmcaller
        | HeroStrikeWyrmcaller
        | HeroIdleWyrmcallerWhistle
        | HeroWalkWyrmcallerWhistle
        | HeroStrikeWyrmcallerWhistle
        | HeroIdleWyrmcallerFlail
        | HeroWalkWyrmcallerFlail
        | HeroStrikeWyrmcallerFlail
        | HeroDeedWyrmcaller
        | HeroDeedWyrmcallerWhistle
        | HeroDeedWyrmcallerFlail => Some(&[(JADE, 0), (JADE_DEEP, 1)]),
        _ => None,
    }
}

/// The hero's own cloth colours, light then deep (see [`cloth_parts`]).
pub fn cloth(id: crate::SpriteId) -> Option<[Rgba; 2]> {
    cloth_parts(id).map(|parts| [parts[0].0, parts[1].0])
}

/// Tozgun as drawn once, facing right, for the Volley Roll's tumble,
/// without his bow arm: a peaked teal hood over a short mantle, a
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

/// What a figure wears below the chin (`rows`, drawn from frame row 8), with
/// the line of the shoulders risen by `breath` pixels either side of the
/// head, which is drawn over it. Collar, belt and arms stay as they are.
pub(super) fn chest(rows: &Canvas, breath: i32) -> Canvas {
    let mut out = Canvas::new(16, 16);
    for rise in (0..=breath).rev() {
        for x in 0..16 {
            let color = rows.get(x, 0);
            if color[3] > 0 {
                out.set(x, 8 - rise, color);
            }
        }
    }
    out.blit(rows, 0, 8);
    out
}

/// The legs, drawn under the body in each hero's own colours: `A` is the
/// near leg and `Z` the far one (a shade darker, so the feet can be told
/// apart as they take turns), `X` and `Q` their boots, and `H` and `J` the
/// light and deep cloth of a robe or cloak hanging over them. The top row is
/// the hips, only seen when the body lifts.
const STAND: [&str; 3] = ["....ZZZAAAA.....", ".....ZZ..AA.....", ".....QQQ.XXX...."];

/// The same stance under a long robe.
const ROBE_STAND: [&str; 3] = ["...JJHHHHHH.....", "...JJHHHHHHH....", "....QQQ.XXX....."];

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

// Tamrin is drawn from all eight sides (see [`super::tamrin`]).
use super::tamrin::{self, Arm};

pub fn idle() -> Vec<Canvas> {
    tamrin::idle(Arm::Sword, None)
}

pub fn walk() -> Vec<Canvas> {
    tamrin::walk(Arm::Sword, None)
}

pub fn strike() -> Vec<Canvas> {
    tamrin::strike(Arm::Sword, None)
}

pub fn idle_greatsword() -> Vec<Canvas> {
    tamrin::idle(Arm::Greatsword, None)
}

pub fn walk_greatsword() -> Vec<Canvas> {
    tamrin::walk(Arm::Greatsword, None)
}

pub fn strike_greatsword() -> Vec<Canvas> {
    tamrin::strike(Arm::Greatsword, None)
}

pub fn idle_spear() -> Vec<Canvas> {
    tamrin::idle(Arm::Spear, None)
}

pub fn walk_spear() -> Vec<Canvas> {
    tamrin::walk(Arm::Spear, None)
}

pub fn strike_spear() -> Vec<Canvas> {
    tamrin::strike(Arm::Spear, None)
}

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

// Tozgun is drawn from all eight sides (see [`super::tozgun`]).
use super::tozgun::{self, Arm as RangerArm};

pub fn idle_ranger() -> Vec<Canvas> {
    tozgun::idle(RangerArm::Longbow, None)
}

pub fn walk_ranger() -> Vec<Canvas> {
    tozgun::walk(RangerArm::Longbow, None)
}

pub fn strike_ranger() -> Vec<Canvas> {
    tozgun::strike(RangerArm::Longbow, None)
}

pub fn idle_ranger_crossbow() -> Vec<Canvas> {
    tozgun::idle(RangerArm::Crossbow, None)
}

pub fn walk_ranger_crossbow() -> Vec<Canvas> {
    tozgun::walk(RangerArm::Crossbow, None)
}

pub fn strike_ranger_crossbow() -> Vec<Canvas> {
    tozgun::strike(RangerArm::Crossbow, None)
}

pub fn idle_ranger_glaive() -> Vec<Canvas> {
    tozgun::idle(RangerArm::Glaive, None)
}

pub fn walk_ranger_glaive() -> Vec<Canvas> {
    tozgun::walk(RangerArm::Glaive, None)
}

pub fn strike_ranger_glaive() -> Vec<Canvas> {
    tozgun::strike(RangerArm::Glaive, None)
}

/// Tozgun as drawn once, facing right, for the Volley Roll's tumble (which
/// the game mirrors to roll left).
fn side_on_ranger(held: &[&str; 11]) -> Vec<Canvas> {
    idle_of(&armed(&RANGER, held), &RANGER_LOOK)
}

// Odhan is drawn from all eight sides (see [`super::odhan`]).
use super::odhan::{self, Arm as Focus};

pub fn idle_emberseer() -> Vec<Canvas> {
    odhan::idle(Focus::Staff, None)
}

pub fn walk_emberseer() -> Vec<Canvas> {
    odhan::walk(Focus::Staff, None)
}

pub fn strike_emberseer() -> Vec<Canvas> {
    odhan::strike(Focus::Staff, None)
}

pub fn idle_emberseer_tome() -> Vec<Canvas> {
    odhan::idle(Focus::Tome, None)
}

pub fn walk_emberseer_tome() -> Vec<Canvas> {
    odhan::walk(Focus::Tome, None)
}

pub fn strike_emberseer_tome() -> Vec<Canvas> {
    odhan::strike(Focus::Tome, None)
}

pub fn idle_emberseer_rod() -> Vec<Canvas> {
    odhan::idle(Focus::Rod, None)
}

pub fn walk_emberseer_rod() -> Vec<Canvas> {
    odhan::walk(Focus::Rod, None)
}

pub fn strike_emberseer_rod() -> Vec<Canvas> {
    odhan::strike(Focus::Rod, None)
}

// Yildra is drawn from all eight sides (see [`super::yildra`]).
use super::yildra::{self, Arms};

pub fn idle_duelist() -> Vec<Canvas> {
    yildra::idle(Arms::Daggers, None)
}

pub fn walk_duelist() -> Vec<Canvas> {
    yildra::walk(Arms::Daggers, None)
}

pub fn strike_duelist() -> Vec<Canvas> {
    yildra::strike(Arms::Daggers, None)
}

pub fn idle_duelist_katana() -> Vec<Canvas> {
    yildra::idle(Arms::Katana, None)
}

pub fn walk_duelist_katana() -> Vec<Canvas> {
    yildra::walk(Arms::Katana, None)
}

pub fn strike_duelist_katana() -> Vec<Canvas> {
    yildra::strike(Arms::Katana, None)
}

pub fn idle_duelist_knives() -> Vec<Canvas> {
    yildra::idle(Arms::Knives, None)
}

pub fn walk_duelist_knives() -> Vec<Canvas> {
    yildra::walk(Arms::Knives, None)
}

pub fn strike_duelist_knives() -> Vec<Canvas> {
    yildra::strike(Arms::Knives, None)
}

// Taskurt is drawn from all eight sides (see [`super::taskurt`]).
use super::taskurt::{self, Arm as Bastion};

pub fn idle_bastion() -> Vec<Canvas> {
    taskurt::idle(Bastion::Mace, None)
}

pub fn walk_bastion() -> Vec<Canvas> {
    taskurt::walk(Bastion::Mace, None)
}

pub fn strike_bastion() -> Vec<Canvas> {
    taskurt::strike(Bastion::Mace, None)
}

pub fn idle_bastion_hammer() -> Vec<Canvas> {
    taskurt::idle(Bastion::Hammer, None)
}

pub fn walk_bastion_hammer() -> Vec<Canvas> {
    taskurt::walk(Bastion::Hammer, None)
}

pub fn strike_bastion_hammer() -> Vec<Canvas> {
    taskurt::strike(Bastion::Hammer, None)
}

pub fn idle_bastion_halberd() -> Vec<Canvas> {
    taskurt::idle(Bastion::Halberd, None)
}

pub fn walk_bastion_halberd() -> Vec<Canvas> {
    taskurt::walk(Bastion::Halberd, None)
}

pub fn strike_bastion_halberd() -> Vec<Canvas> {
    taskurt::strike(Bastion::Halberd, None)
}

// Evrenya is drawn from all eight sides (see [`super::evrenya`]).
use super::evrenya::{self, Arm as Wyrm};

pub fn idle_wyrmcaller() -> Vec<Canvas> {
    evrenya::idle(Wyrm::Staff, None)
}

pub fn walk_wyrmcaller() -> Vec<Canvas> {
    evrenya::walk(Wyrm::Staff, None)
}

pub fn strike_wyrmcaller() -> Vec<Canvas> {
    evrenya::strike(Wyrm::Staff, None)
}

pub fn idle_wyrmcaller_whistle() -> Vec<Canvas> {
    evrenya::idle(Wyrm::Whistle, None)
}

pub fn walk_wyrmcaller_whistle() -> Vec<Canvas> {
    evrenya::walk(Wyrm::Whistle, None)
}

pub fn strike_wyrmcaller_whistle() -> Vec<Canvas> {
    evrenya::strike(Wyrm::Whistle, None)
}

pub fn idle_wyrmcaller_flail() -> Vec<Canvas> {
    evrenya::idle(Wyrm::Flail, None)
}

pub fn walk_wyrmcaller_flail() -> Vec<Canvas> {
    evrenya::walk(Wyrm::Flail, None)
}

pub fn strike_wyrmcaller_flail() -> Vec<Canvas> {
    evrenya::strike(Wyrm::Flail, None)
}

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

/// A tumble for an outfit: its standing frame side on (facing east, the
/// third facing) turned a quarter turn a frame, like [`tumble`].
pub(crate) fn tumble_of(idle: Vec<Canvas>) -> Vec<Canvas> {
    let per_facing = idle.len() / crate::FACINGS;
    tumble(vec![idle[2 * per_facing].clone()])
}

pub fn tumble_ranger() -> Vec<Canvas> {
    tumble(side_on_ranger(&LONGBOW))
}

pub fn tumble_ranger_crossbow() -> Vec<Canvas> {
    tumble(side_on_ranger(&CROSSBOW))
}

pub fn tumble_ranger_glaive() -> Vec<Canvas> {
    tumble(side_on_ranger(&GLAIVE))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Volley Roll's tumble turns the look a quarter turn a frame.
    #[test]
    fn a_tumble_is_four_quarter_turns_of_the_look() {
        for (idle, tumble) in [
            (side_on_ranger(&LONGBOW), tumble_ranger()),
            (side_on_ranger(&CROSSBOW), tumble_ranger_crossbow()),
            (side_on_ranger(&GLAIVE), tumble_ranger_glaive()),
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
