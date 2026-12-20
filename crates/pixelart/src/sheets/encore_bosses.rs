//! The encore's own bosses (#359, drawn in #348), one a realm: Tokmak,
//! the Goblin King, of Yarpak; Buzgoz, the Ice Watcher, of Buzkar; Kumkan,
//! the Dune Breaker, of Kumsar; Sazgoz, the Reed Watcher, of Sazkara; and
//! Kozhan, the Cinder Caller, of Kulzar. Each is drawn at the size and
//! frame count of the boss whose fighting pattern it shares, and stands
//! apart from every other boss by its shape alone.

use crate::canvas::Canvas;
use crate::palette::outlined_art;

/// Tokmak, the Goblin King (32x32), drawn in greens and worn in his
/// goblins' violet: a fat goblin under a three-pointed gold crown set with
/// a ruby, long ears out to the sides, yellow eyes and a toothy grin over
/// a round belly and a gold belt. A mantle of autumn leaves lies on his
/// shoulders over a cloak of bark that falls wide to a hem of fallen
/// leaves, and he holds up a thorn sceptre, a venom-green bud in a crown
/// of thorns. In his second frame, as he calls his goblins, the sceptre
/// rises and its bud bursts open, he bellows, and his hem sways.
pub fn goblin_king() -> Vec<Canvas> {
    const HOLDING: [&str; 32] = [
        "................................",
        "................Y..........m.m..",
        "...........y....y....y......r...",
        "...........yy..yYy..yy.....mrm..",
        "...........yYyyyryyyYy....RvvR..",
        ".L.........OyOyOyOyOyO...mrvYrm.",
        ".LL......gLLLLLLLLLLLLLg..RvR...",
        "..LL....gLLLLLLLLLLLLLLLgmLb.m..",
        "...LLLLgLLlkkLLLLLkklLLLgLLLb...",
        "....LLLLLLyykLLLLLykyLLLLLL.b...",
        ".....GLLLLlLLLLGLLLLlLLLLLG.b...",
        "........GLLLLLLlLLLLLLLLG...b...",
        "........GLLGwkwkwkwkwGLLG...b...",
        ".......yOGLLGGGGGGGGLLGOy...b...",
        ".....yOOrOGGLLLLLLLLGGOrOOLLbL..",
        "....OrOyOrOtLLLLLLLLLtOrOyGLbL..",
        "...bOrOOrOOBtLLLLLLLtBOOrOrrbb..",
        "...bBmrOmrBBlLLLLLLLLlBBrmOmbb..",
        "..bBtBmBBBblLLLLLLLLlbBBBmbBbBb.",
        "..btBBBbBBblLLLLLLLLlbBBbBBBBBb.",
        "..btBOBbBBbbyyyYyyyybbBBbBrBBBb.",
        "..btryBBbBbtlLLyLLLltbBbBBOyBBb.",
        ".btBBBBbBBbtllLLLLLllbBBbBBBBBb.",
        ".btBBbBBBBbbtlllllltbbBBBBBBBBb.",
        ".btBBbBBBBBbbtttttttbBBBBBBOBBb.",
        ".btBBbBBBBBBbbbbbbbbBBBBBBBryBb.",
        ".btBBBbBBBBBBBBBBBBBBBBBBBbBBBb.",
        ".bbObyObbrObOybbrObyOrbbOrbbybb.",
        "..r...y..O..r..O..y..r...O..r...",
        ".........GGGG....GGGG...........",
        "........bBBBBb..bBBBBb..........",
        ".......bbbbbbb..bbbbbbb.........",
    ];
    const CALLING: [&str; 32] = [
        "..........................m.m.m.",
        "................Y..........mrm..",
        "...........y....y....y...mRvYvRm",
        "...........yy..yYy..yy...mrYYYrm",
        "...........yYyyyryyyYy...mRvYvRm",
        ".L.........OyOyOyOyOyO.....mrm..",
        ".LL......gLLLLLLLLLLLLLg..mLb.m.",
        "..LL....gLLLLLLLLLLLLLLLg.LLb...",
        "...LLLLgLLlkkLLLLLkklLLLgLLLb...",
        "....LLLLLLyykLLLLLykyLLLLLL.b...",
        ".....GLLLLlLLLLGLLLLlLLLLLG.b...",
        "........GLLLLLLlLLLLLLLLG...b...",
        "........GLLkwkkkkkwkLLLG..LLbL..",
        ".......yOGLLkmmmmmkLLGOy..GLbL..",
        ".....yOOrOGGLkwwwkLLGGOrOOy.b...",
        "....OrOyOrOtLGGGGGGLLtOrOyOOb...",
        "...bOrOOrOOBtLLLLLLLtBOOrOrrbb..",
        "...bBmrOmrBBlLLLLLLLLlBBrmOmbb..",
        "..bBtBmBBBblLLLLLLLLlbBBBmbBbBb.",
        "..btBBBbBBblLLLLLLLLlbBBbBBBBBb.",
        "..btBOBbBBbbyyyYyyyybbBBbBrBBBb.",
        "..btryBBbBbtlLLyLLLltbBbBBOyBBb.",
        ".btBBBBbBBbtllLLLLLllbBBbBBBBBb.",
        ".btBBbBBBBbbtlllllltbbBBBBBBBBb.",
        ".btBBbBBBBBbbtttttttbBBBBBBOBBb.",
        ".btBBbBBBBBBbbbbbbbbBBBBBBBryBb.",
        ".btBBBbBBBBBBBBBBBBBBBBBBBbBBBb.",
        ".bbbOrbyObbrObOybbrObyOrbOrbbyb.",
        "...r...y..O..r..O..y..r..O...r..",
        ".........GGGG....GGGG...........",
        "........bBBBBb..bBBBBb..........",
        ".......bbbbbbb..bbbbbbb.........",
    ];
    vec![outlined_art(&HOLDING), outlined_art(&CALLING)]
}

