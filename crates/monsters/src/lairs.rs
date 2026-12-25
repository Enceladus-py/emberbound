//! The lairs of the hunt (#567, #610): brings up what each asks of the hero
//! who steps in (waves of guards, a giant, a meal that runs), tells when it is
//! won, feeds the dragon friend the morsel, and opens the next pair once a boss
//! has fallen. When each happens is the domain's (`emberbound_domain::hunt`);
//! what the dragon then breathes is `combat`'s. Its dice are its own, so a run
//! that never nears a lair plays as if there were none.

use bevy::prelude::*;
use emberbound_core::{
    Announce, Dragon, FxKind, FxRequest, GameCue, GameRng, Health, HeroState, LairGuard, Monster, RunSeed,
    RunStats, Terrain,
};
use emberbound_domain::bestiary::MonsterSpec;
use emberbound_domain::hunt::{
    Challenge, Guards, HUNT_SALT, HuntEvent, HuntRules, Lair, LairState, Meal, Mix,
};
use emberbound_domain::lexicon::{Key, Lang, fill, text};
use emberbound_domain::objective::PLANNING_CHUNKS;
use emberbound_domain::profile::{DragonId, RealmId};
use emberbound_domain::world::WorldMap;

use crate::ai::Runaway;
use crate::director::RunDirector;
use crate::hero::HeroPos;
use crate::spawning::{Spawner, actor_transform};

/// What the banner says when `dragon` has eaten: the meal's power, or the mix
/// it made with the one held before.
fn banner(lang: Lang, dragon: DragonId, meal: Meal, mix: Option<Mix>) -> Announce {
    let (name, tells) = match mix {
        Some(mix) => (Key::MixName(mix), Key::MixPower(mix)),
        None => (Key::MealName(meal), Key::MealPower(meal)),
    };
    Announce {
        title: text(lang, name).into(),
        subtitle: fill(lang, Key::DragonAte, &[&text(lang, Key::Companion(dragon)), &text(lang, tells)]),
    }
}

fn say(lang: Lang, title: Key, subtitle: Key) -> Announce {
    Announce { title: text(lang, title).into(), subtitle: text(lang, subtitle).into() }
}

/// What the banner says as a lair wakes.
fn calls(lang: Lang, challenge: Challenge, rules: &HuntRules) -> Announce {
    let subtitle = fill(lang, Key::LairHow(challenge), &[&(rules.hold.seconds as u32)]);
    Announce { title: text(lang, Key::LairCalls(challenge)).into(), subtitle }
}

/// The next pair of lairs, round the hero. They are looked for on a copy of
/// the ground loaded farther out, as at the start of the run, so the run's own
/// stays as it was.
fn next_pair(
    rules: &HuntRules,
    realm: RealmId,
    stats: &RunStats,
    terrain: &Terrain,
    hero: Vec2,
    rng: &mut GameRng,
) -> Vec<Lair> {
    let hero = WorldMap::tile_coords(hero.x, hero.y);
    // Clear of the objectives' places, and somewhere new.
    let mut taken: Vec<_> = stats.objectives.places().iter().map(|place| place.tile()).collect();
    taken.extend(stats.hunt.lairs.iter().map(|lair| lair.den));
    let held = &stats.hunt.held;
    match terrain {
        Terrain::Valley(map) => rules.open_pair(realm, map, hero, held, &taken, rng),
        Terrain::Endless(world) => {
            let mut wide = world.clone();
            wide.load_around(hero.0, hero.1, PLANNING_CHUNKS);
            rules.open_pair(realm, &wide, hero, held, &taken, rng)
        }
    }
}

/// Brings one up round `middle`, `spread` units from it; none if there is no
/// open ground.
fn raise(
    spawner: &mut Spawner,
    fx: &mut MessageWriter<FxRequest>,
    spec: &MonsterSpec,
    middle: Vec2,
    spread: (f32, f32),
) -> Option<(Entity, Vec2)> {
    let spot = spawner.spot_around(middle, spread, spec.radius, !spec.flies)?;
    fx.write(FxRequest::at(FxKind::DeathPuff, spot));
    Some((spawner.spawn_monster(spec, spot), spot))
}

/// Brings up what `lair`, the one at `index`, sends at the hero: a wave, its
/// giant or its runaway. Whether anybody came: a giant or a runaway may find
/// no open ground.
fn send(
    spawner: &mut Spawner,
    fx: &mut MessageWriter<FxRequest>,
    (index, lair): (usize, Lair),
    difficulty: f32,
) -> bool {
    let middle = Vec2::from(WorldMap::tile_center(lair.den.0, lair.den.1));
    let kind = spawner.tuning.bestiary.monster(lair.meal.kind(), difficulty);
    let hunt = &spawner.tuning.hunt;
    let (hold, giant, runaway, spread) = (hunt.hold, hunt.giant, hunt.runaway, hunt.spread);
    let meal = hunt.meals[&lair.meal];
    match lair.challenge {
        Challenge::Hold => {
            let count = spawner.tuning.hunt.wave(lair.meal, &mut *spawner.rng);
            // One that finds no open ground is left out.
            let risen: Vec<Entity> = (0..count)
                .filter_map(|_| raise(spawner, fx, &kind, middle, hold.from))
                .map(|(guard, _)| guard)
                .collect();
            spawner.form_pack(&kind, &risen, 0.0);
            true
        }
        Challenge::Giant => {
            let spec = giant.spec(&kind, &meal);
            let Some((guard, spot)) = raise(spawner, fx, &spec, middle, spread) else { return false };
            spawner.commands.entity(guard).insert((
                LairGuard { lair: Some(index), size: giant.size },
                actor_transform(spot).with_scale(Vec3::new(giant.size, giant.size, 1.0)),
            ));
            true
        }
        Challenge::Runaway => {
            let spec = runaway.spec(&kind, &meal);
            let Some((guard, _)) = raise(spawner, fx, &spec, middle, spread) else { return false };
            let guards = LairGuard { lair: Some(index), size: 1.0 };
            spawner.commands.entity(guard).insert((guards, Runaway::default()));
            true
        }
    }
}

