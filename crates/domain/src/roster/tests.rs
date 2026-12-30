use super::*;
use crate::combat::AttackProfile;
use crate::combo::Combo;
use crate::math;

#[test]
fn every_weapon_is_in_exactly_one_armory() {
    for &weapon in WeaponId::ALL {
        let owners = HeroId::ALL.iter().filter(|hero| hero.armory().contains(&weapon)).count();
        assert_eq!(owners, 1, "{weapon:?}");
        assert!(weapon.hero().armory().contains(&weapon));
    }
    assert_eq!(HeroId::ALL.len() * 3, WeaponId::ALL.len());
    assert_eq!(HeroId::Warrior.signature(), Signature::Dash);
    assert_eq!(WeaponId::Longsword.pattern(), WeaponPattern::Arc);
}

#[test]
fn starting_picks_are_free_and_the_rest_cost_gold() {
    assert_eq!(HeroId::Warrior.price(), 0);
    for &hero in HeroId::ALL {
        assert_eq!(hero.starting_weapon().price(), 0, "{hero:?}");
        assert!(hero.armory()[1..].iter().all(|weapon| weapon.price() > 0), "{hero:?}");
        assert!(hero == HeroId::Warrior || hero.price() > 0, "{hero:?}");
    }
}

#[test]
fn weapons_save_by_slug() {
    for &weapon in WeaponId::ALL {
        assert_eq!(WeaponId::from_slug(weapon.slug()), Some(weapon));
    }
    assert_eq!(WeaponId::from_slug("twin_daggers"), Some(WeaponId::TwinDaggers));
    assert_eq!(WeaponId::from_slug("lightsaber"), None);
}

/// Regression: the Warrior with the Longsword is today's hero, number for number.
#[test]
fn the_warrior_keeps_todays_numbers() {
    let roster = Roster::shipped();
    let (hero, weapon) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
    assert_eq!(
        *hero,
        HeroSpec {
            max_health: 100.0,
            move_speed: 78.0,
            armor: 0.0,
            signature_cooldown: 1.6,
            rally: None,
            bulwark: None,
            flame_nova: None,
            volley_roll: None,
        }
    );
    assert_eq!(
        *weapon,
        WeaponSpec {
            attack: AttackProfile {
                damage: 15.0,
                crit_chance: 0.05,
                crit_multiplier: 2.0,
                knockback: 120.0,
                hero_blow: false,
                dragon_blow: false,
            },
            cooldown: 0.42,
            reach: 31.0,
            spread: 75.0,
            slam_every: 0,
            speed: 0.0,
            pierce: 0,
            burst: 0.0,
            shots: 0,
            fan: 0.0,
            dragon_haste: 0.0,
        }
    );
}

/// The Warrior's other two weapons play: the Greatsword is a slow, wide
/// arc that hits harder and slams, the Spear a long, narrow thrust.
#[test]
fn the_warrior_wields_the_greatsword_and_the_spear() {
    let roster = Roster::shipped();
    let longsword = roster.weapons[&WeaponId::Longsword];
    for weapon in HeroId::Warrior.armory() {
        assert_eq!(roster.resolve(HeroId::Warrior, weapon), (HeroId::Warrior, weapon));
    }
    let greatsword = roster.weapons[&WeaponId::Greatsword];
    assert!(greatsword.cooldown > longsword.cooldown);
    assert!(greatsword.attack.damage > longsword.attack.damage);
    assert!(greatsword.attack.knockback > longsword.attack.knockback);
    assert!(greatsword.spread > longsword.spread && greatsword.reach > longsword.reach);
    assert_eq!(greatsword.slam_every, 3);
    let spear = roster.weapons[&WeaponId::Spear];
    assert_eq!(WeaponId::Spear.pattern(), WeaponPattern::Thrust);
    assert!(spear.reach > greatsword.reach);
    assert!(spear.spread < spear.reach / 4.0, "a thrust is a narrow line");
    assert_eq!(spear.slam_every, 0);
}

