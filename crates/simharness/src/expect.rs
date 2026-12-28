//! What a scenario expects: conditions at a tick, and events.

use serde::{Deserialize, Serialize};

/// What a game lets a scenario ask of it at one tick.
pub trait Conditions {
    /// The game at one tick, as these conditions see it.
    type Snapshot;

    /// The tick they are checked at.
    fn tick(&self) -> u64;

    /// If given, they need only hold at one tick from [`tick`](Self::tick)
    /// to this one (both included).
    fn until(&self) -> Option<u64> {
        None
    }

    /// What does not hold in `snapshot`, one line each; empty if all holds.
    fn failures(&self, snapshot: &Self::Snapshot) -> Vec<String>;
}

/// Something that must be true.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expect<C> {
    /// The game at a tick matches every condition given.
    At(Box<C>),
    /// An event `name` (with this `outcome`, if given) happens, by `by_tick`
    /// if given, else by the end.
    Event {
        name: String,
        #[serde(default)]
        outcome: Option<String>,
        #[serde(default)]
        by_tick: Option<u64>,
    },
    /// No event `name` happens in the whole scenario.
    NoEvent { name: String },
}

/// An event as the runner saw it: its name and `outcome`, if any.
#[derive(Debug, Clone, PartialEq)]
pub struct SeenEvent {
    pub tick: u64,
    pub name: String,
    pub outcome: Option<String>,
}

impl<C> Expect<C> {
    /// For an event expectation: what is wrong with the events of a whole
    /// scenario, if anything. `None` for [`Expect::At`].
    pub fn event_failure(&self, events: &[SeenEvent]) -> Option<String> {
        match self {
            Expect::At(_) => None,
            Expect::Event { name, outcome, by_tick } => {
                let found = events.iter().any(|event| {
                    &event.name == name
                        && outcome.as_ref().is_none_or(|outcome| event.outcome.as_ref() == Some(outcome))
                        && by_tick.is_none_or(|by| event.tick <= by)
                });
                let seen: Vec<String> = events
                    .iter()
                    .filter(|event| &event.name == name)
                    .map(|event| format!("{} at tick {} ({:?})", event.name, event.tick, event.outcome))
                    .collect();
                (!found)
                    .then(|| format!("expected event {name} {outcome:?} by tick {by_tick:?}; saw {seen:?}"))
            }
            Expect::NoEvent { name } => events
                .iter()
                .find(|event| &event.name == name)
                .map(|event| format!("unexpected event {name} at tick {} ({:?})", event.tick, event.outcome)),
        }
    }
}
