//! The lairs of the hunt (#567): raises a lair's guards when the hero steps
//! in, tells when they are beaten, and feeds the dragon friend the morsel
//! they leave. When each happens is the domain's (`emberbound_domain::hunt`);
//! what the dragon then breathes is `combat`'s. Its dice are its own, so a
//! run that never nears a lair plays as if there were none.

use bevy::prelude::*;
use emberbound_core::{
    Announce, Dragon, FxKind, FxRequest, GameCue, GameRng, Health, HeroState, LairGuard, RunSeed, RunStats,
    Terrain,
};
use emberbound_domain::hunt::{HUNT_SALT, Hunt, HuntEvent, HuntRules, Meal, Mix};
use emberbound_domain::lexicon::{Key, Lang, fill, text};
use emberbound_domain::objective::PLANNING_CHUNKS;
use emberbound_domain::profile::DragonId;
use emberbound_domain::world::WorldMap;

use crate::director::RunDirector;
use crate::hero::HeroPos;
use crate::spawning::Spawner;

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

/// Moves the lairs `moving` to new places round the hero (#597). They are
/// looked for on a copy of the ground loaded farther out, as at the start of
/// the run, so the run's own stays as it was.
fn move_lairs(
    rules: &HuntRules,
    hunt: &mut Hunt,
    moving: &[usize],
    terrain: &Terrain,
    hero: Vec2,
    taken: &[(i32, i32)],
    rng: &mut GameRng,
) -> bool {
    let hero = WorldMap::tile_coords(hero.x, hero.y);
    match terrain {
        Terrain::Valley(map) => rules.relocate(hunt, moving, map, hero, taken, rng),
        Terrain::Endless(world) => {
            let mut wide = world.clone();
            wide.load_around(hero.0, hero.1, PLANNING_CHUNKS);
            rules.relocate(hunt, moving, &wide, hero, taken, rng)
        }
    }
}

/// Moves the lairs on by a step and does what came of it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn tend_lairs(
    time: Res<Time>,
    seed: Res<RunSeed>,
    director: Res<RunDirector>,
    hero_state: Res<HeroState>,
    hero: HeroPos,
    bosses: Query<(), With<Dragon>>,
    guards: Query<(&LairGuard, &Health)>,
    mut stats: ResMut<RunStats>,
    mut spawner: Spawner,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
    mut fx: MessageWriter<FxRequest>,
) {
    if stats.hunt.lairs.is_empty() {
        return;
    }
    let (now, wakes) = (stats.elapsed, spawner.tuning.hunt.wakes_after);
    if wakes > 0.0 && now >= wakes && now - time.delta_secs() < wakes {
        let lang = spawner.language.0;
        announce.write(Announce {
            title: text(lang, Key::LairsWake).into(),
            subtitle: text(lang, Key::LairsWakeHint).into(),
        });
    }
    let at = hero.translation.truncate();
    let standing =
        |lair: usize| guards.iter().filter(|(of, health)| of.0 == lair && !health.is_dead()).count();
    let rules = &spawner.tuning.hunt;
    let asleep = !bosses.is_empty() || stats.elapsed < rules.wakes_after;
    // The clock is mixed into the hunt's dice, so no two times are the same.
    let salt = HUNT_SALT ^ u64::from(stats.elapsed.to_bits());
    let taken: Vec<_> = stats.objectives.places().iter().map(|place| place.tile()).collect();
    let slain = stats.dragons_slain;
    let moving = stats.hunt.stirred(slain, !bosses.is_empty());
    if !moving.is_empty()
        && move_lairs(
            rules,
            &mut stats.hunt,
            &moving,
            &spawner.terrain,
            at,
            &taken,
            &mut GameRng::new(seed.current ^ salt),
        )
    {
        let lang = spawner.language.0;
        announce.write(Announce {
            title: text(lang, Key::LairsMove).into(),
            subtitle: text(lang, Key::LairsMoveHint).into(),
        });
    }
    let events = stats.hunt.step(time.delta_secs(), at.into(), asleep, standing, rules);
    for event in events {
        match event {
            HuntEvent::Roused(index) => {
                let lair = stats.hunt.lairs[index];
                let dice = GameRng::new(seed.current ^ salt ^ index as u64);
                let runs_dice = std::mem::replace(&mut *spawner.rng, dice);
                let middle = Vec2::from(WorldMap::tile_center(lair.at.0, lair.at.1));
                let spec = spawner.tuning.bestiary.monster(lair.meal.kind(), director.difficulty());
                let spread = spawner.tuning.hunt.spread;
                let count = spawner.tuning.hunt.guards(lair.meal, &mut *spawner.rng);
                let mut risen = Vec::new();
                for _ in 0..count {
                    // One that finds no open ground is left out.
                    if let Some(spot) = spawner.spot_around(middle, spread, spec.radius, !spec.flies) {
                        let guard = spawner.spawn_monster(&spec, spot);
                        spawner.commands.entity(guard).insert(LairGuard(index));
                        fx.write(FxRequest::at(FxKind::DeathPuff, spot));
                        risen.push(guard);
                    }
                }
                spawner.form_pack(&spec, &risen, 0.0);
                *spawner.rng = runs_dice;
            }
            HuntEvent::Cleared(index) => {
                let (x, y) = stats.hunt.lairs[index].at;
                fx.write(FxRequest::at(FxKind::EmberBurst, WorldMap::tile_center(x, y).into()));
            }
            HuntEvent::Refilled(index) => {
                let mut dice = GameRng::new(seed.current ^ salt ^ index as u64);
                let rules = &spawner.tuning.hunt;
                move_lairs(rules, &mut stats.hunt, &[index], &spawner.terrain, at, &taken, &mut dice);
            }
            HuntEvent::Fed { meal, mix, .. } => {
                announce.write(banner(spawner.language.0, hero_state.dragon, meal, mix));
                cues.write(GameCue::Drink);
                fx.write(FxRequest::at(FxKind::EmberBurst, at));
            }
        }
    }
}
