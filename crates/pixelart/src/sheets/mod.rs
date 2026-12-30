//! Sprite definitions, grouped by what they depict.

mod brutes;
mod camp;
mod companion;
pub mod deeds;
mod dragons;
mod effects;
mod evrenya;
mod foes;
mod folk;
mod forge_tree;
mod gear;
mod glyphs;
mod hero;
mod kulzar_bosses;
mod kumsar_bosses;
mod map_icons;
mod merchant;
mod monsters;
mod odhan;
mod pad;
mod portrait;
mod projectiles;
mod props;
mod sentinels;
mod serpents;
pub(crate) mod skin_dyes;
mod storm;
mod summoners;
mod talk;
mod tamrin;
mod taskurt;
pub(crate) mod thanks;
mod tiles;
mod tozgun;
mod ui_icons;
mod waymarks;
mod yildra;

use crate::canvas::{Canvas, Rgba, rgb};
use crate::{Outfit, SpriteId, SpriteSheet, palette};

pub use hero::cloth;
use hero::cloth_parts;

/// The people of the Hearth camp, at work and talking.
const FOLK: &[SpriteId] = &[
    SpriteId::SmithIdle,
    SpriteId::SmithTalk,
    SpriteId::QuartermasterIdle,
    SpriteId::QuartermasterTalk,
    SpriteId::AlchemistIdle,
    SpriteId::AlchemistTalk,
    SpriteId::TailorIdle,
    SpriteId::TailorTalk,
    SpriteId::ChroniclerIdle,
    SpriteId::ChroniclerTalk,
    SpriteId::StorytellerIdle,
    SpriteId::StorytellerTalk,
    SpriteId::KeeperIdle,
    SpriteId::KeeperTalk,
];

/// Whether `id` is one of the camp's people.
pub fn is_folk(id: SpriteId) -> bool {
    FOLK.contains(&id)
}

/// The sprites drawn from every side of the isometric view, in
/// [`crate::FACINGS`] facings.
const TURNING: &[SpriteId] = &[
    SpriteId::HeroIdle,
    SpriteId::HeroWalk,
    SpriteId::HeroStrike,
    SpriteId::HeroIdleGreatsword,
    SpriteId::HeroWalkGreatsword,
    SpriteId::HeroIdleWyrmcaller,
    SpriteId::HeroWalkWyrmcaller,
    SpriteId::HeroStrikeWyrmcaller,
    SpriteId::HeroIdleWyrmcallerWhistle,
    SpriteId::HeroWalkWyrmcallerWhistle,
    SpriteId::HeroStrikeWyrmcallerWhistle,
    SpriteId::HeroIdleWyrmcallerFlail,
    SpriteId::HeroWalkWyrmcallerFlail,
    SpriteId::HeroStrikeWyrmcallerFlail,
    SpriteId::HeroStrikeGreatsword,
    SpriteId::HeroIdleSpear,
    SpriteId::HeroIdleBastion,
    SpriteId::HeroWalkBastion,
    SpriteId::HeroStrikeBastion,
    SpriteId::HeroIdleBastionHammer,
    SpriteId::HeroWalkBastionHammer,
    SpriteId::HeroStrikeBastionHammer,
    SpriteId::HeroIdleBastionHalberd,
    SpriteId::HeroWalkBastionHalberd,
    SpriteId::HeroStrikeBastionHalberd,
    SpriteId::HeroWalkSpear,
    SpriteId::HeroIdleEmberseer,
    SpriteId::HeroIdleDuelist,
    SpriteId::HeroWalkDuelist,
    SpriteId::HeroStrikeDuelist,
    SpriteId::HeroIdleDuelistKatana,
    SpriteId::HeroWalkDuelistKatana,
    SpriteId::HeroStrikeDuelistKatana,
    SpriteId::HeroIdleDuelistKnives,
    SpriteId::HeroWalkDuelistKnives,
    SpriteId::HeroStrikeDuelistKnives,
    SpriteId::HeroWalkEmberseer,
    SpriteId::HeroStrikeEmberseer,
    SpriteId::HeroIdleEmberseerTome,
    SpriteId::HeroWalkEmberseerTome,
    SpriteId::HeroStrikeEmberseerTome,
    SpriteId::HeroIdleEmberseerRod,
    SpriteId::HeroWalkEmberseerRod,
    SpriteId::HeroStrikeEmberseerRod,
    SpriteId::HeroStrikeSpear,
    SpriteId::HeroIdleRanger,
    SpriteId::HeroWalkRanger,
    SpriteId::HeroStrikeRanger,
    SpriteId::HeroIdleRangerCrossbow,
    SpriteId::HeroWalkRangerCrossbow,
    SpriteId::HeroStrikeRangerCrossbow,
    SpriteId::HeroIdleRangerGlaive,
    SpriteId::HeroWalkRangerGlaive,
    SpriteId::HeroStrikeRangerGlaive,
    SpriteId::HeroDeed,
    SpriteId::HeroDeedGreatsword,
    SpriteId::HeroDeedSpear,
    SpriteId::HeroDeedRanger,
    SpriteId::HeroDeedRangerCrossbow,
    SpriteId::HeroDeedRangerGlaive,
    SpriteId::HeroDeedEmberseer,
    SpriteId::HeroDeedEmberseerTome,
    SpriteId::HeroDeedEmberseerRod,
    SpriteId::HeroDeedDuelist,
    SpriteId::HeroDeedDuelistKatana,
    SpriteId::HeroDeedDuelistKnives,
    SpriteId::HeroDeedBastion,
    SpriteId::HeroDeedBastionHammer,
    SpriteId::HeroDeedBastionHalberd,
    SpriteId::HeroDeedWyrmcaller,
    SpriteId::HeroDeedWyrmcallerWhistle,
    SpriteId::HeroDeedWyrmcallerFlail,
];

/// Whether `id` holds a hero's deeds ([`deeds`]).
pub fn is_deed(id: SpriteId) -> bool {
    format!("{id:?}").starts_with("HeroDeed")
}

/// How many facings `id` is drawn in (see [`crate::facings`]).
pub fn facings(id: SpriteId) -> usize {
    if TURNING.contains(&id) || is_folk(id) || is_friend(id) || turns_as_boss(id) {
        crate::FACINGS
    } else {
        1
    }
}

/// The bosses drawn from every side.
pub fn turns_as_boss(id: SpriteId) -> bool {
    use SpriteId::*;
    matches!(
        id,
        DragonMoss
            | DragonFrost
            | DragonAshen
            | DragonFrostTrue
            | DragonAshenTrue
            | YetiChieftain
            | DrownedCaptain
            | ScorpionQueen
            | ObsidianColossus
            | DuneBreaker
            | FrostShaman
            | BogWitch
            | LeechMother
            | ImpLord
            | GoblinKing
            | CinderCaller
            | TombGuardian
            | WraithQueen
            | IceSentinel
            | ReedWatcher
            | Hydra
            | HydraHead
            | SandSerpent
    )
}

