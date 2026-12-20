//! The Wyrmwarden: a small knight with a steel helm, red cloak and the
//! weapon picked from his armory (sword, greatsword or spear). The
//! Ranger (Tozgun): a hooded archer in green with a longbow, a crossbow or
//! a glaive. The Emberseer (Odhan): a fire mage in a violet robe with an
//! ember staff. The Duelist (Yildra): a lightning duelist in a charcoal hood
//! with a sky-blue scarf and two daggers. The Bastion (Taskurt): a shield
//! guard in a stone-grey great helm and gold tabard, with a big round shield
//! and a mace. The Wyrmcaller (Evrenya): a dragon priestess in a horned
//! green hood and a sand robe, with a bone staff crowned by a dragon's skull
//! a dragon whistle or a chain flail.

use crate::canvas::{Canvas, Rgba, rgb};
use crate::palette::{
    BARK, BARK_DARK, BLUE, COAL, GREEN, GREEN_DEEP, MAROON, NAVY, OUTLINE, PLUM, RED, SAND, SKY, STONE,
    STONE_DARK, VIOLET, art,
};

/// The Ranger's hood and cloak: a deep forest teal, so the hero never melts
/// into the grass.
const HOOD: Rgba = rgb(0x2f7a72);
const HOOD_DEEP: Rgba = rgb(0x1f514d);
/// The Wyrmcaller's hood: a bright dragon jade.
const JADE: Rgba = rgb(0x45b39a);
const JADE_DEEP: Rgba = rgb(0x2a7a6a);

/// The colours of `id`'s cloth that a dye recolours, each with the shade of
/// the dye it takes (0 light, 1 deep), if `id` is one of the heroes:
/// Tamrin's cloak and tunic, Tozgun's hood, Odhan's robe, Yildra's scarf
/// and cloak, Taskurt's armour, Evrenya's hood. The first two are the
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
        | HeroTumbleRangerGlaive => Some(&[(HOOD, 0), (HOOD_DEEP, 1)]),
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

/// Plume, helm, face, cloak, tunic and sword arm, down to the belt.
const UPPER: [&str; 11] = [
    ".....rRR........",
    "....3444444.....",
    "...334444443....",
    "...22333yy33....",
    "...2223fffff....",
    "...2222fofof..w.",
    ".....22ffff..w4.",
    "...rr.uuuu..w4..",
    "..rrruUuuunyy...",
    "..rmruuuuunf....",
    "..mrrbbybbn.....",
];

/// The same knight holding a greatsword upright, its blade above the helm.
const UPPER_GREATSWORD: [&str; 11] = [
    ".....rRR........",
    "....3444444..w4.",
    "...334444443.w4.",
    "...22333yy33.w4.",
    "...2223fffff.w4.",
    "...2222fofof.w4.",
    ".....22ffff..w4.",
    "...rr.uuuu.yyyy.",
    "..rrruUuuunffb..",
    "..rmruuuuun.....",
    "..mrrbbybbn.....",
];

/// The same knight with a spear held upright, its head above the helm.
const UPPER_SPEAR: [&str; 11] = [
    ".....rRR.....w..",
    "....3444444.4w4.",
    "...334444443.4..",
    "...22333yy33.B..",
    "...2223fffff.B..",
    "...2222fofof.B..",
    ".....22ffff..B..",
    "...rr.uuuu...B..",
    "..rrruUuuunffB..",
    "..rmruuuuun..B..",
    "..mrrbbybbn..b..",
];

/// The Ranger: green hood, tan jerkin, a quiver strap, and a longbow held
/// out in front, its string towards the hero. No red, maroon or navy, so the
/// knight's legs can be recoloured under it.
const UPPER_RANGER: [&str; 11] = [
    "....gGG.........",
    "...gGGGGGGG...B.",
    "...gGGGGGGGG.w.B",
    "...gggGffffG.w.B",
    "....gGfofoff.w.B",
    ".....gGffff..w.B",
    "...GG.tttt..fyBB",
    "..GGgtBtttff.w.B",
    "..GgGttbttt..w.B",
    "..gGGbbybbt..wB.",
    "..gGGtttttt...B.",
];

