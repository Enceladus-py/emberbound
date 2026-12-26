//! The wishing tree (#615): between bosses an old tree hung with ribbons
//! stands somewhere on the map, a place to come upon. At each of its sides a
//! ribbon blows loose, a [`Wish`]: a gift and its price. The hero who stands
//! by one ties it, and both last until the next boss falls. Nothing stops for
//! the choice, and walking on is one too.
//!
//! [`Wishes::due`] says when the next tree should stand, [`WishRules::plant`]
//! where and with which ribbons, and [`Wishes::step`] what comes of the hero's
//! steps round it. The numbers are data: `assets/data/wishes.ron`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::calendar::Year;
use crate::math;
use crate::ports::RandomSource;
use crate::tuning::{TuningError, check_numbers};
use crate::world::{FlowField, TileSource, WorldMap};

/// Mixed into the run's seed for the tree's own dice, so they never shift the
/// run's.
pub const WISH_SALT: u64 = 0xD11E_4A6A_C100_0615;

/// How many places are tried for a tree.
const TRIES: usize = 48;
/// How far past its greatest distance the ways to a tree are looked for.
const DETOUR: i32 = 16;

/// A bargain: a gift with a price.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Wish {
    /// Harder blows, deeper wounds.
    Wrath,
    /// Quick feet, a silent dragon.
    Gale,
    /// Richer embers, thicker foes.
    Harvest,
    /// A dragon that breathes without rest, and weak blows.
    Dragonsong,
    /// Every kill mends, and no heart falls.
    Bloodroot,
    /// The special move again and again, and no hide to speak of.
    Feather,
}

impl Wish {
    pub const ALL: [Wish; 6] =
        [Wish::Wrath, Wish::Gale, Wish::Harvest, Wish::Dragonsong, Wish::Bloodroot, Wish::Feather];
}

/// What a bargain does, as shares of the usual (`wishes.ron` explains each).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Bargain {
    pub blows: f32,
    pub wounds: f32,
    pub feet: f32,
    pub special: f32,
    pub breath: f32,
    pub embers: f32,
    pub hearts: f32,
    pub foes: f32,
    pub mends: f32,
}

impl Bargain {
    /// No bargain at all.
    pub const NONE: Bargain = Bargain {
        blows: 1.0,
        wounds: 1.0,
        feet: 1.0,
        special: 1.0,
        breath: 1.0,
        embers: 1.0,
        hearts: 1.0,
        foes: 1.0,
        mends: 0.0,
    };

    /// Both at once: the shares multiply, what the kills give back adds up.
    pub fn and(self, other: Bargain) -> Bargain {
        Bargain {
            blows: self.blows * other.blows,
            wounds: self.wounds * other.wounds,
            feet: self.feet * other.feet,
            special: self.special * other.special,
            breath: self.breath * other.breath,
            embers: self.embers * other.embers,
            hearts: self.hearts * other.hearts,
            foes: self.foes * other.foes,
            mends: self.mends + other.mends,
        }
    }

    /// Whether anything in it helps the hero.
    pub fn gives(&self) -> bool {
        self.helps().iter().any(|share| *share > 1.0)
            || self.wounds < 1.0
            || self.foes < 1.0
            || self.mends > 0.0
    }

    /// Whether anything in it hinders.
    pub fn takes(&self) -> bool {
        self.helps().iter().any(|share| *share < 1.0) || self.wounds > 1.0 || self.foes > 1.0
    }

    fn helps(&self) -> [f32; 6] {
        [self.blows, self.feet, self.special, self.breath, self.embers, self.hearts]
    }

    /// Whether its numbers can be played, as `name` in its file.
    pub(crate) fn check(&self, name: &str) -> Result<(), TuningError> {
        check_numbers(
            name,
            &[
                ("blows", self.blows, true),
                ("wounds", self.wounds, true),
                ("feet", self.feet, true),
                ("special", self.special, true),
                ("breath", self.breath, false),
                ("embers", self.embers, false),
                ("hearts", self.hearts, false),
                ("foes", self.foes, true),
                ("mends", self.mends, false),
            ],
        )
    }
}

impl Default for Bargain {
    fn default() -> Self {
        Self::NONE
    }
}

/// The wishing tree's numbers, as read from `assets/data/wishes.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WishRules {
    pub after: f32,
    pub distance: (f32, f32),
    pub apart: f32,
    pub sight: f32,
    pub aside: f32,
    pub reach: f32,
    pub stand: f32,
    pub bargains: BTreeMap<Wish, Bargain>,
}

/// The shipped wishes file, embedded in every build.
pub const SHIPPED_WISHES: &str = include_str!("../../../assets/data/wishes.ron");

