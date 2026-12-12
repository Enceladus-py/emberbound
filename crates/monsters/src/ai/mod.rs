//! Lesser monster AI: one small system per domain [`Behavior`].
//!
//! Every system sets [`Velocity`](emberbound_core::Velocity); `world`
//! integrates it and resolves terrain collisions. A burrower also shields
//! itself and puts its bite away while it is under the sand.

mod burrow;
mod chase;
mod crowd;
mod frost;
mod lunge;
mod pack;
mod skirmish;
mod steering;
mod swoop;

use bevy::prelude::*;
use emberbound_core::{GameRng, SpriteId, Venomous};
use emberbound_domain::bestiary::{Behavior, MonsterKind, MonsterSpec};

pub(crate) use pack::PackHunt;

use crate::AiStep;
use crate::hero::hero_alive;

/// What a lesser monster does and how fast, straight from its spec.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Brain {
    pub behavior: Behavior,
    /// Walking / flying speed in world units per second.
    pub speed: f32,
}

/// Gives a freshly spawned monster its brain and the private state its
/// behaviour needs.
pub(crate) fn attach_brain(entity: &mut EntityCommands, spec: &MonsterSpec, rng: &mut GameRng) {
    entity.insert(Brain { behavior: spec.behavior, speed: spec.speed });
    match spec.behavior {
        Behavior::Chase => entity.insert(steering::Detour::new(rng)),
        Behavior::Swoop => entity.insert(swoop::Weave::new(rng)),
        Behavior::Skirmish { shot_cooldown, .. } => {
            let shot = match spec.kind {
                MonsterKind::MummyArcher => SpriteId::Arrow,
                _ => SpriteId::SlingStone,
            };
            entity.insert((steering::Detour::new(rng), skirmish::Sling::new(shot_cooldown, shot, rng)))
        }
        Behavior::Lunge { .. } => entity.insert((steering::Detour::new(rng), lunge::LungeState::Approach)),
        // Alone until the spawner makes it one of a pack (`PackHunt::pack`).
        Behavior::Pack { circle_time, .. } => {
            let wolf = entity.id();
            entity.insert((steering::Detour::new(rng), PackHunt::alone(wolf, circle_time)))
        }
        Behavior::Burrow { .. } => entity.insert((steering::Detour::new(rng), burrow::Burrowing::new())),
    };
    if let Some(trail) = spec.ice_trail {
        entity.insert(frost::Frosty::new(trail));
    }
    if let Some(venom) = spec.venom {
        entity.insert(Venomous(venom));
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (
            (
                chase::chase,
                swoop::swoop,
                skirmish::skirmish,
                lunge::lunge,
                pack::hunt,
                burrow::burrow,
                frost::freeze,
            )
                .chain()
                .in_set(AiStep::Horde),
            crowd::keep_apart.before(crate::posture::face_hero).in_set(AiStep::Settle),
        )
            .run_if(hero_alive),
    );
}
