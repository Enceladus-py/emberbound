//! Ground tiles. Everything is drawn through [`Tile::put`], which wraps
//! around the 16x16 tile, so details crossing an edge continue on the other
//! side and every tile repeats seamlessly next to itself and its variants.
//!
//! Each realm paints the same kinds of ground in colours of its own: Yarpak
//! Woods' green meadows ([`WOODS`]), Buzkar's snowfields ([`SNOW`]),
//! Kumsar's dunes ([`DUNES`]), Sazkara's marsh ([`MARSH`]) and Kulzar's
//! basalt and lava ([`CALDERA`]).
//!
//! The ground is drawn for the 3D view: deep colours with close shades
//! and sparse detail, so a field reads as calm and the characters stand
//! out on it. The sun and sky shade it in 3D.

use super::hash;
use crate::canvas::{Canvas, Rgba, rgb};
use crate::palette::{
    BARK_DARK, BLUE, COAL, CORAL, CREAM, DRIFT, DRIFT_DEEP, DRIFT_SHADE, DUNE, DUNE_CREST, DUNE_TROUGH,
    FROST, GOLD, ICE, LAGOON, LAGOON_CREST, LAGOON_DEEP, LAGOON_FOAM, LEAF, MAROON, MEADOW, MEADOW_DEEP,
    MEADOW_LIGHT, MEADOW_SHADE, NEEDLE, ORANGE, PATH, PATH_DARK, PATH_LIGHT, PEBBLE, PEBBLE_DARK,
    PEBBLE_LIGHT, PEBBLE_TOP, RED, SAND_LIGHT, SHORE, SHORE_DARK, SHORE_LIGHT, SKY, STONE, STONE_DARK, TAN,
    TRUNK, TRUNK_DARK, VIOLET, WHITE,
};

const SIZE: i32 = 16;
const VARIANTS: u32 = 4;

struct Tile(Canvas);

impl Tile {
    fn filled(color: Rgba) -> Self {
        Self(Canvas::filled(SIZE as u32, SIZE as u32, color))
    }

    fn put(&mut self, x: i32, y: i32, color: Rgba) {
        self.0.set(x.rem_euclid(SIZE), y.rem_euclid(SIZE), color);
    }

    fn row(&mut self, x: i32, y: i32, len: i32, color: Rgba) {
        for i in 0..len {
            self.put(x + i, y, color);
        }
    }
}

/// Evenly spread detail spots: at most one per `cell`x`cell` block, each
/// kept with `percent` probability. Yields `(x, y, random bits)`.
fn spots(seed: u32, cell: i32, percent: u32) -> impl Iterator<Item = (i32, i32, u32)> {
    let per_side = SIZE / cell;
    (0..per_side * per_side).filter_map(move |i| {
        let h = hash(i as u32, 11, seed);
        (h % 100 < percent).then(|| {
            let (cx, cy) = (i % per_side, i / per_side);
            (
                cx * cell + ((h >> 8) as i32 & 0xff) % cell,
                cy * cell + ((h >> 16) as i32 & 0xff) % cell,
                h >> 24,
            )
        })
    })
}

fn variants(paint: impl Fn(u32) -> Tile) -> Vec<Canvas> {
    (0..VARIANTS).map(|variant| paint(variant).0).collect()
}

/// The colours one realm paints its ground in.
struct Ground {
    /// The open ground (grass, snow) and its shading.
    field: Rgba,
    field_shade: Rgba,
    /// Little sprouts or glints on the open ground, and their tips.
    sprout: Rgba,
    sprout_tip: Rgba,
    /// Tufts of tall grass or frozen reeds: dark roots, mid blades, light tips.
    tuft_dark: Rgba,
    tuft: Rgba,
    tuft_light: Rgba,
    /// Flower petals (a gold one gets a coral heart, the rest a gold one)
    /// and stems.
    petals: [Rgba; 4],
    stem: Rgba,
    /// Bare earth and its specks.
    soil: Rgba,
    soil_dark: Rgba,
    soil_light: Rgba,
    /// The shore around water, its streaks, its shade and its pebbles.
    shore: Rgba,
    shore_light: Rgba,
    shore_dark: Rgba,
    pebble: Rgba,
    /// Wind ripples across the open ground, if any: their lit crests and
    /// shaded troughs.
    ripples: Option<(Rgba, Rgba)>,
}

