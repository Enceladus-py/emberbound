//! The hunt (#567): foes have lairs on the map, and the dragon friend becomes
//! what it eats there. Between two bosses a pair of lairs stands open (#610),
//! each with a [`Challenge`] of its own; the one the hero wins leaves a
//! morsel, and the dragon fed with it takes on that foe's power for the run.
//! Eating at one shuts the other, and the next pair opens once a boss has
//! fallen. The dragon holds a few powers at once, and two held together mix.
//!
//! [`HuntRules::plan`] lays out a run's first pair and [`HuntRules::open_pair`]
//! every later one, [`Hunt::step`] moves them on each gameplay step, and
//! [`HuntRules::power`] is what the meals come to.
//! The numbers are data: `assets/data/hunt.ron`.

use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};

use serde::{Deserialize, Serialize};

use crate::bestiary::{Behavior, MonsterKind, MonsterSpec};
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
/// How many lairs stand open at a time: a choice of one or the other.
const PAIR: usize = 2;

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

/// What a lair asks of the hero (#610).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Challenge {
    /// Stand in its ring for a while, as guards come in waves.
    Hold,
    /// Beat its one giant guard.
    Giant,
    /// Catch the meal, which runs away.
    Runaway,
}

impl Challenge {
    pub const ALL: [Challenge; 3] = [Challenge::Hold, Challenge::Giant, Challenge::Runaway];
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

impl MealSpec {
    /// How many guards there are of it, taken over many lairs.
    fn crowd(&self) -> f32 {
        (self.guards.0 + self.guards.1) as f32 * 0.5
    }
}

/// Holding a lair's ground (`hunt.ron` explains each).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HoldRules {
    pub seconds: f32,
    pub every: f32,
    pub share: f32,
    pub from: (f32, f32),
    pub slips: f32,
    pub leaves: f32,
}

/// A lair's one giant guard.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GiantRules {
    pub health: f32,
    pub damage: f32,
    pub size: f32,
    pub speed: f32,
}

impl GiantRules {
    /// The giant's stats, from `base` (its kind's at the run's difficulty):
    /// it stands for all the guards the lair would have had.
    pub fn spec(&self, base: &MonsterSpec, meal: &MealSpec) -> MonsterSpec {
        let mut spec = *base;
        spec.max_health *= self.health * meal.crowd();
        spec.contact_damage *= self.damage;
        spec.speed *= self.speed;
        spec.radius *= self.size;
        spec.xp_reward = (spec.xp_reward as f32 * meal.crowd()).round() as u32;
        spec
    }
}

/// A meal that runs away.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunawayRules {
    pub health: f32,
    pub sees: f32,
    pub sprint: (f32, f32),
    pub tired: (f32, f32),
    pub reach: f32,
}

impl RunawayRules {
    /// The runaway's stats, from `base`: on foot, harmless and with none of
    /// its kind's tricks, as all it does is run.
    pub fn spec(&self, base: &MonsterSpec, meal: &MealSpec) -> MonsterSpec {
        MonsterSpec {
            kind: base.kind,
            max_health: base.max_health * self.health * meal.crowd(),
            speed: self.sprint.0,
            contact_damage: 0.0,
            armor: base.armor,
            xp_reward: (base.xp_reward as f32 * meal.crowd()).round() as u32,
            radius: base.radius,
            flies: false,
            behavior: Behavior::Chase,
            ice_trail: None,
            venom: None,
            swarm: None,
            latches: false,
            shield: None,
            splits: None,
            evades: None,
            bursts: None,
            drums: None,
        }
    }