impl Default for WishRules {
    fn default() -> Self {
        Self::shipped()
    }
}

impl WishRules {
    /// The rules every build ships with. Its tests make sure they load.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_WISHES).unwrap_or_else(|error| panic!("assets/data/wishes.ron: {error}"))
    }

    /// Reads and validates a wishes file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let rules: WishRules = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        rules.validate()?;
        Ok(rules)
    }

    fn validate(&self) -> Result<(), TuningError> {
        check_numbers(
            "wishes",
            &[
                ("after", self.after, false),
                ("distance", self.distance.0, true),
                ("distance", self.distance.1, true),
                ("apart", self.apart, false),
                ("sight", self.sight, true),
                ("aside", self.aside, true),
                ("reach", self.reach, true),
                ("stand", self.stand, true),
            ],
        )?;
        if self.distance.0 > self.distance.1 {
            return Err(TuningError("wishes: distance must be (least, most)".into()));
        }
        if self.reach >= self.aside {
            return Err(TuningError(
                "wishes: reach must be below aside, or both ribbons are in reach".into(),
            ));
        }
        for (wish, bargain) in &self.bargains {
            bargain.check(&format!("wishes.bargains.{wish:?}"))?;
        }
        Ok(())
    }

    /// A tree for a hero at `hero`: where he can walk to, on open ground, clear
    /// of the tiles `taken` where that can be had. None where there is no
    /// room, or with fewer than two bargains to choose from.
    pub fn plant(
        &self,
        ground: &dyn TileSource,
        hero: (f32, f32),
        taken: &[(i32, i32)],
        rng: &mut dyn RandomSource,
    ) -> Option<Tree> {
        let mut wishes: Vec<Wish> = self.bargains.keys().copied().collect();
        if wishes.len() < 2 {
            return None;
        }
        let at = open_ground(ground, hero, self.distance, self.apart, taken, rng)?;
        let first = wishes.swap_remove(rng.index(wishes.len()));
        let second = wishes.swap_remove(rng.index(wishes.len()));
        Some(Tree {
            at: WorldMap::tile_center(at.0, at.1),
            ribbons: [first, second],
            found: false,
            beside: None,
        })
    }
}

/// A tile for something to come upon, `distance` (least, most) tiles from a
/// hero at `hero`: where they can walk to, with open ground at its sides, and
/// `apart` tiles from those `taken` where that can be had. None without room.
pub fn open_ground(
    ground: &dyn TileSource,
    hero: (f32, f32),
    distance: (f32, f32),
    apart: f32,
    taken: &[(i32, i32)],
    rng: &mut dyn RandomSource,
) -> Option<(i32, i32)> {
    let middle = WorldMap::tile_coords(hero.0, hero.1);
    let ways = FlowField::around(ground, middle, distance.1 as i32 + DETOUR);
    // Room for the ribbons at its sides too.
    let open = |(x, y): (i32, i32)| {
        ways.steps(x, y).is_some()
            && (-3..=3).all(|dx| (-1..=1).all(|dy| ground.tile(x + dx, y + dy).is_walkable()))
    };
    let clear = |(x, y): (i32, i32)| {
        taken.iter().all(|other| math::hypot((other.0 - x) as f32, (other.1 - y) as f32) >= apart)
    };
    let tried: Vec<(i32, i32)> = (0..TRIES)
        .map(|_| {
            let way = rng.range(0.0, std::f32::consts::TAU);
            let far = rng.range(distance.0, distance.1);
            (
                middle.0 + (math::cos(way) * far).round() as i32,
                middle.1 + (math::sin(way) * far).round() as i32,
            )
        })
        .filter(|&at| open(at))
        .collect();
    tried.iter().copied().find(|&at| clear(at)).or(tried.first().copied())
}

/// A tree on the map, its two ribbons still loose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tree {
    pub at: (f32, f32),
    /// The bargains, the left ribbon's first.
    pub ribbons: [Wish; 2],
    /// Whether the hero has come within sight of it.
    pub found: bool,
    /// The ribbon the hero stands by, and for how many seconds.
    pub beside: Option<(usize, f32)>,
}

impl Tree {
    /// Where the ribbon hangs.
    pub fn ribbon(&self, index: usize, rules: &WishRules) -> (f32, f32) {
        let side = if index == 0 { -rules.aside } else { rules.aside };
        (self.at.0 + side, self.at.1)
    }
}

/// What a step brought.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WishEvent {
    /// The hero has come within sight of the tree.
    Found,
    /// The hero has tied this ribbon; the other blows away.
    Tied(Wish),
    /// The boss has fallen, and the ribbon comes loose.
    Loosened(Wish),
}

