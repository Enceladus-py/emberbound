//! [`SpriteId`]: the name of every sprite in the game, and the list of
//! them all.

#[cfg(doc)]
use crate::{
    BoonGlyph, FOG_CLEAR, GearGlyph, GearIcon, PadGlyph, PortraitBust, PortraitFace, UiIcon,
    charge_ring_frame, cooldown_sweep_frame, portrait_frame,
};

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
    /// Each look's deeds ([`crate::Deed`]): a dash, a flinch and a fall, from
    /// every side (24x24, the hero in the middle as large as ever).
    HeroDeed,
    HeroDeedGreatsword,
    HeroDeedSpear,
    HeroDeedRanger,
    HeroDeedRangerCrossbow,
    HeroDeedRangerGlaive,
    HeroDeedEmberseer,
    HeroDeedEmberseerTome,
    HeroDeedEmberseerRod,
    HeroDeedDuelist,
    HeroDeedDuelistKatana,
    HeroDeedDuelistKnives,
    HeroDeedBastion,
    HeroDeedBastionHammer,
    HeroDeedBastionHalberd,
    HeroDeedWyrmcaller,
    HeroDeedWyrmcallerWhistle,
    HeroDeedWyrmcallerFlail,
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
    /// Where the hero's own meteor or star lands: the same ring in the pale
    /// blue of what strikes for them, so it never says "step off" (16x16).
    OwnMark,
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
    // --- Newer lesser monsters, two a realm (16x16, #598) ---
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
    /// Worn flagstones: the undercity's floor.
    TileHall,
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
    /// A link of the chain between her and the ball.
    ChainLink,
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
    /// 12x12 lore scroll (#548): rolled parchment under a red ribbon, with a
    /// gleam that runs along it.
    LoreScroll,
    /// 16x16 wandering goblin merchant (#558), facing right: jade-skinned
    /// under a straw hat, a great pack on their back. Walking.
    GoblinMerchant,
    /// The same, standing: beckoning the hero over.
    GoblinMerchantIdle,
    /// The same, shaking their head.
    GoblinMerchantRefuse,
    /// 12x12 signs of what the merchant carries, a frame a ware in the order
    /// of the domain's `merchant::Ware`: a red draught, a die, a chest. Shown
    /// over their head.
    MerchantWares,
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
    /// 10x10 piece of a broken bronze mirror, of a Shards objective (it
    /// glints).
    MirrorShard,
    /// 12x16 iron cage with an eagle in it, of a Captive objective (the
    /// eagle beats its wings).
    EagleCage,
    /// 12x12 chest in chains under a red seal, of a Cache objective (the
    /// seal glows).
    SealedHoard,
    /// 10x12 marsh light of a Wisp objective: a cold flame over the water
    /// (it flickers).
    MarshLight,
    /// 20x14 den of a lair (#567): dark, then with eyes aglow (two frames).
    Lair,
    /// 10x10 morsel a lair's guards leave, pale to be tinted (it glows).
    Morsel,
    /// The wishing tree (#615), and a ribbon at its side.
    WishingTree,
    WishRibbon,
    /// The balbal, a carved stone for a fallen hero (#627).
    Balbal,
    /// A horse of the wild herd, at a gallop (#633).
    Horse,
    /// A hoofprint: the herd will run here.
    Hoofprint,
    /// A ring on the ground, white to be tinted, that fills clockwise over
    /// [`crate::CHARGE_RING_FRAMES`] frames: a wishing ribbon being tied.
    WishRing,
    // --- The Hearth camp (#424) ---
    /// 16x16 Smith of the Hearth camp at work: idle, then talking.
    SmithIdle,
    /// The same, talking.
    SmithTalk,
    /// 16x16 Quartermaster with his ledger: idle, then talking.
    QuartermasterIdle,
    /// The same, talking.
    QuartermasterTalk,
    /// 16x16 Alchemist stirring: idle, then talking.
    AlchemistIdle,
    /// The same, talking.
    AlchemistTalk,
    /// 16x16 Tailor with a bolt of cloth: idle, then talking.
    TailorIdle,
    /// The same, talking.
    TailorTalk,
    /// 16x16 Chronicler writing: idle, then talking.
    ChroniclerIdle,
    /// The same, talking.
    ChroniclerTalk,
    /// 16x16 Storyteller with a lute (#548): idle, then talking.
    StorytellerIdle,
    /// The same, talking.
    StorytellerTalk,
    /// 16x16 Dragon keeper with a fish: idle, then talking.
    KeeperIdle,
    /// The same, talking.
    KeeperTalk,
    /// 32x32 great fire in the middle of the camp.
    CampFire,
    /// 16x16 anvil: cold, then glowing for each Forge branch (Blade, Hearth, Ember).
    CampAnvil,
    /// 32x20 table the gear worn lies on.
    CampRack,
    /// 20x20 bubbling cauldron.
    CampCauldron,
    /// 28x16 dye vats.
    CampVats,
    /// 16x20 lectern with an open book.
    CampLectern,
    /// 24x24 dragons' perch and nest.
    CampRoost,
    /// 40x48 realm gate: a stone arch, its marks pulsing.
    CampGate,
    /// 24x24 board the daily missions are posted on: fresh, then done.
    CampBoard,
    /// 32x28 stairs down to the undercity under a stone arch (#549), a lamp
    /// either side: two frames.
    CampStairs,
    /// 36x14 stone foot a foe's statue stands on in the undercity.
    StatuePlinth,
    /// 24x30 cloth over a statue of a foe not beaten yet.
    StatueCloth,
    /// 48x48 of the undercity's wall, tiling both ways.
    HallWall,
    /// 48x48 gate in that wall: its bars down, then open.
    HallGate,
    /// 24x34 light in the realm gate, in greys, tinted by the realm.
    CampPortal,
    /// 40x32 felt yurt.
    CampYurt,
    /// 16x20 signpost, its arm pointing right.
    CampSign,
    /// 40x32 trader's stall under a striped awning.
    CampStall,
    /// 20x14 bale of hay.
    CampHay,
    /// 8x10 potion bottles, one frame for each potion.
    CampBottles,
    /// 10x26 torch beside the path to the cliff (#447), unlit.
    CampTorch,
    /// The same, burning.
    CampTorchLit,
    // --- The Forge's skill tree (#423) ---
    /// 16x16 picture of each node, in the tree's order.
    ForgeNodes,
    /// 40x40 stones of the nodes' medallions: small, notable, keystone and
    /// start, dull and then polished.
    ForgeStones,
    /// 40x40 rims of the medallions, by kind, in greys, tinted by the branch.
    ForgeRims,
    /// 56x56 glow round a node to buy next, in white, tinted.
    ForgeHalo,
    /// 64x64 emblems of the three branches, in greys, tinted.
    ForgeEmblems,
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
    /// 11x11 icons for the maps, the arrows at the screen's edges and the
    /// objectives, one frame per [`MapIcon`], in its order, in their own
    /// colours.
    MapIcons,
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
    /// 40x40 button to talk to someone of the Hearth camp with: each
    /// [`TalkFace`], up and pressed; [`talk_frame`] finds one.
    TalkButton,
    /// 78x20 name the credits thank, in its own lettering with a red heart.
    ThanksName,
}

