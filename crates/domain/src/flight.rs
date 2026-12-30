//! The flight over the ember vale: the spark bowl in the camp's meadow sends
//! the dragon there, and the player flies it ([`Flight`]), each dragon over a
//! place of its own ([`Area`]). Embers hang in trails as high as the dragon
//! flies ([`FlightRules::shown`]): what its drawn body touches is caught
//! ([`Flight::step`]). Whoever goes from one to the next without a pause keeps a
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

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::math;
use crate::profile::DragonId;
use crate::tuning::{TuningError, check_numbers};
use crate::world::WorldMap;

mod area;

pub use area::{Area, Golden, Ground, Patch, Sky, Stand, Trails, ValeProp, Wind};

/// The flight's numbers, as read from `assets/data/bond.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlightRules {
    /// How long a flight lasts, from the first push.
    pub seconds: f32,
    /// The oval the dragon keeps to: how far it reaches each way.
    pub half: (f32, f32),
    /// How fast it flies, and how quickly it answers (higher is quicker).
    pub speed: f32,
    pub answers: f32,
    /// How high over the ground the dragon flies, and the embers hang: the
    /// same, so what looks near is near.
    pub height: f32,
    /// How large an ember is drawn, from its middle to its edge, plain and
    /// golden.
    pub ember: (f32, f32),
    /// How far past the drawn dragon's edge it still catches an ember.
    pub reach: f32,
    /// From how far past its edge embers drift to the dragon, and how fast.
    pub pull: (f32, f32),
    /// How many trails there are at once, how soon another follows, how many
    /// embers each has, and how long they burn.
    pub trails: usize,
    pub every: f32,
    pub trail: u32,
    pub burns: f32,
    /// Every which trail ends in a golden ember, and what that is worth.
    pub golden_every: u32,
    pub golden_worth: u32,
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
    /// Where each dragon flies.
    pub areas: BTreeMap<DragonId, Area>,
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
                ("height", self.height, true),
                ("ember.0", self.ember.0, true),
                ("ember.1", self.ember.1, true),
                ("reach", self.reach, false),
                ("pull.0", self.pull.0, false),
                ("pull.1", self.pull.1, false),
                ("every", self.every, true),
                ("burns", self.burns, true),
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
        for &dragon in DragonId::ALL {
            let name = format!("bond: flight: areas.{dragon:?}");
            let area = self.areas.get(&dragon).ok_or_else(|| TuningError(format!("{name} is missing")))?;
            area.validate(&name, self)?;
        }
        Ok(())
    }

    /// Where `dragon` flies.
    pub fn area(&self, dragon: DragonId) -> &Area {
        &self.areas[&dragon]
    }

    /// Where what flies over the vale's point `at` shows: the dragon and the
    /// embers alike.
    pub fn shown(&self, at: (f32, f32)) -> (f32, f32) {
        (at.0, at.1 + self.height)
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
}

/// The side of the vale's square map: wide enough that no view reaches past
/// its woods.
pub const MAP_TILES: u32 = 112;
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
    /// Where it is, and where it was a step ago.
    pub at: (f32, f32),
    was: (f32, f32),
    pub age: f32,
    pub golden: bool,
}

impl Ember {
    fn new(id: u32, trail: u32, home: (f32, f32), golden: bool, moves: Golden) -> Self {
        let mut ember = Self { id, trail, home, at: home, was: home, age: 0.0, golden };
        ember.at = ember.place(moves);
        ember.was = ember.at;
        ember
    }

    /// Where it is by its age: a golden one circles its place.
    fn place(&self, moves: Golden) -> (f32, f32) {
        if !self.golden {
            return self.home;
        }
        let turn = self.age * moves.turn;
        let (x, y) = (math::cos(turn), math::sin(turn));
        (self.home.0 + x * moves.circle, self.home.1 + y * moves.circle * 0.5)
    }

    /// How much of its burning is left, 1 to 0.
    pub fn left(&self, rules: &FlightRules) -> f32 {
        (1.0 - self.age / rules.burns).clamp(0.0, 1.0)
    }

    /// How large it is drawn at its brightest, from its middle to its edge.
    pub fn size(&self, rules: &FlightRules) -> f32 {
        if self.golden { rules.ember.1 } else { rules.ember.0 }
    }
}