/// The dragon friends, at every age.
pub fn is_friend(id: SpriteId) -> bool {
    use SpriteId::*;
    matches!(
        id,
        CompanionHatchling
            | CompanionFledgling
            | CompanionDrake
            | RimeHatchling
            | RimeFledgling
            | RimeDrake
            | VoltaHatchling
            | VoltaFledgling
            | VoltaDrake
            | MossbackHatchling
            | MossbackFledgling
            | MossbackDrake
            | UmbraHatchling
            | UmbraFledgling
            | UmbraDrake
            | AurelionHatchling
            | AurelionFledgling
            | AurelionDrake
    )
}

/// See [`crate::margin`].
pub fn margin(id: SpriteId) -> u32 {
    use SpriteId::*;
    match id {
        CompanionHatchling | RimeHatchling | VoltaHatchling | MossbackHatchling | UmbraHatchling
        | AurelionHatchling => 3,
        CompanionDrake | RimeDrake | VoltaDrake | MossbackDrake | UmbraDrake | AurelionDrake => 4,
        _ if is_friend(id) => 5,
        _ if is_deed(id) => deeds::ROOM as u32,
        _ => 0,
    }
}

/// The frames of a facing that go round, for a sheet that holds more
/// (see [`crate::cycle`]).
pub fn cycle(id: SpriteId) -> Option<usize> {
    (is_friend(id) || turns_as_boss(id)).then_some(companion::FLIGHT)
}

pub fn sheet(id: SpriteId) -> SpriteSheet {
    dyed(id, None)
}