/// Buzgoz, the Ice Watcher (32x32): a tall totem of blue ice-stone,
/// crowned with ice shards, carved fins out at its sides, an icicle hung
/// from one, and one great round eye with a slit pupil under a heavy brow,
/// above a fanged mouth; below, a pillar of carved bands and frost runes
/// on a grey stone plinth, the side away from the light in shade. In its
/// second frame the eye blazes white, the pupil lost in the glare, and
/// its runes and crown take the light.
pub fn ice_sentinel() -> Vec<Canvas> {
    const WATCHING: [&str; 32] = [
        "...............II...............",
        "...........U...ii...U...........",
        "...........iU..ii..Ui...........",
        "........U..iiUUiiUUii..U........",
        "........iU.iiiiiiiiii.Ui........",
        ".........nnUiUiUUiUiUnn.........",
        ".........nUUUUUUUUUUUun.........",
        ".........nu1111111111nn.........",
        "....i....nuuu1kkkk1uunn....U....",
        "....Uu...nuu1kUuuUk1unn...nu....",
        "....nUuunuukUiinniiUknnnnnun....",
        ".....nUunuukUiInnIiUknnnnun.....",
        ".....nuunuukUiInnIiUknnnnnn.....",
        "......nnnuukUiinniiUknnnnn......",
        "......i..nuuukUuuUkuunn..U......",
        ".........nuuuukkkkuuunn.........",
        ".........nuuuuuuuuuuunn.........",
        ".........nuk11111111knn.........",
        ".........nuuwuuuuuuwunn.........",
        "..........iUiUiUUiUiUU..........",
        "..........nuuuuuuuuuun..........",
        "..........nu11111111un..........",
        "..........nuUuuUUuuUun..........",
        "..........nu11111111un..........",
        "..........nuuuuuuuuuun..........",
        "..........nuiuuuuuuiun..........",
        "..........nuuuuuuuuuun..........",
        "........1111111111111111........",
        ".......123333333333332211.......",
        "......12222222222222211111......",
        "......11111111111111111111......",
        "................................",
    ];
    const BLAZING: [&str; 32] = [
        "...............II...............",
        "...........i...II...i...........",
        "...........Ii..II..iI...........",
        "........i..IIiiIIiiII..i........",
        "........Ii.IIIIIIIIII.iI........",
        ".........nniIiIiiIiIinn.........",
        ".........niiiiiiiiiiiun.........",
        ".........nu1111111111nn.........",
        "....I....nuuu1kkkk1uunn....i....",
        "....iu...nuu1kUUUUk1unn...nu....",
        "....niuunuukUIwwwwIUknnnnnun....",
        ".....niunuukUwwwwwwUknnnnun.....",
        ".....nuunuukUwwwwwwUknnnnnn.....",
        "......nnnuukUIwwwwIUknnnnn......",
        "......I..nuuukUUUUkuunn..i......",
        ".........nuuuukkkkuuunn.........",
        ".........nuuuuuuuuuuunn.........",
        ".........nuk11111111knn.........",
        ".........nuuwuuuuuuwunn.........",
        "..........IiIiIiiIiIii..........",
        "..........nuuuuuuuuuun..........",
        "..........nu11111111un..........",
        "..........nuiuuiiuuiun..........",
        "..........nu11111111un..........",
        "..........nuuuuuuuuuun..........",
        "..........nuIuuuuuuIun..........",
        "..........nuuuuuuuuuun..........",
        "........1111111111111111........",
        ".......123333333333332211.......",
        "......12222222222222211111......",
        "......11111111111111111111......",
        "................................",
    ];
    vec![outlined_art(&WATCHING), outlined_art(&BLAZING)]
}

