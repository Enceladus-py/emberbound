//! The wallet, unlocks, gear, loadouts and progress through the realms.

use super::*;

#[test]
fn only_owned_gear_is_worn_and_each_in_its_own_slot() {
    let mut profile = Profile::default();
    assert!(!profile.equip(Slot::Ring, Some(GearId::CopperRing)), "not owned");
    assert!(profile.grant_gear(GearId::CopperRing));
    assert!(!profile.grant_gear(GearId::CopperRing), "already owned");
    assert!(!profile.equip(Slot::Boots, Some(GearId::CopperRing)), "a ring isn't boots");
    assert!(profile.equipped.is_empty());
    assert!(profile.equip(Slot::Ring, Some(GearId::CopperRing)));
    assert_eq!(profile.equipped.get(Slot::Ring), Some(GearId::CopperRing));
    assert!(profile.equip(Slot::Ring, None));
    assert!(profile.equipped.is_empty());
}

#[test]
fn found_gear_is_counted_and_only_a_full_stack_becomes_gold() {
    use crate::gear::{Drops, GearTable, Rarity, STACK_CAP};

    let table = GearTable::shipped();
    let mut profile = Profile { gold: 5, ..Profile::default() };
    profile.grant_gear(GearId::SwiftBoots);
    let drops = Drops { items: vec![GearId::BoneCharm, GearId::SwiftBoots, GearId::BoneCharm], pity: 3 };
    let found = profile.receive_drops(&drops, &table);
    assert_eq!(
        found,
        [
            Found { item: GearId::BoneCharm, rarity: Rarity::Common, duplicate_gold: None },
            Found { item: GearId::SwiftBoots, rarity: Rarity::Rare, duplicate_gold: None },
            Found { item: GearId::BoneCharm, rarity: Rarity::Common, duplicate_gold: None },
        ]
    );
    assert_eq!(
        (profile.owned_gear.count(GearId::BoneCharm), profile.owned_gear.count(GearId::SwiftBoots)),
        (2, 2)
    );
    assert_eq!(profile.gold, 5, "duplicates are kept, not sold");
    assert_eq!(profile.gear_pity, 3);

    profile.owned_gear.set(GearId::BoneCharm, STACK_CAP);
    let full = profile.receive_drops(&Drops { items: vec![GearId::BoneCharm], pity: 0 }, &table);
    let common = table.drops.sell_gold.common;
    assert_eq!(full[0].duplicate_gold, Some(common), "past the stack: sold at once");
    assert_eq!(profile.gold, 5 + common);
    assert_eq!(profile.stats.gold_earned, 0, "not a run's earnings");
}

#[test]
fn gear_is_sold_for_gold_but_never_the_last_worn_copy() {
    use crate::gear::GearTable;

    let table = GearTable::shipped();
    let mut profile = Profile::default();
    profile.grant_gear(GearId::SwiftBoots);
    profile.grant_gear(GearId::SwiftBoots);
    assert!(profile.equip(Slot::Boots, Some(GearId::SwiftBoots)));
    let price = table.sell_gold(GearId::SwiftBoots);
    assert_eq!(profile.sell_gear(GearId::SwiftBoots, &table), Some(price));
    assert_eq!(profile.sell_gear(GearId::SwiftBoots, &table), None, "the last copy is worn");
    assert_eq!((profile.gold, profile.owned_gear.count(GearId::SwiftBoots)), (price, 1));
    assert_eq!(profile.sell_gear(GearId::CopperRing, &table), None, "none owned");

    profile.owned_gear.extend([
        GearId::CopperRing,
        GearId::CopperRing,
        GearId::LeatherBoots,
        GearId::LeatherBoots,
        GearId::LeatherBoots,
        GearId::ClayAmulet,
        GearId::EmberRing,
    ]);
    assert!(profile.equip(Slot::Ring, Some(GearId::CopperRing)));
    let gold = profile.sell_spare_commons(&table);
    assert_eq!(gold, 3 * table.drops.sell_gold.common);
    assert_eq!(profile.owned_gear.count(GearId::CopperRing), 1, "the worn copy stays");
    assert_eq!(profile.owned_gear.count(GearId::LeatherBoots), 1, "one of each is no spare");
    assert_eq!(profile.owned_gear.count(GearId::ClayAmulet), 1, "nor is the only one");
    assert_eq!(profile.sell_spare_commons(&table), 0, "no spares are left");
    assert!(profile.owns_gear(GearId::EmberRing), "a Rare is kept");
    let back = Profile::from_text(&profile.to_text());
    assert_eq!(back.owned_gear, profile.owned_gear);
}

