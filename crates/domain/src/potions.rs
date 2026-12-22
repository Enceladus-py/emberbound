//! Potions context (#421): passive helpers for one run, bought with gold.
//!
//! Bought potions sit in the profile's [`Satchel`], and up to [`BELT_SLOTS`]
//! of them in the [`Belt`]. A run uses up one of each potion in the belt as it
//! starts, and they work by themselves until it ends ([`BeltEffects`]): there
//! is nothing to press. The belt stays set, so the next run takes the next of
//! each while the satchel holds one.
//!
//! What each potion does and costs are data: [`PotionTable`] is read from
//! `assets/data/potions.ron`, which every build embeds.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::profile::slug_id;
use crate::tuning::{TuningError, check_numbers};

slug_id! {
    /// A kind of potion. The slug is its save key (`potions=` and `belt=`).
    PotionId {
        #[default]
        HealingDraught => "healing_draught",
        EmberShield => "ember_shield",
        SwiftfootTonic => "swiftfoot_tonic",
        FuryFlask => "fury_flask",
        LodestoneDust => "lodestone_dust",
    }
}

/// How many potions a run's belt holds (a rule, not tuning: the HUD and the
/// camp have a place for each).
pub const BELT_SLOTS: usize = 3;

/// What a potion does for the run it is worn in.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PotionEffect {
    /// Once, as health falls under `below` of its maximum: heals `share` of
    /// the maximum.
    Heal { share: f32, below: f32 },
    /// Soaks up the run's first blows, worth `share` of maximum health.
    Shield { share: f32 },
    /// The hero walks `1 + bonus` times as fast.
    Swift { bonus: f32 },
    /// The hero's own blows deal `1 + bonus` times their damage.
    Fury { bonus: f32 },
    /// The hero's magnet reaches `1 + bonus` times as far.
    Lodestone { bonus: f32 },
}

impl PotionEffect {
    fn validate(&self, name: &str) -> Result<(), TuningError> {
        match *self {
            PotionEffect::Heal { share, below } => {
                check_numbers(name, &[("share", share, true), ("below", below, true)])
            }
            PotionEffect::Shield { share } => check_numbers(name, &[("share", share, true)]),
            PotionEffect::Swift { bonus }
            | PotionEffect::Fury { bonus }
            | PotionEffect::Lodestone { bonus } => check_numbers(name, &[("bonus", bonus, true)]),
        }
    }
}

/// One potion's numbers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PotionSpec {
    pub potion: PotionId,
    /// Its price in gold.
    pub price: u64,
    pub effect: PotionEffect,
}

/// Every potion's numbers, as read from `assets/data/potions.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PotionTable {
    pub potions: Vec<PotionSpec>,
    /// The most of one kind the satchel holds.
    pub stack_cap: u16,
}

/// The shipped potions file, embedded in every build.
pub const SHIPPED_POTIONS: &str = include_str!("../../../assets/data/potions.ron");

impl Default for PotionTable {
    fn default() -> Self {
        Self::shipped()
    }
}

impl PotionTable {
    /// The potions every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_POTIONS).unwrap_or_else(|error| panic!("assets/data/potions.ron: {error}"))
    }

    /// Reads and validates a potions file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let table: PotionTable = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        table.validate()?;
        Ok(table)
    }

    /// Checks every potion is listed once with a price and sensible numbers.
    pub fn validate(&self) -> Result<(), TuningError> {
        for &potion in PotionId::ALL {
            let count = self.potions.iter().filter(|spec| spec.potion == potion).count();
            if count != 1 {
                return Err(TuningError(format!("potions: {potion:?} must appear once, found {count}")));
            }
        }
        for spec in &self.potions {
            let name = format!("{:?}", spec.potion);
            if spec.price == 0 {
                return Err(TuningError(format!("{name}: price must be above 0")));
            }
            spec.effect.validate(&name)?;
        }
        if self.stack_cap == 0 {
            return Err(TuningError("potions: stack_cap must be 1 or more".to_owned()));
        }
        Ok(())
    }

    /// `potion`'s numbers.
    pub fn spec(&self, potion: PotionId) -> &PotionSpec {
        self.potions.iter().find(|spec| spec.potion == potion).expect("validated: every potion")
    }

    pub fn price(&self, potion: PotionId) -> u64 {
        self.spec(potion).price
    }
}

