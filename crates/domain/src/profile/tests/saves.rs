//! Saving a profile and reading it back, old and new saves included.

use super::*;

#[test]
fn gear_is_saved_by_slug_and_read_back() {
    let profile = rich_profile();
    let text = profile.to_text();
    assert!(text.contains("gear=bone_charm:1,swift_boots:1,fury_bracers:1\n"), "{text}");
    assert!(text.contains("equipped.boots=swift_boots\n"), "{text}");
    assert!(text.contains("equipped.bracers=fury_bracers\n"), "{text}");
    assert!(!text.contains("equipped.ring"), "an empty slot isn't saved: {text}");
    let loaded = Profile::from_text(&text);
    assert_eq!(loaded.owned_gear, profile.owned_gear);
    assert_eq!(loaded.equipped, profile.equipped);
}

#[test]
fn unowned_or_misplaced_gear_is_not_worn_on_load() {
    let text = "gear=copper_ring,swift_boots\nequipped.ring=copper_ring\nequipped.amulet=bone_charm\n\
                equipped.bracers=swift_boots\nequipped.boots=swift_boots\n";
    let profile = Profile::from_text(text);
    assert_eq!(
        profile.owned_gear,
        crate::gear::Inventory::from([GearId::CopperRing, GearId::SwiftBoots]),
        "an old save's bare slugs are one copy each"
    );
    assert_eq!(profile.equipped, Equipped::of([GearId::CopperRing, GearId::SwiftBoots]));
    let saved = profile.to_text();
    assert!(!saved.contains("bone_charm") && !saved.contains("equipped.bracers"), "{saved}");
}

#[test]
fn a_damaged_gear_count_keeps_one_copy() {
    let profile = Profile::from_text("gear=copper_ring:abc,bone_charm:3\n");
    assert_eq!(profile.owned_gear.count(GearId::CopperRing), 1);
    assert_eq!(profile.owned_gear.count(GearId::BoneCharm), 3);
}

#[test]
fn the_gear_pity_is_saved_and_read_back() {
    let profile = Profile { gear_pity: 6, ..Profile::default() };
    let text = profile.to_text();
    assert!(text.contains("gear_pity=6\n"), "{text}");
    assert_eq!(Profile::from_text(&text).gear_pity, 6);
    assert!(!Profile::default().to_text().contains("gear_pity"), "nothing counted, nothing saved");
    assert_eq!(Profile::from_text("gear_pity=lots\n").gear_pity, 0, "garbage is skipped");
}

#[test]
fn an_old_save_loads_with_no_gear() {
    let old = "version=1\ngold=120\nheroes=warrior\nstats.runs=4\nselected.hero=warrior\n";
    let profile = Profile::from_text(old);
    assert_eq!(profile.gold, 120);
    assert!(profile.owned_gear.is_empty());
    assert!(profile.equipped.is_empty());
    assert_eq!(profile.gear_pity, 0);
    let saved = profile.to_text();
    assert!(!saved.contains("gear=") && !saved.contains("equipped."), "nothing to save yet: {saved}");
}

#[test]
fn a_newer_builds_gear_is_kept_until_replaced() {
    let text = "gear=copper_ring,mithril_ring\nequipped.ring=mithril_ring\nequipped.belt=rope\n";
    let mut profile = Profile::from_text(text);
    assert_eq!(profile.owned_gear, crate::gear::Inventory::from([GearId::CopperRing]));
    assert!(profile.equipped.is_empty());
    let saved = profile.to_text();
    assert!(saved.contains("gear=copper_ring:1,mithril_ring\n"), "{saved}");
    assert!(saved.contains("equipped.ring=mithril_ring\n") && saved.contains("equipped.belt=rope\n"));
    assert!(profile.equip(Slot::Ring, Some(GearId::CopperRing)));
    let saved = profile.to_text();
    assert!(saved.contains("equipped.ring=copper_ring\n") && !saved.contains("=mithril_ring\n"));
    assert!(saved.contains("equipped.belt=rope\n"), "another slot is kept");
}

