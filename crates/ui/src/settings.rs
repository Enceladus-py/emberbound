//! Settings: the player's preferences, kept in the profile, next to a
//! "How to play" panel. Each row steps through its values with Enter, a
//! click, a tap or left/right. Rows that would do nothing on this device
//! (touch controls on a keyboard) are left out.

use bevy::prelude::*;
use emberbound_core::{ChangeScreen, GameState, InputMode, Language, PlayerIntent, PlayerProfile};
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::profile::{Profile, Settings, StickSize};

use crate::hearth::{HearthFire, backdrop};
use crate::menu::{MenuItem, MenuPressed};
use crate::theme::{self, font};
use crate::widgets::{DeviceText, device_label, label, panel, say, set_text, text_shadow};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Settings), spawn_settings)
        .add_systems(OnExit(GameState::Settings), |mut commands: Commands| {
            commands.remove_resource::<ResetArmed>();
        })
        .add_systems(
            Update,
            (adjust, go_back, disarm_reset, refresh_values, respawn_on_language)
                .chain()
                .run_if(in_state(GameState::Settings)),
        );
}

/// Seconds Reset progress stays armed, waiting for a second press.
const RESET_ARM_SECONDS: f32 = 4.0;
const ROW_WIDTH: f32 = 520.0;

/// Action, keyboard binding, touch binding.
const CONTROLS: [(Key, Key, Key); 4] = [
    (Key::ActionMove, Key::KeysMove, Key::TouchMove),
    (Key::ActionSword, Key::KeysSword, Key::TouchSword),
    (Key::ActionDash, Key::KeysDash, Key::TouchDash),
    (Key::ActionBoons, Key::KeysBoons, Key::TouchBoons),
];

/// One row of the screen.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Language,
    ScreenShake,
    Haptics,
    StickSize,
    LeftHanded,
    ShowFps,
    Reset,
    Back,
}

impl Row {
    /// The rows worth showing to a player on `mode`.
    fn shown(mode: InputMode) -> Vec<Row> {
        let touch = mode == InputMode::Touch;
        let mut rows = vec![Row::Language, Row::ScreenShake];
        if touch {
            rows.extend([Row::Haptics, Row::StickSize, Row::LeftHanded]);
        }
        rows.extend([Row::ShowFps, Row::Reset, Row::Back]);
        rows
    }

    fn name(self) -> Key {
        match self {
            Row::Language => Key::SettingLanguage,
            Row::ScreenShake => Key::SettingScreenShake,
            Row::Haptics => Key::SettingHaptics,
            Row::StickSize => Key::SettingStickSize,
            Row::LeftHanded => Key::SettingLeftHanded,
            Row::ShowFps => Key::SettingShowFps,
            Row::Reset => Key::ResetProgress,
            Row::Back => Key::Back,
        }
    }

    /// The value shown at the end of the row, if it has one.
    fn value(self, settings: &Settings) -> Option<Key> {
        let flag = |on: bool| Some(if on { Key::On } else { Key::Off });
        match self {
            Row::Language => Some(Key::LanguageName(settings.language)),
            Row::ScreenShake => flag(settings.screen_shake),
            Row::Haptics => flag(settings.haptics),
            Row::StickSize => Some(Key::StickSize(settings.stick_size)),
            Row::LeftHanded => flag(settings.left_handed),
            Row::ShowFps => flag(settings.show_fps),
            Row::Reset | Row::Back => None,
        }
    }
}

/// Steps a setting `step` places through its values (wrapping).
fn adjusted(row: Row, settings: &mut Settings, step: i32) {
    fn cycle<T: Copy + PartialEq>(all: &[T], current: T, step: i32) -> T {
        let at = all.iter().position(|value| *value == current).unwrap_or(0) as i32;
        all[(at + step).rem_euclid(all.len() as i32) as usize]
    }
    match row {
        Row::Language => settings.language = cycle(&Lang::ALL, settings.language, step),
        Row::ScreenShake => settings.screen_shake = !settings.screen_shake,
        Row::Haptics => settings.haptics = !settings.haptics,
        Row::StickSize => settings.stick_size = cycle(&StickSize::ALL, settings.stick_size, step),
        Row::LeftHanded => settings.left_handed = !settings.left_handed,
        Row::ShowFps => settings.show_fps = !settings.show_fps,
        Row::Reset | Row::Back => {}
    }
}

