//! Renders a contact sheet of every sprite plus a small scene mock-up and
//! writes it as an uncompressed 24-bit BMP, so the art can be looked at
//! without running the game.
//!
//! `cargo run -p emberbound_pixelart --example preview -- out.bmp [all|actors|friends|elders|brutes|summoners|sentinels|serpents|dragons|camp|forge|world|scene|glyphs|storm|idle|dyes]`

use emberbound_pixelart::{
    BoonGlyph, FACINGS, Outfit, SpriteId, SpriteSheet, dyed_outfit_sheet, dyes, outfit_sheet, sheet,
};
use std::io::Write;

const GRASS: [u8; 3] = [0x5a, 0xa8, 0x4e];

/// An opaque RGB picture that sprites are alpha-blended onto.
struct Picture {
    width: usize,
    height: usize,
    rgb: Vec<u8>,
}

impl Picture {
    fn new(width: usize, height: usize) -> Self {
        Self::filled(width, height, GRASS)
    }

    fn filled(width: usize, height: usize, color: [u8; 3]) -> Self {
        Self { width, height, rgb: color.iter().copied().cycle().take(width * height * 3).collect() }
    }

    /// Draws one frame with its top-left corner at `(x, y)`, magnified `scale` times.
    fn draw(&mut self, sprite: &SpriteSheet, frame: usize, x: i32, y: i32, scale: i32) {
        let (fw, fh) = (sprite.frame_width as i32, sprite.frame_height as i32);
        let pixels = &sprite.frames[frame % sprite.frames.len()];
        for sy in 0..fh {
            for sx in 0..fw {
                let px = &pixels[((sy * fw + sx) * 4) as usize..][..4];
                let alpha = px[3] as u32;
                for (dx, dy) in (0..scale * scale).map(|i| (i % scale, i / scale)) {
                    let (tx, ty) = (x + sx * scale + dx, y + sy * scale + dy);
                    if alpha == 0 || tx < 0 || ty < 0 || tx >= self.width as i32 || ty >= self.height as i32 {
                        continue;
                    }
                    let at = (ty as usize * self.width + tx as usize) * 3;
                    for (dst, &src) in self.rgb[at..at + 3].iter_mut().zip(px) {
                        *dst = ((src as u32 * alpha + *dst as u32 * (255 - alpha)) / 255) as u8;
                    }
                }
            }
        }
    }

    fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, color: [u8; 3]) {
        for row in y..(y + h).min(self.height) {
            for col in x..(x + w).min(self.width) {
                self.rgb[(row * self.width + col) * 3..][..3].copy_from_slice(&color);
            }
        }
    }

    /// Draws a sprite standing on the point `(x, y)` (bottom-centre anchor).
    fn stand(&mut self, id: SpriteId, frame: usize, x: i32, y: i32, scale: i32) {
        let sprite = sheet(id);
        let (w, h) = (sprite.frame_width as i32, sprite.frame_height as i32);
        self.draw(&sprite, frame, x - w * scale / 2, y - h * scale, scale);
    }

    /// Stacks `other` below this picture.
    fn append(&mut self, other: Picture) {
        let width = self.width.max(other.width);
        let mut joined = Picture::new(width, self.height + other.height);
        for (source, top) in [(&*self, 0), (&other, self.height)] {
            for row in 0..source.height {
                let from = row * source.width * 3;
                let to = (top + row) * width * 3;
                joined.rgb[to..to + source.width * 3]
                    .copy_from_slice(&source.rgb[from..from + source.width * 3]);
            }
        }
        *self = joined;
    }

    fn write_bmp(&self, path: &str) -> std::io::Result<()> {
        let row_bytes = (self.width * 3).div_ceil(4) * 4;
        let data_bytes = row_bytes * self.height;
        let mut out = Vec::with_capacity(54 + data_bytes);
        out.extend_from_slice(b"BM");
        out.extend_from_slice(&((54 + data_bytes) as u32).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&54u32.to_le_bytes());
        out.extend_from_slice(&40u32.to_le_bytes());
        out.extend_from_slice(&(self.width as i32).to_le_bytes());
        out.extend_from_slice(&(self.height as i32).to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&24u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(data_bytes as u32).to_le_bytes());
        out.extend_from_slice(&[0u8; 16]);
        // BMP rows run bottom-up, pixels are BGR, rows are padded to 4 bytes.
        for row in (0..self.height).rev() {
            for px in self.rgb[row * self.width * 3..][..self.width * 3].chunks(3) {
                out.extend_from_slice(&[px[2], px[1], px[0]]);
            }
            out.resize(out.len() + row_bytes - self.width * 3, 0);
        }
        std::fs::File::create(path)?.write_all(&out)
    }
}