#[test]
fn ember_trials_open_one_by_one_after_a_clear_and_are_saved() {
    let mut profile = Profile::default();
    assert_eq!(profile.trials_open(RealmId::Emberwood, 10), 0, "none before a clear");
    profile.record_realm_run(RealmId::Emberwood, 0, 500.0, true);
    assert_eq!(profile.trials_open(RealmId::Emberwood, 10), 1);
    profile.record_trial(RealmId::Emberwood, 1);
    profile.record_trial(RealmId::Emberwood, 0);
    assert_eq!(profile.trials_open(RealmId::Emberwood, 10), 2, "a lower win never takes one back");
    assert_eq!(profile.trials_open(RealmId::Emberwood, 1), 1, "at most the tuning's most");
    profile.trial = 2;
    let read = Profile::from_text(&profile.to_text());
    assert_eq!((read.trial, read.realm(RealmId::Emberwood).trials), (2, 1));
    let mut fixture = Profile::default();
    fixture.open_trials(RealmId::Marsh, 3);
    assert_eq!(fixture.trials_open(RealmId::Marsh, 10), 3);
}

#[test]
fn held_achievement_gold_is_saved_and_released_once() {
    let mut profile = Profile { gold: 10, achievement_gold: 150, ..Profile::default() };
    let text = profile.to_text();
    assert!(text.contains("achievement_gold=150\n"), "{text}");
    let mut loaded = Profile::from_text(&text);
    assert_eq!(loaded.achievement_gold, 150);
    assert_eq!(loaded.release_achievement_gold(), 150);
    assert_eq!((loaded.gold, loaded.achievement_gold), (160, 0));
    assert_eq!(loaded.release_achievement_gold(), 0, "paid once");
    assert!(!loaded.to_text().contains("achievement_gold"), "nothing held, nothing saved");
    profile.achievement_gold = 0;
    assert!(!profile.to_text().contains("achievement_gold"));
}

#[test]
fn the_game_lowers_the_quality_once_and_never_over_the_players_choice() {
    let mut settings = Settings::default();
    settings.auto_lower_graphics();
    assert_eq!((settings.graphics, settings.graphics_set_by), (GraphicsQuality::Low, QualitySetBy::Auto));
    assert!(!settings.graphics_unset(), "no second look");
    let saved = Profile { settings, ..Profile::default() }.to_text();
    assert_eq!(Profile::from_text(&saved).settings, settings, "the pick survives a restart");

    let mut chosen = Settings::default();
    chosen.choose_graphics(GraphicsQuality::High);
    chosen.auto_lower_graphics();
    assert_eq!(chosen.graphics, GraphicsQuality::High, "the player's High stays High");
    settings.choose_graphics(GraphicsQuality::High);
    assert_eq!(settings.graphics_set_by, QualitySetBy::Player, "back to High by hand, for good");
}

#[test]
fn volumes_mix_master_and_bus_and_mute_silences() {
    let volumes = Volumes { master: 5, music: 10, effects: 4, interface: 0, muted: false };
    assert!((volumes.gain(Bus::Music) - 0.5).abs() < 1e-6);
    assert!((volumes.gain(Bus::Effects) - 0.2).abs() < 1e-6);
    assert_eq!(volumes.gain(Bus::Interface), 0.0);
    assert_eq!(Volumes { muted: true, ..volumes }.gain(Bus::Music), 0.0);
}

