//! The flight over the ember vale: the spark bowl in the camp's meadow sends
//! the dragon there, and the player flies it ([`Flight`]). Embers hang over the
//! vale in trails; whoever goes from one to the next without a pause keeps a
//! chain, and every so many in a row is worth more, as a golden one is.
//!
//! The vale's embers gather again some hours after a flight
//! ([`Flights::ready_in`]). What one brings home is paid in gold, a little more
//! for each flight in a row ([`FlightRules::pay`]), and its points count for
//! the dragon's hearts ([`crate::bond`]).
//!
//! The numbers are data: `flight` in `assets/data/bond.ron`. Distances are the
//! screen's, as in the camp ([`crate::hub`]), from the vale's middle. Menus
//! only: nothing here runs in a run.

use serde::{Deserialize, Serialize};

use crate::math;
use crate::tuning::{TuningError, check_numbers};
use crate::world::{Tile, WorldMap};

/// The flight's numbers, as read from `assets/data/bond.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlightRules {
    /// How long a flight lasts, from the first push.
    pub seconds: f32,
    /// The oval the dragon keeps to: how far it reaches each way.
    pub half: (f32, f32),
    /// How fast it flies, and how quickly it answers (higher is quicker).
    pub speed: f32,
    pub answers: f32,
    /// How near an ember it must fly to catch it, steps up the screen counted
    /// double.
    pub reach: f32,
    /// How many trails there are at once, how soon another follows, how many
    /// embers each has, how far apart, and how long they burn.
    pub trails: usize,
    pub every: f32,
    pub trail: u32,
    pub apart: f32,
    pub burns: f32,
    /// Every which trail ends in a golden ember, what that is worth, and how it
    /// circles: how wide and how many radians a second.
    pub golden_every: u32,
    pub golden_worth: u32,
    pub golden_circle: f32,
    pub golden_turn: f32,
    /// The longest pause between two embers of a chain, and every which of a
    /// chain is worth as much as a golden one.
    pub chain_seconds: f32,
    pub chain_every: u32,
    /// Hours until the vale's embers gather again, and until a streak of
    /// flights is over.
    pub rest_hours: u32,
    pub streak_hours: u32,
    /// The most gold a flight pays before its streak (one for each point), the
    /// percent more for each flight in a row before it, and for how many.
    pub gold_most: u32,
    pub streak_percent: u32,
    pub streak_most: u32,
}

impl FlightRules {
    pub fn validate(&self) -> Result<(), TuningError> {
        check_numbers(
            "bond: flight",
            &[
                ("seconds", self.seconds, true),
                ("half.0", self.half.0, true),
                ("half.1", self.half.1, true),
                ("speed", self.speed, true),
                ("answers", self.answers, true),
                ("reach", self.reach, true),
                ("every", self.every, true),
                ("apart", self.apart, true),
                ("burns", self.burns, true),
                ("golden_circle", self.golden_circle, false),
                ("golden_turn", self.golden_turn, false),
                ("chain_seconds", self.chain_seconds, true),
            ],
        )?;
        if self.trails == 0 || self.trail == 0 || self.golden_every == 0 || self.chain_every == 0 {
            return Err(TuningError(
                "bond: flight: trails, trail, golden_every and chain_every must be at least 1".into(),
            ));
        }
        if self.streak_hours <= self.rest_hours {
            return Err(TuningError("bond: flight: a streak must outlast the rest".into()));
        }
        Ok(())
    }

    /// The percent more gold the `streak`th flight in a row pays.
    pub fn streak_bonus(&self, streak: u32) -> u32 {
        streak.saturating_sub(1).min(self.streak_most) * self.streak_percent
    }

    /// The gold `points` pay on the `streak`th flight in a row.
    pub fn pay(&self, points: u32, streak: u32) -> u64 {
        let plain = u64::from(points.min(self.gold_most));
        plain + plain * u64::from(self.streak_bonus(streak)) / 100
    }

