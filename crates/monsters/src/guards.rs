//! The guards of a sealed hoard (the Cache objective): they rise round it,
//! all at once, when the hero first steps into its ring. Whether they are
//! roused, and what opens the hoard, is the domain's
//! (`emberbound_domain::objective`).

use bevy::prelude::*;
use emberbound_core::RunStats;
use emberbound_domain::bestiary::MonsterKind;
use emberbound_domain::objective::{Objective, RunObjectives};
use emberbound_domain::world::WorldMap;

use crate::director::RunDirector;
use crate::spawning::Spawner;

/// The open hoard whose guards are roused: its tile, their kind and number.
fn roused(objectives: &RunObjectives) -> Option<((i32, i32), MonsterKind, u32)> {
    objectives.0.iter().find_map(|state| match state.objective {
        Objective::Cache { at, kind, count, .. } if state.is_roused() && !state.is_done() => {
            Some((at, kind, count))
        }
        _ => None,
    })
}

/// Raises a hoard's guards in the step after it was roused, once a run.
pub(crate) fn raise_guards(
    stats: Res<RunStats>,
    director: Res<RunDirector>,
    mut risen: Local<bool>,
    mut spawner: Spawner,
) {
    let hoard = roused(&stats.objectives);
    let first = hoard.is_some() && !*risen;
    *risen = hoard.is_some();
    let (Some((at, kind, count)), true) = (hoard, first) else { return };
    let hoard = Vec2::from(WorldMap::tile_center(at.0, at.1));
    let spec = spawner.tuning.bestiary.monster(kind, director.difficulty());
    let spread = spawner.tuning.objectives.cache.spread;
    // One that finds no open ground is left out: any kill there counts.
    let mut members = Vec::new();
    for _ in 0..count {
        if let Some(spot) = spawner.spot_around(hoard, spread, spec.radius, !spec.flies) {
            members.push(spawner.spawn_monster(&spec, spot));
        }
    }
    spawner.form_pack(&spec, &members, 0.0);
}