/// The Ranger with a crossbow levelled at the hip: a dark stock running
/// forward from the hands to a steel-tipped prod standing upright.
const UPPER_RANGER_CROSSBOW: [&str; 11] = [
    "....gGG.........",
    "...gGGGGGGG.....",
    "...gGGGGGGGG....",
    "...gggGffffG....",
    "....gGfofoff....",
    ".....gGffff...B.",
    "...GG.ttttffbbB.",
    "..GGgtBttffBBB4B",
    "..GgGttbttt...B.",
    "..gGGbbybbt.....",
    "..gGGtttttt.....",
];

/// The Ranger with a glaive raised over the shoulder, ready to throw: a
/// four-bladed steel disc with a wooden grip, held high in the hand.
const UPPER_RANGER_GLAIVE: [&str; 11] = [
    "....gGG.....4...",
    "...gGGGGGGG.3B4.",
    "...gGGGGGGGG.4..",
    "...gggGffffG.f..",
    "....gGfofoff.f..",
    ".....gGffff.tf..",
    "...GG.ttttt.t...",
    "..GGgtBtttt.....",
    "..GgGttbttt.....",
    "..gGGbbybbt.....",
    "..gGGtttttt.....",
];

/// The Emberseer: a violet hood and robe trimmed with gold down the front,
/// and a tall staff held out in front, an ember burning on its tip. No red,
/// maroon or navy, so the knight's legs can be recoloured under it.
const UPPER_EMBERSEER: [&str; 11] = [
    "......pO....yO..",
    "......pP....OyO.",
    ".....pPPP..P.B..",
    "...pppPPPPPP.B..",
    "....pPfofoff.B..",
    ".....pPffff..B..",
    "...PP.PyPP..fB..",
    "..PPpPPyPPff.B..",
    "..PpPPPyPPP..B..",
    "..pPPbbybbP..B..",
    "..pPPPPyPPP..B..",
];

/// The Emberseer reading from an open red tome held out in front, a flame
/// dancing over its pages.
const UPPER_EMBERSEER_TOME: [&str; 11] = [
    "......pO........",
    "......pP........",
    ".....pPPP..P....",
    "...pppPPPPPP..O.",
    "....pPfofoff.Oy.",
    ".....pPffff..yO.",
    "...PP.PyPP.mmmm.",
    "..PPpPPyPPfmSSm.",
    "..PpPPPyPPPmmmm.",
    "..pPPbbybbP.....",
    "..pPPPPyPPP.....",
];

/// The Emberseer raising a meteor rod: a staff crowned with a cracked,
/// glowing rock.
const UPPER_EMBERSEER_ROD: [&str; 11] = [
    "......pO...12O..",
    "......pP...1O21.",
    ".....pPPP..P12..",
    "...pppPPPPPP.B..",
    "....pPfofoff.B..",
    ".....pPffff..B..",
    "...PP.PyPP..fB..",
    "..PPpPPyPPff.B..",
    "..PpPPPyPPP..B..",
    "..pPPbbybbP..B..",
    "..pPPPPyPPP..B..",
];

/// The Duelist: a charcoal hood, a sky-blue scarf trailing behind, a dark
/// leather jerkin, one dagger raised in the front hand and its twin worn
/// at the hip. No red, maroon or navy, so the knight's legs can be
/// recoloured under it.
const UPPER_DUELIST: [&str; 11] = [
    "......k1........",
    ".....k11111.....",
    "....k1111111....",
    "....kk1ffff1....",
    "....k1fofoff..w.",
    "..UUUUUUUUU..4w.",
    "...Uu.bBBb..y4..",
    "..UukbBbbbff....",
    "..ukkbBbbbb.....",
    "..kkkbbybb4.....",
    "..kkkbbbbbw.....",
];

/// Strike pose: The knight's sword swept forward, level with the belt.
const UPPER_STRIKE: [&str; 11] = [
    ".....rRR........",
    "....3444444.....",
    "...334444443....",
    "...22333yy33....",
    "...2223fffff....",
    "...2222fofof....",
    ".....22ffff.....",
    "...rr.uuuu......",
    "..rrruUuuuffy44w",
    "..rmruuuuun.....",
    "..mrrbbybbn.....",
];

/// Strike pose: The greatsword brought round in a wide, heavy sweep.
const UPPER_STRIKE_GREATSWORD: [&str; 11] = [
    ".....rRR........",
    "....3444444.....",
    "...334444443....",
    "...22333yy33....",
    "...2223fffff....",
    "...2222fofof....",
    ".....22ffff..w44",
    "...rr.uuuu..w444",
    "..rrruUuuuffyw44",
    "..rmruuuuun.....",
    "..mrrbbybbn.....",
];