#[test]
fn starting_picks_are_always_unlocked() {
    let profile = Profile::from_text("heroes=\ndragons=rime\n");
    assert!(profile.unlocked_heroes.contains(&HeroId::Warrior));
    assert!(profile.unlocked_dragons.contains(&DragonId::Cinder));
    assert!(profile.has_hero(HeroId::Warrior) && profile.has_dragon(DragonId::Cinder));
}

#[test]
fn the_selected_weapon_always_belongs_to_the_selected_hero() {
    let old_save = Profile::from_text("heroes=ranger\nselected.hero=ranger\n");
    assert_eq!((old_save.selected.hero, old_save.selected.weapon), (HeroId::Ranger, WeaponId::Longbow));
    let mismatched = Profile::from_text("heroes=bastion\nselected.weapon=spear\nselected.hero=bastion\n");
    assert_eq!(mismatched.selected.weapon, WeaponId::ShieldMace);
    let kept = Profile::from_text("weapons=spear\nselected.weapon=spear\n");
    assert_eq!(kept.selected, Loadout { weapon: WeaponId::Spear, ..Loadout::default() });

    let loadout = Loadout::new(HeroId::Duelist, None, DragonId::Cinder, RealmId::Emberwood);
    assert_eq!(loadout.weapon, WeaponId::TwinDaggers);
    assert_eq!(
        Loadout::new(HeroId::Duelist, Some(WeaponId::Katana), DragonId::Cinder, RealmId::Emberwood).weapon,
        WeaponId::Katana
    );
    assert_eq!(
        Loadout::new(HeroId::Duelist, Some(WeaponId::Spear), DragonId::Cinder, RealmId::Emberwood).weapon,
        WeaponId::TwinDaggers
    );
}

#[test]
fn a_loadout_falls_back_to_what_the_player_owns() {
    let profile = Profile::from_text("gold=90\nheroes=warrior,ranger\nweapons=crossbow\ndragons=cinder\n");
    let pick = |hero, weapon, dragon, realm| Loadout { hero, weapon, dragon, realm };
    let owned = pick(HeroId::Ranger, WeaponId::Crossbow, DragonId::Cinder, RealmId::Emberwood);
    assert_eq!(profile.playable_with(owned, Some(5), false), owned);

    let cases = [
        // An unowned hero: back to the Warrior with their starting weapon.
        (
            pick(HeroId::Bastion, WeaponId::Warhammer, DragonId::Cinder, RealmId::Emberwood),
            Loadout::default(),
        ),
        // An unowned bought weapon: the hero's starting weapon.
        (
            pick(HeroId::Ranger, WeaponId::Glaive, DragonId::Cinder, RealmId::Emberwood),
            pick(HeroId::Ranger, WeaponId::Longbow, DragonId::Cinder, RealmId::Emberwood),
        ),
        // An unowned dragon: Cinder.
        (pick(HeroId::Ranger, WeaponId::Crossbow, DragonId::Rime, RealmId::Emberwood), owned),
        // A locked realm: the first one.
        (pick(HeroId::Ranger, WeaponId::Crossbow, DragonId::Cinder, RealmId::ALL[1]), owned),
    ];
    for (asked, expected) in cases {
        assert_eq!(profile.playable_with(asked, Some(5), false), expected, "{asked:?}");
        assert_eq!(
            profile.playable_with(asked, Some(5), true),
            Loadout::new(asked.hero, Some(asked.weapon), asked.dragon, asked.realm)
        );
    }

    // Without a threshold the realm is left to run setup.
    let later = pick(HeroId::Warrior, WeaponId::Longsword, DragonId::Cinder, RealmId::ALL[1]);
    assert_eq!(profile.playable_with(later, None, false), later);
    // Once the realm before it has enough objectives, it is kept.
    let mut further = profile.clone();
    further
        .realm_progress
        .insert(RealmId::ALL[0], RealmProgress { objectives_done: 5, best_time: None, trials: 0 });
    assert_eq!(further.playable_with(later, Some(5), false), later);
}

#[test]
fn a_fixture_owns_what_it_selects() {
    let mut profile = Profile::default();
    let loadout = Loadout::new(HeroId::Ranger, Some(WeaponId::Glaive), DragonId::Rime, RealmId::ALL[1]);
    profile.own_and_select(loadout, 5);
    assert_eq!(profile.selected, loadout);
    assert_eq!(profile.playable_with(loadout, Some(5), false), loadout);
}

