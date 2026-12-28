//! Adapter from the engine-free pixel art crate to GPU sprites, plus a
//! minimal frame animator.

use emberbound_domain::math;
use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use emberbound_domain::bestiary::{BossKind, Foe, MonsterKind};
use emberbound_domain::companion::GrowthStage;
use emberbound_domain::profile::DragonId;
use emberbound_domain::roster::WeaponId;
use emberbound_pixelart::{self as pixelart, SpriteId};
use wgpu_types::{Extent3d, TextureDimension, TextureFormat};

/// How a lesser monster looks.
pub fn monster_sprite(kind: MonsterKind) -> SpriteId {
    match kind {
        MonsterKind::Slime => SpriteId::Slime,
        MonsterKind::Bat => SpriteId::Bat,
        MonsterKind::Goblin => SpriteId::Goblin,
        MonsterKind::Wyrmling => SpriteId::Wyrmling,
        MonsterKind::FrostSlime => SpriteId::FrostSlime,
        MonsterKind::IceBat => SpriteId::IceBat,
        MonsterKind::Yeti => SpriteId::Yeti,
        MonsterKind::SnowWolf => SpriteId::SnowWolf,
        MonsterKind::Scarab => SpriteId::Scarab,
        MonsterKind::MummyArcher => SpriteId::MummyArcher,
        MonsterKind::DuneScorpion => SpriteId::DuneScorpion,
        MonsterKind::SandWurm => SpriteId::SandWurm,
        MonsterKind::BogToad => SpriteId::BogToad,
        MonsterKind::Leech => SpriteId::Leech,
        MonsterKind::DrownedKnight => SpriteId::DrownedKnight,
        MonsterKind::Wisp => SpriteId::Wisp,
        MonsterKind::MagmaSlime => SpriteId::MagmaSlime,
        MonsterKind::Imp => SpriteId::Imp,
        MonsterKind::ObsidianGolem => SpriteId::ObsidianGolem,
        MonsterKind::AshWraith => SpriteId::AshWraith,
        MonsterKind::Boar => SpriteId::Boar,
        MonsterKind::Drummer => SpriteId::Drummer,
        MonsterKind::IceThrower => SpriteId::IceThrower,
        MonsterKind::FrostSprite => SpriteId::FrostSprite,
        MonsterKind::Vulture => SpriteId::Vulture,
        MonsterKind::BurstBeetle => SpriteId::BurstBeetle,
        MonsterKind::Mosquito => SpriteId::Mosquito,
        MonsterKind::Crocodile => SpriteId::Crocodile,
        MonsterKind::EmberHound => SpriteId::EmberHound,
        MonsterKind::CinderBomb => SpriteId::CinderBomb,
    }
}

/// How a boss looks, out in the open.
pub fn boss_sprite(kind: BossKind) -> SpriteId {
    match kind {
        BossKind::MossWyrm => SpriteId::DragonMoss,
        BossKind::FrostDrake => SpriteId::DragonFrost,
        BossKind::AshenTyrant => SpriteId::DragonAshen,
        BossKind::YetiChieftain => SpriteId::YetiChieftain,
        BossKind::FrostShaman => SpriteId::FrostShaman,
        BossKind::FrostDrakeTrue => SpriteId::DragonFrostTrue,
        BossKind::DrownedCaptain => SpriteId::DrownedCaptain,
        BossKind::BogWitch => SpriteId::BogWitch,
        BossKind::LeechMother => SpriteId::LeechMother,
        BossKind::Hydra => SpriteId::Hydra,
        BossKind::ScorpionQueen => SpriteId::ScorpionQueen,
        BossKind::TombGuardian => SpriteId::TombGuardian,
        BossKind::SandSerpent => SpriteId::SandSerpent,
        BossKind::ObsidianColossus => SpriteId::ObsidianColossus,
        BossKind::ImpLord => SpriteId::ImpLord,
        BossKind::WraithQueen => SpriteId::WraithQueen,
        BossKind::AshenTyrantTrue => SpriteId::DragonAshenTrue,
        // The encore's own (#359), each drawn at the build of the boss
        // whose pattern it shares (#348).
        BossKind::GoblinKing => SpriteId::GoblinKing,
        BossKind::IceSentinel => SpriteId::IceSentinel,
        BossKind::DuneBreaker => SpriteId::DuneBreaker,
        BossKind::ReedWatcher => SpriteId::ReedWatcher,
        BossKind::CinderCaller => SpriteId::CinderCaller,
    }
}

/// How `foe` looks, as its statue in the undercity shows it (#549).
pub fn foe_sprite(foe: Foe) -> SpriteId {
    match foe {
        Foe::Monster(kind) => monster_sprite(kind),
        Foe::Boss(kind) => boss_sprite(kind),
    }
}

