//! Synergies (run variety): after every kut the hero takes, the app
//! awakens the synergies it completes ([`SynergyTable::awaken`]) and
//! records each for analytics. `ui` sees them awake in the hero's stats and
//! announces them; `combat` reads the powers they grant from the stats.
//!
//! [`SynergyTable::awaken`]: emberbound_domain::synergy::SynergyTable::awaken

use bevy::prelude::*;
use emberbound_core::{AnalyticsSink, HeroState, Tuning};
use emberbound_domain::analytics::GameEvent;

/// Awakens what the kuts the hero now holds complete, and records each.
pub(crate) fn awaken(tuning: &Tuning, hero: &mut HeroState, analytics: &mut AnalyticsSink) {
    let level = hero.progress.level();
    for synergy in tuning.synergies.awaken(&mut hero.stats) {
        info!("Synergy awakened: {synergy:?}");
        analytics.record(GameEvent::SynergyAwakened { synergy, level });
    }
}