#[test]
fn the_ranger_shoots_piercing_arrows_from_afar() {
    let roster = Roster::shipped();
    assert!(roster.is_playable(HeroId::Ranger));
    assert_eq!(roster.resolve(HeroId::Ranger, WeaponId::Longbow), (HeroId::Ranger, WeaponId::Longbow));
    for weapon in HeroId::Ranger.armory() {
        assert_eq!(roster.resolve(HeroId::Ranger, weapon), (HeroId::Ranger, weapon));
    }
    let (ranger, longbow) = roster.specs(HeroId::Ranger, WeaponId::Longbow);
    let (warrior, longsword) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
    assert!(ranger.max_health < warrior.max_health, "kites rather than tanks");
    assert_eq!(WeaponId::Longbow.pattern(), WeaponPattern::Projectile);
    assert!(longbow.reach > 4.0 * longsword.reach, "shoots from afar");
    assert!(longbow.speed > 0.0);
    assert_eq!(longbow.pierce, 1, "an arrow pierces one enemy");
    assert!(!WeaponId::Longbow.returns() && longbow.burst == 0.0);

    let crossbow = roster.weapons[&WeaponId::Crossbow];
    assert!(crossbow.cooldown > longbow.cooldown && crossbow.speed < longbow.speed, "slow");
    assert!(crossbow.attack.damage > longbow.attack.damage);
    assert!(crossbow.burst > 0.0 && crossbow.pierce == 0, "a bolt bursts where it strikes");

    let glaive = roster.weapons[&WeaponId::Glaive];
    assert!(WeaponId::Glaive.returns() && glaive.burst == 0.0);
    assert!(glaive.pierce >= 10, "flies through everything");
    assert!(glaive.reach < longbow.reach, "a shorter throw, out and back");
}

#[test]
fn the_duelist_is_fast_and_fragile_with_quick_keen_daggers() {
    let roster = Roster::shipped();
    assert!(roster.is_playable(HeroId::Duelist));
    assert_eq!(HeroId::Duelist.signature(), Signature::Shadowstep);
    let (duelist, daggers) = roster.specs(HeroId::Duelist, WeaponId::TwinDaggers);
    let (warrior, longsword) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
    assert!(duelist.max_health < warrior.max_health && duelist.move_speed > warrior.move_speed);
    assert!(duelist.signature_cooldown < warrior.signature_cooldown, "steps often");
    assert_eq!(WeaponId::TwinDaggers.pattern(), WeaponPattern::Thrust);
    assert!(daggers.cooldown < longsword.cooldown && daggers.reach < longsword.reach, "quick and short");
    assert!(daggers.attack.crit_chance > longsword.attack.crit_chance, "keen");
}

#[test]
fn the_duelists_katana_cuts_far_and_her_knives_fan_out() {
    let roster = Roster::shipped();
    for weapon in HeroId::Duelist.armory() {
        assert_eq!(roster.resolve(HeroId::Duelist, weapon), (HeroId::Duelist, weapon));
    }
    let daggers = roster.weapons[&WeaponId::TwinDaggers];
    let katana = roster.weapons[&WeaponId::Katana];
    assert_eq!(WeaponId::Katana.pattern(), WeaponPattern::DashCut);
    assert!(katana.reach > daggers.reach && katana.attack.damage > daggers.attack.damage, "a long cut");
    assert!(katana.cooldown > daggers.cooldown, "slower than the stabs");
    let knives = roster.weapons[&WeaponId::ThrowingKnives];
    assert_eq!(WeaponId::ThrowingKnives.pattern(), WeaponPattern::Projectile);
    assert_eq!(knives.shots, 3);
    assert!(knives.reach < roster.weapons[&WeaponId::Longbow].reach, "short range");
    let fan = knives.headings((1.0, 0.0));
    assert_eq!(fan.len(), 3);
    assert!((fan[1].0 - 1.0).abs() < 1e-6 && fan[1].1.abs() < 1e-6, "the middle knife flies along the aim");
    let spread = math::atan2(fan[0].1, fan[0].0).to_degrees();
    assert!((spread + knives.fan).abs() < 1e-3, "{spread}");
    // A single-shot weapon looses along the aim.
    assert_eq!(daggers.headings((0.0, 1.0)), vec![(0.0, 1.0)]);
}

#[test]
fn the_wyrmcaller_pokes_weakly_and_fights_through_her_dragon() {
    let roster = Roster::shipped();
    assert!(roster.is_playable(HeroId::Wyrmcaller));
    assert_eq!(HeroId::Wyrmcaller.signature(), Signature::Rally);
    assert_eq!(
        roster.resolve(HeroId::Wyrmcaller, WeaponId::BoneStaff),
        (HeroId::Wyrmcaller, WeaponId::BoneStaff)
    );
    let (wyrmcaller, staff) = roster.specs(HeroId::Wyrmcaller, WeaponId::BoneStaff);
    let (warrior, longsword) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
    assert!(wyrmcaller.max_health < warrior.max_health, "frail");
    assert!(wyrmcaller.signature_cooldown > warrior.signature_cooldown, "a long call, now and then");
    assert_eq!(WeaponId::BoneStaff.pattern(), WeaponPattern::Thrust);
    assert!(staff.attack.damage < longsword.attack.damage, "a weak poke");
    assert_eq!(staff.dragon_haste_factor(), 1.0, "her dragon at its usual pace");
}