/// The potions a run wears, one a slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Belt(pub [Option<PotionId>; BELT_SLOTS]);

impl Belt {
    /// A belt with `potions` in its first slots (at most [`BELT_SLOTS`]).
    pub fn of(potions: impl IntoIterator<Item = PotionId>) -> Belt {
        let mut belt = Belt::default();
        for (slot, potion) in belt.0.iter_mut().zip(potions) {
            *slot = Some(potion);
        }
        belt
    }

    pub fn get(&self, slot: usize) -> Option<PotionId> {
        self.0.get(slot).copied().flatten()
    }

    /// The potions in it, in slot order.
    pub fn potions(&self) -> impl Iterator<Item = PotionId> + '_ {
        self.0.iter().flatten().copied()
    }

    /// How many slots hold `potion`.
    pub fn count(&self, potion: PotionId) -> u16 {
        self.potions().filter(|&each| each == potion).count() as u16
    }

    pub fn is_empty(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }

    /// Empties `slot` and gives what it held.
    pub fn take(&mut self, slot: usize) -> Option<PotionId> {
        self.0.get_mut(slot).and_then(Option::take)
    }
}

/// The potions bought and not yet used, and the belt picked for the next
/// runs. Saved as `potions=<slug>:<n>,...` and `belt=<slug>,<slug>,` (an
/// empty slot is an empty name).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Satchel {
    counts: BTreeMap<PotionId, u16>,
    /// The belt as the player set it: a slot may name a potion that has
    /// since run out ([`Satchel::run_belt`] leaves it out).
    pub belt: Belt,
    /// `slug:n` entries a newer build wrote, written back unchanged.
    unknown: Vec<String>,
}

/// Why a potion could not be bought.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuyError {
    /// The satchel holds the most of it already.
    Full,
    /// The wallet is short of the price.
    Short { price: u64 },
}

impl Satchel {
    /// How many of `potion` are held.
    pub fn count(&self, potion: PotionId) -> u16 {
        self.counts.get(&potion).copied().unwrap_or(0)
    }