/// Everything earned is gone, but the player's preferences stay.
fn erased(profile: &Profile) -> Profile {
    Profile { settings: profile.settings, ..Profile::default() }
}

#[derive(Component)]
struct SettingsRoot;

/// The text showing a row's value.
#[derive(Component)]
struct RowValue(Row);

/// The line under the rows: the reset warning, then its outcome.
#[derive(Component)]
struct Notice;

/// Reset progress was pressed once; a second press within the time erases.
#[derive(Resource)]
struct ResetArmed(Timer);

fn spawn_settings(
    mut commands: Commands,
    fire: Res<HearthFire>,
    mode: Res<InputMode>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
) {
    let lang = language.0;
    let rows: Vec<_> = Row::shown(*mode)
        .into_iter()
        .enumerate()
        .map(|(order, row)| row_bundle(order as u32, row, &profile.settings, lang))
        .collect();
    commands
        .spawn((
            SettingsRoot,
            DespawnOnExit(GameState::Settings),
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
                label(say(lang, Key::SettingsTitle), font::HEADLINE, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::HEADLINE) },
            ));
            root.spawn(Node { column_gap: px(28), align_items: AlignItems::FlexStart, ..default() })
                .with_children(|columns| {
                    columns
                        .spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(8), ..default() })
                        .with_children(|list| {
                            for row in rows {
                                list.spawn(row);
                            }
                            list.spawn((
                                Notice,
                                label("", font::SMALL, theme::HEALTH),
                                Node { max_width: px(ROW_WIDTH), ..default() },
                            ));
                        });
                    columns.spawn(how_to_play(lang));
                });
            root.spawn((
                label("", font::SMALL, theme::MUTED),
                DeviceText { keyboard: Key::MenuKeys, touch: None },
            ));
        });
}

fn row_bundle(order: u32, row: Row, settings: &Settings, lang: Lang) -> impl Bundle + use<> {
    let value = row.value(settings).map(|key| say(lang, key)).unwrap_or_default();
    let name_color = if row == Row::Reset { theme::HEALTH } else { theme::PARCHMENT };
    (
        row,
        MenuItem { order, adjustable: row.value(settings).is_some() },
        Node {
            width: px(ROW_WIDTH),
            padding: UiRect::axes(px(16), px(8)),
            border: px(3).all(),
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![
            label(say(lang, row.name()), font::BODY, name_color),
            (RowValue(row), label(value, font::BODY, theme::XP)),
        ],
    )
}

/// The controls, for keys or fingers.
fn how_to_play(lang: Lang) -> impl Bundle {
    (
        panel(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(10),
            padding: UiRect::axes(px(20), px(14)),
            ..default()
        }),
        Pickable::IGNORE,
        Children::spawn((
            Spawn(label(say(lang, Key::HowToPlay), font::TITLE, theme::EMBER)),
            SpawnIter(CONTROLS.into_iter().map(move |(action, keys, touch)| {
                (
                    Node { flex_direction: FlexDirection::Column, row_gap: px(2), ..default() },
                    children![
                        label(say(lang, action), font::SMALL, theme::MUTED),
                        device_label(keys, touch, font::BODY, theme::PARCHMENT)
                    ],
                )
            })),
        )),
    )
}

