use super::*;

mod bosses;
mod heroes;
mod realms;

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
        assert!(sheet.frames.iter().all(|f| f.chunks(4).any(|px| px[3] > 0)), "{id:?} has an empty frame");
    }
}

/// The frame size each sprite promises the engine.
fn documented_size(id: SpriteId) -> (u32, u32) {
    use SpriteId::*;
    match id {
        HeroDeed
        | HeroDeedGreatsword
        | HeroDeedSpear
        | HeroDeedRanger
        | HeroDeedRangerCrossbow
        | HeroDeedRangerGlaive
        | HeroDeedEmberseer
        | HeroDeedEmberseerTome
        | HeroDeedEmberseerRod
        | HeroDeedDuelist
        | HeroDeedDuelistKatana
        | HeroDeedDuelistKnives
        | HeroDeedBastion
        | HeroDeedBastionHammer
        | HeroDeedBastionHalberd
        | HeroDeedWyrmcaller
        | HeroDeedWyrmcallerWhistle
        | HeroDeedWyrmcallerFlail => (24, 24),
        SlashArc | FlameCone | ShieldBash | BulwarkWard | ComboArc | ComboBurst => (24, 24),
        ShotGlow => (24, 12),
        ThrustStreak => (24, 8),
        GroundSlam | FlameNova | HammerQuake | HalberdSpin => (32, 32),
        CompanionHatchling | RimeHatchling | VoltaHatchling | MossbackHatchling | UmbraHatchling
        | AurelionHatchling => (18, 18),
        CompanionFledgling | RimeFledgling | VoltaFledgling | MossbackFledgling | UmbraFledgling
        | AurelionFledgling => (26, 26),
        CompanionDrake | RimeDrake | VoltaDrake | MossbackDrake | UmbraDrake | AurelionDrake => (28, 28),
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
        | FireOrb | Knife | FlailBall | ChainLink | IceShard | Lightning | Spore | CurseBolt | EmberOrb
        | Heart | Spark | WhistleNote => (8, 8),
        Shadow => (12, 4),
        Glow => (16, 16),
        Relic | BossChest | LoreScroll | MerchantWares | SealedHoard | Badge | BeaconCold | BeaconLit => {
            (12, 12)
        }
        Hearth => (16, 16),
        EmberCoal | MirrorShard | Morsel => (10, 10),
        Lair => (20, 14),
        WishingTree => (30, 34),
        WishRibbon => (12, 16),
        Balbal => (14, 22),
        Horse => (24, 17),
        Hoofprint => (12, 12),
        WishRing => (32, 32),
        ShrineStone => (6, 6),
        ForgeNodes => (16, 16),
        ForgeStones | ForgeRims => (40, 40),
        ForgeHalo => (56, 56),
        ForgeEmblems => (64, 64),
        SmithIdle | SmithTalk | QuartermasterIdle | QuartermasterTalk | AlchemistIdle | AlchemistTalk
        | TailorIdle | TailorTalk | ChroniclerIdle | ChroniclerTalk | StorytellerIdle | StorytellerTalk
        | KeeperIdle | KeeperTalk | CampAnvil | GoblinMerchant | GoblinMerchantIdle
        | GoblinMerchantRefuse => (16, 16),
        CampFire => (32, 32),
        CampRack => (32, 20),
        CampCauldron => (20, 20),
        CampVats => (28, 16),
        CampLectern => (16, 20),
        CampRoost | CampBoard => (24, 24),
        CampStairs => (32, 28),
        StatuePlinth => (36, 14),
        StatueCloth => (24, 30),
        HallWall | HallGate => (48, 48),
        CampGate => (40, 48),
        CampPortal => (24, 34),
        CampYurt | CampStall => (40, 32),
        CampSign => (16, 20),
        CampHay => (20, 14),
        CampBottles => (8, 10),
        CampTorch | CampTorchLit => (10, 26),
        WarBanner | TamgaStone | EagleCage => (12, 16),
        MarshLight => (10, 12),
        BoonGlyphs => (24, 24),
        PadRing => (32, 32),
        MapIcons => (11, 11),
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
        TalkButton => (40, 40),
        ThanksName => (78, 20),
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
        | OwnMark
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
        | TileHall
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
fn there_is_one_map_icon_per_picture_and_each_reads_on_any_ground() {
    let sheet = sheet(SpriteId::MapIcons);
    assert_eq!(sheet.frames.len(), MapIcon::ALL.len());
    assert!(MapIcon::ALL.iter().enumerate().all(|(i, icon)| *icon as usize == i));
    for (i, (frame, icon)) in sheet.frames.iter().zip(MapIcon::ALL).enumerate() {
        let solid = |x: i32, y: i32| {
            (0..11).contains(&x) && (0..11).contains(&y) && frame[((y * 11 + x) * 4 + 3) as usize] > 0
        };
        let luma =
            |px: &[u8]| 0.2126 * f32::from(px[0]) + 0.7152 * f32::from(px[1]) + 0.0722 * f32::from(px[2]);
        let painted: Vec<&[u8]> = frame.chunks(4).filter(|px| px[3] > 0).collect();
        assert!(painted.len() > 20, "{icon:?} is nearly empty");
        // Dark enough at its rim for snow, light enough within for basalt.
        assert!(painted.iter().filter(|px| luma(px) < 45.0).count() > 10, "{icon:?} has no dark rim");
        assert!(painted.iter().filter(|px| luma(px) > 90.0).count() > 4, "{icon:?} is all dark");
        assert!((0..11).any(|y| (0..11).any(|x| solid(x, y))));
        for (other, icon2) in sheet.frames.iter().zip(MapIcon::ALL).skip(i + 1) {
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
        TileHall,
        TileMoltenBank,
        TileLava,
    ] {
        for (i, frame) in sheet(id).frames.iter().enumerate() {
            assert!(frame.chunks(4).all(|px| px[3] == 255), "{id:?} frame {i} has a see-through pixel");
        }
    }
}

#[test]
fn animated_actors_have_at_least_two_frames() {
    use SpriteId::*;
    for id in [
        HeroIdle,
        HeroWalk,
        GoblinMerchant,
        GoblinMerchantIdle,
        GoblinMerchantRefuse,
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

#[test]
fn strips_place_frames_side_by_side() {
    let mut a = Canvas::new(2, 1);
    a.set(0, 0, [1, 2, 3, 255]);
    let mut b = Canvas::new(2, 1);
    b.set(1, 0, [9, 8, 7, 255]);
    let (w, h, px) = SpriteSheet::from_frames(vec![a, b]).to_image();
    assert_eq!((w, h), (4, 1));
    assert_eq!(&px[0..4], &[1, 2, 3, 255]);
    assert_eq!(&px[12..16], &[9, 8, 7, 255]);
}

/// A sheet too wide for a phone's GPU goes on in rows below, and none is
/// larger than every device can hold.
#[test]
fn wide_sheets_are_laid_out_in_rows() {
    let frames = (0..5u8)
        .map(|i| {
            let mut frame = Canvas::new(1000, 1);
            frame.set(1, 0, [i + 1, 0, 0, 255]);
            frame
        })
        .collect();
    let sheet = SpriteSheet::from_frames(frames);
    assert_eq!(sheet.grid(), (2, 3));
    let (w, h, px) = sheet.to_image();
    assert_eq!((w, h), (2000, 3));
    let at = |x: usize, y: usize| px[(y * 2000 + x) * 4];
    assert_eq!([at(1, 0), at(1001, 0), at(1, 1), at(1001, 1), at(1, 2), at(1001, 2)], [1, 2, 3, 4, 5, 0]);
    for id in SpriteId::ALL {
        let sheet = crate::sheet(id);
        let (columns, rows) = sheet.grid();
        assert!(columns * sheet.frame_width <= 2048 && rows * sheet.frame_height <= 2048, "{id:?}");
    }
}

/// The Talk button's faces all differ, only the lit ones glow past the
/// token, and a press moves the face but not the edge it stands on.
#[test]
fn the_talk_button_lights_up_and_sinks() {
    let button = sheet(SpriteId::TalkButton);
    assert_eq!(button.frames.len(), TalkFace::ALL.len() * 2);
    for (i, frame) in button.frames.iter().enumerate() {
        assert!(button.frames[i + 1..].iter().all(|other| other != frame), "frame {i} is drawn twice");
    }
    let alpha =
        |face, pressed, x: usize, y: usize| button.frames[talk_frame(face, pressed)][(y * 40 + x) * 4 + 3];
    for face in TalkFace::ALL {
        let lit = face != TalkFace::Quiet;
        assert_eq!(alpha(face, false, 0, 20) > 0, lit, "{face:?}: the fire's glow");
        for pressed in [false, true] {
            assert_eq!(alpha(face, pressed, 20, 37), 255, "{face:?}: its foot stays put");
        }
    }
}