/// The sheet of `id`, with a hero's cloth in `dye` (light, deep) instead
/// of their own colours. Sprites that aren't heroes ignore the dye.
pub fn dyed(id: SpriteId, dye: Option<[Rgba; 2]>) -> SpriteSheet {
    let frames = match id {
        SpriteId::HeroIdle => hero::idle(),
        SpriteId::HeroWalk => hero::walk(),
        SpriteId::HeroIdleGreatsword => hero::idle_greatsword(),
        SpriteId::HeroWalkGreatsword => hero::walk_greatsword(),
        SpriteId::HeroIdleSpear => hero::idle_spear(),
        SpriteId::HeroWalkSpear => hero::walk_spear(),
        SpriteId::HeroIdleRanger => hero::idle_ranger(),
        SpriteId::HeroWalkRanger => hero::walk_ranger(),
        SpriteId::HeroIdleRangerCrossbow => hero::idle_ranger_crossbow(),
        SpriteId::HeroWalkRangerCrossbow => hero::walk_ranger_crossbow(),
        SpriteId::HeroIdleRangerGlaive => hero::idle_ranger_glaive(),
        SpriteId::HeroWalkRangerGlaive => hero::walk_ranger_glaive(),
        SpriteId::HeroIdleEmberseer => hero::idle_emberseer(),
        SpriteId::HeroWalkEmberseer => hero::walk_emberseer(),
        SpriteId::HeroIdleEmberseerTome => hero::idle_emberseer_tome(),
        SpriteId::HeroWalkEmberseerTome => hero::walk_emberseer_tome(),
        SpriteId::HeroIdleEmberseerRod => hero::idle_emberseer_rod(),
        SpriteId::HeroWalkEmberseerRod => hero::walk_emberseer_rod(),
        SpriteId::HeroIdleDuelist => hero::idle_duelist(),
        SpriteId::HeroWalkDuelist => hero::walk_duelist(),
        SpriteId::HeroIdleDuelistKatana => hero::idle_duelist_katana(),
        SpriteId::HeroWalkDuelistKatana => hero::walk_duelist_katana(),
        SpriteId::HeroIdleDuelistKnives => hero::idle_duelist_knives(),
        SpriteId::HeroWalkDuelistKnives => hero::walk_duelist_knives(),
        SpriteId::HeroIdleBastion => hero::idle_bastion(),
        SpriteId::HeroWalkBastion => hero::walk_bastion(),
        SpriteId::HeroIdleBastionHammer => hero::idle_bastion_hammer(),
        SpriteId::HeroWalkBastionHammer => hero::walk_bastion_hammer(),
        SpriteId::HeroIdleBastionHalberd => hero::idle_bastion_halberd(),
        SpriteId::HeroWalkBastionHalberd => hero::walk_bastion_halberd(),
        SpriteId::HeroIdleWyrmcaller => hero::idle_wyrmcaller(),
        SpriteId::HeroWalkWyrmcaller => hero::walk_wyrmcaller(),
        SpriteId::HeroIdleWyrmcallerWhistle => hero::idle_wyrmcaller_whistle(),
        SpriteId::HeroWalkWyrmcallerWhistle => hero::walk_wyrmcaller_whistle(),
        SpriteId::HeroIdleWyrmcallerFlail => hero::idle_wyrmcaller_flail(),
        SpriteId::HeroWalkWyrmcallerFlail => hero::walk_wyrmcaller_flail(),
        SpriteId::HeroStrike => hero::strike(),
        SpriteId::HeroStrikeGreatsword => hero::strike_greatsword(),
        SpriteId::HeroStrikeSpear => hero::strike_spear(),
        SpriteId::HeroStrikeRanger => hero::strike_ranger(),
        SpriteId::HeroStrikeRangerCrossbow => hero::strike_ranger_crossbow(),
        SpriteId::HeroStrikeRangerGlaive => hero::strike_ranger_glaive(),
        SpriteId::HeroStrikeEmberseer => hero::strike_emberseer(),
        SpriteId::HeroStrikeEmberseerTome => hero::strike_emberseer_tome(),
        SpriteId::HeroStrikeEmberseerRod => hero::strike_emberseer_rod(),
        SpriteId::HeroStrikeDuelist => hero::strike_duelist(),
        SpriteId::HeroStrikeDuelistKatana => hero::strike_duelist_katana(),
        SpriteId::HeroStrikeDuelistKnives => hero::strike_duelist_knives(),
        SpriteId::HeroStrikeBastion => hero::strike_bastion(),
        SpriteId::HeroStrikeBastionHammer => hero::strike_bastion_hammer(),
        SpriteId::HeroStrikeBastionHalberd => hero::strike_bastion_halberd(),
        SpriteId::HeroStrikeWyrmcaller => hero::strike_wyrmcaller(),
        SpriteId::HeroStrikeWyrmcallerWhistle => hero::strike_wyrmcaller_whistle(),
        SpriteId::HeroStrikeWyrmcallerFlail => hero::strike_wyrmcaller_flail(),
        SpriteId::HeroDeed
        | SpriteId::HeroDeedGreatsword
        | SpriteId::HeroDeedSpear
        | SpriteId::HeroDeedRanger
        | SpriteId::HeroDeedRangerCrossbow
        | SpriteId::HeroDeedRangerGlaive
        | SpriteId::HeroDeedEmberseer
        | SpriteId::HeroDeedEmberseerTome
        | SpriteId::HeroDeedEmberseerRod
        | SpriteId::HeroDeedDuelist
        | SpriteId::HeroDeedDuelistKatana
        | SpriteId::HeroDeedDuelistKnives
        | SpriteId::HeroDeedBastion
        | SpriteId::HeroDeedBastionHammer
        | SpriteId::HeroDeedBastionHalberd
        | SpriteId::HeroDeedWyrmcaller
        | SpriteId::HeroDeedWyrmcallerWhistle
        | SpriteId::HeroDeedWyrmcallerFlail => drawn_by(id).map(|(draw, _)| draw(None)).unwrap_or_default(),
        SpriteId::HeroTumbleRanger => hero::tumble_ranger(),
        SpriteId::HeroTumbleRangerCrossbow => hero::tumble_ranger_crossbow(),
        SpriteId::HeroTumbleRangerGlaive => hero::tumble_ranger_glaive(),
        SpriteId::SlashArc => effects::slash_arc(),
        SpriteId::ThrustStreak => effects::thrust_streak(),
        SpriteId::GroundSlam => effects::ground_slam(),
        SpriteId::FlameNova => effects::flame_nova(),
        SpriteId::FlameCone => effects::flame_cone(),
        SpriteId::ShieldBash => effects::shield_bash(),
        SpriteId::BulwarkWard => effects::bulwark_ward(),
        SpriteId::HammerQuake => effects::hammer_quake(),
        SpriteId::HalberdSpin => effects::halberd_spin(),
        SpriteId::MeteorMark => effects::meteor_mark(),
        SpriteId::OwnMark => effects::own_mark(),
        SpriteId::ChargeLane => effects::charge_lane(),
        SpriteId::IcePillar => effects::ice_pillar(),
        SpriteId::CompanionHatchling => companion::hatchling(),
        SpriteId::CompanionFledgling => companion::fledgling(),
        SpriteId::CompanionDrake => companion::drake(),
        SpriteId::RimeHatchling => companion::rime_hatchling(),
        SpriteId::RimeFledgling => companion::rime_fledgling(),
        SpriteId::RimeDrake => companion::rime_drake(),
        SpriteId::VoltaHatchling => companion::volta_hatchling(),
        SpriteId::VoltaFledgling => companion::volta_fledgling(),
        SpriteId::VoltaDrake => companion::volta_drake(),
        SpriteId::MossbackHatchling => companion::mossback_hatchling(),
        SpriteId::MossbackFledgling => companion::mossback_fledgling(),
        SpriteId::MossbackDrake => companion::mossback_drake(),
        SpriteId::UmbraHatchling => companion::umbra_hatchling(),
        SpriteId::UmbraFledgling => companion::umbra_fledgling(),
        SpriteId::UmbraDrake => companion::umbra_drake(),
        SpriteId::AurelionHatchling => companion::aurelion_hatchling(),
        SpriteId::AurelionFledgling => companion::aurelion_fledgling(),
        SpriteId::AurelionDrake => companion::aurelion_drake(),
        SpriteId::Slime => monsters::slime(),
        SpriteId::Bat => monsters::bat(),
        SpriteId::Goblin => monsters::goblin(),
        SpriteId::Wyrmling => monsters::wyrmling(),
        SpriteId::FrostSlime => monsters::frost_slime(),
        SpriteId::IceBat => monsters::ice_bat(),
        SpriteId::Yeti => monsters::yeti(),
        SpriteId::SnowWolf => monsters::snow_wolf(),
        SpriteId::Scarab => monsters::scarab(),
        SpriteId::MummyArcher => monsters::mummy_archer(),
        SpriteId::DuneScorpion => monsters::dune_scorpion(),
        SpriteId::SandWurm => monsters::sand_wurm(),
        SpriteId::SandMound => monsters::sand_mound(),
        SpriteId::BogToad => monsters::bog_toad(),
        SpriteId::Leech => monsters::leech(),
        SpriteId::DrownedKnight => monsters::drowned_knight(),
        SpriteId::Wisp => monsters::wisp(),
        SpriteId::WispFaded => monsters::wisp_faded(),
        SpriteId::MagmaSlime => monsters::magma_slime(),
        SpriteId::Imp => monsters::imp(),
        SpriteId::ImpFaded => monsters::imp_faded(),
        SpriteId::ObsidianGolem => monsters::obsidian_golem(),
        SpriteId::AshWraith => monsters::ash_wraith(),
        SpriteId::Boar => foes::boar(),
        SpriteId::Drummer => foes::drummer(),
        SpriteId::IceThrower => foes::ice_thrower(),
        SpriteId::FrostSprite => foes::frost_sprite(),
        SpriteId::Vulture => foes::vulture(),
        SpriteId::BurstBeetle => foes::burst_beetle(),
        SpriteId::Mosquito => foes::mosquito(),
        SpriteId::Crocodile => foes::crocodile(),
        SpriteId::EmberHound => foes::ember_hound(),
        SpriteId::CinderBomb => foes::cinder_bomb(),
        SpriteId::DragonMoss => dragons::moss(),
        SpriteId::DragonFrost => dragons::frost(),
        SpriteId::DragonAshen => dragons::ashen(),
        SpriteId::DragonFrostTrue => dragons::frost_true(),
        SpriteId::YetiChieftain => brutes::yeti_chieftain(),
        SpriteId::FrostShaman => summoners::frost_shaman(),
        SpriteId::DrownedCaptain => brutes::drowned_captain(),
        SpriteId::BogWitch => summoners::bog_witch(),
        SpriteId::LeechMother => summoners::leech_mother(),
        SpriteId::TileGrass => tiles::grass(),
        SpriteId::TileTallGrass => tiles::tall_grass(),
        SpriteId::TileFlowers => tiles::flowers(),
        SpriteId::TileDirt => tiles::dirt(),
        SpriteId::TileSand => tiles::sand(),
        SpriteId::TileWater => tiles::water(),
        SpriteId::Tree => props::tree(),
        SpriteId::Rock => props::rock(),
        SpriteId::Ruin => props::ruin(),
        SpriteId::TileSnow => tiles::snow(),
        SpriteId::TileSnowReeds => tiles::snow_reeds(),
        SpriteId::TileSnowBlooms => tiles::snow_blooms(),
        SpriteId::TileFrozenEarth => tiles::frozen_earth(),
        SpriteId::TileSnowShore => tiles::snow_shore(),
        SpriteId::TileIce => tiles::ice(),
        SpriteId::SnowPine => props::snow_pine(),
        SpriteId::SnowRock => props::snow_rock(),
        SpriteId::SnowRuin => props::snow_ruin(),
        SpriteId::TileDune => tiles::dune(),
        SpriteId::TileDuneScrub => tiles::dune_scrub(),
        SpriteId::TileDuneBlooms => tiles::dune_blooms(),
        SpriteId::TileHardpan => tiles::hardpan(),
        SpriteId::TileOasisShore => tiles::oasis_shore(),
        SpriteId::TileOasis => tiles::oasis(),
        SpriteId::Cactus => props::cactus_sheet(),
        SpriteId::SandRock => props::sand_rock(),
        SpriteId::BleachedBones => props::bleached_bones(),
        SpriteId::TileBog => tiles::bog(),
        SpriteId::TileMarshReeds => tiles::marsh_reeds(),
        SpriteId::TileMarshMist => tiles::marsh_mist(),
        SpriteId::TileMud => tiles::mud(),
        SpriteId::TileMarshShore => tiles::marsh_shore(),
        SpriteId::TileDarkWater => tiles::dark_water(),
        SpriteId::DrownedTree => props::drowned_tree_sheet(),
        SpriteId::MarshRock => props::marsh_rock(),
        SpriteId::SunkenRuin => props::sunken_ruin(),
        SpriteId::TileBasalt => tiles::basalt(),
        SpriteId::TileCinderScrub => tiles::cinder_scrub(),
        SpriteId::TileAshfall => tiles::ashfall(),
        SpriteId::TileScorched => tiles::scorched(),
        SpriteId::TileHall => tiles::flagstones(),
        SpriteId::TileMoltenBank => tiles::molten_bank(),
        SpriteId::TileLava => tiles::lava(),
        SpriteId::CharredTree => props::charred_tree_sheet(),
        SpriteId::BasaltRock => props::basalt_rock(),
        SpriteId::AshenRuin => props::ashen_ruin(),
        SpriteId::Relic => props::relic(),
        SpriteId::Hearth => waymarks::hearth(),
        SpriteId::EmberCoal => waymarks::ember_coal(),
        SpriteId::BeaconCold => waymarks::beacon_cold(),
        SpriteId::BeaconLit => waymarks::beacon_lit(),
        SpriteId::ShrineStone => waymarks::shrine_stone(),
        SpriteId::WarBanner => waymarks::war_banner(),
        SpriteId::TamgaStone => waymarks::tamga_stone(),
        SpriteId::MirrorShard => waymarks::mirror_shard(),
        SpriteId::EagleCage => waymarks::eagle_cage(),
        SpriteId::SealedHoard => waymarks::sealed_hoard(),
        SpriteId::Lair => waymarks::lair(),
        SpriteId::Morsel => waymarks::morsel(),
        SpriteId::WishingTree => waymarks::wishing_tree(),
        SpriteId::WishRibbon => waymarks::wish_ribbon(),
        SpriteId::Balbal => waymarks::balbal(),
        SpriteId::Horse => foes::horse(),
        SpriteId::Hoofprint => effects::hoofprint(),
        SpriteId::MarshLight => waymarks::marsh_light(),
        SpriteId::SmithIdle => folk::smith_idle(),
        SpriteId::SmithTalk => folk::smith_talk(),
        SpriteId::QuartermasterIdle => folk::quartermaster_idle(),
        SpriteId::QuartermasterTalk => folk::quartermaster_talk(),
        SpriteId::AlchemistIdle => folk::alchemist_idle(),
        SpriteId::AlchemistTalk => folk::alchemist_talk(),
        SpriteId::TailorIdle => folk::tailor_idle(),
        SpriteId::TailorTalk => folk::tailor_talk(),
        SpriteId::ChroniclerIdle => folk::chronicler_idle(),
        SpriteId::ChroniclerTalk => folk::chronicler_talk(),
        SpriteId::StorytellerIdle => folk::storyteller_idle(),
        SpriteId::StorytellerTalk => folk::storyteller_talk(),
        SpriteId::KeeperIdle => folk::keeper_idle(),
        SpriteId::KeeperTalk => folk::keeper_talk(),
        SpriteId::CampFire => camp::fire(),
        SpriteId::CampAnvil => camp::anvil(),
        SpriteId::CampRack => camp::rack(),
        SpriteId::CampCauldron => camp::cauldron(),
        SpriteId::CampVats => camp::vats(),
        SpriteId::CampLectern => camp::lectern(),
        SpriteId::CampRoost => camp::roost(),
        SpriteId::CampGate => camp::gate(),
        SpriteId::CampBoard => camp::board(),
        SpriteId::CampStairs => camp::stairs(),
        SpriteId::StatuePlinth => camp::plinth(),
        SpriteId::StatueCloth => camp::cloth(),
        SpriteId::HallWall => camp::hall_wall(),
        SpriteId::HallGate => camp::hall_gate(),
        SpriteId::CampPortal => camp::portal(),
        SpriteId::CampYurt => camp::yurt(),
        SpriteId::CampSign => camp::sign(),
        SpriteId::CampStall => camp::stall(),
        SpriteId::CampHay => camp::hay(),
        SpriteId::CampBottles => camp::bottles(),
        SpriteId::CampTorch => vec![camp::torch(None)],
        SpriteId::CampTorchLit => (0..4).map(|frame| camp::torch(Some(frame))).collect(),
        SpriteId::ForgeNodes => forge_tree::pictures(),
        SpriteId::ForgeStones => forge_tree::stones(),
        SpriteId::ForgeRims => forge_tree::rims(),
        SpriteId::ForgeHalo => forge_tree::halo(),
        SpriteId::ForgeEmblems => forge_tree::emblems(),
        SpriteId::Badge => props::badge(),
        SpriteId::Firebolt => projectiles::firebolt(),
        SpriteId::VenomSpit => projectiles::venom_spit(),
        SpriteId::MireDrop => projectiles::mire_drop(),
        SpriteId::FrostShard => projectiles::frost_shard(),
        SpriteId::AshFlame => projectiles::ash_flame(),
        SpriteId::SlingStone => projectiles::sling_stone(),
        SpriteId::Arrow => projectiles::arrow(),
        SpriteId::Bolt => projectiles::bolt(),
        SpriteId::Glaive => projectiles::glaive(),
        SpriteId::FireOrb => projectiles::fire_orb(),
        SpriteId::Knife => projectiles::knife(),
        SpriteId::FlailBall => projectiles::flail_ball(),
        SpriteId::ChainLink => projectiles::chain_link(),
        SpriteId::IceShard => projectiles::ice_shard(),
        SpriteId::Lightning => projectiles::lightning(),
        SpriteId::Spore => projectiles::spore(),
        SpriteId::CurseBolt => projectiles::curse_bolt(),
        SpriteId::SunBeam => projectiles::sun_beam(),
        SpriteId::EmberOrb => effects::ember_orb(),
        SpriteId::Heart => effects::heart(),
        SpriteId::BossChest => props::boss_chest(),
        SpriteId::LoreScroll => props::lore_scroll(),
        SpriteId::GoblinMerchant => merchant::walk(),
        SpriteId::GoblinMerchantIdle => merchant::idle(),
        SpriteId::GoblinMerchantRefuse => merchant::refuse(),
        SpriteId::MerchantWares => merchant::wares(),
        SpriteId::Spark => effects::spark(),
        SpriteId::Puff => effects::puff(),
        SpriteId::Shadow => effects::shadow(),
        SpriteId::WhistleNote => effects::whistle_note(),
        SpriteId::Glow => effects::glow(),
        SpriteId::FirePatch => glyphs::fire_patch(),
        SpriteId::MossPatch => effects::moss_patch(),
        SpriteId::IcePatch => effects::ice_patch(),
        SpriteId::PoisonPuddle => effects::poison_puddle(),
        SpriteId::FogVeil => effects::fog_veil(),
        SpriteId::SlashWave => glyphs::slash_wave(),
        SpriteId::ComboArc => effects::combo_arc(),
        SpriteId::ComboBurst => effects::combo_burst(),
        SpriteId::ShotGlow => projectiles::shot_glow(),
        SpriteId::ChainArc => storm::chain_arc(),
        SpriteId::SkyBolt => storm::sky_bolt(),
        SpriteId::FrostRing => storm::frost_ring(),
        SpriteId::AimPointer => effects::aim_pointer(),
        SpriteId::AimMark => effects::aim_mark(),
        SpriteId::BoonGlyphs => glyphs::boon_glyphs(),
        SpriteId::PadRing => pad::ring(),
        SpriteId::PadKnob => pad::knob(),
        SpriteId::PadGlyphs => pad::icons(),
        SpriteId::GearGlyphs => gear::icons(),
        SpriteId::GearIcons => gear::items(),
        SpriteId::UiIcons => ui_icons::icons(),
        SpriteId::MapIcons => map_icons::icons(),
        SpriteId::Hydra => serpents::hydra_body(),
        SpriteId::HydraHead => serpents::hydra_head(),
        SpriteId::HydraStump => serpents::hydra_stump(),
        SpriteId::HydraScar => serpents::hydra_scar(),
        SpriteId::ScorpionQueen => brutes::scorpion_queen(),
        SpriteId::TombGuardian => sentinels::tomb_guardian(),
        SpriteId::TombBeam => kumsar_bosses::tomb_beam(),
        SpriteId::SandSerpent => serpents::sand_serpent(),
        SpriteId::SandSpit => kumsar_bosses::sand_spit(),
        SpriteId::ObsidianColossus => brutes::obsidian_colossus(),
        SpriteId::LavaCrack => kulzar_bosses::lava_crack(),
        SpriteId::ImpLord => summoners::imp_lord(),
        SpriteId::ImpPortal => kulzar_bosses::imp_portal(),
        SpriteId::WraithQueen => sentinels::wraith_queen(),
        SpriteId::AshGale => kulzar_bosses::ash_gale(),
        SpriteId::DragonAshenTrue => dragons::ashen_true(),
        SpriteId::LavaFlood => kulzar_bosses::lava_flood(),
        SpriteId::SafeRing => kulzar_bosses::safe_ring(),
        SpriteId::GoblinKing => summoners::goblin_king(),
        SpriteId::IceSentinel => sentinels::ice_sentinel(),
        SpriteId::DuneBreaker => brutes::dune_breaker(),
        SpriteId::ReedWatcher => sentinels::reed_watcher(),
        SpriteId::CinderCaller => summoners::cinder_caller(),
        SpriteId::HeroPortraits => portrait::portraits(),
        SpriteId::CooldownSweep => pad::sweep(),
        SpriteId::ChargeRing => pad::charge_ring(),
        SpriteId::WishRing => pad::wish_ring(),
        SpriteId::TalkButton => talk::button(),
        SpriteId::ThanksName => thanks::sheet(),
    };
    let frames = match (dye, cloth_parts(id)) {
        (Some(to), Some(parts)) => {
            let swaps: Vec<(Rgba, Rgba)> = parts.iter().map(|&(from, shade)| (from, to[shade])).collect();
            frames.iter().map(|frame| frame.swapped(&swaps)).collect()
        }
        _ => frames,
    };
    finished(id, frames)
}

