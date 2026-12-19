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
    /// The brutes' (the `Brute` pattern's).
    #[serde(default)]
    pub brute: BruteRules,
    /// The summoners' (the `Summoner` pattern's, the Frost shaman's ice
    /// walls included).
    #[serde(default)]
    pub summoner: SummonerRules,
    /// The sentinels' (the `Sentinel` pattern's).
    #[serde(default)]
    pub sentinel: SentinelRules,
    /// The hydra's (the `Hydra` pattern's).
    #[serde(default)]
    pub hydra: HydraRules,
    /// The burrowers' (the `Burrower` pattern's).
    #[serde(default)]
    pub burrower: BurrowerRules,
}

impl BossRules {
    /// Checks every number is in range.
    pub fn validate(&self) -> Result<(), TuningError> {
        self.dragon.validate()?;
        self.brute.validate()?;
        self.summoner.validate()?;
        self.sentinel.validate()?;
        self.hydra.validate()?;
        self.burrower.validate()
    }
}

/// Checks a ring of places round a boss is (nearest, farthest), both above 0.
fn check_ring(name: &str, field: &str, (near, far): (f32, f32)) -> Result<(), TuningError> {
    check_numbers(name, &[(field, near, true), (field, far, true)])?;
    if near > far {
        return Err(TuningError(format!("{name}: {field} must be (nearest, farthest), got ({near}, {far})")));
    }
    Ok(())
}

/// How a boss's shots fly: how far one throws the hero back, how wide it
/// is and how long it flies.
fn check_shots(
    name: &str,
    field: &str,
    knockback: f32,
    radius: f32,
    lifetime: f32,
) -> Result<(), TuningError> {
    check_numbers(
        name,
        &[
            (&format!("{field}_knockback"), knockback, false),
            (&format!("{field}_radius"), radius, true),
            (&format!("{field}_lifetime"), lifetime, true),
        ],
    )
}

/// How every brute's ring of shards flies (`shard_knockback`,
/// `shard_radius`, `shard_lifetime`), where what it calls comes up (in
/// `call_ring` round it, nearest and farthest, or where no ground fits
/// there in `call_ring_wide`) and how long a lava crack glows before it
/// burns (`crack_opening`, seconds).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct BruteRules {
    pub shard_knockback: f32,
    pub shard_radius: f32,
    pub shard_lifetime: f32,
    pub call_ring: (f32, f32),
    pub call_ring_wide: (f32, f32),
    pub crack_opening: f32,
}

impl Default for BruteRules {
    fn default() -> Self {
        Self {
            shard_knockback: 90.0,
            shard_radius: 4.0,
            shard_lifetime: 2.6,
            call_ring: (24.0, 60.0),
            call_ring_wide: (60.0, 140.0),
            crack_opening: 0.4,
        }
    }
}

impl BruteRules {
    fn validate(&self) -> Result<(), TuningError> {
        let name = "boss_rules.brute";
        check_shots(name, "shard", self.shard_knockback, self.shard_radius, self.shard_lifetime)?;
        check_ring(name, "call_ring", self.call_ring)?;
        check_ring(name, "call_ring_wide", self.call_ring_wide)?;
        check_numbers(name, &[("crack_opening", self.crack_opening, false)])
    }
}

/// How every summoner's bolts fly (`bolt_knockback`, `bolt_radius`,
/// `bolt_lifetime`); how it keeps its distance: it backs off or drifts in
/// once the hero is `keep_slack` nearer or farther than its `keep_away`,
/// and in between circles at `circle_pace` of its speed; where what it
/// raises comes up (in `raise_ring` round it, nearest and farthest, or
/// where no ground fits there in `raise_ring_wide`); the hero `portal_left_behind`
/// times its ring's size from every portal has left them behind (they open
/// again round the hero); and no ice wall rises while the hero is within
/// `wall_near_gaps` gaps between pillars of it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SummonerRules {
    pub bolt_knockback: f32,
    pub bolt_radius: f32,
    pub bolt_lifetime: f32,
    pub keep_slack: f32,
    pub circle_pace: f32,
    pub raise_ring: (f32, f32),
    pub raise_ring_wide: (f32, f32),
    pub portal_left_behind: f32,
    pub wall_near_gaps: f32,
}

impl Default for SummonerRules {
    fn default() -> Self {
        Self {
            bolt_knockback: 80.0,
            bolt_radius: 4.0,
            bolt_lifetime: 3.0,
            keep_slack: 16.0,
            circle_pace: 0.6,
            raise_ring: (22.0, 60.0),
            raise_ring_wide: (60.0, 140.0),
            portal_left_behind: 2.0,
            wall_near_gaps: 3.0,
        }
    }
}

