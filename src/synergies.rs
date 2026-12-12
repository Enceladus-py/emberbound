//! Synergies (run variety): every kut the hero takes goes through
//! [`SynergyTable::take`], which applies it under the awake synergies'
//! effects and awakens the synergies it completes; the app records each
//! for analytics. `ui` sees them awake in the hero's stats and announces
//! them; `combat` reads the powers they grant from the stats.
//!
//! [`SynergyTable::take`]: emberbound_domain::synergy::SynergyTable::take

use bevy::prelude::*;
use emberbound_core::{AnalyticsSink, HeroState, Tuning};
use emberbound_domain::analytics::GameEvent;
use emberbound_domain::boons::Boon;

/// Takes `boon` once more, awakens what the kuts the hero now holds
/// complete, and records each.
pub(crate) fn take(tuning: &Tuning, hero: &mut HeroState, boon: Boon, analytics: &mut AnalyticsSink) {
    let level = hero.progress.level();
    for synergy in tuning.synergies.take(&mut hero.stats, boon, &tuning.boons) {
        info!("Synergy awakened: {synergy:?}");
        analytics.record(GameEvent::SynergyAwakened { synergy, level });
    }
}