#[test]
fn the_chain_flail_circles_her_with_a_ball() {
    let roster = Roster::shipped();
    let flail = WeaponId::ChainFlail;
    assert_eq!(roster.resolve(HeroId::Wyrmcaller, flail), (HeroId::Wyrmcaller, flail));
    assert_eq!(flail.pattern(), WeaponPattern::Orbit);
    let spec = roster.weapons[&flail];
    assert!(spec.speed > 0.0);
    assert!(spec.speed / 60.0 <= 2.0 * spec.spread, "the ball never skips a step's width");
    assert_eq!(spec.dragon_haste_factor(), 1.0);
    // Every weapon in the roster now ships.
    for &weapon in WeaponId::ALL {
        assert!(roster.weapons.contains_key(&weapon), "{weapon:?}");
    }
}

#[test]
fn the_dragon_whistle_strikes_nothing_and_hastens_the_dragon() {
    let roster = Roster::shipped();
    let whistle = WeaponId::DragonWhistle;
    assert_eq!(roster.resolve(HeroId::Wyrmcaller, whistle), (HeroId::Wyrmcaller, whistle));
    assert_eq!(whistle.pattern(), WeaponPattern::Companion);
    assert_eq!(roster.weapons[&whistle].dragon_haste_factor(), 3.0, "fires three times as often");
    for (weapon, spec) in &roster.weapons {
        if *weapon != whistle {
            assert_eq!(spec.dragon_haste_factor(), 1.0, "{weapon:?}");
        }
    }
}

#[test]
fn the_bastion_is_slow_and_tough_and_bashes_hard() {
    let roster = Roster::shipped();
    assert!(roster.is_playable(HeroId::Bastion));
    assert_eq!(HeroId::Bastion.signature(), Signature::Bulwark);
    assert_eq!(
        roster.resolve(HeroId::Bastion, WeaponId::ShieldMace),
        (HeroId::Bastion, WeaponId::ShieldMace)
    );
    let (bastion, shield) = roster.specs(HeroId::Bastion, WeaponId::ShieldMace);
    let (warrior, longsword) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
    assert!(bastion.max_health > warrior.max_health && bastion.armor > warrior.armor, "a tank");
    assert!(bastion.move_speed < warrior.move_speed, "slow");
    assert!(bastion.signature_cooldown > warrior.signature_cooldown, "a long block, rarely");
    assert_eq!(WeaponId::ShieldMace.pattern(), WeaponPattern::Cone);
    assert!(shield.reach < longsword.reach, "a short cone");
    assert!(shield.attack.knockback > 2.0 * longsword.attack.knockback, "big knockback");
    for weapon in HeroId::Bastion.armory() {
        assert_eq!(roster.resolve(HeroId::Bastion, weapon), (HeroId::Bastion, weapon));
    }
}

#[test]
fn the_bastions_halberd_sweeps_all_the_way_round() {
    let roster = Roster::shipped();
    let halberd = roster.weapons[&WeaponId::Halberd];
    let shield = roster.weapons[&WeaponId::ShieldMace];
    assert_eq!(WeaponId::Halberd.pattern(), WeaponPattern::Arc);
    assert_eq!(halberd.spread, 180.0, "a full circle");
    assert!(halberd.reach > shield.reach, "a long haft");
    assert!(halberd.attack.knockback < shield.attack.knockback, "a sweep, not a bash");
}

#[test]
fn the_bastions_warhammer_slams_slow_and_heavy_close_by() {
    let roster = Roster::shipped();
    assert_eq!(roster.resolve(HeroId::Bastion, WeaponId::Warhammer), (HeroId::Bastion, WeaponId::Warhammer));
    let shield = roster.weapons[&WeaponId::ShieldMace];
    let hammer = roster.weapons[&WeaponId::Warhammer];
    let rod = roster.weapons[&WeaponId::MeteorRod];
    assert_eq!(WeaponId::Warhammer.pattern(), WeaponPattern::Ground);
    assert!(hammer.cooldown > shield.cooldown && hammer.attack.damage > shield.attack.damage, "slow, heavy");
    assert!(hammer.reach < rod.reach / 2.0, "lands close, in front of him");
    assert!(hammer.spread > hammer.reach, "its shockwave spreads all around");
}

