use super::*;

#[test]
fn the_shipped_bestiary_loads() {
    let bestiary = Bestiary::shipped();
    assert_eq!(bestiary.monsters.len(), MonsterKind::ALL.len());
    assert_eq!(bestiary.dragons.len(), BossKind::ALL.len());
}

#[test]
fn difficulty_makes_monsters_tougher() {
    let bestiary = Bestiary::shipped();
    for kind in MonsterKind::ALL {
        let (easy, hard) = (bestiary.monster(kind, 1.0), bestiary.monster(kind, 3.0));
        assert_eq!(easy, *bestiary.monsters.iter().find(|spec| spec.kind == kind).unwrap());
        assert!(hard.max_health > easy.max_health);
        assert!(hard.contact_damage > easy.contact_damage);
        assert!(hard.speed < easy.speed * 1.5, "speed must not explode");
    }
    let Behavior::Skirmish { shot_damage, .. } = bestiary.monster(MonsterKind::Goblin, 2.0).behavior else {
        panic!("goblins skirmish");
    };
    assert_eq!(shot_damage, 14.0);
}

#[test]
fn scaled_stats_match_the_formula() {
    // A wyrmling at difficulty 2.0 in the shipped file: health doubles,
    // speed grows by 12 % per point and contact damage by 60 %.
    let wyrmling = Bestiary::shipped().monster(MonsterKind::Wyrmling, 2.0);
    assert_eq!(wyrmling.max_health, 84.0);
    assert_eq!(wyrmling.speed, 30.0 * 1.12);
    assert_eq!(wyrmling.contact_damage, 19.0);
    // Below 1.0 nothing gets weaker than at the start of a run.
    let slime = Bestiary::shipped().monster(MonsterKind::Slime, 0.5);
    assert_eq!((slime.max_health, slime.speed, slime.contact_damage), (18.0, 34.0, 6.0));
}

#[test]
fn dragons_escalate_and_end_with_the_tyrant() {
    let bestiary = Bestiary::shipped();
    let specs: Vec<_> = BossKind::ELDERS.iter().map(|&k| bestiary.dragon(k)).collect();
    assert!(specs.windows(2).all(|w| w[1].max_health > w[0].max_health));
}

#[test]
fn dragons_enrage_when_wounded() {
    let spec = Bestiary::shipped().dragon(BossKind::MossWyrm);
    assert_eq!(spec.phase(1.0), DragonPhase::Stalking);
    assert_eq!(spec.phase(0.1), DragonPhase::Enraged);
}

#[test]
fn a_written_bestiary_reads_back() {
    let bestiary = Bestiary::shipped();
    let text = ron::ser::to_string_pretty(&bestiary, Default::default()).unwrap();
    assert_eq!(Bestiary::from_ron(&text), Ok(bestiary));
}

/// Kumsar's monsters (#193): scarabs chase in swarms, mummy archers
/// skirmish, dune scorpions lunge with a venomous touch, and sand wurms
/// burrow. Only scarabs swarm, and only scorpions are venomous.
#[test]
fn kumsar_monsters_hunt_in_their_own_ways() {
    let bestiary = Bestiary::shipped();
    let spec = |kind| bestiary.monster(kind, 1.0);
    let scarab = spec(MonsterKind::Scarab);
    assert_eq!((scarab.behavior, scarab.group_size()), (Behavior::Chase, Some((8, 12))));
    assert!(scarab.radius < spec(MonsterKind::Slime).radius && scarab.speed > spec(MonsterKind::Slime).speed);
    assert!(matches!(spec(MonsterKind::MummyArcher).behavior, Behavior::Skirmish { .. }));
    let scorpion = spec(MonsterKind::DuneScorpion);
    assert!(matches!(scorpion.behavior, Behavior::Lunge { knockback: None, .. }));
    assert!(scorpion.venom.is_some_and(|venom| venom.per_second > 0.0 && venom.seconds > 0.0));
    assert!(matches!(spec(MonsterKind::SandWurm).behavior, Behavior::Burrow { .. }));
    for kind in MonsterKind::ALL {
        let swarms = matches!(kind, MonsterKind::Scarab | MonsterKind::Mosquito);
        assert_eq!(spec(kind).swarm.is_some(), swarms, "{kind:?}");
        // Sazkara's bog toads and leeches (#194) are venomous too.
        let venomous = matches!(kind, MonsterKind::DuneScorpion | MonsterKind::BogToad | MonsterKind::Leech);
        assert_eq!(spec(kind).venom.is_some(), venomous, "{kind:?}");
    }
    // A pack hunter's group is its pack.
    assert_eq!(spec(MonsterKind::SnowWolf).group_size(), Some((3, 5)));
    assert_eq!(spec(MonsterKind::Slime).group_size(), None);
}