/// The colours of the cloth of `outfit`, light then deep.
pub fn outfit_cloth(outfit: Outfit) -> [Rgba; 2] {
    skin_dyes::own(outfit)
}

/// The sheet of `id` drawn in `outfit`, its cloth in `dye` (light, deep) or
/// its own colours, finished as the hero's own look is; `None` when `id`
/// isn't one of the sheets of the hero who wears `outfit`.
pub fn outfit(id: SpriteId, outfit: Outfit, dye: Option<[Rgba; 2]>) -> Option<SpriteSheet> {
    let frames = match (id, wearer(outfit)) {
        (HeroTumbleRanger, Wearer::Tozgun) => {
            hero::tumble_of(tozgun::idle(tozgun::Arm::Longbow, Some(outfit)))
        }
        (HeroTumbleRangerCrossbow, Wearer::Tozgun) => {
            hero::tumble_of(tozgun::idle(tozgun::Arm::Crossbow, Some(outfit)))
        }
        (HeroTumbleRangerGlaive, Wearer::Tozgun) => {
            hero::tumble_of(tozgun::idle(tozgun::Arm::Glaive, Some(outfit)))
        }
        (id, wearer) => {
            let (draw, wears) = drawn_by(id)?;
            if wears != wearer {
                return None;
            }
            draw(Some(outfit))
        }
    };
    let frames = match dye {
        Some(dye) => {
            let swaps = skin_dyes::swaps(outfit, dye);
            frames.iter().map(|frame| frame.swapped(&swaps)).collect()
        }
        None => frames,
    };
    Some(finished(id, frames))
}

