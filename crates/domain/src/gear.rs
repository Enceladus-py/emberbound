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
//! Items are found (#139) when a run ends: [`GearTable::roll_drops`] weighs
//! what the run did ([`RunResult`]) under the table's [`DropRules`], and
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
    /// The run's own roll: this chance, plus the next two for each full
    /// minute survived and each elder dragon slain, at most 1. A clear is
    /// always 1.
    pub chance: f32,
    pub chance_per_minute: f32,
    pub chance_per_dragon: f32,
    /// Each completed objective's roll.
    pub objective_chance: f32,
    /// Completing every objective makes the first objective roll sure, and
    /// at least this rare.
    pub all_objectives_floor: Rarity,
    /// How likely each rarity is: these, plus the next two for each full
    /// minute survived and each elder dragon slain.
    pub weights: PerRarity<f32>,
    pub weights_per_minute: PerRarity<f32>,
    pub weights_per_dragon: PerRarity<f32>,
    /// After this many runs in a row without an Epic or Legendary item, the
    /// next item found is at least Epic.
    pub pity_runs: u32,
    /// What an item already owned is worth instead.
    pub duplicate_gold: PerRarity<u64>,
}

/// What a finished run did, as [`GearTable::roll_drops`] weighs it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RunResult {
    pub seconds: f32,
    pub dragons_slain: u32,
    pub objectives_done: u32,
    pub objectives_total: u32,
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
    /// The gold it was worth instead, when it was already owned.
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
            ("objective_chance", self.objective_chance),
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

    /// What `item` is worth when it is found again.
    pub fn duplicate_gold(&self, item: GearId) -> u64 {
        self.drops.duplicate_gold.get(self.rarity(item))
    }

    /// The chance of the run's own roll.
    pub fn run_chance(&self, run: &RunResult) -> f32 {
        let rules = &self.drops;
        if run.cleared {
            return 1.0;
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

    /// What a finished run finds, given `pity` (runs in a row without an
    /// Epic or Legendary item before this one). A pure function of the run,
    /// the pity and `rng`: the same seed and run find the same items.
    ///
    /// The run rolls once for itself ([`GearTable::run_chance`]) and once
    /// for each objective it completed; completing all makes the first of
    /// those sure, and at least `all_objectives_floor`. Each roll that finds
    /// something draws a rarity ([`GearTable::rarity_weights`]) and an item
    /// of it; once `pity` reaches `pity_runs`, the first item found is at
    /// least Epic. A run shorter than `min_seconds` that didn't clear its
    /// realm finds nothing and leaves the pity as it was.
    pub fn roll_drops(&self, run: &RunResult, pity: u32, rng: &mut dyn RandomSource) -> Drops {
        let rules = &self.drops;
        if !run.cleared && run.seconds < rules.min_seconds {
            return Drops { items: Vec::new(), pity };
        }
        let all_done = run.objectives_total > 0 && run.objectives_done >= run.objectives_total;
        let mut rolls = vec![(self.run_chance(run), Rarity::Common)];
        rolls.extend((0..run.objectives_done.min(16)).map(|i| match i {
            0 if all_done => (1.0, rules.all_objectives_floor),
            _ => (rules.objective_chance, Rarity::Common),
        }));
        let weights = self.rarity_weights(run);
        let (mut items, mut pity, mut lucky) = (Vec::new(), pity, false);
        for (chance, floor) in rolls {
            if rng.next_f32() >= chance {
                continue;
            }
            let floor = if !lucky && pity >= rules.pity_runs { floor.max(Rarity::Epic) } else { floor };
            let rarity = self.pick_rarity(&weights, floor, rng);
            let choices: Vec<GearId> = self.of_rarity(rarity).collect();
            items.push(choices[rng.index(choices.len())]);
            if rarity >= Rarity::Epic {
                (lucky, pity) = (true, 0);
            }
        }
        if !lucky {
            pity = pity.saturating_add(1);
        }
        Drops { items, pity }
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
        assert_eq!(gear.gear.len(), 12);
        let text = ron::ser::to_string_pretty(&gear, Default::default()).unwrap();
        assert_eq!(GearTable::from_ron(&text), Ok(gear));
    }

    #[test]
    fn every_slot_has_three_items_and_a_legendary() {
        let gear = GearTable::shipped();
        for &slot in Slot::ALL {
            let items: Vec<_> = GearId::ALL.iter().filter(|item| item.slot() == slot).collect();
            assert_eq!(items.len(), 3, "{slot:?}");
            assert!(items.iter().any(|&&item| gear.rarity(item) == Rarity::Legendary), "{slot:?}");
        }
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

    #[test]
    fn equipped_items_change_the_starting_stats() {
        let base = HeroStats::default();
        let mut stats = base;
        let gear = GearTable::shipped();
        gear.equip(&Equipped::of([GearId::BoneCharm, GearId::SwiftBoots, GearId::AlazarSignet]), &mut stats);
        assert_eq!(stats.max_health, base.max_health + 8.0);
        assert!((stats.move_speed - base.move_speed * 1.07 * 0.95).abs() < 1e-4, "the signet's drawback");
        assert!((stats.attack.damage - base.attack.damage * 1.12).abs() < 1e-4);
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
        let early = RunResult { objectives_done: 3, objectives_total: 3, ..run(59.9, 0) };
        for seed in 1..500 {
            let drops = gear.roll_drops(&early, 5, &mut TestRng(seed));
            assert_eq!(drops, Drops { items: Vec::new(), pity: 5 }, "nothing, and no pity counted");
        }
        // Even an rng that always says yes.
        assert!(gear.roll_drops(&early, 0, &mut Fixed(0.0)).items.is_empty());
    }

    #[test]
    fn a_realm_clear_always_finds_an_item() {
        let gear = GearTable::shipped();
        let clear = RunResult { cleared: true, ..run(900.0, 3) };
        assert_eq!(gear.run_chance(&clear), 1.0);
        for seed in 1..2000 {
            assert!(!gear.roll_drops(&clear, 0, &mut TestRng(seed)).items.is_empty(), "seed {seed}");
        }
    }

    #[test]
    fn the_chance_grows_with_minutes_and_dragons() {
        let gear = GearTable::shipped();
        let chances: Vec<f32> = [run(60.0, 0), run(300.0, 0), run(300.0, 1), run(600.0, 2)]
            .iter()
            .map(|r| gear.run_chance(r))
            .collect();
        assert!(chances.windows(2).all(|pair| pair[0] < pair[1]), "{chances:?}");
        assert_eq!(gear.run_chance(&run(60.0 * 200.0, 50)), 1.0, "at most sure");
        // Rarer items grow likelier too.
        let rare_share = |r: &RunResult| {
            let w = gear.rarity_weights(r);
            (w.epic + w.legendary) / (w.common + w.rare + w.epic + w.legendary)
        };
        assert!(rare_share(&run(60.0, 0)) < rare_share(&run(600.0, 2)));
    }

    #[test]
    fn every_objective_rolls_and_all_of_them_guarantee_a_rare() {
        let gear = GearTable::shipped();
        // Fixed(0.0) says yes to every roll and draws the commonest rarity
        // and first item allowed.
        let some = RunResult { objectives_done: 2, objectives_total: 3, ..run(120.0, 0) };
        let drops = gear.roll_drops(&some, 0, &mut Fixed(0.0));
        assert_eq!(drops.items, [GearId::CopperRing; 3], "the run's roll and one per objective");
        let all = RunResult { objectives_done: 3, objectives_total: 3, ..run(120.0, 0) };
        let drops = gear.roll_drops(&all, 0, &mut Fixed(0.0));
        assert_eq!(
            drops.items,
            [GearId::CopperRing, GearId::EmberRing, GearId::CopperRing, GearId::CopperRing]
        );
        for seed in 1..2000 {
            let drops = gear.roll_drops(&all, 0, &mut TestRng(seed));
            assert!(drops.items.iter().any(|&item| gear.rarity(item) >= Rarity::Rare), "seed {seed}");
        }
    }

    #[test]
    fn the_same_seed_and_run_find_the_same_items() {
        let gear = GearTable::shipped();
        let r = RunResult { objectives_done: 1, objectives_total: 3, ..run(480.0, 1) };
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
        // Only the first item of a run is upgraded.
        let all = RunResult { objectives_done: 3, objectives_total: 3, ..r };
        let drops = gear.roll_drops(&all, n, &mut Fixed(0.0));
        assert_eq!(gear.rarity(drops.items[0]), Rarity::Epic);
        assert_eq!(drops.items[1..], [GearId::EmberRing, GearId::CopperRing, GearId::CopperRing]);
        assert_eq!(drops.pity, 0);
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
