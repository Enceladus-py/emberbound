//! World adapter: camera, tile map, the hero and movement. [`WorldPlugin`]
//! is the gameplay, [`WorldViewPlugin`] what is drawn.
//!
//! One module per concern:
//!
//! - [`camera`]: the persistent main camera, hero follow and screen shake.
//! - `tilemap`: keeps the [`emberbound_core::Terrain`] loaded round the hero.
//! - `ground_view`: bakes the ground into chunk images (`view` only).
//! - [`hero`]: spawns the hero and turns player intent into motion and dashes.
//! - [`movement`]: integrates velocities and resolves terrain collision.
//! - [`steps`]: the puffs of ground the hero kicks up as they walk.
//! - [`ysort`]: draws lower things in front of higher ones.

// Without `view`, the pieces only the view uses (the hero's pose, ...) go unused.
#![cfg_attr(not(feature = "view"), allow(dead_code, unused_imports))]

#[cfg(feature = "view")]
mod camera;
#[cfg(feature = "view")]
mod ground_view;
mod hero;
mod movement;
#[cfg(feature = "view")]
mod steps;
mod tilemap;
#[cfg(feature = "view")]
mod ysort;

use bevy::prelude::*;

/// The world's gameplay: the hero, movement and collision, and keeping the
/// terrain loaded around the hero. Needs no renderer.
pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        tilemap::register(app);
        hero::register(app);
        movement::register(app);
    }
}

/// How the world is shown: the camera, the drawn ground, the hero's pose,
/// their step puffs and y-sorting. Needs the `view` feature.
#[cfg(feature = "view")]
pub struct WorldViewPlugin;

#[cfg(feature = "view")]
impl Plugin for WorldViewPlugin {
    fn build(&self, app: &mut App) {
        camera::register(app);
        ground_view::register_view(app);
        hero::register_view(app);
        steps::register_view(app);
        ysort::register(app);
    }
}