/// A run's wishing trees.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Wishes {
    pub tree: Option<Tree>,
    /// The year the run passes in, and what it does (#624).
    pub year: Option<(Year, Bargain)>,
    /// The bargain in force, and what it does.
    pub bound: Option<(Wish, Bargain)>,
    /// How many ribbons were tied.
    pub tied: u32,
    /// Seconds without a boss since the last fell.
    calm: f32,
    hastened: bool,
    /// Whether the tree of this stretch has stood.
    stood: bool,
    /// The bosses slain when it began.
    slain: u32,
}

impl Wishes {
    /// What the bargain in force and the year do together
    /// ([`Bargain::NONE`] without either).
    pub fn now(&self) -> Bargain {
        let year = self.year.map_or(Bargain::NONE, |(_, bargain)| bargain);
        self.bound.map_or(year, |(_, bargain)| bargain.and(year))
    }

    /// Whether the next tree should be planted now.
    pub fn due(&self, rules: &WishRules) -> bool {
        !self.stood && (self.hastened || self.calm >= rules.after)
    }

    /// Has the next stand at once (a debug command).
    pub fn hasten(&mut self) {
        self.hastened = true;
    }

    /// The tree of this stretch, or none if there was no room for one.
    pub fn stand(&mut self, tree: Option<Tree>) {
        (self.tree, self.stood) = (tree, true);
    }

