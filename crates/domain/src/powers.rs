//! Run variety: what the newer kut's powers do, engine-free, so the rules
//! are tested here and `combat` only carries them out.
//!
//! Each power reads its number from a [`HeroStats`] field, which the kut in
//! `assets/data/boons.ron` raise from zero (off). What stays in code is how
//! long a burn, a chill or a rush lasts, how far an arc leaps and the like:
//! the shape of a power, not its strength.

use serde::{Deserialize, Serialize};

use crate::progression::HeroStats;
use crate::tuning::{TuningError, check_numbers};

/// Smoulder: a burn lasts this long, and bites every [`SMOULDER_TICK`].
pub const SMOULDER_SECONDS: f32 = 3.0;
pub const SMOULDER_TICK: f32 = 0.5;
/// Rimebite: how long a blow's chill lasts.
pub const CHILL_SECONDS: f32 = 1.5;
/// Asena's Fury: a rush lasts this long after the latest kill, and counts
/// at most this many kills.
pub const RUSH_SECONDS: f32 = 3.0;
pub const RUSH_KILLS: u32 = 5;
/// Stormcall: how far a critical hit's arc leaps, in world units, and how
/// many arcs leap in one step at most (a sweep of critical hits through a
/// crowd sends this many; the rest strike no lightning).
pub const ARC_RANGE: f32 = 70.0;
pub const ARC_LEAPS_PER_STEP: usize = 6;
/// Tengri's Wrath: how long after the special move starts the star is
/// called (about as long as a dash carries the hero), and how wide it lands.
pub const SKYFALL_DELAY: f32 = 0.2;
pub const SKYFALL_RADIUS: f32 = 34.0;
pub const SKYFALL_KNOCKBACK: f32 = 180.0;
/// Ember Halo: the circle the embers fly on, how fast they go round
/// (radians a second), how close a monster must be to be touched, and how
/// long before the halo may burn the same monster again. The ring runs
/// close, so it burns what crowds the hero as well as what closes in.
pub const HALO_RADIUS: f32 = 20.0;
pub const HALO_TURN: f32 = 3.2;
pub const HALO_TOUCH: f32 = 7.0;
pub const HALO_REHIT: f32 = 0.6;
pub const HALO_KNOCKBACK: f32 = 30.0;

/// The most the newer kut's powers may do, however many of them stack
/// (`limits` in `assets/data/boons.ron`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PowerLimits {
    /// The quickest a swing ever recharges, in seconds, however hurried:
    /// the floor the boons' `AttackCooldown` keeps to as well.
    pub attack_cooldown_floor: f32,
    /// Asena's Fury hurries attacks by at most this share (0.5 = half again
    /// as fast).
    pub rush_haste: f32,
    /// Erlik's Thirst heals at most this share of the hero's max health a
    /// second (and at most a second's worth at once).
    pub lifesteal_per_second: f32,
}

impl PowerLimits {
    pub fn validate(&self) -> Result<(), TuningError> {
        check_numbers(
            "limits",
            &[
                ("attack_cooldown_floor", self.attack_cooldown_floor, true),
                ("rush_haste", self.rush_haste, true),
                ("lifesteal_per_second", self.lifesteal_per_second, true),
            ],
        )
    }
}

/// Erlik's Thirst: the health owed to the hero for `dealt` damage of their
/// own blows (before the [`Thirst`] limit).
pub fn lifesteal(stats: &HeroStats, dealt: f32) -> f32 {
    dealt.max(0.0) * stats.lifesteal
}

/// Erlik's Thirst, sated: how much of the hero's max health lifesteal has
/// healed lately. It drains at [`PowerLimits::lifesteal_per_second`] of max
/// health a second and holds at most a second's worth, so a sweep through a
/// crowd heals no more than that at once, and a long fight no more than
/// that a second.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Thirst {
    /// Share of max health drunk and not yet drained.
    drunk: f32,
}

impl Thirst {
    /// Lets `dt` seconds pass, then drinks what is `owed` (health) as far
    /// as the limit allows; returns the health to heal.
    pub fn drink(&mut self, owed: f32, max_health: f32, dt: f32, limits: &PowerLimits) -> f32 {
        let cap = limits.lifesteal_per_second.max(0.0);
        self.drunk = (self.drunk - cap * dt.max(0.0)).max(0.0);
        if owed <= 0.0 || max_health <= 0.0 {
            return 0.0;
        }
        let share = (owed / max_health).min(cap - self.drunk).max(0.0);
        self.drunk += share;
        share * max_health
    }
}