    /// How fast it runs `ran` seconds into its flight: a sprint, then a
    /// tired stretch, over and over.
    pub fn speed(&self, ran: f32) -> f32 {
        let turn = self.sprint.1 + self.tired.1;
        if ran.rem_euclid(turn) < self.sprint.1 { self.sprint.0 } else { self.tired.0 }
    }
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
    pub hold: HoldRules,
    pub giant: GiantRules,
    pub runaway: RunawayRules,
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
                ("hold seconds", self.hold.seconds, true),
                ("hold every", self.hold.every, true),
                ("hold share", self.hold.share, true),
                ("hold from", self.hold.from.0, false),
                ("hold slips", self.hold.slips, false),
                ("hold leaves", self.hold.leaves, true),
                ("giant health", self.giant.health, true),
                ("giant damage", self.giant.damage, true),
                ("giant size", self.giant.size, true),
                ("giant speed", self.giant.speed, true),
                ("runaway health", self.runaway.health, true),
                ("runaway sees", self.runaway.sees, true),
                ("runaway sprint", self.runaway.sprint.0, true),
                ("runaway sprint seconds", self.runaway.sprint.1, true),
                ("runaway tired", self.runaway.tired.0, false),
                ("runaway tired seconds", self.runaway.tired.1, true),
                ("runaway reach", self.runaway.reach, true),
            ],
        )?;
        if self.hold.leaves < self.radius {
            return fail("hold leaves must be at least the radius".into());
        }
        if self.realms.values().any(|meals| !meals.is_empty() && meals.len() < self.room + PAIR) {
            return fail(format!("a realm needs {PAIR} meals more than the dragon has room for"));
        }
        if self.distance.1 < self.distance.0
            || self.spread.1 < self.spread.0
            || self.hold.from.1 < self.hold.from.0
        {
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

    /// Lays out the first pair of lairs of a run in `realm`, round where it
    /// starts (see [`HuntRules::open_pair`]).
    pub fn plan(
        &self,
        realm: RealmId,
        ground: &dyn TileSource,
        taken: &[(i32, i32)],
        rng: &mut dyn RandomSource,
    ) -> Hunt {
        let start = WorldMap::tile_coords(ground.spawn_point().0, ground.spawn_point().1);
        Hunt { lairs: self.open_pair(realm, ground, start, &[], taken, rng), ..Hunt::default() }
    }

    /// A pair of lairs in `realm` round the tile `middle`: of meals not in
    /// `held`, on opposite sides of the compass, and no two with the same
    /// challenge, so a hunt is a way to choose. One that finds no walkable
    /// ground is left out. They keep `apart` from the tiles `taken` (the
    /// objectives' places) where they can.
    pub fn open_pair(
        &self,
        realm: RealmId,
        ground: &dyn TileSource,
        middle: (i32, i32),
        held: &[Meal],
        taken: &[(i32, i32)],
        rng: &mut dyn RandomSource,
    ) -> Vec<Lair> {
        let mut meals = self.realms.get(&realm).cloned().unwrap_or_default();
        meals.retain(|meal| !held.contains(meal));
        if meals.is_empty() {
            return Vec::new();
        }
        let mut challenges = Challenge::ALL.to_vec();
        let scout = Scout::new(self, ground, middle);
        let slice = TAU / PAIR as f32;
        let turn = rng.range(0.0, slice);
        let mut lairs: Vec<Lair> = Vec::with_capacity(PAIR);
        for part in 0..PAIR.min(meals.len()) {
            let meal = meals.swap_remove(rng.index(meals.len()));
            let challenge = challenges.swap_remove(rng.index(challenges.len()));
            // The middle half of its part, so two never lie side by side.
            let from = turn + slice * (part as f32 + 0.25);
            let others: Vec<_> = lairs.iter().map(|lair| lair.at).collect();
            let at = scout.place((from, slice * 0.5), &others, taken, rng);
            lairs.extend(at.map(|at| Lair { meal, challenge, den: at, at, state: LairState::Quiet }));
        }
        lairs
    }

    /// How many guard a lair of `meal`.
    pub fn guards(&self, meal: Meal, rng: &mut dyn RandomSource) -> u32 {
        let (least, most) = self.meals[&meal].guards;
        least + rng.index((most - least + 1) as usize) as u32
    }

    /// How many come in a wave at a lair of `meal` that is to be held.
    pub fn wave(&self, meal: Meal, rng: &mut dyn RandomSource) -> u32 {
        ((self.guards(meal, rng) as f32 * self.hold.share).round() as u32).max(1)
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
    /// `width` wide, clear of the `others`, and of `taken` where that can be
    /// had.
    fn place(
        &self,
        (from, width): (f32, f32),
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
            (self.open(at) && clear_of(taken, at, self.rules.apart) && clear(at)).then_some(at)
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
    /// Nobody has come yet.
    Quiet,
    /// The hero holds its ground: for `held` seconds so far, and `waves` of
    /// guards have come.
    Held { held: f32, waves: u32 },
    /// Its giant is up, or its meal runs.
    Roused,
    /// It is won and the morsel lies there; the hero has stood by it for
    /// `beside` seconds.
    Ready { beside: f32 },
    /// Eaten from, or shut as the hero ate at the other.
    Shut,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Lair {
    pub meal: Meal,
    pub challenge: Challenge,
    /// The tile of its den.
    pub den: (i32, i32),
    /// The tile to go to: the den's, or where its meal has run.
    pub at: (i32, i32),
    pub state: LairState,
}

impl Lair {
    /// Whether the hero is about its challenge, or has won it and not eaten.
    pub fn in_use(&self) -> bool {
        !matches!(self.state, LairState::Quiet | LairState::Shut)
    }
}

/// A lair's guards, as they stand in the world.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Guards {
    /// How many still stand.
    pub standing: usize,
    /// Where one of them is (the runaway).
    pub at: Option<(f32, f32)>,
}

/// Something that came of a step; lairs are named by their index.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HuntEvent {
    /// The hero stepped in: the first wave, the giant or the runaway is up.
    Roused(usize),
    /// The next wave comes at a lair the hero holds.
    Wave(usize),
    /// Its challenge is won.
    Cleared(usize),
    /// The dragon ate; `lost` made room for it.
    Fed { meal: Meal, lost: Option<Meal>, mix: Option<Mix> },
    /// The dragon ate at the other one.
    Shut(usize),
}

/// A run's hunt: its lairs, and what the dragon has eaten.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Hunt {
    pub lairs: Vec<Lair>,
    /// The meals whose power the dragon holds, the oldest first.
    pub held: Vec<Meal>,
    /// How often it was fed.
    pub fed: u32,
    /// How many of the run's fallen bosses the pairs have changed for.
    pub bosses: u32,
    /// How many pairs have opened since the first.
    pub opened: u32,
}

