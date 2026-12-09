//! Sprite definitions, grouped by what they depict.

mod companion;
mod dragons;
mod effects;
mod glyphs;
mod hero;
mod monsters;
mod pad;
mod projectiles;
mod props;
mod tiles;

use crate::{SpriteId, SpriteSheet};

pub fn sheet(id: SpriteId) -> SpriteSheet {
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
        SpriteId::Slime => monsters::slime(),
        SpriteId::Bat => monsters::bat(),
        SpriteId::Goblin => monsters::goblin(),
        SpriteId::Wyrmling => monsters::wyrmling(),
        SpriteId::DragonMoss => dragons::moss(),
        SpriteId::DragonFrost => dragons::frost(),
        SpriteId::DragonAshen => dragons::ashen(),
        SpriteId::TileGrass => tiles::grass(),
        SpriteId::TileTallGrass => tiles::tall_grass(),
        SpriteId::TileFlowers => tiles::flowers(),
        SpriteId::TileDirt => tiles::dirt(),
        SpriteId::TileSand => tiles::sand(),
        SpriteId::TileWater => tiles::water(),
        SpriteId::Tree => props::tree(),
        SpriteId::Rock => props::rock(),
        SpriteId::Ruin => props::ruin(),
        SpriteId::Firebolt => projectiles::firebolt(),
        SpriteId::VenomSpit => projectiles::venom_spit(),
        SpriteId::FrostShard => projectiles::frost_shard(),
        SpriteId::AshFlame => projectiles::ash_flame(),
        SpriteId::SlingStone => projectiles::sling_stone(),
        SpriteId::Arrow => projectiles::arrow(),
        SpriteId::Bolt => projectiles::bolt(),
        SpriteId::Glaive => projectiles::glaive(),
        SpriteId::FireOrb => projectiles::fire_orb(),
        SpriteId::Knife => projectiles::knife(),
        SpriteId::FlailBall => projectiles::flail_ball(),
        SpriteId::IceShard => projectiles::ice_shard(),
        SpriteId::Lightning => projectiles::lightning(),
        SpriteId::Spore => projectiles::spore(),
        SpriteId::EmberOrb => effects::ember_orb(),
        SpriteId::Heart => effects::heart(),
        SpriteId::Spark => effects::spark(),
        SpriteId::Puff => effects::puff(),
        SpriteId::Shadow => effects::shadow(),
        SpriteId::FirePatch => glyphs::fire_patch(),
        SpriteId::MossPatch => effects::moss_patch(),
        SpriteId::SlashWave => glyphs::slash_wave(),
        SpriteId::AimPointer => effects::aim_pointer(),
        SpriteId::AimMark => effects::aim_mark(),
        SpriteId::BoonGlyphs => glyphs::boon_glyphs(),
        SpriteId::PadRing => pad::ring(),
        SpriteId::PadKnob => pad::knob(),
        SpriteId::PadGlyphs => pad::icons(),
    };
    SpriteSheet::from_frames(frames)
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
