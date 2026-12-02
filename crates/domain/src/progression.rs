//! Progression context: experience, levels and the hero's stats.
//! The boons that change those stats live in [`crate::boons`].
//!
//! The numbers are data: [`Progression`] is read from
//! `assets/data/progression.ron`, which every build embeds.

use serde::{Deserialize, Serialize};

use crate::boons::{Boon, BoonTable};
use crate::combat::AttackProfile;
use crate::tuning::{TuningError, check_numbers};

/// How the hero starts a run and grows, as read from
/// `assets/data/progression.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Progression {
    pub xp_curve: XpCurve,
    /// The hero's stats at the start of a run, before any boon.
    pub hero: HeroBase,
    pub last_stand: LastStand,
}

/// Experience from level `L` to `L + 1`:
/// `base + per_level * L + per_level_squared * L * L`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct XpCurve {
    pub base: u32,
    pub per_level: u32,
    pub per_level_squared: u32,
}

impl XpCurve {
    /// Experience needed to go from `level` to `level + 1`.
    pub fn required(&self, level: u32) -> u32 {
        self.base
            .saturating_add(self.per_level.saturating_mul(level))
            .saturating_add(self.per_level_squared.saturating_mul(level.saturating_mul(level)))
    }
}

/// The starting values of the [`HeroStats`] that are not boon-only.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroBase {
    pub max_health: f32,
    pub move_speed: f32,
    pub attack: AttackProfile,
    pub attack_cooldown: f32,
    pub attack_reach: f32,
    pub armor: f32,
    pub dash_cooldown: f32,
    pub pickup_radius: f32,
    pub regen_per_second: f32,
    pub companion_damage: f32,
    pub companion_cooldown: f32,
    pub heart_chance: f32,
    pub heart_heal: f32,
}

/// What the Last Stand boon does: below `below` of max health the sword
/// hits `damage` times harder and the hero walks `speed` times faster.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LastStand {
    pub below: f32,
    pub damage: f32,
    pub speed: f32,
}

/// The shipped progression file, embedded in every build.
pub const SHIPPED_PROGRESSION: &str = include_str!("../../../assets/data/progression.ron");

impl Default for Progression {
    fn default() -> Self {
        Self::shipped()
    }
}

impl Progression {
    /// The progression every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_PROGRESSION)
            .unwrap_or_else(|error| panic!("assets/data/progression.ron: {error}"))
    }

    /// Reads and validates a progression file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let progression: Progression = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        progression.validate()?;
        Ok(progression)
    }

    /// Checks no number is out of range.
    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        if self.xp_curve.base == 0 {
            return fail("xp_curve: base must be at least 1".into());
        }
        let hero = &self.hero;
        let attack = &hero.attack;
        check_numbers(
            "hero",
            &[
                ("max_health", hero.max_health, true),
                ("move_speed", hero.move_speed, true),
                ("attack.damage", attack.damage, true),
                ("attack.crit_chance", attack.crit_chance, false),
                ("attack.knockback", attack.knockback, false),
                ("attack_cooldown", hero.attack_cooldown, true),
                ("attack_reach", hero.attack_reach, true),
                ("armor", hero.armor, false),
                ("dash_cooldown", hero.dash_cooldown, true),
                ("pickup_radius", hero.pickup_radius, false),
                ("regen_per_second", hero.regen_per_second, false),
                ("companion_damage", hero.companion_damage, false),
                ("companion_cooldown", hero.companion_cooldown, true),
                ("heart_chance", hero.heart_chance, false),
                ("heart_heal", hero.heart_heal, false),
            ],
        )?;
        if !(attack.crit_multiplier >= 1.0 && attack.crit_multiplier.is_finite()) {
            return fail(format!(
                "hero: attack.crit_multiplier must be 1 or more, got {}",
                attack.crit_multiplier
            ));
        }
        for (field, chance) in
            [("attack.crit_chance", attack.crit_chance), ("heart_chance", hero.heart_chance)]
        {
            if chance > 1.0 {
                return fail(format!("hero: {field} must be between 0.0 and 1.0, got {chance}"));
            }
        }
        let LastStand { below, damage, speed } = self.last_stand;
        check_numbers(
            "last_stand",
            &[("below", below, true), ("damage", damage, true), ("speed", speed, true)],
        )?;
        if below > 1.0 {
            return fail(format!("last_stand: below must be between 0.0 and 1.0, got {below}"));
        }
        Ok(())
    }

    /// The hero's stats at the start of a run.
    pub fn hero_stats(&self) -> HeroStats {
        let HeroBase {
            max_health,
            move_speed,
            attack,
            attack_cooldown,
            attack_reach,
            armor,
            dash_cooldown,
            pickup_radius,
            regen_per_second,
            companion_damage,
            companion_cooldown,
            heart_chance,
            heart_heal,
        } = self.hero;
        HeroStats {
            max_health,
            move_speed,
            attack,
            attack_cooldown,
            attack_reach,
            armor,
            dash_cooldown,
            pickup_radius,
            regen_per_second,
            companion_damage,
            companion_cooldown,
            companion_pierce: 0,
            dash_trail_damage: 0.0,
            thorns: 0.0,
            crit_heal: 0.0,
            wave_every: 0,
            last_stand: false,
            last_stand_boost: self.last_stand,
            rebirths: 0,
            xp_multiplier: 1.0,
            corpse_burst_chance: 0.0,
            heart_chance,
            heart_heal,
            stacks: [0; Boon::ALL.len()],
        }
    }

    /// A level 1 hero with no experience yet.
    pub fn progress(&self) -> Progress {
        Progress { level: 1, xp: 0, curve: self.xp_curve }
    }
}