    /// Every potion held, with its count.
    pub fn held(&self) -> impl Iterator<Item = (PotionId, u16)> + '_ {
        self.counts.iter().map(|(&potion, &count)| (potion, count)).filter(|&(_, count)| count > 0)
    }

    /// Adds one `potion`, up to `cap`. False if the satchel was full of it.
    pub fn add(&mut self, potion: PotionId, cap: u16) -> bool {
        let count = self.counts.entry(potion).or_default();
        if *count >= cap {
            return false;
        }
        *count += 1;
        true
    }

    /// Buys one `potion` out of `gold`.
    pub fn buy(&mut self, potion: PotionId, table: &PotionTable, gold: &mut u64) -> Result<(), BuyError> {
        let price = table.price(potion);
        if self.count(potion) >= table.stack_cap {
            return Err(BuyError::Full);
        }
        if *gold < price {
            return Err(BuyError::Short { price });
        }
        *gold -= price;
        self.add(potion, table.stack_cap);
        Ok(())
    }

    /// Takes one `potion` out (a run used it). False if none was held.
    pub fn spend(&mut self, potion: PotionId) -> bool {
        match self.counts.get_mut(&potion) {
            Some(count) if *count > 0 => {
                *count -= 1;
                if *count == 0 {
                    self.counts.remove(&potion);
                }
                true
            }
            _ => false,
        }
    }

    /// Puts `potion` in belt `slot` (or empties it). False, and nothing
    /// changed, for a slot past the belt.
    pub fn set_belt(&mut self, slot: usize, potion: Option<PotionId>) -> bool {
        match self.belt.0.get_mut(slot) {
            Some(held) => {
                *held = potion;
                true
            }
            None => false,
        }
    }

    /// The belt a run starts with: each slot of the set belt whose potion
    /// the satchel still holds (a kind in two slots needs two of it).
    pub fn run_belt(&self) -> Belt {
        let mut left = self.counts.clone();
        let mut belt = Belt::default();
        for (slot, potion) in self.belt.0.iter().enumerate() {
            let Some(potion) = *potion else { continue };
            if let Some(count) = left.get_mut(&potion).filter(|count| **count > 0) {
                *count -= 1;
                belt.0[slot] = Some(potion);
            }
        }
        belt
    }

    /// The next choice for belt `slot` when it is pressed: empty, then each
    /// potion with one held that no other slot already needs, in order.
    pub fn next_for_slot(&self, slot: usize) -> Option<PotionId> {
        let current = self.belt.get(slot);
        let mut others = self.belt;
        others.take(slot);
        let free = |potion: PotionId| self.count(potion) > others.count(potion);
        let start =
            current.and_then(|now| PotionId::ALL.iter().position(|&p| p == now)).map_or(0, |at| at + 1);
        PotionId::ALL[start..].iter().copied().find(|&potion| free(potion))
    }

    /// The save lines (none for an empty satchel and belt).
    pub fn to_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        let held: Vec<String> = self
            .held()
            .map(|(potion, count)| format!("{}:{count}", potion.slug()))
            .chain(self.unknown.iter().cloned())
            .collect();
        if !held.is_empty() {
            lines.push(format!("potions={}", held.join(",")));
        }
        if !self.belt.is_empty() {
            let slots: Vec<&str> = self.belt.0.iter().map(|slot| slot.map_or("", PotionId::slug)).collect();
            lines.push(format!("belt={}", slots.join(",")));
        }
        lines
    }

    /// Reads one saved line; false if `key` is not the satchel's.
    pub fn read(&mut self, key: &str, value: &str) -> bool {
        match key {
            "potions" => {
                for entry in value.split(',').map(str::trim).filter(|entry| !entry.is_empty()) {
                    let Some((slug, count)) = entry.split_once(':') else { continue };
                    let Ok(count) = count.trim().parse::<u16>() else { continue };
                    match PotionId::from_slug(slug) {
                        Some(potion) if count > 0 => _ = self.counts.insert(potion, count),
                        Some(_) => {}
                        None if slug.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') => {
                            self.unknown.push(format!("{}:{count}", slug.trim()))
                        }
                        None => {}
                    }
                }
                true
            }
            "belt" => {
                for (slot, slug) in value.split(',').take(BELT_SLOTS).enumerate() {
                    self.belt.0[slot] = PotionId::from_slug(slug);
                }
                true
            }
            _ => false,
        }
    }
}

/// What the potions in a run's belt do for it, from its start to its end.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BeltEffects {
    /// The Healing Draughts not yet drunk, the share of maximum health one
    /// heals and the share of health that calls for it.
    pub heals: u8,
    pub heal: f32,
    pub heal_below: f32,
    /// Health the Ember Shield still soaks up.
    pub shield: f32,
    /// How much faster the hero walks, harder their own blows land and
    /// farther their magnet reaches (0: no change).
    pub swift: f32,
    pub fury: f32,
    pub magnet: f32,
}

impl BeltEffects {
    /// What `belt` does for a hero with `max_health`. Two of a kind add up.
    pub fn of(belt: &Belt, table: &PotionTable, max_health: f32) -> BeltEffects {
        let mut effects = BeltEffects::default();
        for potion in belt.potions() {
            match table.spec(potion).effect {
                PotionEffect::Heal { share, below } => {
                    effects.heals += 1;
                    effects.heal = share;
                    effects.heal_below = below;
                }
                PotionEffect::Shield { share } => effects.shield += share * max_health,
                PotionEffect::Swift { bonus } => effects.swift += bonus,
                PotionEffect::Fury { bonus } => effects.fury += bonus,
                PotionEffect::Lodestone { bonus } => effects.magnet += bonus,
            }
        }
        effects
    }

    /// Drinks a Healing Draught if one is left and a living hero with
    /// `fraction` of their health needs it: the share of their maximum health,
    /// as it is now, that it heals.
    pub fn sip(&mut self, fraction: f32) -> Option<f32> {
        if self.heals == 0 || fraction <= 0.0 || fraction >= self.heal_below {
            return None;
        }
        self.heals -= 1;
        Some(self.heal)
    }

