//! Writes what the phones' game services ask about every achievement (#143)
//! into a folder: `play/`, the files of Google Play's import, pictures included,
//! and `game-center/`, a table to copy into App Store Connect and its pictures.
//! `scripts/achievements.sh` packs the first as the import wants it.
//!
//! `cargo run -p emberbound_domain --example achievements -- target/store/achievements`

#[path = "../../pixelart/examples/support/png.rs"]
mod png;

use std::path::Path;

use emberbound_domain::achievements::{AchievementId, AchievementTable};
use emberbound_domain::game_account::{
    game_center_table, icon_file, play_icons, play_localizations, play_metadata, points,
};
use emberbound_domain::math;
use emberbound_pixelart::{BoonGlyph, SpriteId, sheet};
use png::Rgb;

/// Google Play takes 512 pixels a side, Apple 1024.
const PLAY: usize = 512;
const GAME_CENTER: usize = 1024;

/// The pictures are drawn on a grid this fine, in which a sprite fills at most
/// [`ROOM`]: both services cut them to a circle.
const GRID: usize = 128;
const ROOM: usize = 76;

const NIGHT: Rgb = [0x1d, 0x1a, 0x24];
const DUSK: Rgb = [0x2b, 0x1b, 0x33];
const PLUM: Rgb = [0x45, 0x2a, 0x52];

/// The sprite, and its frame, that stands for an achievement.
fn picture(id: AchievementId) -> (SpriteId, usize) {
    use AchievementId::*;
    let glyph = |glyph: BoonGlyph| (SpriteId::BoonGlyphs, glyph as usize);
    match id {
        FirstSteps => glyph(BoonGlyph::FlameSteps),
        Seasoned => glyph(BoonGlyph::Campfire),
        FirstVictory => glyph(BoonGlyph::BurningBlade),
        Champion => glyph(BoonGlyph::Halo),
        MonsterBane => (SpriteId::Goblin, 0),
        LegionBreaker => glyph(BoonGlyph::Whirlwind),
        Dragonslayer => glyph(BoonGlyph::PiercedScale),
        Hearthbound => glyph(BoonGlyph::Hearth),
        RisingFlame => glyph(BoonGlyph::TwinFlames),
        Blazing => glyph(BoonGlyph::FireBreath),
        Cleaver => glyph(BoonGlyph::Axe),
        KutCollector => glyph(BoonGlyph::EvolvedSunWheel),
        CursedBargain => glyph(BoonGlyph::BurningSkull),
        SwiftHunter => glyph(BoonGlyph::Talon),
        Untouchable => glyph(BoonGlyph::Feather),
        SwiftVictory => glyph(BoonGlyph::Lightning),
        Taskmaster => (SpriteId::Relic, 0),
        FrostWalker => glyph(BoonGlyph::FrostFang),
        FullArmory => glyph(BoonGlyph::QuickSword),
        Fellowship => glyph(BoonGlyph::HeartArrow),
        ForgeMaster => glyph(BoonGlyph::Anvil),
        RealmWalker => glyph(BoonGlyph::WingedBoot),
        SandWalker => (SpriteId::Scarab, 0),
        ReedWalker => (SpriteId::BogToad, 0),
        AshWalker => (SpriteId::Imp, 0),
        FiveRealms => glyph(BoonGlyph::EvolvedElderBond),
        FirstSpoils => glyph(BoonGlyph::EmberChest),
        Heirloom => glyph(BoonGlyph::DragonEgg),
        FullyGirded => glyph(BoonGlyph::ShieldHeart),
        KurganHoard => (SpriteId::SealedHoard, 0),
        DailyDevotee => (SpriteId::CampFire, 0),
        EmberVigil => (SpriteId::BeaconLit, 0),
    }
}

/// The ring round it: bronze, silver or gold, by what the achievement is worth.
fn ring(id: AchievementId) -> Rgb {
    match points(id) {
        ..=10 => [0xbc, 0x8c, 0x58],
        11..=25 => [0xd3, 0xd9, 0xe2],
        _ => [0xfa, 0xcd, 0x4e],
    }
}

/// The picture on its grid.
fn draw(id: AchievementId) -> Vec<Rgb> {
    let middle = GRID as f32 / 2.0 - 0.5;
    let mut grid: Vec<Rgb> = (0..GRID * GRID)
        .map(|at| {
            let away = math::hypot((at % GRID) as f32 - middle, (at / GRID) as f32 - middle);
            match away {
                ..30.0 => PLUM,
                ..47.0 => DUSK,
                56.0..61.0 => ring(id),
                _ => NIGHT,
            }
        })
        .collect();

    let (sprite, frame) = picture(id);
    let sheet = sheet(sprite);
    let (width, pixels) = (sheet.frame_width as usize, &sheet.frames[frame]);
    let drawn: Vec<(usize, usize)> = (0..pixels.len() / 4)
        .filter(|at| pixels[at * 4 + 3] > 0)
        .map(|at| (at % width, at / width))
        .collect();
    let span = |of: fn(&(usize, usize)) -> usize| {
        let (from, to) = (drawn.iter().map(of).min().unwrap_or(0), drawn.iter().map(of).max().unwrap_or(0));
        (from, to + 1 - from)
    };
    let ((left, wide), (top, tall)) = (span(|at| at.0), span(|at| at.1));
    // As large as whole pixels allow.
    let scale = (ROOM / wide.max(tall)).max(1);
    let corner = |size: usize| (GRID as isize - (size * scale) as isize) / 2;
    for (x, y) in drawn {
        let pixel = &pixels[(y * width + x) * 4..][..4];
        for part in 0..scale * scale {
            let column = corner(wide) + ((x - left) * scale + part % scale) as isize;
            let row = corner(tall) + ((y - top) * scale + part / scale) as isize;
            let (Ok(column), Ok(row)) = (usize::try_from(column), usize::try_from(row)) else { continue };
            if column < GRID && row < GRID {
                let under = &mut grid[row * GRID + column];
                let over = u32::from(pixel[3]);
                for (under, &color) in under.iter_mut().zip(pixel) {
                    *under = ((u32::from(color) * over + u32::from(*under) * (255 - over)) / 255) as u8;
                }
            }
        }
    }
    grid
}

fn main() {
    let folder = std::env::args().nth(1).expect("the folder to write into");
    let (play, apple) = (Path::new(&folder).join("play"), Path::new(&folder).join("game-center"));
    let write = |folder: &Path, file: &str, bytes: &[u8]| {
        std::fs::create_dir_all(folder).expect("a folder to write into");
        std::fs::write(folder.join(file), bytes).expect("a file to write");
    };
    let table = AchievementTable::shipped();
    write(&play, "AchievementsMetadata.csv", play_metadata(&table).as_bytes());
    write(&play, "AchievementsLocalizations.csv", play_localizations(&table).as_bytes());
    write(&play, "AchievementsIconsMappings.csv", play_icons(&table).as_bytes());
    write(&apple, "achievements.tsv", game_center_table(&table).as_bytes());
    for achievement in table.all() {
        let grid = draw(achievement.id);
        for (folder, side) in [(&play, PLAY), (&apple, GAME_CENTER)] {
            let png = png::png((side, side), |x, y| grid[y * GRID / side * GRID + x * GRID / side]);
            write(folder, &icon_file(achievement.id), &png);
        }
    }
    println!("wrote {} achievements", table.all().len());
}