type Guarding<'a> = (Entity, &'a mut LairGuard, &'a Health, &'a Transform, Has<Runaway>);

/// Moves the lairs on by a step and does what came of it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn tend_lairs(
    time: Res<Time>,
    seed: Res<RunSeed>,
    director: Res<RunDirector>,
    hero_state: Res<HeroState>,
    hero: HeroPos,
    bosses: Query<(), With<Dragon>>,
    mut guards: Query<Guarding, With<Monster>>,
    mut stats: ResMut<RunStats>,
    mut spawner: Spawner,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
    mut fx: MessageWriter<FxRequest>,
) {
    if stats.hunt.lairs.is_empty() {
        return;
    }
    let lang = spawner.language.0;
    let (now, wakes) = (stats.elapsed, spawner.tuning.hunt.wakes_after);
    if wakes > 0.0 && now >= wakes && now - time.delta_secs() < wakes {
        announce.write(say(lang, Key::LairsWake, Key::LairsWakeHint));
    }
    let at = hero.translation.truncate();
    let out = !bosses.is_empty();
    // The clock is mixed into the hunt's dice, so no two times are the same.
    let salt = seed.current ^ HUNT_SALT ^ u64::from(now.to_bits());
    let slain = stats.dragons_slain;
    if stats.hunt.turns(slain, out) {
        let rules = &spawner.tuning.hunt;
        let mut dice = GameRng::new(salt);
        let pair = next_pair(rules, hero_state.realm, &stats, &spawner.terrain, at, &mut dice);
        if !pair.is_empty() {
            stats.hunt.renew(pair);
            announce.write(say(lang, Key::LairsOpen, Key::LairsOpenHint));
        }
    }
    let standing = |lair: usize| {
        let mut alive =
            guards.iter().filter(|(_, of, health, ..)| of.lair == Some(lair) && !health.is_dead());
        let first = alive.next().map(|(_, _, _, at, _)| at.translation.truncate().into());
        Guards { standing: alive.count() + usize::from(first.is_some()), at: first }
    };
    let events =
        stats.hunt.step(time.delta_secs(), at.into(), out || now < wakes, standing, &spawner.tuning.hunt);
    for event in events {
        match event {
            HuntEvent::Roused(index) | HuntEvent::Wave(index) => {
                let lair = stats.hunt.lairs[index];
                let dice = GameRng::new(salt ^ index as u64);
                let runs_dice = std::mem::replace(&mut *spawner.rng, dice);
                let came = send(&mut spawner, &mut fx, (index, lair), director.difficulty());
                *spawner.rng = runs_dice;
                if !came {
                    // With nobody to beat it would be won at once: it tries
                    // again on the next step.
                    stats.hunt.lairs[index].state = LairState::Quiet;
                } else if event == HuntEvent::Roused(index) {
                    announce.write(calls(lang, lair.challenge, &spawner.tuning.hunt));
                }
            }
            HuntEvent::Cleared(index) => {
                let (x, y) = stats.hunt.lairs[index].at;
                fx.write(FxRequest::at(FxKind::EmberBurst, WorldMap::tile_center(x, y).into()));
                dismiss(&mut guards, &mut spawner.commands, index);
            }
            HuntEvent::Fed { meal, mix, .. } => {
                announce.write(banner(lang, hero_state.dragon, meal, mix));
                cues.write(GameCue::Drink);
                fx.write(FxRequest::at(FxKind::EmberBurst, at));
            }
            HuntEvent::Shut(index) => {
                announce.write(say(lang, Key::LairShuts, Key::LairShutsHint));
                let (x, y) = stats.hunt.lairs[index].den;
                fx.write(FxRequest::at(FxKind::DeathPuff, WorldMap::tile_center(x, y).into()));
                dismiss(&mut guards, &mut spawner.commands, index);
            }
        }
    }
}

/// Those of a lair that is done with guard it no more, and its runaway is gone.
fn dismiss(guards: &mut Query<Guarding, With<Monster>>, commands: &mut Commands, lair: usize) {
    for (guard, mut of, health, _, runs) in guards {
        if of.lair != Some(lair) {
            continue;
        }
        of.lair = None;
        // One that was slain is buried as any other.
        if runs && !health.is_dead() {
            commands.entity(guard).try_despawn();
        }
    }
}
