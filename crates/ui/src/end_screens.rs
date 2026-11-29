//! Game-over and victory screens with the summary of the finished run.
//! The world is already despawned, so both are opaque.

use bevy::prelude::*;
use emberbound_core::{BestRunRecord, GameState, HeroState, Language, RunStats};
use emberbound_domain::bestiary::DragonKind;
use emberbound_domain::lexicon::{Key, Lang, text};

use crate::boon_strip::{BoonStrip, ICON_SIZE};
use crate::theme::{self, font};
use crate::widgets::{
    Pulse, centered_label, clock, device_label, label, panel, say, say_with, screen_root, text_shadow,
};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::GameOver), spawn_game_over)
        .add_systems(OnEnter(GameState::Victory), spawn_victory);
}

fn spawn_game_over(
    mut commands: Commands,
    stats: Res<RunStats>,
    hero: Res<HeroState>,
    record: Res<BestRunRecord>,
    language: Res<Language>,
) {
    let lang = language.0;
    commands.spawn((
        DespawnOnExit(GameState::GameOver),
        end_screen(
            say(lang, Key::GameOverHeadline),
            say_with(lang, Key::GameOverVerdict, &[&text(lang, Key::HeroOrder)]),
            theme::HEALTH,
            &stats,
            &hero,
            &record,
            lang,
        ),
    ));
}

fn spawn_victory(
    mut commands: Commands,
    stats: Res<RunStats>,
    hero: Res<HeroState>,
    record: Res<BestRunRecord>,
    language: Res<Language>,
) {
    let lang = language.0;
    commands.spawn((
        DespawnOnExit(GameState::Victory),
        end_screen(
            say(lang, Key::HeroOrder),
            say(lang, Key::VictoryVerdict),
            theme::XP,
            &stats,
            &hero,
            &record,
            lang,
        ),
    ));
}

fn end_screen(
    headline: String,
    verdict: String,
    accent: Color,
    stats: &RunStats,
    hero: &HeroState,
    record: &BestRunRecord,
    lang: Lang,
) -> impl Bundle {
    (
        screen_root(),
        children![
            (
                centered_label(headline, font::HEADLINE * 1.25, accent),
                TextShadow { color: accent.darker(0.35), ..text_shadow(font::HEADLINE) },
            ),
            centered_label(verdict, font::BODY, theme::MUTED),
            summary(stats, hero, lang),
            best_run(record, lang),
            taken_boons(),
            (device_label(Key::PlayAgainKeys, Key::PlayAgainTouch, font::TITLE, theme::PARCHMENT), Pulse),
        ],
    )
}

/// "NEW BEST!" when the finished run set the record, otherwise the record
/// to beat.
fn best_run(record: &BestRunRecord, lang: Lang) -> impl Bundle {
    let (text, size, color) = match record.best {
        Some(_) if record.new_best => (say(lang, Key::NewBest), font::TITLE, theme::XP),
        Some(best) => (
            say_with(
                lang,
                Key::BestRun,
                &[
                    &best.dragons_slain,
                    &DragonKind::ALL.len(),
                    &best.level,
                    &best.kills,
                    &clock(best.elapsed),
                ],
            ),
            font::BODY,
            theme::MUTED,
        ),
        None => (String::new(), font::BODY, theme::MUTED),
    };
    centered_label(text, size, color)
}

/// The boons of the finished run, filled in by the strip.
fn taken_boons() -> impl Bundle {
    (
        BoonStrip,
        Node {
            max_width: px(12.0 * (ICON_SIZE + 6.0)),
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            column_gap: px(6),
            row_gap: px(6),
            ..default()
        },
    )
}

fn summary(stats: &RunStats, hero: &HeroState, lang: Lang) -> impl Bundle {
    let rows = [
        (say(lang, Key::StatTime), clock(stats.elapsed)),
        (say(lang, Key::StatLevel), hero.progress.level().to_string()),
        (say(lang, Key::StatMonsters), stats.kills.to_string()),
        (say(lang, Key::StatDragons), format!("{}/{}", stats.dragons_slain, DragonKind::ALL.len())),
    ];
    (
        panel(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(10),
            padding: UiRect::axes(px(36), px(22)),
            margin: px(10).vertical(),
            min_width: px(420),
            ..default()
        }),
        Children::spawn(SpawnIter(rows.into_iter().map(|(name, value)| {
            (
                Node { justify_content: JustifyContent::SpaceBetween, column_gap: px(48), ..default() },
                children![label(name, font::BODY, theme::MUTED), label(value, font::BODY, theme::PARCHMENT)],
            )
        }))),
    )
}
