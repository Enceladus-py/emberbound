//! Synergies: sets of kuts (boons) that, held together, awaken more than
//! the sum of their parts. A synergy awakens the moment the hero holds all
//! of its kuts (each as many times as it asks) and stays awake for the rest
//! of the run. When it awakens, its effects change the hero's stats once,
//! in the boons' [`Effect`] form; some of those effects are powers, stats
//! of their own (the last block of [`Stat`](crate::boons::Stat)) that turn
//! on a mechanic of their own in `combat`.
//!
//! The sets and what they grant are data: [`SynergyTable`] is read from
//! `assets/data/synergies.ron`, which every build embeds. A synergy's name
//! and description stay in the lexicon.
//!
//! The synergies' effects always lie on top of the kuts: the stats they
//! change are kept as the kuts left them ([`Layer`]), and every kut taken
//! ([`SynergyTable::take`]) changes those, then the awake synergies' effects
//! are laid on again, in [`Synergy::ALL`] order. A rebuild (a reload mid-run)
//! lays them on last too, so it gives the stats play gave.

use serde::{Deserialize, Serialize};

use crate::boons::{Boon, BoonSet, BoonTable, Effect, Lean, Stat};
use crate::progression::HeroStats;
use crate::tuning::{TuningError, check_numbers};

/// A set of kuts that awakens something new.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Synergy {
    /// Fleetfoot, Wingbeat and Ember Wake: a blast where each dash ends.
    CometTrail,
    /// Keen Eye and Sanguine Edge: critical hits arc to a nearby foe.
    Bloodmoon,
    /// Ember Heart, Stoked Flame and Twin Flame: a fiercer dragon.
    Dragonstorm,
    /// Thornhide and Scalemail: thorns doubled, and a thorn burst when hit.
    BrambleFortress,
    /// Phoenix Feather and Kindling: one more rebirth.
    PyreReborn,
    /// Lodestone and Ember Tithe: embers from much further, worth more.
    EmberHarvest,
    /// Wildfire and Molten Heart: corpses burst more often, and hotter.
    WildfireCrown,
    /// Crescent Wave and Long Reach (twice): waves more often, and wider.
    Tidebreaker,
    /// Hearthkeeper and Alazar's Vigor: hearts heal more, and more health.
    HearthAndHome,
    /// Last Stand and Fervor: much faster attacks at low health.
    LastLight,
}

impl Synergy {
    pub const ALL: [Synergy; 10] = [
        Synergy::CometTrail,
        Synergy::Bloodmoon,
        Synergy::Dragonstorm,
        Synergy::BrambleFortress,
        Synergy::PyreReborn,
        Synergy::EmberHarvest,
        Synergy::WildfireCrown,
        Synergy::Tidebreaker,
        Synergy::HearthAndHome,
        Synergy::LastLight,
    ];

    /// Its stable name: the variant in snake case (`CometTrail` is
    /// `comet_trail`), as analytics and the `sim` dump write it.
    pub fn slug(self) -> String {
        crate::analytics::snake_slug(&self)
    }
}

/// The synergies awake in a run: a set, kept in [`HeroStats`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Awakened(u32);

impl Awakened {
    /// No synergy awake.
    pub const NONE: Awakened = Awakened(0);

    pub fn contains(self, synergy: Synergy) -> bool {
        self.0 & (1 << synergy as u32) != 0
    }

    fn insert(&mut self, synergy: Synergy) {
        self.0 |= 1 << synergy as u32;
    }

    /// The synergies awake, in [`Synergy::ALL`] order.
    pub fn iter(self) -> impl Iterator<Item = Synergy> {
        Synergy::ALL.into_iter().filter(move |synergy| self.contains(*synergy))
    }

    pub fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// The stats the awake synergies' effects change, as the kuts (and the
/// starting stats) left them, before those effects: kept in [`HeroStats`],
/// so a kut taken later changes what lies under the synergies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    /// Which stats lie under (bit `Stat as usize`).
    under: u64,
    /// Their values before the synergies, indexed by `Stat as usize`.
    values: [f32; Stat::ALL.len()],
}

