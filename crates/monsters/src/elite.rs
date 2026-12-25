//! The run's elite (the Elite objective): a larger, tougher monster of one
//! kind with one extra trait. It comes onto the spawn ring once the run has
//! fought long enough, comes back if it is ever lost before it falls, and a
//! Splitting elite breaks into common monsters of its kind when it dies.
//! What it is (its stats and trait) is the domain's
//! (`emberbound_domain::objective::EliteRules`).
//!
//! The grudge elite (#559), the monster that struck the hero down in the last
//! run, comes back here too, once a run (`emberbound_domain::grudge`).

use bevy::prelude::*;
use emberbound_core::{ActorDied, ActorKind, Dragon, Elite, GameRng, GrudgeFoe, RunSeed, RunStats};
use emberbound_domain::bestiary::MonsterKind;
use emberbound_domain::grudge::GRUDGE_SALT;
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
    elites: Query<(), (With<Elite>, Without<GrudgeFoe>)>,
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
        Elite { quirk: Some(quirk), size: rules.size },
        actor_transform(spot).with_scale(Vec3::new(rules.size, rules.size, 1.0)),
    ));
}

/// Brings the grudge elite onto the ring, once, when the run has fought for
/// `arrives_after` seconds and no boss is out. What it rolls (its spot, its
/// first step) comes from dice of its own, not the run's.
pub(crate) fn summon_grudge(
    director: Res<RunDirector>,
    seed: Res<RunSeed>,
    bosses: Query<(), With<Dragon>>,
    hero: HeroPos,
    mut stats: ResMut<RunStats>,
    mut spawner: Spawner,
) {
    let Some(grudge) = stats.grudge.foe.filter(|_| !stats.grudge.arrived) else { return };
    let rules = spawner.tuning.director.grudge;
    if director.elapsed() < rules.arrives_after || !bosses.is_empty() {
        return;
    }
    let spec = rules.spec(&spawner.tuning.bestiary.monster(grudge.kind, director.difficulty()));
    // The clock is mixed in, so a step that finds no spot is not repeated.
    let dice = GameRng::new(seed.current ^ GRUDGE_SALT ^ u64::from(stats.elapsed.to_bits()));
    let runs_dice = std::mem::replace(&mut *spawner.rng, dice);
    let spot = spawner.ring_spot(hero.translation.truncate(), spec.radius, !spec.flies);
    let foe = spot.map(|spot| (spawner.spawn_monster(&spec, spot), spot));
    *spawner.rng = runs_dice;
    // No spot this step: it tries again on the next.
    let Some((foe, spot)) = foe else { return };
    spawner.commands.entity(foe).insert((
        Elite { quirk: None, size: rules.size },
        GrudgeFoe(grudge),
        actor_transform(spot).with_scale(Vec3::new(rules.size, rules.size, 1.0)),
    ));
    stats.grudge.arrived = true;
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
        let Some(quirk) = elite.quirk else { continue };
        let splits = spawner.tuning.objectives.elite.splits(quirk);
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