/// Experience and level of the hero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    level: u32,
    xp: u32,
    curve: XpCurve,
}

impl Default for Progress {
    /// From the shipped data, not the [`Tuning`](crate::tuning::Tables) in
    /// use: gameplay starts a hero with [`Progression::progress`].
    fn default() -> Self {
        Progression::shipped().progress()
    }
}

impl Progress {
    pub fn level(&self) -> u32 {
        self.level
    }

    pub fn xp(&self) -> u32 {
        self.xp
    }

    /// Experience needed to go from `level` to `level + 1`.
    pub fn xp_required(&self, level: u32) -> u32 {
        self.curve.required(level)
    }

    /// Swaps in another XP curve (reloaded tuning data), keeping the level
    /// and the experience gathered towards the next one.
    pub fn set_curve(&mut self, curve: XpCurve) {
        self.curve = curve;
    }

    pub fn xp_to_next(&self) -> u32 {
        self.xp_required(self.level)
    }

    /// Progress towards the next level in `0.0..=1.0`.
    pub fn fraction(&self) -> f32 {
        // A reloaded, cheaper curve can leave more XP than the next level
        // needs until the next pickup levels up.
        (self.xp as f32 / self.xp_to_next() as f32).min(1.0)
    }

    /// Adds experience and returns how many levels were gained.
    pub fn add_xp(&mut self, amount: u32) -> u32 {
        self.xp += amount;
        let mut gained = 0;
        while self.xp >= self.xp_to_next() {
            self.xp -= self.xp_to_next();
            self.level += 1;
            gained += 1;
        }
        gained
    }
}

/// Everything about the hero that boons can change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeroStats {
    pub max_health: f32,
    /// World units per second.
    pub move_speed: f32,
    pub attack: AttackProfile,
    /// Seconds between sword slashes.
    pub attack_cooldown: f32,
    /// Radius of the sword arc in world units.
    pub attack_reach: f32,
    pub armor: f32,
    /// Seconds between dashes.
    pub dash_cooldown: f32,
    /// Distance at which embers fly to the hero.
    pub pickup_radius: f32,
    pub regen_per_second: f32,
    /// Damage of one fire bolt of the dragon companion.
    pub companion_damage: f32,
    /// Seconds between companion volleys.
    pub companion_cooldown: f32,
    /// Extra enemies each fire bolt passes through.
    pub companion_pierce: u32,
    /// Damage per burn tick of the flames a dash leaves behind (0 = none).
    pub dash_trail_damage: f32,
    /// Damage dealt back to anything that hurts the hero by touch.
    pub thorns: f32,
    /// Health restored whenever the sword lands a critical hit.
    pub crit_heal: f32,
    /// Every n-th swing also hurls a crescent of light (0 = never).
    pub wave_every: u32,
    /// Harder and faster when low on health, as `last_stand_boost` says.
    pub last_stand: bool,
    /// What [`HeroStats::last_stand`] does, from the progression data.
    pub last_stand_boost: LastStand,
    /// Times per run a fatal blow is survived instead.
    pub rebirths: u32,
    /// Multiplier on the experience of collected embers.
    pub xp_multiplier: f32,
    /// Chance that a slain monster bursts into fire bolts.
    pub corpse_burst_chance: f32,
    /// Chance that a slain monster drops a heart.
    pub heart_chance: f32,
    /// Health restored by a heart.
    pub heart_heal: f32,
    /// How many times each boon was taken, indexed by `Boon as usize`.
    stacks: [u8; Boon::ALL.len()],
}