/// Yarpak Woods: green meadows, brown earth and sandy shores.
const WOODS: Ground = Ground {
    field: MEADOW,
    field_shade: MEADOW_SHADE,
    sprout: MEADOW_SHADE,
    sprout_tip: MEADOW_LIGHT,
    tuft_dark: MEADOW_DEEP,
    tuft: MEADOW_SHADE,
    tuft_light: MEADOW_LIGHT,
    petals: [WHITE, CORAL, VIOLET, GOLD],
    stem: MEADOW_DEEP,
    soil: PATH,
    soil_dark: PATH_DARK,
    soil_light: PATH_LIGHT,
    shore: SHORE,
    shore_light: SHORE_LIGHT,
    shore_dark: SHORE_DARK,
    pebble: PEBBLE_LIGHT,
    ripples: None,
};

/// Buzkar: snowfields with icy dimples, frozen reeds, frost blooms, grey
/// frozen earth and crusted ice around its ponds.
///
/// The open snow is a step below white, in its blue shade, so the white
/// yetis, wolves and slimes of Buzkar stand out on it (#338).
const SNOW: Ground = Ground {
    field: DRIFT_SHADE,
    field_shade: DRIFT_DEEP,
    sprout: DRIFT_DEEP,
    sprout_tip: DRIFT,
    tuft_dark: PEBBLE_DARK,
    tuft: PEBBLE,
    tuft_light: PEBBLE_LIGHT,
    // Pale frost blooms: colour on the snow belongs to the creatures (#338).
    petals: [SKY, ICE, DRIFT_DEEP, ICE],
    stem: NEEDLE,
    soil: PEBBLE_LIGHT,
    soil_dark: PEBBLE,
    soil_light: PEBBLE_TOP,
    shore: ICE,
    shore_light: FROST,
    shore_dark: DRIFT_DEEP,
    pebble: PEBBLE,
    ripples: None,
};

/// Kumsar: wind-rippled dunes, dry scrub, desert blooms, cracked hardpan
/// and the green rim of its oases.
const DUNES: Ground = Ground {
    field: DUNE,
    field_shade: DUNE_TROUGH,
    sprout: DUNE_TROUGH,
    sprout_tip: DUNE_CREST,
    tuft_dark: TRUNK,
    tuft: TAN,
    tuft_light: SAND_LIGHT,
    petals: [CORAL, ORANGE, VIOLET, CREAM],
    stem: LEAF,
    soil: PATH,
    soil_dark: PATH_DARK,
    soil_light: PATH_LIGHT,
    shore: MEADOW,
    shore_light: MEADOW_LIGHT,
    shore_dark: MEADOW_SHADE,
    pebble: DUNE,
    ripples: Some((DUNE_CREST, DUNE_TROUGH)),
};

/// Sazkara: dark bog moss, reed beds, moss cushions in the fog, black mud
/// and muddy banks round its pools. Quiet and low in contrast, so what
/// moves on it reads.
const MARSH: Ground = Ground {
    field: BOG,
    field_shade: BOG_SHADE,
    sprout: BOG_LIGHT,
    sprout_tip: BOG_LIGHT,
    tuft_dark: BOG_SHADE,
    tuft: BOG_LIGHT,
    tuft_light: REED_PALE,
    petals: [MIST, VIOLET, REED_TIP, PEBBLE_LIGHT],
    stem: BOG_LIGHT,
    soil: MUD,
    soil_dark: MUD_DARK,
    soil_light: MUD_LIGHT,
    shore: MUD_LIGHT,
    shore_light: MUD_PALE,
    shore_dark: MUD,
    pebble: PEBBLE_DARK,
    ripples: None,
};

/// Kulzar: cool slate basalt under grey ash, cinder scrub, scorched earth
/// and the molten banks of its lava rivers. The ground itself stays cool
/// and quiet; only the lava, its banks and the rare crack burn, so the fire
/// on the ground reads as danger and the red imps and slimes stand out on
/// grey rock (#337: an all-red Kulzar hid its creatures).
const CALDERA: Ground = Ground {
    field: BASALT,
    field_shade: BASALT_SHADE,
    sprout: BASALT_GLINT,
    sprout_tip: ASH_PALE,
    tuft_dark: BASALT_SHADE,
    tuft: STONE_DARK,
    tuft_light: ASH_PALE,
    petals: [ASH_PALE, STONE_DARK, ASH_PALE, STONE],
    stem: BASALT_SHADE,
    soil: SCORCH,
    soil_dark: BASALT_SHADE,
    soil_light: SCORCH_LIGHT,
    shore: RED,
    shore_light: ORANGE,
    shore_dark: MAROON,
    pebble: COAL,
    ripples: None,
};

