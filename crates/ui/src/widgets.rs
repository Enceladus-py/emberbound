//! Small reusable UI building blocks: labels, panels, bars and a few
//! generic animations (smooth bars, pulsing text, animated sprite images).

use bevy::prelude::*;
use emberbound_core::{InputMode, Language, SpriteId, SpriteLibrary};
use emberbound_domain::lexicon::{Key, Lang, fill, text, upper};
use emberbound_pixelart::EM_PIXELS;

use crate::theme;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Update, (animate_bars, pulse_text, animate_sprite_images, speak_to_device));
}

/// The lexicon's text for `key`, in capitals as the pixel font draws it.
pub fn say(lang: Lang, key: Key) -> String {
    upper(lang, text(lang, key))
}

/// [`say`] with the line's placeholders filled by `args`.
pub fn say_with(lang: Lang, key: Key, args: &[&dyn std::fmt::Display]) -> String {
    upper(lang, &fill(lang, key, args))
}

#[cfg(test)]
mod lexicon_tests {
    use emberbound_domain::lexicon::{Key, Lang};
    use emberbound_pixelart::draws;

    use super::say_with;

    #[test]
    fn the_pixel_font_draws_every_line_in_every_language() {
        for lang in Lang::ALL {
            for key in Key::all() {
                // Fill any blanks, as the game always does.
                let line = say_with(lang, key, &[&0, &0, &0, &0, &0]);
                let missing: String = line.chars().filter(|&c| !draws(c)).collect();
                assert!(missing.is_empty(), "{lang:?} {key:?}: no glyph for {missing:?} in {line:?}");
            }
        }
    }
}

/// A line of text in the pixel font.
pub fn label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(text), theme::text_font(size), TextColor(color), Pickable::IGNORE)
}

/// Where a screen's title sits: in the top left corner, out of the flow of
/// the screen's cards and lists, so a phone held sideways has the whole
/// height for them (#340).
pub fn corner_title() -> Node {
    Node { position_type: PositionType::Absolute, top: px(14), left: px(28), ..default() }
}

/// The room a screen that fills its height leaves at its top for the
/// [`corner_title`].
pub const TITLE_ROOM: f32 = 52.0;

/// A [`label`] with a hard drop shadow, for text drawn over the world.
pub fn shadowed_label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (label(text, size, color), text_shadow(size))
}

/// A chunky drop shadow one font pixel down and right.
pub fn text_shadow(size: f32) -> TextShadow {
    TextShadow { offset: Vec2::splat(size / EM_PIXELS as f32), color: Color::BLACK.with_alpha(0.8) }
}

/// A [`label`] whose lines are centred and may wrap.
pub fn centered_label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (label(text, size, color), TextLayout::justify(Justify::Center))
}

/// Opaque full-screen column that centres its children: the base of the
/// title and end screens.
pub fn screen_root() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            // Tight enough for the end screens' objectives to fit in the
            // 720 design pixels of height with two rows of boons.
            row_gap: px(10),
            padding: UiRect::axes(px(24), px(16)),
            ..default()
        },
        BackgroundColor(theme::NIGHT),
    )
}

/// Chunky bordered box. `node` supplies the layout; border width and
/// colours come from the theme.
pub fn panel(node: Node) -> impl Bundle {
    (
        Node { border: px(3).all(), ..node },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
    )
}

/// A soft, borderless backing for in-run HUD text: dark enough to read
/// over any ground, faint enough to let the world through, and rounded so
/// it sits quietly at the screen's edge instead of framing it.
pub fn scrim(node: Node) -> impl Bundle {
    (
        Node { border_radius: BorderRadius::all(px(10)), ..node },
        BackgroundColor(theme::NIGHT.with_alpha(0.55)),
    )
}

/// A text that reads differently for keyboard and touch players, e.g.
/// "PRESS ENTER" versus "TAP TO START". Spawn it with a [`Text`]; the
/// wording follows [`InputMode`] and the [`Language`].
#[derive(Component, Debug, Clone, Copy)]
pub struct DeviceText {
    pub keyboard: Key,
    /// `None` leaves the text blank for touch players.
    pub touch: Option<Key>,
}

/// A [`label`] whose wording follows the player's device.
pub fn device_label(keyboard: Key, touch: Key, size: f32, color: Color) -> impl Bundle {
    (label("", size, color), DeviceText { keyboard, touch: Some(touch) })
}

