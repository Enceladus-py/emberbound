//! Run variety: what the newer kut's powers do, engine-free, so the rules
//! are tested here and `combat` only carries them out.
//!
//! Each power reads its number from a [`HeroStats`] field, which the kut in
//! `assets/data/boons.ron` raise from zero (off). How long a burn, a chill
//! or a rush lasts, how far an arc leaps and the like, the shape of a power
//! rather than its strength, is that file's `powers` block ([`KutPowers`]).

use serde::{Deserialize, Serialize};

use crate::progression::HeroStats;
use crate::tuning::{TuningError, check_numbers};

/// The shape of the newer kut's powers: how long a burn, a chill or a rush
/// lasts, how far an arc leaps, where a star falls and how the halo turns
/// (the `powers` block of `assets/data/boons.ron`). How strong each power
/// is stays the [`HeroStats`] field its kut raises. Left out, a field
/// keeps the shipped number.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct KutPowers {
    /// Smoulder: a burn lasts this long, and bites every `smoulder_tick`.
    pub smoulder_seconds: f32,
    pub smoulder_tick: f32,
    /// Rimebite: how long a blow's chill lasts.
    pub chill_seconds: f32,
    /// Asena's Fury: a rush lasts this long after the latest kill, and
    /// counts at most this many kills.
    pub rush_seconds: f32,
    pub rush_kills: u32,
    /// Stormcall: how far a critical hit's arc leaps, in world units (past
    /// the foe's body radius), how many arcs leap in one step at most (a
    /// sweep of critical hits through a crowd sends this many; the rest
    /// strike no lightning), and the arc's knockback.
    pub arc_range: f32,
    pub arc_leaps_per_step: usize,
    pub arc_knockback: f32,
    /// Tengri's Wrath: how long after the special move starts the star is
    /// called (about as long as a dash carries the hero), how wide it lands
    /// and its knockback.
    pub skyfall_delay: f32,
    pub skyfall_radius: f32,
    pub skyfall_knockback: f32,
    /// Ember Halo: the circle the embers fly on, how fast they go round
    /// (radians a second), how close a monster must be to be touched (past
    /// its body radius), how long before the halo may burn the same monster
    /// again, and the embers' knockback. The ring runs close, so it burns
    /// what crowds the hero as well as what closes in.
    pub halo_radius: f32,
    pub halo_turn: f32,
    pub halo_touch: f32,
    pub halo_rehit: f32,
    pub halo_knockback: f32,
    /// Thunderhead: the seconds between bolts, how far from the hero (past
    /// a monster's body radius) a bolt may strike, and its knockback.
    pub thunder_every: f32,
    pub thunder_range: f32,
    pub thunder_knockback: f32,
    /// Frost Nova: the seconds between rings, how far a ring spreads (past
    /// a monster's body radius), its knockback, and the chill it leaves:
    /// how much it slows and for how long.
    pub frost_every: f32,
    pub frost_radius: f32,
    pub frost_knockback: f32,
    pub frost_slow: f32,
    pub frost_chill_seconds: f32,
}

impl Default for KutPowers {
    fn default() -> Self {
        Self {
            smoulder_seconds: 3.0,
            smoulder_tick: 0.5,
            chill_seconds: 1.5,
            rush_seconds: 3.0,
            rush_kills: 5,
            arc_range: 70.0,
            arc_leaps_per_step: 6,
            arc_knockback: 40.0,
            skyfall_delay: 0.2,
            skyfall_radius: 34.0,
            skyfall_knockback: 180.0,
            halo_radius: 20.0,
            halo_turn: 3.2,
            halo_touch: 7.0,
            halo_rehit: 0.6,
            halo_knockback: 30.0,
            thunder_every: 2.4,
            thunder_range: 120.0,
            thunder_knockback: 60.0,
            frost_every: 5.0,
            frost_radius: 56.0,
            frost_knockback: 110.0,
            frost_slow: 0.35,
            frost_chill_seconds: 2.0,
        }
    }
}