use SpriteId::*;

/// The hero an outfit is drawn for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Wearer {
    Tamrin,
    Tozgun,
    Odhan,
    Yildra,
    Taskurt,
    Evrenya,
}

/// Who wears `outfit`.
pub(crate) fn wearer(outfit: Outfit) -> Wearer {
    use Outfit::*;
    match outfit {
        Ashsteppe | AshenBastion | SkyWolf => Wearer::Tamrin,
        Snowveil | DuneFalconer => Wearer::Tozgun,
        StormKam | Starweaver => Wearer::Odhan,
        CrimsonFox | Moonblade => Wearer::Yildra,
        CaveBear | FrostWarden => Wearer::Taskurt,
        EmberPriestess | MoonWyrm => Wearer::Evrenya,
    }
}

/// Draws one hero sheet in an outfit (or the hero's own look for `None`).
type Dressed = Box<dyn Fn(Option<Outfit>) -> Vec<Canvas>>;

/// How hero sheet `id` is drawn in any outfit, and whose it is; `None` for
/// a sheet no outfit redraws.
pub(crate) fn drawn_by(id: SpriteId) -> Option<(Dressed, Wearer)> {
    macro_rules! by {
        ($hero:ident, $wearer:ident, $move:ident, $arm:expr) => {
            (Box::new(move |outfit| $hero::$move($arm, outfit)) as Dressed, Wearer::$wearer)
        };
    }
    use evrenya::Arm as Wyrm;
    use odhan::Arm as Focus;
    use tamrin::Arm as Warden;
    use taskurt::Arm as Bastion;
    use tozgun::Arm as Ranger;
    use yildra::Arms as Duel;
    Some(match id {
        HeroIdle => by!(tamrin, Tamrin, idle, Warden::Sword),
        HeroWalk => by!(tamrin, Tamrin, walk, Warden::Sword),
        HeroStrike => by!(tamrin, Tamrin, strike, Warden::Sword),
        HeroIdleGreatsword => by!(tamrin, Tamrin, idle, Warden::Greatsword),
        HeroWalkGreatsword => by!(tamrin, Tamrin, walk, Warden::Greatsword),
        HeroStrikeGreatsword => by!(tamrin, Tamrin, strike, Warden::Greatsword),
        HeroIdleSpear => by!(tamrin, Tamrin, idle, Warden::Spear),
        HeroWalkSpear => by!(tamrin, Tamrin, walk, Warden::Spear),
        HeroStrikeSpear => by!(tamrin, Tamrin, strike, Warden::Spear),
        HeroIdleRanger => by!(tozgun, Tozgun, idle, Ranger::Longbow),
        HeroWalkRanger => by!(tozgun, Tozgun, walk, Ranger::Longbow),
        HeroStrikeRanger => by!(tozgun, Tozgun, strike, Ranger::Longbow),
        HeroIdleRangerCrossbow => by!(tozgun, Tozgun, idle, Ranger::Crossbow),
        HeroWalkRangerCrossbow => by!(tozgun, Tozgun, walk, Ranger::Crossbow),
        HeroStrikeRangerCrossbow => by!(tozgun, Tozgun, strike, Ranger::Crossbow),
        HeroIdleRangerGlaive => by!(tozgun, Tozgun, idle, Ranger::Glaive),
        HeroWalkRangerGlaive => by!(tozgun, Tozgun, walk, Ranger::Glaive),
        HeroStrikeRangerGlaive => by!(tozgun, Tozgun, strike, Ranger::Glaive),
        HeroIdleEmberseer => by!(odhan, Odhan, idle, Focus::Staff),
        HeroWalkEmberseer => by!(odhan, Odhan, walk, Focus::Staff),
        HeroStrikeEmberseer => by!(odhan, Odhan, strike, Focus::Staff),
        HeroIdleEmberseerTome => by!(odhan, Odhan, idle, Focus::Tome),
        HeroWalkEmberseerTome => by!(odhan, Odhan, walk, Focus::Tome),
        HeroStrikeEmberseerTome => by!(odhan, Odhan, strike, Focus::Tome),
        HeroIdleEmberseerRod => by!(odhan, Odhan, idle, Focus::Rod),
        HeroWalkEmberseerRod => by!(odhan, Odhan, walk, Focus::Rod),
        HeroStrikeEmberseerRod => by!(odhan, Odhan, strike, Focus::Rod),
        HeroIdleDuelist => by!(yildra, Yildra, idle, Duel::Daggers),
        HeroWalkDuelist => by!(yildra, Yildra, walk, Duel::Daggers),
        HeroStrikeDuelist => by!(yildra, Yildra, strike, Duel::Daggers),
        HeroIdleDuelistKatana => by!(yildra, Yildra, idle, Duel::Katana),
        HeroWalkDuelistKatana => by!(yildra, Yildra, walk, Duel::Katana),
        HeroStrikeDuelistKatana => by!(yildra, Yildra, strike, Duel::Katana),
        HeroIdleDuelistKnives => by!(yildra, Yildra, idle, Duel::Knives),
        HeroWalkDuelistKnives => by!(yildra, Yildra, walk, Duel::Knives),
        HeroStrikeDuelistKnives => by!(yildra, Yildra, strike, Duel::Knives),
        HeroIdleBastion => by!(taskurt, Taskurt, idle, Bastion::Mace),
        HeroWalkBastion => by!(taskurt, Taskurt, walk, Bastion::Mace),
        HeroStrikeBastion => by!(taskurt, Taskurt, strike, Bastion::Mace),
        HeroIdleBastionHammer => by!(taskurt, Taskurt, idle, Bastion::Hammer),
        HeroWalkBastionHammer => by!(taskurt, Taskurt, walk, Bastion::Hammer),
        HeroStrikeBastionHammer => by!(taskurt, Taskurt, strike, Bastion::Hammer),
        HeroIdleBastionHalberd => by!(taskurt, Taskurt, idle, Bastion::Halberd),
        HeroWalkBastionHalberd => by!(taskurt, Taskurt, walk, Bastion::Halberd),
        HeroStrikeBastionHalberd => by!(taskurt, Taskurt, strike, Bastion::Halberd),
        HeroIdleWyrmcaller => by!(evrenya, Evrenya, idle, Wyrm::Staff),
        HeroWalkWyrmcaller => by!(evrenya, Evrenya, walk, Wyrm::Staff),
        HeroStrikeWyrmcaller => by!(evrenya, Evrenya, strike, Wyrm::Staff),
        HeroIdleWyrmcallerWhistle => by!(evrenya, Evrenya, idle, Wyrm::Whistle),
        HeroWalkWyrmcallerWhistle => by!(evrenya, Evrenya, walk, Wyrm::Whistle),
        HeroStrikeWyrmcallerWhistle => by!(evrenya, Evrenya, strike, Wyrm::Whistle),
        HeroIdleWyrmcallerFlail => by!(evrenya, Evrenya, idle, Wyrm::Flail),
        HeroWalkWyrmcallerFlail => by!(evrenya, Evrenya, walk, Wyrm::Flail),
        HeroStrikeWyrmcallerFlail => by!(evrenya, Evrenya, strike, Wyrm::Flail),
        HeroDeed => by!(tamrin, Tamrin, deeds, Warden::Sword),
        HeroDeedGreatsword => by!(tamrin, Tamrin, deeds, Warden::Greatsword),
        HeroDeedSpear => by!(tamrin, Tamrin, deeds, Warden::Spear),
        HeroDeedRanger => by!(tozgun, Tozgun, deeds, Ranger::Longbow),
        HeroDeedRangerCrossbow => by!(tozgun, Tozgun, deeds, Ranger::Crossbow),
        HeroDeedRangerGlaive => by!(tozgun, Tozgun, deeds, Ranger::Glaive),
        HeroDeedEmberseer => by!(odhan, Odhan, deeds, Focus::Staff),
        HeroDeedEmberseerTome => by!(odhan, Odhan, deeds, Focus::Tome),
        HeroDeedEmberseerRod => by!(odhan, Odhan, deeds, Focus::Rod),
        HeroDeedDuelist => by!(yildra, Yildra, deeds, Duel::Daggers),
        HeroDeedDuelistKatana => by!(yildra, Yildra, deeds, Duel::Katana),
        HeroDeedDuelistKnives => by!(yildra, Yildra, deeds, Duel::Knives),
        HeroDeedBastion => by!(taskurt, Taskurt, deeds, Bastion::Mace),
        HeroDeedBastionHammer => by!(taskurt, Taskurt, deeds, Bastion::Hammer),
        HeroDeedBastionHalberd => by!(taskurt, Taskurt, deeds, Bastion::Halberd),
        HeroDeedWyrmcaller => by!(evrenya, Evrenya, deeds, Wyrm::Staff),
        HeroDeedWyrmcallerWhistle => by!(evrenya, Evrenya, deeds, Wyrm::Whistle),
        HeroDeedWyrmcallerFlail => by!(evrenya, Evrenya, deeds, Wyrm::Flail),
        _ => return None,
    })
}

