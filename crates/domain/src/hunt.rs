//! The hunt (#567): foes have lairs on the map, and the dragon friend becomes
//! what it eats there. A lair's guards rise when the hero steps in; beaten,
//! they leave a morsel, and the dragon fed with it takes on that foe's power
//! for the run. It holds a few at once, and two held together mix.
//!
//! [`HuntRules::plan`] lays out a run's lairs, [`Hunt::step`] moves them on
//! each gameplay step, and [`HuntRules::power`] is what the meals come to.
//! The numbers are data: `assets/data/hunt.ron`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::bestiary::MonsterKind;
use crate::companion::{Chain, Chill, CompanionSpec, Curse};
use crate::math;
use crate::ports::RandomSource;
use crate::profile::RealmId;
use crate::tuning::{TuningError, check_numbers};
use crate::world::{TileSource, WorldMap};

/// Mixed into the run's seed for the hunt's own dice, so they never shift the
/// run's.
pub const HUNT_SALT: u64 = 0x4A97_0EA7_0D1E_0567;

/// Spots tried for a lair before the run goes without it.
const SPOT_TRIES: usize = 24;

/// What the dragon friend can eat, by the foe it comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Meal {
    Slime,
    Bat,
    Goblin,
    Wyrmling,
}

impl Meal {
    pub const ALL: [Meal; 4] = [Meal::Slime, Meal::Bat, Meal::Goblin, Meal::Wyrmling];

    /// Whose lair it lies in.
    pub fn kind(self) -> MonsterKind {
        match self {
            Meal::Slime => MonsterKind::Slime,
            Meal::Bat => MonsterKind::Bat,
            Meal::Goblin => MonsterKind::Goblin,
            Meal::Wyrmling => MonsterKind::Wyrmling,
        }
    }
}

/// What two meals held together make.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Mix {
    Cloudburst,
    StickyFingers,
    MoltenRain,
    NightMarket,
    DuskCurse,
    HoardFever,
}

impl Mix {
    pub const ALL: [Mix; 6] = [
        Mix::Cloudburst,
        Mix::StickyFingers,
        Mix::MoltenRain,
        Mix::NightMarket,
        Mix::DuskCurse,
        Mix::HoardFever,
    ];

    /// The two meals it takes.
    pub fn meals(self) -> [Meal; 2] {
        match self {
            Mix::Cloudburst => [Meal::Slime, Meal::Bat],
            Mix::StickyFingers => [Meal::Slime, Meal::Goblin],
            Mix::MoltenRain => [Meal::Slime, Meal::Wyrmling],
            Mix::NightMarket => [Meal::Bat, Meal::Goblin],
            Mix::DuskCurse => [Meal::Bat, Meal::Wyrmling],
            Mix::HoardFever => [Meal::Goblin, Meal::Wyrmling],
        }
    }

    /// The mixes the meals `held` make.
    pub fn of(held: &[Meal]) -> impl Iterator<Item = Mix> + '_ {
        Mix::ALL.into_iter().filter(|mix| mix.meals().iter().all(|meal| held.contains(meal)))
    }
}

/// What a meal (or a mix) does to the dragon's breath; `hunt.ron` explains
/// each part.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Power {
    pub bolts: u32,
    pub damage: f32,
    pub haste: f32,
    pub size: f32,
    pub pierce: u32,
    pub leaps: u32,
    pub leap_range: f32,
    pub chill: Option<Chill>,
    pub curse: Option<Curse>,
    pub double_embers: f32,
}

impl Default for Power {
    fn default() -> Self {
        Self {
            bolts: 0,
            damage: 1.0,
            haste: 1.0,
            size: 1.0,
            pierce: 0,
            leaps: 0,
            leap_range: 0.0,
            chill: None,
            curse: None,
            double_embers: 0.0,
        }
    }
}

impl Power {
    /// Both at once.
    #[must_use]
    pub fn and(self, other: Power) -> Power {
        Power {
            bolts: self.bolts + other.bolts,
            damage: self.damage * other.damage,
            haste: self.haste * other.haste,
            size: self.size * other.size,
            pierce: self.pierce + other.pierce,
            leaps: self.leaps + other.leaps,
            leap_range: self.leap_range.max(other.leap_range),
            chill: self.chill.or(other.chill),
            curse: self.curse.or(other.curse),
            double_embers: self.double_embers + other.double_embers,
        }
    }