/// Every frame of the given sprites, flowing left to right and wrapping.
fn contact_sheet(ids: &[SpriteId], scale: i32, width: usize) -> Picture {
    const GAP: i32 = 8;
    let mut placed = Vec::new();
    let (mut x, mut y, mut row_height) = (GAP, GAP, 0);
    for &id in ids {
        let sprite = sheet(id);
        let w = sprite.frame_width as i32 * scale * sprite.frames.len() as i32;
        let h = sprite.frame_height as i32 * scale;
        if x + w + GAP > width as i32 && x > GAP {
            (x, y, row_height) = (GAP, y + row_height + GAP, 0);
        }
        placed.push((sprite, x, y));
        x += w + GAP * 2;
        row_height = row_height.max(h);
    }
    let mut picture = Picture::new(width, (y + row_height + GAP) as usize);
    for (sprite, x, y) in placed {
        for frame in 0..sprite.frames.len() {
            picture.draw(&sprite, frame, x + frame as i32 * sprite.frame_width as i32 * scale, y, scale);
        }
    }
    picture
}

/// Every boon icon on a dark card-coloured tile, as the level-up cards show them.
fn boon_cards(scale: i32) -> Picture {
    const CARD: [u8; 3] = [0x1f, 0x1b, 0x2e];
    let (cols, pad, gap) = (6, 8, 8);
    let icons = sheet(SpriteId::BoonGlyphs);
    let tile = (24 * scale + pad * 2) as usize;
    let rows = icons.frames.len().div_ceil(cols);
    let mut picture = Picture::new(cols * (tile + gap) + gap, rows * (tile + gap) + gap);
    for i in 0..icons.frames.len() {
        let (x, y) = (gap + (i % cols) * (tile + gap), gap + (i / cols) * (tile + gap));
        picture.fill(x, y, tile, tile, CARD);
        picture.draw(&icons, i, x as i32 + pad, y as i32 + pad, scale);
    }
    picture
}

/// The storm and frost boons' effects, every frame side by side on dark
/// slate, and their card icons beside the older lightning one.
fn storm_sheet(scale: i32) -> Picture {
    const SLATE: [u8; 3] = [34, 40, 52];
    const CARD: [u8; 3] = [0x1f, 0x1b, 0x2e];
    const GAP: i32 = 12;
    let rows = [SpriteId::ChainArc, SpriteId::SkyBolt, SpriteId::FrostRing].map(sheet);
    let width = rows
        .iter()
        .map(|s| s.frame_width as i32 * scale * s.frames.len() as i32 + GAP * (s.frames.len() as i32 + 1))
        .max()
        .unwrap_or(0);
    let icons = sheet(SpriteId::BoonGlyphs);
    let tile = 24 * scale + 16;
    let height = rows.iter().map(|s| s.frame_height as i32 * scale + GAP).sum::<i32>() + tile + GAP * 2;
    let mut picture = Picture::filled(width as usize, height as usize, SLATE);
    let mut y = GAP;
    for sprite in &rows {
        for frame in 0..sprite.frames.len() {
            let x = GAP + frame as i32 * (sprite.frame_width as i32 * scale + GAP);
            picture.draw(sprite, frame, x, y, scale);
        }
        y += sprite.frame_height as i32 * scale + GAP;
    }
    for (i, glyph) in
        [BoonGlyph::Lightning, BoonGlyph::Thunderhead, BoonGlyph::FrostNova].into_iter().enumerate()
    {
        let x = GAP + i as i32 * (tile + GAP);
        picture.fill(x as usize, y as usize, tile as usize, tile as usize, CARD);
        picture.draw(&icons, glyph as usize, x + 8, y + 8, scale);
    }
    picture
}

/// A cheap deterministic scatter for choosing tile variants.
fn scatter(x: i32, y: i32) -> usize {
    ((x * 7 + y * 13 + (x * y) % 5 + (x ^ y) * 3) & 0xffff) as usize
}