    /// A blow of `amount` on the hero: the shield soaks up what it can and
    /// gives what still gets through.
    pub fn absorb(&mut self, amount: f32) -> f32 {
        let soaked = self.shield.min(amount.max(0.0));
        self.shield -= soaked;
        amount - soaked
    }

    /// Whether the potion in `slot` of `belt` still has something to give: a
    /// draught drunk or a shield broken has not, the rest last the run.
    pub fn working(&self, belt: &Belt, slot: usize) -> bool {
        match belt.get(slot) {
            None => false,
            Some(PotionId::HealingDraught) => {
                let before = Belt::of(belt.0[..slot].iter().flatten().copied());
                before.count(PotionId::HealingDraught) < u16::from(self.heals)
            }
            Some(PotionId::EmberShield) => self.shield > 0.0,
            Some(_) => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_potions_load_and_cost_gold() {
        let table = PotionTable::shipped();
        assert_eq!(table.potions.len(), PotionId::ALL.len());
        for &potion in PotionId::ALL {
            assert!((50..=200).contains(&table.price(potion)), "{potion:?}");
        }
        assert!(table.stack_cap >= 3);
    }

    #[test]
    fn a_bad_table_is_refused() {
        let missing = SHIPPED_POTIONS.replacen("potion: FuryFlask", "potion: SwiftfootTonic", 1);
        assert!(PotionTable::from_ron(&missing).unwrap_err().0.contains("must appear once"));
        let negative = SHIPPED_POTIONS.replacen("bonus: 0.1", "bonus: -0.1", 1);
        assert!(PotionTable::from_ron(&negative).is_err());
    }

    #[test]
    fn buying_spends_gold_up_to_the_cap() {
        let table = PotionTable { stack_cap: 2, ..PotionTable::shipped() };
        let price = table.price(PotionId::FuryFlask);
        let mut satchel = Satchel::default();
        let mut gold = price * 3;
        assert_eq!(satchel.buy(PotionId::FuryFlask, &table, &mut gold), Ok(()));
        assert_eq!(satchel.buy(PotionId::FuryFlask, &table, &mut gold), Ok(()));
        assert_eq!(satchel.buy(PotionId::FuryFlask, &table, &mut gold), Err(BuyError::Full));
        assert_eq!((satchel.count(PotionId::FuryFlask), gold), (2, price));
        let mut broke = 0;
        assert_eq!(
            satchel.buy(PotionId::HealingDraught, &table, &mut broke),
            Err(BuyError::Short { price: table.price(PotionId::HealingDraught) })
        );
        assert_eq!(satchel.count(PotionId::HealingDraught), 0);
    }

    #[test]
    fn a_run_belt_only_holds_potions_the_satchel_has() {
        let mut satchel = Satchel::default();
        satchel.add(PotionId::HealingDraught, 9);
        satchel.add(PotionId::FuryFlask, 9);
        satchel.belt =
            Belt([Some(PotionId::HealingDraught), Some(PotionId::HealingDraught), Some(PotionId::FuryFlask)]);
        assert_eq!(
            satchel.run_belt(),
            Belt([Some(PotionId::HealingDraught), None, Some(PotionId::FuryFlask)])
        );
        assert!(satchel.spend(PotionId::FuryFlask));
        assert!(!satchel.spend(PotionId::FuryFlask), "none left");
        assert_eq!(satchel.run_belt(), Belt([Some(PotionId::HealingDraught), None, None]));
    }

    #[test]
    fn pressing_a_belt_slot_steps_through_free_potions() {
        let mut satchel = Satchel::default();
        satchel.add(PotionId::EmberShield, 9);
        satchel.add(PotionId::LodestoneDust, 9);
        assert_eq!(satchel.next_for_slot(0), Some(PotionId::EmberShield));
        satchel.set_belt(0, Some(PotionId::EmberShield));
        assert_eq!(satchel.next_for_slot(0), Some(PotionId::LodestoneDust));
        assert_eq!(satchel.next_for_slot(1), Some(PotionId::LodestoneDust), "the only shield is taken");
        satchel.set_belt(0, Some(PotionId::LodestoneDust));
        assert_eq!(satchel.next_for_slot(0), None, "then empty again");
        assert!(!satchel.set_belt(BELT_SLOTS, None));
    }

    #[test]
    fn the_satchel_round_trips_through_its_lines() {
        let mut satchel = Satchel::default();
        satchel.add(PotionId::SwiftfootTonic, 9);
        satchel.add(PotionId::SwiftfootTonic, 9);
        satchel.add(PotionId::LodestoneDust, 9);
        satchel.set_belt(1, Some(PotionId::SwiftfootTonic));
        let mut read = Satchel::default();
        for line in satchel.to_lines() {
            let (key, value) = line.split_once('=').unwrap();
            assert!(read.read(key, value));
        }
        assert_eq!(read, satchel);
        assert_eq!(read.belt, Belt([None, Some(PotionId::SwiftfootTonic), None]));
        assert!(Satchel::default().to_lines().is_empty());

        let mut newer = Satchel::default();
        newer.read("potions", "fury_flask:2,dragon_tears:4, junk ,healing_draught:x");
        assert_eq!(newer.count(PotionId::FuryFlask), 2);
        assert_eq!(newer.to_lines(), ["potions=fury_flask:2,dragon_tears:4"], "a newer potion is kept");
    }

    #[test]
    fn a_belt_works_for_the_whole_run_and_two_of_a_kind_add_up() {
        let table = PotionTable::shipped();
        let PotionEffect::Fury { bonus } = table.spec(PotionId::FuryFlask).effect else { panic!("fury") };
        let one = BeltEffects::of(&Belt::of([PotionId::FuryFlask]), &table, 100.0);
        assert_eq!((one.fury, one.swift, one.magnet, one.heals), (bonus, 0.0, 0.0, 0));
        let belt = Belt::of([PotionId::FuryFlask, PotionId::LodestoneDust, PotionId::FuryFlask]);
        let two = BeltEffects::of(&belt, &table, 100.0);
        assert_eq!(two.fury, bonus * 2.0);
        assert!(two.magnet > 0.0);
        assert!((0..BELT_SLOTS).all(|slot| two.working(&belt, slot)));
        assert_eq!(BeltEffects::of(&Belt::default(), &table, 100.0), BeltEffects::default());
    }

    #[test]
    fn a_draught_is_drunk_by_itself_when_health_runs_low() {
        let table = PotionTable::shipped();
        let belt = Belt::of([PotionId::HealingDraught, PotionId::SwiftfootTonic, PotionId::HealingDraught]);
        let mut effects = BeltEffects::of(&belt, &table, 200.0);
        let low = effects.heal_below;
        assert_eq!(effects.sip(low + 0.01), None, "not yet");
        assert_eq!(effects.sip(0.0), None, "the fallen drink nothing");
        let PotionEffect::Heal { share, .. } = table.spec(PotionId::HealingDraught).effect else {
            panic!("heal")
        };
        assert_eq!(effects.sip(low - 0.01), Some(share));
        assert_eq!([0, 1, 2].map(|slot| effects.working(&belt, slot)), [true, true, false], "one is left");
        assert!(effects.sip(low - 0.01).is_some());
        assert_eq!(effects.sip(low - 0.01), None, "both drunk");
        assert!(!effects.working(&belt, 0));
    }

    #[test]
    fn the_shield_soaks_the_first_blows_until_spent() {
        let table = PotionTable::shipped();
        let belt = Belt::of([PotionId::EmberShield]);
        let mut effects = BeltEffects::of(&belt, &table, 100.0);
        let soak = effects.shield;
        assert!(soak > 0.0 && effects.working(&belt, 0));
        assert_eq!(effects.absorb(soak / 2.0), 0.0);
        assert_eq!(effects.absorb(soak), soak / 2.0, "what is left gets through");
        assert!(!effects.working(&belt, 0), "spent");
        assert_eq!(effects.absorb(5.0), 5.0);
    }
}