/// A flight, the player at the reins of the dragon itself.
#[derive(Debug, Clone, PartialEq)]
pub struct Flight {
    /// Who flies, and so where.
    pub dragon: DragonId,
    /// Half the size the dragon is drawn in, each way.
    pub body: (f32, f32),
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
    /// How the last trail was thrown, for one that answers it.
    thrown: Throw,
}

/// A trail as the dice fell: where it starts (its way round the vale and how
/// far out), how it heads and how it bends, each -1 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Throw {
    round: f32,
    far: f32,
    aside: f32,
    bend: f32,
}

impl Flight {
    /// A flight of `dragon`, drawn twice `body` large.
    pub fn new(rules: &FlightRules, dragon: DragonId, body: (f32, f32)) -> Self {
        Self {
            dragon,
            body,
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
            thrown: Throw::default(),
        }
    }

    pub fn begun(&self) -> bool {
        self.begun
    }

    pub fn over(&self) -> bool {
        self.left <= 0.0
    }

    /// Flies `seconds` on, pushed towards `push` (at most 1 long). New trails
    /// fall by `dice`, each throw -1 to 1. Returns how many embers it caught:
    /// all that its body touched on its way.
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
        let area = rules.area(self.dragon);
        let was = self.at;
        self.begun |= push != (0.0, 0.0);
        if self.begun {
            self.left = (self.left - seconds).max(0.0);
            self.since += seconds;
            self.due -= seconds;
        }
        self.steer(seconds, push, rules);
        if self.begun {
            self.pull(seconds, rules);
        }
        for ember in &mut self.embers {
            ember.was = ember.at;
            ember.at = ember.place(area.golden);
        }
        if self.since > rules.chain_seconds {
            self.chain = 0;
        }
        let caught = self.catch(was, rules);
        self.embers.retain(|ember| ember.age < rules.burns);
        let burning = |trail: u32| self.embers.iter().any(|ember| ember.trail == trail);
        let trails = (1..=self.laid).rev().take(rules.trails).filter(|&trail| burning(trail)).count();
        // The last ember caught, the next trail lights at once: nobody waits.
        if (self.due <= 0.0 || self.embers.is_empty()) && trails < rules.trails && !self.over() {
            self.lay(rules, &mut dice);
        }
        caught
    }

    fn steer(&mut self, seconds: f32, push: (f32, f32), rules: &FlightRules) {
        let area = rules.area(self.dragon);
        let ease = 1.0 - math::exp(-rules.answers * area.answers * seconds);
        let blown = area.wind.filter(|_| self.begun).map_or((0.0, 0.0), |w| w.at(rules.seconds - self.left));
        let towards = |now: f32, push: f32| now + (push * rules.speed - now) * ease;
        self.velocity = (towards(self.velocity.0, push.0), towards(self.velocity.1, push.1));
        self.at.0 += (self.velocity.0 + blown.0) * seconds;
        self.at.1 += (self.velocity.1 + blown.1) * seconds;
        // Held in the vale, it slides along its edge.
        let out = rules.out(self.at);
        if out > 1.0 {
            self.at = (self.at.0 / out, self.at.1 / out);
        }
    }

    /// Ages the embers, and draws those near the dragon to it.
    fn pull(&mut self, seconds: f32, rules: &FlightRules) {
        let (dragon, body) = (self.at, self.body);
        for ember in &mut self.embers {
            ember.age += seconds;
            let way = (dragon.0 - ember.at.0, dragon.1 - ember.at.1);
            let past = |way: f32, half: f32| (way.abs() - half - ember.size(rules)).max(0.0);
            let far = math::hypot(way.0, way.1).max(0.01);
            if math::hypot(past(way.0, body.0), past(way.1, body.1)) <= rules.pull.0 {
                let share = (rules.pull.1 * seconds / far).min(1.0);
                ember.home = (ember.home.0 + way.0 * share, ember.home.1 + way.1 * share);
            }
        }
    }

    /// Catches what the dragon's drawn body touched on its way from `was`. Both
    /// fly at one height, so on the screen they are as far apart as here.
    fn catch(&mut self, was: (f32, f32), rules: &FlightRules) -> u32 {
        let (now, body) = (self.at, self.body);
        let touched = |ember: &Ember| {
            let half = ember.size(rules) + rules.reach;
            let from = (ember.was.0 - was.0, ember.was.1 - was.1);
            let to = (ember.at.0 - now.0, ember.at.1 - now.1);
            crosses(from, to, (body.0 + half, body.1 + half))
        };
        let (caught, still): (Vec<Ember>, Vec<Ember>) = self.embers.iter().partition(|ember| touched(ember));
        self.embers = still;
        for ember in &caught {
            self.chain += 1;
            self.since = 0.0;
            let bright = ember.golden || self.chain.is_multiple_of(rules.chain_every);
            self.points += if bright { rules.golden_worth } else { 1 };
        }
        caught.len() as u32
    }

    /// Lays a trail: from somewhere over the vale, bending as its area's do.
    fn lay(&mut self, rules: &FlightRules, dice: &mut impl FnMut() -> f32) {
        let area = rules.area(self.dragon);
        self.laid += 1;
        self.due = rules.every;
        let answers = matches!(area.trails, Trails::Crescents(_)) && self.laid.is_multiple_of(2);
        self.thrown = if answers {
            // Across the middle from the last.
            Throw { round: self.thrown.round + 1.0, ..self.thrown }
        } else {
            Throw { round: dice(), far: dice(), aside: dice(), bend: dice() }
        };
        let turn = |share: f32| share * std::f32::consts::PI;
        // Evenly over the oval, a little in from its edge.
        let (round, far) = (turn(self.thrown.round), self.thrown.far.abs().sqrt() * TRAIL_OUT);
        let mut at = (math::cos(round) * far * rules.half.0, math::sin(round) * far * rules.half.1);
        // Off towards the middle rather than out of the vale.
        let mut heading = math::atan2(-at.1 * 2.0, -at.0) + turn(self.thrown.aside) * TRAIL_ASIDE;
        let mut places = Vec::new();
        for index in 0..rules.trail {
            places.push(at);
            at.0 += math::cos(heading) * area.apart;
            at.1 += math::sin(heading) * area.apart * 0.5;
            heading += area.trails.turn(index, rules.trail, self.thrown.bend);
        }
        hold(&mut places, rules);
        let ends_golden = self.laid.is_multiple_of(rules.golden_every);
        for (index, place) in (1..).zip(places) {
            self.born += 1;
            let golden = ends_golden && index == rules.trail;
            self.embers.push(Ember::new(self.born, self.laid, place, golden, area.golden));
        }
    }
}