    /// How far out of the vale's oval `at` is: 1 on its edge.
    fn out(&self, at: (f32, f32)) -> f32 {
        math::hypot(at.0 / self.half.0, at.1 / self.half.1)
    }

    /// The vale's ground: open grass and flowers with two patches of earth the
    /// embers scorched, woods all round. `to_screen` turns a step across the ground into the vale's units.
    pub fn ground(&self, to_screen: impl Fn((f32, f32)) -> (f32, f32)) -> WorldMap {
        let middle = middle();
        let side = MAP_TILES as i32;
        let tiles = (0..side).flat_map(|y| (0..side).map(move |x| (x, y))).map(|(x, y)| {
            let centre = WorldMap::tile_center(x, y);
            let at = to_screen((centre.0 - middle.0, centre.1 - middle.1));
            let scorched = SCORCHED
                .iter()
                .map(|&((px, py), (w, h))| math::hypot((at.0 - px) / w, (at.1 - py) / h))
                .fold(f32::INFINITY, f32::min);
            match (self.out(at), crate::hub::scatter(x, y)) {
                (out, 0..=61) if out > WOODS => Tile::Tree,
                (out, 62..=67) if out > WOODS => Tile::Rock,
                _ if scorched < 1.0 => Tile::Sand,
                (_, 0..=30) => Tile::Flowers,
                (_, 31..=56) => Tile::TallGrass,
                _ => Tile::Grass,
            }
        });
        WorldMap::from_tiles(MAP_TILES, MAP_TILES, tiles.collect())
    }
}

/// The side of the vale's square map: wide enough that no view reaches past
/// its woods.
pub const MAP_TILES: u32 = 112;
/// Where the woods begin, as a share of the oval: past where the dragon's wings
/// reach.
const WOODS: f32 = 1.2;
/// The scorched patches: their middles and how far they reach.
const SCORCHED: [((f32, f32), (f32, f32)); 2] =
    [((-120.0, 34.0), (50.0, 20.0)), ((112.0, -38.0), (58.0, 24.0))];

/// The middle of the vale's map, in the world.
pub fn middle() -> (f32, f32) {
    let middle = MAP_TILES as i32 / 2;
    WorldMap::tile_center(middle, middle)
}

/// An ember over the vale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ember {
    /// Which it is, counted from the flight's first.
    pub id: u32,
    /// The trail it is of.
    trail: u32,
    home: (f32, f32),
    pub age: f32,
    pub golden: bool,
}

impl Ember {
    /// Where it is: a golden one circles its place.
    pub fn at(&self, rules: &FlightRules) -> (f32, f32) {
        if !self.golden {
            return self.home;
        }
        let turn = self.age * rules.golden_turn;
        let (x, y) = (math::cos(turn), math::sin(turn));
        (self.home.0 + x * rules.golden_circle, self.home.1 + y * rules.golden_circle * 0.5)
    }

    /// How much of its burning is left, 1 to 0.
    pub fn left(&self, rules: &FlightRules) -> f32 {
        (1.0 - self.age / rules.burns).clamp(0.0, 1.0)
    }
}

/// A flight, the player at the reins of the dragon itself.
#[derive(Debug, Clone, PartialEq)]
pub struct Flight {
    /// Seconds left.
    pub left: f32,
    pub points: u32,
    /// Embers caught without a pause.
    pub chain: u32,
    /// Where the dragon is, and how it moves.
    pub at: (f32, f32),
    pub velocity: (f32, f32),
    pub embers: Vec<Ember>,
    /// Whether it was steered yet: the clock waits for that.
    begun: bool,
    /// Seconds since the last ember.
    since: f32,
    /// Seconds to the next trail; how many trails and embers there were.
    due: f32,
    laid: u32,
    born: u32,
}

impl Flight {
    pub fn new(rules: &FlightRules) -> Self {
        Self {
            left: rules.seconds,
            points: 0,
            chain: 0,
            at: (0.0, 0.0),
            velocity: (0.0, 0.0),
            embers: Vec::new(),
            begun: false,
            since: 0.0,
            due: 0.0,
            laid: 0,
            born: 0,
        }
    }

