//! Gear context (#138): rings, amulets, boots and bracers the hero wears into
//! every run. Gear is kept in the profile and shared by every hero; each
//! slot holds one item, and an equipped item changes the hero's starting
//! stats with effects in the same form as a boon's ([`Effect`] over
//! [`Stat`](crate::boons::Stat)).
//!
//! Gear is a smaller boost than boons and the Forge: it is a choice of build,
//! and some of the rarer items carry a small drawback. The numbers are data:
//! [`GearTable`] is read from `assets/data/gear.ron`, which every build
//! embeds. An item's identity (its slot, name and description, which the
//! lexicon holds) stays in code.
//!
//! Items are found in the run itself (#422, #609: [`FieldDrops`]) and, by a
//! fallen hero, when it ends (#139): [`GearTable::roll_drops`] weighs what the
//! run did ([`RunResult`]) under the table's [`DropRules`], and
//! [`crate::profile::Profile::receive_drops`] keeps what was found (an item
//! already owned is worth gold instead).

use serde::{Deserialize, Serialize};

use crate::boons::Effect;
use crate::ports::RandomSource;
use crate::profile::slug_id;
use crate::progression::HeroStats;
use crate::tuning::TuningError;

slug_id! {
    /// Where an item is worn. The slug is its save key (`equipped.<slot>=`).
    Slot {
        #[default]
        Ring => "ring",
        Amulet => "amulet",
        Boots => "boots",
        Bracers => "bracers",
    }
}

slug_id! {
    /// An item of gear. The slug is its save key (`gear=` and `equipped.<slot>=`).
    GearId {
        #[default]
        CopperRing => "copper_ring",
        EmberRing => "ember_ring",
        AlazarSignet => "alazar_signet",
        BoneCharm => "bone_charm",
        HearthAmulet => "hearth_amulet",
        WyrmheartAmulet => "wyrmheart_amulet",
        LeatherBoots => "leather_boots",
        SwiftBoots => "swift_boots",
        WindstriderBoots => "windstrider_boots",
        IronBracers => "iron_bracers",
        ThornguardBracers => "thornguard_bracers",
        FuryBracers => "fury_bracers",
        // The wider armoury (#422).
        IronBand => "iron_band",
        BoneRing => "bone_ring",
        SilverRing => "silver_ring",
        StormRing => "storm_ring",
        FangRing => "fang_ring",
        BlazeRing => "blaze_ring",
        WyrmEyeRing => "wyrm_eye_ring",
        FeatherCharm => "feather_charm",
        ClayAmulet => "clay_amulet",
        SpiritTotem => "spirit_totem",
        MoonPendant => "moon_pendant",
        SunPendant => "sun_pendant",
        DragonTooth => "dragon_tooth",
        PhoenixAmulet => "phoenix_amulet",
        TravelerBoots => "traveler_boots",
        SoftSoles => "soft_soles",
        MarshWaders => "marsh_waders",
        DuneRunners => "dune_runners",
        ShadowTreads => "shadow_treads",
        IronGreaves => "iron_greaves",
        StormStriders => "storm_striders",
        LeatherBracers => "leather_bracers",
        CordWraps => "cord_wraps",
        ScaleBracers => "scale_bracers",
        HunterBracers => "hunter_bracers",
        BloodBracers => "blood_bracers",
        WardenBracers => "warden_bracers",
        AshenGauntlets => "ashen_gauntlets",
    }
}

impl GearId {
    /// The slot the item is worn in.
    pub fn slot(self) -> Slot {
        match self {
            GearId::CopperRing | GearId::EmberRing | GearId::AlazarSignet => Slot::Ring,
            GearId::BoneCharm | GearId::HearthAmulet | GearId::WyrmheartAmulet => Slot::Amulet,
            GearId::LeatherBoots | GearId::SwiftBoots | GearId::WindstriderBoots => Slot::Boots,
            GearId::IronBracers | GearId::ThornguardBracers | GearId::FuryBracers => Slot::Bracers,
            GearId::IronBand
            | GearId::BoneRing
            | GearId::SilverRing
            | GearId::StormRing
            | GearId::FangRing
            | GearId::BlazeRing
            | GearId::WyrmEyeRing => Slot::Ring,
            GearId::FeatherCharm
            | GearId::ClayAmulet
            | GearId::SpiritTotem
            | GearId::MoonPendant
            | GearId::SunPendant
            | GearId::DragonTooth
            | GearId::PhoenixAmulet => Slot::Amulet,
            GearId::TravelerBoots
            | GearId::SoftSoles
            | GearId::MarshWaders
            | GearId::DuneRunners
            | GearId::ShadowTreads
            | GearId::IronGreaves
            | GearId::StormStriders => Slot::Boots,
            GearId::LeatherBracers
            | GearId::CordWraps
            | GearId::ScaleBracers
            | GearId::HunterBracers
            | GearId::BloodBracers
            | GearId::WardenBracers
            | GearId::AshenGauntlets => Slot::Bracers,
        }
    }
}

/// How rare an item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rarity {
    Common,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub const ALL: [Rarity; 4] = [Rarity::Common, Rarity::Rare, Rarity::Epic, Rarity::Legendary];

    /// Its stable name, as analytics knows it.
    pub fn slug(self) -> &'static str {
        match self {
            Rarity::Common => "common",
            Rarity::Rare => "rare",
            Rarity::Epic => "epic",
            Rarity::Legendary => "legendary",
        }
    }
}