#[test]
fn the_emberseer_casts_slow_homing_orbs() {
    let roster = Roster::shipped();
    assert!(roster.is_playable(HeroId::Emberseer));
    assert_eq!(
        roster.resolve(HeroId::Emberseer, WeaponId::EmberStaff),
        (HeroId::Emberseer, WeaponId::EmberStaff)
    );
    assert_eq!(HeroId::Emberseer.signature(), Signature::FlameNova);
    let (seer, staff) = roster.specs(HeroId::Emberseer, WeaponId::EmberStaff);
    let (warrior, longsword) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
    let longbow = roster.weapons[&WeaponId::Longbow];
    assert!(seer.max_health < warrior.max_health, "a glass cannon");
    assert_eq!(WeaponId::EmberStaff.pattern(), WeaponPattern::Projectile);
    assert!(WeaponId::EmberStaff.homes() && !WeaponId::Longbow.homes());
    assert!(staff.cooldown > longbow.cooldown, "a slow fire rate");
    assert!(staff.attack.damage > longsword.attack.damage, "each orb hits hard");
    assert!(staff.speed < longbow.speed && staff.pierce == 0 && staff.burst == 0.0);

    for weapon in HeroId::Emberseer.armory() {
        assert_eq!(roster.resolve(HeroId::Emberseer, weapon), (HeroId::Emberseer, weapon));
    }
    let tome = roster.weapons[&WeaponId::FlameTome];
    assert_eq!(WeaponId::FlameTome.pattern(), WeaponPattern::Cone);
    assert!(tome.cooldown < longsword.cooldown / 2.0, "breathed again and again");
    assert!(tome.attack.damage < longsword.attack.damage / 2.0, "many small burns");
    assert!(tome.reach < 2.0 * longsword.reach && tome.spread <= 45.0, "a short, narrow cone");
    let rod = roster.weapons[&WeaponId::MeteorRod];
    assert_eq!(WeaponId::MeteorRod.pattern(), WeaponPattern::Ground);
    assert!(rod.cooldown > staff.cooldown && rod.attack.damage > staff.attack.damage, "slow and heavy");
    assert!(rod.spread < rod.reach, "lands away from the hero");
}

#[test]
fn the_shipped_roster_loads_and_reads_back() {
    let roster = Roster::shipped();
    let text = ron::ser::to_string_pretty(&roster, Default::default()).unwrap();
    assert_eq!(Roster::from_ron(&text), Ok(roster));
}

#[test]
fn a_pick_resolves_to_something_playable() {
    let mut roster = Roster::shipped();
    roster.heroes.retain(|hero, _| *hero == HeroId::Warrior);
    roster.weapons.retain(|weapon, _| *weapon == WeaponId::Longsword);
    assert_eq!(roster.resolve(HeroId::Warrior, WeaponId::Longsword), (HeroId::Warrior, WeaponId::Longsword));
    assert!(!roster.is_playable(HeroId::Ranger));
    assert_eq!(roster.resolve(HeroId::Ranger, WeaponId::Longbow), (HeroId::Warrior, WeaponId::Longsword));
    assert_eq!(roster.resolve(HeroId::Warrior, WeaponId::Spear), (HeroId::Warrior, WeaponId::Longsword));

    let longsword = roster.weapons[&WeaponId::Longsword];
    let ranger = HeroSpec { max_health: 80.0, ..roster.heroes[&HeroId::Warrior] };
    roster.heroes.insert(HeroId::Ranger, ranger);
    roster.weapons.insert(WeaponId::Longbow, WeaponSpec { reach: 140.0, speed: 200.0, ..longsword });
    roster.weapons.insert(WeaponId::Spear, WeaponSpec { reach: 40.0, ..longsword });
    assert_eq!(roster.validate(), Ok(()));
    assert_eq!(roster.resolve(HeroId::Ranger, WeaponId::Crossbow), (HeroId::Ranger, WeaponId::Longbow));
    assert_eq!(roster.resolve(HeroId::Warrior, WeaponId::Spear), (HeroId::Warrior, WeaponId::Spear));
    assert_eq!(roster.resolve(HeroId::Ranger, WeaponId::Spear), (HeroId::Ranger, WeaponId::Longbow));
    assert_eq!(roster.specs(HeroId::Ranger, WeaponId::Spear).0.max_health, 80.0);
}