#[test]
fn earned_gold_goes_in_the_wallet_and_the_lifetime_stats() {
    let mut profile = Profile { gold: 10, ..Profile::default() };
    profile.earn(76);
    profile.earn(u64::MAX);
    assert_eq!((profile.gold, profile.stats.gold_earned), (u64::MAX, u64::MAX));
    let mut fresh = Profile::default();
    fresh.earn(76);
    assert_eq!((fresh.gold, fresh.stats.gold_earned), (76, 76));
    fresh.gold += 2_000;
    assert!(fresh.unlock_hero(HeroId::Duelist));
    assert_eq!(fresh.stats.gold_earned, 76, "spending leaves the stat alone");
}

#[test]
fn spending_takes_gold_only_from_a_wallet_that_holds_it() {
    let mut profile = Profile { gold: 150, ..Profile::default() };
    assert!(profile.spend(100));
    assert_eq!(profile.gold, 50);
    assert!(!profile.spend(51), "short");
    assert_eq!(profile.gold, 50, "nothing spent");
    assert!(profile.spend(50));
    assert_eq!(profile.gold, 0);
}

#[test]
fn forge_points_are_bought_with_gold_and_saved() {
    let table = ForgeTable::shipped();
    let first = table.point_price(0).unwrap();
    let mut profile = Profile { gold: first + 10, ..Profile::default() };
    assert_eq!(profile.buy_forge_point(&table), Ok(first));
    assert_eq!((profile.gold, profile.forge.points), (10, 1));
    let price = table.point_price(1).unwrap();
    assert_eq!(profile.buy_forge_point(&table), Err(ForgeError::Short { price }));
    assert_eq!((profile.gold, profile.forge.points), (10, 1), "nothing spent");
    profile.forge.take(ForgeNode::BladeEdge, &table).unwrap();

    let back = Profile::from_text(&profile.to_text());
    assert_eq!((back.gold, &back.forge), (10, &profile.forge));

    profile.forge.points = table.points.most;
    profile.gold = 1_000_000;
    assert_eq!(profile.buy_forge_point(&table), Err(ForgeError::NoMorePoints));
}

#[test]
fn a_forge_bought_by_the_node_becomes_points_once() {
    let old = Profile::from_text("gold=5\nforge.build.0=ember_spark,ember_coin\nforge.spent.0=135\n");
    assert_eq!(old.forge.points, 2);
    assert_eq!(old.forge.active().nodes.len(), 2);
    assert_eq!(old.gold, 5 + 135 - 60, "the first point's price; the second came with the build");
    let text = old.to_text();
    assert!(!text.contains("forge.spent"), "never given back twice");
    assert_eq!(Profile::from_text(&text), old);
}

#[test]
fn old_forge_ranks_are_refunded_once() {
    let old =
        Profile::from_text("gold=5\nforge.vitality=2\nforge.might=lots\nforge.greed=300\nforge.luck=3\n");
    let refund = 100 + 300 + (120 + 360 + 720 + 1_200 + 1_800);
    assert_eq!(old.gold, 5 + refund, "Vitality 2 and Greed at the old cap");
    assert_eq!(old.forge.refunded, refund, "told once on the Forge screen");
    assert!(old.forge.active().nodes.is_empty());
    let text = old.to_text();
    assert!(!text.contains("forge.vitality"), "never refunded twice");
    assert!(text.contains("forge.luck=3"), "an unknown key is kept");
    assert_eq!(Profile::from_text(&text).gold, old.gold);
}