/// The hero's idle or walk cycle, holding `weapon`. Weapons without a sprite
/// of their own yet show the sword.
pub fn hero_cycle(weapon: WeaponId, walking: bool) -> SpriteId {
    match (weapon, walking) {
        (WeaponId::Greatsword, false) => SpriteId::HeroIdleGreatsword,
        (WeaponId::Greatsword, true) => SpriteId::HeroWalkGreatsword,
        (WeaponId::Spear, false) => SpriteId::HeroIdleSpear,
        (WeaponId::Spear, true) => SpriteId::HeroWalkSpear,
        (WeaponId::Longbow, false) => SpriteId::HeroIdleRanger,
        (WeaponId::Longbow, true) => SpriteId::HeroWalkRanger,
        (WeaponId::Crossbow, false) => SpriteId::HeroIdleRangerCrossbow,
        (WeaponId::Crossbow, true) => SpriteId::HeroWalkRangerCrossbow,
        (WeaponId::Glaive, false) => SpriteId::HeroIdleRangerGlaive,
        (WeaponId::Glaive, true) => SpriteId::HeroWalkRangerGlaive,
        (WeaponId::EmberStaff, false) => SpriteId::HeroIdleEmberseer,
        (WeaponId::EmberStaff, true) => SpriteId::HeroWalkEmberseer,
        (WeaponId::FlameTome, false) => SpriteId::HeroIdleEmberseerTome,
        (WeaponId::FlameTome, true) => SpriteId::HeroWalkEmberseerTome,
        (WeaponId::MeteorRod, false) => SpriteId::HeroIdleEmberseerRod,
        (WeaponId::MeteorRod, true) => SpriteId::HeroWalkEmberseerRod,
        (WeaponId::TwinDaggers, false) => SpriteId::HeroIdleDuelist,
        (WeaponId::TwinDaggers, true) => SpriteId::HeroWalkDuelist,
        (WeaponId::Katana, false) => SpriteId::HeroIdleDuelistKatana,
        (WeaponId::Katana, true) => SpriteId::HeroWalkDuelistKatana,
        (WeaponId::ThrowingKnives, false) => SpriteId::HeroIdleDuelistKnives,
        (WeaponId::ThrowingKnives, true) => SpriteId::HeroWalkDuelistKnives,
        (WeaponId::ShieldMace, false) => SpriteId::HeroIdleBastion,
        (WeaponId::ShieldMace, true) => SpriteId::HeroWalkBastion,
        (WeaponId::Warhammer, false) => SpriteId::HeroIdleBastionHammer,
        (WeaponId::Warhammer, true) => SpriteId::HeroWalkBastionHammer,
        (WeaponId::Halberd, false) => SpriteId::HeroIdleBastionHalberd,
        (WeaponId::Halberd, true) => SpriteId::HeroWalkBastionHalberd,
        (WeaponId::BoneStaff, false) => SpriteId::HeroIdleWyrmcaller,
        (WeaponId::BoneStaff, true) => SpriteId::HeroWalkWyrmcaller,
        (WeaponId::DragonWhistle, false) => SpriteId::HeroIdleWyrmcallerWhistle,
        (WeaponId::DragonWhistle, true) => SpriteId::HeroWalkWyrmcallerWhistle,
        (WeaponId::ChainFlail, false) => SpriteId::HeroIdleWyrmcallerFlail,
        (WeaponId::ChainFlail, true) => SpriteId::HeroWalkWyrmcallerFlail,
        (_, false) => SpriteId::HeroIdle,
        (_, true) => SpriteId::HeroWalk,
    }
}

/// The hero's strike pose with `weapon`, held for a moment after each blow:
/// the strike of the look [`hero_cycle`] shows for that weapon.
pub fn hero_strike(weapon: WeaponId) -> SpriteId {
    match hero_cycle(weapon, false) {
        SpriteId::HeroIdleGreatsword => SpriteId::HeroStrikeGreatsword,
        SpriteId::HeroIdleSpear => SpriteId::HeroStrikeSpear,
        SpriteId::HeroIdleRanger => SpriteId::HeroStrikeRanger,
        SpriteId::HeroIdleRangerCrossbow => SpriteId::HeroStrikeRangerCrossbow,
        SpriteId::HeroIdleRangerGlaive => SpriteId::HeroStrikeRangerGlaive,
        SpriteId::HeroIdleEmberseer => SpriteId::HeroStrikeEmberseer,
        SpriteId::HeroIdleEmberseerTome => SpriteId::HeroStrikeEmberseerTome,
        SpriteId::HeroIdleEmberseerRod => SpriteId::HeroStrikeEmberseerRod,
        SpriteId::HeroIdleDuelist => SpriteId::HeroStrikeDuelist,
        SpriteId::HeroIdleDuelistKatana => SpriteId::HeroStrikeDuelistKatana,
        SpriteId::HeroIdleDuelistKnives => SpriteId::HeroStrikeDuelistKnives,
        SpriteId::HeroIdleBastion => SpriteId::HeroStrikeBastion,
        SpriteId::HeroIdleBastionHammer => SpriteId::HeroStrikeBastionHammer,
        SpriteId::HeroIdleBastionHalberd => SpriteId::HeroStrikeBastionHalberd,
        SpriteId::HeroIdleWyrmcaller => SpriteId::HeroStrikeWyrmcaller,
        SpriteId::HeroIdleWyrmcallerWhistle => SpriteId::HeroStrikeWyrmcallerWhistle,
        SpriteId::HeroIdleWyrmcallerFlail => SpriteId::HeroStrikeWyrmcallerFlail,
        _ => SpriteId::HeroStrike,
    }
}