/// Strike pose: The spear thrust out level, its head past the knight's reach.
const UPPER_STRIKE_SPEAR: [&str; 11] = [
    ".....rRR........",
    "....3444444.....",
    "...334444443....",
    "...22333yy33....",
    "...2223fffff....",
    "...2222fofof....",
    ".....22ffff.....",
    "...rr.uuuu.....4",
    "..rrruUuuuffBB4w",
    "..rmruuuuun....4",
    "..mrrbbybbn.....",
];

/// Strike pose: The Ranger at full draw: the string pulled back to the cheek, an arrow nocked.
const UPPER_STRIKE_RANGER: [&str; 11] = [
    "....gGG.........",
    "...gGGGGGGG...B.",
    "...gGGGGGGGG..wB",
    "...gggGffffG.w.B",
    "....gGfofoffw..B",
    ".....gGffffw...B",
    "...GG.tttffBBB4B",
    "..GGgtBtttt.w..B",
    "..GgGttbttt..w.B",
    "..gGGbbybbt...wB",
    "..gGGtttttt...B.",
];

/// Strike pose: The crossbow kicking up as it looses, a flash at the prod.
const UPPER_STRIKE_RANGER_CROSSBOW: [&str; 11] = [
    "....gGG.........",
    "...gGGGGGGG.....",
    "...gGGGGGGGG....",
    "...gggGffffG....",
    "....gGfofoff..B.",
    ".....gGffff...BY",
    "...GG.ttttffbbYY",
    "..GGgtBttffBBBBY",
    "..GgGttbttt.....",
    "..gGGbbybbt.....",
    "..gGGtttttt.....",
];

/// Strike pose: The Ranger's arm flung forward, the glaive just thrown.
const UPPER_STRIKE_RANGER_GLAIVE: [&str; 11] = [
    "....gGG.........",
    "...gGGGGGGG.....",
    "...gGGGGGGGG....",
    "...gggGffffG....",
    "....gGfofoff....",
    ".....gGffff.....",
    "...GG.ttttttff..",
    "..GGgtBtttt.....",
    "..GgGttbttt.....",
    "..gGGbbybbt.....",
    "..gGGtttttt.....",
];

/// Strike pose: The ember staff thrust forward, its ember flaring.
const UPPER_STRIKE_EMBERSEER: [&str; 11] = [
    "......pO.....YO.",
    "......pP....OyO.",
    ".....pPPP..P.BO.",
    "...pppPPPPPP.B..",
    "....pPfofoffB...",
    ".....pPffffB....",
    "...PP.PyPPfB....",
    "..PPpPPyPPf.....",
    "..PpPPPyPPP.....",
    "..pPPbbybbP.....",
    "..pPPPPyPPP.....",
];

/// Strike pose: The tome's flame roaring out of its pages.
const UPPER_STRIKE_EMBERSEER_TOME: [&str; 11] = [
    "......pO........",
    "......pP........",
    ".....pPPP..P..O.",
    "...pppPPPPPP.OyO",
    "....pPfofoff.yYO",
    ".....pPffff.OyO.",
    "...PP.PyPP.mmmm.",
    "..PPpPPyPPfmSSm.",
    "..PpPPPyPPPmmmm.",
    "..pPPbbybbP.....",
    "..pPPPPyPPP.....",
];

/// Strike pose: The meteor rod brought down level, the glowing rock in front.
const UPPER_STRIKE_EMBERSEER_ROD: [&str; 11] = [
    "......pO........",
    "......pP........",
    ".....pPPP..P....",
    "...pppPPPPPP....",
    "....pPfofoff....",
    ".....pPffff.....",
    "...PP.PyPP....1O",
    "..PPpPPyPPffBBO2",
    "..PpPPPyPPP...21",
    "..pPPbbybbP.....",
    "..pPPPPyPPP.....",
];

/// Strike pose: The Duelist lunging, a dagger stabbed out level.
const UPPER_STRIKE_DUELIST: [&str; 11] = [
    "......k1........",
    ".....k11111.....",
    "....k1111111....",
    "....kk1ffff1....",
    "....k1fofoff....",
    "..UUUUUUUUU.....",
    "...Uu.bBBb......",
    "..UukbBbbbffy44w",
    "..ukkbBbbbb.....",
    "..kkkbbybb4.....",
    "..kkkbbbbbw.....",
];

