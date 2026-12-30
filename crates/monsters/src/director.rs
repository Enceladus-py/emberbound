//! Adapter around the domain's encounter [`Director`]: feeds it time and
//! kills, executes its spawn orders and mirrors its state into [`RunStats`].

use bevy::prelude::*;
use emberbound_core::{
    ActorDied, ActorKind, Announce, GameRng, GameSet, GameState, Health, HeroState, Monster, Owner, Player,
    RunSeed, RunSetup, RunStats, ScreenShake, Tuning, TuningReloaded,
};
use emberbound_domain::encounter::{BOSS_ORDER_SALT, Director, LURE_SALT, SpawnOrder};
use emberbound_domain::lexicon::{Key, fill, text};
use emberbound_domain::strength;

use crate::AiStep;
use crate::dragon::bring_in;
use crate::hero::{HeroPos, hero_alive};
use crate::spawning::Spawner;

/// The pacing of the current run.
#[derive(Resource, Debug, Default, Deref, DerefMut)]
pub(crate) struct RunDirector(pub(crate) Director);

/// Starts the run's pacing from the tuning data in effect when it begins,
/// with the monster mix and boss chain of the run's realm.
fn reset_director(
    tuning: Res<Tuning>,
    hero: Res<HeroState>,
    seed: Res<RunSeed>,
    mut director: ResMut<RunDirector>,
) {
    *director =
        RunDirector(Director::new(tuning.director.clone(), tuning.realms.spec(hero.realm), &tuning.bestiary));
    // An Ember Trial: a harder horde (and tougher bosses, see `spawn_dragon`).
    director.set_trial(hero.trial);
    // No two runs keep the same clock (#708).
    director.vary_lures(&mut GameRng::new(seed.current ^ LURE_SALT));
    // A realm cleared before: its bosses in another order (#605), from dice
    // of their own.
    if hero.returning {
        director.shuffle_bosses(&tuning.bestiary, &mut GameRng::new(seed.current ^ BOSS_ORDER_SALT));
    }
}

/// Hands reloaded pacing (and the realm's reloaded mix and chain) to the
/// run's director, keeping its clock and kills.
fn adopt_reloaded_pacing(
    mut reloads: MessageReader<TuningReloaded>,
    tuning: Res<Tuning>,
    hero: Res<HeroState>,
    mut director: ResMut<RunDirector>,
) {
    if reloads.read().count() > 0 {
        director.set_pacing(tuning.director.clone(), tuning.realms.spec(hero.realm), &tuning.bestiary);
    }
}

/// Tells the director about kills (not of the monsters a summoner
/// raised). Runs in every run phase so that a death
/// reported on the frame a boon screen opens is not lost.
fn observe_deaths(mut deaths: MessageReader<ActorDied>, mut director: ResMut<RunDirector>) {
    for death in deaths.read() {
        match death.kind {
            // One a summoner raised lures no boss.
            ActorKind::Monster(_) if death.raised => {}
            ActorKind::Monster(_) => director.monster_killed(),
            ActorKind::Dragon(_) => {
                director.dragon_slain();
            }
            ActorKind::Hero => {}
        }
    }
}

/// Advances the director and spawns whatever it orders.
pub(crate) fn direct(
    time: Res<Time>,
    mut director: ResMut<RunDirector>,
    hero: HeroPos,
    vitals: Query<&Health, With<Player>>,
    monsters: Query<(), With<Monster>>,
    crowd: Res<RunStats>,
    mut spawner: Spawner,
    mut announce: MessageWriter<Announce>,
    mut shake: ResMut<ScreenShake>,
) {
    let hero_pos = hero.translation.truncate();
    if let Ok(health) = vitals.single() {
        director.set_hero_health(health.fraction());
    }
    if let Some(hero) = &spawner.hero {
        let tuning = &spawner.tuning;
        let growth = &tuning.companions.growth;
        let stage = growth.stage_for(hero.hero, hero.progress.level());
        let whistle = tuning.roster.specs(hero.hero, hero.weapon).1.dragon_haste_factor();
        let fed = tuning.hunt.power(&crowd.hunt.held);
        director.set_hero_strength(
            strength::of_hero(&hero.stats) + strength::of_dragon(&hero.stats, growth, stage, &fed, whistle),
        );
    }
    director.set_crowd(crowd.wishes.now().foes);
    let orders = director.tick(time.delta_secs(), monsters.iter().len(), &mut *spawner.rng);
    // The bosses of a step come first, together, under one banner.
    let bosses: Vec<_> = orders
        .iter()
        .filter_map(|order| match order {
            SpawnOrder::Dragon(kind) => Some(*kind),
            _ => None,
        })
        .collect();
    let might = director.boss_might();
    bring_in(&mut spawner, &bosses, director.cleared(), might, hero_pos, &mut announce, &mut shake);
    // The chain fell: the realm is cleared and its gate breaks (#553).
    if director.take_cleared() {
        let lang = spawner.language.0;
        announce.write(Announce {
            title: text(lang, Key::RealmCleared).into(),
            subtitle: text(lang, Key::EncoreBegins).into(),
        });
    }
    // One kind floods in on its own for a while (#602).
    if let Some(kind) = director.take_tide() {
        let lang = spawner.language.0;
        announce.write(Announce {
            title: text(lang, Key::TideRises).into(),
            subtitle: fill(lang, Key::TideOf, &[&text(lang, Key::Monster(kind))]),
        });
    }
    for order in orders {
        match order {
            SpawnOrder::Monster { kind, difficulty } => {
                let spec = spawner.tuning.bestiary.monster(kind, difficulty);
                spawner.spawn_monster_on_ring(&spec, hero_pos);
            }
            SpawnOrder::Pack { kind, count, difficulty } => {
                let spec = spawner.tuning.bestiary.monster(kind, difficulty);
                spawner.spawn_pack_on_ring(&spec, count, hero_pos);
            }
            SpawnOrder::Dragon(_) => {}
        }
    }
}

fn sync_run_stats(director: Res<RunDirector>, mut stats: ResMut<RunStats>) {
    stats.lure_progress = director.lure_progress();
    stats.next_dragon = director.next_dragon();
    stats.cleared = director.cleared();
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<RunDirector>()
        // After the reset, which picks the run's realm (`HeroState::realm`).
        .add_systems(OnEnter(GameState::InRun), reset_director.after(RunSetup::Reset).before(RunSetup::Spawn))
        .add_systems(Update, adopt_reloaded_pacing.run_if(in_state(GameState::InRun)))
        .add_systems(
            FixedUpdate,
            (
                (observe_deaths, crate::elite::split_elites, crate::split::split_the_fallen, sync_run_stats)
                    .chain()
                    .in_set(GameSet::Resolve.of(Owner::Monsters)),
                (
                    direct,
                    crate::elite::summon_elite,
                    crate::elite::summon_grudge,
                    crate::guards::raise_guards,
                    crate::lairs::tend_lairs,
                    crate::weather::roll_in,
                    crate::wishes::tend_tree,
                    crate::wishes::mend_by_kills,
                    crate::shade::tend_balbal,
                    crate::herd::run_herd,
                    crate::weather::come_down.before(crate::spawning::recall_strays),
                )
                    .chain()
                    .run_if(hero_alive)
                    .in_set(AiStep::Direct),
            ),
        );
}