/// Sazkara's monsters (#194): bog toads skirmish and spit venom,
/// leeches chase and latch on, drowned knights chase slowly behind a
/// shield, and wisps blink. Only leeches latch, and only knights bear
/// shields.
#[test]
fn sazkara_monsters_hunt_in_their_own_ways() {
    let bestiary = Bestiary::shipped();
    let spec = |kind| bestiary.monster(kind, 1.0);
    let toad = spec(MonsterKind::BogToad);
    assert!(matches!(toad.behavior, Behavior::Skirmish { .. }) && toad.venom.is_some());
    let leech = spec(MonsterKind::Leech);
    assert_eq!(leech.behavior, Behavior::Chase);
    assert!(leech.latches && leech.venom.is_some_and(|venom| venom.per_second > 0.0));
    let knight = spec(MonsterKind::DrownedKnight);
    assert_eq!(knight.behavior, Behavior::Chase);
    assert!(knight.shield.is_some_and(|shield| shield.arc > 0.0 && shield.turn > 0.0));
    // Only Kulzar's obsidian golem (#195) is slower and better armoured.
    let others = MonsterKind::ALL
        .into_iter()
        .filter(|kind| !matches!(kind, MonsterKind::DrownedKnight | MonsterKind::ObsidianGolem));
    for other in others {
        let other = spec(other);
        assert!(knight.speed < other.speed, "the knight is slower than the {:?}", other.kind);
        assert!(knight.armor >= other.armor, "and armoured like none: {:?}", other.kind);
    }
    let wisp = spec(MonsterKind::Wisp);
    assert!(wisp.flies && matches!(wisp.behavior, Behavior::Blink { .. }));
    for kind in MonsterKind::ALL {
        assert_eq!(spec(kind).latches, kind == MonsterKind::Leech, "{kind:?}");
        assert_eq!(spec(kind).shield.is_some(), kind == MonsterKind::DrownedKnight, "{kind:?}");
    }
}

/// Kulzar's monsters (#195): magma slimes chase and split in two when
/// they die, imps skirmish on the wing and blink away when struck,
/// obsidian golems lunge, slower and better armoured than any other,
/// and ash wraiths swoop through anything (they fly). Only the slime
/// splits and only the imp blinks away.
#[test]
fn kulzar_monsters_hunt_in_their_own_ways() {
    let bestiary = Bestiary::shipped();
    let spec = |kind| bestiary.monster(kind, 1.0);
    let slime = spec(MonsterKind::MagmaSlime);
    assert_eq!(slime.behavior, Behavior::Chase);
    let child = slime.split_child().expect("a magma slime splits");
    assert_eq!(slime.splits.map(|split| split.into), Some(2));
    assert!(child.max_health < slime.max_health && child.radius < slime.radius);
    assert_eq!((child.kind, child.xp_reward, child.splits), (MonsterKind::MagmaSlime, 0, None));
    assert_eq!(child.split_child(), None, "a split never splits again");
    let imp = spec(MonsterKind::Imp);
    assert!(imp.flies && matches!(imp.behavior, Behavior::Skirmish { .. }));
    assert!(imp.evades.is_some_and(|evade| evade.distance > 0.0 && evade.fade > 0.0));
    let golem = spec(MonsterKind::ObsidianGolem);
    assert!(matches!(golem.behavior, Behavior::Lunge { .. }));
    for other in MonsterKind::ALL.into_iter().filter(|kind| *kind != MonsterKind::ObsidianGolem) {
        let other = spec(other);
        assert!(golem.speed < other.speed, "the golem is slower than the {:?}", other.kind);
        assert!(golem.armor > other.armor, "and armoured like none: {:?}", other.kind);
    }
    let wraith = spec(MonsterKind::AshWraith);
    assert!(wraith.flies && wraith.behavior == Behavior::Swoop);
    for kind in MonsterKind::ALL {
        assert_eq!(spec(kind).splits.is_some(), kind == MonsterKind::MagmaSlime, "{kind:?}");
        assert_eq!(spec(kind).evades.is_some(), kind == MonsterKind::Imp, "{kind:?}");
    }
}