impl Default for HeroStats {
    /// The shipped starting stats, not the tuning in use: gameplay starts a
    /// hero with [`Progression::hero_stats`].
    fn default() -> Self {
        Progression::shipped().hero_stats()
    }
}

impl HeroStats {
    /// How many times `boon` has been taken this run.
    pub fn stacks(&self, boon: Boon) -> u8 {
        self.stacks[boon as usize]
    }

    /// Whether `boon` may still be offered.
    pub fn can_take(&self, boon: Boon, boons: &BoonTable) -> bool {
        boons.max_stacks(boon).is_none_or(|max| self.stacks(boon) < max)
    }

    /// Applies a boon permanently.
    pub fn apply(&mut self, boon: Boon, boons: &BoonTable) {
        self.stacks[boon as usize] = self.stacks[boon as usize].saturating_add(1);
        boons.bless(boon, self);
    }

    /// These stats rebuilt from other tuning data (a reload mid-run): the
    /// starting stats of `progression` with every boon taken so far applied
    /// again, as many times as it was taken, in [`Boon::ALL`] order. Where
    /// clamps make boons not commute (a health floor reached, say), the
    /// result can differ from the order they were taken in; a dev-tool
    /// approximation.
    pub fn rebuilt(&self, progression: &Progression, boons: &BoonTable) -> HeroStats {
        let mut stats = progression.hero_stats();
        for boon in Boon::ALL {
            for _ in 0..self.stacks(boon) {
                stats.apply(boon, boons);
            }
        }
        stats
    }

    fn in_last_stand(&self, health_fraction: f32) -> bool {
        self.last_stand && health_fraction < self.last_stand_boost.below
    }

    /// The sword blow at the given health.
    pub fn sword_attack(&self, health_fraction: f32) -> AttackProfile {
        let mut attack = self.attack;
        if self.in_last_stand(health_fraction) {
            attack.damage *= self.last_stand_boost.damage;
        }
        attack
    }

    /// Walking speed at the given health.
    pub fn speed(&self, health_fraction: f32) -> f32 {
        if self.in_last_stand(health_fraction) {
            self.move_speed * self.last_stand_boost.speed
        } else {
            self.move_speed
        }
    }

