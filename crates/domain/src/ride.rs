//! Riding the dragon friend (#591): a hero who runs one way for a while
//! without being hurt is picked up by the grown dragon and carried fast. A
//! blow throws them off, standing still sets them down. When it begins and
//! ends; `combat` runs it, `world` makes the hero faster.

use serde::{Deserialize, Serialize};

use crate::math;
use crate::tuning::{TuningError, check_numbers};

/// The ride's numbers, `ride` in `assets/data/progression.ron`, which
/// explains each.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RideRules {
    pub after: f32,
    pub turn: f32,
    pub speed: f32,
    pub still: f32,
    pub halt: f32,
    pub rest: f32,
    pub most: f32,
    pub swoop: f32,
    pub hover: f32,
    pub lift: (f32, f32),
    pub climb: f32,
}

impl Default for RideRules {
    fn default() -> Self {
        Self {
            after: 2.5,
            turn: 0.6,
            speed: 1.6,
            still: 30.0,
            halt: 0.3,
            rest: 6.0,
            most: 10.0,
            swoop: 0.12,
            hover: -2.0,
            lift: (2.0, 18.0),
            climb: 70.0,
        }
    }
}

impl RideRules {
    pub(crate) fn validate(&self) -> Result<(), TuningError> {
        check_numbers(
            "ride",
            &[
                ("after", self.after, true),
                ("turn", self.turn, true),
                ("speed", self.speed, true),
                ("still", self.still, false),
                ("halt", self.halt, false),
                ("rest", self.rest, false),
                ("most", self.most, true),
                ("swoop", self.swoop, true),
                ("lift", self.lift.0, false),
                ("lift over trees", self.lift.1, false),
                ("climb", self.climb, true),
            ],
        )?;
        if !self.hover.is_finite() {
            return Err(TuningError(format!("ride: hover must be a number, got {}", self.hover)));
        }
        Ok(())
    }

    /// How high the dragon is seen `dt` seconds after it was `up`: carrying
    /// nobody (`None`) it comes down; `Some(true)` over trees or water.
    pub fn climbs(&self, up: f32, carrying: Option<bool>, dt: f32) -> f32 {
        let to = carrying.map_or(0.0, |over| if over { self.lift.1 } else { self.lift.0 });
        up + (to - up).clamp(-self.climb * dt, self.climb * dt)
    }
}

/// What came of a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RideEvent {
    /// The dragon picks the hero up.
    Mounted,
    /// It sets them down: they stood still, or a boss came.
    SetDown,
    /// A blow threw them off.
    Thrown,
}

/// Where a run or a ride stands.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Ride {
    riding: bool,
    /// The way the hero has run, and for how many seconds; riding, the way
    /// they last went, and for how long they have been up.
    heading: (f32, f32),
    run: f32,
    /// Seconds a rider has stood still.
    halted: f32,
    /// The ride is over as soon as there is ground to be set down on, and
    /// whether a blow ended it.
    leaving: bool,
    thrown: bool,
    /// Seconds until the dragon carries again.
    rest: f32,
}

impl Ride {
    pub fn riding(&self) -> bool {
        self.riding
    }

    /// The way the dragon flies of its own accord: a ride that is over above
    /// trees or water goes straight on until there is ground.
    pub fn onward(&self) -> Option<(f32, f32)> {
        (self.riding && self.leaving).then_some(self.heading)
    }

