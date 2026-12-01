//! The game: Bevy's window, renderer and audio, with the gameplay and
//! presentation plugin groups on top (see the library docs).

use bevy::prelude::*;
use emberbound::{GameplayPlugins, PresentationPlugins};

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                // Crisp pixels: never blur sprites when scaling.
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Alaz: Dragon Bond".into(),
                        canvas: Some("#game".into()),
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: true,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .insert_resource(ClearColor(Color::srgb_u8(0x12, 0x10, 0x1a)))
        .add_plugins(GameplayPlugins)
        .add_plugins(PresentationPlugins)
        .run();
}