/// Kulzar's own colours: slate basalt a step above black, its shade and
/// glints, pale ash, and ash-brown scorched earth.
const BASALT: Rgba = crate::canvas::rgb(0x34313c);
const BASALT_SHADE: Rgba = crate::canvas::rgb(0x2b2832);
const BASALT_GLINT: Rgba = crate::canvas::rgb(0x403c48);
const ASH_PALE: Rgba = crate::canvas::rgb(0x5d5866);
const SCORCH: Rgba = crate::canvas::rgb(0x3d3434);
const SCORCH_LIGHT: Rgba = crate::canvas::rgb(0x4b403e);

/// Sazkara's own colours: a deep, still bog of olive and teal, brown mud,
/// pale fog, and black water. The darkest realm.
const BOG: Rgba = crate::canvas::rgb(0x2c3d33);
const BOG_SHADE: Rgba = crate::canvas::rgb(0x26352f);
const BOG_LIGHT: Rgba = crate::canvas::rgb(0x3e5a46);
const REED_TIP: Rgba = crate::canvas::rgb(0x7a8450);
/// The tips of the reeds: only a little lighter than the bog.
const REED_PALE: Rgba = crate::canvas::rgb(0x4f6449);
/// A cushion of moss catching what light there is.
const MOSS_TOP: Rgba = crate::canvas::rgb(0x4a6347);
/// A small marsh fungus, pale and dim.
const FUNGUS: Rgba = crate::canvas::rgb(0x8fa89a);
/// Wisps of fog, barely lighter than the ground under them.
const FOG: Rgba = crate::canvas::rgb(0x4c5d55);
const FOG_THIN: Rgba = crate::canvas::rgb(0x3d4e46);
const MIST: Rgba = crate::canvas::rgb(0xc3cfc8);
const MUD: Rgba = crate::canvas::rgb(0x4b3b30);
const MUD_DARK: Rgba = crate::canvas::rgb(0x33291f);
const MUD_LIGHT: Rgba = crate::canvas::rgb(0x6a5442);
/// Drier mud on the banks: a step above the bank, not a speck of sand.
const MUD_PALE: Rgba = crate::canvas::rgb(0x76604c);
const BLACK_WATER: Rgba = crate::canvas::rgb(0x1d2e33);
const BLACK_WATER_CREST: Rgba = crate::canvas::rgb(0x2b4248);
const BLACK_WATER_DEEP: Rgba = crate::canvas::rgb(0x152226);

/// The rise and fall of a wind ripple along one tile, a pixel at a time:
/// one whole wave, so it carries on seamlessly into the next tile.
const RIPPLE: [i32; 16] = [0, 0, 1, 1, 1, 1, 0, 0, 0, 0, -1, -1, -1, -1, 0, 0];

fn grass_tile(ground: &Ground, seed: u32) -> Tile {
    let mut tile = Tile::filled(ground.field);
    // Sparse: open ground is a quiet backdrop to the fight, not a texture
    // the eye keeps reading.
    for (x, y, bits) in spots(seed, 4, 16) {
        match bits % 8 {
            0..=2 => {
                tile.row(x, y, 2, ground.field_shade);
                tile.put(x + 1, y + 1, ground.field_shade);
            }
            3 | 4 => {
                tile.put(x - 1, y - 1, ground.field_shade);
                tile.put(x, y, ground.field_shade);
                tile.put(x + 1, y - 1, ground.field_shade);
            }
            5 | 6 => {
                tile.put(x, y, ground.sprout);
                tile.put(x, y - 1, ground.sprout_tip);
            }
            _ => tile.put(x, y, ground.sprout_tip),
        }
    }
    if let Some((crest, trough)) = ground.ripples {
        // Two ripples across the tile, each wave shifted its own way.
        let h = hash(seed, 7, 31);
        for (band, y) in [3, 11].into_iter().enumerate() {
            let phase = (h >> (band * 4)) as i32;
            let y = y + ((h >> (16 + band * 2)) % 2) as i32;
            for x in 0..SIZE {
                let rise = RIPPLE[(x + phase).rem_euclid(SIZE) as usize];
                tile.put(x, y + rise, crest);
                tile.put(x, y + rise + 1, trough);
            }
        }
    }
    tile
}

