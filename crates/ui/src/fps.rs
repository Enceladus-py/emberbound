//! A frames-per-second readout in the corner, for players who turn it on in
//! Settings.

use bevy::prelude::*;
use emberbound_core::{Language, PlayerProfile};
use emberbound_domain::lexicon::Key;

use crate::theme::{self, font};
use crate::widgets::{say_with, set_text, shadowed_label};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_counter).add_systems(Update, (show_counter, count_frames).chain());
}

/// Seconds between updates of the number, so it can be read.
const REFRESH_SECONDS: f32 = 0.5;

#[derive(Component, Default)]
struct FpsCounter {
    frames: u32,
    seconds: f32,
}

fn spawn_counter(mut commands: Commands) {
    commands.spawn((
        FpsCounter::default(),
        shadowed_label("", font::SMALL, theme::MOSS),
        Node { position_type: PositionType::Absolute, right: px(8), bottom: px(6), ..default() },
        GlobalZIndex(theme::z::FPS),
        Visibility::Hidden,
    ));
}

fn show_counter(profile: Res<PlayerProfile>, mut counter: Query<&mut Visibility, With<FpsCounter>>) {
    if !profile.is_changed() {
        return;
    }
    let shown = if profile.settings.show_fps { Visibility::Inherited } else { Visibility::Hidden };
    for mut visibility in &mut counter {
        visibility.set_if_neq(shown);
    }
}

/// Averages over each refresh period, on the real clock.
fn count_frames(
    time: Res<Time<Real>>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    mut counter: Query<(&mut FpsCounter, &mut Text)>,
) {
    if !profile.settings.show_fps {
        return;
    }
    for (mut counter, mut text) in &mut counter {
        counter.frames += 1;
        counter.seconds += time.delta_secs();
        if counter.seconds >= REFRESH_SECONDS {
            let fps = (counter.frames as f32 / counter.seconds).round() as u32;
            set_text(&mut text, say_with(language.0, Key::FpsCounter, &[&fps]));
            *counter = FpsCounter::default();
        }
    }
}