impl KutPowers {
    pub fn validate(&self) -> Result<(), TuningError> {
        let KutPowers {
            smoulder_seconds,
            smoulder_tick,
            chill_seconds,
            rush_seconds,
            rush_kills,
            arc_range,
            arc_leaps_per_step,
            arc_knockback,
            skyfall_delay,
            skyfall_radius,
            skyfall_knockback,
            halo_radius,
            halo_turn,
            halo_touch,
            halo_rehit,
            halo_knockback,
            thunder_every,
            thunder_range,
            thunder_knockback,
            frost_every,
            frost_radius,
            frost_knockback,
            frost_slow,
            frost_chill_seconds,
        } = *self;
        check_numbers(
            "powers",
            &[
                ("smoulder_seconds", smoulder_seconds, true),
                ("smoulder_tick", smoulder_tick, true),
                ("chill_seconds", chill_seconds, true),
                ("rush_seconds", rush_seconds, true),
                ("arc_range", arc_range, true),
                ("arc_knockback", arc_knockback, false),
                ("skyfall_delay", skyfall_delay, false),
                ("skyfall_radius", skyfall_radius, true),
                ("skyfall_knockback", skyfall_knockback, false),
                ("halo_radius", halo_radius, true),
                ("halo_turn", halo_turn, false),
                ("halo_touch", halo_touch, false),
                ("halo_rehit", halo_rehit, true),
                ("halo_knockback", halo_knockback, false),
                ("thunder_every", thunder_every, true),
                ("thunder_range", thunder_range, true),
                ("thunder_knockback", thunder_knockback, false),
                ("frost_every", frost_every, true),
                ("frost_radius", frost_radius, true),
                ("frost_knockback", frost_knockback, false),
                ("frost_slow", frost_slow, false),
                ("frost_chill_seconds", frost_chill_seconds, false),
            ],
        )?;
        if rush_kills == 0 || arc_leaps_per_step == 0 {
            return Err(TuningError("powers: rush_kills and arc_leaps_per_step must be at least 1".into()));
        }
        if smoulder_tick > smoulder_seconds {
            return Err(TuningError(format!(
                "powers: smoulder_tick ({smoulder_tick}) must be at most smoulder_seconds ({smoulder_seconds})"
            )));
        }
        Ok(())
    }
}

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
pub fn chill(stats: &HeroStats, powers: &KutPowers) -> Option<(f32, f32)> {
    (stats.chill_on_hit > 0.0).then_some((stats.chill_on_hit.min(0.9), powers.chill_seconds))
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
    /// Seconds between bites.
    every: f32,
    ticks_left: u32,
    until_tick: f32,
}

impl Burn {
    /// The burn the hero's own blow leaves, if they burn at all.
    pub fn lit(stats: &HeroStats, powers: &KutPowers) -> Option<Burn> {
        let every = powers.smoulder_tick;
        let per_tick = stats.smoulder_damage * every;
        (per_tick > 0.0).then_some(Burn {
            per_tick,
            every,
            ticks_left: (powers.smoulder_seconds / every).round() as u32,
            until_tick: every,
        })
    }

    /// A new blow lights the burn afresh with `fresh`: all of its bites are
    /// to come again, but the next one falls when it was due, so quick blows
    /// never put it off.
    pub fn relight(&mut self, fresh: Burn) {
        *self = Burn { until_tick: self.until_tick.min(fresh.until_tick), ..fresh };
    }

