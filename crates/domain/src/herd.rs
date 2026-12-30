//! The wild herd, a *yılkı* (#633): now and then the ground trembles, a track
//! shows across the field near the hero, and a moment later horses gallop
//! along it and trample whoever stands there on foot, foe and hero alike.
//! [`RunHerd::step`] says when one comes and where; where its horses are is
//! worked out from its age alone. The numbers are data: `herd` in
//! `assets/data/director.ron`.

use serde::{Deserialize, Serialize};

use crate::math;
use crate::ports::RandomSource;
use crate::tuning::{TuningError, check_numbers};
use crate::world::TileSource;

/// Mixed into the run's seed for the herd's own dice.
pub const HERD_SALT: u64 = 0x7111_C1A7_0000_0633;

/// Horses side by side.
const ABREAST: usize = 3;
/// Ways tried for a track, and places looked at along each.
const WAYS: usize = 10;
const LOOKS: i32 = 12;
/// Seconds until a track is looked for again where there was no room.
const AGAIN: f32 = 6.0;

/// A herd on its way, or about to be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Herd {
    /// The middle of its track, and the way it runs (of length one).
    pub middle: (f32, f32),
    pub way: (f32, f32),
    /// Seconds since the track showed.
    pub age: f32,
}

impl Herd {
    /// Whether the horses are still to come.
    pub fn warns(&self, rules: &HerdRules) -> bool {
        self.age < rules.warning
    }

    /// Where a horse is, once it runs and until it has left the track.
    pub fn horse(&self, index: usize, rules: &HerdRules) -> Option<(f32, f32)> {
        let (row, lane) = ((index / ABREAST) as f32, (index % ABREAST) as f32);
        // Not in rank and file.
        let ragged = 0.3 * ((index * 7) % 5) as f32;
        let along = (self.age - rules.warning) * rules.speed - (row + ragged) * rules.spacing - rules.reach;
        let side = (lane / (ABREAST - 1) as f32 - 0.5) * 2.0 * (rules.width - rules.hoof);
        (!self.warns(rules) && (-rules.reach..=rules.reach).contains(&along))
            .then(|| self.on_track(along, side))
    }

    /// The place `along` the track from its middle and `side` of it.
    pub fn on_track(&self, along: f32, side: f32) -> (f32, f32) {
        let (way, middle) = (self.way, self.middle);
        (middle.0 + way.0 * along - way.1 * side, middle.1 + way.1 * along + way.0 * side)
    }

    /// Whether some horse runs over a body of `radius` at `at`.
    pub fn tramples(&self, at: (f32, f32), radius: f32, rules: &HerdRules) -> bool {
        (0..rules.horses)
            .filter_map(|index| self.horse(index, rules))
            .any(|(x, y)| math::hypot(x - at.0, y - at.1) <= rules.hoof + radius)
    }

    fn is_over(&self, rules: &HerdRules) -> bool {
        let rows = rules.horses.div_ceil(ABREAST) as f32 + 2.0;
        self.age > rules.warning + (2.0 * rules.reach + rows * rules.spacing) / rules.speed
    }
}

/// The herds of a run under way.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RunHerd {
    pub now: Option<Herd>,
    /// How many came, and how many foes they ran over.
    pub came: u32,
    pub trampled: u32,
    /// Seconds until the next; none before the first is timed.
    next: Option<f32>,
}

impl RunHerd {
    /// Has one come at once (a debug command).
    pub fn hasten(&mut self) {
        self.next = Some(0.0);
    }

    /// Moves on by `dt` seconds, the hero at `hero`; `held` keeps the next one
    /// waiting. Whether a track has just shown.
    pub fn step(
        &mut self,
        dt: f32,
        hero: (f32, f32),
        held: bool,
        ground: &dyn TileSource,
        rules: &HerdRules,
        rng: &mut dyn RandomSource,
    ) -> bool {
        if rules.horses == 0 {
            return false;
        }
        if let Some(herd) = &mut self.now {
            herd.age += dt;
            if herd.is_over(rules) {
                self.now = None;
                self.next = Some(rng.range(rules.every.0, rules.every.1));
            }
            return false;
        }
        let next = self.next.get_or_insert_with(|| rng.range(rules.first.0, rules.first.1));
        *next -= dt;
        if *next > 0.0 || held {
            return false;
        }
        self.now = track(hero, ground, rules, rng);
        self.next = Some(AGAIN);
        self.came += u32::from(self.now.is_some());
        self.now.is_some()
    }
}

/// The track with the most open ground of a few by the hero, if it is open
/// enough.
fn track(
    hero: (f32, f32),
    ground: &dyn TileSource,
    rules: &HerdRules,
    rng: &mut dyn RandomSource,
) -> Option<Herd> {
    let mut best: Option<(i32, Herd)> = None;
    for _ in 0..WAYS {
        let turn = rng.range(0.0, std::f32::consts::TAU);
        let mut herd = Herd { middle: hero, way: (math::cos(turn), math::sin(turn)), age: 0.0 };
        herd.middle = herd.on_track(0.0, rng.range(-rules.aside, rules.aside));
        let open = (-LOOKS..=LOOKS)
            .filter(|&look| {
                let (x, y) = herd.on_track(rules.reach * look as f32 / LOOKS as f32, 0.0);
                ground.is_walkable_at(x, y, rules.hoof)
            })
            .count() as i32;
        if best.is_none_or(|(most, _)| open > most) {
            best = Some((open, herd));
        }
    }
    best.filter(|(open, _)| *open as f32 >= rules.open * (2 * LOOKS + 1) as f32).map(|(_, herd)| herd)
}

