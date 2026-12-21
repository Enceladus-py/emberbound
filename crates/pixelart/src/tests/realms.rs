//! Each realm's own ground and monsters.

use super::*;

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
        pixels.iter().map(|px| px[0] as f32 + px[1] as f32 + px[2] as f32).sum::<f32>() / pixels.len() as f32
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
    let others =
        [Slime, Bat, Goblin, Wyrmling, FrostSlime, IceBat, Yeti, SnowWolf, Scarab, MummyArcher, DuneScorpion];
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