// `Default` is derived only for arrays of up to 32 items, and there are more stats.
impl Default for Layer {
    fn default() -> Self {
        Self { under: 0, values: [0.0; Stat::ALL.len()] }
    }
}

impl Layer {
    fn holds(&self, stat: Stat) -> bool {
        self.under & (1u64 << stat as u32) != 0
    }

    fn keep(&mut self, stat: Stat, value: f32) {
        self.under |= 1u64 << stat as u32;
        self.values[stat as usize] = value;
    }
}

fn even() -> f32 {
    1.0
}

fn one() -> u8 {
    1
}

fn is_one(stacks: &u8) -> bool {
    *stacks == 1
}

/// One kut a synergy needs, and how many times it must have been taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Need {
    pub boon: Boon,
    /// Stacks held at least (1 when left out).
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub stacks: u8,
}

/// One synergy's set and what it grants.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SynergySpec {
    pub synergy: Synergy,
    /// Every kut it needs, each at least as many times as it says.
    pub needs: Vec<Need>,
    /// What it does to the hero's stats, once, when it awakens.
    pub effects: Vec<Effect>,
}

/// Every synergy's set and effects, as read from `assets/data/synergies.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SynergyTable {
    pub synergies: Vec<SynergySpec>,
    /// How many times as often an offer deals a kut that a begun synergy
    /// still lacks (1, or left out: as often as any other).
    #[serde(default = "even")]
    pub pull: f32,
    /// How far the powers reach and how hard they push (left out, the
    /// shipped numbers).
    #[serde(default)]
    pub powers: Powers,
}

/// The reach and push of the synergies' powers (the `powers` block of
/// `assets/data/synergies.ron`); how much damage each deals is the stat a
/// synergy grants. Left out, a field keeps the shipped number.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Powers {
    /// Comet Trail: the blast's radius where a special move ends (a foe's
    /// body radius is added), and its knockback.
    pub comet_radius: f32,
    pub comet_knockback: f32,
    /// Blood Moon: how far a critical hit arcs on to the nearest other foe,
    /// and the arc's knockback.
    pub arc_range: f32,
    pub arc_knockback: f32,
    /// Bramble Fortress: the radius thorns burst to when the hero is hurt
    /// (a foe's body radius is added), and their knockback.
    pub thorn_radius: f32,
    pub thorn_knockback: f32,
}

impl Default for Powers {
    fn default() -> Self {
        Self {
            comet_radius: 44.0,
            comet_knockback: 180.0,
            arc_range: 70.0,
            arc_knockback: 30.0,
            thorn_radius: 40.0,
            thorn_knockback: 140.0,
        }
    }
}

impl Powers {
    fn validate(&self) -> Result<(), TuningError> {
        let Powers { comet_radius, comet_knockback, arc_range, arc_knockback, thorn_radius, thorn_knockback } =
            *self;
        check_numbers(
            "powers",
            &[
                ("comet_radius", comet_radius, true),
                ("comet_knockback", comet_knockback, false),
                ("arc_range", arc_range, true),
                ("arc_knockback", arc_knockback, false),
                ("thorn_radius", thorn_radius, true),
                ("thorn_knockback", thorn_knockback, false),
            ],
        )
    }
}

/// The shipped synergies file, embedded in every build.
pub const SHIPPED_SYNERGIES: &str = include_str!("../../../assets/data/synergies.ron");

impl Default for SynergyTable {
    fn default() -> Self {
        Self::shipped()
    }
}

/// How many of a synergy's kuts a candidate kut still leaves to find, when
/// it brings the synergy closer without completing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Closer {
    pub synergy: Synergy,
    /// Kuts (counting each stack) still missing once the candidate is taken.
    pub missing: u32,
}

