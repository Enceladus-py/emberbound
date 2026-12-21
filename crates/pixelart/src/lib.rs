//! # Emberbound pixel art
//!
//! Every sprite in the game is authored here, in code, as tiny palette-indexed
//! grids that are rasterised to RGBA at start-up. The crate is engine-free:
//! it only knows how to turn a [`SpriteId`] into pixels, and the UI font
//! into a TrueType file ([`pixel_font_ttf`]). The Bevy layer uploads those
//! pixels to the GPU.
//!
//! Conventions: characters face **right** (the engine flips them), frames of
//! one sprite all share the same size, and pixels are RGBA8, row-major,
//! top row first.

mod canvas;
mod fire;
mod font;
mod palette;
mod sheets;

pub use canvas::{Canvas, Rgba};
pub use fire::{Hearth, MAX_HEAT};
pub use font::{CAP_HEIGHT, COIN, EM_PIXELS, draws, pixel_font_ttf};

/// The radius, in pixels, of the clear hole in the middle of
/// [`SpriteId::FogVeil`].
pub const FOG_CLEAR: f32 = 16.0;

/// Identifies every sprite (possibly animated) in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpriteId {
    // --- Hero (16x16) ---
    HeroIdle,
    HeroWalk,
    /// The hero holding the greatsword or the spear instead of the sword.
    HeroIdleGreatsword,
    HeroWalkGreatsword,
    HeroIdleSpear,
    HeroWalkSpear,
    /// Tozgun, the Ranger: a hooded archer with a longbow.
    HeroIdleRanger,
    HeroWalkRanger,
    /// The Ranger with a crossbow levelled at the hip, or a glaive raised to throw.
    HeroIdleRangerCrossbow,
    HeroWalkRangerCrossbow,
    HeroIdleRangerGlaive,
    HeroWalkRangerGlaive,
    /// Odhan, the Emberseer: a robed fire mage with an ember staff.
    HeroIdleEmberseer,
    HeroWalkEmberseer,
    /// The Emberseer reading from a flame tome, or raising a meteor rod.
    HeroIdleEmberseerTome,
    HeroWalkEmberseerTome,
    HeroIdleEmberseerRod,
    HeroWalkEmberseerRod,
    /// Yildra, the Duelist: a hooded lightning duelist with twin daggers.
    HeroIdleDuelist,
    HeroWalkDuelist,
    /// The Duelist with her katana, or her throwing knives.
    HeroIdleDuelistKatana,
    HeroWalkDuelistKatana,
    HeroIdleDuelistKnives,
    HeroWalkDuelistKnives,
    /// Taskurt, the Bastion: a stone-grey shield guard with a shield and mace.
    HeroIdleBastion,
    HeroWalkBastion,
    /// The Bastion with a two-handed warhammer held upright.
    HeroIdleBastionHammer,
    HeroWalkBastionHammer,
    /// The Bastion with a halberd held upright, its axe blade above the helm.
    HeroIdleBastionHalberd,
    HeroWalkBastionHalberd,
    /// Evrenya, the Wyrmcaller: a dragon priestess in a horned green hood and
    /// a sand robe, with a bone staff crowned by a dragon's skull.
    HeroIdleWyrmcaller,
    HeroWalkWyrmcaller,
    /// The Wyrmcaller with a bone dragon whistle in her hand.
    HeroIdleWyrmcallerWhistle,
    HeroWalkWyrmcallerWhistle,
    /// The Wyrmcaller with a chain flail's haft in her hand.
    HeroIdleWyrmcallerFlail,
    HeroWalkWyrmcallerFlail,
    /// Each hero-and-weapon look's strike pose, held for a moment after a
    /// blow (one frame each, in the same order as the cycles above).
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
    /// The Ranger's looks tumbling through a Volley Roll (four quarter turns).
    HeroTumbleRanger,
    HeroTumbleRangerCrossbow,
    HeroTumbleRangerGlaive,
    /// Crescent sword-swing effect pointing right (24x24).
    SlashArc,
    /// A spear's jab pointing right (24x8).
    ThrustStreak,
    /// A ring spreading over the ground from a greatsword's slam (32x32).
    GroundSlam,
    /// A ring of fire spreading from the Emberseer's Flame Nova (32x32).
    FlameNova,
    /// A flame tome's cone of fire pointing right (24x24).
    FlameCone,
    /// A shield bash's shockwave pointing right (24x24).
    ShieldBash,
    /// The Bastion's Bulwark: a ward of steel around the hero (24x24).
    BulwarkWard,
    /// A warhammer's slam: a ring of dust and stone spreading from the
    /// impact (32x32).
    HammerQuake,
    /// A halberd's spin: a band of steel sweeping once around the hero
    /// (32x32).
    HalberdSpin,
    /// Where a meteor is about to land: a pulsing ring on the ground (16x16).
    MeteorMark,
    /// The line a brute boss is about to charge along, pointing RIGHT from
    /// its left edge: chevrons marching between two dashed edges (32x8,
    /// two frames), stretched to the charge's length.
    ChargeLane,
    /// One pillar of the Frost shaman's ice walls, standing on its bottom
    /// edge (12x20, two frames: a glint runs down it).
    IcePillar,
    // --- Dragon companion (12x12, 16x16, 20x20) ---
    CompanionHatchling,
    CompanionFledgling,
    CompanionDrake,
    /// Rime, the frost dragon friend, at the same three ages and sizes.
    RimeHatchling,
    RimeFledgling,
    RimeDrake,
    /// Volta, the storm dragon friend, at the same three ages and sizes.
    VoltaHatchling,
    VoltaFledgling,
    VoltaDrake,
    /// Mossback, the forest dragon friend, at the same three ages and sizes.
    MossbackHatchling,
    MossbackFledgling,
    MossbackDrake,
    /// Umbra, the shadow dragon friend, at the same three ages and sizes.
    UmbraHatchling,
    UmbraFledgling,
    UmbraDrake,
    /// Aurelion, the radiant dragon friend, at the same three ages and sizes.
    AurelionHatchling,
    AurelionFledgling,
    AurelionDrake,
    // --- Lesser monsters (16x16) ---
    Slime,
    Bat,
    Goblin,
    Wyrmling,
    // --- Buzkar's lesser monsters (16x16; the yeti 20x20) ---
    FrostSlime,
    IceBat,
    Yeti,
    SnowWolf,
    // --- Kumsar's lesser monsters (16x16; the sand wurm and its mound 20x20) ---
    Scarab,
    MummyArcher,
    DuneScorpion,
    /// The sand wurm above ground (two swaying frames).
    SandWurm,
    /// The mound a burrowed sand wurm pushes along (two frames).
    SandMound,
    // --- Sazkara's lesser monsters (16x16; the drowned knight 20x20) ---
    BogToad,
    Leech,
    DrownedKnight,
    /// The wisp, and the wisp while it fades out and in (barely there).
    Wisp,
    WispFaded,
    // --- Kulzar's lesser monsters (16x16; the obsidian golem 20x20) ---
    MagmaSlime,
    /// The imp, and the imp while it blinks away and back (barely there).
    Imp,
    ImpFaded,
    ObsidianGolem,
    AshWraith,
    // --- Elder dragons (48x48, 48x48, 64x64) ---
    DragonMoss,
    DragonFrost,
    DragonAshen,
    // --- Buzkar's bosses (#192) ---
    /// Bozbek, the Yeti chieftain: a yeti twice the lesser one's size,
    /// crowned with ice (32x32, two walking frames).
    YetiChieftain,
    /// Kamayaz, the Frost shaman: wolf-pelt hood, drum and ice-crowned
    /// staff (32x32, two frames: the crystal blazes as it calls).
    FrostShaman,
    /// Buzhan in his true form: the Frost Drake grown to the Ashen
    /// Tyrant's size, in deeper blues (64x64).
    DragonFrostTrue,
    // --- Sazkara's bosses (#194), 32x32, two frames each ---
    /// Bogbas, the Drowned captain, behind his round shield.
    DrownedCaptain,
    /// Puskara, the Bog witch, with her glowing staff.
    BogWitch,
    /// Emsana, the Leech mother, reared up with her brood clinging on.
    LeechMother,
    // --- Ground tiles (16x16; frames are random variants, water animates) ---
    TileGrass,
    TileTallGrass,
    TileFlowers,
    TileDirt,
    TileSand,
    TileWater,
    // --- Obstacles drawn on top of a ground tile ---
    /// 16x32, trunk at the bottom centre.
    Tree,
    /// 16x16.
    Rock,
    /// 16x24 broken pillar.
    Ruin,
    // --- Buzkar's ground and obstacles, in place of the six tiles and three
    // obstacles above, in the same sizes: snow, frozen reeds, frost blooms,
    // frozen earth, an icy shore, a frozen pond (its glint animates), dark
    // pines, and rocks and ruins under snow ---
    TileSnow,
    TileSnowReeds,
    TileSnowBlooms,
    TileFrozenEarth,
    TileSnowShore,
    TileIce,
    SnowPine,
    SnowRock,
    SnowRuin,
    // --- Kumsar's ground and obstacles, in place of the six tiles and three
    // obstacles above, in the same sizes: rippled dunes, dry scrub, desert
    // blooms, cracked hardpan, an oasis's green rim, the oasis (its ripples
    // animate), cacti, sandstone rocks and the bleached skull of a great
    // beast ---
    TileDune,
    TileDuneScrub,
    TileDuneBlooms,
    TileHardpan,
    TileOasisShore,
    TileOasis,
    Cactus,
    SandRock,
    BleachedBones,
    // --- Sazkara's ground and obstacles, in place of the six tiles and
    // three obstacles above, in the same sizes: dark bog moss, reed beds,
    // marsh flowers in the fog, black mud, muddy banks, dark water with
    // lily pads (its ripples animate), drowned trees, mossy stones and a
    // sunken ruin ---
    TileBog,
    TileMarshReeds,
    TileMarshMist,
    TileMud,
    TileMarshShore,
    TileDarkWater,
    DrownedTree,
    MarshRock,
    SunkenRuin,
    // --- Kulzar's ground and obstacles, in place of the six tiles and
    // three obstacles above, in the same sizes: black basalt, cinder scrub,
    // fire blooms under falling ash, scorched earth, the molten banks of its
    // lava rivers (they burn), the lava itself (it rolls: animated), charred
    // trees, basalt boulders and a burnt shrine ---
    TileBasalt,
    TileCinderScrub,
    TileAshfall,
    TileScorched,
    TileMoltenBank,
    TileLava,
    CharredTree,
    BasaltRock,
    AshenRuin,
    // --- Projectiles (8x8) ---
    Firebolt,
    VenomSpit,
    FrostShard,
    /// A gout of black marsh water (Sazkara's bosses).
    MireDrop,
    AshFlame,
    SlingStone,
    /// The Ranger's arrow, crossbow bolt and spinning glaive.
    Arrow,
    Bolt,
    Glaive,
    /// The Emberseer's seeking orb of fire.
    FireOrb,
    /// The Duelist's throwing knife.
    Knife,
    /// The Chain Flail's spiked iron ball, circling the Wyrmcaller.
    FlailBall,
    /// Rime's breath: a comet of ice (the frost drake's own shard is
    /// [`SpriteId::FrostShard`]).
    IceShard,
    /// Volta's breath: a jagged spark of lightning.
    Lightning,
    /// Mossback's breath: a tumbling pod of spores.
    Spore,
    /// Umbra's breath: a comet of shadow with an ember heart.
    CurseBolt,
    /// Aurelion's breath: a beam of light (32x8), stretched to its reach.
    SunBeam,
    // --- Pickups (8x8) ---
    EmberOrb,
    Heart,
    /// 12x12 chest a slain boss leaves: an iron-bound kurgan chest whose
    /// seam glows (it pulses).
    BossChest,
    /// 12x12 relic of a run objective: an ember crystal on a plinth (glints).
    Relic,
    /// 16x16 ember hearth of a run objective: a shrine's heart, and home for
    /// a carried ember (its flame flickers).
    Hearth,
    /// 10x10 ember of a run objective, lying where it waits to be carried
    /// home: a glowing coal with a wisp of flame (it pulses).
    EmberCoal,
    /// 12x12 beacon of a run objective, still to be lit: a balbal stone with
    /// a brazier of cold coals.
    BeaconCold,
    /// 12x12 beacon of a run objective, lit (flickers).
    BeaconLit,
    /// 6x6 standing stone of a shrine's ring: cold, then glowing (two frames).
    ShrineStone,
    /// 12x16 tug of a Cull objective: a horse-tail standard on a pole at the
    /// heart of the ring to fight in (its tails sway).
    WarBanner,
    /// 12x16 far stone of a Sprint objective: a tall standing stone carved
    /// with a glowing tamga (it pulses).
    TamgaStone,
    // --- Interface ---
    /// 12x12 achievement badge: a gold medal on a red ribbon (tinted grey
    /// while the achievement is locked).
    Badge,
    // --- Effects ---
    /// 8x8 hit spark burst.
    Spark,
    /// 16x16 smoke puff on death.
    Puff,
    /// 12x4 soft ground shadow.
    Shadow,
    /// 8x8 white music note rising over a hero who plays the Dragon
    /// Whistle (tinted when drawn): a single note, then a beamed pair.
    WhistleNote,
    /// 16x16 soft white disc, the glow round a dragon the Dragon Whistle
    /// spurs on (tinted and pulsed when drawn).
    Glow,
    // --- Boon effects ---
    /// 16x16 burning patch left on the ground (looping flicker).
    FirePatch,
    /// 16x16 patch of healing moss left where Mossback's spores land
    /// (two-frame twinkle).
    MossPatch,
    /// 16x16 patch of ice a frost slime leaves behind (two-frame glint).
    IcePatch,
    /// A puddle of a bog toad's venom (16x16, two frames).
    PoisonPuddle,
    /// The Bog witch's fog (128x128): mist all round a clear hole of
    /// [`FOG_CLEAR`] pixels' radius in the middle.
    FogVeil,
    /// 16x16 crescent of sword-light flying RIGHT (projectile).
    SlashWave,
    /// A combo finisher's crescent pointing right (24x24): wider and
    /// white-hot, sweeping in six frames.
    ComboArc,
    /// A combo finisher's flash (24x24): a white star whose rays shoot out
    /// and break up into sparks.
    ComboBurst,
    /// The glow round a shot in flight, pointing RIGHT (24x12): bright at
    /// its head, a short trail fading behind it. Drawn in greys, tinted by
    /// the shot's side when drawn.
    ShotGlow,
    // --- Storm and frost boons (#372, #373, #374) ---
    /// A jagged arc of lightning from the middle of its left edge to the
    /// middle of its right one (32x8, three frames: a new jag each frame,
    /// the last breaking up), stretched and turned to span two monsters.
    ChainArc,
    /// A bolt of lightning striking from the sky (16x48, four frames:
    /// reaching down, landing with a small flash, thinning into sparks, a
    /// fading flicker), landing at the bottom centre (`8, 47`).
    SkyBolt,
    /// A thin ring of ice spreading over the ground from a clear centre
    /// (48x48, five frames: from about 6 pixels out to about 22, the last
    /// breaking up), drawn flat and scaled to the power's reach.
    FrostRing,
    // --- Aiming ---
    /// 7x7 arrowhead pointing RIGHT: where the next swing goes.
    AimPointer,
    /// 9x9 corner brackets framing the enemy aim assist locked onto.
    AimMark,
    // --- UI ---
    /// 24x24 boon card icons: one frame per [`BoonGlyph`], in its order.
    BoonGlyphs,
    /// Touch pad: a 32x32 ring (stick bases and buttons), a 16x16 knob, and
    /// 16x16 button icons, one frame per [`PadGlyph`], in its order.
    PadRing,
    PadKnob,
    PadGlyphs,
    /// 16x16 gear icons, one frame per [`GearGlyph`], in its order, drawn in
    /// white and greys so the UI can tint them with an item's rarity.
    GearGlyphs,
    /// 16x16 item icons, one frame per [`GearIcon`], in its order, drawn in
    /// white and greys like [`SpriteId::GearGlyphs`] so the UI can tint them.
    GearIcons,
    /// 16x16 interface icons for menus and the HUD, one frame per [`UiIcon`],
    /// in its order, drawn in white and greys so the UI can tint them.
    UiIcons,
    // --- Sazkara's last boss (#194) ---
    /// Yedra, the Hydra: its scaled body heaving in black water, neck roots
    /// on its back (32x32, two frames).
    Hydra,
    /// One of its heads on its neck, facing right, jaws shut then gaping
    /// (16x16, two frames).
    HydraHead,
    /// A cut head's raw stump, bleeding (16x16, two frames).
    HydraStump,
    /// A stump burned shut, charred, an ember in the scar (16x16).
    HydraScar,
    // --- Kumsar's bosses (#193) ---
    /// Akratun, the Scorpion queen: a crowned scorpion, claws raised, tail
    /// curled over her back (32x32, two frames: poised, striking).
    ScorpionQueen,
    /// Sinbek, the Tomb guardian: a sandstone sphinx in a striped
    /// headdress, eyes aglow (32x32, two frames: glowing, blazing).
    TombGuardian,
    /// One of its beams, lying along +x from its start (32x8, two frames).
    TombBeam,
    /// Sahrak, the Sand serpent: a hooded serpent reared out of the sand
    /// (32x32, two frames: jaws shut, gaping).
    SandSerpent,
    /// A clot of sand it spits (8x8).
    SandSpit,
    // --- Kulzar's bosses (#195) ---
    /// Kordag, the Obsidian colossus: a giant of black glass veined with
    /// lava (32x32, two frames: fists down, raised to slam).
    ObsidianColossus,
    /// A crack of lava its slam splits, lying along +x from its start
    /// (32x8, two frames).
    LavaCrack,
    /// Cinkagan, the Imp lord: a great horned imp on bat wings, a ball of
    /// fire in one claw (32x32, two frames: wings up, beaten down).
    ImpLord,
    /// One of his portals, a ring of violet fire on the ground (16x16, two
    /// frames).
    ImpPortal,
    /// Yeltun, the Ash wraith queen: a hooded shade of ash crowned with
    /// embers (32x32, two frames).
    WraithQueen,
    /// One of her gales of burning ash, lying along +x from her (32x8, two
    /// frames).
    AshGale,
    /// Kulhan's true form, the Ash Lord: the Ashen Tyrant split by lava
    /// (64x64, four frames like every elder).
    DragonAshenTrue,
    /// The floor of lava he calls up: a disc of molten rock laid on the
    /// ground (32x32, two frames).
    LavaFlood,
    /// A ring of cool stone that stays safe in it (16x16).
    SafeRing,
    // --- The encore's own bosses (#359), one a realm ---
    /// Tokmak, the Goblin King: a fat crowned goblin in a cloak of bark and
    /// autumn leaves, holding up a thorn sceptre (32x32, two frames:
    /// holding, calling). Drawn in greens, worn in his goblins' violet.
    GoblinKing,
    /// Buzgoz, the Ice Watcher: a tall totem of blue ice-stone with one
    /// great slit eye (32x32, two frames: watching, blazing).
    IceSentinel,
    /// Kumkan, the Dune Breaker: a ram-headed brute of sandstone and
    /// bronze with huge fists (32x32, two frames: fists planted, raised).
    DuneBreaker,
    /// Sazgoz, the Reed Watcher: a drowned stone head hung with weed, a
    /// lantern in its eye (32x32, two frames: glowing, blazing).
    ReedWatcher,
    /// Kozhan, the Cinder Caller: a robed fire priest in a horned bone mask,
    /// fire in both hands (32x32, two frames: chanting, flaring).
    CinderCaller,
    /// 32x32 hero portraits for the HUD: each [`PortraitBust`] with each
    /// [`PortraitFace`], eyes open and blinking; [`portrait_frame`] finds one.
    HeroPortraits,
    /// 32x32 shade laid over a round cooldown icon (the [`SpriteId::PadRing`]):
    /// frame `i` darkens the last `(i + 1) / COOLDOWN_SWEEP_FRAMES` of the
    /// circle, clockwise from the top, with a bright hand at its edge;
    /// [`cooldown_sweep_frame`] finds one.
    CooldownSweep,
    /// 48x48 ring drawn around the HUD's dragon badge as the dragon friend's
    /// next breath charges (#66), in white for the UI to tint: frame `i` lights
    /// the first `(i + 1) / CHARGE_RING_FRAMES` of the ring, clockwise from
    /// the top; [`charge_ring_frame`] finds one.
    ChargeRing,
}