impl SummonerRules {
    fn validate(&self) -> Result<(), TuningError> {
        let name = "boss_rules.summoner";
        check_shots(name, "bolt", self.bolt_knockback, self.bolt_radius, self.bolt_lifetime)?;
        check_ring(name, "raise_ring", self.raise_ring)?;
        check_ring(name, "raise_ring_wide", self.raise_ring_wide)?;
        check_numbers(
            name,
            &[
                ("keep_slack", self.keep_slack, false),
                ("circle_pace", self.circle_pace, false),
                ("portal_left_behind", self.portal_left_behind, true),
                ("wall_near_gaps", self.wall_near_gaps, false),
            ],
        )
    }
}

/// How far every sentinel's beam throws the hero back.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SentinelRules {
    pub beam_knockback: f32,
}

impl Default for SentinelRules {
    fn default() -> Self {
        Self { beam_knockback: 120.0 }
    }
}

impl SentinelRules {
    fn validate(&self) -> Result<(), TuningError> {
        check_numbers("boss_rules.sentinel", &[("beam_knockback", self.beam_knockback, false)])
    }
}

/// How every hydra's heads spit (`spit_knockback`, `spit_radius`,
/// `spit_lifetime`), how far beyond its heads' reach (neck and head) it
/// stops coming on while a head stands (`reach_slack`), and how its heads
/// sway from side to side, out of step with each other: `sway` radians,
/// `sway_rate` times a second (where a head is, it spits from and is
/// struck).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct HydraRules {
    pub spit_knockback: f32,
    pub spit_radius: f32,
    pub spit_lifetime: f32,
    pub reach_slack: f32,
    pub sway: f32,
    pub sway_rate: f32,
}

impl Default for HydraRules {
    fn default() -> Self {
        Self {
            spit_knockback: 70.0,
            spit_radius: 4.0,
            spit_lifetime: 3.0,
            reach_slack: 4.0,
            sway: 0.12,
            sway_rate: 0.7,
        }
    }
}

impl HydraRules {
    fn validate(&self) -> Result<(), TuningError> {
        let name = "boss_rules.hydra";
        check_shots(name, "spit", self.spit_knockback, self.spit_radius, self.spit_lifetime)?;
        check_numbers(
            name,
            &[
                ("reach_slack", self.reach_slack, false),
                ("sway", self.sway, false),
                ("sway_rate", self.sway_rate, false),
            ],
        )
    }
}

/// How every burrower's spit flies (`spit_knockback`, `spit_radius`,
/// `spit_lifetime`); under the sand it breaks out once within
/// `strike_distance` of the hero, and above it stops coming on within
/// `arrive_distance`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct BurrowerRules {
    pub spit_knockback: f32,
    pub spit_radius: f32,
    pub spit_lifetime: f32,
    pub strike_distance: f32,
    pub arrive_distance: f32,
}

impl Default for BurrowerRules {
    fn default() -> Self {
        Self {
            spit_knockback: 70.0,
            spit_radius: 4.0,
            spit_lifetime: 2.6,
            strike_distance: 12.0,
            arrive_distance: 16.0,
        }
    }
}