/// Each ground tile as a field of mixed variants, to judge seams.
fn tile_fields(scale: i32) -> Picture {
    use SpriteId::*;
    let tiles = [TileGrass, TileTallGrass, TileFlowers, TileDirt, TileSand, TileWater];
    let (cols, rows, gap) = (6, 4, 8);
    let field = 16 * scale * cols + gap;
    let mut picture =
        Picture::new((field * 3 + gap) as usize, ((16 * scale * rows + gap) * 2 + gap) as usize);
    for (i, id) in tiles.into_iter().enumerate() {
        let sprite = sheet(id);
        let (left, top) = (gap + (i as i32 % 3) * field, gap + (i as i32 / 3) * (16 * scale * rows + gap));
        for ty in 0..rows {
            for tx in 0..cols {
                // Water shows a single animation frame, like the game would.
                let frame = if id == TileWater { 1 } else { scatter(tx, ty) };
                picture.draw(&sprite, frame, left + tx * 16 * scale, top + ty * 16 * scale, scale);
            }
        }
    }
    picture
}

/// A little valley: ground, obstacles, the hero's party, monsters and a dragon.
fn scene(scale: i32) -> Picture {
    use SpriteId::*;
    let (cols, rows) = (22, 13);
    let mut picture = Picture::new((cols * 16 * scale) as usize, (rows * 16 * scale) as usize);
    for ty in 0..rows {
        for tx in 0..cols {
            let pond = (tx - 18) * (tx - 18) + (ty - 10) * (ty - 10);
            let id = if pond <= 5 {
                TileWater
            } else if pond <= 11 {
                TileSand
            } else if ty == 6 || (tx == 9 && ty > 6) {
                TileDirt
            } else if scatter(tx, ty).is_multiple_of(7) {
                TileTallGrass
            } else if scatter(tx, ty) % 11 == 3 {
                TileFlowers
            } else {
                TileGrass
            };
            picture.draw(&sheet(id), scatter(tx, ty), tx * 16 * scale, ty * 16 * scale, scale);
        }
    }
    // Back-to-front so nearer things overlap farther ones.
    let mut actors = vec![
        (Tree, 0, 24, 40),
        (Tree, 1, 56, 34),
        (Tree, 0, 150, 30),
        (Tree, 1, 330, 60),
        (Tree, 0, 20, 150),
        (Tree, 1, 120, 190),
        (Rock, 0, 100, 60),
        (Rock, 1, 210, 150),
        (Ruin, 0, 190, 60),
        (DragonMoss, 0, 270, 90),
        (Slime, 0, 60, 120),
        (Bat, 0, 90, 150),
        (Goblin, 0, 200, 110),
        (Wyrmling, 0, 240, 190),
        (HeroIdle, 0, 130, 108),
        (CompanionFledgling, 0, 112, 100),
        (SlashArc, 1, 150, 114),
        (EmberOrb, 0, 170, 130),
        (Heart, 0, 182, 130),
        (Firebolt, 0, 150, 90),
        (SlingStone, 0, 180, 104),
    ];
    actors.sort_by_key(|&(_, _, _, y)| y);
    for (id, frame, x, y) in actors {
        if !matches!(id, Tree | Rock | Ruin | SlashArc | EmberOrb | Heart | Firebolt | SlingStone) {
            picture.stand(Shadow, 0, x * scale, (y + 2) * scale, scale);
        }
        picture.stand(id, frame, x * scale, y * scale, scale);
    }
    picture
}

/// Every outfit, a row each: from the front, the side and behind, in its own
/// colours and then in each dye.
fn dyes_sheet(scale: i32) -> Picture {
    use SpriteId::*;
    let heroes =
        [HeroIdle, HeroIdleRanger, HeroIdleEmberseer, HeroIdleDuelist, HeroIdleBastion, HeroIdleWyrmcaller];
    let all = [dyes::EMBER, dyes::FROST, dyes::ROYAL, dyes::GILDED, dyes::NIGHT, dyes::JADE, dyes::ROSE];
    let cell = 17 * scale;
    let gap = 6 * scale;
    let sides = [0, 1, 4];
    let width = (all.len() as i32 + 1) * (sides.len() as i32 * cell + gap);
    let mut picture = Picture::new(width as usize, Outfit::ALL.len() * cell as usize);
    for (row, outfit) in Outfit::ALL.into_iter().enumerate() {
        let id = heroes.into_iter().find(|&id| outfit_sheet(id, outfit).is_some()).unwrap();
        for (group, dye) in std::iter::once(None).chain(all.map(Some)).enumerate() {
            let look = match dye {
                Some(dye) => dyed_outfit_sheet(id, outfit, dye),
                None => outfit_sheet(id, outfit),
            }
            .unwrap();
            let per_side = look.frames.len() / FACINGS;
            for (column, side) in sides.into_iter().enumerate() {
                let x = group as i32 * (sides.len() as i32 * cell + gap) + column as i32 * cell;
                picture.draw(&look, side * per_side, x, row as i32 * cell, scale);
            }
        }
    }
    picture
}