fn refused(edit: impl FnOnce(&mut Roster)) -> String {
    let mut roster = Roster::shipped();
    edit(&mut roster);
    let text = ron::ser::to_string(&roster).unwrap();
    Roster::from_ron(&text).expect_err("should be refused").0
}

#[test]
fn malformed_files_are_refused_with_a_clear_error() {
    assert!(Roster::from_ron("not ron at all").is_err());
    let typo = SHIPPED_ROSTER.replacen("max_health", "max_heath", 1);
    assert!(Roster::from_ron(&typo).unwrap_err().0.contains("max_heath"));

    assert_eq!(refused(|r| r.heroes.clear()), "heroes: Warrior must be listed");
    assert_eq!(refused(|r| r.weapons.clear()), "heroes.Warrior: its starting weapon Longsword is not listed");
    assert_eq!(
        refused(|r| r.heroes.get_mut(&HeroId::Warrior).unwrap().max_health = -1.0),
        "heroes.Warrior: max_health must be above 0, got -1"
    );
    assert!(
        refused(|r| r.weapons.get_mut(&WeaponId::Longsword).unwrap().cooldown = 0.0)
            .starts_with("weapons.Longsword: cooldown")
    );
    assert_eq!(
        refused(|r| r.weapons.get_mut(&WeaponId::Longsword).unwrap().spread = 200.0),
        "weapons.Longsword: spread is half an arc or cone in degrees, at most 180, got 200"
    );
    assert!(
        refused(|r| r.weapons.get_mut(&WeaponId::Spear).unwrap().spread = 0.0)
            .starts_with("weapons.Spear: spread")
    );
    assert!(
        refused(|r| r.weapons.get_mut(&WeaponId::Crossbow).unwrap().burst = -1.0)
            .starts_with("weapons.Crossbow: burst")
    );
    assert!(
        refused(|r| r.weapons.get_mut(&WeaponId::ThrowingKnives).unwrap().shots = 100_000)
            .starts_with("weapons.ThrowingKnives: shots must be at most")
    );
    assert_eq!(
        refused(|r| r.weapons.get_mut(&WeaponId::Longsword).unwrap().shots = 3),
        "weapons.Longsword: shots and fan are for projectile weapons only"
    );
    assert!(
        refused(|r| r.weapons.get_mut(&WeaponId::ThrowingKnives).unwrap().fan = 120.0)
            .starts_with("weapons.ThrowingKnives: fan")
    );
    assert_eq!(
        refused(|r| r.weapons.get_mut(&WeaponId::DragonWhistle).unwrap().dragon_haste = 0.5),
        "weapons.DragonWhistle: a companion weapon needs a dragon_haste between 1 and 5, got 0.5"
    );
    assert!(
        refused(|r| r.weapons.get_mut(&WeaponId::DragonWhistle).unwrap().dragon_haste = 150.0)
            .starts_with("weapons.DragonWhistle: a companion weapon needs a dragon_haste between")
    );
    assert_eq!(
        refused(|r| r.weapons.get_mut(&WeaponId::Longsword).unwrap().dragon_haste = 2.0),
        "weapons.Longsword: dragon_haste is for companion weapons only"
    );
    assert_eq!(
        refused(|r| r.weapons.get_mut(&WeaponId::ChainFlail).unwrap().speed = 0.0),
        "weapons.ChainFlail: an orbit weapon needs a speed above 0, got 0"
    );
    assert!(
        refused(|r| r.weapons.get_mut(&WeaponId::ChainFlail).unwrap().speed = 2_000.0)
            .starts_with("weapons.ChainFlail: an orbit weapon's ball would skip past")
    );
    assert_eq!(
        refused(|r| r.weapons.get_mut(&WeaponId::Longbow).unwrap().speed = 0.0),
        "weapons.Longbow: a projectile weapon needs a speed above 0, got 0"
    );
    assert!(
        refused(|r| r.weapons.get_mut(&WeaponId::Longsword).unwrap().attack.crit_chance = 1.5)
            .starts_with("weapons.Longsword: attack.crit_chance")
    );
    assert!(
        refused(|r| r.weapons.get_mut(&WeaponId::Longsword).unwrap().attack.crit_multiplier = 0.5)
            .starts_with("weapons.Longsword: attack.crit_multiplier")
    );
}

