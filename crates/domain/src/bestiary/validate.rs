//! The checks a bestiary file must pass before a run can use it.

use super::*;
use crate::tuning::check_numbers;

impl Bestiary {
    /// Checks every kind is present once and no number is out of range.
    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        let DifficultyScaling { speed, contact_damage } = self.difficulty;
        check_numbers("difficulty", &[("speed", speed, false), ("contact_damage", contact_damage, false)])?;
        self.ai.validate()?;
        self.boss_rules.validate()?;
        for kind in MonsterKind::ALL {
            let count = self.monsters.iter().filter(|spec| spec.kind == kind).count();
            if count != 1 {
                return fail(format!("monsters: {kind:?} must appear once, found {count}"));
            }
        }
        for spec in &self.monsters {
            let mut numbers = vec![
                ("max_health", spec.max_health, true),
                ("speed", spec.speed, false),
                ("contact_damage", spec.contact_damage, false),
                ("armor", spec.armor, false),
                ("radius", spec.radius, true),
            ];
            if let Some(trail) = spec.ice_trail {
                numbers.extend([
                    ("ice_trail every", trail.every, true),
                    ("ice_trail radius", trail.radius, true),
                    ("ice_trail seconds", trail.seconds, true),
                ]);
                if !(0.0..1.0).contains(&trail.slow) {
                    return fail(format!(
                        "{:?}: ice_trail slow must be at least 0.0 and below 1.0, got {}",
                        spec.kind, trail.slow
                    ));
                }
            }
            if let Some(venom) = spec.venom {
                numbers.extend([
                    ("venom per_second", venom.per_second, true),
                    ("venom seconds", venom.seconds, true),
                ]);
            }
            if spec.latches && spec.venom.is_none() {
                return fail(format!("{:?}: a latcher drains by its venom, and has none", spec.kind));
            }
            if let Some(shield) = spec.shield {
                numbers.push(("shield turn", shield.turn, true));
                if !(shield.arc > 0.0 && shield.arc < 180.0) {
                    return fail(format!(
                        "{:?}: a shield's arc must be above 0 and below 180 degrees, got {}",
                        spec.kind, shield.arc
                    ));
                }
                // At 0 a hero who stands in front of it could never hurt it.
                if !(shield.through > 0.0 && shield.through <= 1.0) {
                    return fail(format!(
                        "{:?}: a shield's through must be above 0.0 and at most 1.0, got {}",
                        spec.kind, shield.through
                    ));
                }
            }
            if let Some(burst) = spec.bursts {
                numbers.extend([
                    ("bursts within", burst.within, true),
                    ("bursts fuse", burst.fuse, true),
                    ("bursts radius", burst.radius, true),
                    ("bursts damage", burst.damage, true),
                    ("bursts knockback", burst.knockback, false),
                ]);
            }
            if let Some(drum) = spec.drums {
                numbers.extend([("drums radius", drum.radius, true), ("drums every", drum.every, true)]);
                if !(1.0..=2.0).contains(&drum.haste) {
                    return fail(format!(
                        "{:?}: a drum's haste must be 1.0 to 2.0, got {}",
                        spec.kind, drum.haste
                    ));
                }
            }
            if let Some(split) = spec.splits {
                if split.into == 0 || split.into > MAX_SPLIT {
                    return fail(format!(
                        "{:?}: a split must break into 1 to {MAX_SPLIT}, got {}",
                        spec.kind, split.into
                    ));
                }
                for (field, share) in [("size", split.size), ("health", split.health)] {
                    if !(share > 0.0 && share <= 1.0) {
                        return fail(format!(
                            "{:?}: a split's {field} must be above 0 and at most 1, got {share}",
                            spec.kind
                        ));
                    }
                }
            }
            if let Some(evade) = spec.evades {
                numbers.extend([
                    ("evades distance", evade.distance, true),
                    ("evades fade", evade.fade, true),
                    ("evades rest", evade.rest, false),
                ]);
            }
            if let Some((least, most)) = spec.swarm {
                if spec.behavior.pack_size().is_some() {
                    return fail(format!("{:?}: a pack hunter cannot also come in a swarm", spec.kind));
                }
                if least == 0 || least > most || most > MAX_PACK {
                    return fail(format!(
                        "{:?}: a swarm's size must be 1 to {MAX_PACK}, the least first, got ({least}, {most})",
                        spec.kind
                    ));
                }
            }
            match spec.behavior {
                Behavior::Chase | Behavior::Swoop => {}
                Behavior::Burrow { burrow_speed, windup, surface_time } => numbers.extend([
                    ("burrow_speed", burrow_speed, true),
                    ("windup", windup, false),
                    ("surface_time", surface_time, false),
                ]),
                Behavior::Blink { rest, fade, distance, strike_speed, strike_time } => numbers.extend([
                    ("rest", rest, false),
                    ("fade", fade, true),
                    ("distance", distance, true),
                    ("strike_speed", strike_speed, true),
                    ("strike_time", strike_time, true),
                ]),
                Behavior::Skirmish { preferred_distance, shot_cooldown, shot_damage, shot_speed } => {
                    numbers.extend([
                        ("preferred_distance", preferred_distance, false),
                        ("shot_cooldown", shot_cooldown, true),
                        ("shot_damage", shot_damage, false),
                        ("shot_speed", shot_speed, true),
                    ]);
                }
                Behavior::Lunge { windup, lunge_speed, lunge_time, knockback } => {
                    numbers.extend([
                        ("windup", windup, false),
                        ("lunge_speed", lunge_speed, true),
                        ("lunge_time", lunge_time, true),
                    ]);
                    if let Some(knockback) = knockback {
                        numbers.push(("knockback", knockback, false));
                    }
                }
                Behavior::Pack {
                    size: (least, most),
                    circle_distance,
                    circle_time,
                    rush_speed,
                    rush_time,
                } => {
                    numbers.extend([
                        ("circle_distance", circle_distance, true),
                        ("circle_time", circle_time, false),
                        ("rush_speed", rush_speed, true),
                        ("rush_time", rush_time, true),
                    ]);
                    if least == 0 || least > most || most > MAX_PACK {
                        return fail(format!(
                            "{:?}: a pack's size must be 1 to {MAX_PACK}, the least first, got ({least}, {most})",
                            spec.kind
                        ));
                    }
                }
            }
            check_numbers(&format!("{:?}", spec.kind), &numbers)?;
        }
        for kind in BossKind::ALL {
            let count = self.dragons.iter().filter(|spec| spec.kind == kind).count();
            if count != 1 {
                return fail(format!("dragons: {kind:?} must appear once, found {count}"));
            }
        }
        for spec in &self.dragons {
            let name = format!("{:?}", spec.kind);
            check_numbers(
                &name,
                &[
                    ("max_health", spec.max_health, true),
                    ("speed", spec.speed, false),
                    ("contact_damage", spec.contact_damage, false),
                    ("armor", spec.armor, false),
                    ("radius", spec.radius, true),
                ],
            )?;
            match spec.pattern {
                BossPattern::Dragon(pattern) => {
                    check_numbers(
                        &name,
                        &[
                            ("orbit_distance", pattern.orbit_distance, false),
                            ("breath_damage", pattern.breath_damage, false),
                            ("breath_spread_degrees", pattern.breath_spread_degrees, false),
                            ("breath_cooldown", pattern.breath_cooldown, true),
                            ("projectile_speed", pattern.projectile_speed, true),
                            ("nova_cooldown", pattern.nova_cooldown, true),
                        ],
                    )?;
                    if pattern.breath_projectiles == 0 {
                        return fail(format!("{name}: breath_projectiles must be at least 1"));
                    }
                    if pattern.nova_projectiles == 0 {
                        return fail(format!("{name}: nova_projectiles must be at least 1"));
                    }
                    if let Some(blizzard) = pattern.blizzard {
                        check_numbers(
                            &name,
                            &[
                                ("blizzard view", blizzard.view, true),
                                ("blizzard sweep_every", blizzard.sweep_every, true),
                                ("blizzard sweep_degrees", blizzard.sweep_degrees, false),
                                ("blizzard sweep_seconds", blizzard.sweep_seconds, true),
                            ],
                        )?;
                        if !(blizzard.below > 0.0 && blizzard.below < 1.0) {
                            return fail(format!(
                                "{name}: blizzard below must be above 0.0 and below 1.0, got {}",
                                blizzard.below
                            ));
                        }
                        if blizzard.sweep_shots == 0 {
                            return fail(format!("{name}: blizzard sweep_shots must be at least 1"));
                        }
                    }
                    if let Some(meteors) = pattern.meteors {
                        check_numbers(
                            &name,
                            &[
                                ("meteors every", meteors.every, true),
                                ("meteors spread", meteors.spread, false),
                                ("meteors warn", meteors.warn, true),
                                ("meteors radius", meteors.radius, true),
                                ("meteors damage", meteors.damage, false),
                                ("meteors enraged_haste", meteors.enraged_haste, true),
                            ],
                        )?;
                        if meteors.count == 0 || meteors.count > MAX_METEORS {
                            return fail(format!("{name}: meteors count must be 1 to {MAX_METEORS}"));
                        }
                    }
                    if let Some(floor) = pattern.lava_floor {
                        check_numbers(
                            &name,
                            &[
                                ("lava_floor every", floor.every, true),
                                ("lava_floor warn", floor.warn, true),
                                ("lava_floor seconds", floor.seconds, true),
                                ("lava_floor island_radius", floor.island_radius, true),
                                ("lava_floor reach", floor.reach, true),
                                ("lava_floor damage", floor.damage, false),
                            ],
                        )?;
                        if !(floor.below > 0.0 && floor.below < 1.0) {
                            return fail(format!(
                                "{name}: lava_floor below must be above 0.0 and below 1.0, got {}",
                                floor.below
                            ));
                        }
                        if floor.islands == 0 || floor.islands > MAX_ISLANDS {
                            return fail(format!("{name}: lava_floor islands must be 1 to {MAX_ISLANDS}"));
                        }
                        if floor.seconds > floor.every {
                            return fail(format!("{name}: lava_floor seconds must be at most every"));
                        }
                        if pattern.blizzard.is_some() {
                            return fail(format!(
                                "{name}: a dragon has one last phase, a blizzard or a lava floor"
                            ));
                        }
                    }
                }
                BossPattern::Brute(pattern) => {
                    check_numbers(
                        &name,
                        &[
                            ("attack_cooldown", pattern.attack_cooldown, true),
                            ("slam_reach", pattern.slam_reach, false),
                            ("charge_reach", pattern.charge_reach, false),
                            ("charge_windup", pattern.charge_windup, false),
                            ("charge_speed", pattern.charge_speed, true),
                            ("charge_distance", pattern.charge_distance, true),
                            ("charge_knockback", pattern.charge_knockback, false),
                            ("slam_windup", pattern.slam_windup, false),
                            ("ring_every", pattern.ring_every, false),
                            ("shard_damage", pattern.shard_damage, false),
                            ("shard_speed", pattern.shard_speed, true),
                            ("enraged_haste", pattern.enraged_haste, true),
                        ],
                    )?;
                    if pattern.ring_shards == 0 || pattern.rings == 0 {
                        return fail(format!("{name}: ring_shards and rings must be at least 1"));
                    }
                    if pattern.enraged_rings < pattern.rings {
                        return fail(format!("{name}: enraged_rings must be at least rings"));
                    }
                    if pattern.charge_reach < pattern.slam_reach {
                        return fail(format!("{name}: charge_reach must be at least slam_reach"));
                    }
                    if let Some(arc) = pattern.shield_arc
                        && !(arc > 0.0 && arc < 180.0)
                    {
                        return fail(format!(
                            "{name}: shield_arc must be above 0 and below 180 degrees, got {arc}"
                        ));
                    }
                    if let Some(pools) = pattern.venom_pools {
                        check_numbers(
                            &name,
                            &[
                                ("venom_pools every", pools.every, true),
                                ("venom_pools radius", pools.radius, true),
                                ("venom_pools seconds", pools.seconds, true),
                                ("venom_pools per_second", pools.venom.per_second, true),
                                ("venom_pools venom seconds", pools.venom.seconds, true),
                            ],
                        )?;
                    }
                    if let Some(calls) = pattern.calls {
                        check_numbers(&name, &[("calls every", calls.every, true)])?;
                        if calls.count == 0 || calls.cap < calls.count {
                            return fail(format!(
                                "{name}: calls count must be at least 1 and cap at least count"
                            ));
                        }
                    }
                    if let Some(cracks) = pattern.lava_cracks {
                        check_numbers(
                            &name,
                            &[
                                ("lava_cracks length", cracks.length, true),
                                ("lava_cracks width", cracks.width, true),
                                ("lava_cracks seconds", cracks.seconds, true),
                                ("lava_cracks damage", cracks.damage, false),
                            ],
                        )?;
                        if cracks.count == 0
                            || cracks.enraged_count < cracks.count
                            || cracks.enraged_count > MAX_CRACKS
                        {
                            return fail(format!(
                                "{name}: lava_cracks count must be at least 1, enraged_count count to {MAX_CRACKS}"
                            ));
                        }
                    }
                }
                BossPattern::Summoner(pattern) => {
                    check_numbers(
                        &name,
                        &[
                            ("keep_away", pattern.keep_away, false),
                            ("raise_cooldown", pattern.raise_cooldown, true),
                            ("raise_windup", pattern.raise_windup, false),
                            ("bolt_spread_degrees", pattern.bolt_spread_degrees, false),
                            ("bolt_cooldown", pattern.bolt_cooldown, true),
                            ("bolt_damage", pattern.bolt_damage, false),
                            ("bolt_speed", pattern.bolt_speed, true),
                            ("enraged_haste", pattern.enraged_haste, true),
                            ("heal_per_latched", pattern.heal_per_latched, false),
                        ],
                    )?;
                    if pattern.raise_count == 0 || pattern.bolts == 0 {
                        return fail(format!("{name}: raise_count and bolts must be at least 1"));
                    }
                    if pattern.enraged_raise_count < pattern.raise_count {
                        return fail(format!("{name}: enraged_raise_count must be at least raise_count"));
                    }
                    if pattern.minion_cap < pattern.enraged_raise_count {
                        return fail(format!("{name}: minion_cap must be at least enraged_raise_count"));
                    }
                    if pattern.heal_per_latched > 0.0 && pattern.feed_cap == 0 {
                        return fail(format!("{name}: feed_cap must be at least 1 when it heals"));
                    }
                    if let Some(view) = pattern.fog_view {
                        check_numbers(&name, &[("fog_view", view, true)])?;
                    }
                    if let Some(portals) = pattern.portals {
                        check_numbers(
                            &name,
                            &[("portals ring", portals.ring, true), ("portals every", portals.every, true)],
                        )?;
                        if portals.count < 2 || portals.count > MAX_PORTALS {
                            return fail(format!("{name}: portals count must be 2 to {MAX_PORTALS}"));
                        }
                    }
                    if let Some(walls) = pattern.ice_walls {
                        check_numbers(
                            &name,
                            &[
                                ("ice_walls every", walls.every, true),
                                ("ice_walls gap", walls.gap, true),
                                ("ice_walls radius", walls.radius, true),
                                ("ice_walls seconds", walls.seconds, true),
                            ],
                        )?;
                        if walls.pillars == 0 {
                            return fail(format!("{name}: ice_walls pillars must be at least 1"));
                        }
                    }
                }
                BossPattern::Hydra(pattern) => {
                    check_numbers(
                        &name,
                        &[
                            ("head_health", pattern.head_health, true),
                            ("head_radius", pattern.head_radius, true),
                            ("bite_damage", pattern.bite_damage, false),
                            ("neck", pattern.neck, false),
                            ("neck_spread_degrees", pattern.neck_spread_degrees, false),
                            ("spit_cooldown", pattern.spit_cooldown, true),
                            ("spit_damage", pattern.spit_damage, false),
                            ("spit_speed", pattern.spit_speed, true),
                            ("regrow_seconds", pattern.regrow_seconds, true),
                            ("stump_health", pattern.stump_health, true),
                            ("enraged_haste", pattern.enraged_haste, true),
                        ],
                    )?;
                    if pattern.heads == 0 || pattern.heads > MAX_HEADS {
                        return fail(format!(
                            "{name}: heads must be 1 to {MAX_HEADS}, got {}",
                            pattern.heads
                        ));
                    }
                    if pattern.neck_spread_degrees >= 360.0 {
                        return fail(format!("{name}: neck_spread_degrees must be below 360"));
                    }
                }
                BossPattern::Sentinel(pattern) => {
                    check_numbers(
                        &name,
                        &[
                            ("sweep_cooldown", pattern.sweep_cooldown, true),
                            ("sweep_windup", pattern.sweep_windup, false),
                            ("beam_reach", pattern.beam_reach, true),
                            ("beam_width", pattern.beam_width, true),
                            ("beam_damage", pattern.beam_damage, false),
                            ("sweep_degrees", pattern.sweep_degrees, false),
                            ("sweep_seconds", pattern.sweep_seconds, true),
                            ("enraged_haste", pattern.enraged_haste, true),
                        ],
                    )?;
                    if pattern.beams == 0 || pattern.beams > MAX_BEAMS {
                        return fail(format!(
                            "{name}: beams must be 1 to {MAX_BEAMS}, got {}",
                            pattern.beams
                        ));
                    }
                    if pattern.enraged_beams < pattern.beams || pattern.enraged_beams > MAX_BEAMS {
                        return fail(format!("{name}: enraged_beams must be beams to {MAX_BEAMS}"));
                    }
                    if pattern.sweep_degrees > 360.0 {
                        return fail(format!("{name}: sweep_degrees must be at most 360"));
                    }
                }
                BossPattern::Burrower(pattern) => {
                    check_numbers(
                        &name,
                        &[
                            ("burrow_speed", pattern.burrow_speed, true),
                            ("max_under", pattern.max_under, true),
                            ("windup", pattern.windup, false),
                            ("arc_distance", pattern.arc_distance, false),
                            ("arc_seconds", pattern.arc_seconds, true),
                            ("surface_seconds", pattern.surface_seconds, false),
                            ("spit_every", pattern.spit_every, true),
                            ("spit_spread_degrees", pattern.spit_spread_degrees, false),
                            ("spit_damage", pattern.spit_damage, false),
                            ("spit_speed", pattern.spit_speed, true),
                            ("enraged_haste", pattern.enraged_haste, true),
                        ],
                    )?;
                    if pattern.spit_shots == 0 {
                        return fail(format!("{name}: spit_shots must be at least 1"));
                    }
                }
            }
            if !(0.0..=1.0).contains(&spec.enrage_below) {
                return fail(format!(
                    "{name}: enrage_below must be between 0.0 and 1.0, got {}",
                    spec.enrage_below
                ));
            }
        }
        Ok(())
    }
}
