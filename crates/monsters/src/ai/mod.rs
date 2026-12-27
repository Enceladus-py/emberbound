//! Lesser monster AI: one small system per domain [`Behavior`].
//!
//! Every system sets [`Velocity`](emberbound_core::Velocity); `world`
//! integrates it and resolves terrain collisions. A burrower also shields
//! itself and puts its bite away while it is under the sand, and so does a
//! blinker while it fades; a latcher clings to the hero, a shield bearer
//! turns its shield, a venomous skirmisher's spit leaves puddles, and an
//! evader blinks away when struck, a drummer drives the others on, and a
//! burster goes off beside the hero. A lair's runaway only runs (`flee`).

mod blink;
mod bog;
mod burrow;
mod burst;
mod chase;
mod crowd;
mod drum;
mod flee;
mod frost;
mod latch;
mod lunge;
mod pack;
mod shield;
mod skirmish;
mod steering;
mod swoop;

use bevy::prelude::*;
use emberbound_core::{Elite, GameRng, LairGuard, Poisoned, Shielded, SpriteId, Venomous, monster_sprite};
use emberbound_domain::bestiary::{Behavior, MonsterAi, MonsterKind, MonsterSpec};

#[cfg(test)]
pub(crate) use bog::Puddle;
pub(crate) use bog::spill;
pub(crate) use flee::Runaway;
pub(crate) use latch::Latcher;
pub(crate) use pack::PackHunt;

use crate::AiStep;
use crate::hero::hero_alive;

/// What a lesser monster does and how fast, straight from its spec.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Brain {
    pub behavior: Behavior,
    /// Walking / flying speed in world units per second.
    pub speed: f32,
    /// How many times as fast a drum drives it on right now (in `speed`).
    pub haste: f32,
}

impl Brain {
    pub fn new(behavior: Behavior, speed: f32) -> Self {
        Self { behavior, speed, haste: 1.0 }
    }
}

/// Gives a freshly spawned monster its brain and the private state its
/// behaviour needs (drawn as the shared numbers `ai` say).
pub(crate) fn attach_brain(
    entity: &mut EntityCommands,
    spec: &MonsterSpec,
    ai: &MonsterAi,
    rng: &mut GameRng,
) {
    entity.insert(Brain::new(spec.behavior, spec.speed));
    match spec.behavior {
        Behavior::Chase => entity.insert(steering::Detour::new(rng)),
        Behavior::Swoop => entity.insert(swoop::Weave::new(rng)),
        Behavior::Skirmish { shot_cooldown, .. } => {
            let shot = match spec.kind {
                MonsterKind::MummyArcher => SpriteId::Arrow,
                MonsterKind::BogToad => SpriteId::VenomSpit,
                MonsterKind::Imp => SpriteId::AshFlame,
                MonsterKind::IceThrower => SpriteId::IceShard,
                _ => SpriteId::SlingStone,
            };
            // A venomous skirmisher's spit leaves puddles of its venom.
            if let Some(venom) = spec.venom {
                entity.insert(bog::Spitter::new(venom));
            }
            entity.insert((
                steering::Detour::new(rng),
                skirmish::Sling::new(shot_cooldown, shot, &ai.skirmish, rng),
            ))
        }
        Behavior::Lunge { .. } => entity.insert((steering::Detour::new(rng), lunge::LungeState::Approach)),
        // Alone until the spawner makes it one of a pack (`PackHunt::pack`).
        Behavior::Pack { circle_time, .. } => {
            let wolf = entity.id();
            entity.insert((steering::Detour::new(rng), PackHunt::alone(wolf, circle_time)))
        }
        Behavior::Burrow { .. } => entity.insert((steering::Detour::new(rng), burrow::Burrowing::new())),
        Behavior::Blink { rest, .. } => entity.insert(blink::Blinking::new(rest)),
    };
    if let Some(trail) = spec.ice_trail {
        entity.insert(frost::Frosty::new(trail));
    }
    if let Some(venom) = spec.venom {
        entity.insert(Venomous(venom));
    }
    if spec.latches {
        entity.insert(latch::Latcher::new());
    }
    if let Some(evade) = spec.evades {
        entity.insert(blink::Evading::new(evade, fading_looks(spec.kind)));
    }
    if let Some(burst) = spec.bursts {
        entity.insert(burst::Fuse::new(burst));
    }
    if let Some(drum) = spec.drums {
        entity.insert(drum::Drummer::new(drum));
    }
    if let Some(shield) = spec.shield {
        // Raised at the hero on its first step.
        let (arc, turn) = (shield.arc.to_radians(), shield.turn.to_radians());
        entity.insert(Shielded { facing: Vec2::ZERO, arc, turn, through: shield.through });
    }
}

/// A monster's look, and its look while it fades out and in (a blinker's
/// or an evader's): barely there where it has a faded look of its own.
fn fading_looks(kind: MonsterKind) -> (SpriteId, SpriteId) {
    match kind {
        MonsterKind::Wisp => (SpriteId::Wisp, SpriteId::WispFaded),
        MonsterKind::Imp => (SpriteId::Imp, SpriteId::ImpFaded),
        // An evader without a faded look keeps its own while it fades.
        other => (monster_sprite(other), monster_sprite(other)),
    }
}

/// `monsters` in order of place. What draws from the run's rng, or takes
/// turns, goes through them so: never in the order a query walks in, which
/// changes with whatever else is in the world (#396). Two on the very same
/// spot go by entity.
pub(crate) fn by_place(monsters: impl Iterator<Item = (Entity, Vec2)>) -> Vec<Entity> {
    let mut order: Vec<(Entity, Vec2)> = monsters.collect();
    order.sort_by(|(first, a), (second, b)| {
        a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)).then(first.cmp(second))
    });
    order.into_iter().map(|(entity, _)| entity).collect()
}

/// How much larger than its kind a monster is drawn.
fn drawn_size(elite: Option<&Elite>, guard: Option<&LairGuard>) -> f32 {
    elite.map(|elite| elite.size).or(guard.map(|guard| guard.size)).unwrap_or(1.0)
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (
            (
                drum::beat,
                chase::chase,
                flee::flee,
                swoop::swoop,
                skirmish::skirmish,
                lunge::lunge,
                pack::hunt,
                burrow::burrow,
                blink::blink,
                blink::evade,
                latch::latch,
                shield::turn_shields,
                frost::freeze,
                bog::fester,
                burst::burst,
            )
                .chain()
                .in_set(AiStep::Horde),
            crowd::keep_apart.before(crate::posture::face_hero).in_set(AiStep::Settle),
        )
            .run_if(hero_alive),
    )
    // While the hero is down (the fall's aftermath), the leeches let go.
    .add_systems(
        FixedUpdate,
        latch::let_go.before(latch::latch).in_set(AiStep::Horde).run_if(not(hero_alive)),
    );
}

/// Poisons the hero (`hero`, poisoned already or not) with `fresh`: the
/// worse of it and the poison they have holds. Another venom may lay a
/// poison on an unpoisoned hero in the same step, so the insertion merges
/// too rather than overwrite.
fn poison_hero(commands: &mut Commands, hero: Entity, poisoned: Option<&mut Mut<Poisoned>>, fresh: Poisoned) {
    match poisoned {
        Some(poison) => {
            let worse = poison.worst(fresh);
            if **poison != worse {
                **poison = worse;
            }
        }
        None => {
            commands
                .entity(hero)
                .entry::<Poisoned>()
                .and_modify(move |mut poison| {
                    let worse = poison.worst(fresh);
                    if *poison != worse {
                        *poison = worse;
                    }
                })
                .or_insert(fresh);
        }
    }
}