/// Whose bust a portrait shows. The art crate knows nothing about heroes;
/// the UI maps each hero to its bust.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PortraitBust {
    /// The knight: a steel helm, a red plume and a red cloak.
    Warrior,
    /// A pointed green hood and a quiver strap.
    Ranger,
    /// A violet hood trimmed with gold.
    Emberseer,
    /// A charcoal hood and a sky-blue scarf.
    Duelist,
    /// A great helm with its visor up, and a gold tabard.
    Bastion,
    /// A horned green hood and a sand robe.
    Wyrmcaller,
}

impl PortraitBust {
    pub const ALL: [PortraitBust; 6] = [
        PortraitBust::Warrior,
        PortraitBust::Ranger,
        PortraitBust::Emberseer,
        PortraitBust::Duelist,
        PortraitBust::Bastion,
        PortraitBust::Wyrmcaller,
    ];
}

/// The expressions a portrait wears, from fresh to nearly beaten, and the
/// wide-eyed flinch of a blow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PortraitFace {
    /// A smile and easy brows.
    Confident,
    /// A level mouth and lowered brows.
    Focused,
    /// Gritted teeth, narrowed eyes and a scratch.
    Gritting,
    /// Gritted teeth, blood, a bruise and sweat, in a cracked frame.
    Bloodied,
    /// Wide eyes and an open mouth, for the moment a blow lands. It never
    /// blinks.
    Ouch,
}

impl PortraitFace {
    pub const ALL: [PortraitFace; 5] = [
        PortraitFace::Confident,
        PortraitFace::Focused,
        PortraitFace::Gritting,
        PortraitFace::Bloodied,
        PortraitFace::Ouch,
    ];
}

/// The frame of [`SpriteId::HeroPortraits`] that shows `bust` wearing
/// `face`, with the eyes shut if `blink`.
pub fn portrait_frame(bust: PortraitBust, face: PortraitFace, blink: bool) -> usize {
    (bust as usize * PortraitFace::ALL.len() + face as usize) * 2 + usize::from(blink)
}

/// Frames in [`SpriteId::CooldownSweep`].
pub const COOLDOWN_SWEEP_FRAMES: usize = 16;

/// The frame of [`SpriteId::CooldownSweep`] that shades a round cooldown
/// with `left` (`0..=1`) of it still to run, or `None` once it is ready. It
/// rounds up, so a move never looks ready before it is.
pub fn cooldown_sweep_frame(left: f32) -> Option<usize> {
    if left.is_nan() || left <= 0.0 {
        return None;
    }
    let steps = (left.min(1.0) * COOLDOWN_SWEEP_FRAMES as f32).ceil() as usize;
    Some(steps.clamp(1, COOLDOWN_SWEEP_FRAMES) - 1)
}

/// Frames in [`SpriteId::ChargeRing`].
pub const CHARGE_RING_FRAMES: usize = 24;

/// The frame of [`SpriteId::ChargeRing`] that shows `charged` (`0..=1`) of
/// the ring lit, or `None` while nothing is. It rounds down, so the ring
/// closes only once the breath is ready.
pub fn charge_ring_frame(charged: f32) -> Option<usize> {
    if charged.is_nan() {
        return None;
    }
    let steps = (charged.clamp(0.0, 1.0) * CHARGE_RING_FRAMES as f32).floor() as usize;
    steps.checked_sub(1)
}

/// Pictures for the four places gear is worn. Frame `glyph as usize` of
/// [`SpriteId::GearGlyphs`] shows it. The art crate knows nothing about
/// gear; the UI maps each slot to its glyph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GearGlyph {
    /// A band with a stone set in it.
    Ring,
    /// A pendant on a chain.
    Amulet,
    /// A boot.
    Boots,
    /// A banded bracer.
    Bracers,
}

impl GearGlyph {
    pub const ALL: [GearGlyph; 4] =
        [GearGlyph::Ring, GearGlyph::Amulet, GearGlyph::Boots, GearGlyph::Bracers];
}

/// Pictures of single items of gear. Frame `icon as usize` of
/// [`SpriteId::GearIcons`] shows it. Like [`GearGlyph`], the art crate knows
/// nothing about gear; the UI maps each item to its picture. Three a place:
/// rings, then pendants, boots and bracers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GearIcon {
    /// A thin plain band.
    PlainBand,
    /// A band with a flame-shaped stone.
    FlameBand,
    /// A heavy signet with a square face marked with wings.
    WingedSignet,
    /// A fang hanging from a cord.
    FangCharm,
    /// A round medallion with a flame cut into it.
    HearthMedallion,
    /// A heart-shaped gem between two small wings.
    WingedHeart,
    /// A laced boot.
    LacedBoot,
    /// A boot with speed streaks behind its heel.
    StreakBoot,
    /// A boot with a wing on its shaft.
    WingedBoot,
    /// A plain bracer, riveted.
    RivetedBracer,
    /// A bracer with thorns along its edge.
    ThornBracer,
    /// A bracer with a jagged bolt across it.
    BoltBracer,
}

impl GearIcon {
    pub const ALL: [GearIcon; 12] = [
        GearIcon::PlainBand,
        GearIcon::FlameBand,
        GearIcon::WingedSignet,
        GearIcon::FangCharm,
        GearIcon::HearthMedallion,
        GearIcon::WingedHeart,
        GearIcon::LacedBoot,
        GearIcon::StreakBoot,
        GearIcon::WingedBoot,
        GearIcon::RivetedBracer,
        GearIcon::ThornBracer,
        GearIcon::BoltBracer,
    ];
}

/// Pictures for menu buttons, tabs and the HUD. Frame `icon as usize` of
/// [`SpriteId::UiIcons`] shows it. The art crate knows nothing about menus;
/// the UI picks the icon that fits each button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiIcon {
    /// A chevron pointing left.
    Back,
    /// A cog.
    Settings,
    /// A trophy cup.
    Records,
    /// An anvil with a hammer over it.
    Forge,
    /// A knight's great helm.
    Equipment,
    /// A tied pouch.
    Shop,
    /// A sun with rays.
    Daily,
    /// A solid triangle pointing right.
    Play,
    /// Two bars.
    Pause,
    /// A small skull.
    Kills,
    /// A round clock face with its hands.
    Clock,
    /// A dragon's head in profile, facing right.
    Dragon,
    /// A single dragon scale.
    Scales,
    /// A padlock.
    Lock,
    /// A tick.
    Check,
    /// Two arrows chasing each other round a circle.
    Reroll,
    /// A bold cross.
    Banish,
    /// A sword standing upright.
    Heroes,
    /// Two mountain peaks under snow.
    Realms,
    /// A small thin cross.
    Close,
    /// A five-pointed star.
    Star,
    /// A heart.
    Heart,
}

