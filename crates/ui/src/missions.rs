//! The day's missions (`emberbound_domain::missions`) as rows: what each asks
//! for, what it pays and how far it has got. Shown on the camp's board
//! (`crate::hub`) and the simple main menu; and the words for finishing some.

use bevy::prelude::*;
use emberbound_core::SpriteLibrary;
use emberbound_domain::daily::Tally;
use emberbound_domain::lexicon::{Key, Lang, upper};
use emberbound_domain::missions::Mission;
use emberbound_pixelart::UiIcon;

use crate::theme::{self, font};
use crate::widgets::{label, say, say_with, text_shadow, ui_icon};

/// That missions were finished, and the Scales they paid; `None` if none was.
pub(crate) fn finished(tally: Tally, lang: Lang) -> Option<(String, String)> {
    let done = match tally.done {
        0 => return None,
        1 => say(lang, Key::MissionDone),
        done => say_with(lang, Key::MissionsDone, &[&done]),
    };
    Some((done, say_with(lang, Key::ScalesEarned, &[&tally.scales])))
}

/// A row for each of `missions`, one under the other.
pub(crate) fn rows(missions: &[Mission], lang: Lang, library: &SpriteLibrary) -> impl Bundle + use<> {
    let words = |words: String, color: Color| (label(words, font::SMALL, color), text_shadow(font::SMALL));
    let rows: Vec<_> = missions
        .iter()
        .map(|mission| {
            let (now, goal) = mission.progress();
            let (name, tally) =
                if mission.is_done() { (theme::MOSS, theme::MOSS) } else { (theme::PARCHMENT, theme::XP) };
            (
                Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: px(12),
                    ..default()
                },
                Pickable::IGNORE,
                children![
                    // A long one wraps rather than pushing its numbers out.
                    (
                        words(upper(lang, &mission.line(lang)), name),
                        TextLayout::justify(Justify::Left),
                        Node { flex_shrink: 1.0, ..default() }
                    ),
                    (
                        Node {
                            align_items: AlignItems::Center,
                            column_gap: px(6),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        Pickable::IGNORE,
                        children![
                            words(say_with(lang, Key::MissionProgress, &[&now, &goal]), tally),
                            ui_icon(library, UiIcon::Scales, 1.0, theme::FROST),
                            words(mission.pay.to_string(), theme::FROST),
                        ],
                    ),
                ],
            )
        })
        .collect();
    (
        Node { flex_direction: FlexDirection::Column, row_gap: px(8), ..default() },
        Pickable::IGNORE,
        Children::spawn(SpawnIter(rows.into_iter())),
    )
}