impl SynergyTable {
    /// The synergies every build ships with. Its tests make sure they load.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_SYNERGIES).unwrap_or_else(|error| panic!("assets/data/synergies.ron: {error}"))
    }

    /// Reads and validates a synergies file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let table: SynergyTable = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        table.validate()?;
        Ok(table)
    }

    /// Checks every synergy is present once, needs two kuts or more (each
    /// once, at least once) and has valid effects.
    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        for synergy in Synergy::ALL {
            let count = self.synergies.iter().filter(|spec| spec.synergy == synergy).count();
            if count != 1 {
                return fail(format!("synergies: {synergy:?} must appear once, found {count}"));
            }
        }
        for spec in &self.synergies {
            let name = format!("{:?}", spec.synergy);
            if spec.needs.len() < 2 {
                return fail(format!("{name}: needs at least two kuts, found {}", spec.needs.len()));
            }
            for (index, need) in spec.needs.iter().enumerate() {
                if need.stacks == 0 {
                    return fail(format!("{name}: {:?} stacks must be at least 1", need.boon));
                }
                if spec.needs[..index].iter().any(|earlier| earlier.boon == need.boon) {
                    return fail(format!("{name}: {:?} is needed twice", need.boon));
                }
            }
            if spec.effects.is_empty() {
                return fail(format!("{name}: needs at least one effect"));
            }
            for effect in &spec.effects {
                effect.validate(&name)?;
            }
        }
        check_numbers("synergies", &[("pull", self.pull, true)])?;
        self.powers.validate()
    }

    /// `synergy`'s set and effects.
    pub fn spec(&self, synergy: Synergy) -> &SynergySpec {
        self.synergies.iter().find(|spec| spec.synergy == synergy).expect("validated: every synergy")
    }

    /// Whether kuts held as `held` says (how many times each was taken)
    /// complete `synergy`.
    pub fn is_complete(&self, synergy: Synergy, held: impl Fn(Boon) -> u8) -> bool {
        self.spec(synergy).needs.iter().all(|need| held(need.boon) >= need.stacks)
    }

    /// Every synergy that kuts held as `held` says complete, in
    /// [`Synergy::ALL`] order.
    pub fn active(&self, held: impl Fn(Boon) -> u8) -> Vec<Synergy> {
        Synergy::ALL.into_iter().filter(|synergy| self.is_complete(*synergy, &held)).collect()
    }

    /// The synergies that taking `candidate` once more would complete: not
    /// complete with the kuts `held`, complete with it.
    pub fn completed_by(&self, held: impl Fn(Boon) -> u8, candidate: Boon) -> Vec<Synergy> {
        let with = |boon: Boon| held(boon).saturating_add(u8::from(boon == candidate));
        Synergy::ALL
            .into_iter()
            .filter(|synergy| !self.is_complete(*synergy, &held) && self.is_complete(*synergy, with))
            .collect()
    }

    /// The synergies that taking `candidate` once more brings closer
    /// without completing, and only those already begun (some other kut of
    /// theirs held), so a first kut does not hint at every set it is in.
    pub fn brought_closer(&self, held: impl Fn(Boon) -> u8, candidate: Boon) -> Vec<Closer> {
        let with = |boon: Boon| held(boon).saturating_add(u8::from(boon == candidate));
        let missing = |spec: &SynergySpec, held: &dyn Fn(Boon) -> u8| -> u32 {
            spec.needs.iter().map(|need| u32::from(need.stacks.saturating_sub(held(need.boon)))).sum()
        };
        self.synergies_in_order()
            .filter_map(|spec| {
                let before = missing(spec, &held);
                let after = missing(spec, &with);
                let begun = spec.needs.iter().any(|need| need.boon != candidate && held(need.boon) > 0);
                (after > 0 && after < before && begun)
                    .then_some(Closer { synergy: spec.synergy, missing: after })
            })
            .collect()
    }

    /// What an offer leans to: the kuts still missing from every synergy
    /// begun with the kuts `held`, so a build that found its first piece
    /// tends to find the rest.
    pub fn lean(&self, held: impl Fn(Boon) -> u8) -> Lean {
        let to = self
            .synergies_in_order()
            .filter(|spec| spec.needs.iter().any(|need| held(need.boon) > 0))
            .flat_map(|spec| &spec.needs)
            .filter(|need| held(need.boon) < need.stacks)
            .fold(BoonSet::EMPTY, |set, need| set.with(need.boon));
        Lean { to, times: self.pull }
    }

    fn synergies_in_order(&self) -> impl Iterator<Item = &SynergySpec> {
        Synergy::ALL.into_iter().map(|synergy| self.spec(synergy))
    }

    /// Takes `boon` once more: it changes the stats under the awake
    /// synergies' effects, then those (and any synergy it completes) are
    /// laid on again. Returns the synergies it awakened. Play takes every
    /// kut this way, so a kut taken after a synergy gives what a rebuild
    /// gives.
    pub fn take(&self, stats: &mut HeroStats, boon: Boon, boons: &BoonTable) -> Vec<Synergy> {
        Self::lift(stats);
        stats.apply(boon, boons);
        self.awaken(stats)
    }

    /// Lays `effects` on the stats for good, `times` over, under the awake
    /// synergies' own: what a level without a kut gives (#554).
    pub fn boost(&self, stats: &mut HeroStats, effects: &[Effect], times: u32) {
        Self::lift(stats);
        for _ in 0..times {
            effects.iter().for_each(|effect| effect.apply(stats));
        }
        self.lay(stats);
    }

    /// Awakens every synergy the hero's kuts now complete that is not awake
    /// yet, in [`Synergy::ALL`] order, and lays every awake synergy's effects
    /// on the stats as the kuts left them. Returns those it awakened. Kuts
    /// are taken with [`SynergyTable::take`], which calls it.
    pub fn awaken(&self, stats: &mut HeroStats) -> Vec<Synergy> {
        Self::lift(stats);
        let woken: Vec<Synergy> = Synergy::ALL
            .into_iter()
            .filter(|synergy| {
                !stats.awakened.contains(*synergy) && self.is_complete(*synergy, |boon| stats.stacks(boon))
            })
            .collect();
        for &synergy in &woken {
            stats.awakened.insert(synergy);
        }
        self.lay(stats);
        woken
    }

    /// Takes the awake synergies' effects off: every stat they changed back
    /// to what the kuts left it.
    fn lift(stats: &mut HeroStats) {
        let layer = std::mem::take(&mut stats.layer);
        for stat in Stat::ALL {
            if layer.holds(stat) {
                stat.set(stats, layer.values[stat as usize]);
            }
        }
    }

    /// Keeps what the kuts left every stat the awake synergies change, then
    /// applies their effects, in [`Synergy::ALL`] order.
    fn lay(&self, stats: &mut HeroStats) {
        let mut layer = Layer::default();
        for synergy in stats.awakened.iter() {
            for effect in &self.spec(synergy).effects {
                if !layer.holds(effect.stat) {
                    layer.keep(effect.stat, effect.stat.get(stats));
                }
            }
        }
        for synergy in stats.awakened.iter() {
            for effect in &self.spec(synergy).effects {
                effect.apply(stats);
            }
        }
        stats.layer = layer;
    }

    /// `stats` rebuilt from other tuning data (a reload mid-run), as
    /// [`HeroStats::rebuilt`] does, then with every synergy the kuts
    /// complete awakened again, laid on after the kuts, in [`Synergy::ALL`]
    /// order, as play lays them.
    /// A synergy the new table no longer completes falls asleep.
    pub fn rebuild(&self, stats: &HeroStats, start: HeroStats, boons: &BoonTable) -> HeroStats {
        let mut rebuilt = stats.rebuilt(start, boons);
        rebuilt.awakened = Awakened::NONE;
        rebuilt.layer = Layer::default();
        self.awaken(&mut rebuilt);
        rebuilt
    }
}