    /// Moves on by `dt` seconds, the hero at `hero`, `slain` bosses fallen so
    /// far and a `boss` out or not.
    pub fn step(
        &mut self,
        dt: f32,
        hero: (f32, f32),
        slain: u32,
        boss: bool,
        rules: &WishRules,
    ) -> Option<WishEvent> {
        if slain != self.slain {
            let loosened = self.bound.take().map(|(wish, _)| WishEvent::Loosened(wish));
            *self = Wishes { tied: self.tied, year: self.year, slain, ..Wishes::default() };
            return loosened;
        }
        if boss {
            if let Some(tree) = &mut self.tree {
                tree.beside = None;
            }
            return None;
        }
        self.calm += dt;
        let tree = self.tree.as_mut()?;
        let off = |(x, y): (f32, f32)| math::hypot(x - hero.0, y - hero.1);
        if !tree.found && off(tree.at) <= rules.sight {
            tree.found = true;
            return Some(WishEvent::Found);
        }
        let near = (0..tree.ribbons.len()).find(|&index| off(tree.ribbon(index, rules)) <= rules.reach);
        tree.beside = near.map(|index| match tree.beside {
            Some((before, seconds)) if before == index => (index, seconds + dt),
            _ => (index, dt),
        });
        let (index, _) = tree.beside.filter(|&(_, seconds)| seconds >= rules.stand)?;
        let wish = tree.ribbons[index];
        self.tree = None;
        self.tied += 1;
        self.bound = Some((wish, rules.bargains.get(&wish).copied().unwrap_or(Bargain::NONE)));
        Some(WishEvent::Tied(wish))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::TestRng;
    use crate::world::{TILE_SIZE, Tile};

    const DT: f32 = 0.1;

    struct Meadow;

    impl TileSource for Meadow {
        fn tile(&self, _: i32, _: i32) -> Tile {
            Tile::Grass
        }
        fn spawn_point(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn bounds(&self) -> Option<(f32, f32)> {
            None
        }
    }

    fn planted() -> (Wishes, WishRules) {
        let rules = WishRules::shipped();
        let mut wishes = Wishes::default();
        wishes.stand(rules.plant(&Meadow, (0.0, 0.0), &[], &mut TestRng(615)));
        (wishes, rules)
    }

    /// Stands at `at` for `seconds` and tells what came.
    fn stay(
        wishes: &mut Wishes,
        rules: &WishRules,
        at: (f32, f32),
        seconds: f32,
        boss: bool,
    ) -> Vec<WishEvent> {
        (0..(seconds / DT).round() as u32).filter_map(|_| wishes.step(DT, at, 0, boss, rules)).collect()
    }

    #[test]
    fn every_bargain_gives_and_takes() {
        let rules = WishRules::shipped();
        for wish in Wish::ALL {
            let it = rules.bargains[&wish];
            assert!(it.gives() && it.takes(), "{wish:?}: {it:?}");
        }
    }

    #[test]
    fn a_tree_stands_apart_with_two_ribbons_to_choose_from() {
        let rules = WishRules::shipped();
        for seed in 1..60 {
            let tree = rules.plant(&Meadow, (0.0, 0.0), &[(30, 0)], &mut TestRng(seed)).unwrap();
            let far = math::hypot(tree.at.0, tree.at.1) / TILE_SIZE;
            assert!((rules.distance.0 - 1.0..=rules.distance.1 + 1.0).contains(&far), "{seed}: {far}");
            let tile = WorldMap::tile_coords(tree.at.0, tree.at.1);
            assert!(math::hypot((tile.0 - 30) as f32, tile.1 as f32) >= rules.apart, "{seed}: {tile:?}");
            assert_ne!(tree.ribbons[0], tree.ribbons[1]);
        }
    }

    #[test]
    fn a_tree_is_due_once_in_each_calm_stretch() {
        let rules = WishRules::shipped();
        let mut wishes = Wishes::default();
        stay(&mut wishes, &rules, (0.0, 0.0), rules.after + 1.0, true);
        assert!(!wishes.due(&rules), "a boss is out");
        stay(&mut wishes, &rules, (0.0, 0.0), rules.after + 1.0, false);
        assert!(wishes.due(&rules));
        wishes.stand(None);
        stay(&mut wishes, &rules, (0.0, 0.0), rules.after * 2.0, false);
        assert!(!wishes.due(&rules), "it had no room this time");
        wishes.step(DT, (0.0, 0.0), 1, false, &rules);
        stay_after(&mut wishes, &rules, 1, rules.after + 1.0);
        assert!(wishes.due(&rules), "the next stretch has its own");
    }

    fn stay_after(wishes: &mut Wishes, rules: &WishRules, slain: u32, seconds: f32) {
        for _ in 0..(seconds / DT) as u32 {
            wishes.step(DT, (0.0, 0.0), slain, false, rules);
        }
    }

    #[test]
    fn standing_by_a_ribbon_ties_it_until_the_boss_falls() {
        let (mut wishes, rules) = planted();
        let tree = wishes.tree.unwrap();
        let there = tree.ribbon(1, &rules);
        assert_eq!(stay(&mut wishes, &rules, there, rules.stand * 0.5, false), [WishEvent::Found]);
        assert_eq!(wishes.now(), Bargain::NONE);
        // Stepping between the two starts it over.
        assert!(stay(&mut wishes, &rules, tree.at, DT, false).is_empty());
        assert!(stay(&mut wishes, &rules, there, rules.stand * 0.8, false).is_empty());
        let wish = tree.ribbons[1];
        assert_eq!(stay(&mut wishes, &rules, there, rules.stand, false), [WishEvent::Tied(wish)]);
        assert_eq!((wishes.now(), wishes.tied, wishes.tree), (rules.bargains[&wish], 1, None));
        assert_eq!(wishes.step(DT, there, 1, false, &rules), Some(WishEvent::Loosened(wish)));
        assert_eq!((wishes.now(), wishes.tied), (Bargain::NONE, 1));
    }

    #[test]
    fn the_year_goes_with_a_ribbon_and_outlasts_it() {
        let (mut wishes, rules) = planted();
        let hard = Bargain { blows: 1.5, mends: 0.5, ..Bargain::NONE };
        wishes.year = Some((Year::Leopard, hard));
        assert_eq!(wishes.now(), hard);
        wishes.bound = Some((Wish::Wrath, Bargain { blows: 2.0, wounds: 1.5, mends: 1.0, ..Bargain::NONE }));
        assert_eq!(wishes.now(), Bargain { blows: 3.0, wounds: 1.5, mends: 1.5, ..Bargain::NONE });
        wishes.step(DT, (0.0, 0.0), 1, false, &rules);
        assert_eq!(wishes.now(), hard, "the boss took only the ribbon");
    }

    #[test]
    fn nothing_is_tied_while_a_boss_is_out_nor_from_the_trunk() {
        let (mut wishes, rules) = planted();
        let tree = wishes.tree.unwrap();
        assert!(stay(&mut wishes, &rules, tree.ribbon(0, &rules), rules.stand * 3.0, true).is_empty());
        assert_eq!(stay(&mut wishes, &rules, tree.at, rules.stand * 3.0, false), [WishEvent::Found]);
        assert_eq!(wishes.tied, 0);
    }

    #[test]
    fn numbers_that_make_no_sense_are_refused() {
        let refuse = |from: &str, to: &str| {
            assert!(SHIPPED_WISHES.contains(from));
            WishRules::from_ron(&SHIPPED_WISHES.replacen(from, to, 1)).unwrap_err().0
        };
        assert!(refuse("reach: 15.0", "reach: 40.0").contains("reach"));
        assert!(refuse("distance: (26.0, 40.0)", "distance: (30.0, 28.0)").contains("distance"));
        assert!(refuse("blows: 1.6", "blows: 0.0").contains("Wrath"));
    }
}