/// The newer foes (#598): only the drummer drives the others on, and only the
/// beetle and the cinder bomb burst, harder as the run does.
#[test]
fn the_newer_foes_drum_and_burst() {
    let bestiary = Bestiary::shipped();
    let spec = |kind| bestiary.monster(kind, 1.0);
    let bursters = [MonsterKind::BurstBeetle, MonsterKind::CinderBomb];
    for kind in MonsterKind::ALL {
        assert_eq!(spec(kind).drums.is_some(), kind == MonsterKind::Drummer, "{kind:?}");
        assert_eq!(spec(kind).bursts.is_some(), bursters.contains(&kind), "{kind:?}");
    }
    for kind in bursters {
        let (early, late) = (spec(kind).bursts.unwrap(), bestiary.monster(kind, 3.0).bursts.unwrap());
        assert!(late.damage > early.damage);
        assert!(early.radius > early.within, "{kind:?}: whoever stands still is hit");
    }
    assert!(spec(MonsterKind::Mosquito).swarm.is_some());
    assert!(spec(MonsterKind::EmberHound).group_size().is_some());

    let beetle = b_index(MonsterKind::BurstBeetle);
    let dud = Burst { within: 20.0, fuse: 0.0, radius: 30.0, damage: 5.0, knockback: 0.0 };
    assert!(refused(|b| b.monsters[beetle].bursts = Some(dud)).contains("bursts fuse"));
    let drummer = b_index(MonsterKind::Drummer);
    let slow = Drum { radius: 50.0, haste: 0.5, every: 1.0 };
    assert!(refused(|b| b.monsters[drummer].drums = Some(slow)).contains("haste"));
}

#[test]
fn malformed_splits_and_evasions_are_refused() {
    let slime = b_index(MonsterKind::MagmaSlime);
    let none = Split { into: 0, size: 0.5, health: 0.5 };
    assert!(refused(|b| b.monsters[slime].splits = Some(none)).contains("break into"));
    let many = Split { into: MAX_SPLIT + 1, size: 0.5, health: 0.5 };
    assert!(refused(|b| b.monsters[slime].splits = Some(many)).contains("break into"));
    let huge = Split { into: 2, size: 1.5, health: 0.5 };
    assert!(refused(|b| b.monsters[slime].splits = Some(huge)).contains("split's size"));
    let dead = Split { into: 2, size: 0.5, health: 0.0 };
    assert!(refused(|b| b.monsters[slime].splits = Some(dead)).contains("split's health"));
    let imp = b_index(MonsterKind::Imp);
    let nowhere = Evade { distance: 0.0, fade: 0.3, rest: 1.0 };
    assert!(refused(|b| b.monsters[imp].evades = Some(nowhere)).contains("evades distance"));
}

#[test]
fn malformed_latches_shields_and_blinks_are_refused() {
    let leech = b_index(MonsterKind::Leech);
    assert!(refused(|b| b.monsters[leech].venom = None).contains("drains by its venom"));
    let knight = b_index(MonsterKind::DrownedKnight);
    let wide = Shield { arc: 180.0, turn: 60.0, through: 0.5 };
    assert!(refused(|b| b.monsters[knight].shield = Some(wide)).contains("shield's arc"));
    let stuck = Shield { arc: 70.0, turn: 0.0, through: 0.5 };
    assert!(refused(|b| b.monsters[knight].shield = Some(stuck)).contains("shield turn"));
    for through in [0.0, 1.5, f32::NAN] {
        let shield = Shield { arc: 70.0, turn: 60.0, through };
        assert!(refused(|b| b.monsters[knight].shield = Some(shield)).contains("shield's through"));
    }
    let wisp = b_index(MonsterKind::Wisp);
    let nowhere =
        Behavior::Blink { rest: 1.0, fade: 0.3, distance: 0.0, strike_speed: 100.0, strike_time: 0.4 };
    assert!(refused(|b| b.monsters[wisp].behavior = nowhere).contains("distance"));
}

#[test]
fn malformed_swarms_venom_and_burrows_are_refused() {
    let scarab = b_index(MonsterKind::Scarab);
    assert!(refused(|b| b.monsters[scarab].swarm = Some((0, 3))).contains("swarm's size"));
    assert!(refused(|b| b.monsters[scarab].swarm = Some((5, 3))).contains("swarm's size"));
    assert!(refused(|b| b.monsters[scarab].swarm = Some((3, MAX_PACK + 1))).contains("swarm's size"));
    let wolf = b_index(MonsterKind::SnowWolf);
    assert!(refused(|b| b.monsters[wolf].swarm = Some((3, 4))).contains("cannot also come in a swarm"));
    let scorpion = b_index(MonsterKind::DuneScorpion);
    let no_venom = Venom { per_second: 0.0, seconds: 4.0 };
    assert!(refused(|b| b.monsters[scorpion].venom = Some(no_venom)).contains("venom per_second"));
    let wurm = b_index(MonsterKind::SandWurm);
    let stalled = Behavior::Burrow { burrow_speed: 0.0, windup: 0.5, surface_time: 2.0 };
    assert!(refused(|b| b.monsters[wurm].behavior = stalled).contains("burrow_speed"));
}

/// The dragon pattern of a boss, to edit in a test.
fn dragon_pattern(spec: &mut BossSpec) -> &mut DragonPattern {
    let BossPattern::Dragon(pattern) = &mut spec.pattern else { panic!("{:?} is no dragon", spec.kind) };
    pattern
}