impl Hunt {
    /// Moves the lairs on by `dt` seconds. While `asleep` (early in the run,
    /// or a boss is out) none is roused. `guards` tells of each lair's guards.
    pub fn step(
        &mut self,
        dt: f32,
        hero: (f32, f32),
        asleep: bool,
        guards: impl Fn(usize) -> Guards,
        rules: &HuntRules,
    ) -> Vec<HuntEvent> {
        let mut events = Vec::new();
        let away = |(x, y): (f32, f32)| ((x - hero.0).powi(2) + (y - hero.1).powi(2)).sqrt();
        let mut eaten = None;
        for (index, lair) in self.lairs.iter_mut().enumerate() {
            let far = away(WorldMap::tile_center(lair.at.0, lair.at.1));
            let won = |events: &mut Vec<HuntEvent>| {
                events.push(HuntEvent::Cleared(index));
                LairState::Ready { beside: 0.0 }
            };
            lair.state = match lair.state {
                LairState::Quiet if far <= rules.radius && !asleep => {
                    events.push(HuntEvent::Roused(index));
                    match lair.challenge {
                        Challenge::Hold => LairState::Held { held: 0.0, waves: 1 },
                        Challenge::Giant | Challenge::Runaway => LairState::Roused,
                    }
                }
                // Given up; the ground is to be held from the start again.
                LairState::Held { .. } if far > rules.hold.leaves => LairState::Quiet,
                LairState::Held { held, waves } if far > rules.radius => {
                    LairState::Held { held: (held - rules.hold.slips * dt).max(0.0), waves }
                }
                LairState::Held { held, waves } => {
                    let held = held + dt;
                    if held >= rules.hold.seconds {
                        won(&mut events)
                    } else if held >= waves as f32 * rules.hold.every {
                        events.push(HuntEvent::Wave(index));
                        LairState::Held { held, waves: waves + 1 }
                    } else {
                        LairState::Held { held, waves }
                    }
                }
                LairState::Roused => {
                    let Guards { standing, at } = guards(index);
                    let runs = at.filter(|_| lair.challenge == Challenge::Runaway);
                    if let Some(at) = runs {
                        lair.at = WorldMap::tile_coords(at.0, at.1);
                    }
                    let caught = runs.is_some_and(|at| away(at) <= rules.runaway.reach);
                    if standing == 0 || caught { won(&mut events) } else { LairState::Roused }
                }
                LairState::Ready { beside } if far <= rules.reach => {
                    if beside + dt >= rules.stand {
                        eaten = Some(index);
                    }
                    LairState::Ready { beside: beside + dt }
                }
                LairState::Ready { .. } => LairState::Ready { beside: 0.0 },
                same => same,
            };
        }
        if let Some(eaten) = eaten {
            events.push(self.feed(self.lairs[eaten].meal, rules));
            for (index, lair) in self.lairs.iter_mut().enumerate() {
                if index != eaten && lair.state != LairState::Shut {
                    events.push(HuntEvent::Shut(index));
                }
                lair.state = LairState::Shut;
            }
        }
        events
    }