/// The Duelist with a katana held high across the body, its scabbard at the hip.
const UPPER_DUELIST_KATANA: [&str; 11] = [
    "......k1......w.",
    ".....k11111..w4.",
    "....k1111111.4w.",
    "....kk1ffff1.4..",
    "....k1fofoff4w..",
    "..UUUUUUUUU.4...",
    "...Uu.bBBb.y....",
    "..UukbBbbbffk...",
    "..ukkbBbbbb.....",
    "..kkkbbybbk.....",
    "..kkkbbbbbk.....",
];

/// Strike pose: the katana cut through level, a streak of steel behind it.
const UPPER_STRIKE_DUELIST_KATANA: [&str; 11] = [
    "......k1........",
    ".....k11111.....",
    "....k1111111....",
    "....kk1ffff1....",
    "....k1fofoff....",
    "..UUUUUUUUU.....",
    "...Uu.bBBb..IIII",
    "..UukbBbbbffy44w",
    "..ukkbBbbbb.....",
    "..kkkbbybbk.....",
    "..kkkbbbbbk.....",
];

/// The Duelist with three throwing knives fanned out in the front hand.
const UPPER_DUELIST_KNIVES: [&str; 11] = [
    "......k1........",
    ".....k11111.....",
    "....k1111111..w.",
    "....kk1ffff1.w4w",
    "....k1fofoff.44.",
    "..UUUUUUUUU.yyy.",
    "...Uu.bBBb..ff..",
    "..UukbBbbbf.....",
    "..ukkbBbbbb.....",
    "..kkkbbybb4.....",
    "..kkkbbbbbw.....",
];

/// Strike pose: the arm flung out level, the knives just thrown.
const UPPER_STRIKE_DUELIST_KNIVES: [&str; 11] = [
    "......k1........",
    ".....k11111.....",
    "....k1111111....",
    "....kk1ffff1....",
    "....k1fofoff....",
    "..UUUUUUUUU.....",
    "...Uu.bBBb......",
    "..UukbBbbbbfff..",
    "..ukkbBbbbb.....",
    "..kkkbbybb4.....",
    "..kkkbbbbbw.....",
];

/// The Bastion: a stone-grey great helm with a visor slit and a gold crest,
/// a gold tabard over dark mail, a big round shield held in front and a
/// mace raised beside it. No red, maroon or navy, so the knight's legs can
/// be recoloured under it.
const UPPER_BASTION: [&str; 11] = [
    "...3..yy..3.....",
    "...3.3444443.4w.",
    "....344444443444",
    "....34kkkkk43.4.",
    "....33444443..B.",
    ".....1yyyy1...B.",
    "...11.1yy12222B.",
    "..1111yyy23332f.",
    "..1111yyy23yy2..",
    "..1111bby23332..",
    "..1111yyyy2222..",
];

/// Strike pose: the shield driven out in a bash, the mace drawn back.
const UPPER_STRIKE_BASTION: [&str; 11] = [
    "...3..yy..3.....",
    "...3.3444443....",
    "....344444443...",
    "....34kkkkk43...",
    "....33444443....",
    ".....1yyyy1.....",
    "...11.1yy1f.2222",
    "..1111yyyyff2332",
    "..1111yyy...2yy2",
    "..1111bby...2332",
    "..1111yyyy...22.",
];

/// The Bastion with a two-handed warhammer held upright beside him, its
/// steel head above his shoulder.
const UPPER_BASTION_HAMMER: [&str; 11] = [
    "...3..yy..3..121",
    "...3.3444443.242",
    "....344444443121",
    "....34kkkkk43.B.",
    "....33444443..B.",
    ".....1yyyy1...B.",
    "...11.1yy11..fB.",
    "..1111yyy111ffB.",
    "..1111yyy1....B.",
    "..1111bby1....B.",
    "..1111yyyy1...b.",
];

/// Strike pose: the warhammer brought down in front of him, its head on
/// the ground.
const UPPER_STRIKE_BASTION_HAMMER: [&str; 11] = [
    "...3..yy..3.....",
    "...3.3444443....",
    "....344444443...",
    "....34kkkkk43...",
    "....33444443....",
    ".....1yyyy1.....",
    "...11.1yy11ff...",
    "..1111yyy111fB..",
    "..1111yyy1...121",
    "..1111bby1...242",
    "..1111yyyy1..121",
];