/// The brute pattern of a boss, to edit in a test.
fn brute_pattern(spec: &mut BossSpec) -> &mut BrutePattern {
    let BossPattern::Brute(pattern) = &mut spec.pattern else { panic!("{:?} is no brute", spec.kind) };
    pattern
}

fn b_boss(kind: BossKind) -> usize {
    Bestiary::shipped().dragons.iter().position(|spec| spec.kind == kind).unwrap()
}

/// Buzkar's Yeti chieftain (#192) is a brute: tougher than the woods'
/// first elder, slower on foot, and more rings to a slam once enraged.
#[test]
fn the_yeti_chieftain_is_a_brute() {
    let bestiary = Bestiary::shipped();
    let (chieftain, wyrm) = (bestiary.dragon(BossKind::YetiChieftain), bestiary.dragon(BossKind::MossWyrm));
    let BossPattern::Brute(brute) = chieftain.pattern else { panic!("the chieftain is a brute") };
    assert!(chieftain.max_health > wyrm.max_health);
    assert!(chieftain.speed < wyrm.speed);
    assert!(brute.enraged_rings > brute.rings);
    assert!(brute.enraged_haste > 1.0);
    assert!(brute.charge_reach > brute.slam_reach);
    assert!(
        BossKind::ELDERS.iter().all(|&kind| matches!(bestiary.dragon(kind).pattern, BossPattern::Dragon(_)))
    );
}

#[test]
fn malformed_brutes_are_refused() {
    let yeti = b_boss(BossKind::YetiChieftain);
    assert!(
        refused(|b| brute_pattern(&mut b.dragons[yeti]).ring_shards = 0)
            .starts_with("YetiChieftain: ring_shards")
    );
    assert!(
        refused(|b| brute_pattern(&mut b.dragons[yeti]).enraged_rings = 1)
            .starts_with("YetiChieftain: enraged_rings")
    );
    assert!(
        refused(|b| brute_pattern(&mut b.dragons[yeti]).charge_reach = 10.0)
            .starts_with("YetiChieftain: charge_reach")
    );
    assert_eq!(
        refused(|b| brute_pattern(&mut b.dragons[yeti]).charge_speed = 0.0),
        "YetiChieftain: charge_speed must be above 0, got 0"
    );
    assert!(
        refused(|b| b.dragons.retain(|d| d.kind != BossKind::YetiChieftain))
            .starts_with("dragons: YetiChieftain must appear once")
    );
}

/// The summoner pattern of a boss, to edit in a test.
fn summoner_pattern(spec: &mut BossSpec) -> &mut SummonerPattern {
    let BossPattern::Summoner(pattern) = &mut spec.pattern else { panic!("{:?} is no summoner", spec.kind) };
    pattern
}

/// Sazkara's bosses (#194): the Drowned captain is a brute who charges
/// behind a shield (the Yeti chieftain has none); the Bog witch and the
/// Leech mother are summoners, the witch bringing fog and raising toads
/// and leeches, the mother raising leeches and feeding on them. Each is
/// tougher than the one before, and the captain tougher than Buzkar's
/// chieftain.
#[test]
fn sazkara_bosses_fight_in_their_own_ways() {
    let bestiary = Bestiary::shipped();
    let [captain, witch, mother] =
        [BossKind::DrownedCaptain, BossKind::BogWitch, BossKind::LeechMother].map(|k| bestiary.dragon(k));
    let BossPattern::Brute(brute) = captain.pattern else { panic!("the captain is a brute") };
    assert!(brute.shield_arc.is_some_and(|arc| arc > 0.0 && arc < 90.0));
    let BossPattern::Brute(yeti) = bestiary.dragon(BossKind::YetiChieftain).pattern else { panic!() };
    assert_eq!(yeti.shield_arc, None);
    let BossPattern::Summoner(hag) = witch.pattern else { panic!("the witch is a summoner") };
    let BossPattern::Summoner(brood) = mother.pattern else { panic!("the mother is a summoner") };
    assert_eq!(hag.raises, [MonsterKind::BogToad, MonsterKind::Leech]);
    assert!(hag.fog_view.is_some() && hag.heal_per_latched == 0.0);
    assert_eq!(brood.raises, [MonsterKind::Leech; 2]);
    assert!(brood.fog_view.is_none() && brood.heal_per_latched > 0.0);
    // She feeds on a few leeches at most, fewer than she may raise.
    assert!(brood.feed_cap >= 1 && brood.feed_cap < brood.raise_count);
    for summoner in [hag, brood] {
        assert!(summoner.enraged_raise_count > summoner.raise_count && summoner.enraged_haste > 1.0);
    }
    // Each boss of the chain is tougher than the one before; the first
    // is kept soft enough to be beaten early (#72).
    assert!(witch.max_health > captain.max_health && mother.max_health > witch.max_health);
}

