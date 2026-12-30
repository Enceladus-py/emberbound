//! Where each dragon friend flies: a place of its own, by what it is made of
//! and where it feels at home. An [`Area`] is its ground, its light, what
//! stands there, and the one thing that makes the flying differ: how its
//! trails run ([`Trails`]), how its golden embers move ([`Golden`]), how the
//! dragon answers and what [`Wind`] blows.
//!
//! All of it is data: `areas` in the `flight` of `assets/data/bond.ron`. No
//! area pays better than another (`every_area_pays_about_the_same`).

use serde::{Deserialize, Serialize};

use super::{FlightRules, MAP_TILES, middle};
use crate::math;
use crate::profile::RealmId;
use crate::tuning::{TuningError, check_numbers};
use crate::world::{Tile, WorldMap};

/// Where one dragon flies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Area {
    /// The realm whose tiles and trees it is made of.
    pub realm: RealmId,
    pub ground: Ground,
    pub sky: Sky,
    /// What stands there, by its foot.
    pub stands: Vec<Stand>,
    pub trails: Trails,
    /// How far apart a trail's embers hang, half as far up the screen.
    pub apart: f32,
    pub golden: Golden,
    /// How quickly the dragon answers here, as a share of the usual.
    #[serde(default = "as_usual")]
    pub answers: f32,
    #[serde(default)]
    pub wind: Option<Wind>,
}

fn as_usual() -> f32 {
    1.0
}

/// What an area's ground is made of.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    /// What lies where nothing else does.
    pub base: Tile,
    /// What is strewn over it, each on so many tiles in a hundred.
    pub strewn: Vec<(Tile, u32)>,
    /// What stands past the oval the dragon keeps to, so many in a hundred.
    pub edge: Vec<(Tile, u32)>,
    /// Ovals of one kind of ground, a later one over an earlier.
    pub patches: Vec<Patch>,
}

/// An oval of one kind of ground: its middle, and how far it reaches.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    pub tile: Tile,
    pub at: (f32, f32),
    pub half: (f32, f32),
}

/// An area's light.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sky {
    /// The hour of a run's day it always is there: 0 by day, 1 as the sun goes
    /// down, 2 at night.
    pub hour: f32,
    /// The colour of its sun (or moon), and of the sky that lights the shade.
    pub sun: (f32, f32, f32),
    pub shade: (f32, f32, f32),
    /// How hard it rains, 0 to 1. It falls the way the wind blows.
    #[serde(default)]
    pub rain: f32,
}

/// Something standing in an area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ValeProp {
    /// The spark bowl's twin.
    Bowl,
    /// An old stone with a face.
    Balbal,
    Torch,
    /// Shards of ice on a frozen footing.
    IcePillar,
    /// A standing stone with a glowing seal.
    Tamga,
    /// Horse-hair tails on a pole.
    Banner,
    /// A white birch hung with ribbons.
    Birch,
    /// A pale flame over the bog.
    MarshLight,
    /// A stone arch with a sun, or a moon, in its keystone.
    SunGate,
    MoonGate,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stand {
    pub prop: ValeProp,
    pub at: (f32, f32),
}

/// How an area's trails run, from one ember to the next. Angles in radians.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Trails {
    /// Arcs, each bent anew, at most so much between two embers.
    Arcs(f32),
    /// Like lightning: so much to one side, then to the other.
    Zigzags(f32),
    /// Closed rings, like a flower's petals.
    Rings,
    /// Bending one way and then the other, like a snake.
    Snakes(f32),
    /// Crescents bent so much, each second one facing the first across the
    /// middle.
    Crescents(f32),
}

impl Trails {
    /// How much a trail of `count` embers turns after its ember `index`, for
    /// one thrown `bend`, -1 to 1.
    pub(super) fn turn(self, index: u32, count: u32, bend: f32) -> f32 {
        let hand = if bend < 0.0 { -1.0 } else { 1.0 };
        match self {
            Self::Arcs(most) => bend * most,
            Self::Zigzags(turn) => hand * if index == 0 { turn * 0.5 } else { side(index) * turn },
            Self::Rings => hand * std::f32::consts::TAU / count as f32,
            Self::Snakes(turn) => hand * side(index / 2) * turn,
            Self::Crescents(turn) => hand * turn,
        }
    }

    fn sharpest(self) -> f32 {
        match self {
            Self::Rings => 0.0,
            Self::Arcs(turn) | Self::Zigzags(turn) | Self::Snakes(turn) | Self::Crescents(turn) => turn,
        }
    }
}

