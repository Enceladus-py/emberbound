//! The hunt (#567): foes have lairs on the map, and the dragon friend becomes
//! what it eats there. A lair's guards rise when the hero steps in; beaten,
//! they leave a morsel, and the dragon fed with it takes on that foe's power
//! for the run. It holds a few at once, and two held together mix.
//!
//! [`HuntRules::plan`] lays out a run's lairs, [`Hunt::step`] moves them on
//! each gameplay step, and [`HuntRules::power`] is what the meals come to.
//! The numbers are data: `assets/data/hunt.ron`.

use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};

use serde::{Deserialize, Serialize};

use crate::bestiary::MonsterKind;
use crate::companion::{Chain, Chill, CompanionSpec, Curse};
use crate::math;
use crate::objective::{PLANNING_REACH, clear_of};
use crate::ports::RandomSource;
use crate::profile::RealmId;
use crate::tuning::{TuningError, check_numbers};
use crate::world::{FlowField, TILE_SIZE, TileSource, WorldMap};

/// Mixed into the run's seed for the hunt's own dice, so they never shift the
/// run's.
pub const HUNT_SALT: u64 = 0x4A97_0EA7_0D1E_0567;

/// Spots tried for a lair before the run goes without it.
const SPOT_TRIES: usize = 24;
/// Turns looked at to each side when none of those was open.
const SWEEP: i32 = 64;

/// What the dragon friend can eat, by the foe it comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Meal {
    Slime,
    Bat,
    Goblin,
    Wyrmling,
    // Buzkar
    FrostSlime,
    IceBat,
    SnowWolf,
    Yeti,
    // Kumsar
    Scarab,
    DuneScorpion,
    MummyArcher,
    SandWurm,
    // Sazkara
    BogToad,
    Leech,
    DrownedKnight,
    Wisp,
    // Kulzar
    MagmaSlime,
    Imp,
    ObsidianGolem,
    AshWraith,
}

impl Meal {
    pub const ALL: [Meal; 20] = [
        Meal::Slime,
        Meal::Bat,
        Meal::Goblin,
        Meal::Wyrmling,
        Meal::FrostSlime,
        Meal::IceBat,
        Meal::SnowWolf,
        Meal::Yeti,
        Meal::Scarab,
        Meal::DuneScorpion,
        Meal::MummyArcher,
        Meal::SandWurm,
        Meal::BogToad,
        Meal::Leech,
        Meal::DrownedKnight,
        Meal::Wisp,
        Meal::MagmaSlime,
        Meal::Imp,
        Meal::ObsidianGolem,
        Meal::AshWraith,
    ];