/// `frames` of `id` given the finish its kind takes in the world: a green
/// monster's accent, and the soft edges of a character or of the camp.
fn finished(id: SpriteId, frames: Vec<Canvas>) -> SpriteSheet {
    let frames = match accent(id) {
        Some(family) => frames.iter().map(|frame| in_accent(frame, family)).collect(),
        None => frames,
    };
    let props = format!("{id:?}").starts_with("Camp");
    let frames = if is_character(id) || is_camp(id) {
        frames.iter().map(|frame| soften(frame, if props { &LIGHTS } else { &[] })).collect()
    } else {
        frames
    };
    SpriteSheet::from_frames(frames)
}

/// The ground's own greens, darkest first: what a monster must never be
/// drawn in, or it melts into the grass.
const GROUND_GREENS: [Rgba; 5] =
    [palette::GREEN_DEEP, palette::GREEN, palette::GRASS_SHADE, palette::GRASS, palette::LIME];

/// Accent families, darkest first, one for each ground green: violet,
/// teal and magenta, the colours of the monsters of a world going cold.
const VIOLET_SKIN: [Rgba; 5] = [rgb(0x4e2f66), rgb(0x7a4a94), rgb(0x6a3f80), rgb(0x9a62b0), rgb(0xc08ad0)];
const TEAL_SCALES: [Rgba; 5] = [rgb(0x1f5560), rgb(0x2f8090), rgb(0x2a6f7c), rgb(0x3f9aa8), rgb(0x7fd0d0)];
const MAGENTA_HIDE: [Rgba; 5] = [rgb(0x5a2448), rgb(0x8a3a6a), rgb(0x74305a), rgb(0xaa4f82), rgb(0xd07fa8)];
/// The hero's side wears a bright jade instead: the Mossback dragons.
const JADE_SCALES: [Rgba; 5] = [rgb(0x22685a), rgb(0x3f9e86), rgb(0x2f8270), rgb(0x55b89a), rgb(0x9ee0c4)];