#[test]
fn achievements_are_saved_by_slug_and_the_first_unlock_stays() {
    let mut profile = Profile::default();
    assert!(profile.unlock_achievement(AchievementId::MonsterBane, 3));
    assert!(!profile.unlock_achievement(AchievementId::MonsterBane, 9), "nothing unlocks twice");
    assert_eq!(profile.achievements[&AchievementId::MonsterBane], Unlocked { at_run: 3 });
    let text = profile.to_text();
    assert!(text.contains("achievement.monster_bane=3\n"), "{text}");
    assert_eq!(Profile::from_text(&text), profile);
}

#[test]
fn sharing_play_stats_is_off_until_turned_on_and_saved() {
    let fresh = Profile::default();
    assert!(!fresh.settings.analytics, "nobody shares stats without saying so");
    assert!(fresh.to_text().contains("settings.analytics=0\n"));
    // A save from before the setting shares nothing either.
    assert!(!Profile::from_text("version=1\ngold=5\n").settings.analytics);
    let sharing =
        Profile { settings: Settings { analytics: true, ..Settings::default() }, ..Profile::default() };
    assert!(sharing.to_text().contains("settings.analytics=1\n"));
    assert!(Profile::from_text(&sharing.to_text()).settings.analytics);
}

#[test]
fn the_tutorial_is_for_new_players_and_its_flag_is_saved() {
    let fresh = Profile::default();
    assert!(!fresh.tutorial_done, "a new player gets the tutorial");
    assert!(fresh.to_text().contains("tutorial_done=0\n"));
    assert!(!Profile::from_text(&fresh.to_text()).tutorial_done);

    let done = Profile { tutorial_done: true, ..Profile::default() };
    assert!(done.to_text().contains("tutorial_done=1\n"));
    assert_eq!(Profile::from_text(&done.to_text()), done);

    // Turned back on from Settings by a player with runs behind them.
    let again = Profile {
        tutorial_done: false,
        stats: LifetimeStats { runs: 9, ..LifetimeStats::default() },
        ..Profile::default()
    };
    assert!(!Profile::from_text(&again.to_text()).tutorial_done, "a saved flag wins over the runs");
}

#[test]
fn a_save_from_before_the_tutorial_skips_it_once_a_run_was_played() {
    let returning = Profile::from_text("version=1\ngold=120\nheroes=warrior\nstats.runs=4\n");
    assert!(returning.tutorial_done, "returning players go straight into the fight");
    let never_played = Profile::from_text("version=1\ngold=0\nheroes=warrior\nstats.runs=0\n");
    assert!(!never_played.tutorial_done);
    assert!(!Profile::from_text("tutorial_done=maybe\n").tutorial_done, "a damaged flag keeps the default");
    let old = BestRun { dragons_slain: 0, level: 4, kills: 30, elapsed: 90.0, chain: BestRun::USUAL_CHAIN };
    assert!(Profile::load(None, Some(&old.to_text())).tutorial_done, "the oldest builds kept only a record");
    assert!(!Profile::load(None, None).tutorial_done);
}

#[test]
fn the_text_size_survives_a_save_and_an_old_save_loads_as_normal() {
    for size in TextSize::ALL {
        let mut profile = Profile::default();
        profile.settings.text_size = size;
        assert_eq!(Profile::from_text(&profile.to_text()).settings.text_size, size);
    }
    for text in ["version=1\ngold=120\n", "settings.text_size=huge\n"] {
        assert_eq!(Profile::from_text(text).settings.text_size, TextSize::Normal, "{text}");
    }
}

