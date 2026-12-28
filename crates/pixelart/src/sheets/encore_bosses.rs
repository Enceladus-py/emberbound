//! The encore's own bosses (#359, drawn in #348): Buzgoz, the Ice Watcher,
//! of Buzkar, and Sazgoz, the Reed Watcher, of Sazkara. Tokmak, the Goblin
//! King, and Kozhan, the Cinder Caller, are drawn in [`super::summoners`],
//! and Kumkan, the Dune Breaker, in [`super::brutes`]. Each is drawn at the
//! size of the boss whose fighting pattern it shares, and stands apart from
//! every other boss by its shape alone.

use crate::canvas::Canvas;
use crate::palette::outlined_art;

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