/// Every hero in each outfit, a row each, standing: from every side in
/// turn, the frames of the cycle side by side. Compare them for what moves
/// as they breathe.
fn idle_sheet(scale: i32) -> Picture {
    use SpriteId::*;
    let heroes =
        [HeroIdle, HeroIdleRanger, HeroIdleEmberseer, HeroIdleDuelist, HeroIdleBastion, HeroIdleWyrmcaller];
    let looks: Vec<SpriteSheet> = heroes
        .into_iter()
        .flat_map(|id| {
            std::iter::once(sheet(id))
                .chain(Outfit::ALL.into_iter().filter_map(move |outfit| outfit_sheet(id, outfit)))
        })
        .collect();
    let cell = 17 * scale;
    let gap = 6 * scale;
    let frames = looks[0].frames.len() as i32;
    let width = frames * cell + FACINGS as i32 * gap;
    let mut picture = Picture::new(width as usize, looks.len() * cell as usize);
    for (row, look) in looks.iter().enumerate() {
        for frame in 0..frames {
            let side = frame / (frames / FACINGS as i32);
            picture.draw(look, frame as usize, frame * cell + side * gap, row as i32 * cell, scale);
        }
    }
    picture
}

/// Every dragon friend at every age, a row each: from every side, then the
/// frames of one side in turn.
fn friends_sheet(scale: i32) -> Picture {
    use SpriteId::*;
    let friends = [
        [CompanionHatchling, CompanionFledgling, CompanionDrake],
        [VoltaHatchling, VoltaFledgling, VoltaDrake],
        [RimeHatchling, RimeFledgling, RimeDrake],
        [MossbackHatchling, MossbackFledgling, MossbackDrake],
        [UmbraHatchling, UmbraFledgling, UmbraDrake],
        [AurelionHatchling, AurelionFledgling, AurelionDrake],
    ];
    turning_sheet(friends.as_flattened(), scale)
}

/// A row for each figure: its first frame from every side, then all the
/// frames of its south-east side.
fn turning_sheet(ids: &[SpriteId], scale: i32) -> Picture {
    let looks: Vec<SpriteSheet> = ids.iter().map(|&id| sheet(id)).collect();
    let cell = looks.iter().map(|look| look.frame_width as i32 + 1).max().unwrap_or(1) * scale;
    let per = looks[0].frames.len() / FACINGS;
    let mut picture = Picture::new(((FACINGS + per) as i32 * cell) as usize, looks.len() * cell as usize);
    for (row, look) in looks.iter().enumerate() {
        let sides = (0..FACINGS).map(|side| side * per);
        for (column, frame) in sides.chain((0..per).map(|frame| per + frame)).enumerate() {
            picture.draw(look, frame, column as i32 * cell, row as i32 * cell, scale);
        }
    }
    picture
}