#[test]
fn the_hud_size_survives_a_save_and_an_old_save_loads_as_medium() {
    for size in HudSize::ALL {
        let mut profile = Profile::default();
        profile.settings.hud_size = size;
        let text = profile.to_text();
        assert!(text.contains(&format!("settings.hud_size={}\n", size.slug())));
        assert_eq!(Profile::from_text(&text).settings.hud_size, size);
    }
    let old = Profile::from_text("version=1\ngold=120\nsettings.stick_size=l\n");
    assert_eq!(old.settings.hud_size, HudSize::Medium);
    let damaged = Profile::from_text("settings.hud_size=huge\n");
    assert_eq!(damaged.settings.hud_size, HudSize::Medium, "a damaged value keeps the default");
    let scales = HudSize::ALL.map(HudSize::scale);
    assert!(scales[0] < 1.0 && scales[1] == 1.0 && scales[2] > 1.0, "small, as designed, large");
}

#[test]
fn only_a_player_who_never_picked_a_language_follows_the_device() {
    // A new player: the device's language, English when the game lacks it.
    let mut fresh = Profile::load(None, None);
    fresh.settings.follow_device(Some(Lang::Tr));
    assert_eq!(fresh.settings.language, Lang::Tr);
    // Still following after a restart, on a device set to something else.
    let mut again = Profile::from_text(&fresh.to_text());
    assert_eq!(again, fresh);
    again.settings.follow_device(None);
    assert_eq!(again.settings.language, Lang::En);

    // Picked by hand, even the language it already had: kept for good.
    fresh.settings.choose_language(Lang::Tr);
    let mut picked = Profile::from_text(&fresh.to_text());
    picked.settings.follow_device(Some(Lang::En));
    assert_eq!(picked.settings.language, Lang::Tr);

    // Saves from before the game asked the device keep what they have.
    for (text, language) in [
        ("version=1\ngold=5\nsettings.language=en\n", Lang::En),
        ("version=1\ngold=5\nsettings.language=tr\n", Lang::Tr),
    ] {
        let mut old = Profile::from_text(text);
        old.settings.follow_device(Some(if language == Lang::En { Lang::Tr } else { Lang::En }));
        assert_eq!(old.settings.language, language, "{text}");
    }
}

#[test]
fn a_save_from_before_the_quality_setting_loads_as_high_and_unset() {
    let profile = Profile::from_text("version=1\ngold=120\nsettings.screen_shake=0\n");
    assert_eq!(profile.settings.graphics, GraphicsQuality::High);
    assert!(profile.settings.graphics_unset(), "the game may still pick Low once");
    let text = profile.to_text();
    assert!(text.contains("settings.graphics=high\n") && text.contains("settings.graphics_by=default\n"));
    let damaged = Profile::from_text("settings.graphics=ultra\nsettings.graphics_by=nobody\n");
    assert_eq!(damaged.settings, Settings::default(), "a damaged value keeps the default");
}

#[test]
fn an_old_save_loads_with_no_achievements() {
    let old = "version=1\ngold=120\nheroes=warrior\nstats.runs=4\n";
    let profile = Profile::from_text(old);
    assert_eq!(profile.gold, 120);
    assert!(profile.achievements.is_empty());
    assert!(!profile.to_text().contains("achievement."), "nothing to save yet");
}

#[test]
fn a_newer_builds_achievement_is_kept_and_a_damaged_one_skipped() {
    let text = "achievement.first_steps=2\nachievement.dragon_tamer=7\nachievement.cleaver=lots\n";
    let profile = Profile::from_text(text);
    assert_eq!(profile.achievements.len(), 1);
    assert_eq!(profile.achievements[&AchievementId::FirstSteps].at_run, 2);
    assert!(profile.to_text().contains("achievement.dragon_tamer=7"), "kept for the newer build");
    assert!(!profile.has_achievement(AchievementId::Cleaver));
}

#[test]
fn a_profile_survives_a_round_trip_through_text() {
    for profile in [Profile::default(), rich_profile()] {
        assert_eq!(Profile::from_text(&profile.to_text()), profile);
    }
}

