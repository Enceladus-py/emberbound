//! Title screen: logotype, the cast, the controls and "press enter".
//! Starting the run is the app's job; this screen only shows itself.

use bevy::prelude::*;
use emberbound_core::{GameState, Language, SpriteId, SpriteLibrary};
use emberbound_domain::lexicon::{Key, Lang, text};

use crate::theme::{self, font};
use crate::widgets::{
    Pulse, centered_label, device_label, label, panel, say, say_with, screen_root, sprite_image, text_shadow,
};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Title), spawn_title);
}

/// Action, keyboard binding, touch binding.
const CONTROLS: [(Key, Key, Key); 4] = [
    (Key::ActionMove, Key::KeysMove, Key::TouchMove),
    (Key::ActionSword, Key::KeysSword, Key::TouchSword),
    (Key::ActionDash, Key::KeysDash, Key::TouchDash),
    (Key::ActionBoons, Key::KeysBoons, Key::TouchBoons),
];

fn spawn_title(mut commands: Commands, library: Res<SpriteLibrary>, language: Res<Language>) {
    let lang = language.0;
    commands.spawn((
        DespawnOnExit(GameState::Title),
        screen_root(),
        children![
            (
                label(say(lang, Key::GameName), font::LOGO, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::LOGO) }
            ),
            centered_label(
                say_with(
                    lang,
                    Key::Tagline,
                    &[
                        &text(lang, Key::HeroName),
                        &text(lang, Key::HeroOrder),
                        &text(lang, Key::CompanionName)
                    ],
                ),
                font::BODY,
                theme::MUTED,
            ),
            cast(&library),
            controls(lang),
            (device_label(Key::PressEnter, Key::TapToStart, font::TITLE, theme::PARCHMENT), Pulse),
        ],
    ));
}

/// The hero and her hatchling facing the three elder dragons.
fn cast(library: &SpriteLibrary) -> impl Bundle {
    (
        Node {
            align_items: AlignItems::FlexEnd,
            justify_content: JustifyContent::Center,
            column_gap: px(18),
            margin: px(8).vertical(),
            ..default()
        },
        children![
            sprite_image(library, SpriteId::HeroIdle, 5.0, 5.0),
            sprite_image(library, SpriteId::CompanionHatchling, 5.0, 6.0),
            (Node { width: px(56), ..default() },),
            dragon(library, SpriteId::DragonMoss),
            dragon(library, SpriteId::DragonFrost),
            dragon(library, SpriteId::DragonAshen),
        ],
    )
}

/// Dragons are drawn facing right; mirror them to face the hero.
fn dragon(library: &SpriteLibrary, id: SpriteId) -> impl Bundle {
    (sprite_image(library, id, 3.0, 6.0), UiTransform::from_scale(Vec2::new(-1.0, 1.0)))
}

fn controls(lang: Lang) -> impl Bundle {
    (
        panel(Node { column_gap: px(34), padding: UiRect::axes(px(28), px(14)), ..default() }),
        Children::spawn(SpawnIter(CONTROLS.into_iter().map(move |(action, keys, touch)| {
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(4),
                    ..default()
                },
                children![
                    label(say(lang, action), font::SMALL, theme::EMBER),
                    device_label(keys, touch, font::BODY, theme::PARCHMENT)
                ],
            )
        }))),
    )
}
