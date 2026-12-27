//! The cover over the screen while a run cut short is played over to where
//! it was ([`CatchingUp`], the app's `resume`): what goes on behind it is no
//! sight, and nothing there may be pressed.

use bevy::prelude::*;
use emberbound_core::{CatchingUp, Language};
use emberbound_domain::lexicon::Key;

use crate::theme::{self, font};
use crate::widgets::{label, say};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(PreUpdate, show_cover);
}

const BAR_WIDTH: f32 = 320.0;
const BAR_HEIGHT: f32 = 10.0;

#[derive(Component)]
struct Cover;

/// The part of the bar that is behind the run.
#[derive(Component)]
struct Filled;

fn show_cover(
    mut commands: Commands,
    resuming: Option<Res<CatchingUp>>,
    language: Res<Language>,
    covers: Query<Entity, With<Cover>>,
    mut filled: Query<&mut Node, With<Filled>>,
) {
    let Some(resuming) = resuming else {
        for cover in &covers {
            commands.entity(cover).despawn();
        }
        return;
    };
    for mut node in &mut filled {
        node.width = percent(100.0 * resuming.done.clamp(0.0, 1.0));
    }
    if !covers.is_empty() {
        return;
    }
    // Pickable, unlike most overlays: no press reaches what is under it.
    commands.spawn((
        Cover,
        GlobalZIndex(theme::z::COVER),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(18),
            ..default()
        },
        BackgroundColor(theme::NIGHT.with_alpha(1.0)),
        children![
            label(say(language.0, Key::BackToRun), font::BODY, theme::EMBER),
            (
                Node { width: px(BAR_WIDTH), height: px(BAR_HEIGHT), ..default() },
                BackgroundColor(theme::EMBER.with_alpha(0.2)),
                children![(
                    Filled,
                    Node { width: percent(0), height: percent(100), ..default() },
                    BackgroundColor(theme::EMBER),
                )],
            ),
        ],
    ));
}