#[test]
fn ids_keep_their_slugs() {
    for &id in HeroId::ALL {
        assert_eq!(HeroId::from_slug(id.slug()), Some(id));
    }
    for &id in DragonId::ALL {
        assert_eq!(DragonId::from_slug(id.slug()), Some(id));
    }
    for &id in RealmId::ALL {
        assert_eq!(RealmId::from_slug(id.slug()), Some(id));
    }
    // Saves depend on these exact strings.
    assert_eq!(
        (HeroId::Warrior.slug(), DragonId::Cinder.slug(), RealmId::Emberwood.slug()),
        ("warrior", "cinder", "emberwood")
    );
}

#[test]
fn the_old_best_run_is_migrated_into_a_new_profile() {
    let old = BestRun { dragons_slain: 1, level: 9, kills: 77, elapsed: 61.5, chain: BestRun::USUAL_CHAIN };
    let profile = Profile::load(None, Some(&old.to_text()));
    assert_eq!(profile.best_run, Some(old));
    assert!(profile.tutorial_done, "someone played before");
    assert!(profile.guide.story && profile.guide.knows_all());
    let guide = crate::guide::Guide::default();
    assert_eq!(Profile { best_run: None, tutorial_done: false, guide, ..profile }, Profile::default());
}

#[test]
fn a_saved_profile_wins_over_the_old_record() {
    let old = BestRun { dragons_slain: 1, level: 9, kills: 77, elapsed: 61.5, chain: BestRun::USUAL_CHAIN };
    let saved = rich_profile();
    assert_eq!(Profile::load(Some(&saved.to_text()), Some(&old.to_text())), saved);
}

#[test]
fn nothing_saved_is_a_fresh_profile() {
    assert_eq!(Profile::load(None, None), Profile::default());
    assert_eq!(Profile::load(None, Some("garbage")), Profile::default());
}

#[test]
fn corrupt_input_keeps_what_can_be_read() {
    let text = "version=1\ngold=lots\nnonsense\nheroes=ranger,wizard,,\nselected.hero=wizard\n\
                dragons=rime\nselected.dragon=rime\nselected.weapon=lightsaber\nweapons=spear,lightsaber\nsettings.screen_shake=maybe\nsettings.language=xx\n\
                settings.volume.master=11\nsettings.volume.sfx=x\nsettings.volume.drums=4\n\
                stats.runs=-4\nstats.kills=12\nstats.seconds_played=NaN\nrealm.atlantis.objectives=3\n\
                realm.emberwood.objectives=4\nrealm.emberwood.best_time=-1\nbest_run.level=3\n\u{0}=\u{0}";
    let profile = Profile::from_text(text);
    assert_eq!(profile.gold, 0);
    assert_eq!(profile.unlocked_heroes, BTreeSet::from([HeroId::Warrior, HeroId::Ranger]));
    assert_eq!(profile.unlocked_weapons, BTreeSet::from([WeaponId::Spear]));
    assert_eq!(profile.selected, Loadout { dragon: DragonId::Rime, ..Loadout::default() });
    assert_eq!(profile.settings, Settings::default());
    assert_eq!(profile.stats, LifetimeStats { kills: 12, ..LifetimeStats::default() });
    assert_eq!(
        profile.realm_progress,
        BTreeMap::from([(
            RealmId::Emberwood,
            RealmProgress { objectives_done: 4, best_time: None, trials: 0 }
        )])
    );
    assert_eq!(profile.best_run, None, "a partial best run is no best run");
}

#[test]
fn garbage_is_a_fresh_profile() {
    for garbage in ["", "garbage", "=\n==\n\n", "\u{feff}☃=☃"] {
        assert_eq!(Profile::from_text(garbage), Profile::default());
    }
}

