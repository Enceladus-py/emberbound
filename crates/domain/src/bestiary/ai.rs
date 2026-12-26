//! How every lesser monster hunts, whatever its kind: the numbers its
//! behaviour shares with every other monster of that behaviour (how a
//! walker rounds a tree, how far a skirmisher backs off, how a pack circles,
//! how a burrower dives, how a leech clings, how the horde keeps apart).
//! Each monster's own numbers (its speed, its shot, a pack's size, a
//! wisp's fade) stay in its [`MonsterSpec`](super::MonsterSpec).
//!
//! This is the `ai` block of `assets/data/bestiary.ron`, read into
//! [`MonsterAi`]. A file without it, or with any block or field left out,
//! plays the shipped numbers.

use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

use crate::tuning::{TuningError, check_numbers};

/// The numbers every lesser monster's behaviour shares (the `ai` block of
/// the bestiary). Left out, a block keeps the shipped numbers.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MonsterAi {
    pub steering: Steering,
    pub swoop: SwoopAi,
    pub skirmish: SkirmishAi,
    pub lunge: LungeAi,
    pub pack: PackAi,
    pub burrow: BurrowAi,
    pub latch: LatchAi,
    pub evade: EvadeAi,
    pub ground: GroundAi,
    pub crowd: CrowdAi,
}

/// How a walker gets round what is in its way, without path-finding:
/// moving less than `blocked_fraction` of the step it meant to take counts
/// as blocked, and it then sidesteps for `detour_seconds`, keeping
/// `forward_bias` of its heading. A chaser, a surfaced burrower and a
/// drifting blinker stop pushing within `arrive_distance` of the hero, so
/// they bite from the side instead of standing on them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Steering {
    pub blocked_fraction: f32,
    pub detour_seconds: f32,
    pub forward_bias: f32,
    pub arrive_distance: f32,
}

impl Default for Steering {
    fn default() -> Self {
        Self { blocked_fraction: 0.35, detour_seconds: 0.55, forward_bias: 0.25, arrive_distance: 8.0 }
    }
}

/// A swooper weaves at the hero: its heading swings up to `weave_angle`
/// (radians) either side of them, `weave_rate` radians of the weave a
/// second.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SwoopAi {
    pub weave_rate: f32,
    pub weave_angle: f32,
}

impl Default for SwoopAi {
    fn default() -> Self {
        Self { weave_rate: 3.2, weave_angle: 0.9 }
    }
}

/// A skirmisher backs off when the hero is closer than `retreat_fraction`
/// of its preferred distance and closes in beyond `approach_fraction` of
/// it, strafing with `strafe_weight` of its movement sideways and changing
/// sides every `strafe_switch` (shortest, longest) seconds. It shoots only
/// within `shot_range` times its preferred distance; its first shot comes
/// after `first_shot` (a share of its cooldown, least and most) so a pack
/// does not fire in volleys. It stands and stretches for `raise` seconds
/// before it throws, and none raises its arm within `turns` seconds of
/// another, so a crowd throws one by one (#626). Its shot (stone, arrow, spit or fireball)
/// knocks back `shot_knockback`, is `shot_radius` wide and flies for
/// `shot_lifetime` seconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SkirmishAi {
    pub retreat_fraction: f32,
    pub approach_fraction: f32,
    pub shot_range: f32,
    pub strafe_weight: f32,
    pub strafe_switch: (f32, f32),
    pub first_shot: (f32, f32),
    pub shot_knockback: f32,
    pub shot_radius: f32,
    pub shot_lifetime: f32,
    pub raise: f32,
    pub turns: f32,
}

impl Default for SkirmishAi {
    fn default() -> Self {
        Self {
            retreat_fraction: 0.7,
            approach_fraction: 1.05,
            shot_range: 1.3,
            strafe_weight: 0.45,
            strafe_switch: (1.5, 3.5),
            first_shot: (0.4, 1.2),
            shot_knockback: 60.0,
            shot_radius: 3.0,
            shot_lifetime: 2.0,
            raise: 0.35,
            turns: 0.45,
        }
    }
}

/// A lunger winds up once it is within `trigger_distance` of the hero, and
/// catches its breath for `recover_seconds` after a dash.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LungeAi {
    pub trigger_distance: f32,
    pub recover_seconds: f32,
}

impl Default for LungeAi {
    fn default() -> Self {
        Self { trigger_distance: 60.0, recover_seconds: 0.6 }
    }
}