/// Kumkan, the Dune Breaker (32x32): a hulking brute of dark sandstone
/// banded in bronze, its ram's head low between great bronze pauldrons
/// under a bronze brow plate, red eyes, a pale muzzle and a bronze nose
/// ring, two grey ridged horns curling round from its brow, a bronze disc
/// on its chest and a bronze belt, short bowed legs, and long arms down to
/// two huge fists banded at the knuckles. In its second frame it heaves
/// its fists up to slam, its shoulders rise, its eyes flare and it bares
/// its maw.
pub fn dune_breaker() -> Vec<Canvas> {
    const PLANTED: [&str; 32] = [
        "................................",
        "................................",
        ".....3334..............4222.....",
        "...33444431..bbbbbb..13444422...",
        "..3422211...bOyyyyOb...1111142..",
        ".342b......bbOOOOOObb......b142.",
        ".32b..33...bRYbttbYRb...22..b12.",
        ".32..3421..btsstttBBb..1142..12.",
        ".321.3.1....bsttttBb....1.2.112.",
        "..3211b.....btstttBb.....b1112..",
        "...111bbbb...bttttb...bbbb111...",
        "...bOyyyOObbBbktBkbBbbOOyyyOb...",
        "..bOyYyOOObBtBbOObBBBbOOOyYyOb..",
        "..bOyyOOOmbBBBOyyOBBBbmOOOyyOb..",
        "..bmOOOOmmbBBOyYyyOBBbmmOOOOmb..",
        "...bbmmmbbBBBOyyyyOBBbbbmmmbb...",
        "..bBtBb.bBtBBmOyyOmBBbbb.bbbbb..",
        "..bBtBb..bBBBBmmmmBBBbb..bbbbb..",
        "..bBtBb..bBtBBBBBBBBbbb..bbbbb..",
        "..bBtBb..bOyOyOyOyOyOmb..bbbbb..",
        "..bBtBb...bbbbbbbbbbbbb..bbbbb..",
        "..bBtBb...bBBb....bBbb...bbbbb..",
        ".bbbbbbb..bBtb....bBbb..bbbbbbb.",
        "bBtBtBBbb.bBBb....bbbb.bbbbBbBbb",
        "bOyOyOyOb.bBtb....bBbb.bOyOyOyOb",
        "bBBBBBBbbbBBBbb..bbBbbbbbbbbbbbb",
        "bBtBtBbbbbbbbbb..bbbbbbbbbbBbBbb",
        "bbBBBBbbb..............bbbbbbbbb",
        ".bbbbbbb................bbbbbbb.",
        "................................",
        "................................",
        "................................",
    ];
    const RAISED: [&str; 32] = [
        "................................",
        "................................",
        ".....3334..............4222.....",
        "...33444431..bbbbbb..13444422...",
        "..3422211...bOyyyyOb...1111142..",
        ".342b......bbOOOOOObb......b142.",
        ".32b..33...bYwbBBbwYb...22..b12.",
        ".32..3421..btsstttBBb..1142..12.",
        ".321.3b1bb..bsttttBb..bb1b2.112.",
        "..3211byOOb.btstttBb.bOOyb1112..",
        "..b111yOOObbBbttttbBbbOOOy111b..",
        "..bOyyOOOmbBtbkmmkbBBbmOOOyyOb..",
        "..bmOOOOmmbBBBbOObBBBbmmOOOOmb..",
        "...bbmmmbbtBBOyYyyOBBBbbmmmbb...",
        "..bBtBb.bBBBBOyyyyOBBbbb.bbbbb..",
        ".bbbbbbbbBtBBmOyyOmBBbbbbbbbbbb.",
        "bBtBtBBbbbBBBBmmmmBBBbbbbbbBbBbb",
        "bOyOyOyObbBtBBBBBBBBbbbbOyOyOyOb",
        "bBBBBBBbbbOyOyOyOyOyOmbbbbbbbbbb",
        "bBtBtBbbb.bbbbbbbbbbbbbbbbbBbBbb",
        "bbBBBBbbb..............bbbbbbbbb",
        ".bbbbbbb..bBBb....bBbb..bbbbbbb.",
        "..........bBtb....bBbb..........",
        "..........bBBb....bbbb..........",
        "..........bBtb....bBbb..........",
        ".........bBBBbb..bbBbbb.........",
        ".........bbbbbb..bbbbbb.........",
        "................................",
        "................................",
        "................................",
        "................................",
        "................................",
    ];
    vec![outlined_art(&PLANTED), outlined_art(&RAISED)]
}

