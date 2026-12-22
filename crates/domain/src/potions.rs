//! Potions context (#421): one-run consumables bought with gold.
//!
//! Bought potions sit in the profile's [`Satchel`]. Before a run the player
//! puts up to [`BELT_SLOTS`] of them in the [`Belt`]; only those can be
//! drunk in that run, one per slot. A potion drunk is gone from the satchel;
//! the rest stay there, so nothing is lost when a run ends.
//!
//! What each potion does, what it costs and how often one can be drunk are
//! data: [`PotionTable`] is read from `assets/data/potions.ron`, which every
//! build embeds. A drunk potion's lasting effect is kept in
//! [`ActiveEffects`], timed on the run's own clock (`RunStats::elapsed`),
//! never the app's.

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

/// How many potions a run's belt holds (a rule, not tuning: the HUD has a
/// button and a key for each).
pub const BELT_SLOTS: usize = 3;

/// What a potion does when drunk.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PotionEffect {
    /// Heals this share of the hero's maximum health at once.
    Heal { share: f32 },
    /// Soaks up the next blows worth this share of maximum health, for
    /// `seconds` at most.
    Shield { share: f32, seconds: f32 },
    /// The hero walks `factor` times as fast for `seconds`.
    Swift { factor: f32, seconds: f32 },
    /// The hero's own blows deal `factor` times their damage for `seconds`.
    Fury { factor: f32, seconds: f32 },
    /// The hero's magnet reaches `radius` world units for `seconds`: every
    /// orb and pickup on screen flies to them.
    Lodestone { radius: f32, seconds: f32 },
}

impl PotionEffect {
    /// How long it lasts; 0 for one that acts at once.
    pub fn seconds(&self) -> f32 {
        match *self {
            PotionEffect::Heal { .. } => 0.0,
            PotionEffect::Shield { seconds, .. }
            | PotionEffect::Swift { seconds, .. }
            | PotionEffect::Fury { seconds, .. }
            | PotionEffect::Lodestone { seconds, .. } => seconds,
        }
    }

    fn validate(&self, name: &str) -> Result<(), TuningError> {
        match *self {
            PotionEffect::Heal { share } => check_numbers(name, &[("share", share, true)]),
            PotionEffect::Shield { share, seconds } => {
                check_numbers(name, &[("share", share, true), ("seconds", seconds, true)])
            }
            PotionEffect::Swift { factor, seconds } | PotionEffect::Fury { factor, seconds } => {
                check_numbers(name, &[("factor", factor, true), ("seconds", seconds, true)])
            }
            PotionEffect::Lodestone { radius, seconds } => {
                check_numbers(name, &[("radius", radius, true), ("seconds", seconds, true)])
            }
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
    /// Seconds of run time after drinking before the next potion can be drunk.
    pub cooldown: f32,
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
        check_numbers("potions", &[("cooldown", self.cooldown, false)])
    }

    /// `potion`'s numbers.
    pub fn spec(&self, potion: PotionId) -> &PotionSpec {
        self.potions.iter().find(|spec| spec.potion == potion).expect("validated: every potion")
    }

    pub fn price(&self, potion: PotionId) -> u64 {
        self.spec(potion).price
    }
}

/// The potions a run may drink, one a slot.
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

/// The potions bought and not yet drunk, and the belt picked for the next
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

    /// Takes one `potion` out (it was drunk). False if none was held.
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

/// What the potions drunk this run are doing now. Times are run seconds
/// (`RunStats::elapsed`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ActiveEffects {
    /// Run time when the next potion may be drunk.
    pub ready_at: f32,
    /// Health the Ember Shield still soaks up, until `shield_until`.
    pub shield: f32,
    pub shield_until: f32,
    pub swift: f32,
    pub swift_until: f32,
    pub fury: f32,
    pub fury_until: f32,
    pub magnet: f32,
    pub magnet_until: f32,
}

impl ActiveEffects {
    /// Whether a potion can be drunk at run time `now`.
    pub fn ready(&self, now: f32) -> bool {
        now >= self.ready_at
    }

    /// Seconds until the next potion can be drunk (0 when ready).
    pub fn cooldown_left(&self, now: f32) -> f32 {
        (self.ready_at - now).max(0.0)
    }

