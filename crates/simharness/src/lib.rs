//! # simharness
//!
//! Tests a game by playing it: step it without a window, look at it at given
//! ticks, and compare how each run ended with how it ended before.
//!
//! The crate knows no game and no engine. A game implements [`Game`] (one
//! step, a snapshot, a dump, the events since the last look) and
//! [`Conditions`] (what can be asked of a snapshot), then [`play`] checks a
//! list of [`Expect`]ations. The outcomes functions ([`outcome_changes`],
//! [`bless`], ...) keep a one-line result per scenario in a text file, so a
//! change to gameplay shows up as a plain diff.
//!
//! It only means something for a game that plays out the same from the same
//! start: seeded randomness, ordered systems, and no wall clock.

mod expect;
mod outcomes;
mod run;

pub use expect::{Conditions, Expect, SeenEvent};
pub use outcomes::{LOOSE, OUTCOMES_FILE, bless, outcome_changes, read_outcomes, write_outcomes};
pub use run::{Failure, Game, Played, play};
