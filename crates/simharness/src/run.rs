//! Playing a game tick by tick against a scenario's expectations.

use crate::expect::{Conditions, Expect, SeenEvent};

/// A game set up and ready to play its first tick.
pub trait Game {
    /// The game at one tick, as a scenario's conditions see it.
    type Snapshot;

    /// Plays one tick.
    fn step(&mut self);

    /// How the game stands at `tick`.
    fn snapshot(&mut self, tick: u64) -> Self::Snapshot;

    /// The whole state in text, to show with a failure.
    fn dump(&mut self) -> String;

    /// The events since the last call, seen at `tick`.
    fn take_events(&mut self, tick: u64) -> Vec<SeenEvent>;
}

/// An expectation that did not hold.
#[derive(Debug, Clone, PartialEq)]
pub struct Failure<C> {
    /// The tick it was checked at (the last tick for event expectations).
    pub tick: u64,
    pub expectation: Expect<C>,
    /// What was wrong, one line each.
    pub problems: Vec<String>,
    /// The game's [`dump`](Game::dump) at that tick.
    pub dump: String,
}

impl<C: std::fmt::Debug> std::fmt::Display for Failure<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "at tick {}: {:?}", self.tick, self.expectation)?;
        for problem in &self.problems {
            writeln!(f, "  - {problem}")?;
        }
        write!(f, "  state: {}", self.dump)
    }
}

/// A scenario played: what did not hold, and the game at its last tick.
#[derive(Debug, Clone)]
pub struct Played<C, S> {
    /// Every failure, in the order they happened.
    pub failures: Vec<Failure<C>>,
    pub end: S,
}

/// Plays `game` for `ticks` ticks and checks `expect`. Tick 0 is the game as
/// given, before its first step.
pub fn play<G, C>(game: &mut G, ticks: u64, expect: &[Expect<C>]) -> Played<C, G::Snapshot>
where
    G: Game,
    C: Conditions<Snapshot = G::Snapshot> + Clone,
{
    let mut events = game.take_events(0);
    let mut failures = Vec::new();
    // Which expectations that need only hold once (`until`) already have.
    let mut held = vec![false; expect.len()];
    check(game, 0, expect, &mut held, &mut failures);
    for tick in 1..=ticks {
        game.step();
        events.extend(game.take_events(tick));
        check(game, tick, expect, &mut held, &mut failures);
    }

    for expectation in expect {
        let problem = match expectation {
            Expect::At(conditions) => {
                let (tick, until) = (conditions.tick(), conditions.until());
                let last = until.unwrap_or(tick);
                if last > ticks {
                    Some(format!("tick {last} is past the scenario's {ticks} ticks"))
                } else if last < tick {
                    Some(format!("until {until:?} comes before tick {tick}"))
                } else {
                    None
                }
            }
            other => other.event_failure(&events),
        };
        if let Some(problem) = problem {
            failures.push(Failure {
                tick: ticks,
                expectation: expectation.clone(),
                problems: vec![problem],
                dump: game.dump(),
            });
        }
    }
    Played { failures, end: game.snapshot(ticks) }
}

/// Checks the conditions due at `tick`.
fn check<G, C>(
    game: &mut G,
    tick: u64,
    expect: &[Expect<C>],
    held: &mut [bool],
    failures: &mut Vec<Failure<C>>,
) where
    G: Game,
    C: Conditions<Snapshot = G::Snapshot> + Clone,
{
    for (expectation, held) in expect.iter().zip(held) {
        let Expect::At(conditions) = expectation else { continue };
        let (first, until) = (conditions.tick(), conditions.until());
        let last = until.unwrap_or(first);
        if !(first..=last).contains(&tick) || *held {
            continue;
        }
        let mut problems = conditions.failures(&game.snapshot(tick));
        if problems.is_empty() {
            *held = true;
        } else if tick == last {
            if until.is_some() {
                problems.insert(0, format!("never held from tick {first}; at the last:"));
            }
            failures.push(Failure { tick, expectation: expectation.clone(), problems, dump: game.dump() });
        }
    }
}