/// Sazgoz, the Reed Watcher (32x32): a drowned idol, a great stone head
/// sunk to its jaw in the marsh, moss thick on its crown and strands of
/// weed hung from its brow and cheeks, a crack down its shaded side. In
/// its one eye socket hangs a lantern, capped and dark-framed, its flame
/// warm against the cold stone; under a worn nose its mouth gapes on black
/// water. Reeds and cattails stand at its foot in the mud. In its second
/// frame the lantern blazes and the weed sways.
pub fn reed_watcher() -> Vec<Canvas> {
    const GLOWING: [&str; 32] = [
        "................................",
        "................................",
        "................................",
        "..........hhlLh.hhL.............",
        "........hLlLlhGhlLhl33h.........",
        ".......hlLhGGh33GhG33lh3........",
        "......hhl3G333333G3333h312......",
        ".....3h33333333333333333122.....",
        "....l333322222222222222321l2....",
        "....h3l22G1111kkkk11111G21h2....",
        "...3h2h22g21kkkbbkkk122g22h2l...",
        "...3l2h22g21kkbBBbkk122g22l2h...",
        "..33h2l22G21kkyYYykk122G22h2h2..",
        "..32h2h22g21kkOYYOkk122g22h2l2..",
        "..32l2h22g21kkyOOykk122g22l2h2..",
        "..32h2l22221kkkbbkkk122G22h2h2..",
        "..32h2h22221kkkkkkkk122g22h2l2..",
        "..3222h222222G2332G2222222l222..",
        "..3222l222222g2222g2222222h222..",
        "..3222h222222g1111g22222222222..",
        "..3222h222221GkkkkG12222222222..",
        "...322222221kkkkkkgk122222222...",
        "B..322222221kknnnnkk1222B2222...",
        "tB..322222221kkkkkk1222Bt222B...",
        "tb.B122222222111111222b2t22bB...",
        ".t.t222222222222222222t2t22t2...",
        ".t.B..................t.b..t....",
        ".t.t..................t....t....",
        "..ssB.BBb..BBBBbBbbBB..Bbb.BssB.",
        "................................",
        "................................",
        "................................",
    ];
    const BLAZING: [&str; 32] = [
        "................................",
        "................................",
        "................................",
        "..........hhlLh.hhL.............",
        "........hLlLlhGhlLhl33h.........",
        ".......hlLhGGh33GhG33lh3........",
        "......hhl3G333333G3333h312......",
        ".....3h33333333333333333122.....",
        "....l333322222222222222321l2....",
        "....h3l22G1111kkkk11111G21h2....",
        "...3h2h22g21kkkbbkkk122g22h2l...",
        "...3l2h22g21kkbBBbkk122g22l2h...",
        "..33h2l22G21kkYwwYkk122G22h2h2..",
        "..322hh222g1kkYwwYkk122g22h2l2..",
        "..322lh222g1kkyYYykk1222h22l2h..",
        "..322hl22221kkkbbkkk1222l22h2h..",
        "..322h2h2221kkkkkkkk1222h22h2l..",
        "..32222h22222G2332G22222222l22..",
        "..32222l22222g2222g22222222h22..",
        "..32222h22222g1111g22222222222..",
        "..32222h22221kGkkkkG2222222222..",
        "...322222221kkkkkkkg122222222...",
        "B..322222221kknnnnkk1222B2222...",
        "tB..322222221kkkkkk1222Bt222B...",
        "tb.B122222222111111222b2t22bB...",
        ".t.t222222222222222222t2t22t2...",
        ".t.B..................t.b..t....",
        ".t.t..................t....t....",
        "..ssB.BBb..BBBBbBbbBB..Bbb.BssB.",
        "................................",
        "................................",
        "................................",
    ];
    vec![outlined_art(&GLOWING), outlined_art(&BLAZING)]
}

