//! Pause overlay: shown while [`RunPhase::Paused`]. A small card with the
//! word "Paused" and a Resume button; Esc, Enter or a tap anywhere resume as
//! before, which is the app's job. The button sends [`Command::Resume`].

use bevy::prelude::*;
use emberbound_core::{CommandQueue, GameState, Language, RunPhase, SpriteLibrary};
use emberbound_domain::command::Command;
use emberbound_domain::lexicon::Key;
use emberbound_pixelart::UiIcon;

use crate::menu::{BUTTON_RADIUS, MenuItem, MenuPressed};
use crate::theme::{self, font};
use crate::tutorial::IntroCard;
use crate::widgets::{DeviceText, label, say, text_shadow, ui_icon};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(RunPhase::Paused), spawn_overlay)
        .add_systems(Update, resume.run_if(in_state(RunPhase::Paused)));
}

/// The button back into the fight.
#[derive(Component)]
struct ResumeButton;

fn spawn_overlay(
    mut commands: Commands,
    language: Res<Language>,
    library: Res<SpriteLibrary>,
    intro: Query<(), With<IntroCard>>,
) {
    // The tutorial's opening card freezes the fight and speaks for itself.
    if !intro.is_empty() {
        return;
    }
    let lang = language.0;
    commands.spawn((
        // The phase exit removes it; the run-scoped tag is a safety net.
        DespawnOnExit(RunPhase::Paused),
        DespawnOnExit(GameState::InRun),
        GlobalZIndex(theme::z::BOONS),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::NIGHT.with_alpha(0.72)),
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(18),
                padding: UiRect::axes(px(40), px(28)),
                border: px(2).all(),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            BackgroundColor(theme::PANEL.with_alpha(0.94)),
            BorderColor::all(theme::PANEL_BORDER),
            children![
                (
                    label(say(lang, Key::Paused), font::HEADLINE, theme::EMBER),
                    TextShadow { color: theme::FLAME.with_alpha(0.7), ..text_shadow(font::HEADLINE) }
                ),
                (
                    ResumeButton,
                    MenuItem { order: 0, adjustable: false },
                    Node {
                        width: px(300),
                        padding: UiRect::axes(px(20), px(12)),
                        border: px(3).all(),
                        border_radius: BorderRadius::all(px(BUTTON_RADIUS)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        column_gap: px(12),
                        ..default()
                    },
                    BackgroundColor(theme::PANEL),
                    BorderColor::all(theme::PANEL_BORDER),
                    children![
                        ui_icon(&library, UiIcon::Play, 2.0, theme::EMBER),
                        label(say(lang, Key::Resume), font::TITLE, theme::EMBER),
                    ],
                ),
                (label("", font::SMALL, theme::MUTED), DeviceText { keyboard: Key::ResumeKeys, touch: None }),
            ],
        )],
    ));
}

/// A press of the button resumes, unless a resume already waits (a tap
/// anywhere resumes too).
fn resume(
    mut pressed: MessageReader<MenuPressed>,
    buttons: Query<(), With<ResumeButton>>,
    mut queue: ResMut<CommandQueue>,
) {
    if pressed.read().any(|press| buttons.contains(press.item)) && !queue.has_waiting(&Command::Resume) {
        queue.push_back(Command::Resume);
    }
}