    /// Lets `dt` seconds pass; returns how many bites fall due.
    pub fn tick(&mut self, dt: f32) -> u32 {
        let mut bites = 0;
        self.until_tick -= dt;
        while self.until_tick <= 0.0 && self.ticks_left > 0 {
            self.until_tick += self.every;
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
    /// `kills` more kills: the rush grows (up to
    /// [`KutPowers::rush_kills`]) and lasts [`KutPowers::rush_seconds`]
    /// from now. Without the kut, nothing builds up.
    pub fn rouse(&mut self, stats: &HeroStats, kills: u32, powers: &KutPowers) {
        if kills == 0 || stats.rush_haste <= 0.0 {
            return;
        }
        self.kills = (self.kills + kills).min(powers.rush_kills);
        self.left = powers.rush_seconds;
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

/// A power that goes off every few seconds while its kut is held
/// (Thunderhead, Frost Nova): the first time one full wait after the kut is
/// taken, then once a wait. Without the kut it waits from the start again.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Pulse {
    waited: f32,
}

impl Pulse {
    /// Lets `dt` seconds pass; whether the power goes off now.
    pub fn beat(&mut self, held: bool, dt: f32, every: f32) -> bool {
        if !held {
            self.waited = 0.0;
            return false;
        }
        self.waited += dt;
        if self.waited < every {
            return false;
        }
        // Keep what is left over, so a beat never drifts with the step.
        self.waited = (self.waited - every).min(every);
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

    fn powers() -> KutPowers {
        BoonTable::shipped().powers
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
        assert_eq!(chill(&stats, &powers()), None);
        assert_eq!(level_heal(&stats, 2), 0.0);
        assert_eq!(Burn::lit(&stats, &powers()), None);
        let mut rush = Rush::default();
        rush.rouse(&stats, 3, &powers());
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
        assert_eq!(chill(&stats, &powers()), Some((0.4, powers().chill_seconds)));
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
        let powers = powers();
        let mut burn = Burn::lit(&stats, &powers).unwrap();
        assert_eq!(burn.per_tick, 2.0);
        let mut bites = 0;
        let dt = 1.0 / 60.0;
        for _ in 0..(powers.smoulder_seconds / dt).round() as u32 + 2 {
            bites += burn.tick(dt);
        }
        assert_eq!(bites, 6);
        assert!(burn.is_out());
        assert_eq!(burn.tick(1.0), 0);
        // A big step lets every bite due fall at once.
        let mut slow = Burn::lit(&stats, &powers).unwrap();
        assert_eq!(slow.tick(1.2), 2);
    }

    /// Blows that come quicker than the burn's ticks (the Flame Tome's,
    /// most blades') light it afresh without putting its bites off.
    #[test]
    fn quick_blows_keep_a_burn_biting() {
        let stats = with(&[Boon::Smoulder]);
        let powers = powers();
        let fresh = Burn::lit(&stats, &powers).unwrap();
        let mut burn = fresh;
        let mut bites = 0;
        // Struck every 0.15 s for 3 s.
        for _ in 0..20 {
            burn.relight(fresh);
            bites += burn.tick(0.15);
        }
        assert!((5..=6).contains(&bites), "{bites} bites in {} s", powers.smoulder_seconds);
        // Relit, all of its bites are to come again.
        burn.relight(fresh);
        assert_eq!(burn.tick(powers.smoulder_seconds), 6);
        assert!(burn.is_out());
    }

    #[test]
    fn a_rush_builds_with_kills_and_fades() {
        let stats = with(&[Boon::AsenasFury]);
        let KutPowers { rush_kills, rush_seconds, .. } = powers();
        let mut rush = Rush::default();
        rush.rouse(&stats, 2, &powers());
        assert!((rush.haste(&stats, &limits()) - 0.16).abs() < 1e-5);
        rush.rouse(&stats, 10, &powers());
        assert_eq!(rush.kills(), rush_kills);
        rush.wear(rush_seconds - 0.1);
        assert_eq!(rush.kills(), rush_kills, "a kill keeps it going");
        rush.rouse(&stats, 1, &powers());
        rush.wear(rush_seconds - 0.1);
        assert_eq!(rush.kills(), rush_kills);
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
        rush.rouse(&stats, powers().rush_kills, &powers());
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

    #[test]
    fn powers_are_data_with_the_old_numbers_as_defaults() {
        use crate::boons::SHIPPED_BOONS;
        let shipped = BoonTable::shipped();
        assert_eq!(shipped.powers, KutPowers::default());
        assert_eq!(
            KutPowers::default(),
            KutPowers {
                smoulder_seconds: 3.0,
                smoulder_tick: 0.5,
                chill_seconds: 1.5,
                rush_seconds: 3.0,
                rush_kills: 5,
                arc_range: 70.0,
                arc_leaps_per_step: 6,
                arc_knockback: 40.0,
                skyfall_delay: 0.2,
                skyfall_radius: 34.0,
                skyfall_knockback: 180.0,
                halo_radius: 20.0,
                halo_turn: 3.2,
                halo_touch: 7.0,
                halo_rehit: 0.6,
                halo_knockback: 30.0,
                thunder_every: 2.4,
                thunder_range: 120.0,
                thunder_knockback: 60.0,
                frost_every: 5.0,
                frost_radius: 56.0,
                frost_knockback: 110.0,
                frost_slow: 0.35,
                frost_chill_seconds: 2.0,
            }
        );
        // Without the block, and with a field left out, the same numbers.
        let start = SHIPPED_BOONS.find("    powers: (").expect("a powers block");
        let end = SHIPPED_BOONS[start..].find("),\n").expect("its end") + start + 3;
        let without = format!("{}{}", &SHIPPED_BOONS[..start], &SHIPPED_BOONS[end..]);
        assert!(!without.contains("powers: ("));
        assert_eq!(BoonTable::from_ron(&without), Ok(shipped.clone()));
        let partial = SHIPPED_BOONS.replacen("halo_turn: 3.2,", "", 1);
        assert!(!partial.contains("halo_turn:"));
        assert_eq!(BoonTable::from_ron(&partial), Ok(shipped));
    }

    #[test]
    fn powers_numbers_are_checked() {
        use crate::boons::SHIPPED_BOONS;
        let refused = |from: &str, to: &str| {
            let text = SHIPPED_BOONS.replacen(from, to, 1);
            assert_ne!(text, SHIPPED_BOONS, "{from} is in the file");
            BoonTable::from_ron(&text).expect_err(to).0
        };
        assert_eq!(
            refused("smoulder_tick: 0.5", "smoulder_tick: 0.0"),
            "powers: smoulder_tick must be above 0, got 0"
        );
        assert_eq!(
            refused("halo_knockback: 30.0", "halo_knockback: -1.0"),
            "powers: halo_knockback must be 0 or more, got -1"
        );
        assert_eq!(
            refused("rush_kills: 5", "rush_kills: 0"),
            "powers: rush_kills and arc_leaps_per_step must be at least 1"
        );
        assert_eq!(
            refused("smoulder_tick: 0.5", "smoulder_tick: 4.0"),
            "powers: smoulder_tick (4) must be at most smoulder_seconds (3)"
        );
        assert!(refused("halo_turn: 3.2", "halo_spin: 3.2").contains("halo_spin"));
    }

    #[test]
    fn a_pulse_goes_off_once_a_wait_while_its_kut_is_held() {
        let mut pulse = Pulse::default();
        let beats = (0..20).filter(|_| pulse.beat(true, 0.25, 2.5)).count();
        assert_eq!(beats, 2, "five seconds at 2.5 a beat");
        assert!(!pulse.beat(false, 10.0, 2.5), "never without the kut");
        let first = (1..=140).find(|_| pulse.beat(true, 1.0 / 60.0, 2.5));
        assert_eq!(first, None, "it waits a full beat again once taken");
    }
}