/// Kozhan, the Cinder Caller (32x32): a fire priest in a long robe of
/// pale tan homespun that flares to a gold-trimmed hem, a maroon stole
/// stitched in gold down its front, a maroon hood round a mask of pale
/// bone marked with a red brand, slit eyes that glow red and dark streaks
/// below them, two grey horns sweeping up out of the hood, and his arms
/// held out wide, fire burning in both bare hands. In his second frame the
/// flames leap higher, his hands rise, the mask's eyes blaze and his hem
/// stirs: tan, bone and gold against the slate, the fire his only bright
/// red.
pub fn cinder_caller() -> Vec<Canvas> {
    const CHANTING: [&str; 32] = [
        "................................",
        ".....3....................3.....",
        ".....43..................34.....",
        ".....43......BBBBBB......34.....",
        ".....343....BmmmmmmB....343.....",
        "......3432.BmSYrrYtmB.2343......",
        ".......3332bmSSYYStmb2333.......",
        "....y......BmkRkkRkmB......y....",
        "...yO......BmSkSSktmB......Oy...",
        "...OYy.....BmSkSSktmB.....yYO...",
        "..OYYO......BmSrrtmB......OYYO..",
        "..rOOr......BbmttmbB......rOOr..",
        "...ff........BbmmbB........ff...",
        "..ffffBBBBB.BttmmttB.BBBBBffff..",
        "...BtstttttBtsmyymtB.tttttstB...",
        "..BtstttttBBtsmyymttBBtttttstB..",
        "..BmyymBBBBtssmyymttB.BBBmyymB..",
        "...BBBB...BtstmymmttB....BBBB...",
        "..........BtstmyymtttB..........",
        "..........BtstmyymtttB..........",
        ".........BtsstmmymtttB..........",
        ".........BtsttmyymtttBB.........",
        ".........BtsttmyymtttBB.........",
        "........BtssttmymmttttBB........",
        "........BtstttmyymttttBB........",
        "........BtstttmyymttttBB........",
        "........BtssttmmymttttBB........",
        "........BOyOyOyOyOyOyOyB........",
        "........BBBBBBBBBBBBBBBB........",
        "................................",
        "................................",
        "................................",
    ];
    const FLARING: [&str; 32] = [
        "................................",
        ".....3....................3.....",
        ".....43..................34.....",
        ".....43......BBBBBB......34.....",
        "...y.343....BmmmmmmB....343.y...",
        "...Oy.3432.BmSYrrYtmB.2343.yO...",
        "..yOY..3332bmSSYYStmb2333..YOy..",
        "..OYYy.....BmkYkkYkmB.....yYYO..",
        "..OYwO.....BmSOSSOtmB.....OwYO..",
        "..rOYO.....BmSkSSktmB.....OYOr..",
        "..rOOr......BmSrrtmB......rOOr..",
        "...ff.......BbmttmbB.......ff...",
        "..ffffBBBBB..BbmmbB..BBBBBffff..",
        "...Btsttttt.BttmmttB.tttttstB...",
        "..BtstttttBBtsmyymtB.BtttttstB..",
        "..BmyymBBB.BtsmyymttB.BBBmyymB..",
        "...BBBB...BtssmyymttB....BBBB...",
        "..........BtstmymmttB...........",
        "..........BtstmyymtttB..........",
        "..........BtstmyymtttB..........",
        ".........BtsstmmymtttB..........",
        ".........BtsttmyymtttBB.........",
        ".........BtsttmyymtttBB.........",
        "........BtssttmymmttttBB........",
        "........BtstttmyymttttBB........",
        "........BtstttmyymttttBB........",
        "........BtssttmmymttttBB........",
        "........BBOyOyOyOyOyOyOy........",
        ".........BBBBBBBBBBBBBBB........",
        "................................",
        "................................",
        "................................",
    ];
    vec![outlined_art(&CHANTING), outlined_art(&FLARING)]
}