/// The hero's deeds with `weapon` ([`pixelart::Deed`]: a dash, a flinch, a
/// fall), of the look [`hero_cycle`] shows for that weapon.
pub fn hero_deeds(weapon: WeaponId) -> SpriteId {
    match hero_cycle(weapon, false) {
        SpriteId::HeroIdleGreatsword => SpriteId::HeroDeedGreatsword,
        SpriteId::HeroIdleSpear => SpriteId::HeroDeedSpear,
        SpriteId::HeroIdleRanger => SpriteId::HeroDeedRanger,
        SpriteId::HeroIdleRangerCrossbow => SpriteId::HeroDeedRangerCrossbow,
        SpriteId::HeroIdleRangerGlaive => SpriteId::HeroDeedRangerGlaive,
        SpriteId::HeroIdleEmberseer => SpriteId::HeroDeedEmberseer,
        SpriteId::HeroIdleEmberseerTome => SpriteId::HeroDeedEmberseerTome,
        SpriteId::HeroIdleEmberseerRod => SpriteId::HeroDeedEmberseerRod,
        SpriteId::HeroIdleDuelist => SpriteId::HeroDeedDuelist,
        SpriteId::HeroIdleDuelistKatana => SpriteId::HeroDeedDuelistKatana,
        SpriteId::HeroIdleDuelistKnives => SpriteId::HeroDeedDuelistKnives,
        SpriteId::HeroIdleBastion => SpriteId::HeroDeedBastion,
        SpriteId::HeroIdleBastionHammer => SpriteId::HeroDeedBastionHammer,
        SpriteId::HeroIdleBastionHalberd => SpriteId::HeroDeedBastionHalberd,
        SpriteId::HeroIdleWyrmcaller => SpriteId::HeroDeedWyrmcaller,
        SpriteId::HeroIdleWyrmcallerWhistle => SpriteId::HeroDeedWyrmcallerWhistle,
        SpriteId::HeroIdleWyrmcallerFlail => SpriteId::HeroDeedWyrmcallerFlail,
        _ => SpriteId::HeroDeed,
    }
}

/// The hero tumbling through a Volley Roll with `weapon`, if their look
/// tumbles (the Ranger's three looks).
pub fn hero_tumble(weapon: WeaponId) -> Option<SpriteId> {
    match hero_cycle(weapon, false) {
        SpriteId::HeroIdleRanger => Some(SpriteId::HeroTumbleRanger),
        SpriteId::HeroIdleRangerCrossbow => Some(SpriteId::HeroTumbleRangerCrossbow),
        SpriteId::HeroIdleRangerGlaive => Some(SpriteId::HeroTumbleRangerGlaive),
        _ => None,
    }
}

/// The dragon friend `dragon` at growth `stage`. Dragons without a look of
/// their own yet show Cinder's.
pub fn companion_sprite(dragon: DragonId, stage: GrowthStage) -> SpriteId {
    match (dragon, stage) {
        (DragonId::Rime, GrowthStage::Hatchling) => SpriteId::RimeHatchling,
        (DragonId::Rime, GrowthStage::Fledgling) => SpriteId::RimeFledgling,
        (DragonId::Rime, GrowthStage::Drake) => SpriteId::RimeDrake,
        (DragonId::Volta, GrowthStage::Hatchling) => SpriteId::VoltaHatchling,
        (DragonId::Volta, GrowthStage::Fledgling) => SpriteId::VoltaFledgling,
        (DragonId::Volta, GrowthStage::Drake) => SpriteId::VoltaDrake,
        (DragonId::Mossback, GrowthStage::Hatchling) => SpriteId::MossbackHatchling,
        (DragonId::Mossback, GrowthStage::Fledgling) => SpriteId::MossbackFledgling,
        (DragonId::Mossback, GrowthStage::Drake) => SpriteId::MossbackDrake,
        (DragonId::Umbra, GrowthStage::Hatchling) => SpriteId::UmbraHatchling,
        (DragonId::Umbra, GrowthStage::Fledgling) => SpriteId::UmbraFledgling,
        (DragonId::Umbra, GrowthStage::Drake) => SpriteId::UmbraDrake,
        (DragonId::Aurelion, GrowthStage::Hatchling) => SpriteId::AurelionHatchling,
        (DragonId::Aurelion, GrowthStage::Fledgling) => SpriteId::AurelionFledgling,
        (DragonId::Aurelion, GrowthStage::Drake) => SpriteId::AurelionDrake,
        (_, GrowthStage::Hatchling) => SpriteId::CompanionHatchling,
        (_, GrowthStage::Fledgling) => SpriteId::CompanionFledgling,
        (_, GrowthStage::Drake) => SpriteId::CompanionDrake,
    }
}