/// The Bastion with a halberd held upright beside him: an axe blade and a
/// spike above his helm on a long haft.
const UPPER_BASTION_HALBERD: [&str; 11] = [
    "...3..yy..3..4..",
    "...3.3444443.423",
    "....344444443423",
    "....34kkkkk43.B3",
    "....33444443..B.",
    ".....1yyyy1...B.",
    "...11.1yy11..fB.",
    "..1111yyy111ffB.",
    "..1111yyy1....B.",
    "..1111bby1....B.",
    "..1111yyyy1...b.",
];

/// Strike pose: the halberd swept out level at his side, mid-spin.
const UPPER_STRIKE_BASTION_HALBERD: [&str; 11] = [
    "...3..yy..3.....",
    "...3.3444443....",
    "....344444443...",
    "....34kkkkk43...",
    "....33444443....",
    ".....1yyyy1..332",
    "...11.1yy11ffBB4",
    "..1111yyy111f.32",
    "..1111yyy1......",
    "..1111bby1......",
    "..1111yyyy1.....",
];

/// The Wyrmcaller: a deep green hood with two pale horns, a green mantle
/// over a sand robe trimmed with gold, and a bone staff held upright, a
/// dragon's skull on its tip. No red, maroon or navy, so the knight's legs
/// can be recoloured under it.
const UPPER_WYRMCALLER: [&str; 11] = [
    "...3..gG..3.ww..",
    "....3gGGGG3.wkw.",
    "....gGGGGGGG.S..",
    "....ggGffffG.S..",
    "....gGfofoff.S..",
    ".....gGffff..S..",
    "...GG.GySS..fS..",
    "..GGgSSySSff.S..",
    "..GgSSSySSS..S..",
    "..gGSbbybbS..S..",
    "..gGSSSySSS..S..",
];

/// Strike pose: the bone staff poked out level, its skull at the tip.
const UPPER_STRIKE_WYRMCALLER: [&str; 11] = [
    "...3..gG..3.....",
    "....3gGGGG3.....",
    "....gGGGGGGG....",
    "....ggGffffG....",
    "....gGfofoff....",
    ".....gGffff.....",
    "...GG.GySSf.....",
    "..GGgSSySSfSSSww",
    "..GgSSSySSS...wk",
    "..gGSbbybbS.....",
    "..gGSSSySSS.....",
];

/// The Wyrmcaller with a dragon whistle: no staff, a small bone whistle
/// held up in her front hand.
const UPPER_WYRMCALLER_WHISTLE: [&str; 11] = [
    "...3..gG..3.....",
    "....3gGGGG3.....",
    "....gGGGGGGG....",
    "....ggGffffG....",
    "....gGfofoff....",
    ".....gGffff.....",
    "...GG.GySS.ff...",
    "..GGgSSySSf.ww..",
    "..GgSSSySSS.....",
    "..gGSbbybbS.....",
    "..gGSSSySSS.....",
];

/// Strike pose: the whistle at her lips, notes rising from it.
const UPPER_STRIKE_WYRMCALLER_WHISTLE: [&str; 11] = [
    "...3..gG..3..Y..",
    "....3gGGGG3...Y.",
    "....gGGGGGGG.Y..",
    "....ggGffffG....",
    "....gGfofoffww..",
    ".....gGffffff...",
    "...GG.GySS......",
    "..GGgSSySS......",
    "..GgSSSySSS.....",
    "..gGSbbybbS.....",
    "..gGSSSySSS.....",
];

/// The Wyrmcaller with a chain flail: a short haft in her front hand, its
/// chain trailing up and away (the ball itself circles her on its own).
const UPPER_WYRMCALLER_FLAIL: [&str; 11] = [
    "...3..gG..3.....",
    "....3gGGGG3.....",
    "....gGGGGGGG....",
    "....ggGffffG....",
    "....gGfofoff.3..",
    ".....gGffff.3...",
    "...GG.GySS.b....",
    "..GGgSSySSfb....",
    "..GgSSSySSS.....",
    "..gGSbbybbS.....",
    "..gGSSSySSS.....",
];

