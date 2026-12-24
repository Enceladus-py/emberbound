//! No enemy shrugs off a weapon: every hero with every weapon of theirs,
//! standing and fighting face to face, hurts every kind of monster and every
//! boss within a few seconds. (A drowned knight's shield, always turned to
//! the hero, once blocked everything a hero in front of it did.)
//!
//! Each fight is played on the headless app over open ground against one foe
//! alone, without the dragon friend (unless the weapon is its whistle), by a hero who cannot fall and picks no
//! boon before the first blow lands: only the weapon counts.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::prelude::*;
use emberbound_core::{
    CommandQueue, Companion, Dragon, GameState, Health, HydraHead, Monster, Player, PlayerProfile, RunPhase,
    Shielded, Tuning,
};
use emberbound_domain::bestiary::{BossKind, MonsterKind};
use emberbound_domain::command::{Command, Intent};
use emberbound_domain::encounter::{BossStep, Stage};
use emberbound_domain::profile::{Loadout, RealmId};
use emberbound_domain::roster::WeaponId;
use emberbound_domain::tuning::Tables;

use crate::balance::Pick;

/// Seconds of a run, the walk up to the foe included, by which a blow must
/// have told. Long enough for a sand wurm's or a serpent's dive, and for a
/// foe that comes in on the ring.
const PATIENCE: f32 = 20.0;
const STEPS_PER_SECOND: f32 = 60.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Foe {
    Monster(MonsterKind),
    Boss(BossKind),
}

/// How a fight went, in seconds since the foe came within the weapon's
/// reach.
#[derive(Debug, Clone, Copy, Default)]
struct Fight {
    first_blow: Option<f32>,
    felled: Option<f32>,
}

/// The shipped tables with the first realm all open ground and `foe` alone
/// in it.
fn arena(foe: Foe) -> Tables {
    let mut tables = Tables::shipped();
    let realm = tables.realms.realms.get_mut(&RealmId::default()).expect("the first realm is listed");
    realm.terrain.water = 0.0;
    realm.terrain.sand = 0.0;
    realm.terrain.forest = 1.0;
    realm.terrain.rock_above = 1.0;
    realm.terrain.ruin_chance = 0.0;
    let (kind, boss) = match foe {
        Foe::Monster(kind) => (kind, BossKind::MossWyrm),
        Foe::Boss(boss) => (MonsterKind::Slime, boss),
    };
    realm.stages = vec![Stage { dragons_slain: 0, after_seconds: 0.0, monsters: vec![(kind, 1.0)] }];
    realm.bosses = vec![BossStep::alone(boss, 1)];
    // No embers from the slime whose fall lures the boss, so no early boon.
    for monster in &mut tables.bestiary.monsters {
        monster.xp_reward = 0;
    }
    tables
}