/// What `dragon` breathes at the horde: Cinder's fire bolts unless it has
/// a breath of its own.
pub fn breath_sprite(dragon: DragonId) -> SpriteId {
    match dragon {
        DragonId::Rime => SpriteId::IceShard,
        DragonId::Volta => SpriteId::Lightning,
        DragonId::Mossback => SpriteId::Spore,
        DragonId::Umbra => SpriteId::CurseBolt,
        DragonId::Aurelion => SpriteId::SunBeam,
        _ => SpriteId::Firebolt,
    }
}

/// The facing (one of [`pixelart::FACINGS`]: south, south-east, east,
/// north-east, north, north-west, west, south-west) nearest `screen`, a
/// direction on the screen with y up: south is toward the camera.
pub fn facing_toward(screen: Vec2) -> usize {
    let eighths = (math::atan2(screen.x, -screen.y) / std::f32::consts::FRAC_PI_4).round() as i32;
    eighths.rem_euclid(pixelart::FACINGS as i32) as usize
}

/// The way a figure drawn from every side looks on the screen, turning there
/// through the facings between rather than at a jump. Looks only.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Heading {
    /// Radians round the screen from south, as [`facing_toward`] goes.
    angle: f32,
    facing: usize,
    /// Whether it has looked anywhere yet: the first look is no turn.
    set: bool,
}

impl Heading {
    /// How quickly it turns: the share of the way left it goes in a second,
    /// as a rate.
    const RATE: f32 = 11.0;
    /// How far past the border between two facings (radians) it turns before
    /// the other one shows, so it never flickers between them.
    const HOLD: f32 = 0.12;

    /// The facing it shows now.
    pub fn facing(&self) -> usize {
        self.facing
    }

    /// Turns toward `screen`, a direction on the screen with y up, for `dt`
    /// seconds, and returns the facing to show. With nowhere to look it
    /// stays as it is.
    pub fn turn(&mut self, screen: Vec2, dt: f32) -> usize {
        use std::f32::consts::{FRAC_PI_4, FRAC_PI_8, PI, TAU};
        if screen.length_squared() < 1e-6 {
            return self.facing;
        }
        let around = |angle: f32| (angle + PI).rem_euclid(TAU) - PI;
        let wanted = math::atan2(screen.x, -screen.y);
        if !self.set {
            *self = Self { angle: wanted, facing: facing_toward(screen), set: true };
            return self.facing;
        }
        let share = 1.0 - math::exp(-Self::RATE * dt);
        self.angle = around(self.angle + around(wanted - self.angle) * share);
        let off = around(self.angle - self.facing as f32 * FRAC_PI_4);
        if off.abs() > FRAC_PI_8 + Self::HOLD {
            self.facing =
                ((self.angle / FRAC_PI_4).round() as i32).rem_euclid(pixelart::FACINGS as i32) as usize;
        }
        self.facing
    }
}

struct Entry {
    /// CPU copy of the frames, for baking sprites into bigger images.
    sheet: pixelart::SpriteSheet,
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
    frames: usize,
    /// How many facings it is drawn in ([`pixelart::facings`]).
    facings: usize,
    /// How many frames of a facing go round ([`pixelart::cycle`]).
    cycle: usize,
    /// The pace it keeps ([`pixelart::breath_fps`]).
    fps: Option<f32>,
    size: Vec2,
    /// How many times the sprite was redrawn in another dye
    /// ([`SpriteLibrary::redye`]), so views that built from its pixels
    /// know to build again.
    revision: u32,
}

/// Every sprite of the game, uploaded and ready to spawn. In an app with no
/// image assets (a headless app) the frames are kept but nothing is
/// uploaded: sprites spawn with empty handles and are never drawn, so
/// gameplay can spawn what it needs without a renderer.
#[derive(Resource)]
pub struct SpriteLibrary {
    entries: HashMap<SpriteId, Entry>,
}

