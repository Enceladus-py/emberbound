//! The day's ranking as it passes between the screen that shows it (`ui`) and
//! the app, which asks the server (`emberbound_domain::ranking`).

use bevy::prelude::*;
use emberbound_domain::ranking::Standings;

/// What the app last heard of the day's ranking.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Default)]
pub struct Ranking {
    /// How it stood at the last answer.
    pub standings: Option<Standings>,
    /// An answer is on its way.
    pub asking: bool,
    /// The last time nobody answered, or nothing that could be read.
    pub unreachable: bool,
}

/// Written by `ui`: what the player wants of the ranking.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankingAsk {
    /// See how it stands.
    Look,
    /// Tell the server what it is yet to hear, if there is anything.
    CatchUp,
    /// Be in it: their best of each day is sent from now on.
    Join,
    /// Show under another name.
    Rename,
    /// Be in it no more.
    Leave,
}