impl UiIcon {
    pub const ALL: [UiIcon; 22] = [
        UiIcon::Back,
        UiIcon::Settings,
        UiIcon::Records,
        UiIcon::Forge,
        UiIcon::Equipment,
        UiIcon::Shop,
        UiIcon::Daily,
        UiIcon::Play,
        UiIcon::Pause,
        UiIcon::Kills,
        UiIcon::Clock,
        UiIcon::Dragon,
        UiIcon::Scales,
        UiIcon::Lock,
        UiIcon::Check,
        UiIcon::Reroll,
        UiIcon::Banish,
        UiIcon::Heroes,
        UiIcon::Realms,
        UiIcon::Close,
        UiIcon::Star,
        UiIcon::Heart,
    ];
}

/// Pictures for the touch pad's attack and special buttons. Frame
/// `glyph as usize` of [`SpriteId::PadGlyphs`] shows it. The UI picks one
/// for the weapon in hand and one for the hero's signature move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PadGlyph {
    Sword,
    Greatsword,
    Spear,
    Bow,
    Crossbow,
    Glaive,
    /// A staff crowned with an ember.
    EmberStaff,
    /// A book with a flame over it.
    FlameTome,
    /// A falling rock trailing fire.
    MeteorRod,
    /// Two daggers crossed.
    TwinDaggers,
    /// A long blade with a streak behind it.
    Katana,
    /// Three small knives fanned out.
    ThrowingKnives,
    /// A round shield with a mace behind it.
    ShieldMace,
    /// A warhammer with a heavy steel head.
    Warhammer,
    /// A halberd: an axe blade and a spike on a long haft.
    Halberd,
    /// A bone staff crowned by a small dragon skull.
    BoneStaff,
    /// A curved bone whistle with notes rising from it.
    DragonWhistle,
    /// A haft, a chain and a spiked ball.
    ChainFlail,
    /// Two chevrons: a dash.
    Dash,
    /// Violet chevrons with a crit star.
    Shadowstep,
    /// A ring of fire.
    FlameNova,
    /// A fan of arrows.
    VolleyRoll,
    /// A shield.
    Bulwark,
    /// Two rising chevrons.
    Rally,
}

impl PadGlyph {
    pub const ALL: [PadGlyph; 24] = [
        PadGlyph::Sword,
        PadGlyph::Greatsword,
        PadGlyph::Spear,
        PadGlyph::Bow,
        PadGlyph::Crossbow,
        PadGlyph::Glaive,
        PadGlyph::EmberStaff,
        PadGlyph::FlameTome,
        PadGlyph::MeteorRod,
        PadGlyph::TwinDaggers,
        PadGlyph::Katana,
        PadGlyph::ThrowingKnives,
        PadGlyph::ShieldMace,
        PadGlyph::Warhammer,
        PadGlyph::Halberd,
        PadGlyph::BoneStaff,
        PadGlyph::DragonWhistle,
        PadGlyph::ChainFlail,
        PadGlyph::Dash,
        PadGlyph::Shadowstep,
        PadGlyph::FlameNova,
        PadGlyph::VolleyRoll,
        PadGlyph::Bulwark,
        PadGlyph::Rally,
    ];
}

/// Pictures for boon cards. Frame `glyph as usize` of
/// [`SpriteId::BoonGlyphs`] shows it. The art crate knows nothing about
/// boons; the UI maps each boon to the glyph that fits it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoonGlyph {
    /// A sword with a glint on a whetstone.
    Whetstone,
    /// A shield with a heart on it.
    ShieldHeart,
    /// A winged boot.
    WingedBoot,
    /// A sharp eye.
    Eye,
    /// A heart made of flame.
    FlameHeart,
    /// A single dragon wing.
    Wing,
    /// A horseshoe magnet pulling embers.
    Magnet,
    /// Overlapping dragon scales.
    Scales,
    /// A wide crescent sweep.
    Crescent,
    /// A small campfire.
    Campfire,
    /// A sword with speed lines.
    QuickSword,
    /// A bellows puffing flame.
    Bellows,
    /// Burning footprints.
    FlameSteps,
    /// A thorny vine.
    Thorns,
    /// A blade dripping a blood drop.
    BloodBlade,
    /// A flying crescent wave of light.
    Wave,
    /// Two flames side by side.
    TwinFlames,
    /// A cracked shield, still standing.
    CrackedShield,
    /// A heart of cracked, glowing lava.
    MoltenHeart,
    /// A burning phoenix feather.
    Feather,
    /// A small pile of embers like coins.
    EmberPile,
    /// A skull wreathed in fire.
    BurningSkull,
    /// A hearth with a heart in its fire.
    Hearth,
    // Run variety: the newer kut's icons.
    /// A goblet brimming with blood.
    Chalice,
    /// A headsman's axe.
    Axe,
    /// A sword burning with low flames.
    BurningBlade,
    /// A fang of ice.
    FrostFang,
    /// A ring of embers around a flame.
    Halo,
    /// A falling star trailing fire.
    FallingStar,
    /// Three raking claw marks.
    ClawMarks,
    /// A dragon scale pierced by a spear.
    PiercedScale,
    /// A round buckler of embers.
    EmberShield,
    /// A forked lightning bolt.
    Lightning,
    /// A heart under a rising arrow.
    HeartArrow,
    /// A ram's curling horn.
    RamHorn,
    /// A falcon's hooked talons.
    Talon,
    /// A smith's anvil throwing sparks.
    Anvil,
    /// A dagger over a drop of blood.
    OathDagger,
    /// A whirlwind funnel.
    Whirlwind,
    /// Curling gusts of wind.
    Gust,
    /// A young tree with deep roots.
    Roots,
    /// A chest spilling embers.
    EmberChest,
    /// A cracked, glowing dragon egg.
    DragonEgg,
    /// A gout of fire blown sideways.
    FireBreath,
    /// A heart borne up on wings.
    WingedHeart,
    // Weapon evolutions: each its paired kut's picture, smaller, in rays.
    /// A sweeping crescent in a ring of dawn light (the Arc's evolution).
    EvolvedDawnblade,
    /// A keen eye in a ring of dawn light (the Thrust's evolution).
    EvolvedSkypiercer,
    /// A burning blade in a ring of dawn light (the Cone's evolution).
    EvolvedInfernoMaw,
    /// A falcon's talon in a ring of dawn light (the Projectile's evolution).
    EvolvedStormVolley,
    /// An ember halo in a ring of dawn light (the Orbit's evolution).
    EvolvedSunWheel,
    /// An anvil in a ring of dawn light (the Ground's evolution).
    EvolvedEarthshaker,
    /// A wing in a ring of dawn light (the Dash-cut's evolution).
    EvolvedShadowRend,
    /// A flame heart in a ring of dawn light (the Dragon Whistle's evolution).
    EvolvedElderBond,
    // The storm and frost kut's icons.
    /// A dark storm cloud with a forked bolt striking below it.
    Thunderhead,
    /// A small star of ice in a ring of frost.
    FrostNova,
}

impl BoonGlyph {
    pub const ALL: [BoonGlyph; 55] = [
        BoonGlyph::Whetstone,
        BoonGlyph::ShieldHeart,
        BoonGlyph::WingedBoot,
        BoonGlyph::Eye,
        BoonGlyph::FlameHeart,
        BoonGlyph::Wing,
        BoonGlyph::Magnet,
        BoonGlyph::Scales,
        BoonGlyph::Crescent,
        BoonGlyph::Campfire,
        BoonGlyph::QuickSword,
        BoonGlyph::Bellows,
        BoonGlyph::FlameSteps,
        BoonGlyph::Thorns,
        BoonGlyph::BloodBlade,
        BoonGlyph::Wave,
        BoonGlyph::TwinFlames,
        BoonGlyph::CrackedShield,
        BoonGlyph::MoltenHeart,
        BoonGlyph::Feather,
        BoonGlyph::EmberPile,
        BoonGlyph::BurningSkull,
        BoonGlyph::Hearth,
        BoonGlyph::Chalice,
        BoonGlyph::Axe,
        BoonGlyph::BurningBlade,
        BoonGlyph::FrostFang,
        BoonGlyph::Halo,
        BoonGlyph::FallingStar,
        BoonGlyph::ClawMarks,
        BoonGlyph::PiercedScale,
        BoonGlyph::EmberShield,
        BoonGlyph::Lightning,
        BoonGlyph::HeartArrow,
        BoonGlyph::RamHorn,
        BoonGlyph::Talon,
        BoonGlyph::Anvil,
        BoonGlyph::OathDagger,
        BoonGlyph::Whirlwind,
        BoonGlyph::Gust,
        BoonGlyph::Roots,
        BoonGlyph::EmberChest,
        BoonGlyph::DragonEgg,
        BoonGlyph::FireBreath,
        BoonGlyph::WingedHeart,
        BoonGlyph::EvolvedDawnblade,
        BoonGlyph::EvolvedSkypiercer,
        BoonGlyph::EvolvedInfernoMaw,
        BoonGlyph::EvolvedStormVolley,
        BoonGlyph::EvolvedSunWheel,
        BoonGlyph::EvolvedEarthshaker,
        BoonGlyph::EvolvedShadowRend,
        BoonGlyph::EvolvedElderBond,
        BoonGlyph::Thunderhead,
        BoonGlyph::FrostNova,
    ];
}