impl SpriteLibrary {
    fn entry(&self, id: SpriteId) -> &Entry {
        &self.entries[&id]
    }

    /// A `Sprite` showing the first frame of `id`.
    pub fn sprite(&self, id: SpriteId) -> Sprite {
        self.sprite_frame(id, 0)
    }

    /// A `Sprite` showing a specific frame (wraps around).
    pub fn sprite_frame(&self, id: SpriteId, frame: usize) -> Sprite {
        let entry = self.entry(id);
        Sprite::from_atlas_image(
            entry.image.clone(),
            TextureAtlas { layout: entry.layout.clone(), index: frame % entry.frames },
        )
    }

    /// A looping animated sprite: spawn both components together.
    pub fn animated(&self, id: SpriteId, fps: f32) -> (Sprite, SpriteAnim) {
        (self.sprite(id), SpriteAnim { fps: self.fps(id), ..SpriteAnim::looping(self.cycle(id), fps) })
    }

    /// A sprite that plays once and then despawns its entity.
    pub fn one_shot(&self, id: SpriteId, fps: f32) -> (Sprite, SpriteAnim) {
        (self.sprite(id), SpriteAnim::once(self.frames(id), fps))
    }

    /// Switches an existing animated sprite to another sheet, keeping flips,
    /// colour and timing. Does nothing if it already shows `id`.
    pub fn switch(&self, sprite: &mut Sprite, anim: &mut SpriteAnim, id: SpriteId) {
        let entry = self.entry(id);
        if sprite.image == entry.image {
            return;
        }
        sprite.image = entry.image.clone();
        sprite.texture_atlas = Some(TextureAtlas { layout: entry.layout.clone(), index: 0 });
        anim.frames = entry.cycle;
        anim.first = 0;
        anim.held = false;
        anim.fps = entry.fps;
    }

    /// How many facings `id` is drawn in: [`pixelart::FACINGS`] for a
    /// figure drawn from every side, else 1.
    pub fn facings(&self, id: SpriteId) -> usize {
        self.entry(id).facings
    }

    /// How many frames of `id` go round as it moves: those of one facing,
    /// less any it holds for a deed ([`pixelart::cycle`]).
    pub fn cycle(&self, id: SpriteId) -> usize {
        self.entry(id).cycle
    }

    /// Turns an animated sprite showing `id` to `facing` (one of
    /// [`pixelart::FACINGS`], see [`facing_toward`]), keeping its place in
    /// the cycle, or putting it at `phase` of the facing's frames if given (past
    /// the cycle: a deed's, such as a dragon's breath). Does nothing for a
    /// sprite drawn in one facing.
    pub fn face(
        &self,
        sprite: &mut Sprite,
        anim: &mut SpriteAnim,
        id: SpriteId,
        facing: usize,
        phase: Option<usize>,
    ) {
        let entry = self.entry(id);
        if entry.facings <= 1 {
            return;
        }
        let per = (entry.frames / entry.facings).max(1);
        let Some(atlas) = sprite.texture_atlas.as_mut() else { return };
        anim.held = phase.is_some();
        let phase =
            phase.unwrap_or_else(|| atlas.index.saturating_sub(anim.first) % entry.cycle).min(per - 1);
        anim.frames = entry.cycle;
        anim.first = (facing % entry.facings) * per;
        atlas.index = anim.first + phase;
    }

    /// The pace `id` keeps whoever shows it, if it has one of its own
    /// ([`pixelart::breath_fps`]).
    pub fn fps(&self, id: SpriteId) -> Option<f32> {
        self.entry(id).fps
    }

    pub fn frames(&self, id: SpriteId) -> usize {
        self.entry(id).frames
    }

    /// Size of one frame in pixels (= world units).
    pub fn size(&self, id: SpriteId) -> Vec2 {
        self.entry(id).size
    }

    /// Size of the body in one frame, without the room round it for wings
    /// ([`pixelart::margin`]): what a layout goes by.
    pub fn body(&self, id: SpriteId) -> Vec2 {
        self.size(id) - Vec2::splat(self.margin(id) * 2.0)
    }

    /// The room on each side of the body ([`Self::body`]).
    pub fn margin(&self, id: SpriteId) -> f32 {
        pixelart::margin(id) as f32
    }

    /// The whole strip image, e.g. for UI `ImageNode`s (see [`Self::layout`]).
    pub fn image(&self, id: SpriteId) -> Handle<Image> {
        self.entry(id).image.clone()
    }

    pub fn layout(&self, id: SpriteId) -> Handle<TextureAtlasLayout> {
        self.entry(id).layout.clone()
    }