    /// `breath` with this power in it, and how many more bolts a volley has.
    /// What the dragon does by nature it keeps doing.
    pub fn in_breath(&self, breath: &CompanionSpec) -> (CompanionSpec, u32) {
        let mut fed = *breath;
        let mut bolts = self.bolts;
        fed.bolt_radius *= self.size;
        fed.chill = fed.chill.or(self.chill);
        fed.curse = fed.curse.or(self.curse);
        if self.leaps > 0 {
            if fed.bloom.is_some() || fed.beam.is_some() {
                bolts += self.leaps;
            } else {
                let own = fed.chain.unwrap_or(Chain { leaps: 0, range: 0.0 });
                fed.chain =
                    Some(Chain { leaps: own.leaps + self.leaps, range: own.range.max(self.leap_range) });
            }
        }
        (fed, bolts)
    }

    fn validate(&self, name: &str) -> Result<(), TuningError> {
        check_numbers(
            name,
            &[
                ("damage", self.damage, true),
                ("haste", self.haste, true),
                ("size", self.size, true),
                ("leap_range", self.leap_range, self.leaps > 0),
                ("double_embers", self.double_embers, false),
            ],
        )
    }
}

/// A foe's lair: how many guard it, and what their morsel gives.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MealSpec {
    pub guards: (u32, u32),
    pub power: Power,
}

/// The hunt's numbers, as read from `assets/data/hunt.ron`, which explains
/// each.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HuntRules {
    pub realms: BTreeMap<RealmId, Vec<Meal>>,
    pub distance: (f32, f32),
    pub radius: f32,
    pub spread: (f32, f32),
    pub wakes_after: f32,
    pub reach: f32,
    pub stand: f32,
    pub refill: f32,
    pub room: usize,
    pub kuts_every_until: u32,
    pub meals: BTreeMap<Meal, MealSpec>,
    pub mixes: BTreeMap<Mix, Power>,
}

/// The shipped hunt file, embedded in every build.
pub const SHIPPED_HUNT: &str = include_str!("../../../assets/data/hunt.ron");

impl Default for HuntRules {
    fn default() -> Self {
        Self::shipped()
    }
}

