//! # Emberbound core (shared kernel)
//!
//! The vocabulary every gameplay crate shares: states, schedule sets,
//! components, messages and resources. Gameplay crates (`world`, `combat`,
//! `monsters`, `ui`) depend on this crate and on the pure domain - **never on
//! each other**. They cooperate only through what is defined here.
//!
//! ## Who owns what
//!
//! | Concern | Owner |
//! |---|---|
//! | Camera, tile map, hero entity, hero movement and dash, integrating [`Velocity`]/[`Knockback`] with terrain collision, y-sorting, screen shake | `world` |
//! | Sword attack, projectiles, contact damage, resolving [`DamageRequest`], death, ember/heart pickups, the dragon companion, regeneration | `combat` |
//! | The run director, spawning and AI of monsters and elder dragons, the goblin merchant and their trade | `monsters` |
//! | The 3D view, on in every run ([`View3d`]): the ground, water, trees and rocks in 3D, every hero, monster, boss, shot and effect as a voxel twin of its sprite, the light, the finish pass, and its own step puffs | `view3d` |
//! | The Hearth camp ([`GameState::Hearth`]): its ground, its people and its camera; HUD, on-screen touch controls, main menu / Settings / boon / game-over / victory screens, announcements, damage numbers and other effects | `ui` |
//! | Reading devices into the live intent on the [`CommandQueue`], [`MenuInput`], [`InputMode`] and [`TouchPad`], carrying out the [`CommandQueue`] (the only writer of [`PlayerIntent`]), storing the profile, run reset, XP and levels, applying boons, state transitions (menus ask with [`ChangeScreen`]) | the `emberbound` app (`src/`) |
//!
//! ## Frame flow
//!
//! Gameplay runs in `FixedUpdate` at [`FIXED_HZ`] steps per second, so a
//! run plays out the same at any frame rate. While [`RunPhase::Fighting`],
//! each step runs the [`GameSet`]s in order:
//! `Input -> Ai -> Movement -> Combat -> Resolve -> Cleanup`.
//! Gameplay systems go in their owner's share of a step,
//! `GameSet::Ai.of(Owner::Combat)` (see [`Owner`]), in `FixedUpdate`, and are
//! ordered within their crate wherever they touch the same data; a test in
//! the binary fails on any pair left unordered. `Res<Time>` there is the
//! fixed clock. Presentation (UI, effects, sound, camera,
//! y-sorting) stays in `Update` and reads messages written by the steps.
//! [`Interpolated`] entities are drawn between steps so motion stays smooth
//! on fast screens.

#[cfg(target_os = "android")]
pub mod activity;
mod components;
mod dragon_charge;
mod game_account;
#[cfg(target_os = "ios")]
pub mod game_center;
pub mod ground;
mod interpolate;
#[cfg(target_os = "ios")]
pub mod ios;
mod looks;
mod messages;
mod ranking;
mod resources;
mod sprites;
mod state;
mod touch;
mod view;

pub use components::*;
pub use dragon_charge::DragonCharge;
pub use game_account::{AccountAsk, GameAccount, Standing};
pub use interpolate::{FIXED_HZ, Interpolated};
pub use looks::{dye_colors, fed_tint, hero_sprites, look_sheet, meal_tint, skin_outfit};
pub use messages::*;
pub use ranking::{Ranking, RankingAsk};
pub use resources::*;
pub use sprites::*;
pub use state::*;
pub use touch::*;
pub use view::ViewAngle;

pub use emberbound_pixelart::{BoonGlyph, Deed, SpriteId};

use bevy::prelude::*;

/// Z layers. World units are art pixels; the camera shows roughly
/// [`VIEW_HEIGHT`] of them vertically.
pub mod layer {
    pub const GROUND: f32 = 0.0;
    pub const SHADOW: f32 = 1.0;
    pub const PICKUP: f32 = 2.0;
    /// Base z of y-sorted things (actors, trees, rocks). See [`crate::YSort`].
    pub const ACTORS: f32 = 10.0;
    pub const PROJECTILE: f32 = 30.0;
    pub const FX: f32 = 40.0;
}

/// World units visible vertically.
pub const VIEW_HEIGHT: f32 = 216.0;

/// Registers the shared states, sets, messages and resources.
/// Must be added after Bevy's `DefaultPlugins`.
pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        state::register(app);
        interpolate::register(app);
        messages::register(app);
        resources::register(app);
        sprites::register(app);
        looks::register(app);
        touch::register(app);
    }
}