/// Fights `foe` with `pick` for at most `seconds`, until the first blow
/// tells or, `to_the_end`, until it falls. `behind` keeps a shield bearer's
/// shield turned away.
fn fight(pick: Pick, foe: Foe, behind: bool, to_the_end: bool, seconds: f32) -> Fight {
    let tables = arena(foe);
    let reach = tables.roster.weapons[&pick.weapon].reach;
    let mut app = crate::headless_gameplay();
    app.insert_resource(Tuning(tables));
    let loadout = Loadout::new(pick.hero, Some(pick.weapon), pick.dragon, RealmId::default());
    app.world_mut().resource_mut::<PlayerProfile>().own_and_select(loadout, 0);
    let mut queue = app.world_mut().resource_mut::<CommandQueue>();
    queue.extend([Command::StartRun { seed: Some(5) }, Command::Wait { ticks: 2 }]);
    queue.push_back(Command::SpawnHorde { count: 4 });
    queue.push_back(Command::Wait { ticks: 2 });
    if matches!(foe, Foe::Boss(_)) {
        queue.push_back(Command::SmiteMonsters);
    }

    let mut target: Option<Entity> = None;
    let mut full = 0.0;
    let mut near_since: Option<u32> = None;
    let mut result = Fight::default();
    let since = |step: u32, near: Option<u32>| (step - near.unwrap_or(step)) as f32 / STEPS_PER_SECOND;
    for step in 0..(seconds * STEPS_PER_SECOND) as u32 {
        app.update();
        let world = app.world_mut();
        if *world.resource::<State<GameState>>().get() != GameState::InRun {
            continue;
        }
        if world.get_resource::<State<RunPhase>>().is_some_and(|phase| *phase.get() == RunPhase::ChoosingBoon)
        {
            world.resource_mut::<CommandQueue>().push_back(Command::ChooseBoon { index: 0 });
            continue;
        }
        // A dragon whistle strikes through the dragon friend.
        let friends: Vec<Entity> = world.query_filtered::<Entity, With<Companion>>().iter(world).collect();
        for friend in friends.into_iter().filter(|_| pick.weapon != WeaponId::DragonWhistle) {
            world.despawn(friend);
        }
        let Ok((hero, mut health)) =
            world.query_filtered::<(&Transform, &mut Health), With<Player>>().single_mut(world)
        else {
            continue;
        };
        let hero = hero.translation.truncate();
        *health = Health::full(1_000_000.0);

        let foes: Vec<Entity> = match foe {
            Foe::Monster(_) => world.query_filtered::<Entity, With<Monster>>().iter(world).collect(),
            Foe::Boss(_) => world.query_filtered::<Entity, With<Dragon>>().iter(world).collect(),
        };
        if target.is_none() {
            target = foes.first().copied();
        }
        let Some(foe_now) = target else { continue };
        // Whatever else turns up leaves the two of them alone.
        let others: Vec<Entity> = world.query_filtered::<Entity, With<Monster>>().iter(world).collect();
        for other in others.into_iter().filter(|&other| other != foe_now) {
            world.despawn(other);
        }
        let Some(at) = world.get::<Transform>(foe_now).map(|at| at.translation.truncate()) else {
            // It fell and was buried.
            result.first_blow.get_or_insert(since(step, near_since));
            result.felled = Some(since(step, near_since));
            return result;
        };
        // A hydra is hurt through its heads: strike at the nearest standing.
        let heads: Vec<(Vec2, f32)> = world
            .query_filtered::<(&Transform, &Health), With<HydraHead>>()
            .iter(world)
            .map(|(at, health)| (at.translation.truncate(), health.current()))
            .collect();
        let left = world.get::<Health>(foe_now).map_or(0.0, |health| health.current())
            + heads.iter().map(|&(_, health)| health).sum::<f32>();
        if left > full && result.first_blow.is_none() {
            full = left;
        }
        if left < full && result.first_blow.is_none() {
            result.first_blow = Some(since(step, near_since));
            if !to_the_end {
                return result;
            }
        }
        let aim = heads
            .iter()
            .filter(|(_, health)| *health > 0.0)
            .map(|&(at, _)| at)
            .min_by(|a, b| a.distance_squared(hero).total_cmp(&b.distance_squared(hero)))
            .unwrap_or(at);
        let toward = (aim - hero).normalize_or(Vec2::X);
        if behind && let Some(mut shield) = world.get_mut::<Shielded>(foe_now) {
            shield.facing = toward;
        }
        // Up to where the weapon reaches it, then stand and strike, with the
        // aim left to aim assist, as a thumb on a phone leaves it.
        let stand = (reach * 0.7).min(60.0) + 4.0;
        let near = aim.distance(hero) <= stand;
        if near && near_since.is_none() {
            near_since = Some(step);
        }
        let movement = if near { (0.0, 0.0) } else { (toward.x, toward.y) };
        let intent = Intent { movement, attack: true, dash: false, aim: None };
        world.resource_mut::<CommandQueue>().set_live(intent);
    }
    result
}