/// Cooldown boons speed an orbit's ball up as much as they shorten the
/// cooldown, but never so far that it skips past what it meets.
#[test]
fn cooldown_boons_speed_the_flails_ball_up() {
    let flail = Roster::shipped().weapons[&WeaponId::ChainFlail];
    assert_eq!(flail.orbit_speed(flail.cooldown), flail.speed, "no boon, no change");
    assert!((flail.orbit_speed(flail.cooldown * 0.5) - flail.speed * 2.0).abs() < 1e-3);
    let limit = MAX_ORBIT_STEP * flail.spread / STEP_SECONDS;
    assert_eq!(flail.orbit_speed(0.001), limit);
    assert_eq!(flail.orbit_speed(0.0), flail.speed);
}

/// Long Reach widens an area blow as much as it lengthens the reach.
#[test]
fn the_area_grows_with_the_reach() {
    let rod = Roster::shipped().weapons[&WeaponId::MeteorRod];
    assert_eq!(rod.area_scale(rod.reach), 1.0);
    assert!((rod.area_scale(rod.reach * 1.2) - 1.2).abs() < 1e-6);
}

/// The Rally's numbers are the Wyrmcaller's, and hers alone.
#[test]
fn the_rally_is_data_and_only_the_wyrmcallers() {
    let roster = Roster::shipped();
    let rally = roster.rally().expect("the Wyrmcaller rallies");
    assert_eq!(roster.heroes[&HeroId::Wyrmcaller].rally, Some(rally));
    assert!(rally.seconds > 0.0 && rally.haste > 1.0);
    let refused = |change: fn(&mut Roster)| {
        let mut roster = Roster::shipped();
        change(&mut roster);
        roster.validate().unwrap_err().0
    };
    assert_eq!(
        refused(|r| r.heroes.get_mut(&HeroId::Wyrmcaller).unwrap().rally = None),
        "heroes.Wyrmcaller: the Rally needs a rally"
    );
    assert_eq!(
        refused(
            |r| r.heroes.get_mut(&HeroId::Warrior).unwrap().rally = Some(Rally { seconds: 4.0, haste: 2.0 })
        ),
        "heroes.Warrior: rally is for the Rally's hero only"
    );
    assert_eq!(
        refused(|r| r.heroes.get_mut(&HeroId::Wyrmcaller).unwrap().rally =
            Some(Rally { seconds: 4.0, haste: 0.5 })),
        "heroes.Wyrmcaller.rally: haste must be between 1 and 5, got 0.5"
    );
    assert!(
        refused(|r| r.heroes.get_mut(&HeroId::Wyrmcaller).unwrap().rally =
            Some(Rally { seconds: 0.0, haste: 2.0 }))
        .contains("seconds must be above 0")
    );
}

