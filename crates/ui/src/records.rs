//! Records, reached from the main menu (#105): the profile's lifetime
//! totals (runs played, victories, monsters and dragons slain, gold earned,
//! time played) and the best run, as the end screens show it. Back, or the
//! back input, returns to the main menu.

use bevy::prelude::*;
use emberbound_core::{ChangeScreen, GameState, Language, MenuInput, PlayerProfile};
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::profile::Profile;

use crate::end_screens::best_run;
use crate::hearth::{HearthFire, backdrop};
use crate::menu::{MenuPressed, button};
use crate::theme::{self, font};
use crate::widgets::{DeviceText, centered_label, label, panel, say, text_shadow};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Records), spawn_records)
        .add_systems(Update, (choose, go_back).run_if(in_state(GameState::Records)));
}

const PANEL_WIDTH: f32 = 560.0;
const BACK_WIDTH: f32 = 220.0;

/// The screen's one button.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct Back;

/// A lifetime total's value, for tests.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct Total(Key);

/// `mm:ss`, or `h:mm:ss` from an hour on, for a lifetime of play.
fn long_clock(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    let (hours, minutes, seconds) = (total / 3600, total / 60 % 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

/// Each lifetime total: its label and its value.
fn totals(profile: &Profile) -> [(Key, String); 6] {
    let stats = &profile.stats;
    [
        (Key::StatRuns, stats.runs.to_string()),
        (Key::StatVictories, stats.victories.to_string()),
        (Key::StatMonsters, stats.kills.to_string()),
        (Key::StatDragons, stats.dragons_slain.to_string()),
        (Key::StatGoldEarned, stats.gold_earned.to_string()),
        (Key::StatTimePlayed, long_clock(stats.seconds_played)),
    ]
}

fn spawn_records(
    mut commands: Commands,
    fire: Res<HearthFire>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
) {
    let lang = language.0;
    commands
        .spawn((
            DespawnOnExit(GameState::Records),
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
            BackgroundColor(theme::NIGHT),
        ))
        .with_children(|root| {
            root.spawn(backdrop(&fire, 0.8));
            root.spawn((
                label(say(lang, Key::MenuRecords), font::HEADLINE, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::HEADLINE) },
            ));
            root.spawn(panel(Node {
                width: px(PANEL_WIDTH),
                padding: UiRect::axes(px(20), px(12)),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                ..default()
            }))
            .with_children(|list| {
                for (key, value) in totals(&profile) {
                    list.spawn(total_row(key, value, lang));
                }
            });
            match profile.best_run {
                Some(best) => root.spawn(best_run(Some(best), false, lang)),
                None => root.spawn(centered_label(say(lang, Key::NoRunsYet), font::BODY, theme::MUTED)),
            };
            root.spawn((Back, button(0, say(lang, Key::Back), font::BODY, BACK_WIDTH)));
            root.spawn((
                label("", font::SMALL, theme::MUTED),
                DeviceText { keyboard: Key::MenuKeys, touch: None },
            ));
        });
}

/// One total: its label on the left, its value on the right.
fn total_row(key: Key, value: String, lang: Lang) -> impl Bundle {
    (
        Node { justify_content: JustifyContent::SpaceBetween, ..default() },
        children![
            label(say(lang, key), font::BODY, theme::PARCHMENT),
            (Total(key), label(value, font::BODY, theme::XP)),
        ],
    )
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    back: Query<(), With<Back>>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    if pressed.read().any(|press| back.contains(press.item)) {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

fn go_back(intent: Res<MenuInput>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::records::BestRun;

    use super::*;

    fn app(edit: impl FnOnce(&mut Profile)) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_message::<MenuPressed>()
            .add_plugins((crate::hearth::plugin, plugin));
        edit(&mut app.world_mut().resource_mut::<PlayerProfile>());
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Records);
        app.update();
        app
    }

    fn total(app: &mut App, key: Key) -> String {
        let mut totals = app.world_mut().query::<(&Total, &Text)>();
        totals.iter(app.world()).find(|(total, _)| total.0 == key).unwrap().1.0.clone()
    }

    fn texts(app: &mut App) -> Vec<String> {
        let mut query = app.world_mut().query::<&Text>();
        query.iter(app.world()).map(|text| text.0.clone()).collect()
    }

    fn screens(app: &mut App) -> Vec<ChangeScreen> {
        app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
    }

    #[test]
    fn a_lifetime_of_play_reads_in_hours_from_the_first_hour() {
        assert_eq!(long_clock(0.0), "00:00");
        assert_eq!(long_clock(3599.9), "59:59");
        assert_eq!(long_clock(3600.0 * 2.0 + 65.0), "2:01:05");
    }

    #[test]
    fn the_screen_shows_the_lifetime_totals_and_the_best_run() {
        let mut app = app(|profile| {
            profile.stats.runs = 12;
            profile.stats.victories = 2;
            profile.stats.kills = 3456;
            profile.stats.dragons_slain = 9;
            profile.stats.gold_earned = 7890;
            profile.stats.seconds_played = 4000.0;
            profile.best_run = Some(BestRun { dragons_slain: 3, level: 17, kills: 512, elapsed: 754.0 });
        });
        for (key, expected) in [
            (Key::StatRuns, "12"),
            (Key::StatVictories, "2"),
            (Key::StatMonsters, "3456"),
            (Key::StatDragons, "9"),
            (Key::StatGoldEarned, "7890"),
            (Key::StatTimePlayed, "1:06:40"),
        ] {
            assert_eq!(total(&mut app, key), expected, "{key:?}");
        }
        let texts = texts(&mut app);
        assert!(
            texts.iter().any(|text| text.contains("17") && text.contains("512") && text.contains("12:34")),
            "{texts:?}"
        );
    }

    #[test]
    fn a_fresh_profile_shows_zeros_and_no_best_run() {
        let mut app = app(|_| {});
        assert_eq!(total(&mut app, Key::StatRuns), "0");
        assert_eq!(total(&mut app, Key::StatTimePlayed), "00:00");
        assert!(texts(&mut app).iter().any(|text| text == "NO RUNS YET: YOUR BEST RUN WILL SHOW HERE"));
    }

    #[test]
    fn back_and_the_back_input_return_to_the_main_menu() {
        let mut app = app(|_| {});
        let back = app.world_mut().query_filtered::<Entity, With<Back>>().single(app.world()).unwrap();
        app.world_mut().write_message(MenuPressed { item: back, step: 1 });
        app.update();
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::MainMenu)]);
        app.world_mut().resource_mut::<MenuInput>().back = true;
        app.update();
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::MainMenu)]);
    }
}