fn adjust(
    mut pressed: MessageReader<MenuPressed>,
    rows: Query<&Row>,
    armed: Option<Res<ResetArmed>>,
    mut commands: Commands,
    mut profile: ResMut<PlayerProfile>,
    mut screens: MessageWriter<ChangeScreen>,
    mut notice: Query<&mut Text, With<Notice>>,
    language: Res<Language>,
) {
    for press in pressed.read() {
        let Ok(&row) = rows.get(press.item) else { continue };
        let say_notice = |notice: &mut Query<&mut Text, With<Notice>>, key: Key| {
            if let Ok(mut text) = notice.single_mut() {
                set_text(&mut text, say(language.0, key));
            }
        };
        match row {
            Row::Back => {
                screens.write(ChangeScreen(GameState::MainMenu));
            }
            Row::Reset if armed.is_some() => {
                profile.0 = erased(&profile);
                commands.remove_resource::<ResetArmed>();
                say_notice(&mut notice, Key::ProgressErased);
            }
            Row::Reset => {
                commands.insert_resource(ResetArmed(Timer::from_seconds(RESET_ARM_SECONDS, TimerMode::Once)));
                say_notice(&mut notice, Key::ResetConfirm);
            }
            _ => adjusted(row, &mut profile.settings, press.step),
        }
    }
}

fn go_back(intent: Res<PlayerIntent>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

/// An armed reset that isn't confirmed in time stands down.
fn disarm_reset(
    time: Res<Time>,
    armed: Option<ResMut<ResetArmed>>,
    mut commands: Commands,
    mut notice: Query<&mut Text, With<Notice>>,
) {
    if let Some(mut armed) = armed
        && armed.0.tick(time.delta()).just_finished()
    {
        commands.remove_resource::<ResetArmed>();
        if let Ok(mut text) = notice.single_mut() {
            set_text(&mut text, String::new());
        }
    }
}

fn refresh_values(
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    mut values: Query<(&RowValue, &mut Text)>,
) {
    if !profile.is_changed() {
        return;
    }
    for (value, mut text) in &mut values {
        let shown = value.0.value(&profile.settings).map(|key| say(language.0, key)).unwrap_or_default();
        set_text(&mut text, shown);
    }
}

/// A new language rewrites every line, so the screen is built again.
fn respawn_on_language(
    language: Res<Language>,
    roots: Query<Entity, With<SettingsRoot>>,
    mut commands: Commands,
    fire: Res<HearthFire>,
    mode: Res<InputMode>,
    profile: Res<PlayerProfile>,
) {
    if !language.is_changed() || language.is_added() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    spawn_settings(commands, fire, mode, profile, language);
}

#[cfg(test)]
mod tests {
    use emberbound_domain::records::BestRun;

    use super::*;

    #[test]
    fn touch_rows_only_show_for_touch_players() {
        let keyboard = Row::shown(InputMode::Keyboard);
        assert!(!keyboard.contains(&Row::StickSize) && !keyboard.contains(&Row::Haptics));
        assert!(Row::shown(InputMode::Touch).contains(&Row::LeftHanded));
        for mode in [InputMode::Keyboard, InputMode::Touch] {
            assert_eq!(Row::shown(mode).first(), Some(&Row::Language));
            assert_eq!(Row::shown(mode).last(), Some(&Row::Back));
        }
    }

    #[test]
    fn settings_step_through_their_values_both_ways() {
        let mut settings = Settings::default();
        adjusted(Row::Language, &mut settings, 1);
        assert_eq!(settings.language, Lang::Tr);
        adjusted(Row::Language, &mut settings, 1);
        assert_eq!(settings.language, Lang::En, "it wraps around");
        adjusted(Row::StickSize, &mut settings, -1);
        assert_eq!(settings.stick_size, StickSize::Small);
        adjusted(Row::StickSize, &mut settings, -1);
        assert_eq!(settings.stick_size, StickSize::Large);
        adjusted(Row::ScreenShake, &mut settings, -1);
        assert!(!settings.screen_shake);
        adjusted(Row::ShowFps, &mut settings, 1);
        assert!(settings.show_fps);
    }

    #[test]
    fn erasing_progress_keeps_the_preferences() {
        let mut profile = Profile { gold: 500, ..Profile::default() };
        profile.settings.language = Lang::Tr;
        profile.best_run = Some(BestRun { dragons_slain: 1, level: 3, kills: 9, elapsed: 30.0 });
        let fresh = erased(&profile);
        assert_eq!(fresh.settings, profile.settings);
        assert_eq!(fresh, Profile { settings: profile.settings, ..Profile::default() });
    }
}