/// Buzkar's later bosses (#192): the Frost shaman is a summoner who
/// calls in snow wolves and raises ice walls, and is frail once reached;
/// Buzhan's true form is a dragon stronger than the woods' Frost Drake,
/// with a blizzard for a last phase, below its enrage.
#[test]
fn buzkar_bosses_fight_in_their_own_ways() {
    let bestiary = Bestiary::shipped();
    let [chieftain, shaman, drake, buzhan] =
        [BossKind::YetiChieftain, BossKind::FrostShaman, BossKind::FrostDrake, BossKind::FrostDrakeTrue]
            .map(|k| bestiary.dragon(k));
    let BossPattern::Summoner(summoner) = shaman.pattern else { panic!("the shaman is a summoner") };
    assert_eq!(summoner.raises, [MonsterKind::SnowWolf; 2]);
    assert!(summoner.ice_walls.is_some_and(|walls| walls.pillars > 1 && walls.seconds > 0.0));
    assert!(summoner.fog_view.is_none() && summoner.heal_per_latched == 0.0);
    assert!(shaman.max_health < chieftain.max_health && shaman.armor == 0.0, "frail once reached");
    for kind in [BossKind::BogWitch, BossKind::LeechMother] {
        let BossPattern::Summoner(other) = bestiary.dragon(kind).pattern else { panic!() };
        assert_eq!(other.ice_walls, None, "{kind:?}");
    }
    let (BossPattern::Dragon(home), BossPattern::Dragon(woods)) = (buzhan.pattern, drake.pattern) else {
        panic!("both are dragons")
    };
    assert!(buzhan.max_health > drake.max_health && buzhan.contact_damage > drake.contact_damage);
    assert!(home.breath_damage > woods.breath_damage && home.breath_projectiles > woods.breath_projectiles);
    let blizzard = home.blizzard.expect("a blizzard phase");
    assert!(blizzard.below < buzhan.enrage_below, "after the enrage");
    assert!(BossKind::ELDERS.iter().all(|&kind| match bestiary.dragon(kind).pattern {
        BossPattern::Dragon(pattern) => pattern.blizzard.is_none(),
        _ => false,
    }));
}

#[test]
fn malformed_blizzards_and_ice_walls_are_refused() {
    fn blizzard(b: &mut Bestiary) -> &mut Blizzard {
        let buzhan = b_boss(BossKind::FrostDrakeTrue);
        dragon_pattern(&mut b.dragons[buzhan]).blizzard.as_mut().unwrap()
    }
    assert!(refused(|b| blizzard(b).below = 1.0).starts_with("FrostDrakeTrue: blizzard below"));
    assert!(refused(|b| blizzard(b).sweep_shots = 0).starts_with("FrostDrakeTrue: blizzard sweep_shots"));
    assert_eq!(refused(|b| blizzard(b).view = 0.0), "FrostDrakeTrue: blizzard view must be above 0, got 0");
    fn walls(b: &mut Bestiary) -> &mut IceWalls {
        let shaman = b_boss(BossKind::FrostShaman);
        summoner_pattern(&mut b.dragons[shaman]).ice_walls.as_mut().unwrap()
    }
    assert!(refused(|b| walls(b).pillars = 0).starts_with("FrostShaman: ice_walls pillars"));
    assert_eq!(
        refused(|b| walls(b).seconds = -1.0),
        "FrostShaman: ice_walls seconds must be above 0, got -1"
    );
}

#[test]
fn malformed_shields_and_summoners_are_refused() {
    let captain = b_boss(BossKind::DrownedCaptain);
    assert!(
        refused(|b| brute_pattern(&mut b.dragons[captain]).shield_arc = Some(180.0))
            .starts_with("DrownedCaptain: shield_arc")
    );
    let witch = b_boss(BossKind::BogWitch);
    assert!(
        refused(|b| summoner_pattern(&mut b.dragons[witch]).raise_count = 0)
            .starts_with("BogWitch: raise_count and bolts")
    );
    assert!(
        refused(|b| summoner_pattern(&mut b.dragons[witch]).enraged_raise_count = 1)
            .starts_with("BogWitch: enraged_raise_count")
    );
    assert!(
        refused(|b| summoner_pattern(&mut b.dragons[witch]).minion_cap = 2)
            .starts_with("BogWitch: minion_cap")
    );
    assert_eq!(
        refused(|b| summoner_pattern(&mut b.dragons[witch]).fog_view = Some(0.0)),
        "BogWitch: fog_view must be above 0, got 0"
    );
    assert_eq!(
        refused(|b| summoner_pattern(&mut b.dragons[witch]).heal_per_latched = -1.0),
        "BogWitch: heal_per_latched must be 0 or more, got -1"
    );
    let mother = b_boss(BossKind::LeechMother);
    assert_eq!(
        refused(|b| summoner_pattern(&mut b.dragons[mother]).feed_cap = 0),
        "LeechMother: feed_cap must be at least 1 when it heals"
    );
}