/// The herd's numbers (`herd` in `director.ron`, which explains each).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct HerdRules {
    /// Seconds into the run before the first, and between two (each least,
    /// most).
    pub first: (f32, f32),
    pub every: (f32, f32),
    /// Seconds the track shows before they come.
    pub warning: f32,
    /// How many run; 0: none ever comes.
    pub horses: usize,
    pub speed: f32,
    /// Between one row and the next.
    pub spacing: f32,
    /// Half the track's length, and half its width.
    pub reach: f32,
    pub width: f32,
    /// How far from the hero its middle may lie.
    pub aside: f32,
    /// The share of a track that must be open ground.
    pub open: f32,
    /// How near a horse runs one over.
    pub hoof: f32,
    /// What that does to the hero, and the share of its health to a foe and
    /// to a boss.
    pub damage: f32,
    pub foes: f32,
    pub bosses: f32,
    pub knockback: f32,
}

impl Default for HerdRules {
    fn default() -> Self {
        Self {
            first: (50.0, 100.0),
            every: (80.0, 130.0),
            warning: 2.2,
            horses: 15,
            speed: 210.0,
            spacing: 26.0,
            reach: 270.0,
            width: 30.0,
            aside: 24.0,
            open: 0.7,
            hoof: 9.0,
            damage: 14.0,
            foes: 0.7,
            bosses: 0.05,
            knockback: 170.0,
        }
    }
}

impl HerdRules {
    pub(crate) fn validate(&self) -> Result<(), TuningError> {
        if self.first.0 > self.first.1 || self.every.0 > self.every.1 {
            return Err(TuningError("herd: first and every must be (least, most)".into()));
        }
        check_numbers(
            "herd",
            &[
                ("first", self.first.0, false),
                ("first", self.first.1, false),
                ("every", self.every.0, true),
                ("warning", self.warning, true),
                ("speed", self.speed, true),
                ("spacing", self.spacing, true),
                ("reach", self.reach, true),
                ("width", self.width, true),
                ("aside", self.aside, false),
                ("open", self.open, false),
                ("hoof", self.hoof, true),
                ("damage", self.damage, false),
                ("foes", self.foes, false),
                ("bosses", self.bosses, false),
                ("knockback", self.knockback, false),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::TestRng;
    use crate::world::Tile;

    struct Ground(Tile);

    impl TileSource for Ground {
        fn tile(&self, _: i32, _: i32) -> Tile {
            self.0
        }
        fn spawn_point(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn bounds(&self) -> Option<(f32, f32)> {
            None
        }
    }

    const DT: f32 = 0.05;

    fn next_herd(run: &mut RunHerd, held: bool, ground: Tile, rules: &HerdRules) -> Option<f32> {
        let mut rng = TestRng(5);
        (0..4000)
            .find(|_| run.step(DT, (0.0, 0.0), held, &Ground(ground), rules, &mut rng))
            .map(|steps| steps as f32 * DT)
    }

    #[test]
    fn it_comes_in_its_time_on_open_ground_and_not_while_held() {
        let rules = HerdRules::default();
        let mut run = RunHerd::default();
        assert_eq!(next_herd(&mut run, true, Tile::Grass, &rules), None);
        assert_eq!(next_herd(&mut RunHerd::default(), false, Tile::Water, &rules), None);
        assert_eq!(
            next_herd(&mut RunHerd::default(), false, Tile::Grass, &HerdRules { horses: 0, ..rules }),
            None
        );
        let mut run = RunHerd::default();
        let first = next_herd(&mut run, false, Tile::Grass, &rules).expect("the first");
        assert!((rules.first.0 - 0.2..=rules.first.1 + 0.2).contains(&first), "{first}");
        let second = next_herd(&mut run, false, Tile::Grass, &rules).expect("the next");
        assert!(second > rules.every.0, "{second}");
        assert_eq!(run.came, 2);
    }

    #[test]
    fn the_first_comes_at_another_time_in_another_run() {
        let rules = HerdRules::default();
        let mut rng = TestRng(708);
        let mut firsts: Vec<u32> = (0..20)
            .map(|_| {
                let mut run = RunHerd::default();
                run.step(DT, (0.0, 0.0), false, &Ground(Tile::Grass), &rules, &mut rng);
                run.next.expect("timed at the first step") as u32
            })
            .collect();
        firsts.sort_unstable();
        firsts.dedup();
        assert!(firsts.len() > 5, "{firsts:?}");
    }

    #[test]
    fn horses_run_the_whole_track_after_the_warning() {
        let rules = HerdRules::default();
        let mut herd = Herd { middle: (10.0, 0.0), way: (1.0, 0.0), age: 0.0 };
        assert!(!herd.tramples((10.0, 0.0), 6.0, &rules), "they are still to come");
        let (mut hit, mut aside, mut far) = (false, false, 0.0_f32);
        while !herd.is_over(&rules) {
            herd.age += 1.0 / 60.0;
            hit |= herd.tramples((10.0, 0.0), 6.0, &rules);
            aside |= herd.tramples((10.0, rules.width + rules.hoof + 6.0), 6.0, &rules);
            for index in 0..rules.horses {
                far = far.max(herd.horse(index, &rules).map_or(0.0, |(x, _)| x));
            }
        }
        assert!(hit && !aside, "on the track, not beside it");
        assert!(far > rules.reach, "to its end: {far}");
        assert!((0..rules.horses).all(|index| herd.horse(index, &rules).is_none()), "all gone");
    }

    #[test]
    fn a_hero_on_foot_has_time_to_step_aside() {
        let rules = HerdRules::default();
        // From the far edge of the track, at an ordinary hero's pace.
        let room = rules.width + rules.hoof + 6.0;
        assert!(room / 60.0 < rules.warning);
    }
}
