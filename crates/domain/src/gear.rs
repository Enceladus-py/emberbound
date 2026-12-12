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

use serde::{Deserialize, Serialize};

use crate::boons::Effect;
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

    /// Checks every item is present once, with one or two valid effects.
    pub fn validate(&self) -> Result<(), TuningError> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boons::{BoonTable, Change, Stat};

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
    }
}
