//! Combat adapter: attacks, projectiles, damage, pickups and the companion.
//!
//! Every concern lives in its own module and talks to the others only through
//! core's messages: attackers write [`emberbound_core::DamageRequest`],
//! [`damage`] settles them, [`loot`] reacts to the resulting deaths.
//!
//! Frame order inside this crate:
//! `aim -> shadowstep -> sword -> volley -> nova -> companion (growth, the Rally, flight, volleys) -> pickup motion ->
//! projectiles (launch, homing, the Bulwark's reflection, strikes), a radiant breath's sweep / contact / lava -> a comet (Comet Trail) -> meteors -> the flail's ball -> invulnerability, damage, a crit's arc (Blood Moon), a thorn burst (Bramble Fortress), a dune scorpion's sting, loot, collection, folding far loot,
//! healing moss, regeneration -> burial`.
//! Within resolution, a frost breath's chill, a dune scorpion's poison and a
//! shadow breath's curse wear off after invulnerability ticks down.

mod aim;
mod beam;
mod bloom;
mod chill;
mod companion;
mod contact;
mod curse;
mod damage;
mod flail;
mod lava;
mod loot;
mod meteor;
mod nova;
mod poison;
mod projectile;
mod regen;
mod shadowstep;
mod sword;
// Run variety: synergy powers
mod synergy;
mod volley;
mod wake;
mod wildfire;

use bevy::prelude::*;
use emberbound_core::{GameSet, GameState, Owner, RunSetup};

/// Combat's gameplay. Needs no renderer.
pub struct CombatPlugin;

/// How combat is shown beyond its sprites: the companion's shadow, blended
/// between steps, and its glow while rallied.
pub struct CombatViewPlugin;

impl Plugin for CombatViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (companion::place_shadow, companion::show_rally).run_if(in_state(GameState::InRun)),
        );
    }
}

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<sword::SwingCooldown>()
            .init_resource::<damage::Rebirths>()
            .init_resource::<wake::Trail>()
            .init_resource::<synergy::Comet>()
            .add_systems(
                OnEnter(GameState::InRun),
                (
                    (
                        sword::reset,
                        damage::reset_rebirths,
                        wake::reset,
                        shadowstep::reset,
                        synergy::reset_comet,
                    )
                        .in_set(RunSetup::Reset),
                    (companion::spawn, flail::spawn).in_set(RunSetup::Spawn),
                ),
            )
            .add_systems(
                FixedUpdate,
                (
                    (aim::aim, shadowstep::prime, sword::swing, volley::loose, nova::blast)
                        .chain()
                        .in_set(GameSet::Input.of(Owner::Combat)),
                    (companion::grow, companion::rally, companion::follow, companion::aim_and_fire)
                        .chain()
                        .in_set(GameSet::Ai.of(Owner::Combat)),
                    loot::drift.in_set(GameSet::Movement.of(Owner::Combat)),
                    (
                        projectile::launch,
                        projectile::home,
                        projectile::reflect,
                        projectile::strike,
                        beam::sweep,
                        projectile::turn_back,
                        contact::touch,
                        lava::scorch,
                        damage::rebirth_blast,
                        wake::lay_trail,
                        wake::burn,
                        synergy::comet_trail,
                        meteor::land,
                        flail::whirl,
                    )
                        .chain()
                        .in_set(GameSet::Combat.of(Owner::Combat)),
                    (
                        damage::tick_invulnerability,
                        chill::thaw,
                        poison::wear,
                        curse::lift,
                        damage::resolve,
                        synergy::arc_crits,
                        synergy::burst_thorns,
                        poison::sting,
                        loot::drop_loot,
                        wildfire::burst_corpses,
                        loot::collect,
                        loot::fold_far_orbs,
                        bloom::mend,
                        regen::regenerate,
                    )
                        .chain()
                        .in_set(GameSet::Resolve.of(Owner::Combat)),
                    (damage::bury, projectile::fizzle).chain().in_set(GameSet::Cleanup.of(Owner::Combat)),
                ),
            );
    }
}