impl SpriteId {
    pub const ALL: [SpriteId; 245] = [
        SpriteId::HeroIdle,
        SpriteId::HeroWalk,
        SpriteId::HeroIdleGreatsword,
        SpriteId::HeroWalkGreatsword,
        SpriteId::HeroIdleSpear,
        SpriteId::HeroWalkSpear,
        SpriteId::HeroIdleRanger,
        SpriteId::HeroWalkRanger,
        SpriteId::HeroIdleRangerCrossbow,
        SpriteId::HeroWalkRangerCrossbow,
        SpriteId::HeroIdleRangerGlaive,
        SpriteId::HeroWalkRangerGlaive,
        SpriteId::HeroIdleEmberseer,
        SpriteId::HeroWalkEmberseer,
        SpriteId::HeroIdleEmberseerTome,
        SpriteId::HeroWalkEmberseerTome,
        SpriteId::HeroIdleEmberseerRod,
        SpriteId::HeroWalkEmberseerRod,
        SpriteId::HeroIdleDuelist,
        SpriteId::HeroWalkDuelist,
        SpriteId::HeroIdleDuelistKatana,
        SpriteId::HeroWalkDuelistKatana,
        SpriteId::HeroIdleDuelistKnives,
        SpriteId::HeroWalkDuelistKnives,
        SpriteId::HeroIdleBastion,
        SpriteId::HeroWalkBastion,
        SpriteId::HeroIdleBastionHammer,
        SpriteId::HeroWalkBastionHammer,
        SpriteId::HeroIdleBastionHalberd,
        SpriteId::HeroWalkBastionHalberd,
        SpriteId::HeroIdleWyrmcaller,
        SpriteId::HeroWalkWyrmcaller,
        SpriteId::HeroIdleWyrmcallerWhistle,
        SpriteId::HeroWalkWyrmcallerWhistle,
        SpriteId::HeroIdleWyrmcallerFlail,
        SpriteId::HeroWalkWyrmcallerFlail,
        SpriteId::HeroStrike,
        SpriteId::HeroStrikeGreatsword,
        SpriteId::HeroStrikeSpear,
        SpriteId::HeroStrikeRanger,
        SpriteId::HeroStrikeRangerCrossbow,
        SpriteId::HeroStrikeRangerGlaive,
        SpriteId::HeroStrikeEmberseer,
        SpriteId::HeroStrikeEmberseerTome,
        SpriteId::HeroStrikeEmberseerRod,
        SpriteId::HeroStrikeDuelist,
        SpriteId::HeroStrikeDuelistKatana,
        SpriteId::HeroStrikeDuelistKnives,
        SpriteId::HeroStrikeBastion,
        SpriteId::HeroStrikeBastionHammer,
        SpriteId::HeroStrikeBastionHalberd,
        SpriteId::HeroStrikeWyrmcaller,
        SpriteId::HeroStrikeWyrmcallerWhistle,
        SpriteId::HeroStrikeWyrmcallerFlail,
        SpriteId::HeroTumbleRanger,
        SpriteId::HeroTumbleRangerCrossbow,
        SpriteId::HeroTumbleRangerGlaive,
        SpriteId::SlashArc,
        SpriteId::ThrustStreak,
        SpriteId::GroundSlam,
        SpriteId::FlameNova,
        SpriteId::FlameCone,
        SpriteId::ShieldBash,
        SpriteId::BulwarkWard,
        SpriteId::HammerQuake,
        SpriteId::HalberdSpin,
        SpriteId::MeteorMark,
        SpriteId::ChargeLane,
        SpriteId::IcePillar,
        SpriteId::CompanionHatchling,
        SpriteId::CompanionFledgling,
        SpriteId::CompanionDrake,
        SpriteId::RimeHatchling,
        SpriteId::RimeFledgling,
        SpriteId::RimeDrake,
        SpriteId::VoltaHatchling,
        SpriteId::VoltaFledgling,
        SpriteId::VoltaDrake,
        SpriteId::MossbackHatchling,
        SpriteId::MossbackFledgling,
        SpriteId::MossbackDrake,
        SpriteId::UmbraHatchling,
        SpriteId::UmbraFledgling,
        SpriteId::UmbraDrake,
        SpriteId::AurelionHatchling,
        SpriteId::AurelionFledgling,
        SpriteId::AurelionDrake,
        SpriteId::Slime,
        SpriteId::Bat,
        SpriteId::Goblin,
        SpriteId::Wyrmling,
        SpriteId::FrostSlime,
        SpriteId::IceBat,
        SpriteId::Yeti,
        SpriteId::SnowWolf,
        SpriteId::Scarab,
        SpriteId::MummyArcher,
        SpriteId::DuneScorpion,
        SpriteId::SandWurm,
        SpriteId::SandMound,
        SpriteId::BogToad,
        SpriteId::Leech,
        SpriteId::DrownedKnight,
        SpriteId::Wisp,
        SpriteId::WispFaded,
        SpriteId::MagmaSlime,
        SpriteId::Imp,
        SpriteId::ImpFaded,
        SpriteId::ObsidianGolem,
        SpriteId::AshWraith,
        SpriteId::DragonMoss,
        SpriteId::DragonFrost,
        SpriteId::DragonAshen,
        SpriteId::YetiChieftain,
        SpriteId::FrostShaman,
        SpriteId::DragonFrostTrue,
        SpriteId::DrownedCaptain,
        SpriteId::BogWitch,
        SpriteId::LeechMother,
        SpriteId::TileGrass,
        SpriteId::TileTallGrass,
        SpriteId::TileFlowers,
        SpriteId::TileDirt,
        SpriteId::TileSand,
        SpriteId::TileWater,
        SpriteId::Tree,
        SpriteId::Rock,
        SpriteId::Ruin,
        SpriteId::TileSnow,
        SpriteId::TileSnowReeds,
        SpriteId::TileSnowBlooms,
        SpriteId::TileFrozenEarth,
        SpriteId::TileSnowShore,
        SpriteId::TileIce,
        SpriteId::SnowPine,
        SpriteId::SnowRock,
        SpriteId::SnowRuin,
        SpriteId::TileDune,
        SpriteId::TileDuneScrub,
        SpriteId::TileDuneBlooms,
        SpriteId::TileHardpan,
        SpriteId::TileOasisShore,
        SpriteId::TileOasis,
        SpriteId::Cactus,
        SpriteId::SandRock,
        SpriteId::BleachedBones,
        SpriteId::TileBog,
        SpriteId::TileMarshReeds,
        SpriteId::TileMarshMist,
        SpriteId::TileMud,
        SpriteId::TileMarshShore,
        SpriteId::TileDarkWater,
        SpriteId::DrownedTree,
        SpriteId::MarshRock,
        SpriteId::SunkenRuin,
        SpriteId::TileBasalt,
        SpriteId::TileCinderScrub,
        SpriteId::TileAshfall,
        SpriteId::TileScorched,
        SpriteId::TileMoltenBank,
        SpriteId::TileLava,
        SpriteId::CharredTree,
        SpriteId::BasaltRock,
        SpriteId::AshenRuin,
        SpriteId::Firebolt,
        SpriteId::VenomSpit,
        SpriteId::FrostShard,
        SpriteId::MireDrop,
        SpriteId::AshFlame,
        SpriteId::SlingStone,
        SpriteId::Arrow,
        SpriteId::Bolt,
        SpriteId::Glaive,
        SpriteId::FireOrb,
        SpriteId::Knife,
        SpriteId::FlailBall,
        SpriteId::IceShard,
        SpriteId::Lightning,
        SpriteId::Spore,
        SpriteId::CurseBolt,
        SpriteId::SunBeam,
        SpriteId::EmberOrb,
        SpriteId::Heart,
        SpriteId::BossChest,
        SpriteId::Relic,
        SpriteId::Hearth,
        SpriteId::EmberCoal,
        SpriteId::BeaconCold,
        SpriteId::BeaconLit,
        SpriteId::ShrineStone,
        SpriteId::WarBanner,
        SpriteId::TamgaStone,
        SpriteId::Badge,
        SpriteId::Spark,
        SpriteId::Puff,
        SpriteId::Shadow,
        SpriteId::WhistleNote,
        SpriteId::Glow,
        SpriteId::FirePatch,
        SpriteId::MossPatch,
        SpriteId::IcePatch,
        SpriteId::PoisonPuddle,
        SpriteId::FogVeil,
        SpriteId::SlashWave,
        SpriteId::ComboArc,
        SpriteId::ComboBurst,
        SpriteId::ShotGlow,
        SpriteId::ChainArc,
        SpriteId::SkyBolt,
        SpriteId::FrostRing,
        SpriteId::AimPointer,
        SpriteId::AimMark,
        SpriteId::BoonGlyphs,
        SpriteId::PadRing,
        SpriteId::PadKnob,
        SpriteId::PadGlyphs,
        SpriteId::GearGlyphs,
        SpriteId::GearIcons,
        SpriteId::UiIcons,
        SpriteId::Hydra,
        SpriteId::HydraHead,
        SpriteId::HydraStump,
        SpriteId::HydraScar,
        SpriteId::ScorpionQueen,
        SpriteId::TombGuardian,
        SpriteId::TombBeam,
        SpriteId::SandSerpent,
        SpriteId::SandSpit,
        SpriteId::ObsidianColossus,
        SpriteId::LavaCrack,
        SpriteId::ImpLord,
        SpriteId::ImpPortal,
        SpriteId::WraithQueen,
        SpriteId::AshGale,
        SpriteId::DragonAshenTrue,
        SpriteId::LavaFlood,
        SpriteId::SafeRing,
        SpriteId::GoblinKing,
        SpriteId::IceSentinel,
        SpriteId::DuneBreaker,
        SpriteId::ReedWatcher,
        SpriteId::CinderCaller,
        SpriteId::HeroPortraits,
        SpriteId::CooldownSweep,
        SpriteId::ChargeRing,
    ];
}

/// The frames of one sprite. All frames are `frame_width` x `frame_height`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpriteSheet {
    pub frame_width: u32,
    pub frame_height: u32,
    /// RGBA8 pixels per frame, row-major, top row first.
    pub frames: Vec<Vec<u8>>,
}

impl SpriteSheet {
    pub fn from_frames(frames: Vec<Canvas>) -> Self {
        assert!(!frames.is_empty(), "a sprite needs at least one frame");
        let (frame_width, frame_height) = (frames[0].width(), frames[0].height());
        assert!(
            frames.iter().all(|f| f.width() == frame_width && f.height() == frame_height),
            "all frames of a sprite must share one size"
        );
        Self { frame_width, frame_height, frames: frames.into_iter().map(Canvas::into_rgba).collect() }
    }

    /// All frames side by side as one RGBA8 strip: `(width, height, pixels)`.
    pub fn to_strip(&self) -> (u32, u32, Vec<u8>) {
        let (fw, fh, n) = (self.frame_width as usize, self.frame_height as usize, self.frames.len());
        let mut strip = vec![0u8; fw * n * fh * 4];
        for (i, frame) in self.frames.iter().enumerate() {
            for row in 0..fh {
                let src = row * fw * 4;
                let dst = (row * fw * n + i * fw) * 4;
                strip[dst..dst + fw * 4].copy_from_slice(&frame[src..src + fw * 4]);
            }
        }
        ((fw * n) as u32, fh as u32, strip)
    }
}

/// Rasterises the sprite for `id`.
pub fn sheet(id: SpriteId) -> SpriteSheet {
    sheets::sheet(id)
}

/// Rasterises the sprite for `id` with a hero's cloth dyed `dye` (one of
/// [`dyes`]). Sprites that aren't heroes come out as [`sheet`] does.
pub fn dyed_sheet(id: SpriteId, dye: [Rgba; 2]) -> SpriteSheet {
    sheets::dyed(id, Some(dye))
}

/// Whether `id` is a hero sprite a dye recolours.
pub fn takes_dye(id: SpriteId) -> bool {
    sheets::cloth(id).is_some()
}

/// How many facings a sprite that turns is drawn in: south (toward the
/// camera), south-east, east, north-east, north (away from it), north-west,
/// west and south-west, in that order, round the screen.
pub const FACINGS: usize = 8;

/// How many facings `id` is drawn in: [`FACINGS`] for a figure drawn from
/// every side of the isometric view, its frames one run per facing in the
/// order [`FACINGS`] gives, each run as long; 1 for a sprite drawn once and
/// mirrored to look left.
pub fn facings(id: SpriteId) -> usize {
    sheets::facings(id)
}

/// An outfit a hero can wear instead of their own look (a skin): drawn
/// from every side like the hero's own look, holding the same weapons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outfit {
    /// Tamrin as an Ashsteppe Rider: a tall pointed bronze helm trailing an
    /// ember tassel, a teal hood and fur trim, and bronze lamellar over a
    /// flared teal coat.
    Ashsteppe,
    /// Tamrin as the Ashen Bastion: a blackened great helm with a glowing
    /// visor slit, great round pauldrons rimmed in gold, ember seams and a
    /// short red tabard.
    AshenBastion,
    /// Tamrin as the Sky Wolf: a grey wolf's head worn as a hood over an
    /// open helm, its ears up and its muzzle over the brow, a wolf pelt for
    /// a cape with the tail swinging behind, a sky-blue tunic and silver
    /// studs.
    SkyWolf,
    /// Tozgun as the Snowveil Stalker: a white fur hood with a wolf-white
    /// ruff and a pale veil over the lower face, a snow-white mantle, a
    /// grey quiver of white-fletched arrows, frost-blue leathers.
    Snowveil,
    /// Tozgun as the Dune Falconer: a wide ivory turban with a rust band
    /// and a falcon feather, its loose end flying, a rust veil, a rust
    /// mantle striped in ochre over an indigo coat, a leather gauntlet.
    DuneFalconer,
    /// Odhan as the Storm Kam: a shaman's headdress of antlers and storm-
    /// blue feathers over a fringed veil, a deer-hide robe hung with bells
    /// and ribbons, bone beads instead of the gold sash.
    StormKam,
    /// Odhan as the Starweaver: a midnight-blue hat crowned with a silver
    /// crescent, a robe of night scattered with stars, a silver sash and a
    /// long silver beard.
    Starweaver,
    /// Yildra as the Crimson Fox: a red fox hood with tall black-tipped
    /// ears, a white scarf whose tails end in fox-tail tips, a russet
    /// jerkin and a black sash.
    CrimsonFox,
    /// Yildra as the Moonblade: silver hair in a high tail, a dark violet
    /// mask scarf, a black jerkin edged in silver and a crescent clasp.
    Moonblade,
    /// Taskurt as the Cave Bear: a brown bear's head worn over his helm,
    /// a heavy fur cloak, bronze armour and a shield painted with a claw.
    CaveBear,
    /// Taskurt as the Frost Warden: an ice-blue crystal helm with icicle
    /// horns, pale steel armour rimed white, a white cloak and a shield of
    /// ice.
    FrostWarden,
    /// Evrenya as the Ember Priestess: a crimson hood crowned with a ring
    /// of ember flames, black horns, a black robe with ember embroidery
    /// and a glowing ember clasp.
    EmberPriestess,
    /// Evrenya as the Moon Wyrm: a pale silver hood with long branching
    /// pearl horns, a night-blue mantle sewn with pale scales and a pale
    /// robe trimmed in silver.
    MoonWyrm,
}

impl Outfit {
    /// Every outfit, each hero's together.
    pub const ALL: [Outfit; 13] = [
        Outfit::Ashsteppe,
        Outfit::AshenBastion,
        Outfit::SkyWolf,
        Outfit::Snowveil,
        Outfit::DuneFalconer,
        Outfit::StormKam,
        Outfit::Starweaver,
        Outfit::CrimsonFox,
        Outfit::Moonblade,
        Outfit::CaveBear,
        Outfit::FrostWarden,
        Outfit::EmberPriestess,
        Outfit::MoonWyrm,
    ];
}

/// The sheet of `id` drawn in `outfit`, finished for the world like the
/// hero's own look (outfits take no dye), with the same frame size, count
/// and order as [`sheet`] gives `id`; `None` when `id` isn't one of the
/// sheets of the hero who wears `outfit`.
pub fn outfit_sheet(id: SpriteId, outfit: Outfit) -> Option<SpriteSheet> {
    sheets::outfit(id, outfit)
}

/// The colours of the cloth hero sprite `id` is drawn in, light then deep:
/// what a dye recolours.
pub fn own_cloth(id: SpriteId) -> Option<[Rgba; 2]> {
    sheets::cloth(id)
}

/// The colours of the dyes a hero's cloth can wear: light, then deep.
pub mod dyes {
    use crate::canvas::{Rgba, rgb};
    use crate::palette;