/// Strike pose: the haft raised high, the chain whirling overhead.
const UPPER_STRIKE_WYRMCALLER_FLAIL: [&str; 11] = [
    "...3..gG..3.3.3.",
    "....3gGGGG3....3",
    "....gGGGGGGG...3",
    "....ggGffffG.b3.",
    "....gGfofoff.b..",
    ".....gGffff.f...",
    "...GG.GySS.f....",
    "..GGgSSySSf.....",
    "..GgSSSySSS.....",
    "..gGSbbybbS.....",
    "..gGSSSySSS.....",
];

/// Hips (only seen when the body lifts), legs and boots.
const STAND: [&str; 3] = ["..mrrnnnnnn.....", "..mmrnnn.nnn....", "...m.bbb.bbb...."];
const STRIDE_A: [&str; 3] = ["..mrrnnnnnn.....", "..mmnnn...nnn...", "..mbbb.....bbb.."];
/// The walk: one leg planted ahead as the other lifts behind, the legs
/// passing with the body a pixel up, then the other leg ahead. Each foot
/// takes its turn, so the hero walks instead of hopping on both feet (the
/// old stride spread and closed both legs at once).
const CONTACT_A: [&str; 3] = ["..mrrnnnnnn.....", "..mbbbnn.nnnn...", "..m.......bbbb.."];
const PASS: [&str; 3] = ["..mrrnnnnnn.....", "...mrnnnnnn.....", "....bbbb.bbb...."];
const CONTACT_B: [&str; 3] = ["..mrrnnnnnn.....", "..mmnnnn..bbbb..", "..mbbbb........."];

/// Stacks the upper body (raised by `lift` pixels) on a leg pose.
fn pose(upper: &[&str; 11], legs: &[&str; 3], lift: i32) -> Canvas {
    let mut frame = Canvas::new(16, 16);
    frame.blit(&art(legs), 0, 12);
    frame.blit(&art(upper), 0, 2 - lift);
    frame.outlined(OUTLINE)
}

fn idle_with(upper: &[&str; 11]) -> Vec<Canvas> {
    vec![pose(upper, &STAND, 0), pose(upper, &STAND, 1)]
}

/// The strike pose a weapon is held in for a moment after each blow: the
/// upper body mid-blow over a lunging stride.
fn strike_with(upper: &[&str; 11]) -> Vec<Canvas> {
    vec![pose(upper, &STRIDE_A, 0)]
}

fn walk_with(upper: &[&str; 11]) -> Vec<Canvas> {
    vec![pose(upper, &CONTACT_A, 0), pose(upper, &PASS, 1), pose(upper, &CONTACT_B, 0), pose(upper, &PASS, 1)]
}

pub fn idle() -> Vec<Canvas> {
    idle_with(&UPPER)
}

pub fn walk() -> Vec<Canvas> {
    walk_with(&UPPER)
}

pub fn idle_greatsword() -> Vec<Canvas> {
    idle_with(&UPPER_GREATSWORD)
}

pub fn walk_greatsword() -> Vec<Canvas> {
    walk_with(&UPPER_GREATSWORD)
}

pub fn idle_spear() -> Vec<Canvas> {
    idle_with(&UPPER_SPEAR)
}

pub fn walk_spear() -> Vec<Canvas> {
    walk_with(&UPPER_SPEAR)
}

/// The knight's legs and cloak worn the Ranger's way: a green cloak and
/// brown breeches.
fn as_ranger(frames: Vec<Canvas>) -> Vec<Canvas> {
    frames
        .into_iter()
        .map(|frame| {
            frame
                .recolored(RED, GREEN)
                .recolored(MAROON, GREEN_DEEP)
                .recolored(NAVY, BARK)
                .recolored(GREEN, HOOD)
                .recolored(GREEN_DEEP, HOOD_DEEP)
        })
        .collect()
}

pub fn idle_ranger() -> Vec<Canvas> {
    as_ranger(idle_with(&UPPER_RANGER))
}

pub fn walk_ranger() -> Vec<Canvas> {
    as_ranger(walk_with(&UPPER_RANGER))
}

pub fn idle_ranger_crossbow() -> Vec<Canvas> {
    as_ranger(idle_with(&UPPER_RANGER_CROSSBOW))
}

pub fn walk_ranger_crossbow() -> Vec<Canvas> {
    as_ranger(walk_with(&UPPER_RANGER_CROSSBOW))
}

pub fn idle_ranger_glaive() -> Vec<Canvas> {
    as_ranger(idle_with(&UPPER_RANGER_GLAIVE))
}