#[test]
fn missions_pay_scales_and_a_look_survives_a_save() {
    use crate::missions::{Deed, Deeds, Mission, Subject};
    let mut profile = Profile::default();
    let mission = |deed, goal, pay| Mission { deed, about: Subject::Any, goal, done: 0, pay };
    profile.daily.post(9, vec![mission(Deed::Slay, 30, 3), mission(Deed::Vale, 5, 4)]);
    let run = Deeds { kills: 30, ..Deeds::default() };
    assert_eq!((profile.record_missions(&run).scales, profile.record_missions(&run).scales), (3, 0));
    profile.land(&crate::bond::BondRules::shipped(), DragonId::Cinder, 6, 1_000_000);
    assert_eq!(profile.scales, 7, "a flight counts too");
    assert_eq!(Profile::from_text(&profile.to_text()).daily, profile.daily);
    profile.scales = 50;
    let mut scales = profile.scales;
    profile.wardrobe.buy(crate::looks::Dye::Frost, &mut scales).unwrap();
    profile.scales = scales;
    profile.wardrobe.wear(HeroId::Ranger, Some(crate::looks::Dye::Frost)).unwrap();
    let read = Profile::from_text(&profile.to_text());
    assert_eq!(read.wardrobe, profile.wardrobe);
    assert_eq!(read.scales, 30);
}

#[test]
fn a_save_without_scales_writes_no_scales_line() {
    assert!(!Profile::default().to_text().contains("scales"));
}

#[test]
fn slain_counts_are_read_and_a_newer_builds_foe_is_kept() {
    let profile = Profile::from_text("slain.bat=7\nslain.moss_wyrm=x\nslain.sky_whale=3\n");
    assert_eq!(profile.slain.iter().collect::<Vec<_>>(), [(Foe::Monster(MonsterKind::Bat), 7)]);
    assert!(profile.to_text().contains("slain.sky_whale=3"), "kept for the newer build");
}

#[test]
fn a_newer_format_still_loads() {
    let text =
        format!("version=99\nwallet.shards=5\n{}", rich_profile().to_text().replace("version=1\n", ""));
    let profile = Profile::from_text(&text);
    assert_eq!(profile.version, 99);
    let kept = Unknown { lines: vec![("wallet.shards".into(), "5".into())], ..Unknown::default() };
    assert_eq!(
        Profile { version: Profile::VERSION, unknown: Unknown::default(), ..profile.clone() },
        rich_profile()
    );
    assert_eq!(profile.unknown, kept);
    let saved = profile.to_text();
    assert!(saved.starts_with("version=99\n"), "a newer build's number is kept: {saved}");
    assert!(saved.contains("\nwallet.shards=5\n"));
    assert_eq!(Profile::from_text(&saved), profile);
}

#[test]
fn an_older_build_keeps_what_a_newer_one_saved() {
    let text = "version=1\nheroes=warrior,someone_new\nweapons=spear,ember_whip\ndragons=cinder,gale\n\
                gear.ring=ember_band\nrealm.atlantis.objectives=3\nrealm.emberwood.stars=2\n\
                settings.volume.voice=7\nachievements=first_blood,no_hit\ngear.ring=ash_band\n";
    let profile = Profile::from_text(text);
    assert_eq!(profile.unlocked_heroes, BTreeSet::from([HeroId::Warrior]));
    assert_eq!(
        profile.unknown,
        Unknown {
            lines: vec![
                ("gear.ring".into(), "ash_band".into()),
                ("realm.atlantis.objectives".into(), "3".into()),
                ("realm.emberwood.stars".into(), "2".into()),
                ("settings.volume.voice".into(), "7".into()),
                ("achievements".into(), "first_blood,no_hit".into()),
            ],
            heroes: vec!["someone_new".into()],
            weapons: vec!["ember_whip".into()],
            dragons: vec!["gale".into()],
            gear: vec![],
        }
    );
    let saved = profile.to_text();
    for line in [
        "heroes=warrior,someone_new",
        "weapons=spear,ember_whip",
        "dragons=cinder,gale",
        "gear.ring=ash_band",
        "realm.atlantis.objectives=3",
        "achievements=first_blood,no_hit",
    ] {
        assert!(saved.lines().any(|saved| saved == line), "{line} is written back:\n{saved}");
    }
    assert_eq!(Profile::from_text(&saved), profile, "and survives another round");
}