impl HuntRules {
    /// The rules every build ships with. Its tests make sure they load.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_HUNT).unwrap_or_else(|error| panic!("assets/data/hunt.ron: {error}"))
    }

    /// Reads and validates a hunt file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let rules: HuntRules = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        rules.validate()?;
        Ok(rules)
    }

    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |what: String| Err(TuningError(format!("hunt: {what}")));
        check_numbers(
            "hunt",
            &[
                ("distance", self.distance.0, true),
                ("radius", self.radius, true),
                ("spread", self.spread.0, false),
                ("wakes_after", self.wakes_after, false),
                ("reach", self.reach, true),
                ("stand", self.stand, true),
                ("refill", self.refill, true),
            ],
        )?;
        if self.distance.1 < self.distance.0 || self.spread.1 < self.spread.0 {
            return fail("distance and spread go from the least to the most".into());
        }
        if self.room == 0 || self.kuts_every_until == 0 {
            return fail("room and kuts_every_until must be at least 1".into());
        }
        for meal in Meal::ALL {
            let Some(spec) = self.meals.get(&meal) else {
                return fail(format!("{meal:?} has no entry in meals"));
            };
            if spec.guards.0 == 0 || spec.guards.1 < spec.guards.0 {
                return fail(format!("{meal:?}: guards go from at least 1 to the most"));
            }
            spec.power.validate(&format!("hunt {meal:?}"))?;
        }
        for mix in Mix::ALL {
            match self.mixes.get(&mix) {
                Some(power) => power.validate(&format!("hunt {mix:?}"))?,
                None => return fail(format!("{mix:?} has no entry in mixes")),
            }
        }
        Ok(())
    }

    /// Lays out the lairs of a run in `realm`: each in its own part of the
    /// compass, so a hunt is a way to choose. One that finds no walkable
    /// ground is left out.
    pub fn plan(&self, realm: RealmId, ground: &dyn TileSource, rng: &mut dyn RandomSource) -> Hunt {
        let Some(meals) = self.realms.get(&realm).filter(|meals| !meals.is_empty()) else {
            return Hunt::default();
        };
        let mut order = meals.clone();
        for last in (1..order.len()).rev() {
            order.swap(last, rng.index(last + 1));
        }
        let (sx, sy) = WorldMap::tile_coords(ground.spawn_point().0, ground.spawn_point().1);
        let slice = std::f32::consts::TAU / order.len() as f32;
        let turn = rng.range(0.0, slice);
        // The middle half of its part, so two never lie side by side.
        let lairs = order.iter().enumerate().filter_map(|(part, &meal)| {
            let from = turn + slice * (part as f32 + 0.25);
            (0..SPOT_TRIES).find_map(|_| {
                let angle = rng.range(from, from + slice * 0.5);
                let distance = rng.range(self.distance.0, self.distance.1);
                let at = (
                    sx + (math::cos(angle) * distance).round() as i32,
                    sy + (math::sin(angle) * distance).round() as i32,
                );
                let open = (-1..=1).all(|x| (-1..=1).all(|y| ground.tile(at.0 + x, at.1 + y).is_walkable()));
                open.then_some(Lair { meal, at, state: LairState::Quiet })
            })
        });
        Hunt { lairs: lairs.collect(), ..Hunt::default() }
    }

    /// How many guard a lair of `meal`.
    pub fn guards(&self, meal: Meal, rng: &mut dyn RandomSource) -> u32 {
        let (least, most) = self.meals[&meal].guards;
        least + rng.index((most - least + 1) as usize) as u32
    }

    /// What the meals `held` come to, their mixes included.
    pub fn power(&self, held: &[Meal]) -> Power {
        let own = held.iter().map(|meal| self.meals[meal].power);
        own.chain(Mix::of(held).map(|mix| self.mixes[&mix])).fold(Power::default(), Power::and)
    }
}

/// How things stand in a lair.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum LairState {
    /// Its guards lie low.
    Quiet,
    /// They are up, and some still stand.
    Roused,
    /// They are beaten and the morsel lies there; the hero has stood by it
    /// for `beside` seconds.
    Ready { beside: f32 },
    /// Eaten from; guarded again in `left` seconds.
    Bare { left: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Lair {
    pub meal: Meal,
    /// The tile in its middle.
    pub at: (i32, i32),
    pub state: LairState,
}

/// Something that came of a step; lairs are named by their index.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HuntEvent {
    /// The guards rise.
    Roused(usize),
    /// The last of them fell.
    Cleared(usize),
    /// The dragon ate; `lost` made room for it.
    Fed { meal: Meal, lost: Option<Meal>, mix: Option<Mix> },
}

/// A run's hunt: its lairs, and what the dragon has eaten.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Hunt {
    pub lairs: Vec<Lair>,
    /// The meals whose power the dragon holds, the oldest first.
    pub held: Vec<Meal>,
    /// How often it was fed.
    pub fed: u32,
}