/// How a pack hunts round its circle: a wolf within `gather_reach` times
/// the circle's radius counts as close, so its pack may rush; beyond
/// `far_reach` times it follows the route to the hero instead of running
/// for its place; a pack kept from gathering by a straggler rushes anyway
/// after `patience` times its circling time. Its places run round the hero
/// at `orbit_rate` radians a second, and a wolf eases into its place over
/// `radial_ease` (off the circle) and `arc_ease` (along it) world units.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PackAi {
    pub gather_reach: f32,
    pub far_reach: f32,
    pub patience: f32,
    pub orbit_rate: f32,
    pub radial_ease: f32,
    pub arc_ease: f32,
}

impl Default for PackAi {
    fn default() -> Self {
        Self {
            gather_reach: 1.35,
            far_reach: 1.8,
            patience: 3.0,
            orbit_rate: 0.7,
            radial_ease: 12.0,
            arc_ease: 18.0,
        }
    }
}

/// A burrower's mound stops and trembles once it is within
/// `strike_distance` under the hero, and stays under at most `max_under`
/// seconds, so a hero it cannot catch still sees it come up.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BurrowAi {
    pub strike_distance: f32,
    pub max_under: f32,
}

impl Default for BurrowAi {
    fn default() -> Self {
        Self { strike_distance: 10.0, max_under: 6.0 }
    }
}

/// A leech latches on once it is within `reach` of touching the hero, clings
/// `cling` of the hero's radius inside their body, and once shaken off waits
/// `shaken` seconds before it can latch again.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LatchAi {
    pub reach: f32,
    pub cling: f32,
    pub shaken: f32,
}

impl Default for LatchAi {
    fn default() -> Self {
        Self { reach: 1.0, cling: 0.7, shaken: 1.2 }
    }
}

/// A monster that evades blinks away from the hero, turning at most
/// `swerve` radians either way from straight away.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EvadeAi {
    pub swerve: f32,
}

impl Default for EvadeAi {
    fn default() -> Self {
        Self { swerve: 0.6 }
    }
}

/// What monsters leave on the ground: a frost slime's ice chills the hero
/// for `ice_linger` seconds after they step off it, and a venomous
/// skirmisher's spit leaves a puddle `puddle_radius` wide for
/// `puddle_seconds`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GroundAi {
    pub ice_linger: f32,
    pub puddle_radius: f32,
    pub puddle_seconds: f32,
}

impl Default for GroundAi {
    fn default() -> Self {
        Self { ice_linger: 0.25, puddle_radius: 10.0, puddle_seconds: 4.0 }
    }
}

/// Overlapping monsters push each other apart at up to `push_speed` world
/// units a second, keeping `personal_space` beyond their two radii.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CrowdAi {
    pub push_speed: f32,
    pub personal_space: f32,
}

impl Default for CrowdAi {
    fn default() -> Self {
        Self { push_speed: 36.0, personal_space: 2.0 }
    }
}