    /// Whose lair it lies in.
    pub fn kind(self) -> MonsterKind {
        match self {
            Meal::Slime => MonsterKind::Slime,
            Meal::Bat => MonsterKind::Bat,
            Meal::Goblin => MonsterKind::Goblin,
            Meal::Wyrmling => MonsterKind::Wyrmling,
            Meal::FrostSlime => MonsterKind::FrostSlime,
            Meal::IceBat => MonsterKind::IceBat,
            Meal::SnowWolf => MonsterKind::SnowWolf,
            Meal::Yeti => MonsterKind::Yeti,
            Meal::Scarab => MonsterKind::Scarab,
            Meal::DuneScorpion => MonsterKind::DuneScorpion,
            Meal::MummyArcher => MonsterKind::MummyArcher,
            Meal::SandWurm => MonsterKind::SandWurm,
            Meal::BogToad => MonsterKind::BogToad,
            Meal::Leech => MonsterKind::Leech,
            Meal::DrownedKnight => MonsterKind::DrownedKnight,
            Meal::Wisp => MonsterKind::Wisp,
            Meal::MagmaSlime => MonsterKind::MagmaSlime,
            Meal::Imp => MonsterKind::Imp,
            Meal::ObsidianGolem => MonsterKind::ObsidianGolem,
            Meal::AshWraith => MonsterKind::AshWraith,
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
    // Buzkar
    Hailstorm,
    ColdHunt,
    DeepWinter,
    WhiteWind,
    Icefall,
    Blizzard,
    // Kumsar
    Plague,
    ArrowStorm,
    Sandstorm,
    CursedTomb,
    DeepSting,
    BuriedSpear,
    // Sazkara
    BlackWater,
    SunkenAnchor,
    MarshLight,
    OpenWound,
    SoulThirst,
    DrownedHost,
    // Kulzar
    BurningLaughter,
    LavaFlow,
    FallingAsh,
    ForgeFury,
    DarkBargain,
    Gravestone,
}

impl Mix {
    pub const ALL: [Mix; 30] = [
        Mix::Cloudburst,
        Mix::StickyFingers,
        Mix::MoltenRain,
        Mix::NightMarket,
        Mix::DuskCurse,
        Mix::HoardFever,
        Mix::Hailstorm,
        Mix::ColdHunt,
        Mix::DeepWinter,
        Mix::WhiteWind,
        Mix::Icefall,
        Mix::Blizzard,
        Mix::Plague,
        Mix::ArrowStorm,
        Mix::Sandstorm,
        Mix::CursedTomb,
        Mix::DeepSting,
        Mix::BuriedSpear,
        Mix::BlackWater,
        Mix::SunkenAnchor,
        Mix::MarshLight,
        Mix::OpenWound,
        Mix::SoulThirst,
        Mix::DrownedHost,
        Mix::BurningLaughter,
        Mix::LavaFlow,
        Mix::FallingAsh,
        Mix::ForgeFury,
        Mix::DarkBargain,
        Mix::Gravestone,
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
            Mix::Hailstorm => [Meal::FrostSlime, Meal::IceBat],
            Mix::ColdHunt => [Meal::FrostSlime, Meal::SnowWolf],
            Mix::DeepWinter => [Meal::FrostSlime, Meal::Yeti],
            Mix::WhiteWind => [Meal::IceBat, Meal::SnowWolf],
            Mix::Icefall => [Meal::IceBat, Meal::Yeti],
            Mix::Blizzard => [Meal::SnowWolf, Meal::Yeti],
            Mix::Plague => [Meal::Scarab, Meal::DuneScorpion],
            Mix::ArrowStorm => [Meal::Scarab, Meal::MummyArcher],
            Mix::Sandstorm => [Meal::Scarab, Meal::SandWurm],
            Mix::CursedTomb => [Meal::DuneScorpion, Meal::MummyArcher],
            Mix::DeepSting => [Meal::DuneScorpion, Meal::SandWurm],
            Mix::BuriedSpear => [Meal::MummyArcher, Meal::SandWurm],
            Mix::BlackWater => [Meal::BogToad, Meal::Leech],
            Mix::SunkenAnchor => [Meal::BogToad, Meal::DrownedKnight],
            Mix::MarshLight => [Meal::BogToad, Meal::Wisp],
            Mix::OpenWound => [Meal::Leech, Meal::DrownedKnight],
            Mix::SoulThirst => [Meal::Leech, Meal::Wisp],
            Mix::DrownedHost => [Meal::DrownedKnight, Meal::Wisp],
            Mix::BurningLaughter => [Meal::MagmaSlime, Meal::Imp],
            Mix::LavaFlow => [Meal::MagmaSlime, Meal::ObsidianGolem],
            Mix::FallingAsh => [Meal::MagmaSlime, Meal::AshWraith],
            Mix::ForgeFury => [Meal::Imp, Meal::ObsidianGolem],
            Mix::DarkBargain => [Meal::Imp, Meal::AshWraith],
            Mix::Gravestone => [Meal::ObsidianGolem, Meal::AshWraith],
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
    pub apart: f32,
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
                ("apart", self.apart, false),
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
        if self.distance.1 > PLANNING_REACH {
            return fail(format!(
                "distance must be at most {PLANNING_REACH} tiles (the ground loaded to plan on)"
            ));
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
    /// ground is left out. They keep `apart` from the tiles `taken` (the
    /// objectives' places) where they can.
    pub fn plan(
        &self,
        realm: RealmId,
        ground: &dyn TileSource,
        taken: &[(i32, i32)],
        rng: &mut dyn RandomSource,
    ) -> Hunt {
        let Some(meals) = self.realms.get(&realm).filter(|meals| !meals.is_empty()) else {
            return Hunt::default();
        };
        let mut order = meals.clone();
        for last in (1..order.len()).rev() {
            order.swap(last, rng.index(last + 1));
        }
        let start = WorldMap::tile_coords(ground.spawn_point().0, ground.spawn_point().1);
        let slice = TAU / order.len() as f32;
        let turn = rng.range(0.0, slice);
        let scout = Scout::new(self, ground, start);
        let mut lairs: Vec<Lair> = Vec::with_capacity(order.len());
        for (part, &meal) in order.iter().enumerate() {
            // The middle half of its part, so two never lie side by side.
            let from = turn + slice * (part as f32 + 0.25);
            let others: Vec<_> = lairs.iter().map(|lair| lair.at).collect();
            let at = scout.place((from, slice * 0.5), false, &others, taken, rng);
            lairs.extend(at.map(|at| Lair { meal, at, state: LairState::Quiet }));
        }
        Hunt { lairs, ..Hunt::default() }
    }

    /// Moves the lairs `moving` (by index) to new places round the hero's
    /// tile (#597): as far off as at the start, each in its own part of the
    /// compass and clear of the others and of the tiles `taken`. One that
    /// finds no walkable ground stays where it is. Returns whether any moved.
    pub fn relocate(
        &self,
        hunt: &mut Hunt,
        moving: &[usize],
        ground: &dyn TileSource,
        hero: (i32, i32),
        taken: &[(i32, i32)],
        rng: &mut dyn RandomSource,
    ) -> bool {
        if moving.is_empty() {
            return false;
        }
        let scout = Scout::new(self, ground, hero);
        let slice = TAU / moving.len() as f32;
        let turn = rng.range(0.0, TAU);
        let mut moved = false;
        for (part, &index) in moving.iter().enumerate() {
            // Those still to move are in nobody's way.
            let others: Vec<_> = (0..hunt.lairs.len())
                .filter(|other| *other != index && !moving[part..].contains(other))
                .map(|other| hunt.lairs[other].at)
                .collect();
            let from = turn + slice * (part as f32 + 0.25);
            if let Some(at) = scout.place((from, slice * 0.5), true, &others, taken, rng) {
                hunt.lairs[index].at = at;
                moved = true;
            }
        }
        hunt.moves += u32::from(moved);
        moved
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

/// Looks for places for lairs round a tile.
struct Scout<'a> {
    rules: &'a HuntRules,
    ground: &'a dyn TileSource,
    middle: (i32, i32),
    /// Where the hero can walk to from there.
    ways: FlowField,
}

impl<'a> Scout<'a> {
    fn new(rules: &'a HuntRules, ground: &'a dyn TileSource, middle: (i32, i32)) -> Self {
        let ways = FlowField::around(ground, middle, rules.distance.1 as i32 + 16);
        Self { rules, ground, middle, ways }
    }

    /// Only where the hero can walk to, with open ground around.
    fn open(&self, (x, y): (i32, i32)) -> bool {
        self.ways.steps(x, y).is_some()
            && (-1..=1).all(|dx| (-1..=1).all(|dy| self.ground.tile(x + dx, y + dy).is_walkable()))
    }

    fn spot(&self, angle: f32, distance: f32) -> (i32, i32) {
        (
            self.middle.0 + (math::cos(angle) * distance).round() as i32,
            self.middle.1 + (math::sin(angle) * distance).round() as i32,
        )
    }

    /// A place in the part of the compass that begins at `from` and is
    /// `width` wide, clear of `taken` where that can be had. With `strict`
    /// the first tries mind the `others` too; else the parts keep them apart.
    fn place(
        &self,
        (from, width): (f32, f32),
        strict: bool,
        others: &[(i32, i32)],
        taken: &[(i32, i32)],
        rng: &mut dyn RandomSource,
    ) -> Option<(i32, i32)> {
        let (least, most) = self.rules.distance;
        // Two never share a ring.
        let apart = 3.0 * self.rules.radius / TILE_SIZE;
        let clear = |(x, y): (i32, i32)| {
            others.iter().all(|other| math::hypot((other.0 - x) as f32, (other.1 - y) as f32) > apart)
        };
        let tried = (0..SPOT_TRIES).find_map(|_| {
            let angle = rng.range(from, from + width);
            let at = self.spot(angle, rng.range(least, most));
            (self.open(at) && clear_of(taken, at, self.rules.apart) && (!strict || clear(at))).then_some(at)
        });
        // Where a lake or a wood leaves no room there, the nearest place
        // that has some, turning away to both sides.
        let nearest = |taken: &[(i32, i32)]| {
            let steps = (most - least) as i32;
            let places = (0..=SWEEP).flat_map(|turned| (0..=steps).map(move |out| (turned, out)));
            places
                .flat_map(|(turned, out)| [(turned, out), (-turned, out)])
                .map(|(turned, out)| {
                    let angle = from + width * 0.5 + PI * turned as f32 / SWEEP as f32;
                    self.spot(angle, least + out as f32)
                })
                .find(|&at| self.open(at) && clear(at) && clear_of(taken, at, self.rules.apart))
        };
        tried.or_else(|| nearest(taken)).or_else(|| nearest(&[]))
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
    /// One eaten from fills again: time for a new place
    /// ([`HuntRules::relocate`]).
    Refilled(usize),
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
    /// How many of the run's fallen bosses the lairs have moved for.
    pub bosses: u32,
    /// How often lairs moved.
    pub moves: u32,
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
                LairState::Bare { left } if left <= dt => {
                    events.push(HuntEvent::Refilled(index));
                    LairState::Quiet
                }
                LairState::Bare { left } => LairState::Bare { left: left - dt },
                same => same,
            };
        }
        events
    }

    /// The lairs to move once a boss has fallen (`slain` have in all): the
    /// quiet ones. None while a boss is still `out`, or twice for one boss.
    pub fn stirred(&mut self, slain: u32, out: bool) -> Vec<usize> {
        if out || slain <= self.bosses {
            return Vec::new();
        }
        self.bosses = slain;
        (0..self.lairs.len()).filter(|&index| self.lairs[index].state == LairState::Quiet).collect()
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
    use std::collections::BTreeSet;

    use super::*;
    use crate::chunk::ChunkedWorld;
    use crate::companion::Companions;
    use crate::objective::PLANNING_CHUNKS;
    use crate::ports::testing::TestRng;
    use crate::profile::DragonId;
    use crate::realm::Realms;
    use crate::world::Tile;

    fn meadow() -> WorldMap {
        WorldMap::from_tiles(200, 200, vec![Tile::Grass; 200 * 200])
    }

    fn hunt() -> (Hunt, HuntRules) {
        let rules = HuntRules::shipped();
        (rules.plan(RealmId::Emberwood, &meadow(), &[], &mut TestRng(77)), rules)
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
            let realm = RealmId::ALL[seed as usize % RealmId::ALL.len()];
            let hunt = rules.plan(realm, &meadow(), &[], &mut rng);
            let mut meals: Vec<Meal> = hunt.lairs.iter().map(|lair| lair.meal).collect();
            meals.sort();
            assert_eq!(meals, rules.realms[&realm], "seed {seed}");
            for (index, a) in hunt.lairs.iter().enumerate() {
                for b in &hunt.lairs[index + 1..] {
                    let apart = f64::from((a.at.0 - b.at.0).pow(2) + (a.at.1 - b.at.1).pow(2)).sqrt();
                    assert!(apart * 16.0 > f64::from(rules.radius) * 2.0, "seed {seed}: {a:?} {b:?}");
                }
            }
        }
    }

    /// Every lair of a realm is of a foe it sends (#580), and any two of a
    /// realm's meals make one mix.
    #[test]
    fn every_lair_is_of_a_foe_its_realm_sends() {
        let (rules, realms) = (HuntRules::shipped(), Realms::default());
        for &realm in RealmId::ALL {
            let meals = &rules.realms[&realm];
            let homes: BTreeSet<MonsterKind> = meals.iter().map(|meal| meal.kind()).collect();
            let sent: BTreeSet<MonsterKind> = realms
                .spec(realm)
                .stages
                .iter()
                .flat_map(|stage| &stage.monsters)
                .map(|&(kind, _)| kind)
                .collect();
            assert!(homes.is_subset(&sent) && homes.len() == 4, "{realm:?}");
            for (index, &a) in meals.iter().enumerate() {
                for &b in &meals[index + 1..] {
                    assert_eq!(Mix::of(&[a, b]).count(), 1, "{a:?} and {b:?}");
                }
            }
        }
        let places: usize = rules.realms.values().map(Vec::len).sum();
        assert_eq!(places, Meal::ALL.len(), "and each lair is in one realm");
    }

    /// On the ground each realm really has, water, ice and lava included.
    #[test]
    fn every_lair_can_be_walked_to_in_every_realm() {
        let (rules, realms) = (HuntRules::shipped(), Realms::default());
        let side = 2 * PLANNING_CHUNKS as usize + 1;
        for &realm in RealmId::ALL {
            for seed in 1..=60u64 {
                let seed = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                let mut ground = ChunkedWorld::with_terrain(seed, side * side, realms.spec(realm).terrain);
                let start = ground.spawn_point();
                let (sx, sy) = WorldMap::tile_coords(start.0, start.1);
                ground.load_around(sx, sy, PLANNING_CHUNKS);
                let hunt = rules.plan(realm, &ground, &[], &mut TestRng(seed | 1));
                assert_eq!(hunt.lairs.len(), rules.realms[&realm].len(), "{realm:?} {seed}");
                let ways = FlowField::around(&ground, (sx, sy), rules.distance.1 as i32 + 16);
                for lair in &hunt.lairs {
                    assert!(ways.steps(lair.at.0, lair.at.1).is_some(), "{realm:?} {seed}: {lair:?}");
                }
            }
        }
    }

    #[test]
    fn lairs_lie_far_off_and_keep_clear_of_the_objectives() {
        let rules = HuntRules::shipped();
        for seed in 1..200u64 {
            let mut rng = TestRng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            // Somewhere about where a lair may lie, one in each direction.
            let taken = [(155, 100), (100, 160), (42, 100), (100, 45)];
            for lair in rules.plan(RealmId::Emberwood, &meadow(), &taken, &mut rng).lairs {
                assert!(clear_of(&taken, lair.at, rules.apart), "seed {seed}: {lair:?}");
                assert!(!clear_of(&[lair.at], (100, 100), 75.0 + 1.5), "seed {seed}: {lair:?}");
                assert!(clear_of(&[lair.at], (100, 100), 45.0 - 1.5), "seed {seed}: {lair:?}");
            }
        }
    }

    /// Within a run the lairs move: as far from the hero as at the start,
    /// clear of each other and the objectives, and never one in use (#597).
    #[test]
    fn a_fallen_boss_moves_the_quiet_lairs_around_the_hero() {
        let rules = HuntRules::shipped();
        for seed in 1..200u64 {
            let mut rng = TestRng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            let mut hunt = rules.plan(RealmId::Emberwood, &meadow(), &[], &mut rng);
            hunt.lairs[2].state = LairState::Ready { beside: 0.0 };
            let before = hunt.clone();
            assert!(hunt.stirred(0, false).is_empty(), "no boss has fallen");
            assert!(hunt.stirred(1, true).is_empty(), "another is still out");
            let moving = hunt.stirred(1, false);
            assert_eq!(moving, [0, 1, 3]);
            assert!(hunt.stirred(1, false).is_empty(), "once a boss");
            let (hero, taken) = ((104, 97), [(155, 100)]);
            assert!(rules.relocate(&mut hunt, &moving, &meadow(), hero, &taken, &mut rng));
            assert_eq!(hunt.moves, 1);
            assert_eq!(hunt.lairs[2], before.lairs[2]);
            for &index in &moving {
                let at = hunt.lairs[index].at;
                assert_ne!(at, before.lairs[index].at, "seed {seed}");
                assert!(!clear_of(&[at], hero, 76.5) && clear_of(&[at], hero, 43.5), "seed {seed}: {at:?}");
                assert!(clear_of(&taken, at, rules.apart), "seed {seed}: {at:?}");
                let others: Vec<_> = (0..4).filter(|&o| o != index).map(|o| hunt.lairs[o].at).collect();
                assert!(clear_of(&others, at, 3.0 * rules.radius / TILE_SIZE), "seed {seed}: {at:?}");
            }
        }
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
        let refilled = hunt.step(rules.refill, (0.0, 0.0), false, |_| 0, &rules);
        assert_eq!(refilled, [0, 1, 2].map(HuntEvent::Refilled));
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
                let changed = power.in_breath(breath) != (*breath, 0)
                    || power.haste > 1.0
                    || power.damage > 1.0
                    || power.pierce > 0;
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
