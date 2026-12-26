//! The balbal (#627): sets the stone of the hero who fell last, and raises
//! their shade when the hero comes near it. When each happens is the domain's
//! (`emberbound_domain::shade`); what beating it gives, the app's. Its dice
//! are its own, so a run that never nears a stone plays as if there were none.

use bevy::prelude::*;
use emberbound_core::{
    Announce, Dragon, FxKind, FxRequest, GameCue, GameRng, Language, RunSeed, RunStats, ShadeFoe, Terrain,
    hero_cycle,
};
use emberbound_domain::lexicon::{Key, fill, text};
use emberbound_domain::shade::{SHADE_BASE, SHADE_SALT, ShadeEvent};
use emberbound_domain::world::WorldMap;

use crate::director::RunDirector;
use crate::hero::HeroPos;
use crate::spawning::{Spawner, WALK_FPS};
use crate::wishes::place_near;

#[allow(clippy::too_many_arguments)]
pub(crate) fn tend_balbal(
    seed: Res<RunSeed>,
    terrain: Res<Terrain>,
    director: Res<RunDirector>,
    language: Res<Language>,
    hero: HeroPos,
    bosses: Query<(), With<Dragon>>,
    mut stats: ResMut<RunStats>,
    mut spawner: Spawner,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
    mut fx: MessageWriter<FxRequest>,
) {
    let (rules, lang) = (spawner.tuning.director.shade, language.0);
    let at = hero.translation.truncate();
    if stats.shade.due(stats.elapsed, &rules) {
        let mut dice = GameRng::new(seed.current ^ SHADE_SALT);
        let tile = place_near(&stats, &terrain, at, rules.distance, rules.apart, &mut dice);
        stats.shade.stand(tile.map(|(x, y)| WorldMap::tile_center(x, y)));
    }
    match stats.shade.step(at.into(), !bosses.is_empty(), &rules) {
        Some(ShadeEvent::Found) => {
            announce.write(Announce {
                title: text(lang, Key::Balbal).into(),
                subtitle: text(lang, Key::BalbalHint).into(),
            });
        }
        Some(ShadeEvent::Rises(shade)) => {
            let Some(stone) = stats.shade.stone.map(Vec2::from) else { return };
            let base = spawner.tuning.bestiary.monster(SHADE_BASE, director.difficulty());
            let spec = rules.spec(&base, shade.weapon);
            let dice = GameRng::new(seed.current ^ SHADE_SALT.rotate_left(1));
            let runs_dice = std::mem::replace(&mut *spawner.rng, dice);
            let foe = spawner.spawn_monster(&spec, stone);
            *spawner.rng = runs_dice;
            let look = spawner.sprites.animated(hero_cycle(shade.weapon, true), WALK_FPS);
            spawner.commands.entity(foe).insert((ShadeFoe(shade), look));
            announce.write(Announce {
                title: text(lang, Key::ShadeRises).into(),
                subtitle: fill(lang, Key::ShadeHolds, &[&text(lang, Key::BoonTitle(shade.boon))]),
            });
            cues.write(GameCue::Wish);
            fx.write(FxRequest::at(FxKind::EmberBurst, stone));
        }
        None => {}
    }
}