impl MonsterAi {
    /// Checks every number is finite and in range, and every range in order.
    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        let ordered = |name: &str, field: &str, (least, most): (f32, f32), positive: bool| {
            check_numbers(name, &[(field, least, positive), (field, most, positive)])?;
            if least > most {
                return fail(format!("{name}: {field} must be (least, most), got ({least}, {most})"));
            }
            Ok(())
        };
        let Steering { blocked_fraction, detour_seconds, forward_bias, arrive_distance } = self.steering;
        check_numbers(
            "ai.steering",
            &[
                ("blocked_fraction", blocked_fraction, false),
                ("detour_seconds", detour_seconds, false),
                ("forward_bias", forward_bias, false),
                ("arrive_distance", arrive_distance, false),
            ],
        )?;
        if blocked_fraction > 1.0 {
            return fail(format!("ai.steering: blocked_fraction must be 1 or less, got {blocked_fraction}"));
        }
        let SwoopAi { weave_rate, weave_angle } = self.swoop;
        check_numbers("ai.swoop", &[("weave_rate", weave_rate, false), ("weave_angle", weave_angle, false)])?;
        if weave_angle > PI {
            return fail(format!("ai.swoop: weave_angle must be pi or less, got {weave_angle}"));
        }
        let skirmish = &self.skirmish;
        check_numbers(
            "ai.skirmish",
            &[
                ("retreat_fraction", skirmish.retreat_fraction, true),
                ("approach_fraction", skirmish.approach_fraction, true),
                ("shot_range", skirmish.shot_range, true),
                ("strafe_weight", skirmish.strafe_weight, false),
                ("shot_knockback", skirmish.shot_knockback, false),
                ("shot_radius", skirmish.shot_radius, true),
                ("shot_lifetime", skirmish.shot_lifetime, true),
                ("raise", skirmish.raise, false),
                ("turns", skirmish.turns, false),
            ],
        )?;
        if skirmish.retreat_fraction > skirmish.approach_fraction {
            return fail(format!(
                "ai.skirmish: retreat_fraction must be at most approach_fraction, got {} and {}",
                skirmish.retreat_fraction, skirmish.approach_fraction
            ));
        }
        ordered("ai.skirmish", "strafe_switch", skirmish.strafe_switch, true)?;
        ordered("ai.skirmish", "first_shot", skirmish.first_shot, false)?;
        let LungeAi { trigger_distance, recover_seconds } = self.lunge;
        check_numbers(
            "ai.lunge",
            &[("trigger_distance", trigger_distance, true), ("recover_seconds", recover_seconds, false)],
        )?;
        let pack = &self.pack;
        check_numbers(
            "ai.pack",
            &[
                ("gather_reach", pack.gather_reach, true),
                ("far_reach", pack.far_reach, true),
                ("patience", pack.patience, true),
                ("orbit_rate", pack.orbit_rate, false),
                ("radial_ease", pack.radial_ease, true),
                ("arc_ease", pack.arc_ease, true),
            ],
        )?;
        let BurrowAi { strike_distance, max_under } = self.burrow;
        check_numbers(
            "ai.burrow",
            &[("strike_distance", strike_distance, false), ("max_under", max_under, true)],
        )?;
        let LatchAi { reach, cling, shaken } = self.latch;
        check_numbers(
            "ai.latch",
            &[("reach", reach, false), ("cling", cling, false), ("shaken", shaken, false)],
        )?;
        let EvadeAi { swerve } = self.evade;
        check_numbers("ai.evade", &[("swerve", swerve, false)])?;
        if swerve > PI {
            return fail(format!("ai.evade: swerve must be pi or less, got {swerve}"));
        }
        let GroundAi { ice_linger, puddle_radius, puddle_seconds } = self.ground;
        check_numbers(
            "ai.ground",
            &[
                ("ice_linger", ice_linger, false),
                ("puddle_radius", puddle_radius, true),
                ("puddle_seconds", puddle_seconds, true),
            ],
        )?;
        let CrowdAi { push_speed, personal_space } = self.crowd;
        check_numbers(
            "ai.crowd",
            &[("push_speed", push_speed, false), ("personal_space", personal_space, false)],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bestiary::{Bestiary, SHIPPED_BESTIARY};

    /// The block as it was before it was data: the consts the monster AI
    /// systems kept in code.
    fn old_consts() -> MonsterAi {
        MonsterAi {
            steering: Steering {
                blocked_fraction: 0.35,
                detour_seconds: 0.55,
                forward_bias: 0.25,
                arrive_distance: 8.0,
            },
            swoop: SwoopAi { weave_rate: 3.2, weave_angle: 0.9 },
            skirmish: SkirmishAi {
                retreat_fraction: 0.7,
                approach_fraction: 1.05,
                shot_range: 1.3,
                strafe_weight: 0.45,
                strafe_switch: (1.5, 3.5),
                first_shot: (0.4, 1.2),
                shot_knockback: 60.0,
                shot_radius: 3.0,
                shot_lifetime: 2.0,
                raise: 0.35,
                turns: 0.45,
            },
            lunge: LungeAi { trigger_distance: 60.0, recover_seconds: 0.6 },
            pack: PackAi {
                gather_reach: 1.35,
                far_reach: 1.8,
                patience: 3.0,
                orbit_rate: 0.7,
                radial_ease: 12.0,
                arc_ease: 18.0,
            },
            burrow: BurrowAi { strike_distance: 10.0, max_under: 6.0 },
            latch: LatchAi { reach: 1.0, cling: 0.7, shaken: 1.2 },
            evade: EvadeAi { swerve: 0.6 },
            ground: GroundAi { ice_linger: 0.25, puddle_radius: 10.0, puddle_seconds: 4.0 },
            crowd: CrowdAi { push_speed: 36.0, personal_space: 2.0 },
        }
    }

    /// The monster AI's shared numbers are data; a file without the block,
    /// or with fields left out, plays exactly as the shipped one.
    #[test]
    fn monster_ai_is_data_with_the_old_numbers_as_defaults() {
        let bestiary = Bestiary::shipped();
        assert_eq!(bestiary.ai, MonsterAi::default());
        assert_eq!(MonsterAi::default(), old_consts());

        // The shipped file without the block.
        let start = SHIPPED_BESTIARY.find("    // How every lesser monster hunts").expect("an ai block");
        let end = SHIPPED_BESTIARY.find("    monsters: [").expect("the monsters");
        let text = format!("{}{}", &SHIPPED_BESTIARY[..start], &SHIPPED_BESTIARY[end..]);
        assert!(!text.contains("ai:") && !text.contains("blocked_fraction"), "{}", &text[..start + 40]);
        assert_eq!(Bestiary::from_ron(&text), Ok(bestiary.clone()));

        // A partial block keeps the shipped numbers it leaves out: a field
        // and a whole sub-block.
        let partial = SHIPPED_BESTIARY.replacen("orbit_rate: 0.7,", "", 1);
        let crowd = partial.find("        crowd: (").expect("a crowd block");
        let crowd_end = crowd + partial[crowd..].find("),\n").expect("its end") + 3;
        let partial = format!("{}{}", &partial[..crowd], &partial[crowd_end..]);
        assert!(!partial.contains("orbit_rate:") && !partial.contains("push_speed:"));
        assert_eq!(Bestiary::from_ron(&partial), Ok(bestiary));
    }

    fn refused(edit: impl FnOnce(&mut MonsterAi)) -> String {
        let mut bestiary = Bestiary::shipped();
        edit(&mut bestiary.ai);
        let text = ron::ser::to_string(&bestiary).unwrap();
        Bestiary::from_ron(&text).expect_err("should be refused").0
    }

    #[test]
    fn monster_ai_numbers_are_checked() {
        assert_eq!(
            refused(|ai| ai.steering.blocked_fraction = 1.5),
            "ai.steering: blocked_fraction must be 1 or less, got 1.5"
        );
        assert!(
            refused(|ai| ai.steering.detour_seconds = f32::NAN).starts_with("ai.steering: detour_seconds")
        );
        assert!(refused(|ai| ai.swoop.weave_angle = 4.0).starts_with("ai.swoop: weave_angle"));
        assert!(
            refused(|ai| ai.skirmish.retreat_fraction = 1.2).starts_with("ai.skirmish: retreat_fraction")
        );
        assert_eq!(
            refused(|ai| ai.skirmish.strafe_switch = (3.5, 1.5)),
            "ai.skirmish: strafe_switch must be (least, most), got (3.5, 1.5)"
        );
        assert_eq!(
            refused(|ai| ai.skirmish.strafe_switch = (0.0, 1.5)),
            "ai.skirmish: strafe_switch must be above 0, got 0"
        );
        assert!(refused(|ai| ai.skirmish.first_shot = (-0.1, 1.0)).starts_with("ai.skirmish: first_shot"));
        assert_eq!(
            refused(|ai| ai.skirmish.shot_radius = 0.0),
            "ai.skirmish: shot_radius must be above 0, got 0"
        );
        assert!(refused(|ai| ai.lunge.trigger_distance = 0.0).starts_with("ai.lunge: trigger_distance"));
        assert!(refused(|ai| ai.pack.radial_ease = 0.0).starts_with("ai.pack: radial_ease"));
        assert!(refused(|ai| ai.pack.patience = -1.0).starts_with("ai.pack: patience"));
        assert!(refused(|ai| ai.burrow.max_under = 0.0).starts_with("ai.burrow: max_under"));
        assert!(refused(|ai| ai.latch.shaken = f32::INFINITY).starts_with("ai.latch: shaken"));
        assert!(refused(|ai| ai.evade.swerve = 3.5).starts_with("ai.evade: swerve"));
        assert!(refused(|ai| ai.ground.puddle_seconds = 0.0).starts_with("ai.ground: puddle_seconds"));
        assert!(refused(|ai| ai.crowd.personal_space = -1.0).starts_with("ai.crowd: personal_space"));
        // Unknown fields are refused, in a block and in a sub-block.
        let typo = SHIPPED_BESTIARY.replacen("push_speed:", "push_sped:", 1);
        assert!(Bestiary::from_ron(&typo).unwrap_err().0.contains("push_sped"));
    }
}
