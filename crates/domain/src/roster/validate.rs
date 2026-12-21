//! The checks a roster file must pass before a run can use it.

use super::*;
use crate::tuning::check_numbers;

impl Roster {
    /// Checks the Warrior and every listed hero's starting weapon are there,
    /// and no number is out of range.
    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        if !self.heroes.contains_key(&HeroId::Warrior) {
            return fail("heroes: Warrior must be listed".into());
        }
        for (hero, spec) in &self.heroes {
            check_numbers(
                &format!("heroes.{hero:?}"),
                &[
                    ("max_health", spec.max_health, true),
                    ("move_speed", spec.move_speed, true),
                    ("armor", spec.armor, false),
                    ("signature_cooldown", spec.signature_cooldown, true),
                ],
            )?;
            let rallies = hero.signature() == Signature::Rally;
            match spec.rally {
                None if rallies => return fail(format!("heroes.{hero:?}: the Rally needs a rally")),
                Some(_) if !rallies => {
                    return fail(format!("heroes.{hero:?}: rally is for the Rally's hero only"));
                }
                Some(rally) => {
                    check_numbers(
                        &format!("heroes.{hero:?}.rally"),
                        &[("seconds", rally.seconds, true), ("haste", rally.haste, true)],
                    )?;
                    if !(1.0..=MAX_DRAGON_HASTE).contains(&rally.haste) {
                        return fail(format!(
                            "heroes.{hero:?}.rally: haste must be between 1 and {MAX_DRAGON_HASTE}, got {}",
                            rally.haste
                        ));
                    }
                }
                None => {}
            }
            let signature = hero.signature();
            let only = |field: &str, theirs: Signature| -> Result<(), TuningError> {
                if signature == theirs {
                    Ok(())
                } else {
                    Err(TuningError(format!("heroes.{hero:?}: {field} is for the {theirs:?}'s hero only")))
                }
            };
            if let Some(bulwark) = spec.bulwark {
                only("bulwark", Signature::Bulwark)?;
                check_numbers(
                    &format!("heroes.{hero:?}.bulwark"),
                    &[("seconds", bulwark.seconds, true), ("ward_margin", bulwark.ward_margin, false)],
                )?;
            }
            if let Some(nova) = spec.flame_nova {
                only("flame_nova", Signature::FlameNova)?;
                check_numbers(
                    &format!("heroes.{hero:?}.flame_nova"),
                    &[
                        ("radius", nova.radius, true),
                        ("damage", nova.damage, true),
                        ("knockback", nova.knockback, false),
                    ],
                )?;
            }
            if let Some(volley) = spec.volley_roll {
                only("volley_roll", Signature::VolleyRoll)?;
                let name = format!("heroes.{hero:?}.volley_roll");
                check_numbers(
                    &name,
                    &[("half_fan", volley.half_fan, false), ("damage", volley.damage, true)],
                )?;
                if !(1..=MAX_SHOTS).contains(&volley.arrows) {
                    return fail(format!(
                        "{name}: arrows must be between 1 and {MAX_SHOTS}, got {}",
                        volley.arrows
                    ));
                }
                if volley.half_fan > 180.0 {
                    return fail(format!(
                        "{name}: half_fan is degrees either side of the aim, at most 180, got {}",
                        volley.half_fan
                    ));
                }
            }
            if !self.weapons.contains_key(&hero.starting_weapon()) {
                return fail(format!(
                    "heroes.{hero:?}: its starting weapon {:?} is not listed",
                    hero.starting_weapon()
                ));
            }
        }
        let movement = &self.movement;
        check_numbers(
            "movement",
            &[
                ("dash_speed_factor", movement.dash_speed_factor, true),
                ("dash_seconds", movement.dash_seconds, true),
                ("dash_mercy_seconds", movement.dash_mercy_seconds, false),
                ("lunge_max_seconds", movement.lunge_max_seconds, true),
                ("lunge_cover_seconds", movement.lunge_cover_seconds, false),
                ("knockback_half_life", movement.knockback_half_life, true),
                ("body_radius", movement.body_radius, true),
                ("corner_assist", movement.corner_assist, false),
            ],
        )?;
        let Patterns { arc, slam, shot, ground, dash_cut, crescent_wave, combo } = &self.patterns;
        check_numbers(
            "patterns.arc",
            &[
                ("point_blank", arc.point_blank, false),
                ("span", arc.span, true),
                ("offset", arc.offset, false),
            ],
        )?;
        check_numbers(
            "patterns.slam",
            &[
                ("reach", slam.reach, true),
                ("damage", slam.damage, true),
                ("knockback", slam.knockback, false),
            ],
        )?;
        check_numbers(
            "patterns.shot",
            &[
                ("offset", shot.offset, false),
                ("homing_seek", shot.homing_seek, false),
                ("homing_turn", shot.homing_turn, false),
            ],
        )?;
        check_numbers(
            "patterns.ground",
            &[
                ("meteor_seconds", ground.meteor_seconds, true),
                ("hammer_seconds", ground.hammer_seconds, true),
            ],
        )?;
        check_numbers("patterns.dash_cut", &[("landing_margin", dash_cut.landing_margin, false)])?;
        check_numbers(
            "patterns.crescent_wave",
            &[
                ("damage", crescent_wave.damage, true),
                ("speed", crescent_wave.speed, true),
                ("radius", crescent_wave.radius, true),
                ("lifetime", crescent_wave.lifetime, true),
            ],
        )?;
        check_numbers(
            "patterns.combo",
            &[
                ("damage", combo.damage, true),
                ("knockback", combo.knockback, false),
                ("reach", combo.reach, true),
                ("break_seconds", combo.break_seconds, false),
            ],
        )?;
        for (weapon, spec) in &self.weapons {
            let name = format!("weapons.{weapon:?}");
            let attack = &spec.attack;
            check_numbers(
                &name,
                &[
                    ("attack.damage", attack.damage, true),
                    ("attack.crit_chance", attack.crit_chance, false),
                    ("attack.knockback", attack.knockback, false),
                    ("cooldown", spec.cooldown, true),
                    ("reach", spec.reach, true),
                    ("spread", spec.spread, true),
                    ("burst", spec.burst, false),
                    ("fan", spec.fan, false),
                    ("dragon_haste", spec.dragon_haste, false),
                ],
            )?;
            let companion = weapon.pattern() == WeaponPattern::Companion;
            if companion && !(1.0..=MAX_DRAGON_HASTE).contains(&spec.dragon_haste) {
                return fail(format!(
                    "{name}: a companion weapon needs a dragon_haste between 1 and {MAX_DRAGON_HASTE}, got {}",
                    spec.dragon_haste
                ));
            }
            if !companion && spec.dragon_haste != 0.0 {
                return fail(format!("{name}: dragon_haste is for companion weapons only"));
            }
            if spec.shots > MAX_SHOTS {
                return fail(format!("{name}: shots must be at most {MAX_SHOTS}, got {}", spec.shots));
            }
            if (spec.shots > 1 || spec.fan > 0.0) && weapon.pattern() != WeaponPattern::Projectile {
                return fail(format!("{name}: shots and fan are for projectile weapons only"));
            }
            if spec.fan > 90.0 {
                return fail(format!("{name}: fan is degrees between shots, at most 90, got {}", spec.fan));
            }
            if matches!(weapon.pattern(), WeaponPattern::Arc | WeaponPattern::Cone) && spec.spread > 180.0 {
                return fail(format!(
                    "{name}: spread is half an arc or cone in degrees, at most 180, got {}",
                    spec.spread
                ));
            }
            if weapon.pattern() == WeaponPattern::Projectile && !(spec.speed > 0.0 && spec.speed.is_finite())
            {
                return fail(format!(
                    "{name}: a projectile weapon needs a speed above 0, got {}",
                    spec.speed
                ));
            }
            if weapon.pattern() == WeaponPattern::Orbit {
                if !(spec.speed > 0.0 && spec.speed.is_finite()) {
                    return fail(format!(
                        "{name}: an orbit weapon needs a speed above 0, got {}",
                        spec.speed
                    ));
                }
                // In one gameplay step the ball must not fly further than
                // its own width, or it could skip past what it meets.
                if spec.speed * STEP_SECONDS > MAX_ORBIT_STEP * spec.spread {
                    return fail(format!(
                        "{name}: an orbit weapon's ball would skip past what it meets: a speed of {} \
                         needs a spread of at least {}",
                        spec.speed,
                        spec.speed * STEP_SECONDS / MAX_ORBIT_STEP
                    ));
                }
            }
            if attack.crit_chance > 1.0 {
                return fail(format!(
                    "{name}: attack.crit_chance must be between 0.0 and 1.0, got {}",
                    attack.crit_chance
                ));
            }
            if !(attack.crit_multiplier >= 1.0 && attack.crit_multiplier.is_finite()) {
                return fail(format!(
                    "{name}: attack.crit_multiplier must be 1 or more, got {}",
                    attack.crit_multiplier
                ));
            }
        }
        Ok(())
    }
}