impl Hunt {
    /// Moves the lairs on by `dt` seconds. While `asleep` (early in the run,
    /// or a boss is out) none is roused. `guards` counts the guards still
    /// standing of each lair.
    pub fn step(
        &mut self,
        dt: f32,
        hero: (f32, f32),
        asleep: bool,
        guards: impl Fn(usize) -> usize,
        rules: &HuntRules,
    ) -> Vec<HuntEvent> {
        let mut events = Vec::new();
        for index in 0..self.lairs.len() {
            let Lair { meal, at, state } = self.lairs[index];
            let (x, y) = WorldMap::tile_center(at.0, at.1);
            let away = ((x - hero.0).powi(2) + (y - hero.1).powi(2)).sqrt();
            self.lairs[index].state = match state {
                // One whose power the dragon holds is left in peace.
                LairState::Quiet if away <= rules.radius && !asleep && !self.held.contains(&meal) => {
                    events.push(HuntEvent::Roused(index));
                    LairState::Roused
                }
                LairState::Roused if guards(index) == 0 => {
                    events.push(HuntEvent::Cleared(index));
                    LairState::Ready { beside: 0.0 }
                }
                LairState::Ready { beside } if away <= rules.reach => {
                    if beside + dt < rules.stand {
                        LairState::Ready { beside: beside + dt }
                    } else {
                        events.push(self.feed(meal, rules));
                        LairState::Bare { left: rules.refill }
                    }
                }
                LairState::Ready { .. } => LairState::Ready { beside: 0.0 },
                LairState::Bare { left } if left <= dt => LairState::Quiet,
                LairState::Bare { left } => LairState::Bare { left: left - dt },
                same => same,
            };
        }
        events
    }

    fn feed(&mut self, meal: Meal, rules: &HuntRules) -> HuntEvent {
        self.fed += 1;
        let lost = self.makes_room(rules);
        self.held.retain(|&held| Some(held) != lost && held != meal);
        self.held.push(meal);
        let mix = Mix::of(&self.held).filter(|mix| mix.meals().contains(&meal)).last();
        HuntEvent::Fed { meal, lost, mix }
    }

    /// The meal whose power the next one puts out, if the dragon is full.
    pub fn makes_room(&self, rules: &HuntRules) -> Option<Meal> {
        self.held.first().copied().filter(|_| self.held.len() >= rules.room)
    }