#[test]
fn a_weapon_comes_with_its_hero_or_is_bought() {
    let mut profile = Profile::default();
    assert!(profile.has_weapon(WeaponId::Longsword));
    assert!(!profile.owns_weapon(WeaponId::Longbow) && !profile.owns_weapon(WeaponId::Spear));
    if !TESTING_UNLOCK_ALL {
        assert!(!profile.has_weapon(WeaponId::Spear));
        assert!(!profile.has_weapon(WeaponId::Longbow), "the Ranger is locked");
        profile.unlocked_weapons.insert(WeaponId::Spear);
        assert!(profile.has_weapon(WeaponId::Spear));
    }
    profile.unlocked_heroes.insert(HeroId::Ranger);
    assert!(profile.has_weapon(WeaponId::Longbow) && profile.owns_weapon(WeaponId::Longbow));
}

#[test]
fn heroes_and_weapons_are_bought_with_gold() {
    let mut profile = Profile { gold: 2_000, ..Profile::default() };
    assert!(!profile.unlock_hero(HeroId::Warrior), "already owned");
    assert!(!profile.unlock_weapon(WeaponId::Longbow), "the Ranger is not owned");
    assert!(!profile.unlock_hero(HeroId::Ranger), "2,500 is more than 2,000");
    assert_eq!(profile.gold, 2_000);
    assert!(profile.unlock_hero(HeroId::Duelist));
    assert_eq!(profile.gold, 500);
    assert!(profile.unlocked_heroes.contains(&HeroId::Duelist));
    assert!(!profile.unlock_weapon(WeaponId::TwinDaggers), "comes with the hero");
    assert!(!profile.unlock_weapon(WeaponId::Katana), "800 is more than 500");
    profile.gold = 1_000;
    assert!(profile.unlock_weapon(WeaponId::Katana));
    assert_eq!(profile.gold, 200);
    assert!(!profile.unlock_weapon(WeaponId::Katana), "bought once");
    assert_eq!(Profile::from_text(&profile.to_text()), profile);
}

#[test]
fn dragons_are_bought_with_gold() {
    let mut profile = Profile { gold: 2_000, ..Profile::default() };
    assert!(!profile.unlock_dragon(DragonId::Cinder), "comes free");
    assert!(!profile.unlock_dragon(DragonId::Volta), "2,500 is more than 2,000");
    assert_eq!(profile.gold, 2_000);
    assert!(profile.unlock_dragon(DragonId::Rime));
    assert_eq!(profile.gold, 500);
    assert!(profile.owns_dragon(DragonId::Rime));
    assert!(!profile.unlock_dragon(DragonId::Rime), "bought once");
    assert_eq!(profile.gold, 500);
    assert_eq!(Profile::from_text(&profile.to_text()), profile);
}

#[test]
fn a_finished_run_adds_to_the_totals_and_the_record() {
    let mut profile = Profile::default();
    let first =
        BestRun { dragons_slain: 1, level: 5, kills: 40, elapsed: 100.0, chain: BestRun::USUAL_CHAIN };
    assert!(profile.record_run(first));
    let worse = BestRun { dragons_slain: 0, level: 3, kills: 10, elapsed: 50.0, chain: BestRun::USUAL_CHAIN };
    assert!(!profile.record_run(worse));
    assert_eq!(profile.best_run, Some(first));
    assert_eq!(
        profile.stats,
        LifetimeStats {
            runs: 2,
            victories: 0,
            kills: 50,
            dragons_slain: 1,
            gold_earned: 0,
            seconds_played: 150.0,
        }
    );
}

#[test]
fn each_realm_opens_after_objectives_in_the_one_before() {
    assert_eq!(RealmId::ALL[0], RealmId::Emberwood);
    assert_eq!(RealmId::Emberwood.previous(), None);
    assert_eq!(RealmId::ALL[1].previous(), Some(RealmId::Emberwood));
    let mut profile = Profile::default();
    assert!(profile.owns_realm(RealmId::Emberwood, 5), "Yarpak Woods is always open");
    assert!(!profile.owns_realm(RealmId::ALL[1], 5));
    profile.record_realm_run(RealmId::Emberwood, 4, 100.0, false);
    assert!(!profile.owns_realm(RealmId::ALL[1], 5), "4 of 5");
    profile.record_realm_run(RealmId::Emberwood, 1, 100.0, false);
    assert!(profile.owns_realm(RealmId::ALL[1], 5));
    assert!(!profile.owns_realm(RealmId::ALL[2], 5), "only the realm before counts");
    assert!(profile.owns_realm(RealmId::ALL[2], 0), "nothing to do when none are asked");
    assert!(profile.has_realm(RealmId::Emberwood, 5));
    assert_eq!(profile.has_realm(RealmId::ALL[2], 5), TESTING_UNLOCK_ALL);
}