    pub fn begun(&self) -> bool {
        self.begun
    }

    pub fn over(&self) -> bool {
        self.left <= 0.0
    }

    /// Flies `seconds` on, pushed towards `push` (at most 1 long). New trails
    /// fall by `dice`, each throw -1 to 1. Returns how many embers it caught.
    pub fn step(
        &mut self,
        seconds: f32,
        push: (f32, f32),
        rules: &FlightRules,
        mut dice: impl FnMut() -> f32,
    ) -> u32 {
        if self.over() {
            return 0;
        }
        self.begun |= push != (0.0, 0.0);
        if self.begun {
            self.left = (self.left - seconds).max(0.0);
            self.since += seconds;
            self.due -= seconds;
            self.embers.iter_mut().for_each(|ember| ember.age += seconds);
            self.embers.retain(|ember| ember.age < rules.burns);
        }
        self.steer(seconds, push, rules);
        if self.since > rules.chain_seconds {
            self.chain = 0;
        }
        let caught = self.catch(rules);
        let burning = |trail: u32| self.embers.iter().any(|ember| ember.trail == trail);
        let trails = (1..=self.laid).rev().take(rules.trails).filter(|&trail| burning(trail)).count();
        // The last ember caught, the next trail lights at once: nobody waits.
        if (self.due <= 0.0 || self.embers.is_empty()) && trails < rules.trails && !self.over() {
            self.lay(rules, &mut dice);
        }
        caught
    }

    fn steer(&mut self, seconds: f32, push: (f32, f32), rules: &FlightRules) {
        let ease = 1.0 - math::exp(-rules.answers * seconds);
        let towards = |now: f32, push: f32| now + (push * rules.speed - now) * ease;
        self.velocity = (towards(self.velocity.0, push.0), towards(self.velocity.1, push.1));
        self.at.0 += self.velocity.0 * seconds;
        self.at.1 += self.velocity.1 * seconds;
        // Held in the vale, it slides along its edge.
        let out = rules.out(self.at);
        if out > 1.0 {
            self.at = (self.at.0 / out, self.at.1 / out);
        }
    }

    fn catch(&mut self, rules: &FlightRules) -> u32 {
        let dragon = self.at;
        let near = |ember: &Ember| {
            let at = ember.at(rules);
            math::hypot(at.0 - dragon.0, (at.1 - dragon.1) * 2.0) <= rules.reach
        };
        let (caught, still): (Vec<Ember>, Vec<Ember>) = self.embers.iter().partition(|ember| near(ember));
        self.embers = still;
        for ember in &caught {
            self.chain += 1;
            self.since = 0.0;
            let bright = ember.golden || self.chain.is_multiple_of(rules.chain_every);
            self.points += if bright { rules.golden_worth } else { 1 };
        }
        caught.len() as u32
    }

    /// Lays a trail: an arc from somewhere over the vale, bending as it goes.
    fn lay(&mut self, rules: &FlightRules, dice: &mut impl FnMut() -> f32) {
        self.laid += 1;
        self.due = rules.every;
        let turn = |share: f32| share * std::f32::consts::PI;
        // Evenly over the oval, a little in from its edge.
        let (round, far) = (turn(dice()), dice().abs().sqrt() * TRAIL_OUT);
        let mut at = (math::cos(round) * far * rules.half.0, math::sin(round) * far * rules.half.1);
        // Off towards the middle rather than out of the vale.
        let mut heading = math::atan2(-at.1 * 2.0, -at.0) + turn(dice()) * TRAIL_ASIDE;
        let bend = dice() * TRAIL_BEND;
        let ends_golden = self.laid.is_multiple_of(rules.golden_every);
        for index in 0..rules.trail {
            self.born += 1;
            let golden = ends_golden && index + 1 == rules.trail;
            self.embers.push(Ember { id: self.born, trail: self.laid, home: at, age: 0.0, golden });
            at.0 += math::cos(heading) * rules.apart;
            at.1 += math::sin(heading) * rules.apart * 0.5;
            heading += bend;
        }
    }
}