/// Dragonbane: what the hero's own blow on an elder dragon is multiplied by.
pub fn against_dragon(stats: &HeroStats) -> f32 {
    1.0 + stats.boss_damage.max(0.0)
}

/// Mercy Stroke: whether a common monster left with `fraction` of its
/// health by the hero's own blow falls at once.
pub fn executes(stats: &HeroStats, fraction: f32) -> bool {
    fraction > 0.0 && fraction < stats.execute_below
}

/// Stormcall: the damage a critical hit of `dealt` sends arcing on, if any.
pub fn arc(stats: &HeroStats, dealt: f32) -> Option<f32> {
    let leap = (dealt * stats.arc_share).round();
    (stats.arc_share > 0.0 && leap >= 1.0).then_some(leap)
}

/// Rimebite: the chill a blow lays on, as (share of speed lost, seconds).
pub fn chill(stats: &HeroStats) -> Option<(f32, f32)> {
    (stats.chill_on_hit > 0.0).then_some((stats.chill_on_hit.min(0.9), CHILL_SECONDS))
}

/// Second Wind: the health restored for `levels` gained at once.
pub fn level_heal(stats: &HeroStats, levels: u32) -> f32 {
    stats.level_heal.max(0.0) * levels as f32
}

/// Smoulder: a burn on a monster. A new blow lights it afresh; burns
/// never add up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Burn {
    /// Damage of each bite.
    pub per_tick: f32,
    ticks_left: u32,
    until_tick: f32,
}

impl Burn {
    /// The burn the hero's own blow leaves, if they burn at all.
    pub fn lit(stats: &HeroStats) -> Option<Burn> {
        let per_tick = stats.smoulder_damage * SMOULDER_TICK;
        (per_tick > 0.0).then_some(Burn {
            per_tick,
            ticks_left: (SMOULDER_SECONDS / SMOULDER_TICK).round() as u32,
            until_tick: SMOULDER_TICK,
        })
    }

    /// Lets `dt` seconds pass; returns how many bites fall due.
    pub fn tick(&mut self, dt: f32) -> u32 {
        let mut bites = 0;
        self.until_tick -= dt;
        while self.until_tick <= 0.0 && self.ticks_left > 0 {
            self.until_tick += SMOULDER_TICK;
            self.ticks_left -= 1;
            bites += 1;
        }
        bites
    }

    /// Whether every bite has fallen.
    pub fn is_out(&self) -> bool {
        self.ticks_left == 0
    }
}

/// Asena's Fury: kills of the last moments, which hurry the hero's attacks.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rush {
    kills: u32,
    left: f32,
}

impl Rush {
    /// `kills` more kills: the rush grows (up to [`RUSH_KILLS`]) and lasts
    /// [`RUSH_SECONDS`] from now. Without the kut, nothing builds up.
    pub fn rouse(&mut self, stats: &HeroStats, kills: u32) {
        if kills == 0 || stats.rush_haste <= 0.0 {
            return;
        }
        self.kills = (self.kills + kills).min(RUSH_KILLS);
        self.left = RUSH_SECONDS;
    }

    /// Lets `dt` seconds pass; once the rush runs out, it is gone at once.
    pub fn wear(&mut self, dt: f32) {
        self.left -= dt;
        if self.left <= 0.0 {
            *self = Rush::default();
        }
    }

    /// The kills the rush counts now.
    pub fn kills(&self) -> u32 {
        self.kills
    }

    /// How much faster than usual attacks recharge: `0.24` = 24% faster,
    /// never more than [`PowerLimits::rush_haste`].
    pub fn haste(&self, stats: &HeroStats, limits: &PowerLimits) -> f32 {
        (stats.rush_haste.max(0.0) * self.kills as f32).min(limits.rush_haste.max(0.0))
    }

    /// The cooldown a swing leaves now: the hero's attack cooldown,
    /// hurried by the rush but never below
    /// [`PowerLimits::attack_cooldown_floor`] (nor raised to it, should the
    /// hero's own cooldown already be quicker).
    pub fn cooldown(&self, stats: &HeroStats, limits: &PowerLimits) -> f32 {
        let hurried = stats.attack_cooldown / (1.0 + self.haste(stats, limits));
        hurried.max(limits.attack_cooldown_floor.min(stats.attack_cooldown))
    }
}

