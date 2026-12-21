//! Keeping the terrain loaded around the hero (gameplay). How the ground is
//! drawn is [`crate::ground_view`], behind the `view` feature.

use bevy::prelude::*;
use emberbound_core::{GameSet, GameState, Player, Terrain};

/// Loads the terrain around the hero before anything reads it this frame.
fn keep_terrain_loaded(hero: Query<&Transform, With<Player>>, mut terrain: ResMut<Terrain>) {
    let Ok(hero) = hero.single() else { return };
    let position = hero.translation.truncate();
    // Checked through `Deref` first so the terrain is only marked changed
    // when the hero actually reaches new ground.
    if !terrain.is_loaded_around(position) {
        terrain.load_around(position);
    }
}

/// Gameplay: the terrain stays loaded around the hero.
pub(crate) fn register(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        keep_terrain_loaded
            .after(GameSet::Movement)
            .before(GameSet::Combat)
            .run_if(in_state(GameState::InRun)),
    );
}