/// What is worn in each slot: at most one item a slot, each in its own slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Equipped([Option<GearId>; Slot::ALL.len()]);

impl Equipped {
    /// Each of `items` worn in its slot; a later item replaces an earlier
    /// one in the same slot.
    pub fn of(items: impl IntoIterator<Item = GearId>) -> Equipped {
        let mut equipped = Equipped::default();
        for item in items {
            equipped.wear(item);
        }
        equipped
    }

    /// The item worn in `slot`.
    pub fn get(&self, slot: Slot) -> Option<GearId> {
        self.0[slot as usize]
    }

    /// Wears `item` in its slot, replacing what was there.
    pub fn wear(&mut self, item: GearId) {
        self.0[item.slot() as usize] = Some(item);
    }

    /// Empties `slot`.
    pub fn take_off(&mut self, slot: Slot) {
        self.0[slot as usize] = None;
    }

    /// The items worn, in slot order.
    pub fn items(&self) -> impl Iterator<Item = GearId> + '_ {
        self.0.iter().flatten().copied()
    }

    /// Whether nothing is worn.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }

    /// Keeps only the items `keep` says yes to.
    pub fn retain(&mut self, mut keep: impl FnMut(GearId) -> bool) {
        for slot in &mut self.0 {
            if slot.is_some_and(|item| !keep(item)) {
                *slot = None;
            }
        }
    }
}

/// One item's numbers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearSpec {
    pub item: GearId,
    pub rarity: Rarity,
    /// One or two changes to the hero's starting stats, in order.
    pub effects: Vec<Effect>,
}

/// Every item's numbers, as read from `assets/data/gear.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearTable {
    pub gear: Vec<GearSpec>,
    /// How items are found.
    pub drops: DropRules,
    /// How the slain drop items in a fight (#422); none in a file from
    /// before them.
    #[serde(default)]
    pub field_drops: FieldDrops,
}

/// Who fell, as the field drops weigh it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fallen {
    Monster,
    Elite,
    Boss,
}

/// How items are found in the run itself (#422, #609; see
/// `assets/data/gear.ron`): from the slain as glowing pickups, and for the
/// first full list of objectives. The default drops nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldDrops {
    /// The chance an elite drops an item.
    pub elite: f32,
    /// The chance that one of the bosses between the realm's first and its
    /// last does, shared out among them.
    pub boss: f32,
    /// The least rarity of a prize ([`GearTable::prize`]).
    pub prize: Rarity,
    /// How likely each rarity is: these, plus the next for each full minute
    /// of the run.
    pub weights: PerRarity<f32>,
    pub weights_per_minute: PerRarity<f32>,
}

/// One value for each rarity.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerRarity<T> {
    pub common: T,
    pub rare: T,
    pub epic: T,
    pub legendary: T,
}

impl<T: Copy> PerRarity<T> {
    pub fn get(&self, rarity: Rarity) -> T {
        match rarity {
            Rarity::Common => self.common,
            Rarity::Rare => self.rare,
            Rarity::Epic => self.epic,
            Rarity::Legendary => self.legendary,
        }
    }
}

/// How items are found at the end of a run (see `assets/data/gear.ron`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DropRules {
    /// A run that ends sooner (without clearing its realm) finds nothing.
    pub min_seconds: f32,
    /// A fallen hero's roll: this chance, plus the next two for each full
    /// minute survived and each elder dragon slain, at most 1.
    pub chance: f32,
    pub chance_per_minute: f32,
    pub chance_per_dragon: f32,
    /// How likely each rarity is: these, plus the next two for each full
    /// minute survived and each elder dragon slain.
    pub weights: PerRarity<f32>,
    pub weights_per_minute: PerRarity<f32>,
    pub weights_per_dragon: PerRarity<f32>,
    /// After this many runs in a row without an Epic or Legendary item, the
    /// next item found at a run's end is at least Epic.
    pub pity_runs: u32,
    /// What a copy of an item sells for (#422), by rarity; a copy found
    /// past [`STACK_CAP`] is sold at once for it.
    #[serde(alias = "duplicate_gold")]
    pub sell_gold: PerRarity<u64>,
}

/// What a finished run did, as [`GearTable::roll_drops`] weighs it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RunResult {
    pub seconds: f32,
    pub dragons_slain: u32,
    /// The realm's last elder dragon fell.
    pub cleared: bool,
}

impl RunResult {
    /// Full minutes survived, as the drop rules count them.
    fn minutes(&self) -> f32 {
        (self.seconds.max(0.0) / 60.0).floor().min(120.0)
    }
}

/// An item found, as the profile kept it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    pub item: GearId,
    pub rarity: Rarity,
    /// The gold it sold for at once, when the stack of it was full
    /// ([`STACK_CAP`]).
    pub duplicate_gold: Option<u64>,
}

/// What a run found, and the pity count after it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Drops {
    /// In the order found; the same item may come twice.
    pub items: Vec<GearId>,
    /// Runs in a row without an Epic or Legendary item, this one counted.
    pub pity: u32,
}

/// The shipped gear file, embedded in every build.
pub const SHIPPED_GEAR: &str = include_str!("../../../assets/data/gear.ron");