fn field(ground: &Ground) -> Vec<Canvas> {
    variants(|v| grass_tile(ground, 100 + v))
}

fn tufts(ground: &Ground) -> Vec<Canvas> {
    let (dark, mid, light) = (ground.tuft_dark, ground.tuft, ground.tuft_light);
    variants(|v| {
        let mut tile = grass_tile(ground, 200 + v);
        for (x, y, bits) in spots(300 + v, 8, 70) {
            // A tuft: dark roots, mid blades, light tips leaning either way.
            let lean = if bits % 2 == 0 { 1 } else { -1 };
            for (dx, color) in [(-2, mid), (-1, dark), (0, mid), (1, dark)] {
                tile.put(x + dx * lean, y, color);
            }
            for (dx, color) in [(-2, light), (-1, mid), (0, light), (1, mid)] {
                tile.put(x + dx * lean, y - 1, color);
            }
            tile.put(x - lean, y - 2, mid);
            tile.put(x + lean, y - 2, light);
            tile.put(x - lean, y - 3, light);
        }
        tile
    })
}

fn blooms(ground: &Ground) -> Vec<Canvas> {
    variants(|v| {
        let mut tile = grass_tile(ground, 400 + v);
        // Sparse, so a meadow reads as calm ground under the fight (#338).
        for (x, y, bits) in spots(500 + v, 8, 28) {
            let petal = ground.petals[(bits % 4) as usize];
            let heart = if petal == GOLD { CORAL } else { GOLD };
            tile.put(x, y - 1, petal);
            tile.put(x - 1, y, petal);
            tile.put(x + 1, y, petal);
            tile.put(x, y + 1, petal);
            tile.put(x, y, heart);
            tile.put(x, y + 2, ground.stem);
            if bits % 3 == 0 {
                // A lone bud keeps it company.
                tile.put(x + 4, y + 3, petal);
                tile.put(x + 4, y + 4, ground.stem);
            }
        }
        tile
    })
}

fn earth(ground: &Ground) -> Vec<Canvas> {
    variants(|v| {
        let mut tile = Tile::filled(ground.soil);
        for (x, y, bits) in spots(600 + v, 4, 35) {
            match bits % 4 {
                0 => tile.row(x, y, 2, ground.soil_dark),
                1 => {
                    tile.put(x, y, ground.soil_light);
                    tile.put(x, y + 1, ground.soil_dark);
                }
                2 => tile.put(x, y, ground.soil_dark),
                _ => tile.row(x, y, 2, ground.soil_light),
            }
        }
        tile
    })
}

fn shore(ground: &Ground) -> Vec<Canvas> {
    variants(|v| {
        let mut tile = Tile::filled(ground.shore);
        for (x, y, bits) in spots(700 + v, 4, 30) {
            match bits % 4 {
                0 => tile.row(x, y, 3, ground.shore_light),
                1 => tile.row(x, y, 2, ground.shore_dark),
                2 => tile.put(x, y, ground.shore_light),
                _ if bits % 3 == 0 => {
                    tile.put(x, y, ground.pebble);
                    tile.put(x, y + 1, ground.shore_dark);
                }
                _ => tile.put(x, y, ground.shore_dark),
            }
        }
        tile
    })
}

pub fn grass() -> Vec<Canvas> {
    field(&WOODS)
}

pub fn tall_grass() -> Vec<Canvas> {
    tufts(&WOODS)
}

pub fn flowers() -> Vec<Canvas> {
    blooms(&WOODS)
}

pub fn dirt() -> Vec<Canvas> {
    earth(&WOODS)
}

pub fn sand() -> Vec<Canvas> {
    shore(&WOODS)
}

/// Buzkar's snowfield, in place of grass.
pub fn snow() -> Vec<Canvas> {
    field(&SNOW)
}

/// Frozen reeds poking through the snow, in place of tall grass.
pub fn snow_reeds() -> Vec<Canvas> {
    tufts(&SNOW)
}