/// The hydra pattern of a boss, to edit in a test.
fn hydra_pattern(spec: &mut BossSpec) -> &mut HydraPattern {
    let BossPattern::Hydra(pattern) = &mut spec.pattern else { panic!("{:?} is no hydra", spec.kind) };
    pattern
}

/// Sazkara's last boss (#194): Yedra, the Hydra, rises with several
/// heads, each easier to fell than the whole Leech mother but sturdier
/// than a drowned knight; a cut head grows back after a few seconds
/// unless its stump is burned shut, which takes less than a head. Its
/// heads, stumps and body together are the toughest of Sazkara's
/// bosses.
#[test]
fn the_hydra_rises_with_heads_that_regrow() {
    let bestiary = Bestiary::shipped();
    let hydra = bestiary.dragon(BossKind::Hydra);
    let BossPattern::Hydra(pattern) = hydra.pattern else { panic!("Yedra is a hydra") };
    assert!(pattern.heads >= 3, "{} heads", pattern.heads);
    let knight = bestiary.monster(MonsterKind::DrownedKnight, 1.0);
    assert!(pattern.head_health > knight.max_health);
    assert!(pattern.stump_health < pattern.head_health);
    assert!((2.0..=8.0).contains(&pattern.regrow_seconds), "a few seconds: {}", pattern.regrow_seconds);
    assert!(pattern.enraged_haste > 1.0);
    let mother = bestiary.dragon(BossKind::LeechMother);
    let heads = pattern.heads as f32 * (pattern.head_health + pattern.stump_health);
    assert!(hydra.max_health + heads > mother.max_health);
}

#[test]
fn malformed_hydras_are_refused() {
    let hydra = b_boss(BossKind::Hydra);
    assert_eq!(
        refused(|b| hydra_pattern(&mut b.dragons[hydra]).heads = 0),
        format!("Hydra: heads must be 1 to {MAX_HEADS}, got 0")
    );
    assert_eq!(
        refused(|b| hydra_pattern(&mut b.dragons[hydra]).regrow_seconds = 0.0),
        "Hydra: regrow_seconds must be above 0, got 0"
    );
    assert_eq!(
        refused(|b| hydra_pattern(&mut b.dragons[hydra]).neck_spread_degrees = 360.0),
        "Hydra: neck_spread_degrees must be below 360"
    );
}

/// Kumsar's chain (#193): Akratun, the Scorpion queen, is a brute that
/// leaves pools of venom and calls in dune scorpions; Sinbek, the Tomb
/// guardian, a slow sentinel that sweeps beams, tougher than she is;
/// and Sahrak, the Sand serpent, a burrower, the toughest of the three.
/// No other boss leaves pools or calls anything in.
#[test]
fn kumsars_bosses_fight_in_their_own_ways() {
    let bestiary = Bestiary::shipped();
    let [queen, guardian, serpent] =
        [BossKind::ScorpionQueen, BossKind::TombGuardian, BossKind::SandSerpent].map(|k| bestiary.dragon(k));
    let BossPattern::Brute(brute) = queen.pattern else { panic!("the queen is a brute") };
    let pools = brute.venom_pools.expect("the queen leaves venom");
    assert!(pools.venom.per_second > 0.0 && pools.seconds > pools.every);
    let calls = brute.calls.expect("the queen calls scorpions");
    assert_eq!(calls.kind, MonsterKind::DuneScorpion);
    let BossPattern::Sentinel(sentinel) = guardian.pattern else { panic!("the guardian is a sentinel") };
    assert!(guardian.speed < queen.speed, "the guardian plods");
    assert!(sentinel.enraged_beams > sentinel.beams && sentinel.beam_reach > 100.0);
    let BossPattern::Burrower(burrower) = serpent.pattern else { panic!("Sahrak is a burrower") };
    assert!(burrower.surface_seconds > 0.0 && burrower.enraged_haste > 1.0);
    assert!(queen.max_health < guardian.max_health && guardian.max_health < serpent.max_health);
    for kind in BossKind::ALL.into_iter().filter(|&kind| kind != BossKind::ScorpionQueen) {
        if let BossPattern::Brute(other) = bestiary.dragon(kind).pattern {
            assert!(other.venom_pools.is_none() && other.calls.is_none(), "{kind:?}");
        }
    }
}

/// A brute written before pools and calls existed reads as one without.
#[test]
fn a_brute_without_pools_or_calls_still_reads() {
    let bestiary = Bestiary::shipped();
    let BossPattern::Brute(yeti) = bestiary.dragon(BossKind::YetiChieftain).pattern else { panic!() };
    let text = ron::ser::to_string(&yeti).unwrap();
    assert!(!text.contains("venom_pools") && !text.contains("calls"), "{text}");
    assert_eq!(ron::from_str::<BrutePattern>(&text), Ok(yeti));
}