    pub const EMBER: [Rgba; 2] = [palette::RED, palette::MAROON];
    pub const FROST: [Rgba; 2] = [rgb(0x6ec3e8), rgb(0x2f6aa8)];
    pub const ROYAL: [Rgba; 2] = [palette::VIOLET, palette::PLUM];
    pub const GILDED: [Rgba; 2] = [palette::GOLD, rgb(0xb8862e)];
    pub const NIGHT: [Rgba; 2] = [rgb(0x3a3f5c), palette::COAL];
    pub const JADE: [Rgba; 2] = [rgb(0x45b39a), rgb(0x2a7a6a)];
    pub const ROSE: [Rgba; 2] = [rgb(0xe87aa4), rgb(0xa8406e)];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dye_recolours_every_hero_and_nothing_else() {
        for id in SpriteId::ALL {
            let own = sheet(id);
            let dyed = dyed_sheet(id, dyes::ROSE);
            if takes_dye(id) {
                assert_ne!(own, dyed, "{id:?} shows no cloth to dye");
            } else {
                assert_eq!(own, dyed, "{id:?} is not a hero");
            }
        }
        // Odhan's own robe is royal violet.
        assert_eq!(sheet(SpriteId::HeroIdleEmberseer), dyed_sheet(SpriteId::HeroIdleEmberseer, dyes::ROYAL));
    }

    #[test]
    fn every_sprite_rasterises_with_consistent_frames() {
        for id in SpriteId::ALL {
            let sheet = sheet(id);
            assert!(!sheet.frames.is_empty(), "{id:?} has no frames");
            let expected = (sheet.frame_width * sheet.frame_height * 4) as usize;
            assert!(sheet.frames.iter().all(|f| f.len() == expected), "{id:?} frame size mismatch");
            assert!(
                sheet.frames.iter().all(|f| f.chunks(4).any(|px| px[3] > 0)),
                "{id:?} has an empty frame"
            );
        }
    }

    /// The frame size each sprite promises the engine.
    fn documented_size(id: SpriteId) -> (u32, u32) {
        use SpriteId::*;
        match id {
            SlashArc | FlameCone | ShieldBash | BulwarkWard | ComboArc | ComboBurst => (24, 24),
            ShotGlow => (24, 12),
            ThrustStreak => (24, 8),
            GroundSlam | FlameNova | HammerQuake | HalberdSpin => (32, 32),
            CompanionHatchling | RimeHatchling | VoltaHatchling | MossbackHatchling | UmbraHatchling
            | AurelionHatchling => (12, 12),
            CompanionDrake | RimeDrake | VoltaDrake | MossbackDrake | UmbraDrake | AurelionDrake => (20, 20),
            SunBeam => (32, 8),
            DragonMoss | DragonFrost => (48, 48),
            DragonAshen | DragonFrostTrue | DragonAshenTrue => (64, 64),
            YetiChieftain | FrostShaman | DrownedCaptain | BogWitch | LeechMother => (32, 32),
            FogVeil => (128, 128),
            ChargeLane => (32, 8),
            IcePillar => (12, 20),
            Yeti | SandWurm | SandMound | DrownedKnight | ObsidianGolem => (20, 20),
            Tree | SnowPine | Cactus | DrownedTree | CharredTree => (16, 32),
            Ruin | SnowRuin | BleachedBones | SunkenRuin | AshenRuin => (16, 24),
            Firebolt | VenomSpit | FrostShard | MireDrop | AshFlame | SlingStone | Arrow | Bolt | Glaive
            | FireOrb | Knife | FlailBall | IceShard | Lightning | Spore | CurseBolt | EmberOrb | Heart
            | Spark | WhistleNote => (8, 8),
            Shadow => (12, 4),
            Glow => (16, 16),
            Relic | BossChest | Badge | BeaconCold | BeaconLit => (12, 12),
            Hearth => (16, 16),
            EmberCoal => (10, 10),
            ShrineStone => (6, 6),
            WarBanner | TamgaStone => (12, 16),
            BoonGlyphs => (24, 24),
            PadRing => (32, 32),
            PadKnob | PadGlyphs | GearGlyphs | GearIcons | UiIcons => (16, 16),
            Hydra => (32, 32),
            HydraHead | HydraStump | HydraScar => (16, 16),
            ScorpionQueen | TombGuardian | SandSerpent => (32, 32),
            TombBeam => (32, 8),
            SandSpit => (8, 8),
            ObsidianColossus | ImpLord | WraithQueen | LavaFlood => (32, 32),
            LavaCrack | AshGale => (32, 8),
            ImpPortal | SafeRing => (16, 16),
            GoblinKing | IceSentinel | DuneBreaker | ReedWatcher | CinderCaller => (32, 32),
            HeroPortraits | CooldownSweep => (32, 32),
            ChargeRing | FrostRing => (48, 48),
            ChainArc => (32, 8),
            SkyBolt => (16, 48),
            AimPointer => (7, 7),
            AimMark => (9, 9),
            HeroIdle
            | HeroWalk
            | HeroIdleGreatsword
            | HeroWalkGreatsword
            | HeroIdleSpear
            | HeroWalkSpear
            | HeroIdleRanger
            | HeroWalkRanger
            | HeroIdleRangerCrossbow
            | HeroWalkRangerCrossbow
            | HeroIdleRangerGlaive
            | HeroWalkRangerGlaive
            | HeroIdleEmberseer
            | HeroWalkEmberseer
            | HeroIdleEmberseerTome
            | HeroWalkEmberseerTome
            | HeroIdleEmberseerRod
            | HeroWalkEmberseerRod
            | HeroIdleDuelist
            | HeroWalkDuelist
            | HeroStrike
            | HeroStrikeGreatsword
            | HeroStrikeSpear
            | HeroStrikeRanger
            | HeroStrikeRangerCrossbow
            | HeroStrikeRangerGlaive
            | HeroStrikeEmberseer
            | HeroStrikeEmberseerTome
            | HeroStrikeEmberseerRod
            | HeroStrikeDuelist
            | HeroIdleDuelistKatana
            | HeroWalkDuelistKatana
            | HeroIdleDuelistKnives
            | HeroWalkDuelistKnives
            | HeroStrikeDuelistKatana
            | HeroStrikeDuelistKnives
            | HeroIdleBastion
            | HeroWalkBastion
            | HeroStrikeBastion
            | HeroIdleBastionHammer
            | HeroWalkBastionHammer
            | HeroStrikeBastionHammer
            | HeroIdleBastionHalberd
            | HeroWalkBastionHalberd
            | HeroStrikeBastionHalberd
            | HeroIdleWyrmcaller
            | HeroWalkWyrmcaller
            | HeroStrikeWyrmcaller
            | HeroIdleWyrmcallerWhistle
            | HeroWalkWyrmcallerWhistle
            | HeroStrikeWyrmcallerWhistle
            | HeroIdleWyrmcallerFlail
            | HeroWalkWyrmcallerFlail
            | HeroStrikeWyrmcallerFlail
            | HeroTumbleRanger
            | HeroTumbleRangerCrossbow
            | HeroTumbleRangerGlaive
            | MeteorMark
            | CompanionFledgling
            | RimeFledgling
            | VoltaFledgling
            | MossbackFledgling
            | UmbraFledgling
            | AurelionFledgling
            | Slime
            | Bat
            | Goblin
            | Wyrmling
            | FrostSlime
            | IceBat
            | SnowWolf
            | Scarab
            | MummyArcher
            | DuneScorpion
            | BogToad
            | Leech
            | Wisp
            | WispFaded
            | MagmaSlime
            | Imp
            | ImpFaded
            | AshWraith
            | TileGrass
            | TileTallGrass
            | TileFlowers
            | TileDirt
            | TileSand
            | TileWater
            | Rock
            | TileSnow
            | TileSnowReeds
            | TileSnowBlooms
            | TileFrozenEarth
            | TileSnowShore
            | TileIce
            | SnowRock
            | TileDune
            | TileDuneScrub
            | TileDuneBlooms
            | TileHardpan
            | TileOasisShore
            | TileOasis
            | SandRock
            | TileBog
            | TileMarshReeds
            | TileMarshMist
            | TileMud
            | TileMarshShore
            | TileDarkWater
            | MarshRock
            | TileBasalt
            | TileCinderScrub
            | TileAshfall
            | TileScorched
            | TileMoltenBank
            | TileLava
            | BasaltRock
            | PoisonPuddle
            | Puff
            | FirePatch
            | MossPatch
            | IcePatch
            | SlashWave => (16, 16),
        }
    }

    #[test]
    fn there_is_one_boon_icon_per_glyph() {
        assert_eq!(sheet(SpriteId::BoonGlyphs).frames.len(), BoonGlyph::ALL.len());
        assert!(BoonGlyph::ALL.iter().enumerate().all(|(i, glyph)| *glyph as usize == i));
    }

    #[test]
    fn there_is_one_pad_icon_per_glyph() {
        assert_eq!(sheet(SpriteId::PadGlyphs).frames.len(), PadGlyph::ALL.len());
        assert!(PadGlyph::ALL.iter().enumerate().all(|(i, glyph)| *glyph as usize == i));
    }

    #[test]
    fn there_is_one_gear_icon_per_glyph() {
        let sheet = sheet(SpriteId::GearGlyphs);
        assert_eq!(sheet.frames.len(), GearGlyph::ALL.len());
        assert!(GearGlyph::ALL.iter().enumerate().all(|(i, glyph)| *glyph as usize == i));
        for (frame, glyph) in sheet.frames.iter().zip(GearGlyph::ALL) {
            assert!(frame.chunks(4).filter(|px| px[3] > 0).count() > 30, "{glyph:?} is nearly empty");
        }
    }

    #[test]
    fn there_is_one_item_icon_per_picture_and_each_is_its_own() {
        let items = sheet(SpriteId::GearIcons);
        let slots = sheet(SpriteId::GearGlyphs);
        assert_eq!(items.frames.len(), GearIcon::ALL.len());
        assert!(GearIcon::ALL.iter().enumerate().all(|(i, icon)| *icon as usize == i));
        for (i, (frame, icon)) in items.frames.iter().zip(GearIcon::ALL).enumerate() {
            assert!(frame.chunks(4).filter(|px| px[3] > 0).count() > 30, "{icon:?} is nearly empty");
            for (other, icon2) in items.frames.iter().zip(GearIcon::ALL).skip(i + 1) {
                assert_ne!(frame, other, "{icon:?} looks the same as {icon2:?}");
            }
        }
        for (frame, icon) in items.frames.iter().zip(GearIcon::ALL) {
            assert!(!slots.frames.contains(frame), "{icon:?} is only its slot's glyph");
        }
    }

    #[test]
    fn there_is_one_ui_icon_per_picture_and_each_is_its_own() {
        let sheet = sheet(SpriteId::UiIcons);
        assert_eq!((sheet.frame_width, sheet.frame_height), (16, 16));
        assert_eq!(sheet.frames.len(), UiIcon::ALL.len());
        assert!(UiIcon::ALL.iter().enumerate().all(|(i, icon)| *icon as usize == i));
        for (i, (frame, icon)) in sheet.frames.iter().zip(UiIcon::ALL).enumerate() {
            assert_eq!(frame.len(), 16 * 16 * 4, "{icon:?} is not 16x16");
            assert!(frame.chunks(4).filter(|px| px[3] > 0).count() > 30, "{icon:?} is nearly empty");
            for (other, icon2) in sheet.frames.iter().zip(UiIcon::ALL).skip(i + 1) {
                assert_ne!(frame, other, "{icon:?} looks the same as {icon2:?}");
            }
        }
    }

    #[test]
    fn every_sprite_has_its_documented_size() {
        for id in SpriteId::ALL {
            let sheet = sheet(id);
            assert_eq!((sheet.frame_width, sheet.frame_height), documented_size(id), "{id:?}");
        }
    }

    #[test]
    fn ground_tiles_are_fully_opaque() {
        use SpriteId::*;
        for id in [
            TileGrass,
            TileTallGrass,
            TileFlowers,
            TileDirt,
            TileSand,
            TileWater,
            TileSnow,
            TileSnowReeds,
            TileSnowBlooms,
            TileFrozenEarth,
            TileSnowShore,
            TileIce,
            TileDune,
            TileDuneScrub,
            TileDuneBlooms,
            TileHardpan,
            TileOasisShore,
            TileOasis,
            TileBog,
            TileMarshReeds,
            TileMarshMist,
            TileMud,
            TileMarshShore,
            TileDarkWater,
            TileBasalt,
            TileCinderScrub,
            TileAshfall,
            TileScorched,
            TileMoltenBank,
            TileLava,
        ] {
            for (i, frame) in sheet(id).frames.iter().enumerate() {
                assert!(frame.chunks(4).all(|px| px[3] == 255), "{id:?} frame {i} has a see-through pixel");
            }
        }
    }