impl SpriteId {
    pub const ALL: [SpriteId; 337] = [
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
        SpriteId::OwnMark,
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
        SpriteId::Boar,
        SpriteId::Drummer,
        SpriteId::IceThrower,
        SpriteId::FrostSprite,
        SpriteId::Vulture,
        SpriteId::BurstBeetle,
        SpriteId::Mosquito,
        SpriteId::Crocodile,
        SpriteId::EmberHound,
        SpriteId::CinderBomb,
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
        SpriteId::TileHall,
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
        SpriteId::ChainLink,
        SpriteId::IceShard,
        SpriteId::Lightning,
        SpriteId::Spore,
        SpriteId::CurseBolt,
        SpriteId::SunBeam,
        SpriteId::EmberOrb,
        SpriteId::Heart,
        SpriteId::BossChest,
        SpriteId::LoreScroll,
        SpriteId::GoblinMerchant,
        SpriteId::GoblinMerchantIdle,
        SpriteId::GoblinMerchantRefuse,
        SpriteId::MerchantWares,
        SpriteId::Relic,
        SpriteId::Hearth,
        SpriteId::EmberCoal,
        SpriteId::BeaconCold,
        SpriteId::BeaconLit,
        SpriteId::ShrineStone,
        SpriteId::WarBanner,
        SpriteId::TamgaStone,
        SpriteId::MirrorShard,
        SpriteId::EagleCage,
        SpriteId::SealedHoard,
        SpriteId::MarshLight,
        SpriteId::Lair,
        SpriteId::Morsel,
        SpriteId::WishingTree,
        SpriteId::WishRibbon,
        SpriteId::Balbal,
        SpriteId::Horse,
        SpriteId::Hoofprint,
        SpriteId::WishRing,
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
        SpriteId::CampFire,
        SpriteId::CampAnvil,
        SpriteId::CampRack,
        SpriteId::CampCauldron,
        SpriteId::CampVats,
        SpriteId::CampLectern,
        SpriteId::CampRoost,
        SpriteId::CampGate,
        SpriteId::CampBoard,
        SpriteId::CampStairs,
        SpriteId::StatuePlinth,
        SpriteId::StatueCloth,
        SpriteId::HallWall,
        SpriteId::HallGate,
        SpriteId::CampPortal,
        SpriteId::CampYurt,
        SpriteId::CampSign,
        SpriteId::CampStall,
        SpriteId::CampHay,
        SpriteId::CampBottles,
        SpriteId::CampTorch,
        SpriteId::CampTorchLit,
        SpriteId::ForgeNodes,
        SpriteId::ForgeStones,
        SpriteId::ForgeRims,
        SpriteId::ForgeHalo,
        SpriteId::ForgeEmblems,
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
        SpriteId::MapIcons,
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
        SpriteId::TalkButton,
        SpriteId::ThanksName,
    ];
}