/// The signatures' and movement's numbers are data; a file from before
/// they were (none of the blocks) plays exactly as the shipped one.
#[test]
fn signatures_and_movement_are_data_with_the_old_numbers_as_defaults() {
    let roster = Roster::shipped();
    assert_eq!(roster.heroes[&HeroId::Bastion].bulwark, Some(roster.bulwark()));
    assert_eq!(roster.heroes[&HeroId::Emberseer].flame_nova, Some(roster.flame_nova()));
    assert_eq!(roster.heroes[&HeroId::Ranger].volley_roll, Some(roster.volley_roll()));
    // The shipped file and the defaults agree, bit for bit, so dropping
    // a block changes nothing.
    assert_eq!(roster.bulwark(), Bulwark::default());
    assert_eq!(roster.flame_nova(), FlameNova::default());
    assert_eq!(roster.volley_roll(), VolleyRoll::default());
    assert_eq!(roster.movement, Movement::default());
    assert_eq!(Bulwark::default(), Bulwark { seconds: 1.5, ward_margin: 6.0 });
    assert_eq!(FlameNova::default(), FlameNova { radius: 40.0, damage: 0.6, knockback: 280.0 });
    assert_eq!(VolleyRoll::default(), VolleyRoll { arrows: 5, half_fan: 30.0, damage: 0.75 });
    assert_eq!(
        Movement::default(),
        Movement {
            dash_speed_factor: 3.4,
            dash_seconds: 0.18,
            dash_mercy_seconds: 0.3,
            lunge_max_seconds: 0.25,
            lunge_cover_seconds: 0.125,
            knockback_half_life: 0.08,
            body_radius: 5.0,
            corner_assist: 8.0,
        }
    );

    // The shipped file as it was: no signature blocks, no movement.
    let start = SHIPPED_ROSTER.find("    movement: (").expect("a movement block");
    let end = start + SHIPPED_ROSTER[start..].find("\n    ),\n").expect("its end") + "\n    ),\n".len();
    let text: String = [&SHIPPED_ROSTER[..start], &SHIPPED_ROSTER[end..]]
        .concat()
        .lines()
        .filter(|line| !["bulwark:", "flame_nova:", "volley_roll:"].iter().any(|key| line.contains(key)))
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(!["movement", "bulwark", "flame_nova", "volley_roll"].iter().any(|key| text.contains(key)));
    let old = Roster::from_ron(&text).expect("an older file still loads");
    assert_eq!(old.movement, roster.movement);
    assert_eq!(
        (old.bulwark(), old.flame_nova(), old.volley_roll()),
        (roster.bulwark(), roster.flame_nova(), roster.volley_roll())
    );

    // A partial block keeps the shipped numbers it leaves out.
    let partial = SHIPPED_ROSTER.replacen("radius: 40.0, ", "", 1);
    assert_ne!(partial, SHIPPED_ROSTER);
    assert_eq!(Roster::from_ron(&partial).unwrap().flame_nova(), roster.flame_nova());
    // A Bulwark from before its ward margin was data (seconds alone).
    let partial = SHIPPED_ROSTER.replacen(", ward_margin: 6.0", "", 1);
    assert_ne!(partial, SHIPPED_ROSTER);
    assert_eq!(Roster::from_ron(&partial).unwrap().bulwark(), roster.bulwark());
}

#[test]
fn signature_and_movement_numbers_are_checked() {
    let refused = |change: fn(&mut Roster)| {
        let mut roster = Roster::shipped();
        change(&mut roster);
        roster.validate().unwrap_err().0
    };
    assert_eq!(
        refused(|r| r.heroes.get_mut(&HeroId::Warrior).unwrap().bulwark = Some(Bulwark::default())),
        "heroes.Warrior: bulwark is for the Bulwark's hero only"
    );
    assert_eq!(
        refused(|r| r.heroes.get_mut(&HeroId::Ranger).unwrap().flame_nova = Some(FlameNova::default())),
        "heroes.Ranger: flame_nova is for the FlameNova's hero only"
    );
    assert!(
        refused(|r| r.heroes.get_mut(&HeroId::Bastion).unwrap().bulwark =
            Some(Bulwark { seconds: 0.0, ..Bulwark::default() }))
        .contains("heroes.Bastion.bulwark: seconds must be above 0")
    );
    assert!(
        refused(|r| r.heroes.get_mut(&HeroId::Emberseer).unwrap().flame_nova =
            Some(FlameNova { radius: -1.0, ..FlameNova::default() }))
        .contains("heroes.Emberseer.flame_nova: radius")
    );
    assert_eq!(
        refused(|r| r.heroes.get_mut(&HeroId::Ranger).unwrap().volley_roll =
            Some(VolleyRoll { arrows: 0, ..VolleyRoll::default() })),
        "heroes.Ranger.volley_roll: arrows must be between 1 and 16, got 0"
    );
    assert!(
        refused(|r| r.heroes.get_mut(&HeroId::Ranger).unwrap().volley_roll =
            Some(VolleyRoll { half_fan: 200.0, ..VolleyRoll::default() }))
        .starts_with("heroes.Ranger.volley_roll: half_fan")
    );
    assert_eq!(
        refused(|r| r.movement.knockback_half_life = 0.0),
        "movement: knockback_half_life must be above 0, got 0"
    );
    assert!(refused(|r| r.movement.dash_seconds = f32::NAN).starts_with("movement: dash_seconds"));
}