/// Moves a trail as it is, whole, to where the dragon reaches all of it.
fn hold(places: &mut [(f32, f32)], rules: &FlightRules) {
    for _ in 0..HOLD_STEPS {
        let farthest = places.iter().copied().max_by(|&a, &b| rules.out(a).total_cmp(&rules.out(b)));
        let Some(farthest) = farthest.filter(|&at| rules.out(at) > TRAIL_HELD) else { return };
        let back = 1.0 - TRAIL_HELD / rules.out(farthest);
        for place in &mut *places {
            *place = (place.0 - farthest.0 * back, place.1 - farthest.1 * back);
        }
    }
}

/// Whether the way from `from` to `to` comes into the box reaching `half` each
/// way round the middle.
fn crosses(from: (f32, f32), to: (f32, f32), half: (f32, f32)) -> bool {
    // The share of the way on which it is between the box's two sides, for each axis.
    let between = |from: f32, to: f32, half: f32| {
        let way = to - from;
        if way == 0.0 {
            return if from.abs() <= half { (0.0, 1.0) } else { (1.0, 0.0) };
        }
        let (a, b) = ((-half - from) / way, (half - from) / way);
        (a.min(b), a.max(b))
    };
    let (x, y) = (between(from.0, to.0, half.0), between(from.1, to.1, half.1));
    x.0.max(y.0).max(0.0) <= x.1.min(y.1).min(1.0)
}

