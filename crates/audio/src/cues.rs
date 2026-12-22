//! When each sound plays.

use bevy::prelude::*;
use emberbound_core::{
    ActorDied, ActorKind, BoonChosen, DamageApplied, Dragon, GameState, Health, LeveledUp, Player, RunPhase,
    SpawnProjectile, SpriteId, Team, XpCollected,
};
use emberbound_domain::bestiary::MonsterKind;
use emberbound_sound::SoundId;

use crate::{Speaker, play_cues};

/// Embers picked up within this many seconds of each other count as a run,
/// and each one in a run chimes a little higher, up to the cap.
const EMBER_RUN_SECONDS: f32 = 0.7;
const EMBER_PITCH_STEP: f32 = 0.06;
const EMBER_PITCH_CAP: f32 = 1.6;
/// Below this share of health the heart pounds, once per period.
const HEARTBEAT_BELOW: f32 = 0.25;
const HEARTBEAT_SECONDS: f32 = 0.9;

pub(crate) fn register(app: &mut App) {
    app.add_systems(
        Update,
        (play_cues, hits, deaths, embers, milestones, bolts, arrivals, heartbeat, hearth_crackle, night_camp),
    );
}

fn hits(mut hits: MessageReader<DamageApplied>, mut speaker: Speaker) {
    let (mut hurt, mut critical, mut hit) = (false, false, false);
    for event in hits.read() {
        match event.victim {
            ActorKind::Hero => hurt = true,
            _ if event.critical => critical = true,
            _ => hit = true,
        }
    }
    // One of each per frame is plenty, however many blows landed.
    if hurt {
        speaker.play(SoundId::HeroHurt, 1.0);
    }
    if critical {
        speaker.play(SoundId::CriticalHit, 1.0);
    } else if hit {
        speaker.play(SoundId::SwordHit, 1.0);
    }
}

fn deaths(mut deaths: MessageReader<ActorDied>, mut speaker: Speaker) {
    for death in deaths.read() {
        let id = match death.kind {
            // Buzkar's monsters (#191) borrow the sound of their woods kin.
            ActorKind::Monster(
                MonsterKind::Slime
                | MonsterKind::FrostSlime
                | MonsterKind::Scarab
                | MonsterKind::BogToad
                | MonsterKind::Leech
                | MonsterKind::MagmaSlime,
            ) => SoundId::SlimeDeath,
            ActorKind::Monster(
                MonsterKind::Bat
                | MonsterKind::IceBat
                | MonsterKind::Wisp
                | MonsterKind::Imp
                | MonsterKind::AshWraith,
            ) => SoundId::BatDeath,
            ActorKind::Monster(
                MonsterKind::Goblin
                | MonsterKind::SnowWolf
                | MonsterKind::MummyArcher
                | MonsterKind::DuneScorpion,
            ) => SoundId::GoblinDeath,
            ActorKind::Monster(
                MonsterKind::Wyrmling
                | MonsterKind::Yeti
                | MonsterKind::SandWurm
                | MonsterKind::DrownedKnight
                | MonsterKind::ObsidianGolem,
            ) => SoundId::WyrmlingDeath,
            ActorKind::Dragon(_) => SoundId::DragonRoar,
            ActorKind::Hero => continue,
        };
        speaker.play(id, 1.0);
    }
}

/// A run of embers climbs in pitch.
fn embers(
    time: Res<Time>,
    mut collected: MessageReader<XpCollected>,
    mut run: Local<(u32, f32)>,
    mut speaker: Speaker,
) {
    let now = time.elapsed_secs();
    for _ in collected.read() {
        let (count, last) = &mut *run;
        *count = if now - *last <= EMBER_RUN_SECONDS { *count + 1 } else { 0 };
        *last = now;
        let pitch = (1.0 + EMBER_PITCH_STEP * *count as f32).min(EMBER_PITCH_CAP);
        speaker.play(SoundId::EmberPickup, pitch);
    }
}

fn milestones(
    mut levels: MessageReader<LeveledUp>,
    mut boons: MessageReader<BoonChosen>,
    mut speaker: Speaker,
) {
    if levels.read().count() > 0 {
        speaker.play(SoundId::LevelUp, 1.0);
    }
    if boons.read().count() > 0 {
        speaker.play(SoundId::BoonPick, 1.0);
    }
}

/// Kivo's fire bolts: one sound per volley.
fn bolts(mut shots: MessageReader<SpawnProjectile>, mut speaker: Speaker) {
    if shots.read().any(|shot| shot.team == Team::Hero && shot.sprite == SpriteId::Firebolt) {
        speaker.play(SoundId::DragonBolt, 1.0);
    }
}

/// An elder dragon roars as it lands.
fn arrivals(dragons: Query<(), Added<Dragon>>, mut speaker: Speaker) {
    if !dragons.is_empty() {
        speaker.play(SoundId::DragonRoar, 1.0);
    }
}

/// The heart pounds while the hero is close to death.
fn heartbeat(
    time: Res<Time>,
    phase: Option<Res<State<RunPhase>>>,
    hero: Query<&Health, With<Player>>,
    mut since: Local<f32>,
    mut speaker: Speaker,
) {
    let fighting = phase.is_some_and(|phase| *phase.get() == RunPhase::Fighting);
    let in_danger =
        hero.single().is_ok_and(|health| !health.is_dead() && health.fraction() < HEARTBEAT_BELOW);
    if !fighting || !in_danger {
        *since = HEARTBEAT_SECONDS;
        return;
    }
    *since += time.delta_secs();
    if *since >= HEARTBEAT_SECONDS {
        *since = 0.0;
        speaker.play(SoundId::Heartbeat, 1.0);
    }
}

/// The Hearth's crackle, looping behind the menus.
#[derive(Component)]
struct Crackle;

fn hearth_crackle(state: Res<State<GameState>>, loops: Query<Entity, With<Crackle>>, mut speaker: Speaker) {
    let wanted = matches!(
        state.get(),
        GameState::MainMenu
            | GameState::Settings
            | GameState::Forge
            | GameState::Equipment
            | GameState::Records
            | GameState::Achievements
            | GameState::Shop
            | GameState::Skins
            | GameState::Potions
            | GameState::Hearth
            | GameState::Heroes
            | GameState::Dragons
            | GameState::Realms
    );
    match (wanted, loops.is_empty()) {
        (true, true) => speaker.start_loop(SoundId::FireCrackle, Crackle),
        (false, false) => {
            for entity in &loops {
                speaker.commands.entity(entity).despawn();
            }
        }
        _ => {}
    }
}

/// The camp's night, looping while the hero walks it (#424).
#[derive(Component)]
struct NightCamp;

fn night_camp(state: Res<State<GameState>>, loops: Query<Entity, With<NightCamp>>, mut speaker: Speaker) {
    let wanted = *state.get() == GameState::Hearth;
    if wanted && loops.is_empty() {
        speaker.start_loop(SoundId::NightCamp, NightCamp);
    } else if !wanted {
        for entity in &loops {
            speaker.commands.entity(entity).despawn();
        }
    }
}