/// Frost blooms on the snow, in place of flowers.
pub fn snow_blooms() -> Vec<Canvas> {
    blooms(&SNOW)
}

/// Grey frozen earth, in place of dirt.
pub fn frozen_earth() -> Vec<Canvas> {
    earth(&SNOW)
}

/// Crusted ice around a frozen pond, in place of sand.
pub fn snow_shore() -> Vec<Canvas> {
    shore(&SNOW)
}

/// Kumsar's rippled dunes, in place of grass.
pub fn dune() -> Vec<Canvas> {
    field(&DUNES)
}

/// Dry scrub on the dunes, in place of tall grass.
pub fn dune_scrub() -> Vec<Canvas> {
    tufts(&DUNES)
}

/// Desert blooms on the dunes, in place of flowers.
pub fn dune_blooms() -> Vec<Canvas> {
    blooms(&DUNES)
}

/// Sun-baked hardpan, split by dark cracks, in place of dirt.
pub fn hardpan() -> Vec<Canvas> {
    const CRACKS: [[(i32, i32); 4]; 2] =
        [[(1, 3), (4, 5), (6, 4), (9, 7)], [(9, 7), (11, 10), (14, 11), (17, 13)]];
    earth(&DUNES)
        .into_iter()
        .enumerate()
        .map(|(variant, canvas)| {
            let mut tile = Tile(canvas);
            let (dx, dy) = (variant as i32 * 5, variant as i32 * 3);
            for crack in CRACKS {
                for pair in crack.windows(2) {
                    let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
                    let steps = (x1 - x0).abs().max((y1 - y0).abs());
                    for i in 0..=steps {
                        let x = x0 + (x1 - x0) * i / steps.max(1);
                        let y = y0 + (y1 - y0) * i / steps.max(1);
                        tile.put(x + dx, y + dy, TRUNK_DARK);
                    }
                }
            }
            tile.0
        })
        .collect()
}

/// The green rim of an oasis, in place of sand.
pub fn oasis_shore() -> Vec<Canvas> {
    shore(&DUNES)
}

/// Sazkara's bog: dark moss pocked with black water, in place of grass.
pub fn bog() -> Vec<Canvas> {
    field(&MARSH)
}

/// A reed bed, in place of tall grass: the tufts carry a dark cattail
/// head on a tall stalk now and then.
pub fn marsh_reeds() -> Vec<Canvas> {
    tufts(&MARSH)
        .into_iter()
        .enumerate()
        .map(|(variant, canvas)| {
            let mut tile = Tile(canvas);
            for (x, y, _) in spots(800 + variant as u32, 8, 20) {
                tile.put(x, y, BOG_LIGHT);
                tile.put(x, y - 1, BOG_LIGHT);
                tile.put(x, y - 2, BARK_DARK);
                tile.put(x, y - 3, BARK_DARK);
            }
            tile.0
        })
        .collect()
}

/// Moss in the fog, in place of flowers: low cushions of moss, now and
/// then a small pale fungus beside one, and a couple of short, faint wisps
/// of mist. No flowers: a bog has none.
pub fn marsh_mist() -> Vec<Canvas> {
    field(&MARSH)
        .into_iter()
        .enumerate()
        .map(|(variant, canvas)| {
            let mut tile = Tile(canvas);
            for (x, y, bits) in spots(1000 + variant as u32, 8, 60) {
                tile.row(x - 1, y, 3, BOG_LIGHT);
                tile.row(x, y - 1, 2, MOSS_TOP);
                if bits % 5 == 0 {
                    tile.put(x + 2, y - 1, FUNGUS);
                    tile.put(x + 2, y, BOG_SHADE);
                }
            }
            let h = hash(variant as u32, 13, 59);
            for (band, y) in [4, 11].into_iter().enumerate() {
                let start = (h >> (band * 5)) as i32 % SIZE;
                for i in 0..6 {
                    let color = if i % 4 == 3 { FOG_THIN } else { FOG };
                    tile.put(start + i, y + (i / 5), color);
                }
            }
            tile.0
        })
        .collect()
}