    /// How many times `id` was redrawn in another dye: views that build
    /// from [`Self::pixels`] build again when it changes.
    pub fn revision(&self, id: SpriteId) -> u32 {
        self.entry(id).revision
    }

    /// Redraws hero sprite `id` in `outfit` (a skin) or its own look, the
    /// cloth in `dye` (light, deep) or its own colours, in place: everything showing it shows the new look.
    /// Without image assets (a headless app) only the pixels change.
    pub fn redye(
        &mut self,
        id: SpriteId,
        outfit: Option<pixelart::Outfit>,
        dye: Option<[pixelart::Rgba; 2]>,
        images: Option<&mut Assets<Image>>,
    ) {
        let sheet = crate::look_sheet(id, outfit, dye);
        let Some(entry) = self.entries.get_mut(&id) else { return };
        if let Some(images) = images
            && let Some(mut image) = images.get_mut(&entry.image)
        {
            *image = frames_image(&sheet);
        }
        entry.sheet = sheet;
        entry.revision = entry.revision.wrapping_add(1);
    }

    /// RGBA8 pixels of one frame (wraps around), row-major from the top
    /// row, [`Self::size`] large. For baking many static sprites into one
    /// image instead of spawning thousands of entities.
    pub fn pixels(&self, id: SpriteId, frame: usize) -> &[u8] {
        let frames = &self.entry(id).sheet.frames;
        &frames[frame % frames.len()]
    }
}

/// Steps through the frames of an atlas sprite.
#[derive(Component, Debug, Clone)]
pub struct SpriteAnim {
    /// The frames of the cycle: for a sprite drawn in several facings,
    /// those of one facing.
    pub frames: usize,
    /// The first frame of the cycle: where the facing shown starts.
    pub first: usize,
    /// Whether it stays on its frame: a deed's, held until
    /// [`SpriteLibrary::face`] is given none.
    pub held: bool,
    pub timer: Timer,
    /// The sheet's own pace in frames a second, kept instead of the timer's
    /// ([`SpriteLibrary::fps`]).
    pub fps: Option<f32>,
    /// Despawn the entity after the last frame instead of looping.
    pub despawn_when_done: bool,
}

impl SpriteAnim {
    pub fn looping(frames: usize, fps: f32) -> Self {
        Self {
            frames,
            first: 0,
            held: false,
            timer: Timer::from_seconds(1.0 / fps.max(0.1), TimerMode::Repeating),
            fps: None,
            despawn_when_done: false,
        }
    }

    pub fn once(frames: usize, fps: f32) -> Self {
        Self { despawn_when_done: true, ..Self::looping(frames, fps) }
    }
}

/// Steps every [`SpriteAnim`] through its frames. Systems that switch an
/// actor's sheet run before it, so the new sheet starts on this frame.
pub fn animate_sprites(
    time: Res<Time>,
    mut commands: Commands,
    mut sprites: Query<(Entity, &mut Sprite, &mut SpriteAnim)>,
) {
    for (entity, mut sprite, mut anim) in &mut sprites {
        if anim.held {
            continue;
        }
        // At a pace of its own, the timer runs that much slower or quicker.
        let rate = anim.fps.map_or(1.0, |fps| fps * anim.timer.duration().as_secs_f32());
        if !anim.timer.tick(time.delta().mul_f32(rate)).just_finished() {
            continue;
        }
        let Some(atlas) = sprite.texture_atlas.as_mut() else { continue };
        if atlas.index + 1 < anim.first + anim.frames {
            atlas.index += 1;
        } else if anim.despawn_when_done {
            commands.entity(entity).try_despawn();
        } else {
            atlas.index = anim.first;
        }
    }
}

/// The first frame of `sheet` alone, as an image for the GPU: a still
/// of a look that isn't in the library, such as a skin not worn.
pub fn first_frame_image(sheet: &pixelart::SpriteSheet) -> Image {
    let first = pixelart::SpriteSheet {
        frame_width: sheet.frame_width,
        frame_height: sheet.frame_height,
        frames: sheet.frames.iter().take(1).cloned().collect(),
    };
    frames_image(&first)
}

/// A whole sheet as a UI image and its atlas, one cell a frame: for showing
/// a look no sprite wears yet, such as a skin previewed before it is worn.
pub fn sheet_image(sheet: &pixelart::SpriteSheet) -> (Image, TextureAtlasLayout) {
    let layout = frames_layout(sheet);
    (frames_image(sheet), layout)
}