/// 1 and -1 by turns.
fn side(index: u32) -> f32 {
    if index.is_multiple_of(2) { 1.0 } else { -1.0 }
}

/// How a golden ember circles its place: how wide, and how many radians a
/// second.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Golden {
    pub circle: f32,
    pub turn: f32,
}

/// A wind that carries the dragon along, swelling and dying down.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wind {
    /// Where it blows at its strongest, a second.
    pub blows: (f32, f32),
    /// Seconds from one gust to the next.
    pub every: f32,
}

impl Wind {
    /// How it blows `seconds` into a flight.
    pub fn at(self, seconds: f32) -> (f32, f32) {
        let swell = 0.5 - 0.5 * math::cos(seconds / self.every * std::f32::consts::TAU);
        (self.blows.0 * swell, self.blows.1 * swell)
    }
}

impl Area {
    pub(super) fn validate(&self, name: &str, rules: &FlightRules) -> Result<(), TuningError> {
        let wind = self.wind.unwrap_or(Wind { blows: (0.0, 0.0), every: 1.0 });
        check_numbers(
            name,
            &[
                ("answers", self.answers, true),
                ("apart", self.apart, true),
                ("golden.circle", self.golden.circle, false),
                ("golden.turn", self.golden.turn, false),
                ("trails", self.trails.sharpest(), false),
                ("sky.hour", self.sky.hour, false),
                ("sky.rain", self.sky.rain, false),
                ("wind.every", wind.every, true),
            ],
        )?;
        let fail = |what: &str| Err(TuningError(format!("{name}: {what}")));
        let whole = |shares: &[(Tile, u32)]| shares.iter().map(|(_, share)| share).sum::<u32>() <= 100;
        if !whole(&self.ground.strewn) || !whole(&self.ground.edge) {
            return fail("strewn and edge must each come to 100 at most");
        }
        // Trees, rocks and ruins stand higher than the embers' shadows fall.
        let low = |tile: Tile| !matches!(tile, Tile::Tree | Tile::Rock | Tile::Ruin);
        let ground = &self.ground;
        let mut under =
            ground.strewn.iter().map(|(tile, _)| *tile).chain(ground.patches.iter().map(|patch| patch.tile));
        if !low(ground.base) || !under.all(low) {
            return fail("only its edge can have trees, rocks and ruins");
        }
        if self.ground.patches.iter().any(|patch| patch.half.0 <= 0.0 || patch.half.1 <= 0.0) {
            return fail("a patch must reach somewhere");
        }
        // The dragon must always get on against it.
        if math::hypot(wind.blows.0, wind.blows.1) > rules.speed * 0.5 {
            return fail("the wind must be slower than half the dragon's speed");
        }
        Ok(())
    }

    /// The area's ground. `to_screen` turns a step across the ground into the
    /// vale's units.
    pub fn map(&self, rules: &FlightRules, to_screen: impl Fn((f32, f32)) -> (f32, f32)) -> WorldMap {
        let middle = middle();
        let side = MAP_TILES as i32;
        let tiles = (0..side).flat_map(|y| (0..side).map(move |x| (x, y))).map(|(x, y)| {
            let centre = WorldMap::tile_center(x, y);
            let at = to_screen((centre.0 - middle.0, centre.1 - middle.1));
            let roll = crate::hub::scatter(x, y);
            let edge = if rules.out(at) > WOODS { pick(&self.ground.edge, roll) } else { None };
            let inside = |patch: &&Patch| {
                math::hypot((at.0 - patch.at.0) / patch.half.0, (at.1 - patch.at.1) / patch.half.1) < 1.0
            };
            edge.or_else(|| self.ground.patches.iter().rev().find(inside).map(|patch| patch.tile))
                .or_else(|| pick(&self.ground.strewn, roll))
                .unwrap_or(self.ground.base)
        });
        WorldMap::from_tiles(MAP_TILES, MAP_TILES, tiles.collect())
    }
}

/// Where the woods begin, as a share of the oval: past where the dragon's wings
/// reach.
const WOODS: f32 = 1.2;

/// The one of `shares` a `roll` of 0 to 99 falls on, if it falls on any.
fn pick(shares: &[(Tile, u32)], roll: u32) -> Option<Tile> {
    let mut below = 0;
    shares.iter().find_map(|&(tile, share)| {
        below += share;
        (roll < below).then_some(tile)
    })
}