impl BurrowerRules {
    fn validate(&self) -> Result<(), TuningError> {
        let name = "boss_rules.burrower";
        check_shots(name, "spit", self.spit_knockback, self.spit_radius, self.spit_lifetime)?;
        check_numbers(
            name,
            &[
                ("strike_distance", self.strike_distance, false),
                ("arrive_distance", self.arrive_distance, false),
            ],
        )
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
        // (Only within the block: the monsters' `ai` block has a `shot_lifetime` of its own.)
        let (head, block) =
            SHIPPED_BESTIARY.split_at(SHIPPED_BESTIARY.find("boss_rules:").expect("the block"));
        let block = block.replacen("shot_lifetime: 3.0,", "", 1).replacen("summon_pack: (2, 3),", "", 1);
        assert!(!block.contains("shot_lifetime:") && !block.contains("summon_pack:"));
        let partial = format!("{head}{block}");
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

    /// The other patterns' shared numbers are data too; a file without
    /// their blocks plays exactly as the shipped one.
    #[test]
    fn the_other_patterns_rules_are_data_with_the_old_numbers_as_defaults() {
        let bestiary = Bestiary::shipped();
        assert_eq!(
            BruteRules::default(),
            BruteRules {
                shard_knockback: 90.0,
                shard_radius: 4.0,
                shard_lifetime: 2.6,
                call_ring: (24.0, 60.0),
                call_ring_wide: (60.0, 140.0),
                crack_opening: 0.4,
            }
        );
        assert_eq!(
            SummonerRules::default(),
            SummonerRules {
                bolt_knockback: 80.0,
                bolt_radius: 4.0,
                bolt_lifetime: 3.0,
                keep_slack: 16.0,
                circle_pace: 0.6,
                raise_ring: (22.0, 60.0),
                raise_ring_wide: (60.0, 140.0),
                portal_left_behind: 2.0,
                wall_near_gaps: 3.0,
            }
        );
        assert_eq!(SentinelRules::default(), SentinelRules { beam_knockback: 120.0 });
        assert_eq!(
            HydraRules::default(),
            HydraRules {
                spit_knockback: 70.0,
                spit_radius: 4.0,
                spit_lifetime: 3.0,
                reach_slack: 4.0,
                sway: 0.12,
                sway_rate: 0.7,
            }
        );
        assert_eq!(
            BurrowerRules::default(),
            BurrowerRules {
                spit_knockback: 70.0,
                spit_radius: 4.0,
                spit_lifetime: 2.6,
                strike_distance: 12.0,
                arrive_distance: 16.0,
            }
        );

        // The shipped file with only the dragons' block.
        let start = SHIPPED_BESTIARY.find("        // The brutes").expect("a brute block");
        let end = SHIPPED_BESTIARY.rfind("\n    ),\n").expect("the block's end") + 1;
        let text = format!("{}{}", &SHIPPED_BESTIARY[..start], &SHIPPED_BESTIARY[end..]);
        assert!(
            ["brute:", "summoner:", "sentinel:", "hydra:", "burrower:"].iter().all(|key| !text.contains(key))
        );
        assert!(text.contains("dragon: ("));
        assert_eq!(Bestiary::from_ron(&text), Ok(bestiary.clone()));

        // Partial blocks keep the shipped numbers they leave out.
        // (Only within the block: the monsters' `ai` block has an `arrive_distance` of its own.)
        let (head, block) =
            SHIPPED_BESTIARY.split_at(SHIPPED_BESTIARY.find("boss_rules:").expect("the block"));
        let block = block
            .replacen("crack_opening: 0.4,", "", 1)
            .replacen("wall_near_gaps: 3.0,", "", 1)
            .replacen("arrive_distance: 16.0,", "", 1);
        assert!(
            !["crack_opening:", "wall_near_gaps:", "arrive_distance:"].iter().any(|key| block.contains(key))
        );
        let partial = format!("{head}{block}");
        assert_eq!(Bestiary::from_ron(&partial), Ok(bestiary));
    }

    #[test]
    fn the_other_patterns_rules_are_checked() {
        let refused = |edit: fn(&mut BossRules)| {
            let mut rules = BossRules::default();
            edit(&mut rules);
            rules.validate().unwrap_err().0
        };
        assert_eq!(
            refused(|r| r.brute.shard_radius = 0.0),
            "boss_rules.brute: shard_radius must be above 0, got 0"
        );
        assert_eq!(
            refused(|r| r.brute.call_ring = (60.0, 24.0)),
            "boss_rules.brute: call_ring must be (nearest, farthest), got (60, 24)"
        );
        assert!(refused(|r| r.brute.crack_opening = -0.1).starts_with("boss_rules.brute: crack_opening"));
        assert!(
            refused(|r| r.summoner.bolt_lifetime = 0.0).starts_with("boss_rules.summoner: bolt_lifetime")
        );
        assert!(refused(|r| r.summoner.raise_ring_wide = (0.0, 140.0)).starts_with("boss_rules.summoner"));
        assert!(refused(|r| r.summoner.portal_left_behind = 0.0).starts_with("boss_rules.summoner"));
        assert!(
            refused(|r| r.summoner.circle_pace = f32::NAN).starts_with("boss_rules.summoner: circle_pace")
        );
        assert!(refused(|r| r.sentinel.beam_knockback = -1.0).starts_with("boss_rules.sentinel"));
        assert!(refused(|r| r.hydra.spit_knockback = f32::INFINITY).starts_with("boss_rules.hydra"));
        assert!(refused(|r| r.hydra.reach_slack = -4.0).starts_with("boss_rules.hydra: reach_slack"));
        assert!(refused(|r| r.hydra.sway_rate = f32::NAN).starts_with("boss_rules.hydra: sway_rate"));
        assert!(refused(|r| r.burrower.strike_distance = f32::NAN).starts_with("boss_rules.burrower"));
        let unknown =
            SHIPPED_BESTIARY.replacen("beam_knockback: 120.0,", "beam_knockback: 120.0, glare: 1.0,", 1);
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