#[test]
fn a_newer_builds_detail_on_the_best_run_stays_with_it() {
    let best = BestRun { dragons_slain: 1, level: 9, kills: 77, elapsed: 61.5, chain: BestRun::USUAL_CHAIN };
    let text =
        format!("best_run.hero=ranger\n{}", Profile { best_run: Some(best), ..Profile::default() }.to_text());
    let mut profile = Profile::from_text(&text);
    assert_eq!(profile.best_run, Some(best), "an unknown field doesn't cost the record");
    assert!(profile.to_text().lines().any(|line| line == "best_run.hero=ranger"));
    assert!(!profile.record_run(BestRun { kills: 1, ..best }), "not a new best");
    assert!(profile.to_text().contains("best_run.hero=ranger"));
    assert!(profile.record_run(BestRun { dragons_slain: 2, ..best }));
    assert!(!profile.to_text().contains("best_run.hero"), "a new record drops the old one's detail");

    let broken = Profile::from_text("best_run.level=x\nbest_run.hero=ranger\n");
    assert_eq!(broken, Profile::default(), "no record, so nothing to keep with it");
}

#[test]
fn damage_is_not_kept_as_unknown_data() {
    let profile =
        Profile::from_text("nonsense\n=5\n\u{0}=\u{0}\n☃=☃\nheroes=wiz ard,,\u{7}\nnew.key=a\u{1b}b\n");
    assert_eq!(profile, Profile::default());
}

#[test]
fn the_grudge_is_saved_and_an_old_save_holds_none() {
    use crate::bestiary::MonsterKind;
    use crate::grudge::{Grudge, GrudgeName};

    let grudge = Grudge { kind: MonsterKind::SnowWolf, name: GrudgeName::Yaralp };
    let mut profile = Profile { grudge: Some(grudge), ..Profile::default() };
    let saved = profile.to_text();
    assert!(saved.contains("grudge=snow_wolf:yaralp\n"));
    assert_eq!(Profile::from_text(&saved), profile);
    profile.grudge = None;
    assert!(!profile.to_text().contains("grudge"));
    assert_eq!(Profile::from_text("version=1\ngold=5\n").grudge, None);
    // A newer build's foe is kept for it, until this one holds a grudge.
    let mut newer = Profile::from_text("grudge=sky_whale:kindar\n");
    assert_eq!(newer.grudge, None);
    assert!(newer.to_text().contains("grudge=sky_whale:kindar\n"));
    newer.grudge = Some(grudge);
    assert_eq!(Profile::from_text(&newer.to_text()).grudge, Some(grudge));
}

#[test]
fn the_shade_is_saved_and_an_old_save_holds_none() {
    use crate::boons::Boon;
    use crate::roster::WeaponId;
    use crate::shade::Shade;
    let shade = Shade { weapon: WeaponId::Katana, boon: Boon::KeenEye };
    let profile = Profile { shade: Some(shade), ..Profile::default() };
    let saved = profile.to_text();
    assert!(saved.contains("shade=katana:keen_eye\n"));
    assert_eq!(Profile::from_text(&saved), profile);
    assert_eq!(Profile::from_text("version=1\ngold=5\n").shade, None);
    let newer = Profile::from_text("shade=lightsaber:keen_eye\n");
    assert_eq!(newer.shade, None);
    assert!(newer.to_text().contains("shade=lightsaber:keen_eye\n"));
}

#[test]
fn only_a_fresh_profile_is_a_newcomers() {
    assert!(Profile::default().is_newcomer());
    assert!(Profile::from_text(&Profile::default().to_text()).is_newcomer(), "closed before the first run");
    assert!(!Profile { tutorial_done: true, ..Profile::default() }.is_newcomer(), "left the first run");
    assert!(!Profile::from_text("stats.runs=1\n").is_newcomer());
}