    /// Every hero look has a strike pose of its own, and it shows the blow:
    /// it differs from the look's idle frame.
    #[test]
    fn every_hero_look_has_its_own_strike_pose() {
        use SpriteId::*;
        let looks = [
            (HeroIdle, HeroStrike),
            (HeroIdleGreatsword, HeroStrikeGreatsword),
            (HeroIdleSpear, HeroStrikeSpear),
            (HeroIdleRanger, HeroStrikeRanger),
            (HeroIdleRangerCrossbow, HeroStrikeRangerCrossbow),
            (HeroIdleRangerGlaive, HeroStrikeRangerGlaive),
            (HeroIdleEmberseer, HeroStrikeEmberseer),
            (HeroIdleEmberseerTome, HeroStrikeEmberseerTome),
            (HeroIdleEmberseerRod, HeroStrikeEmberseerRod),
            (HeroIdleDuelist, HeroStrikeDuelist),
            (HeroIdleDuelistKatana, HeroStrikeDuelistKatana),
            (HeroIdleDuelistKnives, HeroStrikeDuelistKnives),
            (HeroIdleBastion, HeroStrikeBastion),
            (HeroIdleBastionHammer, HeroStrikeBastionHammer),
            (HeroIdleBastionHalberd, HeroStrikeBastionHalberd),
            (HeroIdleWyrmcaller, HeroStrikeWyrmcaller),
            (HeroIdleWyrmcallerWhistle, HeroStrikeWyrmcallerWhistle),
            (HeroIdleWyrmcallerFlail, HeroStrikeWyrmcallerFlail),
        ];
        let idles = SpriteId::ALL.iter().filter(|id| format!("{id:?}").starts_with("HeroIdle")).count();
        assert_eq!(idles, looks.len(), "a hero look without a strike pose");
        for (idle, strike) in looks {
            // One strike frame a facing for a look drawn once; a sheet drawn
            // from every side plays wind-up, swing and follow-through.
            let per_facing = if facings(strike) > 1 { 3 } else { 1 };
            assert_eq!(sheet(strike).frames.len(), per_facing * facings(strike), "{strike:?}");
            assert_ne!(sheet(strike).frames[0], sheet(idle).frames[0], "{strike:?} looks idle");
        }
    }

    /// The sheets the hero who wears `outfit` is drawn in: every sheet
    /// an outfit can redraw that is theirs.
    fn wearers_sheets(outfit: Outfit) -> Vec<SpriteId> {
        let wearer = sheets::wearer(outfit);
        SpriteId::ALL
            .into_iter()
            .filter(|&id| sheets::drawn_by(id).is_some_and(|(_, who)| who == wearer))
            .chain(
                (wearer == sheets::Wearer::Tozgun)
                    .then_some([
                        SpriteId::HeroTumbleRanger,
                        SpriteId::HeroTumbleRangerCrossbow,
                        SpriteId::HeroTumbleRangerGlaive,
                    ])
                    .into_iter()
                    .flatten(),
            )
            .collect()
    }

    /// Each outfit is drawn for exactly its hero's sheets, frame for frame
    /// as the hero's own look: the same size, count and so order of
    /// facings.
    #[test]
    fn outfits_cover_exactly_their_heros_sheets() {
        for outfit in Outfit::ALL {
            let theirs = wearers_sheets(outfit);
            assert!(theirs.len() >= 9, "{outfit:?}");
            for id in SpriteId::ALL {
                match outfit_sheet(id, outfit) {
                    Some(dressed) => {
                        assert!(theirs.contains(&id), "{outfit:?} drawn for {id:?}");
                        let own = sheet(id);
                        assert_eq!(
                            (dressed.frame_width, dressed.frame_height, dressed.frames.len()),
                            (own.frame_width, own.frame_height, own.frames.len()),
                            "{outfit:?} {id:?}"
                        );
                    }
                    None => assert!(!theirs.contains(&id), "{outfit:?} missing for {id:?}"),
                }
            }
        }
    }

    /// Every frame of an outfit looks unlike the hero's own look's frame
    /// and their other outfits', from every side and in every move.
    #[test]
    fn each_outfit_differs_from_the_own_look_and_the_others() {
        for outfit in Outfit::ALL {
            for id in wearers_sheets(outfit) {
                let own = sheet(id);
                let dressed = outfit_sheet(id, outfit).unwrap();
                let siblings: Vec<(Outfit, SpriteSheet)> = Outfit::ALL
                    .into_iter()
                    .filter(|&other| other != outfit && sheets::wearer(other) == sheets::wearer(outfit))
                    .map(|other| (other, outfit_sheet(id, other).unwrap()))
                    .collect();
                for (i, frame) in own.frames.iter().enumerate() {
                    assert_ne!(
                        &dressed.frames[i], frame,
                        "{outfit:?} {id:?} frame {i} looks like the own look"
                    );
                    for (other, theirs) in &siblings {
                        assert_ne!(
                            dressed.frames[i], theirs.frames[i],
                            "{outfit:?} {id:?} frame {i} looks like {other:?}"
                        );
                    }
                }
            }
        }
    }