pub fn walk_ranger_glaive() -> Vec<Canvas> {
    as_ranger(walk_with(&UPPER_RANGER_GLAIVE))
}

/// The knight's legs and cloak worn the Emberseer's way: a violet cloak
/// and a long plum robe.
fn as_emberseer(frames: Vec<Canvas>) -> Vec<Canvas> {
    frames
        .into_iter()
        .map(|frame| frame.recolored(RED, VIOLET).recolored(MAROON, PLUM).recolored(NAVY, PLUM))
        .collect()
}

pub fn idle_emberseer() -> Vec<Canvas> {
    as_emberseer(idle_with(&UPPER_EMBERSEER))
}

pub fn walk_emberseer() -> Vec<Canvas> {
    as_emberseer(walk_with(&UPPER_EMBERSEER))
}

pub fn idle_emberseer_tome() -> Vec<Canvas> {
    as_emberseer(idle_with(&UPPER_EMBERSEER_TOME))
}

pub fn walk_emberseer_tome() -> Vec<Canvas> {
    as_emberseer(walk_with(&UPPER_EMBERSEER_TOME))
}

pub fn idle_emberseer_rod() -> Vec<Canvas> {
    as_emberseer(idle_with(&UPPER_EMBERSEER_ROD))
}

pub fn walk_emberseer_rod() -> Vec<Canvas> {
    as_emberseer(walk_with(&UPPER_EMBERSEER_ROD))
}

/// The knight's legs and cloak worn the Duelist's way: a blue cloak and
/// charcoal breeches.
fn as_duelist(frames: Vec<Canvas>) -> Vec<Canvas> {
    frames
        .into_iter()
        .map(|frame| frame.recolored(NAVY, COAL).recolored(RED, BLUE).recolored(MAROON, NAVY))
        .collect()
}

pub fn idle_duelist() -> Vec<Canvas> {
    as_duelist(idle_with(&UPPER_DUELIST))
}

pub fn walk_duelist() -> Vec<Canvas> {
    as_duelist(walk_with(&UPPER_DUELIST))
}

pub fn strike() -> Vec<Canvas> {
    strike_with(&UPPER_STRIKE)
}

pub fn strike_greatsword() -> Vec<Canvas> {
    strike_with(&UPPER_STRIKE_GREATSWORD)
}

pub fn strike_spear() -> Vec<Canvas> {
    strike_with(&UPPER_STRIKE_SPEAR)
}

pub fn strike_ranger() -> Vec<Canvas> {
    as_ranger(strike_with(&UPPER_STRIKE_RANGER))
}

pub fn strike_ranger_crossbow() -> Vec<Canvas> {
    as_ranger(strike_with(&UPPER_STRIKE_RANGER_CROSSBOW))
}

pub fn strike_ranger_glaive() -> Vec<Canvas> {
    as_ranger(strike_with(&UPPER_STRIKE_RANGER_GLAIVE))
}

pub fn strike_emberseer() -> Vec<Canvas> {
    as_emberseer(strike_with(&UPPER_STRIKE_EMBERSEER))
}

pub fn strike_emberseer_tome() -> Vec<Canvas> {
    as_emberseer(strike_with(&UPPER_STRIKE_EMBERSEER_TOME))
}

pub fn strike_emberseer_rod() -> Vec<Canvas> {
    as_emberseer(strike_with(&UPPER_STRIKE_EMBERSEER_ROD))
}

