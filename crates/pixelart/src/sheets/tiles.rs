//! Ground tiles. Everything is drawn through [`Tile::put`], which wraps
//! around the 16x16 tile, so details crossing an edge continue on the other
//! side and every tile repeats seamlessly next to itself and its variants.
//!
//! Each realm paints the same kinds of ground in colours of its own: Yarpak
//! Woods' green meadows ([`WOODS`]) and Buzkar's snowfields ([`SNOW`]).

use super::hash;
use crate::canvas::{Canvas, Rgba};
use crate::palette::{
    BARK, BLUE, CORAL, FROST, GOLD, GRASS, GRASS_SHADE, GREEN, GREEN_DEEP, ICE, LIME, NAVY, PLUM, SAND,
    SAND_LIGHT, SKY, STEEL, STONE, STONE_LIGHT, TAN, VIOLET, WHITE,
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
}

/// Yarpak Woods: green meadows, brown earth and sandy shores.
const WOODS: Ground = Ground {
    field: GRASS,
    field_shade: GRASS_SHADE,
    sprout: GREEN,
    sprout_tip: LIME,
    tuft_dark: GREEN_DEEP,
    tuft: GREEN,
    tuft_light: LIME,
    petals: [WHITE, CORAL, VIOLET, GOLD],
    stem: GREEN,
    soil: TAN,
    soil_dark: BARK,
    soil_light: SAND,
    shore: SAND,
    shore_light: SAND_LIGHT,
    shore_dark: TAN,
    pebble: STONE_LIGHT,
};

/// Buzkar: snowfields with icy dimples, frozen reeds, frost blooms, grey
/// frozen earth and crusted ice around its ponds.
const SNOW: Ground = Ground {
    field: FROST,
    field_shade: ICE,
    sprout: STEEL,
    sprout_tip: WHITE,
    tuft_dark: STONE,
    tuft: STONE_LIGHT,
    tuft_light: STEEL,
    petals: [SKY, VIOLET, BLUE, PLUM],
    stem: GREEN_DEEP,
    soil: STONE_LIGHT,
    soil_dark: STONE,
    soil_light: STEEL,
    shore: ICE,
    shore_light: FROST,
    shore_dark: SKY,
    pebble: STONE,
};

fn grass_tile(ground: &Ground, seed: u32) -> Tile {
    let mut tile = Tile::filled(ground.field);
    for (x, y, bits) in spots(seed, 4, 60) {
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
    tile
}

fn field(ground: &Ground) -> Vec<Canvas> {
    variants(|v| grass_tile(ground, 100 + v))
}

fn tufts(ground: &Ground) -> Vec<Canvas> {
    let (dark, mid, light) = (ground.tuft_dark, ground.tuft, ground.tuft_light);
    variants(|v| {
        let mut tile = grass_tile(ground, 200 + v);
        for (x, y, bits) in spots(300 + v, 4, 60) {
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
        for (x, y, bits) in spots(500 + v, 8, 65) {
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
        for (x, y, bits) in spots(600 + v, 4, 65) {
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
        for (x, y, bits) in spots(700 + v, 4, 60) {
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

/// A frozen pond: still ice with pale streaks and dark cracks, and a glint
/// that slides one quarter tile per frame, so the four frames loop and
/// still tile.
pub fn ice() -> Vec<Canvas> {
    const STREAKS: [(i32, i32, i32); 4] = [(1, 3, 5), (10, 6, 4), (5, 11, 5), (13, 14, 3)];
    const CRACKS: [(i32, i32, i32, i32); 3] = [(3, 7, 1, 4), (11, 1, -1, 3), (9, 12, 1, 3)];
    (0..4)
        .map(|frame| {
            let mut tile = Tile::filled(SKY);
            for (x, y, len) in STREAKS {
                tile.row(x, y, len, ICE);
                tile.put(x + 1, y + 1, ICE);
            }
            for (x, y, step, len) in CRACKS {
                for i in 0..len {
                    tile.put(x + i * step, y + i, BLUE);
                }
                tile.put(x + len * step, y + len - 1, NAVY);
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

/// Shimmering water: wave crests drift one quarter tile per frame, so the
/// four frames loop and still tile.
pub fn water() -> Vec<Canvas> {
    const CRESTS: [(i32, i32, i32); 4] = [(0, 2, 5), (9, 5, 3), (4, 10, 4), (12, 13, 3)];
    (0..4)
        .map(|frame| {
            let mut tile = Tile::filled(BLUE);
            for (i, (x, y, len)) in CRESTS.into_iter().enumerate() {
                // Neighbouring crests drift in opposite directions.
                let drift = if i % 2 == 0 { frame * 4 } else { -frame * 4 };
                // Crests swell and shrink as they travel.
                let swell = (frame + i as i32) % 2;
                tile.row(x + drift - swell, y, len + swell * 2, SKY);
                tile.row(x + drift + 2, y + 1, len - 2, NAVY);
                if swell == 1 {
                    tile.row(x + drift + 1, y, 2, ICE);
                }
                // A lone glint trails each crest.
                tile.put(x + drift + 7 + swell, y + 2, SKY);
            }
            tile.0
        })
        .collect()
}