/// Plays every fight, a few at a time, and returns them in order.
fn fight_all(fights: &[(Pick, Foe, bool)], to_the_end: bool, seconds: f32) -> Vec<Fight> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(vec![Fight::default(); fights.len()]);
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()).min(4) {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(pick, foe, behind)) = fights.get(index) else { break };
                    let fought = fight(pick, foe, behind, to_the_end, seconds);
                    done.lock().expect("results lock")[index] = fought;
                }
            });
        }
    });
    done.into_inner().expect("results lock")
}

fn every_foe() -> Vec<Foe> {
    let monsters = MonsterKind::ALL.into_iter().map(Foe::Monster);
    monsters.chain(BossKind::ALL.into_iter().map(Foe::Boss)).collect()
}

/// The foes some weapons never hurt.
fn unhurt(fights: &[(Pick, Foe, bool)]) -> Vec<String> {
    fight_all(fights, false, PATIENCE)
        .iter()
        .zip(fights)
        .filter(|(fought, _)| fought.first_blow.is_none())
        .map(|(_, (pick, foe, _))| format!("{} never hurts {foe:?}", pick.label()))
        .collect()
}

/// Every weapon against the foes with a defence of their own (a shield, a
/// blink, a dive, a hydra's guarded body), and one weapon against the rest.
#[test]
fn every_enemy_is_hurt_by_weapons_from_the_front() {
    let picks = Pick::all(&Tables::shipped());
    let guarded = [
        Foe::Monster(MonsterKind::DrownedKnight),
        Foe::Monster(MonsterKind::Wisp),
        Foe::Monster(MonsterKind::Imp),
        Foe::Monster(MonsterKind::SandWurm),
        Foe::Monster(MonsterKind::Leech),
        Foe::Boss(BossKind::DrownedCaptain),
        Foe::Boss(BossKind::Hydra),
        Foe::Boss(BossKind::SandSerpent),
    ];
    let spear = *picks.iter().find(|pick| pick.weapon == WeaponId::Spear).expect("the spear is listed");
    let fights: Vec<_> = every_foe()
        .into_iter()
        .flat_map(|foe| {
            let picks = if guarded.contains(&foe) { picks.clone() } else { vec![spear] };
            picks.into_iter().map(move |pick| (pick, foe, false))
        })
        .collect();
    let unhurt = unhurt(&fights);
    assert!(unhurt.is_empty(), "{} fights without a blow that tells:\n{}", unhurt.len(), unhurt.join("\n"));
}

/// The whole table, by hand:
/// `cargo test -p emberbound --no-default-features --features unlocked --lib unhurt -- --ignored --nocapture`.
#[test]
#[ignore = "the whole table, for a change to weapons or defences"]
fn every_weapon_hurts_every_enemy_from_the_front() {
    let picks = Pick::all(&Tables::shipped());
    let fights: Vec<_> =
        every_foe().into_iter().flat_map(|foe| picks.iter().map(move |&pick| (pick, foe, false))).collect();
    println!("{} fights", fights.len());
    let unhurt = unhurt(&fights);
    assert!(unhurt.is_empty(), "{} fights without a blow that tells:\n{}", unhurt.len(), unhurt.join("\n"));
}

/// How long each weapon takes to fell a drowned knight from the front and
/// from behind: the numbers its shield's `through` is picked by.
#[test]
#[ignore = "a measurement, not a check"]
fn how_long_a_drowned_knight_stands() {
    let picks = Pick::all(&Tables::shipped());
    let knight = Foe::Monster(MonsterKind::DrownedKnight);
    let fights: Vec<_> =
        picks.iter().flat_map(|&pick| [(pick, knight, false), (pick, knight, true)]).collect();
    let fought = fight_all(&fights, true, 90.0);
    println!("seconds to the first blow and to its fall, from the front | from behind");
    let show = |time: Option<f32>| time.map_or("never".into(), |time| format!("{time:.1}"));
    for (pick, pair) in picks.iter().zip(fought.chunks(2)) {
        let [front, back] = [pair[0], pair[1]].map(|f| (show(f.first_blow), show(f.felled)));
        println!("  {:<26} {:>6} {:>6} | {:>6} {:>6}", pick.label(), front.0, front.1, back.0, back.1);
    }
}
