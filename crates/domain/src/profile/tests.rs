use super::*;
use crate::bestiary::{BossKind, Foe, MonsterKind};
use crate::forge::ForgeNode;

mod progress;
mod saves;

fn rich_profile() -> Profile {
    let mut profile = Profile {
        gold: 12_345,
        scales: 40,
        selected: Loadout {
            hero: HeroId::Ranger,
            weapon: WeaponId::Crossbow,
            dragon: DragonId::Rime,
            realm: RealmId::Frostfang,
        },
        settings: Settings {
            language: Lang::Tr,
            language_picked: true,
            screen_shake: false,
            haptics: false,
            stick_size: StickSize::Large,
            left_handed: true,
            show_fps: true,
            simple_menu: true,
            analytics: true,
            analytics_asked: true,
            game_account: true,
            volumes: Volumes { master: 10, music: 0, effects: 3, interface: 9, muted: true },
            graphics: GraphicsQuality::Low,
            graphics_set_by: QualitySetBy::Player,
            hud_size: HudSize::Large,
            text_size: TextSize::Large,
        },
        stats: LifetimeStats {
            runs: 42,
            victories: 3,
            kills: 9_001,
            dragons_slain: 17,
            gold_earned: 50_000,
            seconds_played: 12_345.5,
        },
        best_run: Some(BestRun {
            dragons_slain: 3,
            level: 17,
            kills: 1234,
            elapsed: 905.25,
            chain: BestRun::USUAL_CHAIN,
        }),
        ..Profile::default()
    };
    profile.unlocked_heroes.extend([HeroId::Ranger, HeroId::Bastion]);
    profile.unlocked_weapons.extend([WeaponId::Crossbow, WeaponId::Spear]);
    profile.unlocked_dragons.insert(DragonId::Rime);
    profile.forge.builds[1] = crate::forge::ForgeBuild::of([ForgeNode::BladeEdge, ForgeNode::BladeHaste]);
    profile.forge.points = 3;
    profile.forge.select(1);
    profile
        .realm_progress
        .insert(RealmId::Emberwood, RealmProgress { objectives_done: 5, best_time: Some(640.5), trials: 0 });
    profile
        .realm_progress
        .insert(RealmId::Frostfang, RealmProgress { objectives_done: 2, best_time: None, trials: 0 });
    profile.slain.add(Foe::Monster(MonsterKind::Bat), 900);
    profile.slain.add(Foe::Boss(BossKind::MossWyrm), 4);
    profile.scrolls.find(RealmId::Marsh);
    profile.scrolls.find(RealmId::Marsh);
    profile.unlock_achievement(AchievementId::FirstSteps, 1);
    profile.unlock_achievement(AchievementId::Untouchable, 40);
    profile.owned_gear.extend([GearId::BoneCharm, GearId::SwiftBoots, GearId::FuryBracers]);
    assert!(profile.equip(Slot::Boots, Some(GearId::SwiftBoots)));
    assert!(profile.equip(Slot::Bracers, Some(GearId::FuryBracers)));
    profile
}