    /// The lairs worth going to: not those eaten from, nor those whose power
    /// the dragon holds.
    pub fn open(&self) -> impl Iterator<Item = &Lair> {
        self.lairs.iter().filter(|lair| match lair.state {
            LairState::Bare { .. } => false,
            LairState::Quiet => !self.held.contains(&lair.meal),
            LairState::Roused | LairState::Ready { .. } => true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::companion::Companions;
    use crate::ports::testing::TestRng;
    use crate::profile::DragonId;
    use crate::world::Tile;

    fn meadow() -> WorldMap {
        WorldMap::from_tiles(128, 128, vec![Tile::Grass; 128 * 128])
    }

    fn hunt() -> (Hunt, HuntRules) {
        let rules = HuntRules::shipped();
        (rules.plan(RealmId::Emberwood, &meadow(), &mut TestRng(77)), rules)
    }

    fn middle(hunt: &Hunt, lair: usize) -> (f32, f32) {
        WorldMap::tile_center(hunt.lairs[lair].at.0, hunt.lairs[lair].at.1)
    }

    /// Rouses `lair`, beats its guards and feeds the dragon.
    fn eat(hunt: &mut Hunt, rules: &HuntRules, lair: usize) -> HuntEvent {
        let at = middle(hunt, lair);
        assert_eq!(hunt.step(0.1, at, false, |_| 0, rules), [HuntEvent::Roused(lair)]);
        assert!(hunt.step(0.1, at, false, |_| 3, rules).is_empty(), "guards still stand");
        assert_eq!(hunt.step(0.1, at, false, |_| 0, rules), [HuntEvent::Cleared(lair)]);
        (0..100).find_map(|_| hunt.step(0.1, at, false, |_| 0, rules).first().copied()).expect("fed")
    }

    #[test]
    fn each_foe_has_a_lair_of_its_own_well_apart() {
        for seed in 1..200u64 {
            let rules = HuntRules::shipped();
            let mut rng = TestRng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            let hunt = rules.plan(RealmId::Emberwood, &meadow(), &mut rng);
            let mut meals: Vec<Meal> = hunt.lairs.iter().map(|lair| lair.meal).collect();
            meals.sort();
            assert_eq!(meals, Meal::ALL, "seed {seed}");
            for (index, a) in hunt.lairs.iter().enumerate() {
                for b in &hunt.lairs[index + 1..] {
                    let apart = f64::from((a.at.0 - b.at.0).pow(2) + (a.at.1 - b.at.1).pow(2)).sqrt();
                    assert!(apart * 16.0 > f64::from(rules.radius) * 2.0, "seed {seed}: {a:?} {b:?}");
                }
            }
        }
        let elsewhere = HuntRules::shipped().plan(RealmId::Marsh, &meadow(), &mut TestRng(5));
        assert_eq!(elsewhere, Hunt::default(), "only Yarpak Woods has lairs so far");
    }

    #[test]
    fn a_third_meal_puts_out_the_oldest_and_a_lair_fills_again() {
        let (mut hunt, rules) = hunt();
        let meals: Vec<Meal> = hunt.lairs.iter().map(|lair| lair.meal).collect();
        assert!(matches!(eat(&mut hunt, &rules, 0), HuntEvent::Fed { lost: None, mix: None, .. }));
        assert!(matches!(eat(&mut hunt, &rules, 1), HuntEvent::Fed { lost: None, mix: Some(_), .. }));
        assert_eq!(hunt.makes_room(&rules), Some(meals[0]));
        assert!(
            matches!(eat(&mut hunt, &rules, 2), HuntEvent::Fed { lost: Some(meal), .. } if meal == meals[0])
        );
        assert_eq!(hunt.held, meals[1..3]);
        assert_eq!(hunt.open().map(|lair| lair.meal).collect::<Vec<_>>(), [meals[3]]);
        hunt.step(rules.refill, (0.0, 0.0), false, |_| 0, &rules);
        assert_eq!(hunt.open().count(), 2, "the first one's power is gone, so its lair is worth a visit");
        let held = middle(&hunt, 1);
        assert!(hunt.step(0.1, held, false, |_| 0, &rules).is_empty(), "it holds that one already");
    }

    #[test]
    fn no_lair_wakes_while_a_boss_is_out_and_walking_past_a_morsel_eats_nothing() {
        let (mut hunt, rules) = hunt();
        let at = middle(&hunt, 0);
        assert!(hunt.step(0.1, at, true, |_| 0, &rules).is_empty());
        hunt.lairs[0].state = LairState::Ready { beside: 0.0 };
        for _ in 0..20 {
            assert!(hunt.step(rules.stand * 0.7, at, false, |_| 0, &rules).is_empty());
            assert!(hunt.step(0.1, (at.0 + rules.reach + 1.0, at.1), false, |_| 0, &rules).is_empty());
        }
    }

    #[test]
    fn every_meal_and_every_mix_changes_every_dragons_breath() {
        let rules = HuntRules::shipped();
        let dragons = Companions::shipped();
        let plain = Power::default();
        for (dragon, breath) in &dragons.dragons {
            assert_eq!(plain.in_breath(breath), (*breath, 0));
            for meal in Meal::ALL {
                let power = rules.power(&[meal]);
                let changed =
                    power.in_breath(breath) != (*breath, 0) || power.haste > 1.0 || power.damage > 1.0;
                assert!(changed, "{dragon:?} {meal:?}");
            }
        }
        for mix in Mix::ALL {
            let [a, b] = mix.meals();
            let apart = rules.power(&[a]).and(rules.power(&[b]));
            assert_ne!(rules.power(&[a, b]), apart, "{mix:?} gives something of its own");
            assert_eq!(Mix::of(&[b, a]).collect::<Vec<_>>(), [mix]);
        }
        let volta = dragons.spec(DragonId::Volta);
        let fed = rules.power(&[Meal::Bat]).in_breath(volta).0;
        assert_eq!(fed.chain.unwrap().leaps, volta.chain.unwrap().leaps + 2, "lightning leaps farther still");
    }

    #[test]
    fn broken_numbers_are_refused() {
        let refused = |from: &str, to: &str| {
            assert!(SHIPPED_HUNT.contains(from), "{from}");
            HuntRules::from_ron(&SHIPPED_HUNT.replacen(from, to, 1)).is_err()
        };
        assert!(refused("room: 2", "room: 0"));
        assert!(refused("guards: (8, 10)", "guards: (8, 3)"));
        assert!(refused("MoltenRain: (pierce: 2),", ""));
        assert!(refused("stand: 0.8", "stand: 0.0"));
    }
}
