//! What every boss of a pattern shares, as read from the `boss_rules` block
//! of `assets/data/bestiary.ron`: the numbers behind how the pattern hunts
//! that are the same for each boss with it (a boss's own breath, health and
//! so on are its [`super::BossSpec`]). Each block, and each field, left out
//! keeps the shipped numbers.

use serde::{Deserialize, Serialize};

use crate::tuning::{TuningError, check_numbers};

/// What every boss of a pattern shares (left out, the shipped numbers).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossRules {
    /// The elder dragons' (the `Dragon` pattern's).
    #[serde(default)]
    pub dragon: DragonRules,
}

impl BossRules {
    /// Checks every number is in range.
    pub fn validate(&self) -> Result<(), TuningError> {
        self.dragon.validate()
    }
}

/// How every elder dragon flies, breathes, charges and calls for help.
///
/// Its breath, novas and ash meteors fly as `shot_knockback`,
/// `shot_radius` and `shot_lifetime` (a meteor throws the hero back by
/// `meteor_knockback`, and each volley of them turns `meteor_turn` radians
/// from the last); a nova flies at `nova_speed_factor` of its breath's
/// speed. It closes to its orbit distance, flying straight in or out when
/// `orbit_slack` off it, `catch_up_speed` times as fast when more than
/// `catch_up_beyond` outside it, and turns round every `reverse_every`
/// seconds (least, most). It breathes and charges only within
/// `attack_range_factor` times its orbit distance, after rearing back
/// `breath_telegraph` or coiling `charge_telegraph` seconds. A charge flies
/// at `charge_speed_factor` times its cruising speed (kept within
/// `charge_speed_limits`), `charge_overshoot` past where the hero stood, for
/// `charge_max_seconds` at most, comes every `charge_every` seconds (least,
/// most) and leaves `breath_after_charge` seconds before the next breath.
/// Enraged, it flies `enraged_speed` times as fast and breathes
/// `enraged_breath_rate` times as often, and calls `summon_pack` minions
/// (fewest, most, an even chance of either) `summon_ring` from itself
/// (nearest, farthest), first after `first_summon_delay` seconds and then
/// every `summon_every`, unless `summon_cap` lesser monsters are alive.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DragonRules {
    #[serde(default = "DragonRules::default_shot_knockback")]
    pub shot_knockback: f32,
    #[serde(default = "DragonRules::default_shot_radius")]
    pub shot_radius: f32,
    #[serde(default = "DragonRules::default_shot_lifetime")]
    pub shot_lifetime: f32,
    #[serde(default = "DragonRules::default_nova_speed_factor")]
    pub nova_speed_factor: f32,
    #[serde(default = "DragonRules::default_meteor_knockback")]
    pub meteor_knockback: f32,
    #[serde(default = "DragonRules::default_meteor_turn")]
    pub meteor_turn: f32,
    #[serde(default = "DragonRules::default_orbit_slack")]
    pub orbit_slack: f32,
    #[serde(default = "DragonRules::default_catch_up_beyond")]
    pub catch_up_beyond: f32,
    #[serde(default = "DragonRules::default_catch_up_speed")]
    pub catch_up_speed: f32,
    #[serde(default = "DragonRules::default_reverse_every")]
    pub reverse_every: (f32, f32),
    #[serde(default = "DragonRules::default_attack_range_factor")]
    pub attack_range_factor: f32,
    #[serde(default = "DragonRules::default_breath_telegraph")]
    pub breath_telegraph: f32,
    #[serde(default = "DragonRules::default_charge_telegraph")]
    pub charge_telegraph: f32,
    #[serde(default = "DragonRules::default_charge_speed_factor")]
    pub charge_speed_factor: f32,
    #[serde(default = "DragonRules::default_charge_speed_limits")]
    pub charge_speed_limits: (f32, f32),
    #[serde(default = "DragonRules::default_charge_overshoot")]
    pub charge_overshoot: f32,
    #[serde(default = "DragonRules::default_charge_max_seconds")]
    pub charge_max_seconds: f32,
    #[serde(default = "DragonRules::default_charge_every")]
    pub charge_every: (f32, f32),
    #[serde(default = "DragonRules::default_breath_after_charge")]
    pub breath_after_charge: f32,
    #[serde(default = "DragonRules::default_enraged_speed")]
    pub enraged_speed: f32,
    #[serde(default = "DragonRules::default_enraged_breath_rate")]
    pub enraged_breath_rate: f32,
    #[serde(default = "DragonRules::default_first_summon_delay")]
    pub first_summon_delay: f32,
    #[serde(default = "DragonRules::default_summon_every")]
    pub summon_every: f32,
    #[serde(default = "DragonRules::default_summon_cap")]
    pub summon_cap: u32,
    #[serde(default = "DragonRules::default_summon_ring")]
    pub summon_ring: (f32, f32),
    #[serde(default = "DragonRules::default_summon_pack")]
    pub summon_pack: (u32, u32),
}