/// Black mud with a few dark puddles, in place of dirt.
pub fn mud() -> Vec<Canvas> {
    earth(&MARSH)
        .into_iter()
        .enumerate()
        .map(|(variant, canvas)| {
            let mut tile = Tile(canvas);
            for (x, y, _) in spots(900 + variant as u32, 8, 30) {
                tile.row(x, y, 3, BLACK_WATER);
                tile.put(x + 1, y, BLACK_WATER_CREST);
                tile.row(x + 1, y + 1, 2, BLACK_WATER);
            }
            tile.0
        })
        .collect()
}

/// A muddy bank round a pool, in place of sand.
pub fn marsh_shore() -> Vec<Canvas> {
    shore(&MARSH)
}

/// Dark marsh water: black pools rippling slowly, and nothing else on
/// them. The water is laid as one plane repeating this tile, so anything
/// floating on it would march across every pool in rows.
pub fn dark_water() -> Vec<Canvas> {
    rippling(&Pond { water: BLACK_WATER, crest: BLACK_WATER_CREST, shade: BLACK_WATER_DEEP, foam: FOG })
        .into_iter()
        .map(|tile| tile.0)
        .collect()
}

/// Kulzar's basalt: black rock with ember glints, in place of grass.
pub fn basalt() -> Vec<Canvas> {
    field(&CALDERA)
}

/// Grey cinder scrub, in place of tall grass.
pub fn cinder_scrub() -> Vec<Canvas> {
    tufts(&CALDERA)
}

/// Drifts of grey ash on the basalt, in place of flowers: a few soft
/// patches a tile, a shade lighter than the rock, and no fire (#337).
pub fn ashfall() -> Vec<Canvas> {
    variants(|v| {
        let mut tile = grass_tile(&CALDERA, 400 + v);
        for (x, y, bits) in spots(1000 + v, 8, 55) {
            tile.row(x, y, 3, BASALT_GLINT);
            tile.row(x - 1, y + 1, 4, BASALT_GLINT);
            tile.put(x + (bits % 2) as i32, y, ASH_PALE);
        }
        tile
    })
}

/// Worn flagstones, the undercity's floor: a slab a tile, chipped here and
/// there, dark joints between them.
pub fn flagstones() -> Vec<Canvas> {
    const SLABS: [Rgba; 3] = [rgb(0x5d586b), rgb(0x565164), rgb(0x625d70)];
    const LIGHT: Rgba = rgb(0x6f697e);
    const DARK: Rgba = rgb(0x4a4557);
    const JOINT: Rgba = rgb(0x393545);
    variants(|v| {
        let mut tile = Tile::filled(SLABS[v as usize % SLABS.len()]);
        for (x, y, bits) in spots(1700 + v, 3, 40) {
            match bits % 3 {
                0 => tile.row(x, y, 2, DARK),
                1 => tile.put(x, y, LIGHT),
                _ => tile.put(x, y, DARK),
            }
        }
        for i in 0..16 {
            tile.put(i, 1, LIGHT);
            tile.put(i, 0, JOINT);
            tile.put(0, i, JOINT);
        }
        tile
    })
}

/// Scorched earth split by dull cracks, a spark here and there, in place
/// of dirt.
pub fn scorched() -> Vec<Canvas> {
    const CRACKS: [[(i32, i32); 4]; 2] =
        [[(0, 9), (3, 7), (6, 8), (9, 5)], [(9, 5), (12, 3), (14, 4), (16, 1)]];
    earth(&CALDERA)
        .into_iter()
        .enumerate()
        .map(|(variant, canvas)| {
            let mut tile = Tile(canvas);
            let (dx, dy) = (variant as i32 * 4, variant as i32 * 5);
            for crack in CRACKS {
                for pair in crack.windows(2) {
                    let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
                    let steps = (x1 - x0).abs().max((y1 - y0).abs());
                    for i in 0..=steps {
                        let x = x0 + (x1 - x0) * i / steps.max(1);
                        let y = y0 + (y1 - y0) * i / steps.max(1);
                        tile.put(x + dx, y + dy, if i % 6 == 0 { ORANGE } else { MAROON });
                    }
                }
            }
            tile.0
        })
        .collect()
}

/// A molten bank along a lava river, in place of sand: glowing red rock
/// barely crusted over, with black floes of cooled crust. It burns.
pub fn molten_bank() -> Vec<Canvas> {
    shore(&CALDERA)
        .into_iter()
        .enumerate()
        .map(|(variant, canvas)| {
            let mut tile = Tile(canvas);
            for (x, y, bits) in spots(1100 + variant as u32, 8, 70) {
                tile.row(x, y, 3, COAL);
                tile.row(x + 1, y + 1, 2 + (bits % 2) as i32, COAL);
                tile.put(x + 1, y - 1, GOLD);
            }
            tile.0
        })
        .collect()
}

