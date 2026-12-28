//! Building a boss and announcing its arrival: an elder dragon flies in
//! (Buzhan's and Kulhan's true forms as the elders met in Yarpak; Kulzar's
//! three elders together under one banner), a brute stomps in, a
//! summoner rises from the bog or steps out of the snow, a hydra rises
//! from the bog, a sentinel wakes in the sand and a burrower arrives under
//! it.

use bevy::prelude::*;
use emberbound_core::{
    Announce, Armor, Body, ContactDamage, Dragon, Facing, Fog, GameState, Health, Knockback, ScreenShake,
    SpriteId, Team, Velocity, Venomous, YSort, boss_sprite,
};
use emberbound_domain::bestiary::{BossKind, BossPattern};
use emberbound_domain::lexicon::{Key, fill, text};

use super::DragonBrain;
use super::ash::AshBrain;
use super::blizzard::BlizzardBrain;
use crate::brute::{BruteBrain, brute_shield, charge_lane};
use crate::burrower::{BurrowerBrain, arrives_under};
use crate::hydra::{HydraBrain, guard, spawn_heads};
use crate::ice_wall::WallRaiser;
use crate::posture::Turns;
use crate::sentinel::{SentinelBrain, beams};
use crate::spawning::{Spawner, actor_transform, shadow};
use crate::summoner::SummonerBrain;

const WING_FPS: f32 = 7.0;
const STOMP_FPS: f32 = 8.0;
const CHANT_FPS: f32 = 6.0;
const HEAVE_FPS: f32 = 6.0;
const GLOW_FPS: f32 = 6.0;
/// Width of the shadow relative to the body diameter.
const SHADOW_WIDTH_FACTOR: f32 = 1.3;
/// Width of the shadow sprite in pixels.
const SHADOW_SPRITE_WIDTH: f32 = 12.0;
const ARRIVAL_SHAKE: f32 = 0.6;

/// What `kind` arrives as.
fn sprite_of(kind: BossKind) -> SpriteId {
    match kind {
        // Under the sand, as a mound.
        BossKind::SandSerpent => SpriteId::SandMound,
        other => boss_sprite(other),
    }
}

/// Brings in the bosses of a step of the chain with a banner and a rumble:
/// the boss's own banner when it comes alone, one banner naming them all
/// when several come together (Kulzar's elders, #195).
/// `guests` come through a cleared realm's broken gate, each named with
/// their home (#553). `might`: how many times their listed health and damage
/// they have by now.
pub(crate) fn bring_in(
    spawner: &mut Spawner,
    kinds: &[BossKind],
    guests: bool,
    might: (f32, f32),
    hero: Vec2,
    announce: &mut MessageWriter<Announce>,
    shake: &mut ScreenShake,
) {
    let lang = spawner.language.0;
    let arrivals: Vec<Key> = kinds.iter().map(|&kind| spawn_dragon(spawner, kind, might, hero)).collect();
    match (kinds, arrivals.as_slice()) {
        ([], _) => return,
        ([kind], _) if guests => announce.write(Announce {
            title: text(lang, Key::DragonName(*kind)).into(),
            subtitle: {
                let home = spawner.tuning.realms.home_of(*kind).unwrap_or_default();
                let names = [text(lang, Key::DragonEpithet(*kind)), text(lang, Key::Realm(home))];
                fill(lang, Key::GuestArrives, &[&names[0], &names[1]])
            },
        }),
        ([kind], [arrives]) => announce.write(Announce {
            title: text(lang, Key::DragonName(*kind)).into(),
            subtitle: fill(lang, *arrives, &[&text(lang, Key::DragonEpithet(*kind))]),
        }),
        _ => announce.write(Announce {
            title: text(lang, if guests { Key::GuestsArrive } else { Key::EldersReturn }).into(),
            subtitle: kinds
                .iter()
                .map(|&kind| text(lang, Key::DragonName(kind)))
                .collect::<Vec<_>>()
                .join(", "),
        }),
    };
    shake.add(ARRIVAL_SHAKE);
}

/// How many times its listed health a boss has: more in an Ember Trial.
fn boss_health(spawner: &Spawner) -> f32 {
    let trial = spawner.hero.as_ref().map_or(0, |hero| hero.trial);
    spawner.tuning.director.trials.boss_health_at(trial)
}