fn sentinel_pattern(spec: &mut BossSpec) -> &mut SentinelPattern {
    let BossPattern::Sentinel(pattern) = &mut spec.pattern else { panic!("{:?} is no sentinel", spec.kind) };
    pattern
}

fn burrower_pattern(spec: &mut BossSpec) -> &mut BurrowerPattern {
    let BossPattern::Burrower(pattern) = &mut spec.pattern else { panic!("{:?} is no burrower", spec.kind) };
    pattern
}

#[test]
fn malformed_kumsar_bosses_are_refused() {
    let queen = b_boss(BossKind::ScorpionQueen);
    assert!(
        refused(|b| brute_pattern(&mut b.dragons[queen]).calls.as_mut().unwrap().count = 0)
            .starts_with("ScorpionQueen: calls count")
    );
    assert_eq!(
        refused(|b| brute_pattern(&mut b.dragons[queen]).venom_pools.as_mut().unwrap().radius = 0.0),
        "ScorpionQueen: venom_pools radius must be above 0, got 0"
    );
    let guardian = b_boss(BossKind::TombGuardian);
    assert_eq!(
        refused(|b| sentinel_pattern(&mut b.dragons[guardian]).beams = 0),
        format!("TombGuardian: beams must be 1 to {MAX_BEAMS}, got 0")
    );
    assert!(
        refused(|b| sentinel_pattern(&mut b.dragons[guardian]).enraged_beams = 1)
            .starts_with("TombGuardian: enraged_beams")
    );
    assert_eq!(
        refused(|b| sentinel_pattern(&mut b.dragons[guardian]).sweep_seconds = 0.0),
        "TombGuardian: sweep_seconds must be above 0, got 0"
    );
    let serpent = b_boss(BossKind::SandSerpent);
    assert_eq!(
        refused(|b| burrower_pattern(&mut b.dragons[serpent]).spit_shots = 0),
        "SandSerpent: spit_shots must be at least 1"
    );
    assert_eq!(
        refused(|b| burrower_pattern(&mut b.dragons[serpent]).max_under = 0.0),
        "SandSerpent: max_under must be above 0, got 0"
    );
}

/// Kulzar's bosses (#195): the colossus' slams crack the ground, the
/// Imp lord steps between portals and raises imps, the wraith queen
/// sweeps gales of ash, and Kulhan's true form calls down meteors and
/// fights his last phase on a floor of lava. No other boss does any of
/// it.
#[test]
fn kulzars_bosses_fight_in_their_own_ways() {
    let bestiary = Bestiary::shipped();
    let [colossus, lord, queen, ash] =
        [BossKind::ObsidianColossus, BossKind::ImpLord, BossKind::WraithQueen, BossKind::AshenTyrantTrue]
            .map(|k| bestiary.dragon(k));
    let BossPattern::Brute(brute) = colossus.pattern else { panic!("the colossus is a brute") };
    let cracks = brute.lava_cracks.expect("its slams crack the ground");
    assert!(cracks.enraged_count > cracks.count && cracks.length > brute.slam_reach);
    let BossPattern::Summoner(summoner) = lord.pattern else { panic!("the Imp lord is a summoner") };
    assert_eq!(summoner.raises, [MonsterKind::Imp, MonsterKind::Imp]);
    let portals = summoner.portals.expect("he steps between portals");
    assert!(portals.count >= 3 && portals.ring > 0.0);
    let BossPattern::Sentinel(sentinel) = queen.pattern else { panic!("the queen is a sentinel") };
    assert_eq!(sentinel.beam, Beam::Ash);
    let BossPattern::Dragon(dragon) = ash.pattern else { panic!("the Ash Lord is a dragon") };
    let meteors = dragon.meteors.expect("he calls down meteors");
    assert!(meteors.warn > 0.5, "a meteor is marked well before it lands");
    let floor = dragon.lava_floor.expect("his last phase is a floor of lava");
    assert!(floor.below < ash.enrage_below && floor.warn > 1.0 && floor.island_radius > 10.0);
    assert_eq!(dragon.last_phase_below(), Some(floor.below));
    let elder = bestiary.dragon(BossKind::AshenTyrant);
    assert!(ash.max_health > elder.max_health, "stronger at home");
    for kind in BossKind::ALL {
        let others = match bestiary.dragon(kind).pattern {
            BossPattern::Brute(other) => other.lava_cracks.is_some() && kind != BossKind::ObsidianColossus,
            BossPattern::Summoner(other) => other.portals.is_some() && kind != BossKind::ImpLord,
            BossPattern::Sentinel(other) => (other.beam == Beam::Ash) != (kind == BossKind::WraithQueen),
            BossPattern::Dragon(other) => {
                (other.meteors.is_some() || other.lava_floor.is_some()) && kind != BossKind::AshenTyrantTrue
            }
            _ => false,
        };
        assert!(!others, "{kind:?}");
    }
}