/// How far out of the vale's middle a trail may begin; how far from the way to
/// the middle it may head, as a share of a half turn; how far out it may reach;
/// and in how many steps at most it is moved back in.
const TRAIL_OUT: f32 = 0.85;
const TRAIL_ASIDE: f32 = 0.35;
const TRAIL_HELD: f32 = 0.9;
const HOLD_STEPS: usize = 12;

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
    use crate::profile::Profile;
    use crate::world::Tile;

    fn rules() -> FlightRules {
        BondRules::shipped().flight
    }

    /// Half the drawn size of a hatchling, a fledgling and a drake.
    const BODIES: [(f32, f32); 3] = [(9.0, 9.0), (13.0, 13.0), (14.0, 14.0)];
    /// The quickest and the slowest screens there are, and a hitch.
    const FRAMES: [f32; 4] = [1.0 / 144.0, 1.0 / 60.0, 1.0 / 20.0, 0.25];

    fn flight(rules: &FlightRules) -> Flight {
        Flight::new(rules, DragonId::Cinder, BODIES[0])
    }

    /// Flies as someone who heads for the nearest ember, `slack` seconds late
    /// to change their mind.
    fn fly(dragon: DragonId, body: (f32, f32), seed: u64, slack: f32, rules: &FlightRules) -> Flight {
        let mut rng = TestRng(seed);
        let mut flight = Flight::new(rules, dragon, body);
        let (mut push, mut wait, dt) = ((1.0, 0.0), 0.0, 1.0 / 60.0);
        while !flight.over() {
            wait -= dt;
            if wait <= 0.0 {
                wait = slack;
                let way = |ember: &Ember| (ember.at.0 - flight.at.0, ember.at.1 - flight.at.1);
                let far = |ember: &Ember| math::hypot(way(ember).0, way(ember).1);
                if let Some(ember) = flight.embers.iter().min_by(|a, b| far(a).total_cmp(&far(b))) {
                    let (way, far) = (way(ember), far(ember).max(0.01));
                    push = (way.0 / far, way.1 / far);
                }
            }
            flight.step(dt, push, rules, || rng.range(-1.0, 1.0));
            assert!(rules.out(flight.at) <= 1.001, "out of the vale: {:?}", flight.at);
        }
        flight
    }

    fn mean_of(dragon: DragonId, body: (f32, f32), slack: f32) -> f32 {
        let rules = rules();
        (1..=40).map(|seed| fly(dragon, body, seed * 7919, slack, &rules).points).sum::<u32>() as f32 / 40.0
    }

    fn mean(slack: f32) -> f32 {
        mean_of(DragonId::Cinder, BODIES[0], slack)
    }

    /// A slow player has the bronze, a quick one the gold, and nobody gets
    /// either by hovering.
    #[test]
    fn the_medals_ask_for_what_players_can_do() {
        let [bronze, silver, gold] = BondRules::shipped().medals.map(|points| points as f32);
        for &dragon in DragonId::ALL {
            let (quick, slow) = (mean_of(dragon, BODIES[0], 0.05), mean_of(dragon, BODIES[0], 1.2));
            assert!(slow >= bronze && slow < gold, "{dragon:?}: slow {slow}, quick {quick}, silver {silver}");
            assert!(quick >= gold, "{dragon:?}: slow {slow}, quick {quick}");
        }
        let mut idle = flight(&rules());
        for _ in 0..10_000 {
            idle.step(0.1, (0.0, 0.0), &rules(), || 0.9);
        }
        assert!(!idle.over() && !idle.begun(), "the clock waits for the first push");
    }

    /// No dragon is picked for what its area pays.
    #[test]
    fn every_area_pays_about_the_same() {
        for slack in [0.05, 0.4, 0.9] {
            let means: Vec<_> =
                DragonId::ALL.iter().map(|&dragon| (dragon, mean_of(dragon, BODIES[0], slack))).collect();
            let all = means.iter().map(|(_, mean)| mean).sum::<f32>() / means.len() as f32;
            assert!(
                means.iter().all(|(_, mean)| (mean / all - 1.0).abs() < 0.12),
                "{slack} s late, {all} on average: {means:?}"
            );
        }
    }

    /// A flight with one ember to catch, `off` from the dragon at the vale's
    /// middle, and no more to come.
    fn one_ember(body: (f32, f32), off: (f32, f32), golden: bool, rules: &FlightRules) -> Flight {
        let moves = rules.area(DragonId::Cinder).golden;
        let mut ember = Ember::new(1, 1, off, golden, moves);
        // The golden one's circle passes there.
        let place = ember.place(moves);
        ember.home = (off.0 * 2.0 - place.0, off.1 * 2.0 - place.1);
        (ember.at, ember.was) = (off, off);
        // One burns far off, so that no other trail is lit.
        let other = Ember { age: -60.0, ..Ember::new(2, 0, (240.0, 100.0), false, moves) };
        let (due, embers) = (f32::INFINITY, vec![ember, other]);
        Flight { body, begun: true, due, embers, ..flight(rules) }
    }

    /// Whatever the dragon's picture covers is caught in that very frame:
    /// embers hung under the drawn dragon and were not (a step up the screen
    /// counted double).
    #[test]
    fn an_ember_anywhere_under_the_drawn_dragon_is_caught() {
        let rules = rules();
        for (body, golden) in BODIES.into_iter().flat_map(|body| [(body, false), (body, true)]) {
            let size = if golden { rules.ember.1 } else { rules.ember.0 };
            let (wide, tall) = ((body.0 + size) as i32, (body.1 + size) as i32);
            for (x, y) in (-wide..=wide).flat_map(|x| (-tall..=tall).map(move |y| (x as f32, y as f32))) {
                for dt in FRAMES {
                    let mut flight = one_ember(body, (x, y), golden, &rules);
                    assert_eq!(
                        flight.step(dt, (0.0, 0.0), &rules, || 0.0),
                        1,
                        "{body:?}: {x}, {y} in {dt} s"
                    );
                }
            }
        }
    }

    /// However slow the screen, the dragon flies past no ember its picture
    /// brushed; and what is well clear of it stays.
    #[test]
    fn no_ember_on_the_way_is_skipped() {
        let mut rules = rules();
        rules.pull = (0.0, 0.0);
        for (body, dt) in BODIES.into_iter().flat_map(|body| FRAMES.map(|dt| (body, dt))) {
            for (way, side) in [((1.0, 0.0), (0.0, 1.0)), ((0.0, 1.0), (1.0, 0.0)), ((-1.0, 0.0), (0.0, 1.0))]
            {
                let caught = |aside: f32| {
                    let ahead = 60.0;
                    let off = (way.0 * ahead + side.0 * aside, way.1 * ahead + side.1 * aside);
                    let mut flight = one_ember(body, off, false, &rules);
                    flight.velocity = (way.0 * rules.speed, way.1 * rules.speed);
                    (0..(0.8 / dt) as u32 + 1).map(|_| flight.step(dt, way, &rules, || 0.0)).sum::<u32>() == 1
                };
                let touches = body.0 + rules.ember.0;
                for aside in [0.0, touches * 0.5, touches - 0.1, 0.1 - touches] {
                    assert!(caught(aside), "{body:?} in {dt} s frames, {aside} aside");
                }
                assert!(!caught(touches + rules.reach + 1.0), "{body:?}: that was a miss");
            }
        }
    }

    #[test]
    fn embers_near_the_dragon_drift_to_it() {
        let rules = rules();
        let edge = BODIES[0].0 + rules.ember.0 + rules.reach;
        let mut near = one_ember(BODIES[0], (edge + 2.0, 0.0), false, &rules);
        assert_eq!((0..30).map(|_| near.step(1.0 / 60.0, (0.0, 0.0), &rules, || 0.0)).sum::<u32>(), 1);
        let mut far = one_ember(BODIES[0], (edge + rules.pull.0 + 2.0, 0.0), false, &rules);
        assert_eq!((0..30).map(|_| far.step(1.0 / 60.0, (0.0, 0.0), &rules, || 0.0)).sum::<u32>(), 0);
    }

    /// The dragon and the embers show at one height.
    #[test]
    fn an_ember_shows_where_the_dragon_over_it_does() {
        let rules = rules();
        let (dragon, ember) = (rules.shown((10.0, 5.0)), rules.shown((10.0, 9.0)));
        assert_eq!((ember.0 - dragon.0, ember.1 - dragon.1), (0.0, 4.0));
        assert_eq!(dragon.1, 5.0 + rules.height);
    }

    /// Every trail hangs where the dragon gets to, in every area.
    #[test]
    fn every_ember_is_within_reach() {
        let rules = rules();
        for &dragon in DragonId::ALL {
            let mut rng = TestRng(11);
            let mut flight = Flight::new(&rules, dragon, BODIES[0]);
            for _ in 0..400 {
                flight.embers.clear();
                flight.lay(&rules, &mut || rng.range(-1.0, 1.0));
                for ember in &flight.embers {
                    assert!(rules.out(ember.home) < 0.95, "{dragon:?}: {ember:?}");
                    // Where it circles too.
                    let out = rules.out(ember.at).max(1.0);
                    let off = (ember.at.0 * (1.0 - 1.0 / out), ember.at.1 * (1.0 - 1.0 / out));
                    let half = BODIES[0].0 + ember.size(&rules);
                    assert!(off.0.abs() <= half && off.1.abs() <= half, "{dragon:?}: {ember:?}");
                }
            }
        }
    }

    #[test]
    fn a_gust_carries_the_dragon_once_it_flies() {
        let rules = rules();
        let blown = |begun: bool| {
            let mut flight = Flight { begun, ..Flight::new(&rules, DragonId::Volta, BODIES[0]) };
            (0..120).for_each(|_| _ = flight.step(1.0 / 60.0, (0.0, 0.0), &rules, || 1.0));
            flight.at.0
        };
        assert_eq!(blown(false), 0.0);
        assert!(blown(true) > 5.0);
    }

    /// However quick the dragon, there is always an ember to fly for.
    #[test]
    fn the_vale_is_never_empty() {
        let rules = rules();
        for &dragon in DragonId::ALL {
            let mut rng = TestRng(7);
            let mut flight = Flight::new(&rules, dragon, BODIES[0]);
            while !flight.over() {
                flight.at = flight.embers.first().map_or((1.0, 0.0), |ember| ember.at);
                flight.step(1.0 / 60.0, (1.0, 0.0), &rules, || rng.range(-1.0, 1.0));
                assert!(flight.over() || !flight.embers.is_empty(), "{} s left", flight.left);
            }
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
        let mut flight = flight(&rules);
        let moves = rules.area(DragonId::Cinder).golden;
        let ember = |id| Ember::new(id, 0, (0.0, 0.0), false, moves);
        flight.begun = true;
        flight.due = f32::INFINITY;
        flight.embers = (0..rules.chain_every).map(ember).collect();
        // One burns out of reach, so that no other trail is lit.
        flight.embers.push(Ember { age: -60.0, ..Ember::new(99, 0, (200.0, 0.0), false, moves) });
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
        let mut flight = flight(&rules);
        let golden = Ember::new(1, 1, (0.0, 0.0), true, rules.area(DragonId::Cinder).golden);
        let moves = rules.area(DragonId::Cinder).golden;
        assert_ne!(golden.at, Ember { age: 0.3, ..golden }.place(moves));
        flight.at = golden.at;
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

    /// Each dragon flies over ground of its own, open under it and grown over
    /// or strewn with rocks all round.
    #[test]
    fn every_area_is_open_with_an_edge_round_it() {
        let rules = rules();
        let maps: Vec<_> =
            DragonId::ALL.iter().map(|&dragon| rules.area(dragon).map(&rules, |step| step)).collect();
        let tiles = |map: &WorldMap, inside: bool| {
            let middle = middle();
            (0..MAP_TILES as i32)
                .flat_map(|x| (0..MAP_TILES as i32).map(move |y| (x, y)))
                .filter(|&(x, y)| {
                    let at = WorldMap::tile_center(x, y);
                    (rules.out((at.0 - middle.0, at.1 - middle.1)) < 1.1) == inside
                })
                .map(|(x, y)| map.tile(x, y))
                .collect::<Vec<_>>()
        };
        let stands = |tile: &Tile| matches!(tile, Tile::Tree | Tile::Rock | Tile::Ruin);
        for (index, map) in maps.iter().enumerate() {
            assert!(!tiles(map, true).iter().any(stands), "nothing hides an ember");
            assert!(tiles(map, false).iter().filter(|tile| stands(tile)).count() > 2_000);
            assert!(tiles(map, true).contains(&Tile::Water));
            assert!(maps[index + 1..].iter().all(|other| other != map));
        }
    }

    #[test]
    fn a_broken_area_is_refused() {
        let refused = |break_it: &dyn Fn(&mut FlightRules)| {
            let mut rules = rules();
            break_it(&mut rules);
            rules.validate().unwrap_err().to_string()
        };
        let area = |rules: &mut FlightRules, change: &dyn Fn(&mut Area)| {
            change(rules.areas.get_mut(&DragonId::Volta).unwrap());
        };
        assert!(refused(&|rules| _ = rules.areas.remove(&DragonId::Volta)).contains("Volta is missing"));
        let gale = Some(Wind { blows: (200.0, 0.0), every: 5.0 });
        assert!(refused(&|rules| area(rules, &|area| area.wind = gale)).contains("wind"));
        assert!(refused(&|rules| area(rules, &|area| area.ground.base = Tile::Tree)).contains("edge"));
        assert!(
            refused(&|rules| area(rules, &|area| area.ground.edge = vec![(Tile::Rock, 101)])).contains("100")
        );
    }
}