#[test]
fn objectives_add_up_per_realm_and_only_a_victory_sets_the_best_time() {
    let mut profile = Profile::default();
    profile.record_realm_run(RealmId::Emberwood, 2, 300.0, false);
    assert_eq!(
        profile.realm(RealmId::Emberwood),
        RealmProgress { objectives_done: 2, best_time: None, trials: 0 }
    );
    profile.record_realm_run(RealmId::Emberwood, 3, 900.0, true);
    profile.record_realm_run(RealmId::Emberwood, 1, 1_200.0, true);
    assert_eq!(
        profile.realm(RealmId::Emberwood),
        RealmProgress { objectives_done: 6, best_time: Some(900.0), trials: 0 },
        "a slower victory keeps the faster time"
    );
    profile.record_realm_run(RealmId::Emberwood, 0, 100.0, false);
    assert_eq!(profile.realm(RealmId::Emberwood).best_time, Some(900.0), "a defeat never sets it");
    profile.record_realm_run(RealmId::Emberwood, 0, 800.0, true);
    assert_eq!(profile.realm(RealmId::Emberwood).best_time, Some(800.0), "a faster victory does");

    profile.record_realm_run(RealmId::Frostfang, 1, 50.0, false);
    assert_eq!(
        profile.realm(RealmId::Frostfang),
        RealmProgress { objectives_done: 1, best_time: None, trials: 0 }
    );
    assert_eq!(profile.realm(RealmId::Sunscar), RealmProgress::default(), "realms are kept apart");

    profile.realm_progress.get_mut(&RealmId::Frostfang).unwrap().objectives_done = u32::MAX;
    profile.record_realm_run(RealmId::Frostfang, 5, 50.0, false);
    assert_eq!(profile.realm(RealmId::Frostfang).objectives_done, u32::MAX, "saturating");

    let read = Profile::from_text(&profile.to_text());
    assert_eq!(read.realm_progress, profile.realm_progress, "round-trips through the text form");
}

/// The Android app's test edition: nothing left to buy, earn or find, and
/// what the player chose is left alone.
#[test]
fn a_test_edition_owns_everything_and_keeps_the_players_choices() {
    let tables = crate::tuning::Tables::default();
    let mut profile = Profile { gold: TEST_GOLD + 7, ..Profile::default() };
    profile.settings.haptics = !profile.settings.haptics;
    let (settings, selected) = (profile.settings, profile.selected);
    profile.open_everything(&tables);

    assert_eq!((profile.gold, profile.scales), (TEST_GOLD + 7, TEST_SCALES), "a fuller wallet stays");
    assert_eq!((&profile.settings, profile.selected), (&settings, selected));
    assert!(HeroId::ALL.iter().all(|&hero| profile.owns_hero(hero)));
    assert!(WeaponId::ALL.iter().all(|&weapon| profile.owns_weapon(weapon)));
    assert!(DragonId::ALL.iter().all(|&dragon| profile.owns_dragon(dragon)));
    let needed = tables.realms.objectives_to_unlock;
    assert!(RealmId::ALL.iter().all(|&realm| profile.owns_realm(realm, needed)));
    assert!(GearId::ALL.iter().all(|&item| profile.owns_gear(item)));
    assert!(PotionId::ALL.iter().all(|&potion| profile.satchel.count(potion) == tables.potions.stack_cap));
    assert_eq!(tables.hub.shown(profile.stats.runs).count(), tables.hub.npcs.len());
    assert!(profile.tutorial_done);

    // At every start: the second changes nothing, and it all survives a save.
    let once = profile.clone();
    profile.open_everything(&tables);
    assert_eq!(profile, once);
    assert_eq!(Profile::from_text(&profile.to_text()), once);
}