/// Brings a boss in from just off-screen and says how it arrives: a dragon
/// flies in, a brute stomps in from open ground where it finds some.
/// Neither is stopped by the terrain (a brute wades through it).
fn spawn_dragon(spawner: &mut Spawner, kind: BossKind, might: (f32, f32), hero: Vec2) -> Key {
    let spec = spawner.tuning.bestiary.dragon(kind).grown(might.0 * boss_health(spawner), might.1);
    let id = sprite_of(kind);
    let shadow_scale = spec.radius * 2.0 * SHADOW_WIDTH_FACTOR / SHADOW_SPRITE_WIDTH;
    let shadow_drop = spawner.sprites.size(id).y * 0.5;
    let body = (
        Dragon { kind, xp_reward: spec.xp_reward },
        Health::full(spec.max_health),
        Armor(spec.armor),
        Team::Horde,
        ContactDamage::new(spec.contact_damage),
    );
    match spec.pattern {
        BossPattern::Dragon(pattern) => {
            let position = spawner.ring_spot_or_nearest(hero, spec.radius);
            let brain =
                DragonBrain::new(spec, pattern, &spawner.tuning.bestiary.boss_rules.dragon, &mut spawner.rng);
            let mut dragon = spawner.commands.spawn((
                // Dragons fly over terrain.
                (body, Body { radius: spec.radius, walks: false }),
                (Velocity::default(), Knockback::default(), Facing::default(), YSort),
                spawner.sprites.animated(id, WING_FPS),
                actor_transform(position),
                brain,
                DespawnOnExit(GameState::InRun),
                children![shadow(&spawner.sprites, shadow_drop, shadow_scale)],
            ));
            if let Some(turns) = Turns::of(id, &spawner.sprites) {
                dragon.insert(turns);
            }
            // Buzhan's true form fights a last phase in a blizzard.
            if let Some(blizzard) = BlizzardBrain::of(spec, pattern) {
                dragon.insert(blizzard);
            }
            // Kulhan's true form calls down ash meteors and floods the ground.
            if let Some(ash) = AshBrain::of(spec, pattern) {
                dragon.insert(ash);
            }
            // An elder met in Yarpak, come home in its true form.
            match kind {
                BossKind::FrostDrakeTrue => Key::TrueFormReturns,
                BossKind::AshenTyrantTrue => Key::AshLordReturns,
                _ => Key::DragonDescends,
            }
        }
        BossPattern::Brute(pattern) => {
            let position = spawner
                .ring_spot(hero, spec.radius, true)
                .unwrap_or_else(|| spawner.ring_spot_or_nearest(hero, spec.radius));
            let mut brute = spawner.commands.spawn((
                // A brute wades through pines and frozen ponds.
                (body, Body { radius: spec.radius, walks: false }),
                (Velocity::default(), Knockback::default(), Facing::default(), YSort),
                spawner.sprites.animated(id, STOMP_FPS),
                actor_transform(position),
                BruteBrain::new(spec, pattern),
                DespawnOnExit(GameState::InRun),
                children![
                    shadow(&spawner.sprites, shadow_drop - 1.0, shadow_scale),
                    charge_lane(&spawner.sprites)
                ],
            ));
            if let Some(turns) = Turns::of(id, &spawner.sprites) {
                brute.insert(turns);
            }
            // The Drowned captain charges behind a shield.
            if let Some(shield) = brute_shield(&pattern) {
                brute.insert(shield);
            }
            // The Scorpion queen's sting poisons, as her pools do.
            if let Some(pools) = pattern.venom_pools {
                brute.insert(Venomous(pools.venom));
            }
            Key::BruteStomps
        }
        BossPattern::Summoner(pattern) => {
            let position = spawner
                .ring_spot(hero, spec.radius, true)
                .unwrap_or_else(|| spawner.ring_spot_or_nearest(hero, spec.radius));
            let mut summoner = spawner.commands.spawn((
                // A summoner wades through reeds and water.
                (body, Body { radius: spec.radius, walks: false }),
                (Velocity::default(), Knockback::default(), Facing::default(), YSort),
                spawner.sprites.animated(id, CHANT_FPS),
                actor_transform(position),
                SummonerBrain::new(spec, pattern),
                DespawnOnExit(GameState::InRun),
                children![shadow(&spawner.sprites, shadow_drop - 1.0, shadow_scale)],
            ));
            if let Some(turns) = Turns::of(id, &spawner.sprites) {
                summoner.insert(turns);
            }
            // The Bog witch veils the valley in fog while she lives.
            if let Some(view) = pattern.fog_view {
                summoner.insert(Fog { view });
            }
            // The Frost shaman raises ice walls in the hero's way.
            if let Some(raiser) = WallRaiser::of(spec, &pattern) {
                summoner.insert(raiser);
            }
            match kind {
                BossKind::FrostShaman => Key::ShamanAppears,
                BossKind::ImpLord => Key::PortalsTear,
                _ => Key::SummonerRises,
            }
        }
        BossPattern::Hydra(pattern) => {
            let position = spawner
                .ring_spot(hero, spec.radius, true)
                .unwrap_or_else(|| spawner.ring_spot_or_nearest(hero, spec.radius));
            let hydra = spawner
                .commands
                .spawn((
                    // A hydra wades through reeds and water, too heavy for
                    // any blow to throw back (it has no knockback); its body
                    // can't be hurt while a head stands.
                    (body, Body { radius: spec.radius, walks: false }, guard()),
                    (Velocity::default(), Facing::default(), YSort),
                    spawner.sprites.animated(id, HEAVE_FPS),
                    actor_transform(position),
                    HydraBrain::new(spec, pattern),
                    DespawnOnExit(GameState::InRun),
                    children![shadow(&spawner.sprites, shadow_drop - 1.0, shadow_scale)],
                ))
                .id();
            if let Some(turns) = Turns::of(id, &spawner.sprites) {
                spawner.commands.entity(hydra).insert(turns);
            }
            let rules = spawner.tuning.bestiary.boss_rules.hydra;
            spawn_heads(
                &mut spawner.commands,
                &spawner.sprites,
                hydra,
                &spec,
                &pattern,
                &rules,
                position,
                hero,
            );
            Key::SummonerRises
        }
        BossPattern::Sentinel(pattern) => {
            let position = spawner
                .ring_spot(hero, spec.radius, true)
                .unwrap_or_else(|| spawner.ring_spot_or_nearest(hero, spec.radius));
            let sentinel = spawner
                .commands
                .spawn((
                    // A stone sentinel wades through cacti and oases, too
                    // heavy for any blow to throw back (it has no
                    // knockback).
                    (body, Body { radius: spec.radius, walks: false }),
                    (Velocity::default(), Facing::default(), YSort),
                    spawner.sprites.animated(id, GLOW_FPS),
                    actor_transform(position),
                    SentinelBrain::new(spec, pattern),
                    DespawnOnExit(GameState::InRun),
                    children![shadow(&spawner.sprites, shadow_drop - 1.0, shadow_scale)],
                ))
                .id();
            if let Some(turns) = Turns::of(id, &spawner.sprites) {
                spawner.commands.entity(sentinel).insert(turns);
            }
            for beam in beams(&spawner.sprites, pattern.beam) {
                spawner.commands.spawn((beam, ChildOf(sentinel)));
            }
            if kind == BossKind::WraithQueen { Key::WraithDrifts } else { Key::GuardianWakes }
        }
        BossPattern::Burrower(pattern) => {
            let position = spawner
                .ring_spot(hero, spec.radius, true)
                .unwrap_or_else(|| spawner.ring_spot_or_nearest(hero, spec.radius));
            let (dragon, health, armor, team, _) = body;
            spawner.commands.spawn((
                // It arrives under the sand: out of reach, its bite put away
                // (no contact damage) until it bursts up; it tunnels under
                // whatever lies in its way, and no blow throws it back.
                (dragon, health, armor, team, Body { radius: spec.radius, walks: false }, arrives_under()),
                (Velocity::default(), Facing::default(), YSort),
                spawner.sprites.animated(id, HEAVE_FPS),
                actor_transform(position),
                (BurrowerBrain::new(spec, pattern), Turns::showing(id)),
                DespawnOnExit(GameState::InRun),
            ));
            Key::SerpentSurfaces
        }
    }
}
