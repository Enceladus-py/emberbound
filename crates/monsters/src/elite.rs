//! The run's elite (the Elite objective): a larger, tougher monster of one
//! kind with one extra trait. It comes onto the spawn ring once the run has
//! fought long enough, comes back if it is ever lost before it falls, and a
//! Splitting elite breaks into common monsters of its kind when it dies.
//! What it is (its stats and trait) is the domain's
//! (`emberbound_domain::objective::EliteRules`).

use bevy::prelude::*;
use emberbound_core::{ActorDied, ActorKind, Elite, RunStats};
use emberbound_domain::bestiary::MonsterKind;
use emberbound_domain::objective::{EliteTrait, Objective, RunObjectives};

use crate::director::RunDirector;
use crate::hero::HeroPos;
use crate::spawning::{Spawner, actor_transform};

/// The elite the run still has to slay, if it drew one.
fn wanted(objectives: &RunObjectives) -> Option<(MonsterKind, EliteTrait)> {
    objectives.0.iter().find_map(|state| match state.objective {
        Objective::Elite { kind, quirk } if !state.is_done() => Some((kind, quirk)),
        _ => None,
    })
}

/// Brings the run's elite onto the ring once the run has fought for
/// `arrives_after` seconds, while it is not slain and none is about.
pub(crate) fn summon_elite(
    director: Res<RunDirector>,
    stats: Res<RunStats>,
    elites: Query<(), With<Elite>>,
    hero: HeroPos,
    mut spawner: Spawner,
) {
    let Some((kind, quirk)) = wanted(&stats.objectives) else { return };
    let rules = spawner.tuning.objectives.elite.clone();
    if director.elapsed() < rules.arrives_after || !elites.is_empty() {
        return;
    }
    let spec = rules.spec(&spawner.tuning.bestiary.monster(kind, director.difficulty()), quirk);
    // A pack hunter's elite hunts alone.
    // No spot this step: it tries again on the next.
    let Some(spot) = spawner.ring_spot(hero.translation.truncate(), spec.radius, !spec.flies) else { return };
    let elite = spawner.spawn_monster(&spec, spot);
    spawner.commands.entity(elite).insert((
        Elite { quirk, size: rules.size },
        actor_transform(spot).with_scale(Vec3::new(rules.size, rules.size, 1.0)),
    ));
}

/// A Splitting elite breaks into common monsters of its kind where it fell
/// (a pack hunter's into a pack).
pub(crate) fn split_elites(
    mut deaths: MessageReader<ActorDied>,
    elites: Query<&Elite>,
    director: Res<RunDirector>,
    mut spawner: Spawner,
) {
    for death in deaths.read() {
        let (ActorKind::Monster(kind), Ok(elite)) = (death.kind, elites.get(death.entity)) else { continue };
        let splits = spawner.tuning.objectives.elite.splits(elite.quirk);
        let spec = spawner.tuning.bestiary.monster(kind, director.difficulty());
        // How far from where it fell its splits land.
        let spread = spawner.tuning.director.spawning.elite_split_spread;
        let mut members = Vec::new();
        for _ in 0..splits {
            // A split that finds no open ground is skipped.
            if let Some(spot) = spawner.spot_around(death.position, spread, spec.radius, !spec.flies) {
                members.push(spawner.spawn_monster(&spec, spot));
            }
        }
        spawner.form_pack(&spec, &members, 0.0);
    }
}