/// The weapon patterns' numbers are data; a file from before they were
/// (no `patterns` block) plays exactly as the shipped one.
#[test]
fn weapon_patterns_are_data_with_the_old_numbers_as_defaults() {
    let roster = Roster::shipped();
    // The shipped file and the defaults agree, bit for bit, so dropping
    // the block changes nothing.
    assert_eq!(roster.patterns, Patterns::default());
    assert_eq!(
        Patterns::default(),
        Patterns {
            arc: ArcPattern { point_blank: 10.0, span: 1.6, offset: 0.6 },
            slam: Slam { reach: 1.3, damage: 1.25, knockback: 1.5 },
            shot: ShotPattern { offset: 6.0, homing_seek: 80.0, homing_turn: 4.0 },
            ground: GroundPattern { meteor_seconds: 0.6, hammer_seconds: 0.3 },
            dash_cut: DashCut { landing_margin: 5.0 },
            crescent_wave: CrescentWave { damage: 0.7, speed: 175.0, radius: 7.0, lifetime: 0.75, pierce: 4 },
            combo: Combo { every: 3, damage: 1.6, knockback: 1.5, reach: 1.2, break_seconds: 0.5 },
        }
    );

    // The shipped file as it was: no patterns block.
    let start = SHIPPED_ROSTER.find("    patterns: (").expect("a patterns block");
    let end = start + SHIPPED_ROSTER[start..].find("\n    ),\n").expect("its end") + "\n    ),\n".len();
    let text = [&SHIPPED_ROSTER[..start], &SHIPPED_ROSTER[end..]].concat();
    assert!(
        !["point_blank", "homing_seek", "landing_margin", "crescent_wave", "break_seconds"]
            .iter()
            .any(|key| text.contains(key))
    );
    let old = Roster::from_ron(&text).expect("an older file still loads");
    assert_eq!(old.patterns, roster.patterns);
    assert_eq!(old, roster);

    // A partial block keeps the shipped numbers it leaves out.
    let partial = SHIPPED_ROSTER.replacen("point_blank: 10.0, ", "", 1).replacen("pierce: 4", "", 1);
    assert_ne!(partial, SHIPPED_ROSTER);
    assert_eq!(Roster::from_ron(&partial).unwrap().patterns, roster.patterns);
    // A block of its own may be left out too.
    let partial = SHIPPED_ROSTER.replacen("dash_cut: (landing_margin: 5.0),", "", 1);
    assert_ne!(partial, SHIPPED_ROSTER);
    assert_eq!(Roster::from_ron(&partial).unwrap().patterns, roster.patterns);
}

#[test]
fn weapon_pattern_numbers_are_checked() {
    let refused = |change: fn(&mut Roster)| {
        let mut roster = Roster::shipped();
        change(&mut roster);
        roster.validate().unwrap_err().0
    };
    assert_eq!(refused(|r| r.patterns.slam.reach = 0.0), "patterns.slam: reach must be above 0, got 0");
    assert_eq!(
        refused(|r| r.patterns.arc.point_blank = -1.0),
        "patterns.arc: point_blank must be 0 or more, got -1"
    );
    assert!(refused(|r| r.patterns.shot.homing_turn = f32::NAN).starts_with("patterns.shot: homing_turn"));
    assert_eq!(
        refused(|r| r.patterns.ground.hammer_seconds = 0.0),
        "patterns.ground: hammer_seconds must be above 0, got 0"
    );
    assert!(
        refused(|r| r.patterns.dash_cut.landing_margin = f32::INFINITY)
            .starts_with("patterns.dash_cut: landing_margin")
    );
    assert_eq!(
        refused(|r| r.patterns.crescent_wave.lifetime = 0.0),
        "patterns.crescent_wave: lifetime must be above 0, got 0"
    );
    assert_eq!(refused(|r| r.patterns.combo.damage = 0.0), "patterns.combo: damage must be above 0, got 0");
    assert!(
        refused(|r| r.patterns.combo.break_seconds = f32::NAN).starts_with("patterns.combo: break_seconds")
    );
    // Unknown fields are refused, as everywhere else.
    let typo = SHIPPED_ROSTER.replacen("landing_margin:", "landing_margn:", 1);
    assert!(Roster::from_ron(&typo).is_err());
}

/// The hero card's Attack bar: a fast weapon with small blows is not shown as
/// a weak one, and all of a fan's shots count.
#[test]
fn damage_per_second_counts_pace_and_shots() {
    let weapons = Roster::shipped().weapons;
    let of = |weapon| weapons[&weapon].damage_per_second();
    assert!(of(WeaponId::FlameTome) > of(WeaponId::MeteorRod));
    let knives = weapons[&WeaponId::ThrowingKnives];
    assert!((of(WeaponId::ThrowingKnives) - 3.0 * knives.attack.damage / knives.cooldown).abs() < 1e-3);
}