/// Mixed into the run's seed for the field drops' own random source
/// (#422), so they never shift the run's.
pub const FIELD_DROP_SALT: u64 = 0x0F1E_1D0D_5A17_0422;

/// The most copies of one item the inventory keeps (#422); more found are
/// sold at once.
pub const STACK_CAP: u16 = 99;

/// The gear owned, with how many copies of each (#422). Saved as
/// `gear=<slug>:<count>,...`; an old save's `gear=a,b` reads as one each.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Inventory(std::collections::BTreeMap<GearId, u16>);

impl Inventory {
    /// Whether at least one `item` is owned.
    pub fn contains(&self, item: &GearId) -> bool {
        self.count(*item) > 0
    }

    pub fn count(&self, item: GearId) -> u16 {
        self.0.get(&item).copied().unwrap_or(0)
    }

    /// Adds a copy of `item`, up to [`STACK_CAP`]. True if it was not owned
    /// before; false too for a copy past the cap, which is not kept.
    pub fn insert(&mut self, item: GearId) -> bool {
        let count = self.0.entry(item).or_default();
        let new = *count == 0;
        *count = count.saturating_add(1).min(STACK_CAP);
        new
    }

    /// Whether another copy of `item` would be past [`STACK_CAP`].
    pub fn is_full(&self, item: GearId) -> bool {
        self.count(item) >= STACK_CAP
    }

    /// Takes one copy of `item` away. False if none was owned.
    pub fn remove_one(&mut self, item: GearId) -> bool {
        match self.0.get_mut(&item) {
            Some(count) if *count > 1 => {
                *count -= 1;
                true
            }
            Some(_) => {
                self.0.remove(&item);
                true
            }
            None => false,
        }
    }

    /// Sets the copies of `item` (0 takes it away), at most [`STACK_CAP`].
    pub fn set(&mut self, item: GearId, count: u16) {
        if count == 0 {
            self.0.remove(&item);
        } else {
            self.0.insert(item, count.min(STACK_CAP));
        }
    }

    /// The items owned, in [`GearId`] order.
    pub fn iter(&self) -> impl Iterator<Item = &GearId> + '_ {
        self.0.keys()
    }

    /// Every item owned with its copies.
    pub fn counts(&self) -> impl Iterator<Item = (GearId, u16)> + '_ {
        self.0.iter().map(|(&item, &count)| (item, count))
    }

    /// How many different items are owned.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// A copy of each of `items` (a fixture's).
    pub fn extend(&mut self, items: impl IntoIterator<Item = GearId>) {
        for item in items {
            self.insert(item);
        }
    }
}

impl<const N: usize> From<[GearId; N]> for Inventory {
    fn from(items: [GearId; N]) -> Self {
        let mut inventory = Inventory::default();
        inventory.extend(items);
        inventory
    }
}

/// The most effects an item may have.
pub const MAX_EFFECTS: usize = 2;

impl Default for GearTable {
    fn default() -> Self {
        Self::shipped()
    }
}

impl GearTable {
    /// The gear every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_GEAR).unwrap_or_else(|error| panic!("assets/data/gear.ron: {error}"))
    }

    /// Reads and validates a gear file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let table: GearTable = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        table.validate()?;
        Ok(table)
    }

    /// Checks every item is present once, with one or two valid effects,
    /// and the drop rules make sense.
    pub fn validate(&self) -> Result<(), TuningError> {
        self.drops.validate()?;
        self.field_drops.validate()?;
        for &item in GearId::ALL {
            let count = self.gear.iter().filter(|spec| spec.item == item).count();
            if count != 1 {
                return Err(TuningError(format!("gear: {item:?} must appear once, found {count}")));
            }
        }
        for spec in &self.gear {
            let name = format!("{:?}", spec.item);
            if spec.effects.is_empty() || spec.effects.len() > MAX_EFFECTS {
                return Err(TuningError(format!(
                    "{name}: needs 1 to {MAX_EFFECTS} effects, found {}",
                    spec.effects.len()
                )));
            }
            for effect in &spec.effects {
                effect.validate(&name)?;
            }
        }
        Ok(())
    }

    /// `item`'s numbers.
    pub fn spec(&self, item: GearId) -> &GearSpec {
        self.gear.iter().find(|spec| spec.item == item).expect("validated: every item")
    }

    pub fn rarity(&self, item: GearId) -> Rarity {
        self.spec(item).rarity
    }

    /// Changes a run's starting stats by every item `equipped`, in slot
    /// order. Nothing equipped changes nothing.
    pub fn equip(&self, equipped: &Equipped, stats: &mut HeroStats) {
        for item in equipped.items() {
            for effect in &self.spec(item).effects {
                effect.apply(stats);
            }
        }
    }
}

impl Default for FieldDrops {
    fn default() -> Self {
        let none = PerRarity { common: 1.0, rare: 0.0, epic: 0.0, legendary: 0.0 };
        FieldDrops {
            elite: 0.0,
            boss: 0.0,
            prize: Rarity::Common,
            weights: none,
            weights_per_minute: PerRarity::default(),
        }
    }
}