pub fn strike_duelist() -> Vec<Canvas> {
    as_duelist(strike_with(&UPPER_STRIKE_DUELIST))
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

pub fn tumble_ranger() -> Vec<Canvas> {
    tumble(idle_ranger())
}

pub fn tumble_ranger_crossbow() -> Vec<Canvas> {
    tumble(idle_ranger_crossbow())
}

pub fn tumble_ranger_glaive() -> Vec<Canvas> {
    tumble(idle_ranger_glaive())
}

pub fn idle_duelist_katana() -> Vec<Canvas> {
    as_duelist(idle_with(&UPPER_DUELIST_KATANA))
}

pub fn walk_duelist_katana() -> Vec<Canvas> {
    as_duelist(walk_with(&UPPER_DUELIST_KATANA))
}

pub fn strike_duelist_katana() -> Vec<Canvas> {
    as_duelist(strike_with(&UPPER_STRIKE_DUELIST_KATANA))
}

pub fn idle_duelist_knives() -> Vec<Canvas> {
    as_duelist(idle_with(&UPPER_DUELIST_KNIVES))
}

pub fn walk_duelist_knives() -> Vec<Canvas> {
    as_duelist(walk_with(&UPPER_DUELIST_KNIVES))
}

pub fn strike_duelist_knives() -> Vec<Canvas> {
    as_duelist(strike_with(&UPPER_STRIKE_DUELIST_KNIVES))
}

/// The knight's legs and cloak worn the Bastion's way: a stone-grey cloak
/// and leather breeches.
fn as_bastion(frames: Vec<Canvas>) -> Vec<Canvas> {
    frames
        .into_iter()
        .map(|frame| frame.recolored(NAVY, BARK_DARK).recolored(RED, STONE).recolored(MAROON, STONE_DARK))
        .collect()
}

pub fn idle_bastion() -> Vec<Canvas> {
    as_bastion(idle_with(&UPPER_BASTION))
}

pub fn walk_bastion() -> Vec<Canvas> {
    as_bastion(walk_with(&UPPER_BASTION))
}

pub fn strike_bastion() -> Vec<Canvas> {
    as_bastion(strike_with(&UPPER_STRIKE_BASTION))
}

pub fn idle_bastion_hammer() -> Vec<Canvas> {
    as_bastion(idle_with(&UPPER_BASTION_HAMMER))
}

pub fn walk_bastion_hammer() -> Vec<Canvas> {
    as_bastion(walk_with(&UPPER_BASTION_HAMMER))
}

pub fn strike_bastion_hammer() -> Vec<Canvas> {
    as_bastion(strike_with(&UPPER_STRIKE_BASTION_HAMMER))
}

pub fn idle_bastion_halberd() -> Vec<Canvas> {
    as_bastion(idle_with(&UPPER_BASTION_HALBERD))
}

pub fn walk_bastion_halberd() -> Vec<Canvas> {
    as_bastion(walk_with(&UPPER_BASTION_HALBERD))
}

pub fn strike_bastion_halberd() -> Vec<Canvas> {
    as_bastion(strike_with(&UPPER_STRIKE_BASTION_HALBERD))
}

/// The knight's legs and cloak worn the Wyrmcaller's way: a deep green
/// mantle and a long sand robe.
fn as_wyrmcaller(frames: Vec<Canvas>) -> Vec<Canvas> {
    frames
        .into_iter()
        .map(|frame| {
            frame
                .recolored(RED, GREEN_DEEP)
                .recolored(MAROON, COAL)
                .recolored(NAVY, SAND)
                .recolored(GREEN, JADE)
                .recolored(GREEN_DEEP, JADE_DEEP)
        })
        .collect()
}

pub fn idle_wyrmcaller() -> Vec<Canvas> {
    as_wyrmcaller(idle_with(&UPPER_WYRMCALLER))
}

pub fn walk_wyrmcaller() -> Vec<Canvas> {
    as_wyrmcaller(walk_with(&UPPER_WYRMCALLER))
}

pub fn strike_wyrmcaller() -> Vec<Canvas> {
    as_wyrmcaller(strike_with(&UPPER_STRIKE_WYRMCALLER))
}

pub fn idle_wyrmcaller_whistle() -> Vec<Canvas> {
    as_wyrmcaller(idle_with(&UPPER_WYRMCALLER_WHISTLE))
}

pub fn walk_wyrmcaller_whistle() -> Vec<Canvas> {
    as_wyrmcaller(walk_with(&UPPER_WYRMCALLER_WHISTLE))
}

pub fn strike_wyrmcaller_whistle() -> Vec<Canvas> {
    as_wyrmcaller(strike_with(&UPPER_STRIKE_WYRMCALLER_WHISTLE))
}

pub fn idle_wyrmcaller_flail() -> Vec<Canvas> {
    as_wyrmcaller(idle_with(&UPPER_WYRMCALLER_FLAIL))
}

pub fn walk_wyrmcaller_flail() -> Vec<Canvas> {
    as_wyrmcaller(walk_with(&UPPER_WYRMCALLER_FLAIL))
}

pub fn strike_wyrmcaller_flail() -> Vec<Canvas> {
    as_wyrmcaller(strike_with(&UPPER_STRIKE_WYRMCALLER_FLAIL))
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
