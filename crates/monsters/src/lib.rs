//! Monsters adapter: the run director, monster and dragon AI.
//!
//! * [`director`] wraps the domain's encounter director and executes its
//!   spawn orders.
//! * [`spawning`] knows *where* and *how* monsters enter the valley.
//! * [`ai`] drives lesser monsters, one small system per domain `Behavior`.
//! * [`dragon`] spawns every boss and drives the elder dragons.
//! * [`brute`] drives the bosses of the `Brute` pattern (the Yeti chieftain,
//!   the Drowned captain, the Scorpion queen).
//! * [`summoner`] drives the bosses of the `Summoner` pattern (the Bog witch,
//!   the Leech mother, the Frost shaman), and [`ice_wall`] the walls the
//!   Frost shaman raises.
//! * [`hydra`] drives the bosses of the `Hydra` pattern (Yedra) and their
//!   heads.
//! * [`sentinel`] drives the bosses of the `Sentinel` pattern (the Tomb
//!   guardian) and their beams, and [`burrower`] those of the `Burrower`
//!   pattern (Sahrak, the Sand serpent).
//! * [`guards`] raises the guards of a sealed hoard;
//! * [`elite`] brings in the run's elite (and the grudge elite) and splits it when it falls, and
//!   [`split`] breaks the monsters that split (Kulzar's slimes) when they fall.
//! * [`merchant`] brings in the wandering goblin merchant, who is no monster.
//! * [`route`] is the walkers' path-finding towards the hero.
//! * [`hero`] and [`posture`] hold what all of the above share.

mod ai;
mod brute;
mod burrower;
mod director;
mod dragon;
mod elite;
mod guards;
mod herd;
mod hero;
mod hydra;
mod ice_wall;
mod lairs;
mod merchant;
mod posture;
mod route;
mod sentinel;
mod shade;
mod spawning;
mod split;
mod summoner;
mod weather;
mod wishes;

use bevy::prelude::*;
use emberbound_core::{GameSet, Owner};

/// Order of this crate's work inside [`GameSet::Ai`].
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum AiStep {
    /// The director spawns, strays are brought back.
    Direct,
    /// Every lesser monster picks its velocity and attacks.
    Horde,
    /// Then the elder dragons.
    Dragon,
    /// Then the brutes.
    Brute,
    /// Then the summoners.
    Summoner,
    /// Ice walls melt, and summoners raise new ones.
    Walls,
    /// Then the hydras and their heads.
    Hydra,
    /// Then the sentinels and their beams.
    Sentinel,
    /// Then the burrowers.
    Burrower,
    /// Corrections on top of the chosen velocities (crowding, facing).
    Settle,
    /// The goblin merchant comes, trades and goes.
    Merchant,
}

pub struct MonstersPlugin;

impl Plugin for MonstersPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            FixedUpdate,
            (
                AiStep::Direct,
                AiStep::Horde,
                AiStep::Dragon,
                AiStep::Brute,
                AiStep::Summoner,
                AiStep::Walls,
                AiStep::Hydra,
                AiStep::Sentinel,
                AiStep::Burrower,
                AiStep::Settle,
                AiStep::Merchant,
            )
                .chain()
                .in_set(GameSet::Ai.of(Owner::Monsters)),
        );
        director::plugin(app);
        spawning::plugin(app);
        ai::plugin(app);
        dragon::plugin(app);
        brute::plugin(app);
        summoner::plugin(app);
        ice_wall::plugin(app);
        hydra::plugin(app);
        sentinel::plugin(app);
        burrower::plugin(app);
        posture::plugin(app);
        route::plugin(app);
        merchant::plugin(app);
    }
}

/// How many times stronger the hero is than a run usually makes them by now
/// (`Director::hero_ahead`), for the balance bots' journal.
pub fn hero_ahead(world: &World) -> f32 {
    world.get_resource::<director::RunDirector>().map_or(1.0, |director| director.0.hero_ahead())
}