impl FieldDrops {
    fn validate(&self) -> Result<(), TuningError> {
        let error = |what: String| Err(TuningError(format!("gear field_drops: {what}")));
        for (name, chance) in [("elite", self.elite), ("boss", self.boss)] {
            if !(0.0..=1.0).contains(&chance) {
                return error(format!("{name} must be from 0 to 1, got {chance}"));
            }
        }
        for weights in [self.weights, self.weights_per_minute] {
            if Rarity::ALL
                .iter()
                .any(|&rarity| !(weights.get(rarity).is_finite() && weights.get(rarity) >= 0.0))
            {
                return error("weights must be 0 or more".to_owned());
            }
        }
        if Rarity::ALL.iter().all(|&rarity| self.weights.get(rarity) == 0.0) {
            return error("weights must not all be 0".to_owned());
        }
        Ok(())
    }
}

impl GearTable {
    /// Whether an elite drops an item `seconds` into a run, and which. Draws
    /// only from `rng`, which must be the drops' own source, never the run's.
    pub fn elite_drop(&self, seconds: f32, rng: &mut dyn RandomSource) -> Option<GearId> {
        rng.chance(self.field_drops.elite).then(|| self.field_item(seconds, rng)).flatten()
    }

    /// The same for the `nth` boss (from 1) to fall in a realm whose chain
    /// holds `chain`: the last leaves a prize, the first (and those of the
    /// encore) nothing, and those between share one chance.
    pub fn boss_drop(
        &self,
        nth: u32,
        chain: u32,
        seconds: f32,
        rng: &mut dyn RandomSource,
    ) -> Option<GearId> {
        if nth == chain {
            return self.prize(seconds, rng);
        }
        if nth <= 1 || nth > chain {
            return None;
        }
        let share = self.field_drops.boss / (chain - 2) as f32;
        rng.chance(share).then(|| self.field_item(seconds, rng)).flatten()
    }

    /// An item as the field gives them `seconds` into a run.
    pub fn field_item(&self, seconds: f32, rng: &mut dyn RandomSource) -> Option<GearId> {
        self.item(seconds, Rarity::Common, rng)
    }

    /// A good one: what the realm's last boss leaves, and what the first full
    /// list of objectives gives.
    pub fn prize(&self, seconds: f32, rng: &mut dyn RandomSource) -> Option<GearId> {
        self.item(seconds, self.field_drops.prize, rng)
    }

    /// An item of at least `floor`: its rarity by the field drops' weights,
    /// then an item of it.
    fn item(&self, seconds: f32, floor: Rarity, rng: &mut dyn RandomSource) -> Option<GearId> {
        let rules = &self.field_drops;
        let minutes = (seconds.max(0.0) / 60.0).floor().min(120.0);
        let weight = |rarity| rules.weights.get(rarity) + rules.weights_per_minute.get(rarity) * minutes;
        let weights = PerRarity {
            common: weight(Rarity::Common),
            rare: weight(Rarity::Rare),
            epic: weight(Rarity::Epic),
            legendary: weight(Rarity::Legendary),
        };
        let rarity = self.pick_rarity(&weights, floor, rng);
        let items: Vec<GearId> = self.of_rarity(rarity).collect();
        (!items.is_empty()).then(|| items[(rng.next_f32() * items.len() as f32) as usize % items.len()])
    }
}

impl DropRules {
    fn validate(&self) -> Result<(), TuningError> {
        let error = |what: String| Err(TuningError(format!("gear drops: {what}")));
        if !(self.min_seconds.is_finite() && self.min_seconds >= 0.0) {
            return error(format!("min_seconds must be 0 or more, got {}", self.min_seconds));
        }
        let chances = [
            ("chance", self.chance),
            ("chance_per_minute", self.chance_per_minute),
            ("chance_per_dragon", self.chance_per_dragon),
        ];
        for (name, chance) in chances {
            if !(0.0..=1.0).contains(&chance) {
                return error(format!("{name} must be from 0 to 1, got {chance}"));
            }
        }
        let weights = [
            ("weights", self.weights),
            ("weights_per_minute", self.weights_per_minute),
            ("weights_per_dragon", self.weights_per_dragon),
        ];
        for (name, weights) in weights {
            for rarity in Rarity::ALL {
                let weight = weights.get(rarity);
                if !(weight.is_finite() && weight >= 0.0) {
                    return error(format!("{name} for {rarity:?} must be 0 or more, got {weight}"));
                }
            }
        }
        if Rarity::ALL.iter().all(|&rarity| self.weights.get(rarity) == 0.0) {
            return error("weights must not all be 0".to_owned());
        }
        if self.pity_runs == 0 {
            return error("pity_runs must be 1 or more".to_owned());
        }
        Ok(())
    }
}

