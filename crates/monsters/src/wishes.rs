//! The wishing tree (#615): plants the next one while no boss is out, and
//! tells when the hero finds it, ties one of its ribbons or loses the bargain
//! again. When each happens is the domain's (`emberbound_domain::wishes`);
//! what a bargain does is read where it matters (`RunStats::wishes`). Its dice
//! are its own, so a run that never nears a tree plays as if there were none.

use bevy::prelude::*;
use emberbound_core::{
    ActorDied, ActorKind, Announce, Dragon, FxKind, FxRequest, GameCue, GameRng, Health, Language, Player,
    RunSeed, RunStats, Terrain, Tuning,
};
use emberbound_domain::lexicon::{Key, Lang, text};
use emberbound_domain::objective::PLANNING_CHUNKS;
use emberbound_domain::wishes::{Tree, WISH_SALT, Wish, WishEvent};
use emberbound_domain::world::WorldMap;

use crate::hero::HeroPos;

/// The next tree, round the hero. It is looked for on a copy of the ground
/// loaded farther out, so the run's own stays as it was.
fn next_tree(
    stats: &RunStats,
    tuning: &Tuning,
    terrain: &Terrain,
    at: Vec2,
    rng: &mut GameRng,
) -> Option<Tree> {
    let mut taken: Vec<_> = stats.objectives.places().iter().map(|place| place.tile()).collect();
    taken.extend(stats.hunt.lairs.iter().map(|lair| lair.den));
    match terrain {
        Terrain::Valley(map) => tuning.wishes.plant(map, at.into(), &taken, rng),
        Terrain::Endless(world) => {
            let mut wide = world.clone();
            let (x, y) = WorldMap::tile_coords(at.x, at.y);
            wide.load_around(x, y, PLANNING_CHUNKS);
            tuning.wishes.plant(&wide, at.into(), &taken, rng)
        }
    }
}

/// What the banner says of a bargain: its name, then its gift and price.
fn banner(lang: Lang, wish: Wish) -> Announce {
    let line = format!("{} {}", text(lang, Key::WishGift(wish)), text(lang, Key::WishPrice(wish)));
    Announce { title: text(lang, Key::WishName(wish)).into(), subtitle: line.into() }
}

/// Moves the run's wishing tree on by a step.
#[allow(clippy::too_many_arguments)]
pub(crate) fn tend_tree(
    time: Res<Time>,
    seed: Res<RunSeed>,
    tuning: Res<Tuning>,
    terrain: Res<Terrain>,
    language: Res<Language>,
    hero: HeroPos,
    bosses: Query<(), With<Dragon>>,
    mut stats: ResMut<RunStats>,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
    mut fx: MessageWriter<FxRequest>,
) {
    let (at, rules, lang) = (hero.translation.truncate(), &tuning.wishes, language.0);
    if stats.wishes.due(rules) && bosses.is_empty() {
        // The bosses slain are mixed in, so no two stretches throw the same.
        let mut dice =
            GameRng::new(seed.current ^ WISH_SALT.wrapping_mul(u64::from(stats.dragons_slain) + 1));
        let tree = next_tree(&stats, &tuning, &terrain, at, &mut dice);
        stats.wishes.stand(tree);
    }
    let slain = stats.dragons_slain;
    let event = stats.wishes.step(time.delta_secs(), at.into(), slain, !bosses.is_empty(), rules);
    let say =
        |title, subtitle| Announce { title: text(lang, title).into(), subtitle: text(lang, subtitle).into() };
    match event {
        Some(WishEvent::Found) => {
            announce.write(say(Key::WishTree, Key::WishTreeHint));
        }
        Some(WishEvent::Tied(wish)) => {
            announce.write(banner(lang, wish));
            cues.write(GameCue::Wish);
            fx.write(FxRequest::at(FxKind::EmberBurst, at));
        }
        Some(WishEvent::Loosened(wish)) => {
            announce.write(say(Key::WishName(wish), Key::WishOver));
        }
        None => {}
    }
}

/// A bargain that mends with every kill does so (#615).
pub(crate) fn mend_by_kills(
    stats: Res<RunStats>,
    mut deaths: MessageReader<ActorDied>,
    mut hero: Query<&mut Health, With<Player>>,
) {
    let slain = deaths.read().filter(|death| matches!(death.kind, ActorKind::Monster(_)) && !death.raised);
    let owed = slain.count() as f32 * stats.wishes.now().mends;
    if owed > 0.0
        && let Ok(mut health) = hero.single_mut()
        && !health.is_dead()
    {
        health.heal(owed);
    }
}