fn speak_to_device(
    mode: Res<InputMode>,
    language: Res<Language>,
    mut texts: Query<(Ref<DeviceText>, &mut Text)>,
) {
    for (words, mut text) in &mut texts {
        if mode.is_changed() || language.is_changed() || words.is_added() {
            let key = match *mode {
                InputMode::Keyboard => Some(words.keyboard),
                InputMode::Touch => words.touch,
            };
            set_text(&mut text, key.map(|key| say(language.0, key)).unwrap_or_default());
        }
    }
}

/// Changes a text only when it differs, sparing the text pipeline a
/// re-layout on every frame.
pub fn set_text(text: &mut Mut<Text>, value: String) {
    if text.0 != value {
        text.0 = value;
    }
}

/// The filled part of a [`bar`]. Set `target`; the shown width eases to it.
#[derive(Component, Debug, Default)]
pub struct Bar {
    /// Fill to show, `0..=1`.
    pub target: f32,
    shown: f32,
}

/// How quickly bars catch up with their target (higher = snappier).
pub(crate) const BAR_EASE_RATE: f32 = 10.0;

/// A bordered bar whose fill is found through `marker` (query
/// `(&mut Bar, &mut BackgroundColor)` with it).
pub fn bar(marker: impl Component, width: Val, height: Val, color: Color) -> impl Bundle {
    (
        Node { width, height, border: px(2).all(), ..default() },
        BackgroundColor(theme::NIGHT.with_alpha(0.85)),
        BorderColor::all(theme::PANEL_BORDER),
        children![(
            marker,
            Bar::default(),
            Node { width: percent(0), height: percent(100), ..default() },
            BackgroundColor(color),
        )],
    )
}

fn animate_bars(time: Res<Time>, mut bars: Query<(&mut Bar, &mut Node)>) {
    let ease = 1.0 - (-BAR_EASE_RATE * time.delta_secs()).exp();
    for (mut bar, mut node) in &mut bars {
        let target = bar.target.clamp(0.0, 1.0);
        if (bar.shown - target).abs() < 0.0005 {
            continue;
        }
        bar.shown += (target - bar.shown) * ease;
        if (bar.shown - target).abs() < 0.002 {
            bar.shown = target;
        }
        node.width = percent(bar.shown * 100.0);
    }
}

/// Makes a text breathe between dim and full brightness.
#[derive(Component, Debug)]
pub struct Pulse;

fn pulse_text(time: Res<Time>, mut texts: Query<&mut TextColor, With<Pulse>>) {
    let alpha = 0.35 + 0.65 * (0.5 + 0.5 * (time.elapsed_secs() * 3.2).sin());
    for mut color in &mut texts {
        color.0.set_alpha(alpha);
    }
}

/// Loops the frames of a [`sprite_image`].
#[derive(Component, Debug)]
pub struct SpriteImageAnim {
    frames: usize,
    timer: Timer,
}

/// A game sprite as a UI image, magnified `scale` times and animated at
/// `fps` (the app's nearest-neighbour sampling keeps the pixels crisp).
pub fn sprite_image(library: &SpriteLibrary, id: SpriteId, scale: f32, fps: f32) -> impl Bundle + use<> {
    tinted_sprite_image(library, id, scale, fps, Color::WHITE)
}

/// A [`sprite_image`] with its colours multiplied by `tint` (black makes a
/// silhouette).
pub fn tinted_sprite_image(
    library: &SpriteLibrary,
    id: SpriteId,
    scale: f32,
    fps: f32,
    tint: Color,
) -> impl Bundle + use<> {
    let size = library.size(id) * scale;
    (
        ImageNode::from_atlas_image(library.image(id), TextureAtlas { layout: library.layout(id), index: 0 })
            .with_color(tint),
        Node { width: px(size.x), height: px(size.y), flex_shrink: 0.0, ..default() },
        // A figure drawn from every side faces the camera: the frames of
        // its first facing.
        SpriteImageAnim {
            frames: library.frames(id) / library.facings(id),
            timer: Timer::from_seconds(1.0 / fps, TimerMode::Repeating),
        },
    )
}

fn animate_sprite_images(time: Res<Time>, mut images: Query<(&mut ImageNode, &mut SpriteImageAnim)>) {
    for (mut image, mut anim) in &mut images {
        if anim.timer.tick(time.delta()).just_finished()
            && let Some(atlas) = image.texture_atlas.as_mut()
        {
            atlas.index = (atlas.index + 1) % anim.frames;
        }
    }
}

/// `mm:ss` for a duration in seconds.
pub fn clock(seconds: f32) -> String {
    let total = seconds.max(0.0) as u32;
    format!("{:02}:{:02}", total / 60, total % 60)
}