/// The accent a green character is drawn in instead: goblins and their
/// king violet, the wyrmling and its elder, the moss dragon, teal, the bog
/// toad magenta, and the Mossback companions, the Alchemist and the goblin
/// merchant (a friend, unlike their violet kin) jade.
fn accent(id: SpriteId) -> Option<[Rgba; 5]> {
    use SpriteId::*;
    match id {
        Goblin | GoblinKing | Drummer => Some(VIOLET_SKIN),
        Wyrmling | DragonMoss | Crocodile => Some(TEAL_SCALES),
        BogToad => Some(MAGENTA_HIDE),
        MossbackHatchling | MossbackFledgling | MossbackDrake | AlchemistIdle | AlchemistTalk
        | GoblinMerchant | GoblinMerchantIdle | GoblinMerchantRefuse => Some(JADE_SCALES),
        _ => None,
    }
}

/// `frame` with the ground's greens swapped for `family`.
fn in_accent(frame: &Canvas, family: [Rgba; 5]) -> Canvas {
    GROUND_GREENS
        .iter()
        .zip(family)
        .fold(frame.clone(), |frame, (green, accent)| frame.recolored(*green, accent))
}

/// Whether a sprite is a character: a hero, a companion, a monster, a boss
/// or an elder dragon. Characters get the world's soft finish ([`soften`]).
fn is_character(id: SpriteId) -> bool {
    use SpriteId::*;
    let name = format!("{id:?}");
    name.starts_with("Hero")
        || ["Companion", "Rime", "Volta", "Mossback", "Umbra", "Aurelion", "Dragon", "GoblinMerchant"]
            .iter()
            .any(|kin| name.starts_with(kin))
        || matches!(
            id,
            Slime
                | Bat
                | Goblin
                | Wyrmling
                | FrostSlime
                | IceBat
                | Yeti
                | SnowWolf
                | Scarab
                | MummyArcher
                | DuneScorpion
                | SandWurm
                | SandMound
                | BogToad
                | Leech
                | DrownedKnight
                | Wisp
                | WispFaded
                | Boar
                | Drummer
                | IceThrower
                | FrostSprite
                | Vulture
                | BurstBeetle
                | Mosquito
                | Crocodile
                | EmberHound
                | CinderBomb
                | YetiChieftain
                | FrostShaman
                | DrownedCaptain
                | BogWitch
                | LeechMother
                | Hydra
                | HydraHead
                | HydraStump
                | ScorpionQueen
                | TombGuardian
                | SandSerpent
                | ObsidianColossus
                | ImpLord
                | WraithQueen
                | GoblinKing
                | IceSentinel
                | DuneBreaker
                | ReedWatcher
                | CinderCaller
        )
}

