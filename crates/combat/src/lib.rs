//! Combat adapter: attacks, projectiles, damage, pickups and the companion.
//!
//! Every concern lives in its own module and talks to the others only through
//! core's messages: attackers write [`emberbound_core::DamageRequest`],
//! [`damage`] settles them, [`loot`] reacts to the resulting deaths.
//!
//! Frame order inside this crate:
//! `aim -> shadowstep -> Asena's Fury -> sword -> volley -> nova -> companion (growth, the Rally, flight, volleys) -> pickup motion ->
//! owed kut blows, smoulder -> projectiles (launch, homing, the Bulwark's reflection, strikes), a radiant breath's sweep / contact / lava -> a comet (Comet Trail) -> Tengri's Wrath -> meteors -> the flail's ball -> the ember halo -> Thunderhead, the Frost Nova ->
//! invulnerability, the ember ward, damage, a crit's arc (Blood Moon), a thorn burst (Bramble Fortress), the kut that answer the hero's blows (lifesteal, execution, lightning, chill, smoulder), a dune scorpion's sting, loot, kills for Asena's Fury, collection, folding far loot,
//! healing moss, regeneration, Second Wind -> burial`.
//! Within resolution, a frost breath's chill, a dune scorpion's poison and a
//! shadow breath's curse wear off after invulnerability ticks down. The
//! newer kut (run variety) live in `blows` and one module each; see
//! `blows` for how they hang on the hero's own blows.

mod aim;
mod beam;
mod bloom;
mod chill;
mod companion;
mod contact;
mod crash;
mod curse;
mod damage;
mod dodge;
mod duet;
mod feast;
mod flail;
mod lava;
mod loot;
pub use loot::Pickup;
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
// Run variety: the newer kut's powers.
mod blows;
mod execute;
mod halo;
mod lifesteal;
mod rimebite;
mod rush;
mod second_wind;
mod skyfall;
mod smoulder;
mod storm;
mod stormcall;
mod ward;

use bevy::prelude::*;
use emberbound_core::{GameSet, GameState, Owner, RunSetup};

/// Combat's gameplay. Needs no renderer.
pub struct CombatPlugin;

/// How combat is shown beyond its sprites: the companion's shadow, blended
/// between steps, how it eats, grows and glows, the ember halo's embers, and how
/// far its next breath has charged, for the HUD ([`emberbound_core::DragonCharge`]).
pub struct CombatViewPlugin;

impl Plugin for CombatViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(feast::plugin).init_resource::<emberbound_core::DragonCharge>().add_systems(
            Update,
            (companion::place_shadow, companion::show_charge, halo::show).run_if(in_state(GameState::InRun)),
        );
    }
}

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<sword::SwingCooldown>()
            .init_resource::<damage::Rebirths>()
            .init_resource::<dodge::Dodging>()
            .init_resource::<duet::Rest>()
            .add_message::<duet::BreathLanded>()
            .init_resource::<wake::Trail>()
            // Run variety: the newer kut's state.
            .add_message::<blows::BlowLanded>()
            .init_resource::<blows::FollowUps>()
            .init_resource::<ward::Ward>()
            .init_resource::<rush::Fury>()
            .init_resource::<second_wind::Breath>()
            .init_resource::<skyfall::Skyfall>()
            .init_resource::<halo::Halo>()
            .init_resource::<rimebite::Frost>()
            .init_resource::<smoulder::Smouldering>()
            .init_resource::<skyfall::Stars>()
            .init_resource::<lifesteal::Thirst>()
            .init_resource::<synergy::Comet>()
            .init_resource::<loot::FieldDropRng>()
            .add_systems(
                OnEnter(GameState::InRun),
                (
                    (
                        sword::reset,
                        damage::reset_rebirths,
                        dodge::reset,
                        duet::reset,
                        wake::reset,
                        shadowstep::reset,
                        synergy::reset_comet,
                    )
                        .in_set(RunSetup::Reset),
                    (
                        blows::reset,
                        ward::reset,
                        rush::reset,
                        second_wind::reset,
                        skyfall::reset,
                        halo::reset,
                        rimebite::reset,
                        smoulder::reset,
                        lifesteal::reset,
                    )
                        .in_set(RunSetup::Reset),
                    (companion::spawn, flail::spawn, loot::reset_field_drops).in_set(RunSetup::Spawn),
                ),
            )
            .add_systems(
                FixedUpdate,
                (
                    (aim::aim, shadowstep::prime, rush::wear, sword::swing, volley::loose, nova::blast)
                        .chain()
                        .in_set(GameSet::Input.of(Owner::Combat)),
                    (
                        companion::grow,
                        companion::rally,
                        companion::carry,
                        companion::follow,
                        companion::aim_and_fire,
                    )
                        .chain()
                        .in_set(GameSet::Ai.of(Owner::Combat)),
                    (loot::find_shore, loot::drift).chain().in_set(GameSet::Movement.of(Owner::Combat)),
                    (
                        blows::release,
                        smoulder::burn,
                        projectile::launch,
                        projectile::home,
                        (dodge::begin, dodge::see_shots, projectile::reflect).chain(),
                        projectile::strike,
                        beam::sweep,
                        projectile::turn_back,
                        contact::touch,
                        lava::scorch,
                        damage::rebirth_blast,
                        wake::lay_trail,
                        wake::burn,
                        skyfall::watch,
                        synergy::comet_trail,
                        meteor::land,
                        flail::whirl,
                        halo::whirl,
                        storm::thunder,
                        storm::frost_nova,
                    )
                        .chain()
                        .in_set(GameSet::Combat.of(Owner::Combat)),
                    (
                        damage::tick_invulnerability,
                        chill::thaw,
                        poison::wear,
                        curse::lift,
                        ward::recharge,
                        (crash::come_round, crash::collide, dodge::judge).chain(),
                        damage::resolve,
                        (lifesteal::drink, execute::judge, stormcall::arc, rimebite::chill, smoulder::kindle)
                            .chain(),
                        (duet::play, synergy::arc_crits, synergy::burst_thorns).chain(),
                        poison::sting,
                        loot::drop_loot,
                        wildfire::burst_corpses,
                        rush::rouse,
                        loot::collect,
                        loot::fold_far_orbs,
                        bloom::mend,
                        regen::regenerate,
                        second_wind::breathe,
                        dodge::remember,
                    )
                        .chain()
                        .in_set(GameSet::Resolve.of(Owner::Combat)),
                    (damage::bury, projectile::fizzle).chain().in_set(GameSet::Cleanup.of(Owner::Combat)),
                ),
            );
    }
}
