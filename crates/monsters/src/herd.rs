//! The wild herd (#633): moves the run's herd on and has it trample whoever
//! stands in its way on foot, once a herd. When one comes and where its
//! horses are is the domain's (`emberbound_domain::herd`).

use bevy::prelude::*;
use emberbound_core::{
    Announce, Armor, Body, DamageRequest, Dragon, GameCue, GameRng, Health, Language, Monster, Player,
    Riding, RunSeed, RunStats, Terrain, Tuning,
};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::herd::HERD_SALT;
use emberbound_domain::lexicon::{Key, text};

use crate::director::RunDirector;

type Trodden<'a> = (Entity, &'a Transform, &'a Body, &'a Health);

#[allow(clippy::too_many_arguments)]
pub(crate) fn run_herd(
    time: Res<Time>,
    seed: Res<RunSeed>,
    tuning: Res<Tuning>,
    terrain: Res<Terrain>,
    director: Res<RunDirector>,
    language: Res<Language>,
    hero: Single<(Trodden, Has<Riding>), With<Player>>,
    foes: Query<(Trodden, &Armor, Has<Dragon>), Or<(With<Monster>, With<Dragon>)>>,
    // Whom this herd has run over.
    mut under: Local<Vec<Entity>>,
    mut stats: ResMut<RunStats>,
    mut damage: MessageWriter<DamageRequest>,
    mut announce: MessageWriter<Announce>,
    mut cues: MessageWriter<GameCue>,
) {
    let rules = &tuning.director.herd;
    let ((target, there, body, _), riding) = *hero;
    let at = there.translation.truncate();
    let held = director.tide().is_some() || director.breathing();
    let mut dice = GameRng::new(seed.current ^ HERD_SALT ^ u64::from(stats.elapsed.to_bits()));
    let comes = stats.herd.step(time.delta_secs(), at.into(), held, terrain.tiles(), rules, &mut dice);
    if comes {
        under.clear();
        announce.write(Announce {
            title: text(language.0, Key::Herd).into(),
            subtitle: text(language.0, Key::HerdHint).into(),
        });
        cues.write(GameCue::Thunder);
    }
    let Some(herd) = stats.herd.now.filter(|herd| !herd.warns(rules)) else { return };
    let mut tramples = |target: Entity, there: &Transform, body: &Body, harm: f32| {
        let at = there.translation.truncate();
        if under.contains(&target) || !herd.tramples(at.into(), body.radius, rules) {
            return false;
        }
        under.push(target);
        // Thrown off the track, not along it.
        let way = Vec2::from(herd.way);
        let along = (at - Vec2::from(herd.middle)).dot(way);
        let origin = Vec2::from(herd.on_track(along, 0.0));
        damage.write(DamageRequest { target, attack: AttackProfile::flat(harm, rules.knockback), origin });
        true
    };
    if !riding {
        tramples(target, there, body, rules.damage);
    }
    for ((target, there, body, health), armor, boss) in &foes {
        if health.is_dead() || !(body.walks || boss) {
            continue;
        }
        let share = if boss { rules.bosses } else { rules.foes };
        stats.herd.trampled += u32::from(tramples(target, there, body, health.0.max() * share + armor.0));
    }
}