impl HeroStats {
    /// The synergies awake this run.
    pub fn awakened(&self) -> Awakened {
        self.awakened
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boons::{Change, Stat};

    fn take(stats: &mut HeroStats, boon: Boon) -> Vec<Synergy> {
        SynergyTable::shipped().take(stats, boon, &BoonTable::shipped())
    }

    /// Nothing held, nothing leant to; one kut of a set held, its missing ones
    /// are dealt more often; the set whole, no more.
    #[test]
    fn an_offer_leans_to_what_a_begun_synergy_lacks() {
        let table = SynergyTable::shipped();
        assert!(table.pull > 1.0 && table.lean(|_| 0).to.is_empty());
        let begun = table.lean(|boon| u8::from(boon == Boon::Lodestone));
        assert_eq!(begun.to, BoonSet::EMPTY.with(Boon::EmberTithe));
        let whole = |boon| u8::from(matches!(boon, Boon::Lodestone | Boon::EmberTithe));
        assert!(table.lean(whole).to.is_empty());

        let boons = BoonTable::shipped();
        let dealt = |lean: Lean| {
            (0..600)
                .filter(|&seed| {
                    let (mut rng, stats) = (crate::ports::testing::TestRng(seed), HeroStats::default());
                    let pattern = crate::roster::WeaponPattern::Arc;
                    boons
                        .offer_excluding(3, &stats, pattern, 4, BoonSet::EMPTY, lean, &mut rng)
                        .contains(&Boon::EmberTithe)
                })
                .count()
        };
        let (plain, leant) = (dealt(Lean::NONE), dealt(begun));
        assert!(leant > plain * 2, "{plain} offers of 600 with it, leant to {leant}");
    }

    #[test]
    fn the_shipped_synergies_load_and_read_back() {
        let table = SynergyTable::shipped();
        assert_eq!(table.synergies.len(), Synergy::ALL.len());
        let text = ron::ser::to_string_pretty(&table, Default::default()).unwrap();
        assert_eq!(SynergyTable::from_ron(&text), Ok(table));
    }

    #[test]
    fn every_synergy_changes_the_hero_and_needs_kuts_that_exist() {
        let boons = BoonTable::shipped();
        let table = SynergyTable::shipped();
        for synergy in Synergy::ALL {
            let mut stats = HeroStats::default();
            for need in &table.spec(synergy).needs {
                // A set must be reachable: no more stacks than a kut allows.
                assert!(
                    boons.max_stacks(need.boon).is_none_or(|max| need.stacks <= max),
                    "{synergy:?} asks {need:?}"
                );
                for _ in 0..need.stacks {
                    stats.apply(need.boon, &boons);
                }
            }
            let before = stats;
            assert_eq!(table.awaken(&mut stats), vec![synergy], "{synergy:?} alone");
            assert_ne!(stats, before, "{synergy:?} had no effect");
            assert!(stats.awakened().contains(synergy));
        }
    }

    #[test]
    fn at_least_four_synergies_grant_a_power() {
        let powers = [Stat::DashBlast, Stat::CritArc, Stat::ThornBurst, Stat::LastLight];
        let table = SynergyTable::shipped();
        let granting: Vec<Synergy> = Synergy::ALL
            .into_iter()
            .filter(|synergy| table.spec(*synergy).effects.iter().any(|effect| powers.contains(&effect.stat)))
            .collect();
        assert!(granting.len() >= 4, "{granting:?}");
        for power in powers {
            assert_eq!(power.get(&HeroStats::default()), 0.0, "{power:?} is off for a fresh hero");
        }
    }

    #[test]
    fn a_synergy_awakens_once_when_its_last_kut_is_taken() {
        let mut stats = HeroStats::default();
        assert!(take(&mut stats, Boon::Fleetfoot).is_empty());
        assert!(take(&mut stats, Boon::Wingbeat).is_empty());
        assert_eq!(stats.dash_blast, 0.0);
        assert_eq!(take(&mut stats, Boon::EmberWake), vec![Synergy::CometTrail]);
        let blast = stats.dash_blast;
        assert!(blast > 0.0);
        // Taking more of its kuts neither wakes it again nor adds again.
        assert!(take(&mut stats, Boon::Fleetfoot).is_empty());
        assert!(take(&mut stats, Boon::EmberWake).is_empty());
        assert_eq!(stats.dash_blast, blast);
        assert_eq!(stats.awakened().iter().collect::<Vec<_>>(), vec![Synergy::CometTrail]);
        assert_eq!(stats.awakened().len(), 1);
    }

    #[test]
    fn a_set_that_asks_for_stacks_waits_for_them() {
        let mut stats = HeroStats::default();
        take(&mut stats, Boon::CrescentWave);
        assert!(take(&mut stats, Boon::SweepingArc).is_empty(), "Tidebreaker wants Long Reach twice");
        assert_eq!(take(&mut stats, Boon::SweepingArc), vec![Synergy::Tidebreaker]);
        assert_eq!(stats.wave_every, 2);
    }

    #[test]
    fn one_kut_can_complete_two_synergies_at_once() {
        let mut stats = HeroStats::default();
        let boons = BoonTable::shipped();
        for boon in [Boon::Hearthkeeper, Boon::Kindling] {
            stats.apply(boon, &boons);
        }
        let table = SynergyTable::shipped();
        // Hand-made table where Alazar's Vigor finishes two sets.
        let mut both = table.clone();
        both.synergies.iter_mut().find(|spec| spec.synergy == Synergy::PyreReborn).unwrap().needs =
            vec![Need { boon: Boon::Kindling, stacks: 1 }, Need { boon: Boon::WardensVigor, stacks: 1 }];
        let held = |boon| stats.stacks(boon);
        assert_eq!(
            both.completed_by(held, Boon::WardensVigor),
            vec![Synergy::PyreReborn, Synergy::HearthAndHome]
        );
        stats.apply(Boon::WardensVigor, &boons);
        assert_eq!(both.awaken(&mut stats), vec![Synergy::PyreReborn, Synergy::HearthAndHome]);
    }

    #[test]
    fn active_and_completed_by_are_pure_over_the_kuts_held() {
        let table = SynergyTable::shipped();
        let held = |boon| match boon {
            Boon::KeenEye => 2,
            Boon::SanguineEdge | Boon::Thornhide => 1,
            _ => 0,
        };
        assert_eq!(table.active(held), vec![Synergy::Bloodmoon]);
        assert_eq!(table.completed_by(held, Boon::Scalemail), vec![Synergy::BrambleFortress]);
        assert!(table.completed_by(held, Boon::KeenEye).is_empty(), "already complete");
        assert!(table.completed_by(held, Boon::Fleetfoot).is_empty());
    }

    #[test]
    fn a_kut_hints_only_at_sets_already_begun() {
        let table = SynergyTable::shipped();
        let nothing = |_| 0;
        assert!(table.brought_closer(nothing, Boon::Fleetfoot).is_empty(), "nothing begun");
        let fleet = |boon| u8::from(boon == Boon::Fleetfoot);
        assert_eq!(
            table.brought_closer(fleet, Boon::Wingbeat),
            vec![Closer { synergy: Synergy::CometTrail, missing: 1 }]
        );
        // The last kut completes rather than brings closer.
        let two = |boon| u8::from(matches!(boon, Boon::Fleetfoot | Boon::Wingbeat));
        assert!(table.brought_closer(two, Boon::EmberWake).is_empty());
        assert_eq!(table.completed_by(two, Boon::EmberWake), vec![Synergy::CometTrail]);
        // More of a kut already held enough brings nothing closer.
        assert!(table.brought_closer(fleet, Boon::Fleetfoot).is_empty());
        // A stacked need counts each stack.
        let wave = |boon| u8::from(boon == Boon::CrescentWave);
        assert_eq!(
            table.brought_closer(wave, Boon::SweepingArc),
            vec![Closer { synergy: Synergy::Tidebreaker, missing: 1 }]
        );
    }

    #[test]
    fn a_rebuild_keeps_awakened_synergies_and_their_effects() {
        let boons = BoonTable::shipped();
        let table = SynergyTable::shipped();
        let mut stats = HeroStats::default();
        take(&mut stats, Boon::Hearthkeeper);
        take(&mut stats, Boon::WardensVigor);
        assert!(stats.awakened().contains(Synergy::HearthAndHome));
        assert_eq!(table.rebuild(&stats, HeroStats::default(), &boons), stats);

        let mut start = HeroStats::default();
        start.max_health = 200.0;
        let rebuilt = table.rebuild(&stats, start, &boons);
        assert_eq!(rebuilt.max_health, stats.max_health + 100.0);
        assert!(rebuilt.awakened().contains(Synergy::HearthAndHome));

        // A table that no longer completes the set lets it fall asleep.
        let mut harder = table.clone();
        harder.synergies.iter_mut().find(|s| s.synergy == Synergy::HearthAndHome).unwrap().needs[0].stacks =
            2;
        let asleep = harder.rebuild(&stats, HeroStats::default(), &boons);
        assert!(asleep.awakened().is_empty());
        assert_eq!(asleep.max_health, HeroStats::default().max_health + 25.0);
    }

    #[test]
    fn kuts_taken_after_a_synergy_lie_under_it_as_a_rebuild_lays_them() {
        let boons = BoonTable::shipped();
        let table = SynergyTable::shipped();
        let mut stats = HeroStats::default();
        let thorns = stats.thorns;
        take(&mut stats, Boon::Thornhide);
        assert_eq!(take(&mut stats, Boon::Scalemail), vec![Synergy::BrambleFortress]);
        assert_eq!(stats.thorns, (thorns + 8.0) * 2.0);
        // Two more Thornhides: their thorns are doubled too, not added on top.
        take(&mut stats, Boon::Thornhide);
        take(&mut stats, Boon::Thornhide);
        assert_eq!(stats.thorns, (thorns + 24.0) * 2.0);
        assert_eq!(stats.thorn_burst, 25.0, "a power is laid on once");
        // A rebuild (any data file reloaded) gives exactly what play gave,
        // however often it runs.
        let rebuilt = table.rebuild(&stats, HeroStats::default(), &boons);
        assert_eq!(rebuilt, stats);
        assert_eq!(table.rebuild(&rebuilt, HeroStats::default(), &boons), stats);
    }

    #[test]
    fn play_and_a_rebuild_agree_for_every_synergy_and_later_kuts() {
        let boons = BoonTable::shipped();
        let table = SynergyTable::shipped();
        for synergy in Synergy::ALL {
            let mut stats = HeroStats::default();
            for need in &table.spec(synergy).needs {
                for _ in 0..need.stacks {
                    table.take(&mut stats, need.boon, &boons);
                }
            }
            assert!(stats.awakened().contains(synergy));
            // Its kuts again, as long as they can be taken.
            for need in &table.spec(synergy).needs {
                while stats.can_take(need.boon, &boons) && stats.stacks(need.boon) < 4 {
                    table.take(&mut stats, need.boon, &boons);
                }
            }
            assert_eq!(table.rebuild(&stats, HeroStats::default(), &boons), stats, "{synergy:?}");
        }
    }

    #[test]
    fn last_light_speeds_attacks_only_in_last_stand() {
        let mut stats = HeroStats::default();
        take(&mut stats, Boon::LastStand);
        take(&mut stats, Boon::Fervor);
        assert!(stats.awakened().contains(Synergy::LastLight));
        assert_eq!(stats.attack_cooldown_at(1.0), stats.attack_cooldown);
        assert!(stats.attack_cooldown_at(0.1) < stats.attack_cooldown * 0.7);
        assert!(stats.attack_cooldown_at(0.1) > 0.0);
    }

    fn refused(edit: impl FnOnce(&mut SynergyTable)) -> String {
        let mut table = SynergyTable::shipped();
        edit(&mut table);
        let text = ron::ser::to_string(&table).unwrap();
        SynergyTable::from_ron(&text).expect_err("should be refused").0
    }

    fn spec_of(table: &mut SynergyTable, synergy: Synergy) -> &mut SynergySpec {
        table.synergies.iter_mut().find(|spec| spec.synergy == synergy).unwrap()
    }

    #[test]
    fn malformed_files_are_refused_with_a_clear_error() {
        assert!(SynergyTable::from_ron("not ron at all").is_err());
        let typo = SHIPPED_SYNERGIES.replacen("needs: [", "need: [", 1);
        assert!(SynergyTable::from_ron(&typo).unwrap_err().0.contains("need"));
        let extra = SHIPPED_SYNERGIES.replacen("(boon: Fleetfoot)", "(boon: Fleetfoot, power: 1)", 1);
        assert!(SynergyTable::from_ron(&extra).unwrap_err().0.contains("power"));

        assert_eq!(
            refused(|t| t.synergies.retain(|spec| spec.synergy != Synergy::Bloodmoon)),
            "synergies: Bloodmoon must appear once, found 0"
        );
        assert_eq!(
            refused(|t| spec_of(t, Synergy::Bloodmoon).needs.truncate(1)),
            "Bloodmoon: needs at least two kuts, found 1"
        );
        assert_eq!(
            refused(|t| spec_of(t, Synergy::Bloodmoon).needs[1].boon = Boon::KeenEye),
            "Bloodmoon: KeenEye is needed twice"
        );
        assert_eq!(
            refused(|t| spec_of(t, Synergy::Bloodmoon).needs[0].stacks = 0),
            "Bloodmoon: KeenEye stacks must be at least 1"
        );
        assert_eq!(
            refused(|t| spec_of(t, Synergy::Bloodmoon).effects.clear()),
            "Bloodmoon: needs at least one effect"
        );
        assert!(
            refused(|t| spec_of(t, Synergy::Bloodmoon).effects[0].change = Change::Times(0.0))
                .starts_with("Bloodmoon: CritArc Times must be above 0")
        );
    }

    #[test]
    fn powers_are_data_with_the_old_numbers_as_defaults() {
        let shipped = SynergyTable::shipped();
        assert_eq!(shipped.powers, Powers::default());
        assert_eq!(
            Powers::default(),
            Powers {
                comet_radius: 44.0,
                comet_knockback: 180.0,
                arc_range: 70.0,
                arc_knockback: 30.0,
                thorn_radius: 40.0,
                thorn_knockback: 140.0,
            }
        );
        // Without the block, and with a field left out, the same numbers.
        let start = SHIPPED_SYNERGIES.find("    powers: (").expect("a powers block");
        let end = SHIPPED_SYNERGIES[start..].find("),\n").expect("its end") + start + 3;
        let without = format!("{}{}", &SHIPPED_SYNERGIES[..start], &SHIPPED_SYNERGIES[end..]);
        assert!(!without.contains("powers: ("));
        assert_eq!(SynergyTable::from_ron(&without), Ok(shipped.clone()));
        let partial = SHIPPED_SYNERGIES.replacen("arc_range: 70.0,", "", 1);
        assert!(!partial.contains("arc_range"));
        assert_eq!(SynergyTable::from_ron(&partial), Ok(shipped));
    }

    #[test]
    fn powers_numbers_are_checked() {
        let refused = |from: &str, to: &str| {
            let text = SHIPPED_SYNERGIES.replacen(from, to, 1);
            assert_ne!(text, SHIPPED_SYNERGIES, "{from} is in the file");
            SynergyTable::from_ron(&text).expect_err(to).0
        };
        assert_eq!(refused("arc_range: 70.0", "arc_range: 0.0"), "powers: arc_range must be above 0, got 0");
        assert_eq!(
            refused("thorn_knockback: 140.0", "thorn_knockback: -1.0"),
            "powers: thorn_knockback must be 0 or more, got -1"
        );
        assert!(refused("comet_radius: 44.0", "comet_size: 44.0").contains("comet_size"));
    }
}