/// How far out of the vale's middle a trail may begin; how far from the way to
/// the middle it may head, as a share of a half turn; and the most it bends
/// between two embers, in radians.
const TRAIL_OUT: f32 = 0.85;
const TRAIL_ASIDE: f32 = 0.35;
const TRAIL_BEND: f32 = 0.32;

/// The flights so far, saved as `flights=<last>:<streak>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Flights {
    /// When the last one landed, in seconds since 1970 by the device's clock.
    pub last: Option<u64>,
    /// How many in a row it was.
    pub streak: u32,
}

impl Flights {
    pub fn to_text(self) -> Option<String> {
        self.last.map(|last| format!("{last}:{}", self.streak))
    }

    pub fn from_text(text: &str) -> Option<Self> {
        let (last, streak) = text.split_once(':')?;
        Some(Self { last: Some(last.parse().ok()?), streak: streak.parse().ok()? })
    }

    /// Seconds until the vale's embers have gathered again, `now` being the
    /// device's clock. A last flight still to come was flown by a wrong clock:
    /// nobody waits for that one.
    pub fn ready_in(&self, now: u64, rules: &FlightRules) -> u64 {
        let rest = u64::from(rules.rest_hours) * HOUR;
        match self.last.and_then(|last| now.checked_sub(last)) {
            Some(since) => rest.saturating_sub(since),
            None => 0,
        }
    }

    /// The flights in a row as they stand at `now`: none once too long passed.
    pub fn streak_at(&self, now: u64, rules: &FlightRules) -> u32 {
        let lasts = u64::from(rules.streak_hours) * HOUR;
        match self.last {
            Some(last) if now.saturating_sub(last) <= lasts => self.streak,
            _ => 0,
        }
    }

    /// Counts a flight landed at `now`; which in a row it is.
    pub fn land(&mut self, now: u64, rules: &FlightRules) -> u32 {
        let streak = self.streak_at(now, rules).saturating_add(1);
        *self = Self { last: Some(now), streak };
        streak
    }
}

const HOUR: u64 = 3_600;