impl GearTable {
    /// The items of `rarity`, in [`GearId::ALL`] order.
    fn of_rarity(&self, rarity: Rarity) -> impl Iterator<Item = GearId> + '_ {
        GearId::ALL.iter().copied().filter(move |&item| self.rarity(item) == rarity)
    }

    /// What a copy of `item` sells for.
    pub fn sell_gold(&self, item: GearId) -> u64 {
        self.drops.sell_gold.get(self.rarity(item))
    }

    /// The chance of the roll at the run's end, given `pity`.
    pub fn run_chance(&self, run: &RunResult, pity: u32) -> f32 {
        let rules = &self.drops;
        if run.cleared {
            return if pity >= rules.pity_runs { 1.0 } else { 0.0 };
        }
        if run.seconds < rules.min_seconds {
            return 0.0;
        }
        let chance = rules.chance
            + rules.chance_per_minute * run.minutes()
            + rules.chance_per_dragon * run.dragons_slain as f32;
        chance.min(1.0)
    }

    /// How likely each rarity is for an item `run` finds.
    pub fn rarity_weights(&self, run: &RunResult) -> PerRarity<f32> {
        let rules = &self.drops;
        let (minutes, dragons) = (run.minutes(), run.dragons_slain.min(100) as f32);
        let weight = |rarity| {
            rules.weights.get(rarity)
                + rules.weights_per_minute.get(rarity) * minutes
                + rules.weights_per_dragon.get(rarity) * dragons
        };
        PerRarity {
            common: weight(Rarity::Common),
            rare: weight(Rarity::Rare),
            epic: weight(Rarity::Epic),
            legendary: weight(Rarity::Legendary),
        }
    }

    /// A rarity of at least `floor` (that some item has), by `weights`.
    fn pick_rarity(&self, weights: &PerRarity<f32>, floor: Rarity, rng: &mut dyn RandomSource) -> Rarity {
        let stocked = |rarity: Rarity| self.of_rarity(rarity).next().is_some();
        let mut open: Vec<Rarity> =
            Rarity::ALL.into_iter().filter(|&rarity| rarity >= floor && stocked(rarity)).collect();
        if open.is_empty() {
            // No item that rare (an edited table): the rarest there is.
            open.extend(Rarity::ALL.into_iter().rev().find(|&rarity| stocked(rarity)));
        }
        let total: f32 = open.iter().map(|&rarity| weights.get(rarity)).sum();
        let mut roll = rng.next_f32() * total;
        for &rarity in &open {
            let weight = weights.get(rarity);
            if weight > 0.0 && roll < weight {
                return rarity;
            }
            roll -= weight;
        }
        // No weight at or above the floor: the floor itself (or the nearest
        // rarity above it that has items).
        open.iter().copied().find(|&rarity| weights.get(rarity) > 0.0 || total == 0.0).unwrap_or(open[0])
    }

    /// What a finished run finds at its end, given `pity` (runs in a row
    /// without an Epic or Legendary item before this one). A pure function of
    /// the run, the pity and `rng`: the same seed and run find the same items.
    ///
    /// The run rolls once ([`GearTable::run_chance`]); a roll that finds
    /// something draws a rarity ([`GearTable::rarity_weights`]) and an item of
    /// it, at least Epic once `pity` reaches `pity_runs`. A run shorter than
    /// `min_seconds` that didn't clear its realm finds nothing and leaves the
    /// pity as it was.
    pub fn roll_drops(&self, run: &RunResult, pity: u32, rng: &mut dyn RandomSource) -> Drops {
        let rules = &self.drops;
        if !run.cleared && run.seconds < rules.min_seconds {
            return Drops { items: Vec::new(), pity };
        }
        let dry = Drops { items: Vec::new(), pity: pity.saturating_add(1) };
        if rng.next_f32() >= self.run_chance(run, pity) {
            return dry;
        }
        let floor = if pity >= rules.pity_runs { Rarity::Epic } else { Rarity::Common };
        let rarity = self.pick_rarity(&self.rarity_weights(run), floor, rng);
        let choices: Vec<GearId> = self.of_rarity(rarity).collect();
        let items = vec![choices[rng.index(choices.len())]];
        if rarity >= Rarity::Epic { Drops { items, pity: 0 } } else { Drops { items, ..dry } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boons::{BoonTable, Change, Stat};
    use crate::ports::testing::{Fixed, TestRng};

    #[test]
    fn the_shipped_gear_loads_and_reads_back() {
        let gear = GearTable::shipped();
        assert_eq!(gear.gear.len(), 40);
        let text = ron::ser::to_string_pretty(&gear, Default::default()).unwrap();
        assert_eq!(GearTable::from_ron(&text), Ok(gear));
    }

    #[test]
    fn every_slot_has_ten_items_of_every_rarity() {
        let gear = GearTable::shipped();
        for &slot in Slot::ALL {
            let items: Vec<_> = GearId::ALL.iter().filter(|item| item.slot() == slot).collect();
            assert_eq!(items.len(), 10, "{slot:?}");
            for rarity in Rarity::ALL {
                assert!(items.iter().any(|&&item| gear.rarity(item) == rarity), "{slot:?} {rarity:?}");
            }
        }
    }

    /// A cleared run finds 2 to 4 items (#609), whatever its realm: the grudge
    /// elite comes in every other one, and an elite is among its objectives.
    #[test]
    fn a_cleared_run_finds_two_to_four_items() {
        use crate::realm::Realms;
        let gear = GearTable::shipped();
        for &realm in crate::profile::RealmId::ALL {
            let chain = Realms::shipped().spec(realm).chain_length();
            // The pity runs on from run to run, as in the profile.
            let (mut rng, mut pity) = (TestRng(realm as u64 + 5), 0);
            let runs: Vec<usize> = (0..2_000)
                .map(|n| {
                    let mut found: Vec<GearId> = (1..=chain + 4)
                        .filter_map(|nth| gear.boss_drop(nth, chain, 900.0, &mut rng))
                        .collect();
                    found.extend(gear.prize(600.0, &mut rng));
                    found.extend(gear.elite_drop(400.0, &mut rng));
                    found.extend((n % 2 == 0).then(|| gear.field_item(200.0, &mut rng)).flatten());
                    let run = RunResult { cleared: true, ..run(1300.0, chain) };
                    let lucky = found.iter().any(|&item| gear.rarity(item) >= Rarity::Epic);
                    let end = gear.roll_drops(&run, if lucky { 0 } else { pity }, &mut rng);
                    pity = if lucky { 0 } else { end.pity };
                    found.extend(end.items);
                    let good = found.iter().filter(|&&item| gear.rarity(item) >= Rarity::Rare).count();
                    assert!(good >= 2, "{realm:?}: {found:?}");
                    found.len()
                })
                .collect();
            let mean = runs.iter().sum::<usize>() as f32 / runs.len() as f32;
            let within = runs.iter().filter(|found| (2..=4).contains(*found)).count();
            assert!((2.5..3.5).contains(&mean), "{realm:?}: {mean} a run");
            assert!(within >= 1_900, "{realm:?}: {within} of 2000 runs");
        }
    }

    #[test]
    fn the_last_boss_leaves_a_prize_and_the_first_nothing() {
        let gear = GearTable::shipped();
        let mut rng = TestRng(7);
        for _ in 0..1_000 {
            assert_eq!(gear.boss_drop(1, 3, 300.0, &mut rng), None);
            assert_eq!(gear.boss_drop(4, 3, 300.0, &mut rng), None, "the encore");
            let last = gear.boss_drop(3, 3, 0.0, &mut rng).expect("always");
            assert!(gear.rarity(last) >= gear.field_drops.prize);
        }
        assert!(gear.boss_drop(1, 1, 300.0, &mut rng).is_some(), "the only one is the last");
        let between = (0..1_000).filter(|_| gear.boss_drop(2, 3, 300.0, &mut rng).is_some()).count();
        assert!((330..470).contains(&between), "two in five: {between}");
        let (a, b) = (&mut TestRng(3), &mut TestRng(3));
        assert_eq!(gear.boss_drop(2, 3, 90.0, a), gear.boss_drop(2, 3, 90.0, b), "seeded");
    }

    #[test]
    fn ids_and_slots_keep_their_slugs() {
        for &id in GearId::ALL {
            assert_eq!(GearId::from_slug(id.slug()), Some(id));
        }
        for &slot in Slot::ALL {
            assert_eq!(Slot::from_slug(slot.slug()), Some(slot));
        }
        // Saves depend on these exact strings.
        assert_eq!((GearId::SwiftBoots.slug(), Slot::Bracers.slug()), ("swift_boots", "bracers"));
    }

    #[test]
    fn one_item_a_slot() {
        let mut worn = Equipped::of([GearId::CopperRing, GearId::SwiftBoots, GearId::AlazarSignet]);
        assert_eq!(worn.get(Slot::Ring), Some(GearId::AlazarSignet), "the later ring replaces the first");
        assert_eq!(worn.get(Slot::Boots), Some(GearId::SwiftBoots));
        assert_eq!(worn.get(Slot::Amulet), None);
        assert_eq!(worn.items().collect::<Vec<_>>(), [GearId::AlazarSignet, GearId::SwiftBoots]);
        worn.take_off(Slot::Ring);
        worn.retain(|item| item != GearId::SwiftBoots);
        assert!(worn.is_empty());
    }

    #[test]
    fn nothing_equipped_changes_nothing() {
        let mut stats = HeroStats::default();
        GearTable::shipped().equip(&Equipped::default(), &mut stats);
        assert_eq!(stats, HeroStats::default());
    }

    #[test]
    fn every_item_changes_the_hero() {
        for &item in GearId::ALL {
            let mut stats = HeroStats::default();
            GearTable::shipped().equip(&Equipped::of([item]), &mut stats);
            assert_ne!(stats, HeroStats::default(), "{item:?} had no effect");
        }
    }

    /// A blow's damage is rounded once armor is taken off it, so part of a
    /// point would often change nothing.
    #[test]
    fn armor_on_gear_comes_in_whole_points() {
        for spec in &GearTable::shipped().gear {
            for effect in spec.effects.iter().filter(|effect| effect.stat == Stat::Armor) {
                let Change::Plus(points) = effect.change else { panic!("{:?} adds no armor", spec.item) };
                assert!(points >= 1.0 && points.fract() == 0.0, "{:?}: {points}", spec.item);
            }
        }
    }

    #[test]
    fn equipped_items_change_the_starting_stats() {
        let base = HeroStats::default();
        let mut stats = base;
        let gear = GearTable::shipped();
        gear.equip(&Equipped::of([GearId::BoneCharm, GearId::SwiftBoots, GearId::AlazarSignet]), &mut stats);
        assert_eq!(stats.max_health, base.max_health + 8.0);
        assert!((stats.move_speed - base.move_speed * 1.07).abs() < 1e-4);
        assert!((stats.attack.damage - base.attack.damage * 1.12).abs() < 1e-4);
    }

    /// Few items are found, so the best play differently (#623): each brings a
    /// power the hero has none of, another for every one.
    #[test]
    fn every_legendary_brings_a_power_of_its_own() {
        let gear = GearTable::shipped();
        let base = HeroStats::default();
        let mut powers = Vec::new();
        for &item in GearId::ALL.iter().filter(|&&item| gear.rarity(item) == Rarity::Legendary) {
            let new = gear.spec(item).effects.iter().find(|effect| effect.stat.get(&base) == 0.0);
            powers.push(new.unwrap_or_else(|| panic!("{item:?} has no power")).stat);
        }
        assert_eq!(powers.len(), 8);
        assert!(powers.iter().enumerate().all(|(at, stat)| !powers[..at].contains(stat)), "{powers:?}");
    }

    /// The design's power budget: a full Legendary set is a smaller boost
    /// than boons, about two common ones.
    #[test]
    fn a_full_legendary_set_is_worth_about_two_common_boons() {
        let gear = GearTable::shipped();
        let legendaries =
            Equipped::of(GearId::ALL.iter().copied().filter(|&item| gear.rarity(item) == Rarity::Legendary));
        assert_eq!(legendaries.items().count(), Slot::ALL.len());
        let base = HeroStats::default();
        let mut geared = base;
        gear.equip(&legendaries, &mut geared);
        let mut blessed = base;
        let boons = BoonTable::shipped();
        blessed.apply(crate::boons::Boon::WhettedEdge, &boons);
        blessed.apply(crate::boons::Boon::Fervor, &boons);
        // Sword damage a second, the clearest measure of both.
        let dps = |stats: &HeroStats| stats.attack.damage / stats.attack_cooldown;
        let (gain, budget) = (dps(&geared) / dps(&base), dps(&blessed) / dps(&base));
        assert!(gain > 1.0 && gain < budget, "gear x{gain}, two common boons x{budget}");
    }

    /// A run of `seconds` that slew `dragons` elder dragons.
    fn run(seconds: f32, dragons: u32) -> RunResult {
        RunResult { seconds, dragons_slain: dragons, ..RunResult::default() }
    }

    #[test]
    fn a_death_in_the_first_minute_finds_nothing() {
        let gear = GearTable::shipped();
        let early = run(59.9, 0);
        for seed in 1..500 {
            let drops = gear.roll_drops(&early, 5, &mut TestRng(seed));
            assert_eq!(drops, Drops { items: Vec::new(), pity: 5 }, "nothing, and no pity counted");
        }
        // Even an rng that always says yes.
        assert!(gear.roll_drops(&early, 0, &mut Fixed(0.0)).items.is_empty());
    }

    #[test]
    fn a_realm_clear_rolls_for_nothing_more_but_what_pity_owes() {
        let gear = GearTable::shipped();
        let clear = RunResult { cleared: true, ..run(900.0, 3) };
        for seed in 1..500 {
            let drops = gear.roll_drops(&clear, 2, &mut TestRng(seed));
            assert_eq!(drops, Drops { items: Vec::new(), pity: 3 });
            let owed = gear.roll_drops(&clear, gear.drops.pity_runs, &mut TestRng(seed));
            assert!(owed.items.len() == 1 && gear.rarity(owed.items[0]) >= Rarity::Epic);
        }
    }

    #[test]
    fn the_chance_grows_with_minutes_and_dragons() {
        let gear = GearTable::shipped();
        let chances: Vec<f32> = [run(60.0, 0), run(300.0, 0), run(300.0, 1), run(600.0, 2)]
            .iter()
            .map(|r| gear.run_chance(r, 0))
            .collect();
        assert!(chances.windows(2).all(|pair| pair[0] < pair[1]), "{chances:?}");
        assert_eq!(gear.run_chance(&run(60.0 * 200.0, 50), 0), 1.0, "at most sure");
        // Rarer items grow likelier too.
        let rare_share = |r: &RunResult| {
            let w = gear.rarity_weights(r);
            (w.epic + w.legendary) / (w.common + w.rare + w.epic + w.legendary)
        };
        assert!(rare_share(&run(60.0, 0)) < rare_share(&run(600.0, 2)));
    }

    #[test]
    fn the_same_seed_and_run_find_the_same_items() {
        let gear = GearTable::shipped();
        let r = run(480.0, 1);
        let mut found = 0;
        for seed in 1..300 {
            let first = gear.roll_drops(&r, 2, &mut TestRng(seed));
            assert_eq!(gear.roll_drops(&r, 2, &mut TestRng(seed)), first);
            found += first.items.len();
        }
        assert!(found > 100, "an eight-minute run with a dragon finds something often: {found}");
    }

    /// The rarities found follow the configured weights.
    #[test]
    fn rarities_follow_the_weights() {
        let gear = GearTable::shipped();
        for r in [run(60.0, 0), run(600.0, 2)] {
            let weights = gear.rarity_weights(&r);
            let total: f32 = Rarity::ALL.iter().map(|&rarity| weights.get(rarity)).sum();
            let mut counts = PerRarity::<u32>::default();
            let draws = 40_000;
            let mut rng = TestRng(99);
            for _ in 0..draws {
                match gear.pick_rarity(&weights, Rarity::Common, &mut rng) {
                    Rarity::Common => counts.common += 1,
                    Rarity::Rare => counts.rare += 1,
                    Rarity::Epic => counts.epic += 1,
                    Rarity::Legendary => counts.legendary += 1,
                }
            }
            for rarity in Rarity::ALL {
                let seen = counts.get(rarity) as f32 / draws as f32;
                let expected = weights.get(rarity) / total;
                assert!((seen - expected).abs() < 0.01, "{rarity:?}: {seen} vs {expected}");
            }
        }
    }

    #[test]
    fn a_rarity_floor_is_kept() {
        let gear = GearTable::shipped();
        let weights = gear.rarity_weights(&run(60.0, 0));
        for seed in 1..1000 {
            assert!(gear.pick_rarity(&weights, Rarity::Epic, &mut TestRng(seed)) >= Rarity::Epic);
        }
    }

    #[test]
    fn pity_upgrades_the_next_item_after_enough_dry_runs() {
        let gear = GearTable::shipped();
        let n = gear.drops.pity_runs;
        let r = run(120.0, 0);
        // A dry run (nothing, or nothing Epic) counts up.
        assert_eq!(gear.roll_drops(&r, 0, &mut Fixed(0.999)), Drops { items: Vec::new(), pity: 1 });
        let common = gear.roll_drops(&r, n - 1, &mut Fixed(0.0));
        assert_eq!(common, Drops { items: vec![GearId::CopperRing], pity: n }, "not yet");
        // Then the next item found is Epic at least, and the count starts over.
        let lucky = gear.roll_drops(&r, n, &mut Fixed(0.0));
        assert_eq!(lucky, Drops { items: vec![GearId::HearthAmulet], pity: 0 });
        // A run that finds nothing keeps the pity waiting for the next item.
        assert_eq!(gear.roll_drops(&r, n, &mut Fixed(0.999)).pity, n + 1);
    }

    #[test]
    fn a_luckier_drop_resets_the_pity_without_help() {
        let gear = GearTable::shipped();
        // Over many seeds of long runs, some find an Epic or better unaided.
        let r = run(900.0, 2);
        let reset = (1..500).filter(|&seed| gear.roll_drops(&r, 1, &mut TestRng(seed)).pity == 0).count();
        assert!(reset > 0);
    }

    fn refused(edit: impl FnOnce(&mut GearTable)) -> String {
        let mut gear = GearTable::shipped();
        edit(&mut gear);
        let text = ron::ser::to_string(&gear).unwrap();
        GearTable::from_ron(&text).expect_err("should be refused").0
    }

    #[test]
    fn broken_entries_are_refused_with_a_clear_error() {
        assert!(GearTable::from_ron("not ron at all").is_err());
        let typo = SHIPPED_GEAR.replacen("rarity:", "rarty:", 1);
        assert!(GearTable::from_ron(&typo).unwrap_err().0.contains("rarty"));
        let unknown = SHIPPED_GEAR.replacen("item: CopperRing", "item: GoldRing", 1);
        assert!(GearTable::from_ron(&unknown).unwrap_err().0.contains("GoldRing"));

        assert_eq!(
            refused(|g| g.gear.retain(|spec| spec.item != GearId::SwiftBoots)),
            "gear: SwiftBoots must appear once, found 0"
        );
        assert_eq!(
            refused(|g| {
                let copy = g.gear[0].clone();
                g.gear.push(copy);
            }),
            "gear: CopperRing must appear once, found 2"
        );
        assert_eq!(refused(|g| g.gear[0].effects.clear()), "CopperRing: needs 1 to 2 effects, found 0");
        assert_eq!(
            refused(|g| {
                let effect = g.gear[0].effects[0];
                g.gear[0].effects.extend([effect, effect]);
            }),
            "CopperRing: needs 1 to 2 effects, found 3"
        );
        assert_eq!(
            refused(|g| g.gear[0].effects[0].change = Change::Times(-1.0)),
            "CopperRing: Damage Times must be above 0, got -1"
        );
        let lowers_health = |g: &mut GearTable| {
            g.gear[0].effects[0] =
                Effect { stat: Stat::MaxHealth, change: Change::Plus(-5.0), at_least: None, at_most: None }
        };
        assert_eq!(refused(lowers_health), "CopperRing: lowering MaxHealth needs at_least of 1 or more");
        assert_eq!(refused(|g| g.drops.chance = 1.5), "gear drops: chance must be from 0 to 1, got 1.5");
        assert_eq!(refused(|g| g.drops.pity_runs = 0), "gear drops: pity_runs must be 1 or more");
        assert_eq!(
            refused(|g| g.drops.weights_per_dragon.epic = -1.0),
            "gear drops: weights_per_dragon for Epic must be 0 or more, got -1"
        );
        assert_eq!(
            refused(|g| g.drops.weights = PerRarity::default()),
            "gear drops: weights must not all be 0"
        );
        let no_drops = SHIPPED_GEAR.replacen("    drops: (", "    dropz: (", 1);
        assert!(GearTable::from_ron(&no_drops).is_err());
    }

    #[test]
    fn a_table_with_no_item_that_rare_still_finds_one() {
        let mut gear = GearTable::shipped();
        for spec in &mut gear.gear {
            spec.rarity = spec.rarity.min(Rarity::Rare);
        }
        let lucky = gear.roll_drops(&run(120.0, 0), gear.drops.pity_runs, &mut Fixed(0.0));
        assert_eq!(lucky.items, [GearId::EmberRing], "the rarest there is");
    }
}
