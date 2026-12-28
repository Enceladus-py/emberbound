//! The bosses of each realm and the encore.

use super::*;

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
            (0..lane.frame_width).any(|x| alpha(x, 0) > 0) && (0..lane.frame_width).any(|x| alpha(x, 7) > 0)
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
        assert!(boss.frames.len() >= 2);
        assert_ne!(boss.frames[0], boss.frames[1]);
        // The queen is narrow head on: her side is what towers.
        let most = boss.frames.iter().map(|frame| opaque(frame)).max();
        assert!(most > Some(scorpion * 3));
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
                assert_ne!(shape(&own_sheet.frames[0]), shape(&other_sheet.frames[0]), "{own:?} {other:?}");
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
        assert!(boss.frames.len() >= 2);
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