/// Kulzar's lava: a bright river rolling slowly, with dark floes of crust
/// riding on it.
pub fn lava() -> Vec<Canvas> {
    const FLOES: [(i32, i32); 2] = [(5, 6), (12, 12)];
    rippling(&Pond { water: ORANGE, crest: GOLD, shade: RED, foam: CREAM })
        .into_iter()
        .map(|mut tile| {
            for (x, y) in FLOES {
                tile.row(x - 1, y, 3, MAROON);
                tile.row(x, y + 1, 2, COAL);
            }
            tile.0
        })
        .collect()
}

/// A frozen pond: still ice with pale streaks and dark cracks, and a glint
/// that slides one quarter tile per frame, so the four frames loop and
/// still tile.
pub fn ice() -> Vec<Canvas> {
    const STREAKS: [(i32, i32, i32); 4] = [(1, 3, 5), (10, 6, 4), (5, 11, 5), (13, 14, 3)];
    const CRACKS: [(i32, i32, i32, i32); 3] = [(3, 7, 1, 4), (11, 1, -1, 3), (9, 12, 1, 3)];
    (0..4)
        .map(|frame| {
            let mut tile = Tile::filled(LAGOON_CREST);
            for (x, y, len) in STREAKS {
                tile.row(x, y, len, ICE);
                tile.put(x + 1, y + 1, ICE);
            }
            for (x, y, step, len) in CRACKS {
                for i in 0..len {
                    tile.put(x + i * step, y + i, SKY);
                }
                tile.put(x + len * step, y + len - 1, BLUE);
            }
            // The glint: a short bright diagonal sliding to the right.
            let glint = frame * 4;
            tile.put(glint + 2, 2, WHITE);
            tile.put(glint + 3, 1, FROST);
            tile.put(glint + 1, 3, FROST);
            tile.put(glint + 10, 9, FROST);
            tile.put(glint + 11, 8, WHITE);
            tile.0
        })
        .collect()
}

/// The colours of a rippling pond: the water, its crests and their
/// shade, and the foam on a swelling crest.
struct Pond {
    water: Rgba,
    crest: Rgba,
    shade: Rgba,
    foam: Rgba,
}

/// Wave crests drift one quarter tile per frame, so the four frames loop
/// and still tile.
fn rippling(pond: &Pond) -> Vec<Tile> {
    const CRESTS: [(i32, i32, i32); 4] = [(0, 2, 5), (9, 5, 3), (4, 10, 4), (12, 13, 3)];
    (0..4)
        .map(|frame| {
            let mut tile = Tile::filled(pond.water);
            for (i, (x, y, len)) in CRESTS.into_iter().enumerate() {
                // Neighbouring crests drift in opposite directions.
                let drift = if i % 2 == 0 { frame * 4 } else { -frame * 4 };
                // Crests swell and shrink as they travel.
                let swell = (frame + i as i32) % 2;
                tile.row(x + drift - swell, y, len + swell * 2, pond.crest);
                tile.row(x + drift + 2, y + 1, len - 2, pond.shade);
                if swell == 1 {
                    tile.row(x + drift + 1, y, 2, pond.foam);
                }
                // A lone glint trails each crest.
                tile.put(x + drift + 7 + swell, y + 2, pond.crest);
            }
            tile
        })
        .collect()
}

/// Shimmering water.
pub fn water() -> Vec<Canvas> {
    rippling(&Pond { water: LAGOON, crest: LAGOON_CREST, shade: LAGOON_DEEP, foam: LAGOON_FOAM })
        .into_iter()
        .map(|tile| tile.0)
        .collect()
}

/// An oasis: clear water rippling like the woods' ponds.
pub fn oasis() -> Vec<Canvas> {
    // Nothing floats on it: the water is laid as one plane repeating this
    // tile, so pads would march across the pool in rows.
    rippling(&Pond { water: LAGOON, crest: LAGOON_CREST, shade: LAGOON_DEEP, foam: FROST })
        .into_iter()
        .map(|tile| tile.0)
        .collect()
}