    /// An outfit takes the world's finish like his own look: no dark outline
    /// round its shape, and no dye ever changes it.
    #[test]
    fn outfits_are_finished_like_the_own_look() {
        for outfit in Outfit::ALL {
            for id in wearers_sheets(outfit) {
                let dressed = outfit_sheet(id, outfit).unwrap();
                let (w, h) = (dressed.frame_width as i32, dressed.frame_height as i32);
                for pixels in &dressed.frames {
                    let alpha = |x: i32, y: i32| {
                        if x < 0 || y < 0 || x >= w || y >= h {
                            0
                        } else {
                            pixels[((y * w + x) * 4 + 3) as usize]
                        }
                    };
                    for y in 0..h {
                        for x in 0..w {
                            let i = ((y * w + x) * 4) as usize;
                            let color = [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]];
                            let rim = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                                .iter()
                                .any(|(dx, dy)| alpha(x + dx, y + dy) == 0);
                            if color[3] > 0 && rim {
                                assert_ne!(color, palette::OUTLINE, "{outfit:?} {id:?} at {x},{y}");
                            }
                        }
                    }
                }
            }
        }
    }

    /// A sheet drawn from every side holds the same run of frames for each
    /// of the eight facings: every hero's is idle 4 (each breath held two
    /// frames), walk 4 and strike 3.
    #[test]
    fn turning_sheets_hold_one_run_per_facing() {
        use SpriteId::*;
        let turning: Vec<SpriteId> = SpriteId::ALL.into_iter().filter(|&id| facings(id) > 1).collect();
        assert!(!turning.is_empty());
        for &id in &turning {
            let frames = sheet(id).frames.len();
            assert_eq!(facings(id), FACINGS, "{id:?}");
            assert_eq!(frames % FACINGS, 0, "{id:?} has {frames} frames");
            let per = frames / FACINGS;
            let name = format!("{id:?}");
            let expected = if name.starts_with("HeroStrike") { 3 } else { 4 };
            assert_eq!(per, expected, "{id:?}");
        }
        for id in [
            HeroIdle,
            HeroWalk,
            HeroStrike,
            HeroIdleGreatsword,
            HeroWalkGreatsword,
            HeroStrikeGreatsword,
            HeroIdleSpear,
            HeroWalkSpear,
            HeroStrikeSpear,
            HeroIdleWyrmcaller,
            HeroWalkWyrmcaller,
            HeroStrikeWyrmcaller,
            HeroIdleWyrmcallerWhistle,
            HeroWalkWyrmcallerWhistle,
            HeroStrikeWyrmcallerWhistle,
            HeroIdleWyrmcallerFlail,
            HeroWalkWyrmcallerFlail,
            HeroStrikeWyrmcallerFlail,
            HeroIdleBastion,
            HeroWalkBastion,
            HeroStrikeBastion,
            HeroIdleBastionHammer,
            HeroWalkBastionHammer,
            HeroStrikeBastionHammer,
            HeroIdleBastionHalberd,
            HeroWalkBastionHalberd,
            HeroStrikeBastionHalberd,
            HeroIdleDuelist,
            HeroWalkDuelist,
            HeroStrikeDuelist,
            HeroIdleDuelistKatana,
            HeroWalkDuelistKatana,
            HeroStrikeDuelistKatana,
            HeroIdleDuelistKnives,
            HeroWalkDuelistKnives,
            HeroStrikeDuelistKnives,
            HeroIdleEmberseer,
            HeroWalkEmberseer,
            HeroStrikeEmberseer,
            HeroIdleEmberseerTome,
            HeroWalkEmberseerTome,
            HeroStrikeEmberseerTome,
            HeroIdleEmberseerRod,
            HeroWalkEmberseerRod,
            HeroStrikeEmberseerRod,
            HeroIdleRanger,
            HeroWalkRanger,
            HeroStrikeRanger,
            HeroIdleRangerCrossbow,
            HeroWalkRangerCrossbow,
            HeroStrikeRangerCrossbow,
            HeroIdleRangerGlaive,
            HeroWalkRangerGlaive,
            HeroStrikeRangerGlaive,
        ] {
            assert!(turning.contains(&id), "{id:?} should turn");
        }
    }

    #[test]
    fn animated_actors_have_at_least_two_frames() {
        use SpriteId::*;
        for id in [
            HeroIdle,
            HeroWalk,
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
            PoisonPuddle,
            MagmaSlime,
            Imp,
            ImpFaded,
            ObsidianGolem,
            AshWraith,
            DragonMoss,
            DragonFrost,
            DragonAshen,
            YetiChieftain,
            FrostShaman,
            DragonFrostTrue,
            DrownedCaptain,
            BogWitch,
            LeechMother,
            MireDrop,
            ChargeLane,
            IcePillar,
            ObsidianColossus,
            ImpLord,
            WraithQueen,
            DragonAshenTrue,
            ImpPortal,
            LavaCrack,
        ] {
            assert!(sheet(id).frames.len() >= 2, "{id:?} does not animate");
        }
    }

    /// FNV-1a over every frame of the sprites, so a test can pin art down.
    fn fingerprint(ids: &[SpriteId]) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        for &id in ids {
            let sheet = sheet(id);
            for byte in sheet.frames.iter().flatten().chain(&sheet.frame_width.to_le_bytes()) {
                hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
            }
        }
        hash
    }

    /// Regression: Yarpak Woods' ground and obstacles stay pixel for pixel
    /// as redrawn for the 3D view in the world's colours, its flowers thinned
    /// out and the grass sparser for a calmer field (#338). A change
    /// to them should be on purpose: update the fingerprint with it.
    #[test]
    fn the_woods_ground_is_unchanged() {
        use SpriteId::*;
        let woods = [TileGrass, TileTallGrass, TileFlowers, TileDirt, TileSand, TileWater, Tree, Rock, Ruin];
        assert_eq!(fingerprint(&woods), 408_307_718_250_843_051);
    }

    /// Buzkar's monsters (#191) are drawn apart from the woods': the ice
    /// bat is the dusk bat's shape in other colours, and the yeti stands
    /// taller than every other lesser monster.
    #[test]
    fn buzkar_monsters_are_their_own() {
        use SpriteId::*;
        for (woods, snow) in [(Slime, FrostSlime), (Bat, IceBat), (Goblin, SnowWolf), (Wyrmling, Yeti)] {
            assert_ne!(sheet(woods).frames, sheet(snow).frames, "{snow:?}");
        }
        let (bat, ice) = (sheet(Bat), sheet(IceBat));
        assert_eq!(bat.frames.len(), ice.frames.len());
        for (bat, ice) in bat.frames.iter().zip(&ice.frames) {
            let alpha = |frame: &[u8]| frame.chunks(4).map(|px| px[3]).collect::<Vec<_>>();
            assert_eq!(alpha(bat), alpha(ice), "a palette swap keeps the shape");
        }
        let yeti = sheet(Yeti);
        for other in [Slime, Bat, Goblin, Wyrmling, FrostSlime, IceBat, SnowWolf] {
            assert!(yeti.frame_height > sheet(other).frame_height, "{other:?}");
        }
        assert_ne!(sheet(IcePatch).frames[0], sheet(MossPatch).frames[0]);
    }

    /// Buzkar's Yeti chieftain (#192) towers over the yeti it leads, its
    /// frames differ as it walks, and its charge lane points right: the
    /// chevrons sit in from the edges, which are drawn from end to end.
    #[test]
    fn the_yeti_chieftain_towers_over_its_yetis() {
        use SpriteId::*;
        let (chieftain, yeti) = (sheet(YetiChieftain), sheet(Yeti));
        assert!(chieftain.frame_height > yeti.frame_height && chieftain.frame_width > yeti.frame_width);
        assert_ne!(chieftain.frames[0], chieftain.frames[1]);
        let opaque = |frame: &[u8]| frame.chunks(4).filter(|px| px[3] > 0).count();
        assert!(opaque(&chieftain.frames[0]) > opaque(&yeti.frames[0]) * 2);
        let lane = sheet(ChargeLane);
        assert_ne!(lane.frames[0], lane.frames[1], "the chevrons march");
        for frame in &lane.frames {
            let alpha = |x: u32, y: u32| frame[((y * lane.frame_width + x) * 4 + 3) as usize];
            assert!(
                (0..lane.frame_width).any(|x| alpha(x, 0) > 0)
                    && (0..lane.frame_width).any(|x| alpha(x, 7) > 0)
            );
            assert!((0..lane.frame_width).any(|x| alpha(x, 4) > 0), "chevrons in the middle");
        }
    }

    /// Buzkar's later bosses (#192): the Frost shaman towers over the snow
    /// wolves it calls, its crystal blazes in its second frame, and Buzhan's
    /// true form is the Frost Drake grown to the Ashen Tyrant's size, in
    /// colours of its own. An ice pillar stands on its bottom edge.
    #[test]
    fn buzkar_bosses_are_drawn_apart() {
        use SpriteId::*;
        let opaque = |frame: &[u8]| frame.chunks(4).filter(|px| px[3] > 0).count();
        let (shaman, wolf) = (sheet(FrostShaman), sheet(SnowWolf));
        assert!(shaman.frame_height > wolf.frame_height);
        assert!(opaque(&shaman.frames[0]) > opaque(&wolf.frames[0]) * 2);
        assert_ne!(shaman.frames[0], shaman.frames[1]);
        assert_ne!(shaman.frames, sheet(BogWitch).frames);
        let (home, woods, tyrant) = (sheet(DragonFrostTrue), sheet(DragonFrost), sheet(DragonAshen));
        assert_eq!((home.frame_width, home.frame_height), (tyrant.frame_width, tyrant.frame_height));
        assert!(home.frame_width > woods.frame_width);
        assert_eq!(home.frames.len(), woods.frames.len());
        let pillar = sheet(IcePillar);
        let alpha = |x: u32, y: u32| pillar.frames[0][((y * pillar.frame_width + x) * 4 + 3) as usize];
        let bottom = pillar.frame_height - 1;
        assert!((0..pillar.frame_width).any(|x| alpha(x, bottom) > 0), "it stands on its bottom edge");
        assert!((0..pillar.frame_width).all(|x| alpha(x, 0) == 0), "with room above its tip");
        assert_ne!(pillar.frames[0], pillar.frames[1], "the glint moves");
    }

    /// Sazkara's bosses (#194) tower over the drowned knight, differ from
    /// one another and from frame to frame; the witch's fog is clear in
    /// the middle and thick at the edges.
    #[test]
    fn sazkara_bosses_tower_over_the_marsh() {
        use SpriteId::*;
        let opaque = |frame: &[u8]| frame.chunks(4).filter(|px| px[3] > 0).count();
        let knight = sheet(DrownedKnight);
        let bosses = [DrownedCaptain, BogWitch, LeechMother].map(sheet);
        for boss in &bosses {
            assert!(boss.frame_height > knight.frame_height);
            assert_ne!(boss.frames[0], boss.frames[1]);
            assert!(opaque(&boss.frames[0]) > opaque(&knight.frames[0]));
        }
        assert!(bosses[0].frames != bosses[1].frames && bosses[1].frames != bosses[2].frames);
        let fog = sheet(FogVeil);
        let alpha = |x: u32, y: u32| fog.frames[0][((y * fog.frame_width + x) * 4 + 3) as usize];
        let centre = fog.frame_width / 2;
        assert_eq!(alpha(centre, centre), 0, "the hero stands in the clear");
        assert_eq!(alpha(centre + FOG_CLEAR as u32 - 2, centre), 0);
        assert!(alpha(0, 0) > 150 && alpha(fog.frame_width - 1, centre) > 150, "thick at the edges");
    }

    /// Kumsar's ground is its own (#193): warm sand where the woods are
    /// green, and every one of its sprites differs from the woods' one it
    /// stands in for, in the same size.
    #[test]
    fn kumsar_paints_its_own_sandy_ground() {
        use SpriteId::*;
        let pairs = [
            (TileGrass, TileDune),
            (TileTallGrass, TileDuneScrub),
            (TileFlowers, TileDuneBlooms),
            (TileDirt, TileHardpan),
            (TileSand, TileOasisShore),
            (TileWater, TileOasis),
            (Tree, Cactus),
            (Rock, SandRock),
            (Ruin, BleachedBones),
        ];
        for (woods, dunes) in pairs {
            let (woods, dunes) = (sheet(woods), sheet(dunes));
            assert_eq!((woods.frame_width, woods.frame_height), (dunes.frame_width, dunes.frame_height));
            assert_ne!(woods.frames[0], dunes.frames[0]);
        }
        // Warm: on average redder than blue, and brighter than the woods' grass.
        let mean = |id: SpriteId| {
            let sheet = sheet(id);
            let pixels: Vec<&[u8]> = sheet.frames.iter().flat_map(|f| f.chunks(4)).collect();
            let channel = |c: usize| pixels.iter().map(|px| px[c] as f32).sum::<f32>() / pixels.len() as f32;
            [channel(0), channel(1), channel(2)]
        };
        let (dune, grass) = (mean(TileDune), mean(TileGrass));
        assert!(dune[0] > dune[2] + 50.0, "dunes should be warm: {dune:?}");
        assert!(dune.iter().sum::<f32>() > grass.iter().sum::<f32>() + 150.0);
        // Dune variants differ (their ripples shift), and the oasis ripples.
        let dunes = sheet(TileDune);
        assert!(dunes.frames.windows(2).all(|pair| pair[0] != pair[1]));
        let oasis = sheet(TileOasis);
        assert_eq!(oasis.frames.len(), 4);
        assert!(oasis.frames.windows(2).all(|pair| pair[0] != pair[1]));
    }

    /// Sazkara's ground is its own (#194): dark and murky where the woods
    /// are bright, and every one of its sprites differs from the woods',
    /// Buzkar's and Kumsar's one it stands in for, in the same size.
    #[test]
    fn sazkara_paints_its_own_murky_ground() {
        use SpriteId::*;
        let sets = [
            [TileGrass, TileSnow, TileDune, TileBog],
            [TileTallGrass, TileSnowReeds, TileDuneScrub, TileMarshReeds],
            [TileFlowers, TileSnowBlooms, TileDuneBlooms, TileMarshMist],
            [TileDirt, TileFrozenEarth, TileHardpan, TileMud],
            [TileSand, TileSnowShore, TileOasisShore, TileMarshShore],
            [TileWater, TileIce, TileOasis, TileDarkWater],
            [Tree, SnowPine, Cactus, DrownedTree],
            [Rock, SnowRock, SandRock, MarshRock],
            [Ruin, SnowRuin, BleachedBones, SunkenRuin],
        ];
        for [woods, snow, dunes, marsh] in sets {
            let marsh_sheet = sheet(marsh);
            for other in [woods, snow, dunes] {
                let other = sheet(other);
                assert_eq!(
                    (other.frame_width, other.frame_height),
                    (marsh_sheet.frame_width, marsh_sheet.frame_height)
                );
                assert_ne!(other.frames[0], marsh_sheet.frames[0], "{marsh:?}");
            }
        }
        let brightness = |id: SpriteId| {
            let sheet = sheet(id);
            let pixels: Vec<&[u8]> = sheet.frames.iter().flat_map(|f| f.chunks(4)).collect();
            pixels.iter().map(|px| px[0] as f32 + px[1] as f32 + px[2] as f32).sum::<f32>()
                / pixels.len() as f32
        };
        assert!(brightness(TileBog) < brightness(TileGrass) - 60.0, "the bog is darker than the meadow");
        assert!(brightness(TileDarkWater) < brightness(TileWater) - 80.0, "and its water darker");
        let water = sheet(TileDarkWater);
        assert_eq!(water.frames.len(), 4);
        assert!(water.frames.windows(2).all(|pair| pair[0] != pair[1]), "the dark water ripples");
    }

    /// Kulzar's ground is its own (#195): dark basalt where the woods are
    /// bright, lava brighter and warmer than any water, molten banks warm
    /// too, and every one of its sprites differs from each other realm's
    /// one it stands in for, in the same size.
    #[test]
    fn kulzar_paints_its_own_basalt_and_lava() {
        use SpriteId::*;
        let sets = [
            [TileGrass, TileSnow, TileDune, TileBog, TileBasalt],
            [TileTallGrass, TileSnowReeds, TileDuneScrub, TileMarshReeds, TileCinderScrub],
            [TileFlowers, TileSnowBlooms, TileDuneBlooms, TileMarshMist, TileAshfall],
            [TileDirt, TileFrozenEarth, TileHardpan, TileMud, TileScorched],
            [TileSand, TileSnowShore, TileOasisShore, TileMarshShore, TileMoltenBank],
            [TileWater, TileIce, TileOasis, TileDarkWater, TileLava],
            [Tree, SnowPine, Cactus, DrownedTree, CharredTree],
            [Rock, SnowRock, SandRock, MarshRock, BasaltRock],
            [Ruin, SnowRuin, BleachedBones, SunkenRuin, AshenRuin],
        ];
        for [woods, snow, dunes, marsh, caldera] in sets {
            let caldera_sheet = sheet(caldera);
            for other in [woods, snow, dunes, marsh] {
                let other = sheet(other);
                assert_eq!(
                    (other.frame_width, other.frame_height),
                    (caldera_sheet.frame_width, caldera_sheet.frame_height)
                );
                assert_ne!(other.frames[0], caldera_sheet.frames[0], "{caldera:?}");
            }
        }
        let mean = |id: SpriteId| {
            let sheet = sheet(id);
            let pixels: Vec<&[u8]> = sheet.frames.iter().flat_map(|f| f.chunks(4)).collect();
            let n = pixels.len() as f32;
            [0, 1, 2].map(|c| pixels.iter().map(|px| px[c] as f32).sum::<f32>() / n)
        };
        let sum = |rgb: [f32; 3]| rgb.iter().sum::<f32>();
        // Slate, darker than the grass but not black (#337).
        assert!(sum(mean(TileBasalt)) < sum(mean(TileGrass)) - 80.0, "the basalt is dark");
        let (lava, water, bank) = (mean(TileLava), mean(TileWater), mean(TileMoltenBank));
        assert!(sum(lava) > sum(water) + 50.0 && lava[0] > water[0] + 150.0, "the lava glows: {lava:?}");
        assert!(lava[0] > lava[2] + 150.0 && bank[0] > bank[2] + 100.0, "both burn hot: {lava:?} {bank:?}");
        let lava = sheet(TileLava);
        assert_eq!(lava.frames.len(), 4);
        assert!(lava.frames.windows(2).all(|pair| pair[0] != pair[1]), "the lava rolls");
    }

    /// Kulzar's monsters (#195) are drawn apart from the others: the
    /// obsidian golem as tall as the yeti, and the faded imp is the imp's
    /// own shape, barely there.
    #[test]
    fn kulzar_monsters_are_their_own() {
        use SpriteId::*;
        let kulzar = [MagmaSlime, Imp, ImpFaded, ObsidianGolem, AshWraith];
        let others = [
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
            BogToad,
            Leech,
            Wisp,
        ];
        for id in kulzar {
            for other in others.iter().chain(kulzar.iter().filter(|other| **other != id)) {
                assert_ne!(sheet(id).frames[0], sheet(*other).frames[0], "{id:?} looks like {other:?}");
            }
        }
        assert_eq!(sheet(ObsidianGolem).frame_height, sheet(Yeti).frame_height);
        let (imp, faded) = (sheet(Imp), sheet(ImpFaded));
        assert_eq!(imp.frames.len(), faded.frames.len());
        for (imp, faded) in imp.frames.iter().zip(&faded.frames) {
            let shape = |frame: &[u8]| frame.chunks(4).map(|px| px[3] > 0).collect::<Vec<_>>();
            assert_eq!(shape(imp), shape(faded), "blinking keeps the shape");
            assert!(faded.chunks(4).all(|px| px[3] < 128), "and it is barely there");
        }
    }

    /// Sazkara's monsters (#194) are drawn apart from the others: the
    /// leech is low and small, the drowned knight as tall as the yeti, and
    /// the faded wisp is the wisp's own shape, barely there.
    #[test]
    fn sazkara_monsters_are_their_own() {
        use SpriteId::*;
        let sazkara = [BogToad, Leech, DrownedKnight, Wisp, WispFaded];
        let others = [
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
        ];
        for id in sazkara {
            for other in others.iter().chain(sazkara.iter().filter(|other| **other != id)) {
                assert_ne!(sheet(id).frames[0], sheet(*other).frames[0], "{id:?} looks like {other:?}");
            }
        }
        assert_eq!(sheet(DrownedKnight).frame_height, sheet(Yeti).frame_height);
        let opaque = |id: SpriteId| sheet(id).frames[0].chunks(4).filter(|px| px[3] > 0).count();
        assert!(opaque(Leech) < opaque(BogToad) && opaque(BogToad) < opaque(DrownedKnight));
        let (wisp, faded) = (sheet(Wisp), sheet(WispFaded));
        assert_eq!(wisp.frames.len(), faded.frames.len());
        for (wisp, faded) in wisp.frames.iter().zip(&faded.frames) {
            let shape = |frame: &[u8]| frame.chunks(4).map(|px| px[3] > 0).collect::<Vec<_>>();
            assert_eq!(shape(wisp), shape(faded), "fading keeps the shape");
            assert!(faded.chunks(4).all(|px| px[3] < 128), "and it is barely there");
        }
    }

    /// Kumsar's monsters (#193) are drawn apart from the others: the scarab
    /// is the smallest of all, the sand wurm stands as tall as the yeti, and
    /// its mound is a sprite of its own.
    #[test]
    fn kumsar_monsters_are_their_own() {
        use SpriteId::*;
        let kumsar = [Scarab, MummyArcher, DuneScorpion, SandWurm, SandMound];
        let others = [Slime, Bat, Goblin, Wyrmling, FrostSlime, IceBat, Yeti, SnowWolf];
        for id in kumsar {
            for other in others.iter().chain(kumsar.iter().filter(|other| **other != id)) {
                assert_ne!(sheet(id).frames[0], sheet(*other).frames[0], "{id:?} looks like {other:?}");
            }
        }
        let opaque = |id: SpriteId| sheet(id).frames[0].chunks(4).filter(|px| px[3] > 0).count();
        for other in others {
            assert!(opaque(Scarab) < opaque(other), "{other:?} is smaller than the scarab");
        }
        assert_eq!(sheet(SandWurm).frame_height, sheet(Yeti).frame_height);
        assert!(opaque(SandMound) < opaque(SandWurm), "the mound is lower than the wurm reared up");
    }

    /// Buzkar's ground is its own: pale snow where the woods are green, and
    /// every one of its sprites differs from the woods' one it stands in for.
    #[test]
    fn buzkar_paints_its_own_snowy_ground() {
        use SpriteId::*;
        let pairs = [
            (TileGrass, TileSnow),
            (TileTallGrass, TileSnowReeds),
            (TileFlowers, TileSnowBlooms),
            (TileDirt, TileFrozenEarth),
            (TileSand, TileSnowShore),
            (TileWater, TileIce),
            (Tree, SnowPine),
            (Rock, SnowRock),
            (Ruin, SnowRuin),
        ];
        for (woods, snow) in pairs {
            let (woods, snow) = (sheet(woods), sheet(snow));
            assert_eq!((woods.frame_width, woods.frame_height), (snow.frame_width, snow.frame_height));
            assert_ne!(woods.frames[0], snow.frames[0]);
        }
        // Mostly pale and cool: on average brighter than the woods' grass,
        // and bluer than it is red.
        let mean = |id: SpriteId| {
            let sheet = sheet(id);
            let pixels: Vec<&[u8]> = sheet.frames.iter().flat_map(|f| f.chunks(4)).collect();
            let channel = |c: usize| pixels.iter().map(|px| px[c] as f32).sum::<f32>() / pixels.len() as f32;
            [channel(0), channel(1), channel(2)]
        };
        let (snow, grass) = (mean(TileSnow), mean(TileGrass));
        // A step below white, so the white creatures stand out (#338).
        assert!(snow.iter().all(|&c| c > 185.0), "snow should be pale: {snow:?}");
        assert!(snow[2] > snow[0] && snow.iter().sum::<f32>() > grass.iter().sum::<f32>() + 150.0);
        // The frozen pond glints: its frames differ, like the water's ripple.
        let ice = sheet(TileIce);
        assert_eq!(ice.frames.len(), 4);
        assert!(ice.frames.windows(2).all(|pair| pair[0] != pair[1]));
    }

    /// Yedra, the Hydra (#194): its body towers over the drowned knight and
    /// heaves from frame to frame; a head gapes in its second frame and is
    /// smaller than the body; a stump bleeds, and a burned one is charred
    /// apart from the raw stump.
    #[test]
    fn the_hydra_has_a_body_heads_and_stumps() {
        use SpriteId::*;
        let opaque = |frame: &[u8]| frame.chunks(4).filter(|px| px[3] > 0).count();
        let (body, head, stump, scar) = (sheet(Hydra), sheet(HydraHead), sheet(HydraStump), sheet(HydraScar));
        let knight = sheet(DrownedKnight);
        assert!(body.frame_height > knight.frame_height);
        assert!(opaque(&body.frames[0]) > opaque(&knight.frames[0]) * 2);
        for animated in [&body, &head, &stump] {
            assert_eq!(animated.frames.len(), 2);
            assert_ne!(animated.frames[0], animated.frames[1]);
        }
        assert!(opaque(&head.frames[0]) < opaque(&body.frames[0]));
        assert_ne!(scar.frames[0], stump.frames[0]);
        assert_ne!(head.frames[0], stump.frames[0]);
    }

    /// Kumsar's bosses (#193): each towers over the monsters of its realm
    /// and moves between its two frames; the beam is see-through at its
    /// edge and solid at its core, and the spit is a small clot.
    #[test]
    fn kumsars_bosses_tower_over_its_monsters() {
        use SpriteId::*;
        let opaque = |frame: &[u8]| frame.chunks(4).filter(|px| px[3] > 0).count();
        let scorpion = opaque(&sheet(DuneScorpion).frames[0]);
        for boss in [ScorpionQueen, TombGuardian, SandSerpent] {
            let boss = sheet(boss);
            assert_eq!(boss.frames.len(), 2);
            assert_ne!(boss.frames[0], boss.frames[1]);
            assert!(opaque(&boss.frames[0]) > scorpion * 3);
        }
        let beam = sheet(TombBeam);
        assert_ne!(beam.frames[0], beam.frames[1]);
        let alpha = |y: usize| beam.frames[0][(y * 32 + 5) * 4 + 3];
        assert!(alpha(3) > alpha(1), "the core outshines the edge");
        assert!(opaque(&sheet(SandSpit).frames[0]) < opaque(&sheet(Scarab).frames[0]) * 2);
    }

    /// The encore's own bosses (#359) are drawn at the size and frame count
    /// of the boss whose pattern each shares, so they fit its fighting
    /// pattern; each moves between its frames, and each has a shape of its
    /// own, unlike any other boss's or one another's.
    #[test]
    fn the_encore_bosses_are_their_own() {
        use SpriteId::*;
        let encore = [
            (GoblinKing, FrostShaman),
            (IceSentinel, TombGuardian),
            (DuneBreaker, ScorpionQueen),
            (ReedWatcher, TombGuardian),
            (CinderCaller, BogWitch),
        ];
        let shape = |frame: &[u8]| frame.chunks(4).map(|px| px[3] > 0).collect::<Vec<_>>();
        let bosses = [
            YetiChieftain,
            FrostShaman,
            DrownedCaptain,
            BogWitch,
            LeechMother,
            Hydra,
            ScorpionQueen,
            TombGuardian,
            SandSerpent,
            ObsidianColossus,
            ImpLord,
            WraithQueen,
            GoblinKing,
            IceSentinel,
            DuneBreaker,
            ReedWatcher,
            CinderCaller,
        ];
        for (own, borrowed) in encore {
            let (own_sheet, borrowed) = (sheet(own), sheet(borrowed));
            assert_eq!(
                (own_sheet.frame_width, own_sheet.frame_height, own_sheet.frames.len()),
                (borrowed.frame_width, borrowed.frame_height, borrowed.frames.len()),
                "{own:?}"
            );
            assert_ne!(own_sheet.frames[0], own_sheet.frames[1], "{own:?} moves");
            for other in bosses.into_iter().filter(|&other| other != own) {
                let other_sheet = sheet(other);
                if (other_sheet.frame_width, other_sheet.frame_height)
                    == (own_sheet.frame_width, own_sheet.frame_height)
                {
                    assert_ne!(
                        shape(&own_sheet.frames[0]),
                        shape(&other_sheet.frames[0]),
                        "{own:?} {other:?}"
                    );
                }
            }
        }
    }

    /// Each of the encore's bosses stands out on its realm's ground: under a
    /// quarter of its pixels are near the ground's own colour.
    #[test]
    fn the_encore_bosses_stand_out_on_their_ground() {
        use SpriteId::*;
        let grounds: [(SpriteId, [u8; 3]); 5] = [
            (GoblinKing, [0x4f, 0x7a, 0x3a]),
            (IceSentinel, [0xdf, 0xe6, 0xee]),
            (DuneBreaker, [0xc9, 0xa6, 0x6b]),
            (ReedWatcher, [0x3f, 0x5a, 0x4a]),
            (CinderCaller, [0x34, 0x31, 0x3c]),
        ];
        for (id, ground) in grounds {
            for frame in sheet(id).frames {
                let pixels: Vec<&[u8]> = frame.chunks(4).filter(|px| px[3] > 0).collect();
                let near = pixels
                    .iter()
                    .filter(|px| {
                        (0..3).map(|i| (i32::from(px[i]) - i32::from(ground[i])).abs()).sum::<i32>() < 60
                    })
                    .count();
                assert!(
                    near * 4 < pixels.len(),
                    "{id:?}: {near} of {} pixels melt into its ground",
                    pixels.len()
                );
            }
        }
    }

    /// The cooldown shade shrinks frame by frame as the move recharges,
    /// and the frame for what is left always rounds up.
    #[test]
    fn the_cooldown_sweep_shrinks_as_the_move_recharges() {
        let sweep = sheet(SpriteId::CooldownSweep);
        assert_eq!(sweep.frames.len(), COOLDOWN_SWEEP_FRAMES);
        let shaded = |frame: &[u8]| frame.chunks(4).filter(|px| px[3] > 0).count();
        for pair in sweep.frames.windows(2) {
            assert!(shaded(&pair[0]) < shaded(&pair[1]), "each step shades more");
        }
        // The first frame shades the last sixteenth: left of twelve o'clock.
        let first = &sweep.frames[0];
        let at = |x: usize, y: usize| first[(y * 32 + x) * 4 + 3];
        assert!(at(13, 4) > 0 && at(19, 4) == 0, "shade just before twelve, none just after");

        assert_eq!(cooldown_sweep_frame(0.0), None);
        assert_eq!(cooldown_sweep_frame(-1.0), None);
        assert_eq!(cooldown_sweep_frame(f32::NAN), None);
        assert_eq!(cooldown_sweep_frame(0.001), Some(0));
        assert_eq!(cooldown_sweep_frame(1.0 / 16.0), Some(0));
        assert_eq!(cooldown_sweep_frame(0.07), Some(1));
        assert_eq!(cooldown_sweep_frame(0.5), Some(7));
        assert_eq!(cooldown_sweep_frame(1.0), Some(15));
        assert_eq!(cooldown_sweep_frame(3.0), Some(15));
    }

    /// The charge ring lights more of itself frame by frame, clockwise from
    /// the top, and only the last frame closes it.
    #[test]
    fn the_charge_ring_fills_clockwise_from_the_top() {
        let ring = sheet(SpriteId::ChargeRing);
        assert_eq!(ring.frames.len(), CHARGE_RING_FRAMES);
        let lit = |frame: &[u8]| frame.chunks(4).filter(|px| px[3] > 0).count();
        for pair in ring.frames.windows(2) {
            assert!(lit(&pair[0]) < lit(&pair[1]), "each step lights more");
        }
        let first = &ring.frames[0];
        let at = |x: usize, y: usize| first[(y * 48 + x) * 4 + 3];
        assert!(at(26, 1) > 0 && at(21, 1) == 0, "lit just after twelve, dark just before");
        assert_eq!(at(24, 24), 0, "the middle is left for the badge");

        assert_eq!(charge_ring_frame(0.0), None);
        assert_eq!(charge_ring_frame(f32::NAN), None);
        assert_eq!(charge_ring_frame(0.04), None);
        assert_eq!(charge_ring_frame(1.0 / 24.0), Some(0));
        assert_eq!(charge_ring_frame(0.5), Some(11));
        assert_eq!(charge_ring_frame(0.99), Some(22), "never closed before it is ready");
        assert_eq!(charge_ring_frame(1.0), Some(23));
        assert_eq!(charge_ring_frame(3.0), Some(23));
    }

    /// Kulzar's bosses (#195) tower over its golems and move between their
    /// frames; the Ash Lord is drawn at the Ashen Tyrant's size but apart
    /// from him; the crack and the gale glow hotter at their heart than at
    /// their edge, the flood is round and the safe ring is hollow.
    #[test]
    fn kulzars_bosses_tower_over_its_golems() {
        use SpriteId::*;
        let opaque = |frame: &[u8]| frame.chunks(4).filter(|px| px[3] > 0).count();
        let golem = opaque(&sheet(ObsidianGolem).frames[0]);
        for boss in [ObsidianColossus, ImpLord, WraithQueen] {
            let boss = sheet(boss);
            assert_eq!(boss.frames.len(), 2);
            assert_ne!(boss.frames[0], boss.frames[1]);
            assert!(opaque(&boss.frames[0]) > golem, "{boss:?}");
        }
        let (home, tyrant) = (sheet(DragonAshenTrue), sheet(DragonAshen));
        assert_eq!((home.frame_width, home.frame_height), (tyrant.frame_width, tyrant.frame_height));
        assert_eq!(home.frames.len(), tyrant.frames.len());
        assert_ne!(home.frames[0], tyrant.frames[0]);
        for strip in [LavaCrack, AshGale, ImpPortal, LavaFlood] {
            let strip = sheet(strip);
            assert_ne!(strip.frames[0], strip.frames[1], "{strip:?}");
        }
        let gale = sheet(AshGale);
        let at = |y: usize| gale.frames[0][(y * 32 + 5) * 4 + 3];
        assert!(at(3) > at(1), "the gale burns hottest at its heart");
        let flood = sheet(LavaFlood);
        assert_eq!(flood.frames[0][3], 0, "the flood is round: its corner is clear");
        let ring = sheet(SafeRing);
        let centre = (8 * 16 + 8) * 4 + 3;
        assert_eq!(ring.frames[0][centre], 0, "the safe ring is hollow");
        assert!(opaque(&ring.frames[0]) > 20);
    }

    #[test]
    fn strips_place_frames_side_by_side() {
        let mut a = Canvas::new(2, 1);
        a.set(0, 0, [1, 2, 3, 255]);
        let mut b = Canvas::new(2, 1);
        b.set(1, 0, [9, 8, 7, 255]);
        let (w, h, px) = SpriteSheet::from_frames(vec![a, b]).to_strip();
        assert_eq!((w, h), (4, 1));
        assert_eq!(&px[0..4], &[1, 2, 3, 255]);
        assert_eq!(&px[12..16], &[9, 8, 7, 255]);
    }
}
