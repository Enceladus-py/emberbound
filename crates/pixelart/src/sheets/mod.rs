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

use crate::canvas::{Canvas, Rgba, rgb};
use crate::{SpriteId, SpriteSheet, palette};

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
        SpriteId::ChargeLane => effects::charge_lane(),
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
        SpriteId::DragonMoss => dragons::moss(),
        SpriteId::DragonFrost => dragons::frost(),
        SpriteId::DragonAshen => dragons::ashen(),
        SpriteId::YetiChieftain => monsters::yeti_chieftain(),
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
        SpriteId::Relic => props::relic(),
        SpriteId::Badge => props::badge(),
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
        SpriteId::CurseBolt => projectiles::curse_bolt(),
        SpriteId::SunBeam => projectiles::sun_beam(),
        SpriteId::EmberOrb => effects::ember_orb(),
        SpriteId::Heart => effects::heart(),
        SpriteId::Spark => effects::spark(),
        SpriteId::Puff => effects::puff(),
        SpriteId::Shadow => effects::shadow(),
        SpriteId::WhistleNote => effects::whistle_note(),
        SpriteId::Glow => effects::glow(),
        SpriteId::FirePatch => glyphs::fire_patch(),
        SpriteId::MossPatch => effects::moss_patch(),
        SpriteId::IcePatch => effects::ice_patch(),
        SpriteId::SlashWave => glyphs::slash_wave(),
        SpriteId::AimPointer => effects::aim_pointer(),
        SpriteId::AimMark => effects::aim_mark(),
        SpriteId::BoonGlyphs => glyphs::boon_glyphs(),
        SpriteId::PadRing => pad::ring(),
        SpriteId::PadKnob => pad::knob(),
        SpriteId::PadGlyphs => pad::icons(),
    };
    let frames = if is_character(id) { frames.iter().map(soften).collect() } else { frames };
    SpriteSheet::from_frames(frames)
}

/// Whether a sprite is a character: a hero, a companion, a monster, a boss
/// or an elder dragon. Characters get the world's soft finish ([`soften`]).
fn is_character(id: SpriteId) -> bool {
    use SpriteId::*;
    let name = format!("{id:?}");
    name.starts_with("Hero")
        || ["Companion", "Rime", "Volta", "Mossback", "Umbra", "Aurelion", "Dragon"]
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
                | YetiChieftain
        )
}

/// The dark colours characters are painted in, and the lighter, softer
/// ones they take in the world: the same hues, lifted so nothing reads as
/// black in the bright 3D light.
const LIFTED: [(Rgba, Rgba); 8] = [
    (palette::COAL, rgb(0x3d3a4c)),
    (palette::NAVY, rgb(0x3a4f92)),
    (palette::MAROON, rgb(0x9c3450)),
    (palette::STONE_DARK, rgb(0x5f5b6e)),
    (palette::BARK_DARK, rgb(0x704c3c)),
    (palette::GREEN_DEEP, rgb(0x2d7452)),
    (palette::PLUM, rgb(0x76428e)),
    (palette::OUTLINE, rgb(0x4a3a5a)),
];

/// The soft rim's shade: a cool violet the lower and right edges lean to.
const RIM_SHADE: Rgba = rgb(0x3e3c5c);

/// A character in the world's soft finish, for the bright 3D view: the
/// dark outline round its shape comes off, its darkest colours lift, and
/// its own edges carry its shape instead, a touch lighter where the sun
/// falls (top) and a touch deeper where it doesn't (bottom and right).
/// The outlines inside it, like eyes and seams, stay, only softer.
fn soften(frame: &Canvas) -> Canvas {
    let (w, h) = (frame.width() as i32, frame.height() as i32);
    let opaque = |canvas: &Canvas, x: i32, y: i32| canvas.get(x, y)[3] > 0;
    // The outline's outer ring: outline pixels open to the outside.
    let mut body = frame.clone();
    for y in 0..h {
        for x in 0..w {
            let open =
                [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| !opaque(frame, x + dx, y + dy));
            if frame.get(x, y) == palette::OUTLINE && open {
                body.set(x, y, [0; 4]);
            }
        }
    }
    let mut out = body.clone();
    for y in 0..h {
        for x in 0..w {
            let color = body.get(x, y);
            if color[3] == 0 {
                continue;
            }
            let lifted = LIFTED.iter().find(|(from, _)| *from == color).map_or(color, |(_, to)| *to);
            let shaded = if !opaque(&body, x, y + 1) || !opaque(&body, x + 1, y) {
                mix(lifted, RIM_SHADE, 0.35)
            } else if !opaque(&body, x, y - 1) {
                mix(lifted, palette::WHITE, 0.18)
            } else {
                lifted
            };
            out.set(x, y, shaded);
        }
    }
    out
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
    #[test]
    fn characters_have_no_dark_outline() {
        for id in SpriteId::ALL.into_iter().filter(|&id| is_character(id)) {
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
        assert!(!is_character(SpriteId::Tree) && !is_character(SpriteId::Arrow));
    }
}
