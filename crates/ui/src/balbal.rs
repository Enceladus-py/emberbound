//! The balbal (#627) on the field: the stone of the hero who fell last.
//! Presentation only: it is `RunStats::shade`'s.

use bevy::prelude::*;
use emberbound_core::{GameState, RunStats, SpriteId, SpriteLibrary, ViewAngle, YSort, layer};

/// The stone stands on its foot, this far below its middle.
const FOOT: f32 = 9.0;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Update, show_stone.run_if(in_state(GameState::InRun)));
}

#[derive(Component)]
struct Stone;

fn show_stone(
    mut commands: Commands,
    stats: Res<RunStats>,
    library: Res<SpriteLibrary>,
    shown: Query<(), With<Stone>>,
) {
    let Some(at) = stats.shade.stone.map(Vec2::from).filter(|_| shown.is_empty()) else { return };
    let at = at + ViewAngle::get().to_ground(Vec2::Y * FOOT);
    commands.spawn((
        Stone,
        library.sprite(SpriteId::Balbal),
        Transform::from_translation(at.extend(layer::PICKUP)),
        YSort,
        DespawnOnExit(GameState::InRun),
    ));
}