    /// Drinks `potion` at run time `now` for a hero with `max_health`, and
    /// gives the health it heals at once (0 for the lasting ones). The
    /// caller checks [`ActiveEffects::ready`] first.
    pub fn drink(&mut self, potion: PotionId, table: &PotionTable, now: f32, max_health: f32) -> f32 {
        self.ready_at = now + table.cooldown;
        match table.spec(potion).effect {
            PotionEffect::Heal { share } => return share * max_health,
            PotionEffect::Shield { share, seconds } => {
                self.shield = share * max_health;
                self.shield_until = now + seconds;
            }
            PotionEffect::Swift { factor, seconds } => {
                self.swift = factor;
                self.swift_until = now + seconds;
            }
            PotionEffect::Fury { factor, seconds } => {
                self.fury = factor;
                self.fury_until = now + seconds;
            }
            PotionEffect::Lodestone { radius, seconds } => {
                self.magnet = radius;
                self.magnet_until = now + seconds;
            }
        }
        0.0
    }

    /// How much faster the hero walks at `now` (1: no change).
    pub fn speed_factor(&self, now: f32) -> f32 {
        if now < self.swift_until { self.swift } else { 1.0 }
    }

    /// How much harder the hero's own blows land at `now` (1: no change).
    pub fn damage_factor(&self, now: f32) -> f32 {
        if now < self.fury_until { self.fury } else { 1.0 }
    }

    /// How far the Lodestone's pull reaches at `now` (0: not at all).
    pub fn magnet_radius(&self, now: f32) -> f32 {
        if now < self.magnet_until { self.magnet } else { 0.0 }
    }

    /// The shield's health left at `now`.
    pub fn shield_left(&self, now: f32) -> f32 {
        if now < self.shield_until { self.shield } else { 0.0 }
    }

    /// A blow of `amount` on the hero at `now`: the shield soaks up what it
    /// can and gives what still gets through.
    pub fn absorb(&mut self, amount: f32, now: f32) -> f32 {
        let soaked = self.shield_left(now).min(amount.max(0.0));
        self.shield = (self.shield - soaked).max(0.0);
        amount - soaked
    }

    /// Seconds left on `potion`'s lasting effect at `now` (0 for none).
    pub fn left(&self, potion: PotionId, now: f32) -> f32 {
        let until = match potion {
            PotionId::HealingDraught => return 0.0,
            PotionId::EmberShield if self.shield <= 0.0 => return 0.0,
            PotionId::EmberShield => self.shield_until,
            PotionId::SwiftfootTonic => self.swift_until,
            PotionId::FuryFlask => self.fury_until,
            PotionId::LodestoneDust => self.magnet_until,
        };
        (until - now).max(0.0)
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
        let negative = SHIPPED_POTIONS.replacen("cooldown: 3.0", "cooldown: -3.0", 1);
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
    fn effects_last_on_the_run_clock() {
        let table = PotionTable::shipped();
        let mut effects = ActiveEffects::default();
        assert!(effects.ready(0.0));
        let healed = effects.drink(PotionId::HealingDraught, &table, 10.0, 100.0);
        assert!(healed > 0.0);
        assert!(!effects.ready(10.0 + table.cooldown / 2.0));
        assert!(effects.ready(10.0 + table.cooldown));

        effects.drink(PotionId::FuryFlask, &table, 20.0, 100.0);
        let PotionEffect::Fury { factor, seconds } = table.spec(PotionId::FuryFlask).effect else {
            panic!("fury")
        };
        assert_eq!(effects.damage_factor(20.0), factor);
        assert_eq!(effects.damage_factor(20.0 + seconds), 1.0, "worn off");
        assert_eq!(effects.left(PotionId::FuryFlask, 21.0), seconds - 1.0);
        assert_eq!(effects.speed_factor(21.0), 1.0, "only what was drunk");
    }

    #[test]
    fn the_shield_soaks_blows_until_spent() {
        let table = PotionTable::shipped();
        let mut effects = ActiveEffects::default();
        effects.drink(PotionId::EmberShield, &table, 0.0, 100.0);
        let soak = effects.shield_left(0.0);
        assert!(soak > 0.0);
        assert_eq!(effects.absorb(soak / 2.0, 1.0), 0.0);
        assert_eq!(effects.absorb(soak, 1.0), soak / 2.0, "what is left gets through");
        assert_eq!(effects.left(PotionId::EmberShield, 1.0), 0.0, "spent");
        let mut late = ActiveEffects::default();
        late.drink(PotionId::EmberShield, &table, 0.0, 100.0);
        assert_eq!(late.absorb(5.0, 1000.0), 5.0, "worn off");
    }
}