/// The ember ward: it turns one blow on the hero aside, then rekindles.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Ward {
    /// Seconds until it stands again (0 = standing).
    rekindles_in: f32,
}

impl Ward {
    /// Whether the ward stands now: taken, and rekindled.
    pub fn stands(&self, stats: &HeroStats) -> bool {
        stats.ward_seconds > 0.0 && self.rekindles_in <= 0.0
    }

    /// Lets `dt` seconds pass.
    pub fn tick(&mut self, dt: f32) {
        self.rekindles_in = (self.rekindles_in - dt).max(0.0);
    }

    /// Turns a blow aside if the ward stands, and starts rekindling.
    pub fn block(&mut self, stats: &HeroStats) -> bool {
        if !self.stands(stats) {
            return false;
        }
        self.rekindles_in = stats.ward_seconds;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boons::{Boon, BoonTable};

    fn limits() -> PowerLimits {
        BoonTable::shipped().limits
    }

    fn with(boons: &[Boon]) -> HeroStats {
        let table = BoonTable::shipped();
        let mut stats = HeroStats::default();
        for boon in boons {
            stats.apply(*boon, &table);
        }
        stats
    }

    #[test]
    fn nothing_happens_without_the_kut() {
        let stats = HeroStats::default();
        assert_eq!(lifesteal(&stats, 50.0), 0.0);
        assert_eq!(against_dragon(&stats), 1.0);
        assert!(!executes(&stats, 0.01));
        assert_eq!(arc(&stats, 40.0), None);
        assert_eq!(chill(&stats), None);
        assert_eq!(level_heal(&stats, 2), 0.0);
        assert_eq!(Burn::lit(&stats), None);
        let mut rush = Rush::default();
        rush.rouse(&stats, 3);
        assert_eq!((rush.kills(), rush.haste(&stats, &limits())), (0, 0.0));
        let mut ward = Ward::default();
        assert!(!ward.block(&stats));
    }

    #[test]
    fn erliks_thirst_heals_a_share_of_the_blow() {
        let stats = with(&[Boon::ErliksThirst, Boon::ErliksThirst]);
        assert!((lifesteal(&stats, 50.0) - 3.0).abs() < 1e-4);
        assert_eq!(lifesteal(&stats, -5.0), 0.0);
    }

    #[test]
    fn dragonbane_hits_elder_dragons_harder() {
        let stats = with(&[Boon::Dragonbane]);
        assert_eq!(against_dragon(&stats), 1.25);
    }

    #[test]
    fn mercy_stroke_fells_only_the_nearly_slain() {
        let stats = with(&[Boon::MercyStroke]);
        assert!(executes(&stats, 0.05));
        assert!(!executes(&stats, 0.2));
        assert!(!executes(&stats, 0.0), "already dead is not executed again");
        let twice = with(&[Boon::MercyStroke, Boon::MercyStroke]);
        assert!(executes(&twice, 0.15));
    }

    #[test]
    fn stormcall_arcs_a_share_of_the_critical_hit() {
        let stats = with(&[Boon::Stormcall]);
        assert_eq!(arc(&stats, 40.0), Some(24.0));
        assert_eq!(arc(&stats, 0.5), None, "too little to arc");
    }

    #[test]
    fn rimebite_chills_for_a_moment() {
        let stats = with(&[Boon::Rimebite, Boon::Rimebite]);
        assert_eq!(chill(&stats), Some((0.4, CHILL_SECONDS)));
    }

    #[test]
    fn second_wind_heals_each_level() {
        let stats = with(&[Boon::SecondWind]);
        assert_eq!(level_heal(&stats, 1), 20.0);
        assert_eq!(level_heal(&stats, 2), 40.0);
    }

    #[test]
    fn a_burn_bites_on_its_ticks_then_goes_out() {
        let stats = with(&[Boon::Smoulder]);
        let mut burn = Burn::lit(&stats).unwrap();
        assert_eq!(burn.per_tick, 2.0);
        let mut bites = 0;
        let dt = 1.0 / 60.0;
        for _ in 0..(SMOULDER_SECONDS / dt).round() as u32 + 2 {
            bites += burn.tick(dt);
        }
        assert_eq!(bites, 6);
        assert!(burn.is_out());
        assert_eq!(burn.tick(1.0), 0);
        // A big step lets every bite due fall at once.
        let mut slow = Burn::lit(&stats).unwrap();
        assert_eq!(slow.tick(1.2), 2);
    }

    #[test]
    fn a_rush_builds_with_kills_and_fades() {
        let stats = with(&[Boon::AsenasFury]);
        let mut rush = Rush::default();
        rush.rouse(&stats, 2);
        assert!((rush.haste(&stats, &limits()) - 0.16).abs() < 1e-5);
        rush.rouse(&stats, 10);
        assert_eq!(rush.kills(), RUSH_KILLS);
        rush.wear(RUSH_SECONDS - 0.1);
        assert_eq!(rush.kills(), RUSH_KILLS, "a kill keeps it going");
        rush.rouse(&stats, 1);
        rush.wear(RUSH_SECONDS - 0.1);
        assert_eq!(rush.kills(), RUSH_KILLS);
        rush.wear(0.2);
        assert_eq!((rush.kills(), rush.haste(&stats, &limits())), (0, 0.0));
    }

    /// However many Asena's Furies stack, the rush hurries attacks by at
    /// most the limit, and a swing never recharges quicker than the floor.
    #[test]
    fn a_rush_is_capped_and_never_beats_the_cooldown_floor() {
        let limits = limits();
        let mut stats = with(&[Boon::AsenasFury, Boon::AsenasFury, Boon::AsenasFury]);
        let mut rush = Rush::default();
        assert_eq!(rush.cooldown(&stats, &limits), stats.attack_cooldown, "no kills, no hurry");
        rush.rouse(&stats, RUSH_KILLS);
        // Three stacks at 0.08 a kill, five kills: 1.2, held to the limit.
        assert_eq!(rush.haste(&stats, &limits), limits.rush_haste);
        let base = stats.attack_cooldown;
        assert!((rush.cooldown(&stats, &limits) - base / (1.0 + limits.rush_haste)).abs() < 1e-6);
        // A hero already at the floor (Swift Strikes taken often) is hurried no further.
        stats.attack_cooldown = limits.attack_cooldown_floor;
        assert_eq!(rush.cooldown(&stats, &limits), limits.attack_cooldown_floor);
        stats.attack_cooldown = limits.attack_cooldown_floor * 1.2;
        assert_eq!(rush.cooldown(&stats, &limits), limits.attack_cooldown_floor);
        // Nor is a quicker cooldown slowed to it.
        stats.attack_cooldown = limits.attack_cooldown_floor * 0.5;
        assert_eq!(rush.cooldown(&stats, &limits), stats.attack_cooldown);
    }

    /// Lifesteal heals at most a second's worth of the limit at once, and
    /// the cup drains back at the limit's pace.
    #[test]
    fn thirst_heals_at_most_the_limit_a_second() {
        let limits = PowerLimits { lifesteal_per_second: 0.2, ..limits() };
        let mut thirst = Thirst::default();
        let step = 1.0 / 60.0;
        // 100 max health: at most 20 at once, out of 50 owed.
        assert!((thirst.drink(50.0, 100.0, step, &limits) - 20.0).abs() < 1e-4);
        assert_eq!(thirst.drink(5.0, 100.0, 0.0, &limits), 0.0, "sated");
        // Half a second later, half the cup has drained.
        assert!((thirst.drink(50.0, 100.0, 0.5, &limits) - 10.0).abs() < 1e-4);
        // A small heal well within the limit is healed whole.
        let mut fresh = Thirst::default();
        assert!((fresh.drink(3.0, 100.0, step, &limits) - 3.0).abs() < 1e-5);
        assert_eq!(fresh.drink(-3.0, 100.0, step, &limits), 0.0);
        assert_eq!(Thirst::default().drink(3.0, 0.0, step, &limits), 0.0, "no health, no heal");
    }

    #[test]
    fn the_ward_turns_one_blow_then_rekindles() {
        let stats = with(&[Boon::EmberWard]);
        let mut ward = Ward::default();
        assert!(ward.stands(&stats), "it stands as soon as it is taken");
        assert!(ward.block(&stats));
        assert!(!ward.block(&stats), "one blow, then it is down");
        ward.tick(stats.ward_seconds - 0.5);
        assert!(!ward.stands(&stats));
        ward.tick(0.5);
        assert!(ward.block(&stats));
    }
}