impl DragonRules {
    fn default_shot_knockback() -> f32 {
        90.0
    }
    fn default_shot_radius() -> f32 {
        4.0
    }
    fn default_shot_lifetime() -> f32 {
        3.0
    }
    fn default_nova_speed_factor() -> f32 {
        0.85
    }
    fn default_meteor_knockback() -> f32 {
        70.0
    }
    /// The golden angle, so no two volleys fall alike.
    fn default_meteor_turn() -> f32 {
        2.399_963
    }
    fn default_orbit_slack() -> f32 {
        30.0
    }
    fn default_catch_up_beyond() -> f32 {
        70.0
    }
    fn default_catch_up_speed() -> f32 {
        2.2
    }
    fn default_reverse_every() -> (f32, f32) {
        (3.0, 7.0)
    }
    fn default_attack_range_factor() -> f32 {
        1.8
    }
    fn default_breath_telegraph() -> f32 {
        0.45
    }
    fn default_charge_telegraph() -> f32 {
        0.75
    }
    fn default_charge_speed_factor() -> f32 {
        4.0
    }
    fn default_charge_speed_limits() -> (f32, f32) {
        (150.0, 210.0)
    }
    fn default_charge_overshoot() -> f32 {
        70.0
    }
    fn default_charge_max_seconds() -> f32 {
        1.6
    }
    fn default_charge_every() -> (f32, f32) {
        (9.0, 12.0)
    }
    fn default_breath_after_charge() -> f32 {
        0.8
    }
    fn default_enraged_speed() -> f32 {
        1.35
    }
    fn default_enraged_breath_rate() -> f32 {
        1.25
    }
    fn default_first_summon_delay() -> f32 {
        2.5
    }
    fn default_summon_every() -> f32 {
        7.0
    }
    fn default_summon_cap() -> u32 {
        10
    }
    fn default_summon_ring() -> (f32, f32) {
        (28.0, 56.0)
    }
    fn default_summon_pack() -> (u32, u32) {
        (2, 3)
    }

    /// How fast a dragon cruising at `cruise` charges.
    pub fn charge_speed(&self, cruise: f32) -> f32 {
        (cruise * self.charge_speed_factor).clamp(self.charge_speed_limits.0, self.charge_speed_limits.1)
    }

    fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        let name = "boss_rules.dragon";
        if !self.meteor_turn.is_finite() {
            return fail(format!("{name}: meteor_turn must be a number, got {}", self.meteor_turn));
        }
        check_numbers(
            name,
            &[
                ("shot_knockback", self.shot_knockback, false),
                ("shot_radius", self.shot_radius, true),
                ("shot_lifetime", self.shot_lifetime, true),
                ("nova_speed_factor", self.nova_speed_factor, true),
                ("meteor_knockback", self.meteor_knockback, false),
                ("orbit_slack", self.orbit_slack, true),
                ("catch_up_beyond", self.catch_up_beyond, false),
                ("catch_up_speed", self.catch_up_speed, true),
                ("attack_range_factor", self.attack_range_factor, true),
                ("breath_telegraph", self.breath_telegraph, true),
                ("charge_telegraph", self.charge_telegraph, true),
                ("charge_speed_factor", self.charge_speed_factor, true),
                ("charge_overshoot", self.charge_overshoot, false),
                ("charge_max_seconds", self.charge_max_seconds, true),
                ("breath_after_charge", self.breath_after_charge, false),
                ("enraged_speed", self.enraged_speed, true),
                ("enraged_breath_rate", self.enraged_breath_rate, true),
                ("first_summon_delay", self.first_summon_delay, false),
                ("summon_every", self.summon_every, true),
            ],
        )?;
        for (field, (least, most)) in [
            ("reverse_every", self.reverse_every),
            ("charge_speed_limits", self.charge_speed_limits),
            ("charge_every", self.charge_every),
            ("summon_ring", self.summon_ring),
        ] {
            check_numbers(name, &[(field, least, true), (field, most, true)])?;
            if least > most {
                return fail(format!("{name}: {field} must be (least, most), got ({least}, {most})"));
            }
        }
        let (fewest, most) = self.summon_pack;
        if fewest == 0 || fewest > most || most > 16 {
            return fail(format!(
                "{name}: summon_pack must be (fewest, most) with 1 <= fewest <= most <= 16, got ({fewest}, {most})"
            ));
        }
        Ok(())
    }
}