    /// Experience granted for embers worth `amount`.
    pub fn xp_for(&self, amount: u32) -> u32 {
        (amount as f32 * self.xp_multiplier).round() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xp_carries_over_and_can_grant_several_levels() {
        let mut progress = Progress::default();
        assert_eq!(progress.add_xp(progress.xp_required(1) - 1), 0);
        assert_eq!(progress.add_xp(1), 1);
        assert_eq!((progress.level(), progress.xp()), (2, 0));
        let two_levels = progress.xp_required(2) + progress.xp_required(3) + 3;
        assert_eq!(progress.add_xp(two_levels), 2);
        assert_eq!((progress.level(), progress.xp()), (4, 3));
    }

    #[test]
    fn levels_get_more_expensive() {
        let progress = Progress::default();
        assert!((1..30).all(|l| progress.xp_required(l + 1) > progress.xp_required(l)));
        assert_eq!([1, 2, 10].map(|l| progress.xp_required(l)), [12, 20, 156]);
    }

    #[test]
    fn last_stand_only_helps_when_low() {
        let mut stats = HeroStats::default();
        assert_eq!(stats.sword_attack(0.1), stats.attack);
        stats.last_stand = true;
        assert_eq!(stats.sword_attack(0.9), stats.attack);
        assert!(stats.sword_attack(0.1).damage > stats.attack.damage);
        assert!(stats.speed(0.1) > stats.speed(0.9));
    }

    #[test]
    fn embers_are_worth_more_with_a_multiplier() {
        let mut stats = HeroStats::default();
        assert_eq!(stats.xp_for(4), 4);
        stats.xp_multiplier = 1.25;
        assert_eq!(stats.xp_for(4), 5);
    }

    #[test]
    fn the_shipped_progression_loads_and_reads_back() {
        let progression = Progression::shipped();
        let text = ron::ser::to_string_pretty(&progression, Default::default()).unwrap();
        assert_eq!(Progression::from_ron(&text), Ok(progression));
        let stats = progression.hero_stats();
        assert_eq!((stats.max_health, stats.move_speed, stats.attack.damage), (100.0, 78.0, 12.0));
        assert_eq!(stats.last_stand_boost, LastStand { below: 0.35, damage: 1.5, speed: 1.15 });
    }

    #[test]
    fn edited_progression_changes_the_hero() {
        let mut progression = Progression::shipped();
        progression.hero.max_health = 150.0;
        progression.xp_curve = XpCurve { base: 1, per_level: 0, per_level_squared: 0 };
        progression.last_stand.damage = 3.0;
        let mut stats = progression.hero_stats();
        assert_eq!(stats.max_health, 150.0);
        stats.last_stand = true;
        assert_eq!(stats.sword_attack(0.1).damage, 36.0);
        let mut progress = progression.progress();
        assert_eq!(progress.add_xp(5), 5);
        assert_eq!(progress.level(), 6);
    }

    fn refused(edit: impl FnOnce(&mut Progression)) -> String {
        let mut progression = Progression::shipped();
        edit(&mut progression);
        let text = ron::ser::to_string(&progression).unwrap();
        Progression::from_ron(&text).expect_err("should be refused").0
    }

    #[test]
    fn malformed_files_are_refused_with_a_clear_error() {
        assert!(Progression::from_ron("not ron at all").is_err());
        let typo = SHIPPED_PROGRESSION.replacen("max_health", "max_heath", 1);
        assert!(Progression::from_ron(&typo).unwrap_err().0.contains("max_heath"));

        assert!(refused(|p| p.xp_curve.base = 0).starts_with("xp_curve"));
        assert_eq!(refused(|p| p.hero.max_health = -1.0), "hero: max_health must be above 0, got -1");
        assert!(refused(|p| p.hero.attack_cooldown = 0.0).starts_with("hero: attack_cooldown"));
        assert!(refused(|p| p.hero.attack.crit_chance = 1.5).starts_with("hero: attack.crit_chance"));
        assert!(refused(|p| p.hero.attack.crit_multiplier = 0.5).starts_with("hero: attack.crit_multiplier"));
        assert!(refused(|p| p.hero.heart_chance = f32::NAN).starts_with("hero: heart_chance"));
        assert!(refused(|p| p.last_stand.below = 1.2).starts_with("last_stand: below"));
        assert!(refused(|p| p.last_stand.speed = 0.0).starts_with("last_stand: speed"));
    }

    #[test]
    fn rebuilt_stats_keep_the_boons_and_take_the_new_numbers() {
        let boons = BoonTable::shipped();
        let mut stats = HeroStats::default();
        stats.apply(Boon::WardensVigor, &boons);
        stats.apply(Boon::WardensVigor, &boons);
        stats.apply(Boon::Fervor, &boons);
        assert_eq!(stats.rebuilt(&Progression::shipped(), &boons), stats);

        let mut progression = Progression::shipped();
        progression.hero.max_health = 200.0;
        let rebuilt = stats.rebuilt(&progression, &boons);
        assert_eq!(rebuilt.max_health, 250.0);
        assert_eq!(rebuilt.stacks(Boon::WardensVigor), 2);
        assert_eq!(rebuilt.attack_cooldown, stats.attack_cooldown);
    }

    #[test]
    fn a_new_curve_keeps_level_and_xp() {
        let mut progress = Progress::default();
        progress.add_xp(15);
        progress.set_curve(XpCurve { base: 100, per_level: 0, per_level_squared: 0 });
        assert_eq!((progress.level(), progress.xp(), progress.xp_to_next()), (2, 3, 100));
        progress.set_curve(XpCurve { base: 1, per_level: 0, per_level_squared: 0 });
        assert_eq!(progress.fraction(), 1.0);
    }
}