    /// A step of `dt` seconds in which the hero `moved` that far (world
    /// units) and was `hurt` or not. `able`: the dragon can carry them now.
    /// `ground` tells whether the hero could stand, and walk on, where they
    /// are; it is asked only when a ride is to end.
    pub fn step(
        &mut self,
        dt: f32,
        moved: (f32, f32),
        hurt: bool,
        able: bool,
        ground: impl FnOnce() -> bool,
        rules: &RideRules,
    ) -> Option<RideEvent> {
        self.rest = (self.rest - dt).max(0.0);
        let far = math::hypot(moved.0, moved.1);
        let runs = far > rules.still * dt;
        let way = if runs { (moved.0 / far, moved.1 / far) } else { self.heading };
        if self.riding {
            self.run += dt;
            self.halted = if runs { 0.0 } else { self.halted + dt };
            self.heading = way;
            self.thrown |= hurt;
            self.leaving |= self.thrown || !able || self.halted > rules.halt || self.run > rules.most;
            if !self.leaving || !ground() {
                return None;
            }
            let thrown = self.thrown;
            *self = Self { rest: if thrown { rules.rest } else { 0.0 }, ..Self::default() };
            return Some(if thrown { RideEvent::Thrown } else { RideEvent::SetDown });
        }
        if hurt || !runs {
            self.run = 0.0;
            return None;
        }
        let along = way.0 * self.heading.0 + way.1 * self.heading.1;
        if self.run <= 0.0 || along < math::cos(rules.turn) {
            self.heading = way;
            self.run = 0.0;
        }
        self.run += dt;
        if self.run < rules.after || self.rest > 0.0 || !able {
            return None;
        }
        *self = Self { riding: true, heading: way, ..Self::default() };
        Some(RideEvent::Mounted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 0.1;

    /// Steps for `seconds` at a run in direction `angle`; what came of it.
    fn run(ride: &mut Ride, angle: f32, seconds: f32) -> Vec<RideEvent> {
        let moved = (math::cos(angle) * 8.0, math::sin(angle) * 8.0);
        let steps = (seconds / DT).round() as u32;
        (0..steps).filter_map(|_| ride.step(DT, moved, false, true, || true, &RideRules::default())).collect()
    }

    fn mounted() -> Ride {
        let mut ride = Ride::default();
        assert_eq!(run(&mut ride, 0.0, 3.0), [RideEvent::Mounted]);
        ride
    }

    #[test]
    fn running_one_way_is_what_calls_the_dragon() {
        let mut ride = Ride::default();
        assert!(run(&mut ride, 0.0, 2.0).is_empty(), "not long enough");
        assert!(run(&mut ride, 0.4, 0.2).is_empty(), "a small turn keeps the run");
        assert_eq!(run(&mut ride, -0.3, 0.6), [RideEvent::Mounted]);
        // Round in circles, never.
        let mut ride = Ride::default();
        for turn in 0..60 {
            assert!(run(&mut ride, turn as f32 * 0.7, 1.0).is_empty(), "turn {turn}");
        }
    }

    #[test]
    fn a_rider_may_turn_but_not_stand_or_be_hurt() {
        let rules = RideRules::default();
        let mut ride = mounted();
        assert!(run(&mut ride, 3.0, 4.0).is_empty());
        assert_eq!(ride.step(DT, (0.0, 0.0), false, true, || true, &rules), None, "a slip of the thumb");
        let down = (0..5).find_map(|_| ride.step(DT, (0.0, 0.0), false, true, || true, &rules));
        assert_eq!(down, Some(RideEvent::SetDown));
        assert_eq!(run(&mut ride, 0.0, 2.6), [RideEvent::Mounted], "and up again after a run");

        assert_eq!(ride.step(DT, (8.0, 0.0), true, true, || true, &rules), Some(RideEvent::Thrown));
        assert!(!ride.riding());
        assert!(run(&mut ride, 0.0, 5.0).is_empty(), "it rests after a fall");
        assert_eq!(run(&mut ride, 0.0, 1.5), [RideEvent::Mounted]);
    }

    #[test]
    fn over_trees_it_flies_on_to_where_there_is_ground() {
        let rules = RideRules::default();
        let mut ride = mounted();
        run(&mut ride, 1.0, 0.5);
        assert_eq!(ride.onward(), None);
        assert_eq!(ride.step(DT, (0.0, 8.0), true, true, || false, &rules), None, "hurt above a lake");
        assert_eq!(ride.onward(), Some((0.0, 1.0)), "straight on");
        for _ in 0..200 {
            assert_eq!(ride.step(DT, (0.0, 8.0), false, true, || false, &rules), None);
        }
        assert_eq!(ride.step(DT, (0.0, 8.0), false, true, || true, &rules), Some(RideEvent::Thrown));
        assert_eq!(ride.onward(), None);
        // No ride is for ever.
        assert_eq!(run(&mut mounted(), 0.0, 9.0), []);
        assert_eq!(run(&mut mounted(), 0.0, 10.5), [RideEvent::SetDown]);
    }

    #[test]
    fn a_dragon_that_cannot_carries_nobody() {
        let rules = RideRules::default();
        let mut ride = mounted();
        assert_eq!(ride.step(DT, (8.0, 0.0), false, false, || true, &rules), Some(RideEvent::SetDown));
        for _ in 0..60 {
            assert_eq!(ride.step(DT, (8.0, 0.0), false, false, || true, &rules), None);
        }
        // A blow starts the run afresh.
        let mut ride = Ride::default();
        run(&mut ride, 0.0, 2.0);
        ride.step(DT, (8.0, 0.0), true, true, || true, &rules);
        assert!(run(&mut ride, 0.0, 2.0).is_empty());
    }

    #[test]
    fn broken_numbers_are_refused() {
        assert!(RideRules::default().validate().is_ok());
        assert!(RideRules { speed: 0.0, ..RideRules::default() }.validate().is_err());
        assert!(RideRules { hover: f32::NAN, ..RideRules::default() }.validate().is_err());
    }
}
