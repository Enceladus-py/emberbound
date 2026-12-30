//! The kill combo: monsters slain within [`COMBO_WINDOW`] of each other
//! add up to "x12" under the top-centre bars, growing and running hotter as
//! the streak climbs, and fading once the hero stops killing.
//!
//! Presentation only: reads [`RunStats::kills`] and changes nothing in the
//! run.

use bevy::prelude::*;
use emberbound_core::{GameState, RunStats};

use crate::announce::Banner;
use crate::theme::{self, font};
use crate::widgets::{set_text, shadowed_label, text_shadow};

/// Seconds a streak waits for its next kill before it ends.
pub(crate) const COMBO_WINDOW: f32 = 2.0;
/// The smallest streak worth showing.
pub(crate) const COMBO_SHOWN: u32 = 5;
/// Seconds the count takes to fade out once the streak ends.
const FADE_SECONDS: f32 = 0.5;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, count_combo.run_if(in_state(GameState::InRun)));
}

/// The streak so far, kept on the text that shows it.
#[derive(Component, Debug, Default)]
pub(super) struct Combo {
    count: u32,
    /// The run's kills when last looked at.
    seen: u32,
    /// Seconds left for the next kill to carry the streak on.
    left: f32,
    /// The size last shown, to change the font only when it must.
    size: f32,
}

/// The count, centred under the top bars.
pub(super) fn combo() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            top: px(96),
            left: px(0),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
        children![(
            Combo::default(),
            super::pointers::KeepClear,
            shadowed_label("", font::BODY, theme::PARCHMENT)
        )],
    )
}

/// How big a streak of `count` is drawn: a step up at 10, 25 and 50, each a
/// whole size of the pixel font.
pub(crate) fn combo_size(count: u32) -> f32 {
    match count {
        0..10 => font::BODY,
        10..25 => font::TITLE,
        25..50 => font::TITLE + font::SMALL,
        _ => font::HEADLINE,
    }
}

/// How hot a streak of `count` burns: parchment, then ember, then flame.
pub(crate) fn combo_color(count: u32) -> Color {
    match count {
        0..10 => theme::PARCHMENT,
        10..25 => theme::EMBER,
        _ => theme::FLAME,
    }
}

fn count_combo(
    time: Res<Time>,
    stats: Res<RunStats>,
    banners: Query<(), With<Banner>>,
    mut combo: Single<(&mut Combo, &mut Text, &mut TextFont, &mut TextColor, &mut TextShadow)>,
) {
    let (state, text, text_font, color, shadow) = &mut *combo;
    if stats.kills < state.seen {
        // A new run started.
        **state = Combo::default();
    }
    let new = stats.kills - state.seen;
    state.seen = stats.kills;
    if new > 0 {
        state.count += new;
        state.left = COMBO_WINDOW;
    } else {
        state.left = (state.left - time.delta_secs()).max(0.0);
        if state.left <= 0.0 {
            state.count = 0;
        }
    }
    // A banner is told in the same place, and is gone in a moment.
    if state.count < COMBO_SHOWN || !banners.is_empty() {
        set_text(text, String::new());
        return;
    }
    set_text(text, format!("x{}", state.count));
    let size = combo_size(state.count);
    if state.size != size {
        state.size = size;
        text_font.font_size = FontSize::Px(size);
        // The shadow stays one font pixel down and right at every size.
        **shadow = text_shadow(size);
    }
    let alpha = (state.left / FADE_SECONDS).min(1.0);
    let wanted = combo_color(state.count).with_alpha(alpha);
    if color.0 != wanted {
        color.0 = wanted;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_longer_streak_is_never_drawn_smaller() {
        let mut last = 0.0;
        for count in 0..200 {
            let size = combo_size(count);
            assert!(size >= last, "{count}");
            assert_eq!(size % (font::SMALL / 2.0), 0.0, "whole font pixels");
            last = size;
        }
        assert!(combo_size(60) > combo_size(5));
    }

    #[test]
    fn streaks_run_hotter() {
        assert_eq!(combo_color(5), theme::PARCHMENT);
        assert_eq!(combo_color(12), theme::EMBER);
        assert_eq!(combo_color(40), theme::FLAME);
    }
}