fn main() -> std::io::Result<()> {
    use SpriteId::*;
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .expect("usage: preview <out.bmp> [all|actors|friends|elders|brutes|summoners|sentinels|serpents|dragons|camp|forge|world|scene|glyphs|storm|idle]");
    let group = args.next().unwrap_or_else(|| "all".into());
    let wants = |name: &str| group == "all" || group == name;

    let mut picture = Picture::new(1, 0);
    if wants("actors") {
        picture.append(contact_sheet(
            &[
                HeroIdle,
                HeroWalk,
                HeroIdleGreatsword,
                HeroWalkGreatsword,
                HeroIdleSpear,
                HeroWalkSpear,
                HeroIdleRanger,
                HeroWalkRanger,
                HeroIdleRangerCrossbow,
                HeroWalkRangerCrossbow,
                HeroIdleRangerGlaive,
                HeroWalkRangerGlaive,
                HeroIdleEmberseer,
                HeroWalkEmberseer,
                HeroIdleEmberseerTome,
                HeroWalkEmberseerTome,
                HeroIdleEmberseerRod,
                HeroWalkEmberseerRod,
                HeroIdleDuelist,
                HeroWalkDuelist,
                HeroIdleDuelistKatana,
                HeroWalkDuelistKatana,
                HeroIdleDuelistKnives,
                HeroWalkDuelistKnives,
                HeroIdleBastion,
                HeroWalkBastion,
                HeroIdleBastionHammer,
                HeroWalkBastionHammer,
                HeroIdleBastionHalberd,
                HeroWalkBastionHalberd,
                HeroIdleWyrmcaller,
                HeroWalkWyrmcaller,
                HeroIdleWyrmcallerWhistle,
                HeroWalkWyrmcallerWhistle,
                HeroIdleWyrmcallerFlail,
                HeroWalkWyrmcallerFlail,
                HeroStrike,
                HeroStrikeGreatsword,
                HeroStrikeSpear,
                HeroStrikeRanger,
                HeroStrikeRangerCrossbow,
                HeroStrikeRangerGlaive,
                HeroStrikeEmberseer,
                HeroStrikeEmberseerTome,
                HeroStrikeEmberseerRod,
                HeroStrikeDuelist,
                HeroStrikeDuelistKatana,
                HeroStrikeDuelistKnives,
                HeroStrikeBastion,
                HeroStrikeBastionHammer,
                HeroStrikeBastionHalberd,
                HeroStrikeWyrmcaller,
                HeroStrikeWyrmcallerWhistle,
                HeroStrikeWyrmcallerFlail,
                HeroTumbleRanger,
                HeroTumbleRangerCrossbow,
                HeroTumbleRangerGlaive,
                SlashArc,
                ThrustStreak,
                GroundSlam,
                FlameNova,
                FlameCone,
                ShieldBash,
                BulwarkWard,
                HammerQuake,
                HalberdSpin,
                MeteorMark,
                OwnMark,
                ChargeLane,
                IcePillar,
                CompanionHatchling,
                CompanionFledgling,
                CompanionDrake,
                RimeHatchling,
                RimeFledgling,
                RimeDrake,
                VoltaHatchling,
                VoltaFledgling,
                VoltaDrake,
                MossbackHatchling,
                MossbackFledgling,
                MossbackDrake,
                UmbraHatchling,
                UmbraFledgling,
                UmbraDrake,
                AurelionHatchling,
                AurelionFledgling,
                AurelionDrake,
                Slime,
                Bat,
                Goblin,
                Wyrmling,
                FrostSlime,
                IceBat,
                Yeti,
                SnowWolf,
                Scarab,
                MummyArcher,
                DuneScorpion,
                SandWurm,
                SandMound,
                BogToad,
                Leech,
                DrownedKnight,
                Wisp,
                WispFaded,
                MagmaSlime,
                Imp,
                ImpFaded,
                ObsidianGolem,
                AshWraith,
                Boar,
                Drummer,
                IceThrower,
                FrostSprite,
                Vulture,
                BurstBeetle,
                Mosquito,
                Crocodile,
                EmberHound,
                CinderBomb,
            ],
            6,
            1120,
        ));
        picture.append(contact_sheet(
            &[
                Firebolt,
                VenomSpit,
                FrostShard,
                AshFlame,
                SlingStone,
                Arrow,
                Bolt,
                Glaive,
                FireOrb,
                Knife,
                FlailBall,
                ChainLink,
                IceShard,
                Lightning,
                Spore,
                CurseBolt,
                SunBeam,
                ChainArc,
                SkyBolt,
                FrostRing,
                EmberOrb,
                Heart,
                Relic,
                Hearth,
                EmberCoal,
                BeaconCold,
                BeaconLit,
                ShrineStone,
                WarBanner,
                TamgaStone,
                Spark,
                Puff,
                Shadow,
                WhistleNote,
                Glow,
            ],
            6,
            1120,
        ));
    }
    if wants("dragons") {
        picture.append(contact_sheet(
            &[
                DragonMoss,
                DragonFrost,
                DragonAshen,
                DragonFrostTrue,
                YetiChieftain,
                FrostShaman,
                DrownedCaptain,
                BogWitch,
                LeechMother,
                ScorpionQueen,
                TombGuardian,
                TombBeam,
                SandSerpent,
                SandSpit,
                ObsidianColossus,
                LavaCrack,
                ImpLord,
                ImpPortal,
                WraithQueen,
                AshGale,
                DragonAshenTrue,
                LavaFlood,
                SafeRing,
                GoblinKing,
                IceSentinel,
                DuneBreaker,
                ReedWatcher,
                CinderCaller,
            ],
            4,
            1120,
        ));
    }
    if wants("camp") {
        for folk in [
            [
                SmithIdle,
                QuartermasterIdle,
                AlchemistIdle,
                TailorIdle,
                ChroniclerIdle,
                StorytellerIdle,
                KeeperIdle,
            ],
            [
                SmithTalk,
                QuartermasterTalk,
                AlchemistTalk,
                TailorTalk,
                ChroniclerTalk,
                StorytellerTalk,
                KeeperTalk,
            ],
        ] {
            picture.append(turning_sheet(&folk, 4));
        }
        picture.append(contact_sheet(
            &[
                GoblinMerchant,
                GoblinMerchantIdle,
                GoblinMerchantRefuse,
                MerchantWares,
                CampFire,
                CampAnvil,
                CampRack,
                CampCauldron,
                CampVats,
                CampLectern,
                CampRoost,
                CampGate,
                CampBoard,
                CampStairs,
                StatuePlinth,
                StatueCloth,
                HallWall,
                CampPortal,
                CampYurt,
                CampSign,
                CampStall,
                CampHay,
                CampBottles,
                CampTorch,
                CampTorchLit,
            ],
            5,
            1120,
        ));
    }
    if wants("forge") {
        picture.append(contact_sheet(
            &[ForgeNodes, ForgeStones, ForgeRims, ForgeHalo, ForgeEmblems],
            4,
            2000,
        ));
    }
    if wants("world") {
        picture.append(contact_sheet(
            &[TileGrass, TileTallGrass, TileFlowers, TileDirt, TileSand, TileWater, Tree, Rock, Ruin],
            4,
            1120,
        ));
        picture.append(contact_sheet(
            &[
                TileSnow,
                TileSnowReeds,
                TileSnowBlooms,
                TileFrozenEarth,
                TileSnowShore,
                TileIce,
                SnowPine,
                SnowRock,
                SnowRuin,
            ],
            4,
            1120,
        ));
        picture.append(contact_sheet(
            &[
                TileDune,
                TileDuneScrub,
                TileDuneBlooms,
                TileHardpan,
                TileOasisShore,
                TileOasis,
                Cactus,
                SandRock,
                BleachedBones,
            ],
            4,
            1120,
        ));
        picture.append(contact_sheet(
            &[
                TileBog,
                TileMarshReeds,
                TileMarshMist,
                TileMud,
                TileMarshShore,
                TileDarkWater,
                DrownedTree,
                MarshRock,
                SunkenRuin,
            ],
            4,
            1120,
        ));
        picture.append(contact_sheet(
            &[
                TileBasalt,
                TileCinderScrub,
                TileAshfall,
                TileScorched,
                TileMoltenBank,
                TileLava,
                CharredTree,
                BasaltRock,
                AshenRuin,
            ],
            4,
            1120,
        ));
        picture.append(tile_fields(3));
    }
    if wants("scene") {
        picture.append(scene(3));
    }
    if wants("glyphs") {
        picture.append(boon_cards(4));
        picture.append(contact_sheet(&[FirePatch, MossPatch, SlashWave], 6, 1120));
        picture.append(contact_sheet(&[PadRing, PadKnob, PadGlyphs, GearGlyphs, GearIcons], 5, 1120));
    }
    // Asked for by name: large, and the same looks as the idle sheet.
    if group == "dyes" {
        picture.append(dyes_sheet(4));
    }
    if group == "idle" {
        picture.append(idle_sheet(4));
    }
    if group == "friends" {
        picture.append(friends_sheet(5));
    }
    if group == "elders" {
        let elders = [DragonMoss, DragonFrost, DragonAshen, DragonFrostTrue, DragonAshenTrue];
        picture.append(turning_sheet(&elders, 3));
    }
    if group == "brutes" {
        let brutes = [YetiChieftain, DrownedCaptain, ScorpionQueen, ObsidianColossus, DuneBreaker];
        picture.append(turning_sheet(&brutes, 5));
    }
    if group == "summoners" {
        let summoners = [FrostShaman, BogWitch, LeechMother, ImpLord, GoblinKing, CinderCaller];
        picture.append(turning_sheet(&summoners, 5));
    }
    if group == "sentinels" {
        picture.append(turning_sheet(&[TombGuardian, WraithQueen, IceSentinel, ReedWatcher], 4));
    }
    if group == "serpents" {
        picture.append(turning_sheet(&[SandSerpent], 4));
        picture.append(turning_sheet(&[Hydra], 4));
        picture.append(turning_sheet(&[HydraHead], 8));
        picture.append(contact_sheet(&[HydraStump, HydraScar, SandMound], 6, 1120));
    }
    if wants("storm") {
        picture.append(storm_sheet(6));
    }
    picture.write_bmp(&path)
}