impl Default for DragonRules {
    fn default() -> Self {
        Self {
            shot_knockback: Self::default_shot_knockback(),
            shot_radius: Self::default_shot_radius(),
            shot_lifetime: Self::default_shot_lifetime(),
            nova_speed_factor: Self::default_nova_speed_factor(),
            meteor_knockback: Self::default_meteor_knockback(),
            meteor_turn: Self::default_meteor_turn(),
            orbit_slack: Self::default_orbit_slack(),
            catch_up_beyond: Self::default_catch_up_beyond(),
            catch_up_speed: Self::default_catch_up_speed(),
            reverse_every: Self::default_reverse_every(),
            attack_range_factor: Self::default_attack_range_factor(),
            breath_telegraph: Self::default_breath_telegraph(),
            charge_telegraph: Self::default_charge_telegraph(),
            charge_speed_factor: Self::default_charge_speed_factor(),
            charge_speed_limits: Self::default_charge_speed_limits(),
            charge_overshoot: Self::default_charge_overshoot(),
            charge_max_seconds: Self::default_charge_max_seconds(),
            charge_every: Self::default_charge_every(),
            breath_after_charge: Self::default_breath_after_charge(),
            enraged_speed: Self::default_enraged_speed(),
            enraged_breath_rate: Self::default_enraged_breath_rate(),
            first_summon_delay: Self::default_first_summon_delay(),
            summon_every: Self::default_summon_every(),
            summon_cap: Self::default_summon_cap(),
            summon_ring: Self::default_summon_ring(),
            summon_pack: Self::default_summon_pack(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Bestiary, SHIPPED_BESTIARY};
    use super::*;

    fn refused(edit: impl FnOnce(&mut DragonRules)) -> String {
        let mut rules = BossRules::default();
        edit(&mut rules.dragon);
        rules.validate().unwrap_err().0
    }

    /// The elder dragons' shared numbers are data; a file without the block
    /// plays exactly as the shipped one.
    #[test]
    fn elder_dragon_rules_are_data_with_the_old_numbers_as_defaults() {
        let bestiary = Bestiary::shipped();
        assert_eq!(bestiary.boss_rules, BossRules::default());
        assert_eq!(
            DragonRules::default(),
            DragonRules {
                shot_knockback: 90.0,
                shot_radius: 4.0,
                shot_lifetime: 3.0,
                nova_speed_factor: 0.85,
                meteor_knockback: 70.0,
                meteor_turn: 2.399_963,
                orbit_slack: 30.0,
                catch_up_beyond: 70.0,
                catch_up_speed: 2.2,
                reverse_every: (3.0, 7.0),
                attack_range_factor: 1.8,
                breath_telegraph: 0.45,
                charge_telegraph: 0.75,
                charge_speed_factor: 4.0,
                charge_speed_limits: (150.0, 210.0),
                charge_overshoot: 70.0,
                charge_max_seconds: 1.6,
                charge_every: (9.0, 12.0),
                breath_after_charge: 0.8,
                enraged_speed: 1.35,
                enraged_breath_rate: 1.25,
                first_summon_delay: 2.5,
                summon_every: 7.0,
                summon_cap: 10,
                summon_ring: (28.0, 56.0),
                summon_pack: (2, 3),
            }
        );

        // The shipped file without the block.
        let start =
            SHIPPED_BESTIARY.find("    // What every boss of a pattern shares").expect("a boss_rules block");
        let end = SHIPPED_BESTIARY[start..].find("\n    ),\n").expect("the block's end") + start + 8;
        let text = format!("{}{}", &SHIPPED_BESTIARY[..start], &SHIPPED_BESTIARY[end..]);
        assert!(!text.contains("boss_rules"));
        assert_eq!(Bestiary::from_ron(&text), Ok(bestiary.clone()));

        // A partial block keeps the shipped numbers it leaves out.
        let partial =
            SHIPPED_BESTIARY.replacen("shot_lifetime: 3.0,", "", 1).replacen("summon_pack: (2, 3),", "", 1);
        assert!(!partial.contains("shot_lifetime:") && !partial.contains("summon_pack:"));
        assert_eq!(Bestiary::from_ron(&partial), Ok(bestiary));
    }

    #[test]
    fn elder_dragon_rules_are_checked() {
        assert_eq!(
            refused(|d| d.breath_telegraph = 0.0),
            "boss_rules.dragon: breath_telegraph must be above 0, got 0"
        );
        assert!(refused(|d| d.shot_knockback = f32::NAN).starts_with("boss_rules.dragon: shot_knockback"));
        assert!(refused(|d| d.orbit_slack = -1.0).starts_with("boss_rules.dragon: orbit_slack"));
        assert_eq!(
            refused(|d| d.charge_speed_limits = (210.0, 150.0)),
            "boss_rules.dragon: charge_speed_limits must be (least, most), got (210, 150)"
        );
        assert!(refused(|d| d.charge_every = (0.0, 12.0)).starts_with("boss_rules.dragon: charge_every"));
        assert!(refused(|d| d.summon_ring = (56.0, 28.0)).starts_with("boss_rules.dragon: summon_ring"));
        assert!(refused(|d| d.summon_pack = (0, 3)).starts_with("boss_rules.dragon: summon_pack"));
        assert!(refused(|d| d.summon_pack = (4, 3)).starts_with("boss_rules.dragon: summon_pack"));
        assert_eq!(
            refused(|d| d.meteor_turn = f32::INFINITY),
            "boss_rules.dragon: meteor_turn must be a number, got inf"
        );
        let unknown = SHIPPED_BESTIARY.replacen("shot_radius: 4.0,", "shot_radius: 4.0, wings: 2.0,", 1);
        assert!(Bestiary::from_ron(&unknown).is_err());
    }

    #[test]
    fn a_charge_stays_within_its_limits() {
        let rules = DragonRules::default();
        let (low, high) = rules.charge_speed_limits;
        for cruise in [0.0, 1.0, 20.0, 40.0, 45.0, 52.0, 80.0, 1_000.0] {
            let speed = rules.charge_speed(cruise);
            assert!((low..=high).contains(&speed), "cruise {cruise} charges at {speed}");
        }
        assert_eq!(rules.charge_speed(45.0), 45.0 * rules.charge_speed_factor);
    }
}