#[test]
fn sharing_play_stats_is_asked_once_after_a_run_and_stays_off_until_then() {
    let mut profile = Profile::default();
    assert!(!profile.asks_to_share(), "not before the first run");
    profile.stats.runs = 1;
    assert!(profile.asks_to_share() && !profile.settings.analytics);
    profile.settings.choose_analytics(false);
    let read = Profile::from_text(&profile.to_text());
    assert!(!read.asks_to_share() && !read.settings.analytics, "no is an answer");
    profile.settings = Settings { analytics: true, ..Settings::default() };
    let sharing = Profile::from_text(&profile.to_text());
    assert!(!sharing.asks_to_share() && sharing.settings.analytics, "they turned it on themselves");
}

#[test]
fn a_yes_to_an_older_notice_is_asked_for_again_and_a_no_is_not() {
    let mut profile = Profile::default();
    profile.stats.runs = 1;
    profile.settings.choose_analytics(true);
    profile.ranking.join();
    let text = profile.to_text();
    assert!(Profile::from_text(&text).sends_data());
    let line = format!("consent.notice={}\n", Profile::NOTICE);
    assert!(text.contains(&line));
    for older in ["", "consent.notice=0\n", "consent.notice=what\n"] {
        let read = Profile::from_text(&text.replace(&line, older));
        assert!(!read.sends_data() && read.asks_to_share(), "{older}");
    }
    profile.settings.choose_analytics(false);
    let read = Profile::from_text(&profile.to_text().replace(&line, ""));
    assert!(!read.settings.analytics && !read.asks_to_share());
}

#[test]
fn who_takes_their_data_back_shares_nothing_more_and_keeps_their_progress() {
    use crate::ranking::{RankName, key_of};

    let mut profile = Profile { gold: 70, ..Profile::default() };
    profile.settings.choose_analytics(true);
    assert!(!profile.data_to_delete());
    profile.shared_stats.begin(3, key_of(1, 1));
    profile.ranking.join();
    profile.ranking.name = Some(RankName::from_roll(5));
    (profile.ranking.day, profile.ranking.key) = (Some(3), Some(key_of(2, 2)));
    // Starting over forgets no key: the stats can still be deleted.
    let fresh = Profile::from_text(&profile.erased().to_text());
    assert_eq!((fresh.gold, fresh.shared_stats.key()), (0, Some(key_of(1, 1).as_str())));

    profile.take_back_data();
    let read = Profile::from_text(&profile.to_text());
    assert_eq!((read.gold, read.settings.analytics, read.ranking.joined), (70, false, false));
    assert!(read.ranking.name.is_none() && !read.asks_to_share());
    assert!(read.data_to_delete() && !read.sends_data(), "kept until the server has heard");
    assert_eq!(read.shared_stats.to_erase(3).unwrap(), [key_of(1, 1)]);
    assert_eq!(read.ranking.leaving, [(3, key_of(2, 2))]);
}

#[test]
fn the_guide_remembers_who_was_met_and_spares_returning_players() {
    use crate::hub::NpcId;

    let mut fresh = Profile::default();
    assert!(!Profile::from_text(&fresh.to_text()).guide.story, "a new player hears the story");
    fresh.guide.story = true;
    fresh.guide.meet(NpcId::RealmGate);
    fresh.guide.meet(NpcId::Smith);
    fresh.stats.runs = 3;
    let read = Profile::from_text(&fresh.to_text());
    assert_eq!(read.guide, fresh.guide);
    assert_eq!(read.camp_runs(), 3, "the others are still to come");

    let old = Profile::from_text("stats.runs=1\n");
    assert_eq!(old.stats.runs, 1);
    assert!(old.guide.story && old.guide.knows_all(), "played before there was a guide");
    let hub = crate::hub::HubTable::shipped();
    assert_eq!(hub.shown(old.camp_runs()).count(), hub.npcs.len(), "nobody they knew is gone");
}

#[test]
fn a_linked_game_account_is_kept_and_nobody_starts_with_one() {
    let fresh = Profile::default();
    assert!(!fresh.settings.game_account);
    assert!(!fresh.to_text().contains("game_account"));
    let linked =
        Profile { settings: Settings { game_account: true, ..Settings::default() }, ..Profile::default() };
    assert!(Profile::from_text(&linked.to_text()).settings.game_account);
}