#[test]
fn malformed_kulzar_bosses_are_refused() {
    let colossus = b_boss(BossKind::ObsidianColossus);
    assert!(
        refused(|b| brute_pattern(&mut b.dragons[colossus]).lava_cracks.as_mut().unwrap().enraged_count = 1)
            .starts_with("ObsidianColossus: lava_cracks count")
    );
    let lord = b_boss(BossKind::ImpLord);
    assert_eq!(
        refused(|b| summoner_pattern(&mut b.dragons[lord]).portals.as_mut().unwrap().count = 1),
        format!("ImpLord: portals count must be 2 to {MAX_PORTALS}")
    );
    let ash = b_boss(BossKind::AshenTyrantTrue);
    assert_eq!(
        refused(|b| dragon_pattern(&mut b.dragons[ash]).meteors.as_mut().unwrap().warn = 0.0),
        "AshenTyrantTrue: meteors warn must be above 0, got 0"
    );
    assert!(
        refused(|b| dragon_pattern(&mut b.dragons[ash]).lava_floor.as_mut().unwrap().below = 1.0)
            .starts_with("AshenTyrantTrue: lava_floor below")
    );
    assert_eq!(
        refused(|b| dragon_pattern(&mut b.dragons[ash]).lava_floor.as_mut().unwrap().seconds = 99.0),
        "AshenTyrantTrue: lava_floor seconds must be at most every"
    );
    // A sentinel written before beams had a look reads as light.
    let BossPattern::Sentinel(guardian) = Bestiary::shipped().dragon(BossKind::TombGuardian).pattern else {
        panic!()
    };
    let text = ron::ser::to_string(&guardian).unwrap().replace(",beam:Light", "");
    assert!(!text.contains("beam:"), "{text}");
    assert_eq!(ron::from_str::<SentinelPattern>(&text), Ok(guardian));
}

fn refused(edit: impl FnOnce(&mut Bestiary)) -> String {
    let mut bestiary = Bestiary::shipped();
    edit(&mut bestiary);
    let text = ron::ser::to_string(&bestiary).unwrap();
    Bestiary::from_ron(&text).expect_err("should be refused").0
}

#[test]
fn malformed_files_are_refused_with_a_clear_error() {
    let error = Bestiary::from_ron("(difficulty: (speed: 0.1), monsters: [], dragons: [])").unwrap_err();
    assert!(error.0.contains("contact_damage"), "{error}");
    assert!(Bestiary::from_ron("not ron at all").is_err());

    assert_eq!(refused(|b| b.monsters[0].max_health = -5.0), "Slime: max_health must be above 0, got -5");
    assert_eq!(
        refused(|b| b.monsters.retain(|m| m.kind != MonsterKind::Bat)),
        "monsters: Bat must appear once, found 0"
    );
    assert_eq!(
        refused(|b| {
            let copy = b.dragons[0];
            b.dragons.push(copy);
        }),
        "dragons: MossWyrm must appear once, found 2"
    );
    assert!(refused(|b| b.dragons[1].enrage_below = 1.5).starts_with("FrostDrake: enrage_below"));
    assert!(
        refused(|b| dragon_pattern(&mut b.dragons[2]).breath_projectiles = 0)
            .starts_with("AshenTyrant: breath_projectiles")
    );
    assert!(
        refused(|b| dragon_pattern(&mut b.dragons[0]).nova_projectiles = 0)
            .starts_with("MossWyrm: nova_projectiles")
    );
    assert!(refused(|b| b.difficulty.speed = -0.1).starts_with("difficulty: speed"));
    assert_eq!(
        refused(|b| b.difficulty.contact_damage = f32::INFINITY),
        "difficulty: contact_damage must be 0 or more, got inf"
    );
    let typo = SHIPPED_BESTIARY.replacen("max_health: 18.0", "max_heath: 18.0", 1);
    assert!(Bestiary::from_ron(&typo).unwrap_err().0.contains("max_heath"));
    let goblin = b_index(MonsterKind::Goblin);
    assert_eq!(
        refused(|b| b.monsters[goblin].behavior = Behavior::Skirmish {
            preferred_distance: 72.0,
            shot_cooldown: 0.0,
            shot_damage: 7.0,
            shot_speed: 95.0
        }),
        "Goblin: shot_cooldown must be above 0, got 0"
    );
}

fn b_index(kind: MonsterKind) -> usize {
    Bestiary::shipped().monsters.iter().position(|spec| spec.kind == kind).unwrap()
}