    /// Whether it is time for the next pair: a boss has fallen (`slain` have
    /// in all) and none is still `out`. A pair the hero is busy with stays
    /// until it is done with. True once for each boss.
    pub fn turns(&mut self, slain: u32, out: bool) -> bool {
        let due = !out && slain > self.bosses && !self.lairs.iter().any(Lair::in_use);
        if due {
            self.bosses = slain;
        }
        due
    }

    /// Puts the next pair in place of the last.
    pub fn renew(&mut self, pair: Vec<Lair>) {
        self.lairs = pair;
        self.opened += 1;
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

    /// The lairs worth going to: those not shut.
    pub fn open(&self) -> impl Iterator<Item = &Lair> {
        self.lairs.iter().filter(|lair| lair.state != LairState::Shut)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::bestiary::Bestiary;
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

    const NONE: fn(usize) -> Guards = |_| Guards { standing: 0, at: None };
    const THREE: fn(usize) -> Guards = |_| Guards { standing: 3, at: None };

    /// A pair whose first lair sets `challenge`.
    fn facing(challenge: Challenge) -> (Hunt, HuntRules) {
        let (mut hunt, rules) = hunt();
        hunt.lairs[0].challenge = challenge;
        (hunt, rules)
    }

    /// Stands by the morsel of `lair` until the dragon has eaten.
    fn eat(hunt: &mut Hunt, rules: &HuntRules, lair: usize) -> Vec<HuntEvent> {
        hunt.lairs[lair].state = LairState::Ready { beside: 0.0 };
        let at = middle(hunt, lair);
        (0..100).map(|_| hunt.step(0.1, at, false, NONE, rules)).find(|e| !e.is_empty()).expect("fed")
    }

    #[test]
    fn a_pair_is_two_lairs_well_apart_with_two_challenges() {
        let mut seen = BTreeSet::new();
        for seed in 1..200u64 {
            let rules = HuntRules::shipped();
            let mut rng = TestRng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            let realm = RealmId::ALL[seed as usize % RealmId::ALL.len()];
            let held = &rules.realms[&realm][..seed as usize % 3];
            let pair = rules.open_pair(realm, &meadow(), (100, 100), held, &[], &mut rng);
            let [a, b] = pair[..] else { panic!("seed {seed}: {pair:?}") };
            assert!(a.meal != b.meal && a.challenge != b.challenge, "seed {seed}: {pair:?}");
            assert!(pair.iter().all(|lair| !held.contains(&lair.meal)), "seed {seed}: it holds {held:?}");
            let apart = f64::from((a.at.0 - b.at.0).pow(2) + (a.at.1 - b.at.1).pow(2)).sqrt();
            assert!(apart * 16.0 > f64::from(rules.radius) * 3.0, "seed {seed}: {pair:?}");
            seen.extend(pair.iter().map(|lair| (lair.meal, lair.challenge)));
        }
        assert!(seen.len() > 50, "of sixty, most come up: {}", seen.len());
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
                assert_eq!(hunt.lairs.len(), PAIR, "{realm:?} {seed}");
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

    #[test]
    fn a_fallen_boss_opens_the_next_pair_unless_the_hero_is_busy_with_this_one() {
        let (mut hunt, rules) = hunt();
        assert!(!hunt.turns(0, false), "no boss has fallen");
        assert!(!hunt.turns(1, true), "another is still out");
        hunt.lairs[1].state = LairState::Ready { beside: 0.0 };
        assert!(!hunt.turns(1, false), "a morsel waits");
        eat(&mut hunt, &rules, 1);
        assert_eq!(hunt.open().count(), 0, "one meal between two bosses");
        assert!(hunt.turns(1, false));
        assert!(!hunt.turns(1, false), "once a boss");
        let pair =
            rules.open_pair(RealmId::Emberwood, &meadow(), (104, 97), &hunt.held, &[], &mut TestRng(5));
        hunt.renew(pair);
        assert_eq!((hunt.open().count(), hunt.opened), (2, 1));
        for lair in &hunt.lairs {
            assert!(!clear_of(&[lair.at], (104, 97), 76.5) && clear_of(&[lair.at], (104, 97), 43.5));
        }
    }

    #[test]
    fn eating_at_one_lair_shuts_the_other_and_a_third_meal_puts_out_the_oldest() {
        let (mut hunt, rules) = hunt();
        let meals = rules.realms[&RealmId::Emberwood].clone();
        for (fed, &meal) in meals[..3].iter().enumerate() {
            hunt.lairs[0] = Lair { meal, state: LairState::Quiet, ..hunt.lairs[0] };
            hunt.lairs[1].state = LairState::Quiet;
            let lost = (fed == 2).then_some(meals[0]);
            let events = eat(&mut hunt, &rules, 0);
            assert!(
                matches!(events[..], [HuntEvent::Fed { meal: ate, lost: out, mix }, HuntEvent::Shut(1)]
                    if ate == meal && out == lost && mix.is_some() == (fed > 0)),
                "{events:?}"
            );
            assert_eq!(hunt.open().count(), 0);
            let at = middle(&hunt, 1);
            assert!(hunt.step(0.1, at, false, NONE, &rules).is_empty(), "it stays shut");
        }
        assert_eq!(hunt.held, meals[1..3]);
    }

    #[test]
    fn a_giant_is_to_be_beaten() {
        let (mut hunt, rules) = facing(Challenge::Giant);
        let at = middle(&hunt, 0);
        assert_eq!(hunt.step(0.1, at, false, NONE, &rules), [HuntEvent::Roused(0)]);
        assert!(hunt.step(0.1, at, false, THREE, &rules).is_empty());
        assert_eq!(hunt.step(0.1, at, false, NONE, &rules), [HuntEvent::Cleared(0)]);
        let base = Bestiary::shipped().monster(hunt.lairs[0].meal.kind(), 1.0);
        let giant = rules.giant.spec(&base, &rules.meals[&hunt.lairs[0].meal]);
        assert!(giant.max_health > base.max_health * 3.0 && giant.radius > base.radius);
    }

    #[test]
    fn ground_is_held_against_waves_and_slips_away_outside_the_ring() {
        let (mut hunt, rules) = facing(Challenge::Hold);
        let at = middle(&hunt, 0);
        let outside = (at.0 + rules.radius + 1.0, at.1);
        assert_eq!(hunt.step(0.5, at, false, NONE, &rules), [HuntEvent::Roused(0)]);
        let mut events = Vec::new();
        for _ in 0..20 {
            events.extend(hunt.step(0.5, at, false, THREE, &rules));
        }
        let LairState::Held { held, waves } = hunt.lairs[0].state else { panic!("{hunt:?}") };
        assert!((held - 10.0).abs() < 1e-3 && waves == 2 && events == [HuntEvent::Wave(0)]);
        hunt.step(0.5, outside, false, THREE, &rules);
        assert_eq!(hunt.lairs[0].state, LairState::Held { held: held - 0.5 * rules.hold.slips, waves });
        while matches!(hunt.lairs[0].state, LairState::Held { .. }) {
            events.extend(hunt.step(0.5, at, false, THREE, &rules));
        }
        let waves = events.iter().filter(|event| **event == HuntEvent::Wave(0)).count();
        assert_eq!(waves, 3, "and the first: four in all");
        assert_eq!(events.last(), Some(&HuntEvent::Cleared(0)), "won with guards still standing");

        let (mut hunt, rules) = facing(Challenge::Hold);
        hunt.step(0.5, at, false, NONE, &rules);
        hunt.step(0.5, (at.0 + rules.hold.leaves + 1.0, at.1), false, THREE, &rules);
        assert_eq!(hunt.lairs[0].state, LairState::Quiet, "given up");
    }

    #[test]
    fn a_runaway_leads_the_way_until_it_is_caught_or_slain() {
        let (mut hunt, rules) = facing(Challenge::Runaway);
        let (den, start) = (hunt.lairs[0].den, middle(&hunt, 0));
        hunt.step(0.1, start, false, NONE, &rules);
        let ran = (start.0 + 160.0, start.1);
        let runs = move |_| Guards { standing: 1, at: Some(ran) };
        assert!(hunt.step(0.1, start, false, runs, &rules).is_empty());
        assert_eq!((hunt.lairs[0].den, hunt.lairs[0].at), (den, (den.0 + 10, den.1)));
        let slain = hunt.clone().step(0.1, start, false, NONE, &rules);
        assert_eq!(slain, [HuntEvent::Cleared(0)]);
        let near = (ran.0 + rules.runaway.reach - 1.0, ran.1);
        assert_eq!(hunt.step(0.1, near, false, runs, &rules), [HuntEvent::Cleared(0)], "caught");
        assert_eq!(hunt.lairs[0].at, (den.0 + 10, den.1), "the morsel lies where it was");
    }

    /// Any hero gains on it over a sprint and a rest.
    #[test]
    fn a_runaway_can_be_caught() {
        let rules = HuntRules::shipped().runaway;
        let (sprint, tired) = (rules.sprint, rules.tired);
        let covered = sprint.0 * sprint.1 + tired.0 * tired.1;
        assert!(sprint.0 > 86.0 && covered / (sprint.1 + tired.1) < 74.0, "{covered}");
        assert_eq!((rules.speed(0.0), rules.speed(sprint.1 + 0.1)), (sprint.0, tired.0));
        assert_eq!(rules.speed(sprint.1 + tired.1 + 0.1), sprint.0);
    }

    #[test]
    fn no_lair_wakes_while_a_boss_is_out_and_walking_past_a_morsel_eats_nothing() {
        let (mut hunt, rules) = hunt();
        let at = middle(&hunt, 0);
        assert!(hunt.step(0.1, at, true, NONE, &rules).is_empty());
        hunt.lairs[0].state = LairState::Ready { beside: 0.0 };
        for _ in 0..20 {
            assert!(hunt.step(rules.stand * 0.7, at, false, NONE, &rules).is_empty());
            assert!(hunt.step(0.1, (at.0 + rules.reach + 1.0, at.1), false, NONE, &rules).is_empty());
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
        assert_eq!(fed.chain.unwrap().leaps, volta.chain.unwrap().leaps + 3, "lightning leaps farther still");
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
        assert!(refused("leaves: 200.0", "leaves: 20.0"));
    }
}
