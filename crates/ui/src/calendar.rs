//! The year a run passes in (#624) on screen: a banner as the run starts, and
//! the line that tells of it on the pause and realm screens.

use bevy::prelude::*;
use emberbound_core::{Announce, GameState, Language, RunSetup, RunStats};
use emberbound_domain::calendar::Year;
use emberbound_domain::lexicon::{Key, Lang, text, upper};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::InRun), announce_year.after(RunSetup::Reset));
}

fn announce_year(stats: Res<RunStats>, language: Res<Language>, mut announce: MessageWriter<Announce>) {
    if let Some((year, _)) = stats.wishes.year {
        announce.write(Announce {
            title: text(language.0, Key::YearName(year)).into(),
            subtitle: text(language.0, Key::YearOmen(year)).into(),
        });
    }
}

/// A year's name and what it brings, on one line.
pub(crate) fn year_line(year: Year, lang: Lang) -> String {
    upper(lang, &format!("{}: {}", text(lang, Key::YearName(year)), text(lang, Key::YearOmen(year))))
}