/// Whether a sprite stands in the Hearth camp: its people and its props take
/// the characters' finish too, so they belong beside the hero (#434). The
/// light in the gate has no edge of its own.
fn is_camp(id: SpriteId) -> bool {
    use SpriteId::*;
    let name = format!("{id:?}");
    ["Smith", "Quartermaster", "Alchemist", "Tailor", "Chronicler", "Storyteller", "Keeper", "Camp"]
        .iter()
        .any(|kin| name.starts_with(kin))
        && id != CampPortal
}

/// The dark colours characters are painted in, and the ones they take in
/// the world: the same hues, raised just enough that nothing reads as a
/// flat black hole, but still deep, so characters keep their weight
/// against the ground.
const LIFTED: [(Rgba, Rgba); 8] = [
    (palette::COAL, rgb(0x2e2a3a)),
    (palette::NAVY, rgb(0x31417c)),
    (palette::MAROON, rgb(0x862a42)),
    (palette::STONE_DARK, rgb(0x504c5e)),
    (palette::BARK_DARK, rgb(0x5e4032)),
    (palette::GREEN_DEEP, rgb(0x245f44)),
    (palette::PLUM, rgb(0x613676)),
    (palette::OUTLINE, rgb(0x382b47)),
];

/// The rim's shade: a deep violet the lower and right edges sink into,
/// the colour of the world's shade.
const RIM_SHADE: Rgba = rgb(0x231c33);
/// The rim's light: the warm sun on the top edges.
const RIM_LIGHT: Rgba = rgb(0xffdca8);

/// The colours of the camp's flames, embers and bubbles: they shine, so no
/// shade falls on their edges.
const LIGHTS: [Rgba; 5] = [palette::ORANGE, palette::GOLD, palette::CREAM, palette::LIME, palette::VENOM];

/// A character in the world's finish, for the 3D view: the dark outline
/// round its shape comes off, its darkest colours rise a little, and its
/// own edges carry its shape instead: warm where the sun falls (top) and
/// deep violet where it doesn't (bottom and right), like the light in the
/// world around it. The outlines inside it, like eyes and seams, stay, and so do `lights`.
fn soften(frame: &Canvas, lights: &[Rgba]) -> Canvas {
    let (w, h) = (frame.width() as i32, frame.height() as i32);
    let opaque = |canvas: &Canvas, x: i32, y: i32| canvas.get(x, y)[3] > 0;
    // The outline's outer ring: outline pixels open to the outside.
    let mut body = frame.clone();
    for y in 0..h {
        for x in 0..w {
            let open =
                [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| !opaque(frame, x + dx, y + dy));
            if same_hue(frame.get(x, y), palette::OUTLINE) && open {
                body.set(x, y, [0; 4]);
            }
        }
    }
    let mut out = body.clone();
    for y in 0..h {
        for x in 0..w {
            let color = body.get(x, y);
            if color[3] == 0 || lights.contains(&color) {
                continue;
            }
            let lifted = LIFTED
                .iter()
                .find(|(from, _)| same_hue(color, *from))
                .map_or(color, |(_, to)| [to[0], to[1], to[2], color[3]]);
            let shaded = if !opaque(&body, x, y + 1) || !opaque(&body, x + 1, y) {
                mix(lifted, RIM_SHADE, 0.45)
            } else if !opaque(&body, x, y - 1) {
                mix(lifted, RIM_LIGHT, 0.2)
            } else {
                lifted
            };
            out.set(x, y, shaded);
        }
    }
    out
}

/// Whether two colours are the same, however see-through: a faded
/// character keeps the colours of its solid self.
fn same_hue(a: Rgba, b: Rgba) -> bool {
    a[3] > 0 && a[..3] == b[..3]
}

/// `from` moved `amount` of the way to `to`, keeping `from`'s alpha.
fn mix(from: Rgba, to: Rgba, amount: f32) -> Rgba {
    let channel = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * amount).round() as u8;
    [channel(from[0], to[0]), channel(from[1], to[1]), channel(from[2], to[2]), from[3]]
}

/// A small deterministic integer hash: the only "randomness" the art uses,
/// so every build paints exactly the same pixels.
fn hash(x: u32, y: u32, seed: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Characters wear no dark outline round their shape, and nothing in
    /// them is the old near-black.
    /// No monster, boss or companion wears the ground's greens, so none melts
    /// into the grass.
    #[test]
    fn monsters_stand_out_from_the_grass() {
        use SpriteId::*;
        for id in [
            Slime,
            Bat,
            Goblin,
            GoblinKing,
            Wyrmling,
            FrostSlime,
            IceBat,
            Yeti,
            SnowWolf,
            Scarab,
            BogToad,
            Leech,
            DragonMoss,
            MossbackHatchling,
            MossbackDrake,
            AlchemistIdle,
            AlchemistTalk,
            GoblinMerchant,
            GoblinMerchantIdle,
            GoblinMerchantRefuse,
        ] {
            for frame in sheet(id).frames {
                for px in frame.chunks(4).filter(|px| px[3] > 0) {
                    let color = [px[0], px[1], px[2], 255];
                    assert!(!GROUND_GREENS.contains(&color), "{id:?} wears {color:?}");
                }
            }
        }
    }

    #[test]
    fn characters_and_the_camp_have_no_dark_outline() {
        for id in SpriteId::ALL.into_iter().filter(|&id| is_character(id) || is_camp(id)) {
            let sheet = sheet(id);
            let (w, h) = (sheet.frame_width as i32, sheet.frame_height as i32);
            for pixels in &sheet.frames {
                let at = |x: i32, y: i32| -> [u8; 4] {
                    if x < 0 || y < 0 || x >= w || y >= h {
                        return [0; 4];
                    }
                    let i = ((y * w + x) * 4) as usize;
                    [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]]
                };
                for y in 0..h {
                    for x in 0..w {
                        let color = at(x, y);
                        assert_ne!(color, palette::COAL, "{id:?}");
                        let rim = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                            .iter()
                            .any(|(dx, dy)| at(x + dx, y + dy)[3] == 0);
                        if color[3] > 0 && rim {
                            assert_ne!(color, palette::OUTLINE, "{id:?} at {x},{y}");
                        }
                    }
                }
            }
        }
        assert!(is_character(SpriteId::HeroIdle) && is_character(SpriteId::DragonAshen));
        assert!(is_camp(SpriteId::SmithIdle) && is_camp(SpriteId::CampYurt) && !is_camp(SpriteId::Tree));
        assert!(!is_character(SpriteId::Tree) && !is_character(SpriteId::Arrow));
    }
}