/// What a flight came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Landing {
    pub points: u32,
    /// The dragon's most points so far.
    pub best: u32,
    /// Hearts won by it.
    pub hearts: u32,
    /// Gold paid, and which flight in a row it was; 0 for one that does not
    /// count.
    pub gold: u64,
    pub streak: u32,
    /// What it did for the day's missions.
    pub missions: crate::daily::Tally,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bond::{Bond, BondRules};
    use crate::economy::{RunTally, payout};
    use crate::ports::RandomSource;
    use crate::ports::testing::TestRng;
    use crate::profile::{DragonId, Profile};

    fn rules() -> FlightRules {
        BondRules::shipped().flight
    }

    /// Flies as someone who heads for the nearest ember, `slack` seconds late
    /// to change their mind.
    fn fly(seed: u64, slack: f32) -> Flight {
        let rules = rules();
        let mut rng = TestRng(seed);
        let mut flight = Flight::new(&rules);
        let (mut push, mut wait, dt) = ((1.0, 0.0), 0.0, 1.0 / 60.0);
        while !flight.over() {
            wait -= dt;
            if wait <= 0.0 {
                wait = slack;
                let way = |ember: &Ember| {
                    let at = ember.at(&rules);
                    (at.0 - flight.at.0, at.1 - flight.at.1)
                };
                let far = |ember: &Ember| math::hypot(way(ember).0, way(ember).1);
                if let Some(ember) = flight.embers.iter().min_by(|a, b| far(a).total_cmp(&far(b))) {
                    let (way, far) = (way(ember), far(ember).max(0.01));
                    push = (way.0 / far, way.1 / far);
                }
            }
            flight.step(dt, push, &rules, || rng.range(-1.0, 1.0));
            assert!(rules.out(flight.at) <= 1.001, "out of the vale: {:?}", flight.at);
        }
        flight
    }

    fn mean(slack: f32) -> f32 {
        (1..=20).map(|seed| fly(seed * 7919, slack).points).sum::<u32>() as f32 / 20.0
    }

    /// A slow player has the bronze, a quick one the gold, and nobody gets
    /// either by hovering.
    #[test]
    fn the_medals_ask_for_what_players_can_do() {
        let [bronze, silver, gold] = BondRules::shipped().medals.map(|points| points as f32);
        let (quick, slow) = (mean(0.05), mean(0.9));
        assert!(slow >= bronze && slow < gold, "slow {slow}, quick {quick}, silver {silver}");
        assert!(quick >= gold, "slow {slow}, quick {quick}");
        let mut idle = Flight::new(&rules());
        for _ in 0..10_000 {
            idle.step(0.1, (0.0, 0.0), &rules(), || 0.9);
        }
        assert!(!idle.over() && !idle.begun(), "the clock waits for the first push");
    }

    /// However quick the dragon, there is always an ember to fly for.
    #[test]
    fn the_vale_is_never_empty() {
        let rules = rules();
        let mut rng = TestRng(7);
        let mut flight = Flight::new(&rules);
        while !flight.over() {
            let to = flight.embers.first().map_or((1.0, 0.0), |ember| ember.at(&rules));
            flight.at = to;
            flight.step(1.0 / 60.0, (1.0, 0.0), &rules, || rng.range(-1.0, 1.0));
            assert!(flight.over() || !flight.embers.is_empty(), "{} s left", flight.left);
        }
    }

    /// Flying is a treat between runs, no way round them: a minute of it pays
    /// about what a minute of a first run does, and a whole day of flights at
    /// the longest streak less than one cleared realm.
    #[test]
    fn flights_pay_no_more_than_runs_do() {
        let rules = rules();
        let first_run = RunTally { kills: 80, seconds: 150.0, objectives_done: 1, ..RunTally::default() };
        let a_minute = payout(&first_run).total() as f32 / 2.5;
        let flown = rules.pay(mean(0.4) as u32, 1) as f32 / rules.seconds * 60.0;
        assert!(flown <= a_minute * 1.5, "{flown} a minute flown, {a_minute} fought");
        let clear = RunTally {
            kills: 501,
            seconds: 1200.0,
            dragons_slain: 3,
            objectives_done: 3,
            cleared: true,
            ..RunTally::default()
        };
        let a_day = rules.pay(u32::MAX, u32::MAX) * u64::from(24 / rules.rest_hours);
        assert!(a_day < payout(&clear).total() / 2, "{a_day} a day");
    }

    #[test]
    fn a_chain_makes_embers_brighter_and_breaks_after_a_pause() {
        let rules = rules();
        let mut flight = Flight::new(&rules);
        let ember = |id| Ember { id, trail: 0, home: (0.0, 0.0), age: 0.0, golden: false };
        flight.begun = true;
        flight.due = f32::INFINITY;
        flight.embers = (0..rules.chain_every).map(ember).collect();
        // One burns out of reach, so that no other trail is lit.
        flight.embers.push(Ember { home: (200.0, 0.0), age: -60.0, ..ember(99) });
        assert_eq!(flight.step(0.01, (0.0, 0.0), &rules, || 0.0), rules.chain_every);
        assert_eq!(flight.points, rules.chain_every - 1 + rules.golden_worth);
        assert_eq!(flight.chain, rules.chain_every);
        flight.step(rules.chain_seconds * 0.9, (0.0, 0.0), &rules, || 0.0);
        assert_eq!(flight.chain, rules.chain_every, "still going");
        flight.step(rules.chain_seconds * 0.2, (0.0, 0.0), &rules, || 0.0);
        assert_eq!(flight.chain, 0);
    }

    #[test]
    fn a_golden_ember_circles_and_counts_more() {
        let rules = rules();
        let mut flight = Flight::new(&rules);
        let golden = Ember { id: 1, trail: 1, home: (0.0, 0.0), age: 0.0, golden: true };
        assert_ne!(golden.at(&rules), Ember { age: 0.3, ..golden }.at(&rules));
        flight.at = golden.at(&rules);
        flight.embers = vec![golden];
        flight.step(0.0, (0.0, 0.0), &rules, || 0.0);
        assert_eq!(flight.points, rules.golden_worth);
    }

    #[test]
    fn the_embers_gather_again_after_a_rest_and_a_streak_lasts_longer() {
        let rules = rules();
        let (rest, lasts) = (u64::from(rules.rest_hours) * HOUR, u64::from(rules.streak_hours) * HOUR);
        assert_eq!(rules.rest_hours, 4);
        let mut flights = Flights::default();
        let now = 1_800_000_000;
        assert_eq!((flights.ready_in(now, &rules), flights.streak_at(now, &rules)), (0, 0));
        assert_eq!(flights.land(now, &rules), 1);
        assert_eq!(flights.ready_in(now + 60, &rules), rest - 60);
        assert_eq!(flights.ready_in(now + rest, &rules), 0);
        assert_eq!(flights.land(now + rest, &rules), 2);
        let last = now + rest;
        assert_eq!(flights.streak_at(last + lasts, &rules), 2);
        assert_eq!(flights.streak_at(last + lasts + 1, &rules), 0);
        assert_eq!(flights.land(last + lasts + 1, &rules), 1, "it starts anew, nothing else is lost");
        assert_eq!(flights.ready_in(now, &rules), 0, "a clock set right again locks nobody out");
        assert_eq!(Flights::from_text(&flights.to_text().unwrap()), Some(flights));
        assert_eq!(Flights::default().to_text(), None);
        assert_eq!(Flights::from_text("soon:1"), None);
    }

    #[test]
    fn a_streak_pays_more_up_to_a_point() {
        let rules = rules();
        assert_eq!(rules.pay(40, 1), 40);
        assert!(rules.pay(40, 2) > rules.pay(40, 1));
        let most = rules.streak_most + 1;
        assert_eq!(rules.pay(40, most), rules.pay(40, most + 50));
        assert_eq!(rules.pay(u32::MAX, 1), u64::from(rules.gold_most));
    }

    #[test]
    fn landing_pays_once_a_rest_and_keeps_the_best() {
        let bond = BondRules::shipped();
        let mut profile = Profile::default();
        let now = 1_800_000_000;
        let first = profile.land(&bond, DragonId::Cinder, bond.medals[1], now);
        assert_eq!((first.hearts, first.streak), (2, 1));
        assert_eq!((first.gold, profile.gold), (bond.flight.pay(bond.medals[1], 1), first.gold));
        // Too soon, it pays nothing and moves no clock.
        let soon = profile.land(&bond, DragonId::Cinder, 5, now + 60);
        assert_eq!((soon.gold, soon.streak, soon.best), (0, 0, bond.medals[1]));
        assert_eq!(profile.flights.last, Some(now));
        // Nor does one that caught nothing.
        let later = now + u64::from(bond.flight.rest_hours) * HOUR;
        assert_eq!(profile.land(&bond, DragonId::Cinder, 0, later).streak, 0);
        assert_eq!(profile.flights.ready_in(later, &bond.flight), 0);
        assert_eq!(profile.land(&bond, DragonId::Cinder, 5, later).streak, 2);
        assert_eq!(profile.bond(DragonId::Cinder), Bond { best: bond.medals[1], runs: 0 });
        assert_eq!(Profile::from_text(&profile.to_text()).flights, profile.flights);
    }

    #[test]
    fn the_vale_is_open_with_woods_round_it() {
        let rules = rules();
        let map = rules.ground(|step| step);
        let middle = MAP_TILES as i32 / 2;
        assert!(map.tile(middle, middle).is_walkable());
        let count = |wanted: Tile| {
            (0..MAP_TILES as i32)
                .flat_map(|x| (0..MAP_TILES as i32).map(move |y| (x, y)))
                .filter(|&(x, y)| map.tile(x, y) == wanted)
                .count()
        };
        assert!(count(Tile::Sand) > 20 && count(Tile::Tree) > 1_000);
    }
}