/// Where each frame lies in [`frames_image`]. A sheet's last row may end
/// early: its empty cells are left out.
fn frames_layout(sheet: &pixelart::SpriteSheet) -> TextureAtlasLayout {
    let (columns, rows) = sheet.grid();
    let frame = UVec2::new(sheet.frame_width, sheet.frame_height);
    let mut layout = TextureAtlasLayout::from_grid(frame, columns, rows, None, None);
    layout.textures.truncate(sheet.frames.len());
    layout
}

/// A sheet's frames as an image for the GPU ([`pixelart::SpriteSheet::to_image`]).
fn frames_image(sheet: &pixelart::SpriteSheet) -> Image {
    let (width, height, pixels) = sheet.to_image();
    Image::new(
        Extent3d { width, height, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

pub(crate) fn build_library(world: &mut World) -> SpriteLibrary {
    let mut entries = HashMap::new();
    for id in SpriteId::ALL {
        let sheet = pixelart::sheet(id);
        let image = frames_image(&sheet);
        let layout = frames_layout(&sheet);
        let entry = Entry {
            image: world
                .get_resource_mut::<Assets<Image>>()
                .map(|mut images| images.add(image))
                .unwrap_or_default(),
            layout: world
                .get_resource_mut::<Assets<TextureAtlasLayout>>()
                .map(|mut layouts| layouts.add(layout))
                .unwrap_or_default(),
            frames: sheet.frames.len(),
            facings: pixelart::facings(id),
            cycle: pixelart::cycle(id, sheet.frames.len()),
            fps: pixelart::breath_fps(id),
            size: Vec2::new(sheet.frame_width as f32, sheet.frame_height as f32),
            sheet,
            revision: 0,
        };
        entries.insert(id, entry);
    }
    SpriteLibrary { entries }
}

/// Bevy draws each `Sprite` as a `Mesh2d` on a shared unit quad whose
/// vertices are compressed: positions and texture coordinates are packed
/// and unpacked in the shader. On Adreno GPUs under WebGL2 (Galaxy S25,
/// #47) every sprite then samples a single texel and comes out as one flat
/// colour, while the uncompressed ground quads render fine. This swaps in
/// a plain (uncompressed) unit quad of the same shape for every sprite.
/// The quad is made on first use, so apps without a renderer never need
/// mesh assets.
fn use_plain_sprite_quad(
    insert: On<Insert<Mesh2d>>,
    sprites: Query<&Mesh2d, With<Sprite>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut quad: Local<Option<Handle<Mesh>>>,
    mut commands: Commands,
) {
    let Ok(mesh) = sprites.get(insert.entity) else { return };
    let quad = quad.get_or_insert_with(|| {
        // Same shape as Bevy's own sprite quad, minus the compression.
        meshes.add(Mesh::from(Rectangle::from_size(Vec2::ONE)).with_removed_attribute(Mesh::ATTRIBUTE_NORMAL))
    });
    // Ignores our own insert, so this never loops.
    if mesh.0 != *quad {
        commands.entity(insert.entity).insert(Mesh2d(quad.clone()));
    }
}

pub(crate) fn register(app: &mut App) {
    // Built eagerly so the library exists before any schedule runs.
    let library = build_library(app.world_mut());
    app.insert_resource(library).add_observer(use_plain_sprite_quad).add_systems(Update, animate_sprites);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_turns_through_the_facings_between() {
        let mut heading = Heading::default();
        assert_eq!(heading.turn(Vec2::X, 1.0 / 60.0), 2, "the first look is no turn");
        let mut shown = vec![2];
        for _ in 0..120 {
            let facing = heading.turn(Vec2::new(-1.0, 0.1), 1.0 / 60.0);
            if shown.last() != Some(&facing) {
                shown.push(facing);
            }
        }
        assert!(shown == [2, 3, 4, 5, 6] || shown == [2, 1, 0, 7, 6], "{shown:?}");
        assert_eq!(heading.turn(Vec2::ZERO, 1.0), 6, "nowhere to look: it stays");
    }

    /// A look wavering about the border between two facings shows only one.
    #[test]
    fn a_heading_does_not_flicker_between_two_facings() {
        let mut heading = Heading::default();
        let border = |by: f32| {
            let angle = std::f32::consts::FRAC_PI_8 + by;
            Vec2::new(math::sin(angle), -math::cos(angle))
        };
        let first = heading.turn(border(-0.05), 0.1);
        for step in 0..40 {
            let by = if step % 2 == 0 { 0.08 } else { -0.08 };
            assert_eq!(heading.turn(border(by), 0.1), first);
        }
    }

    #[test]
    fn facings_go_round_the_screen_from_the_camera() {
        let at = |degrees: f32| {
            let r = degrees.to_radians();
            facing_toward(Vec2::new(math::sin(r), -math::cos(r)))
        };
        // South (toward the camera), then round through east, north, west.
        for (i, degrees) in [0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0].into_iter().enumerate() {
            assert_eq!(at(degrees), i, "{degrees}");
            assert_eq!(at(degrees + 20.0), i, "{degrees} + 20");
            assert_eq!(at(degrees - 20.0), i, "{degrees} - 20");
        }
        assert_eq!(facing_toward(Vec2::NEG_Y), 0);
        assert_eq!(facing_toward(Vec2::X), 2);
        assert_eq!(facing_toward(Vec2::Y), 4);
        assert_eq!(facing_toward(Vec2::NEG_X), 6);
    }

    #[test]
    fn the_hero_holds_the_weapon_picked() {
        assert_eq!(hero_cycle(WeaponId::Longsword, false), SpriteId::HeroIdle);
        assert_eq!(hero_cycle(WeaponId::Greatsword, true), SpriteId::HeroWalkGreatsword);
        assert_eq!(hero_cycle(WeaponId::Spear, false), SpriteId::HeroIdleSpear);
        assert_eq!(hero_cycle(WeaponId::Longbow, true), SpriteId::HeroWalkRanger);
        assert_eq!(hero_cycle(WeaponId::Crossbow, false), SpriteId::HeroIdleRangerCrossbow);
        assert_eq!(hero_cycle(WeaponId::Glaive, true), SpriteId::HeroWalkRangerGlaive);
        assert_eq!(hero_cycle(WeaponId::EmberStaff, false), SpriteId::HeroIdleEmberseer);
        assert_eq!(hero_cycle(WeaponId::TwinDaggers, true), SpriteId::HeroWalkDuelist);
        assert_eq!(hero_cycle(WeaponId::FlameTome, true), SpriteId::HeroWalkEmberseerTome);
        assert_eq!(hero_cycle(WeaponId::MeteorRod, false), SpriteId::HeroIdleEmberseerRod);
        assert_eq!(hero_cycle(WeaponId::ShieldMace, true), SpriteId::HeroWalkBastion);
        assert_eq!(hero_cycle(WeaponId::Warhammer, false), SpriteId::HeroIdleBastionHammer);
        assert_eq!(hero_cycle(WeaponId::Halberd, true), SpriteId::HeroWalkBastionHalberd);
        assert_eq!(hero_cycle(WeaponId::BoneStaff, false), SpriteId::HeroIdleWyrmcaller);
        assert_eq!(hero_cycle(WeaponId::DragonWhistle, true), SpriteId::HeroWalkWyrmcallerWhistle);
        assert_eq!(hero_cycle(WeaponId::ChainFlail, false), SpriteId::HeroIdleWyrmcallerFlail);
    }

    /// Every look that Volley Rolls has a tumble of its own.
    #[test]
    fn every_volley_roller_tumbles_in_their_own_look() {
        use emberbound_domain::roster::Signature;
        for &weapon in WeaponId::ALL {
            let rolls = weapon.hero().signature() == Signature::VolleyRoll;
            let tumble = hero_tumble(weapon).map(|id| format!("{id:?}"));
            let idle = format!("{:?}", hero_cycle(weapon, false));
            let expected = rolls.then(|| idle.replace("HeroIdle", "HeroTumble"));
            assert_eq!(tumble, expected, "{weapon:?}");
        }
    }

    /// Every weapon strikes in its own look: a weapon with a look of its
    /// own (a new hero's, say) needs a strike pose of its own too.
    #[test]
    fn every_weapon_strikes_in_its_own_look() {
        for &weapon in WeaponId::ALL {
            let idle = format!("{:?}", hero_cycle(weapon, false));
            let strike = format!("{:?}", hero_strike(weapon));
            assert_eq!(idle.replace("HeroIdle", "HeroStrike"), strike, "{weapon:?}");
        }
    }

    #[test]
    fn sprites_are_moved_onto_the_plain_quad() {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.add_observer(use_plain_sprite_quad);
        let compressed =
            world.resource_mut::<Assets<Mesh>>().add(Mesh::from(Rectangle::from_size(Vec2::ONE)));

        let sprite = world.spawn((Sprite::default(), Mesh2d(compressed.clone()))).id();
        let second = world.spawn((Sprite::default(), Mesh2d(compressed.clone()))).id();
        let other = world.spawn(Mesh2d(compressed.clone())).id();
        world.flush();

        let plain = world.get::<Mesh2d>(sprite).unwrap().0.clone();
        assert_ne!(plain, compressed);
        // Every sprite shares the one plain quad.
        assert_eq!(world.get::<Mesh2d>(second).unwrap().0, plain);
        // Meshes that are not sprites, such as the ground chunks, keep theirs.
        assert_eq!(world.get::<Mesh2d>(other).unwrap().0, compressed);
    }
}
