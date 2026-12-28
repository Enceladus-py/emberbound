//! Settings: the player's preferences, kept in the profile. General rows on
//! the left; sound rows, the row that plays the first-run tutorial again in
//! the next run, and a "How to play" panel on the right. Each row
//! steps through its values with Enter, a click, a tap or left/right (volumes
//! wrap from full back to silent, so a finger can reach every step, but left
//! stops at silent). Rows
//! that would do nothing on this device (touch controls on a keyboard) are
//! left out.
//!
//! Over a paused run ([`PauseScreen::Settings`]) the same rows show on a veil
//! over the frozen fight, but for the two that are about other runs (the
//! tutorial, reset progress), and Back leads to the pause card. The run's
//! state never changes, so nothing of it is lost.

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, GameState, InputMode, Language, MenuInput, PauseScreen, PlayerProfile, RunPhase,
    SpriteLibrary,
};
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::privacy;
use emberbound_domain::profile::{
    Bus, GraphicsQuality, HudSize, Profile, QualitySetBy, Settings, StickSize, Volumes,
};
use emberbound_pixelart::SpriteId;

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuItem, MenuPressed, back_button};
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, TITLE_ROOM, device_label, label, panel, say, say_with, set_text, text_shadow,
    title_beside_back,
};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Settings), spawn_settings)
        .add_systems(OnExit(GameState::Settings), |mut commands: Commands| {
            commands.remove_resource::<ResetArmed>();
        })
        .add_systems(Update, over_the_run.run_if(resource_exists_and_changed::<PauseScreen>))
        .add_systems(
            Update,
            (adjust, go_back, disarm_reset, refresh_values, respawn_on_language)
                .chain()
                .before(over_the_run)
                .run_if(any_with_component::<SettingsRoot>),
        );
}

/// The version of this very build, so a bug report can name it: the game's,
/// and the build's number where one was made for others to install (#446).
fn build_version() -> String {
    version_line(env!("CARGO_PKG_VERSION"), option_env!("ALAZ_BUILD"))
}

fn version_line(version: &str, build: Option<&str>) -> String {
    match build {
        Some(build) if !build.is_empty() => format!("v{version}-build.{build}"),
        _ => format!("v{version}"),
    }
}

/// The privacy policy has a page to link to, and the device a browser for it.
const PRIVACY_LINKED: bool = crate::share::OPENS_PAGES && privacy::READY;

/// Where to write to. The address stays out of the capitals: Turkish ones
/// would dot the I of "gmail", which is another address.
fn contact_line(lang: Lang) -> String {
    say(lang, Key::ContactAt).replace("{0}", privacy::CONTACT)
}

/// Seconds Reset progress stays armed, waiting for a second press.
const RESET_ARM_SECONDS: f32 = 4.0;
/// Two columns of this fit the 960 design pixel minimum width.
const ROW_WIDTH: f32 = 460.0;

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
    /// Low or High (#70): what is drawn around the fight, never the run.
    Graphics,
    /// Small, Medium or Large (#66): how big the in-run HUD is drawn.
    HudSize,
    Haptics,
    StickSize,
    LeftHanded,
    /// Share anonymous play stats (#71); off until the player turns it on.
    Analytics,
    ShowFps,
    /// The old grid menu instead of the Hearth camp (#424).
    SimpleMenu,
    Volume,
    BusVolume(Bus),
    Mute,
    /// Plays the first-run tutorial in the next run (on until it has played).
    Tutorial,
    Reset,
    /// Opens the privacy policy's page (#593): the stores want it linked in
    /// the app. Beside the title.
    Privacy,
    /// Opens a mail to who made the game, and shows the address. Beside it.
    Contact,
    /// Opens the notices of the open-source software in the game.
    Licences,
    Back,
}

impl Row {
    /// The rows worth showing to a player on `mode`.
    fn shown(mode: InputMode) -> Vec<Row> {
        let touch = mode == InputMode::Touch;
        let mut rows = vec![Row::Language, Row::ScreenShake, Row::HudSize];
        if touch {
            rows.extend([Row::Haptics, Row::StickSize, Row::LeftHanded]);
        }
        rows.extend([Row::Analytics, Row::SimpleMenu, Row::ShowFps, Row::Graphics]);
        rows.extend(Row::SOUND);
        rows.extend([Row::Tutorial, Row::Reset]);
        if PRIVACY_LINKED {
            rows.push(Row::Privacy);
        }
        rows.extend([Row::Contact, Row::Licences, Row::Back]);
        rows
    }

    /// The rows worth showing over a paused run: those that act on it.
    fn shown_over_run(mode: InputMode) -> Vec<Row> {
        let mut rows = Row::shown(mode);
        rows.retain(|row| !row.is_link() && !matches!(row, Row::Tutorial | Row::Reset));
        rows
    }

    /// The sound rows, shown in their own column.
    const SOUND: [Row; 5] = [
        Row::Volume,
        Row::BusVolume(Bus::Music),
        Row::BusVolume(Bus::Effects),
        Row::BusVolume(Bus::Interface),
        Row::Mute,
    ];

    /// A small button beside the title, out of the columns.
    fn is_link(self) -> bool {
        matches!(self, Row::Privacy | Row::Contact | Row::Licences)
    }

    fn is_sound(self) -> bool {
        Row::SOUND.contains(&self)
    }

    /// Shown in the right column, which has the room: graphics over the
    /// sound rows, then the tutorial's row over the "How to play" panel.
    fn on_the_right(self) -> bool {
        self.is_sound() || matches!(self, Row::Graphics | Row::Tutorial)
    }

    fn name(self) -> Key {
        match self {
            Row::Language => Key::SettingLanguage,
            Row::ScreenShake => Key::SettingScreenShake,
            Row::Graphics => Key::SettingGraphics,
            Row::HudSize => Key::SettingHudSize,
            Row::Haptics => Key::SettingHaptics,
            Row::StickSize => Key::SettingStickSize,
            Row::LeftHanded => Key::SettingLeftHanded,
            Row::Analytics => Key::SettingAnalytics,
            Row::ShowFps => Key::SettingShowFps,
            Row::SimpleMenu => Key::SettingSimpleMenu,
            Row::Volume => Key::SettingMasterVolume,
            Row::BusVolume(bus) => Key::SettingVolume(bus),
            Row::Mute => Key::SettingMute,
            Row::Tutorial => Key::SettingTutorial,
            Row::Reset => Key::ResetProgress,
            Row::Privacy => Key::PrivacyPolicy,
            Row::Contact => Key::Contact,
            Row::Licences => Key::Licences,
            Row::Back => Key::Back,
        }
    }

    /// The value shown at the end of the row, if it has one.
    fn value(self, profile: &Profile, lang: Lang) -> Option<String> {
        let settings = &profile.settings;
        let flag = |on: bool| Some(say(lang, if on { Key::On } else { Key::Off }));
        let percent = |step: u8| {
            let share = u32::from(step) * 100 / u32::from(Volumes::MAX);
            Some(say_with(lang, Key::Percent, &[&share]))
        };
        let volumes = &settings.volumes;
        match self {
            Row::Language => Some(say(lang, Key::LanguageName(settings.language))),
            Row::ScreenShake => flag(settings.screen_shake),
            Row::Graphics => {
                let quality = say(lang, Key::GraphicsQuality(settings.graphics));
                // Picked by the game: says so, so a player wondering why
                // the sparks thinned out finds the reason here.
                Some(match settings.graphics_set_by {
                    QualitySetBy::Auto => say_with(lang, Key::AutoPicked, &[&quality]),
                    QualitySetBy::Default | QualitySetBy::Player => quality,
                })
            }
            Row::HudSize => Some(say(lang, Key::HudSize(settings.hud_size))),
            Row::Haptics => flag(settings.haptics),
            Row::StickSize => Some(say(lang, Key::StickSize(settings.stick_size))),
            Row::LeftHanded => flag(settings.left_handed),
            Row::Analytics => flag(settings.analytics),
            Row::ShowFps => flag(settings.show_fps),
            Row::SimpleMenu => flag(settings.simple_menu),
            Row::Volume => percent(volumes.master),
            Row::BusVolume(bus) => percent(volumes.bus(bus)),
            Row::Mute => flag(volumes.muted),
            Row::Tutorial => flag(!profile.tutorial_done),
            Row::Reset | Row::Privacy | Row::Contact | Row::Licences | Row::Back => None,
        }
    }

    fn adjustable(self) -> bool {
        !self.is_link() && !matches!(self, Row::Reset | Row::Back)
    }
}

/// Steps a setting `step` places through its values (wrapping).
fn adjusted(row: Row, settings: &mut Settings, step: i32) {
    fn cycle<T: Copy + PartialEq>(all: &[T], current: T, step: i32) -> T {
        let at = all.iter().position(|value| *value == current).unwrap_or(0) as i32;
        all[(at + step).rem_euclid(all.len() as i32) as usize]
    }
    // Up from full wraps to silent, so presses alone reach every step; down
    // stops at silent, so it never jumps to full.
    let volume = |value: &mut u8| {
        let max = i32::from(Volumes::MAX);
        let next = i32::from(*value) + step;
        *value = if step < 0 { next.max(0) } else { next.rem_euclid(max + 1) } as u8;
    };
    match row {
        Row::Language => settings.choose_language(cycle(&Lang::ALL, settings.language, step)),
        Row::ScreenShake => settings.screen_shake = !settings.screen_shake,
        Row::Graphics => settings.choose_graphics(cycle(&GraphicsQuality::ALL, settings.graphics, step)),
        Row::HudSize => settings.hud_size = cycle(&HudSize::ALL, settings.hud_size, step),
        Row::Haptics => settings.haptics = !settings.haptics,
        Row::StickSize => settings.stick_size = cycle(&StickSize::ALL, settings.stick_size, step),
        Row::LeftHanded => settings.left_handed = !settings.left_handed,
        Row::Analytics => settings.choose_analytics(!settings.analytics),
        Row::ShowFps => settings.show_fps = !settings.show_fps,
        Row::SimpleMenu => settings.simple_menu = !settings.simple_menu,
        Row::Volume => volume(&mut settings.volumes.master),
        Row::BusVolume(bus) => volume(settings.volumes.bus_mut(bus)),
        Row::Mute => settings.volumes.muted = !settings.volumes.muted,
        Row::Tutorial | Row::Reset | Row::Privacy | Row::Contact | Row::Licences | Row::Back => {}
    }
}

/// Everything earned is gone, but the player's preferences stay, and so
/// does the save's version, so a newer build doesn't take it for an old one.
/// Dragon Scales stay too: a store fills them, so they may have been paid for.
fn erased(profile: &Profile) -> Profile {
    Profile {
        version: profile.version,
        settings: profile.settings,
        scales: profile.scales,
        ..Profile::default()
    }
}

#[derive(Component)]
struct SettingsRoot;

/// How dark the veil over a paused run is: the rows read, the fight still
/// shows behind them.
const VEIL: f32 = 0.88;

/// Opens the settings over the paused run, or closes them again.
fn over_the_run(
    screen: Res<PauseScreen>,
    phase: Option<Res<State<RunPhase>>>,
    roots: Query<Entity, (With<SettingsRoot>, With<DespawnOnExit<RunPhase>>)>,
    mut commands: Commands,
) {
    for root in &roots {
        commands.entity(root).despawn();
    }
    if *screen == PauseScreen::Settings && phase.is_some_and(|phase| *phase.get() == RunPhase::Paused) {
        commands.run_system_cached(spawn_settings);
    }
}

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
    library: Res<SpriteLibrary>,
    state: Res<State<GameState>>,
) {
    let lang = language.0;
    let over_run = *state.get() == GameState::InRun;
    let shown = if over_run { Row::shown_over_run(*mode) } else { Row::shown(*mode) };
    // Back is the corner pill, not a row: every screen keeps it there.
    let back = shown.iter().position(|&row| row == Row::Back).unwrap_or(shown.len()) as u32;
    let links: Vec<(u32, Row)> = (0..).zip(shown.iter().copied()).filter(|(_, row)| row.is_link()).collect();
    let (sound, general): (Vec<_>, Vec<_>) = shown
        .into_iter()
        .enumerate()
        .filter(|&(_, row)| row != Row::Back && !row.is_link())
        .map(|(order, row)| (row.on_the_right(), row_bundle(order as u32, row, &profile, lang)))
        .partition(|(is_sound, _)| *is_sound);
    let night = if over_run { theme::NIGHT.with_alpha(VEIL) } else { theme::NIGHT };
    let mut root = commands.spawn_empty();
    if over_run {
        // Over the pause's own layers.
        root.insert((DespawnOnExit(RunPhase::Paused), GlobalZIndex(theme::z::PAUSE_SCREEN)));
    }
    root.insert((
        SettingsRoot,
        DespawnOnExit(*state.get()),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(10),
            padding: UiRect::top(px(TITLE_ROOM)),
            ..default()
        },
        BackgroundColor(night),
    ))
    .with_children(|root| {
        if !over_run {
            root.spawn(backdrop(&fire, MENU_DIM));
        }
        root.spawn((
            label(say(lang, Key::SettingsTitle), font::TITLE, theme::EMBER),
            TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
            title_beside_back(),
        ));
        root.spawn((Row::Back, back_button(back, say(lang, Key::Back), &library)));
        if !over_run {
            // Who made the game, for those who never walk to the camp's cliff.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: px(8),
                    right: px(24),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    ..default()
                },
                children![
                    label(say(lang, Key::CreditsAuthor), font::SMALL, theme::PARCHMENT),
                    thanks(&library, lang),
                ],
            ));
            // Out of the way of the credits and the columns.
            root.spawn((
                label(build_version(), font::SMALL, theme::MUTED),
                Node { position_type: PositionType::Absolute, bottom: px(12), right: px(24), ..default() },
            ));
            // Between the title and the credits: the columns below fill a
            // phone's height.
            root.spawn(Node {
                position_type: PositionType::Absolute,
                top: px(22),
                left: px(396),
                column_gap: px(10),
                ..default()
            })
            .with_children(|beside| {
                for (order, row) in links {
                    beside.spawn(link_button(order, row, lang));
                }
            });
        }
        root.spawn(Node { column_gap: px(28), align_items: AlignItems::FlexStart, ..default() })
            .with_children(|columns| {
                columns.spawn(column()).with_children(|list| {
                    for (_, row) in general {
                        list.spawn(row);
                    }
                    // What sharing play stats sends, in plain words.
                    list.spawn((
                        label(say(lang, Key::AnalyticsNote), font::SMALL, theme::MUTED),
                        Node { max_width: px(ROW_WIDTH), ..default() },
                    ));
                    list.spawn((
                        Notice,
                        label("", font::SMALL, theme::HEALTH),
                        Node { max_width: px(ROW_WIDTH), ..default() },
                    ));
                });
                columns.spawn(column()).with_children(|list| {
                    for (_, row) in sound {
                        list.spawn(row);
                    }
                    list.spawn(how_to_play(lang));
                });
            });
        root.spawn((
            label("", font::SMALL, theme::MUTED),
            DeviceText { keyboard: Key::MenuKeys, touch: None },
        ));
    });
}

fn column() -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(5), ..default() }
}

/// The thanks, and the name they go to in its own lettering.
fn thanks(library: &SpriteLibrary, lang: Lang) -> impl Bundle + use<> {
    let size = library.size(SpriteId::ThanksName) * 2.0;
    (
        Node { align_items: AlignItems::Center, column_gap: px(8), ..default() },
        children![
            label(say(lang, Key::CreditsThanks), font::SMALL, theme::MUTED),
            (
                ImageNode::from_atlas_image(
                    library.image(SpriteId::ThanksName),
                    TextureAtlas { layout: library.layout(SpriteId::ThanksName), index: 0 },
                ),
                // Its letters are lower than its heart and its tail: the
                // lines beside it may come closer.
                Node { width: px(size.x), height: px(size.y), margin: UiRect::vertical(px(-3)), ..default() },
            ),
        ],
    )
}

fn link_button(order: u32, row: Row, lang: Lang) -> impl Bundle {
    (
        row,
        MenuItem { order, adjustable: false },
        Node { padding: UiRect::axes(px(10), px(6)), border: px(2).all(), ..default() },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![label(say(lang, row.name()), font::SMALL, theme::PARCHMENT)],
    )
}

fn row_bundle(order: u32, row: Row, profile: &Profile, lang: Lang) -> impl Bundle + use<> {
    let value = row.value(profile, lang).unwrap_or_default();
    let name_color = if row == Row::Reset { theme::HEALTH } else { theme::PARCHMENT };
    (
        row,
        MenuItem { order, adjustable: row.adjustable() },
        Node {
            width: px(ROW_WIDTH),
            // A little less than it was, so the HUD size row (#66) still
            // leaves the touch layout's ten rows within 720 design pixels.
            padding: UiRect::axes(px(16), px(6)),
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

/// The controls, for keys or fingers: one line each, to fit under the
/// sound rows.
fn how_to_play(lang: Lang) -> impl Bundle {
    (
        panel(Node {
            width: px(ROW_WIDTH),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            padding: UiRect::axes(px(16), px(10)),
            ..default()
        }),
        Pickable::IGNORE,
        Children::spawn((
            Spawn(label(say(lang, Key::HowToPlay), font::TITLE, theme::EMBER)),
            SpawnIter(CONTROLS.into_iter().map(move |(action, keys, touch)| {
                (
                    Node {
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: px(12),
                        ..default()
                    },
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
    mut leaving: Leaving,
    mut notice: Query<&mut Text, With<Notice>>,
    language: Res<Language>,
) {
    for press in pressed.read() {
        let Ok(&row) = rows.get(press.item) else { continue };
        let write_notice = |notice: &mut Query<&mut Text, With<Notice>>, words: String| {
            if let Ok(mut text) = notice.single_mut() {
                set_text(&mut text, words);
            }
        };
        let say_notice = |notice: &mut Query<&mut Text, With<Notice>>, key: Key| {
            write_notice(notice, say(language.0, key));
        };
        match row {
            Row::Back => leaving.leave(),
            Row::Reset if armed.is_some() => {
                profile.0 = erased(&profile);
                commands.remove_resource::<ResetArmed>();
                say_notice(&mut notice, Key::ProgressErased);
            }
            Row::Reset => {
                commands.insert_resource(ResetArmed(Timer::from_seconds(RESET_ARM_SECONDS, TimerMode::Once)));
                say_notice(&mut notice, Key::ResetConfirm);
            }
            Row::Privacy => {
                crate::share::open_page(&privacy::address(language.0));
            }
            Row::Contact => {
                crate::share::open_page(&privacy::contact_mail(&build_version()));
                // For a device with no mail app. An armed reset stands down
                // with its warning.
                commands.remove_resource::<ResetArmed>();
                write_notice(&mut notice, contact_line(language.0));
            }
            Row::Licences => leaving.read_licences(),
            Row::Tutorial => profile.tutorial_done = !profile.tutorial_done,
            _ => adjusted(row, &mut profile.settings, press.step),
        }
    }
}

fn go_back(intent: Res<MenuInput>, mut leaving: Leaving) {
    if intent.back {
        leaving.leave();
    }
}

/// The way out of the settings: to the menu, or to the pause card when they
/// are open over a run.
#[derive(bevy::ecs::system::SystemParam)]
struct Leaving<'w> {
    state: Res<'w, State<GameState>>,
    pause: ResMut<'w, PauseScreen>,
    screens: MessageWriter<'w, ChangeScreen>,
}

impl Leaving<'_> {
    fn read_licences(&mut self) {
        self.screens.write(ChangeScreen(GameState::Licences));
    }

    fn leave(&mut self) {
        if *self.state.get() == GameState::InRun {
            self.pause.set_if_neq(PauseScreen::Card);
        } else {
            self.screens.write(ChangeScreen(GameState::MainMenu));
        }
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
        let shown = value.0.value(&profile, language.0).unwrap_or_default();
        set_text(&mut text, shown);
    }
}

/// A new language rewrites every line, so the screen is built again.
fn respawn_on_language(
    language: Res<Language>,
    state: Res<State<GameState>>,
    screen: Option<Res<PauseScreen>>,
    roots: Query<Entity, With<SettingsRoot>>,
    mut commands: Commands,
) {
    if !language.is_changed() || language.is_added() {
        return;
    }
    // Closed over a run in this very frame: `over_the_run` clears them away.
    if *state.get() == GameState::InRun && screen.is_none_or(|screen| *screen != PauseScreen::Settings) {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    commands.run_system_cached(spawn_settings);
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_version_names_the_build_if_it_has_one() {
        assert_eq!(super::version_line("0.9.0", Some("512")), "v0.9.0-build.512");
        assert_eq!(super::version_line("0.9.0", Some("")), "v0.9.0");
        assert_eq!(super::version_line("1.0.0", None), "v1.0.0");
    }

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
    fn over_a_run_the_same_rows_show_but_for_those_about_other_runs() {
        for mode in [InputMode::Keyboard, InputMode::Touch] {
            let over_run = Row::shown_over_run(mode);
            let gone: Vec<Row> = Row::shown(mode).into_iter().filter(|row| !over_run.contains(row)).collect();
            assert_eq!(gone, [Row::Tutorial, Row::Reset, Row::Contact, Row::Licences]);
            assert_eq!(over_run.last(), Some(&Row::Back));
        }
    }

    /// The address shows even where no mail app opens, and a reset armed
    /// before it does not go off later without its warning.
    #[test]
    fn contact_shows_the_address_and_disarms_a_reset() {
        use bevy::state::app::StatesPlugin;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, emberbound_core::CorePlugin))
            .add_message::<MenuPressed>()
            .insert_resource(crate::hearth::light_hearth(&mut Assets::default()))
            .add_plugins(plugin);
        app.insert_state(GameState::Settings);
        app.update();
        let press = |app: &mut App, wanted: Row| {
            let mut rows = app.world_mut().query::<(Entity, &Row)>();
            let item = rows.iter(app.world()).find(|(_, row)| **row == wanted).unwrap().0;
            app.world_mut().write_message(MenuPressed { item, step: 1 });
            app.update();
        };
        press(&mut app, Row::Reset);
        assert!(app.world().contains_resource::<ResetArmed>());
        press(&mut app, Row::Contact);
        assert!(!app.world().contains_resource::<ResetArmed>());
        let mut notice = app.world_mut().query_filtered::<&Text, With<Notice>>();
        assert_eq!(notice.single(app.world()).unwrap().0, contact_line(Lang::En));
        for lang in Lang::ALL {
            assert!(contact_line(lang).ends_with(privacy::CONTACT), "{lang:?}");
        }
    }

    #[test]
    fn closing_them_over_a_run_leaves_none_behind_even_as_the_language_changes() {
        use bevy::state::app::StatesPlugin;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, emberbound_core::CorePlugin))
            .add_message::<MenuPressed>()
            .insert_resource(crate::hearth::light_hearth(&mut Assets::default()))
            .add_plugins(plugin);
        app.insert_state(GameState::InRun);
        app.update();
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(RunPhase::Paused);
        app.update();
        let open = |app: &mut App| {
            app.world_mut().query_filtered::<(), With<SettingsRoot>>().iter(app.world()).count()
        };
        *app.world_mut().resource_mut::<PauseScreen>() = PauseScreen::Settings;
        app.update();
        assert_eq!(open(&mut app), 1);
        app.world_mut().resource_mut::<Language>().0 = Lang::Tr;
        app.update();
        assert_eq!(open(&mut app), 1, "drawn anew in the new language");
        app.world_mut().resource_mut::<Language>().0 = Lang::En;
        app.world_mut().resource_mut::<MenuInput>().back = true;
        app.update();
        app.update();
        assert_eq!(*app.world().resource::<PauseScreen>(), PauseScreen::Card);
        assert_eq!(open(&mut app), 0);
    }

    #[test]
    fn settings_step_through_their_values_both_ways() {
        let mut settings = Settings::default();
        adjusted(Row::Language, &mut settings, 1);
        assert_eq!(settings.language, Lang::Tr);
        adjusted(Row::Language, &mut settings, 1);
        assert_eq!(settings.language, Lang::En, "it wraps around");
        assert!(settings.language_picked, "the player's word is final");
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
    fn graphics_quality_is_shown_to_everyone_and_marked_once_the_player_picks_it() {
        for mode in [InputMode::Keyboard, InputMode::Touch] {
            assert!(Row::shown(mode).contains(&Row::Graphics) && Row::Graphics.on_the_right());
        }
        let mut profile = Profile::default();
        let high = say(Lang::En, Key::GraphicsQuality(GraphicsQuality::High));
        assert_eq!(Row::Graphics.value(&profile, Lang::En), Some(high));
        profile.settings.auto_lower_graphics();
        let low = say(Lang::Tr, Key::GraphicsQuality(GraphicsQuality::Low));
        let auto = say_with(Lang::Tr, Key::AutoPicked, &[&low]);
        assert_eq!(Row::Graphics.value(&profile, Lang::Tr), Some(auto), "the game's pick says so");
        adjusted(Row::Graphics, &mut profile.settings, 1);
        assert_eq!(profile.settings.graphics, GraphicsQuality::High);
        assert_eq!(profile.settings.graphics_set_by, QualitySetBy::Player, "the player's word is final");
        adjusted(Row::Graphics, &mut profile.settings, -1);
        assert_eq!(profile.settings.graphics, GraphicsQuality::Low, "it wraps both ways");
        let picked = Row::Graphics.value(&profile, Lang::En).unwrap();
        assert_eq!(
            picked,
            say(Lang::En, Key::GraphicsQuality(GraphicsQuality::Low)),
            "no (auto) once picked"
        );
    }

    #[test]
    fn the_hud_size_is_shown_to_everyone_and_steps_both_ways() {
        for mode in [InputMode::Keyboard, InputMode::Touch] {
            assert!(Row::shown(mode).contains(&Row::HudSize) && !Row::HudSize.on_the_right());
        }
        let mut profile = Profile::default();
        let medium = say(Lang::En, Key::HudSize(HudSize::Medium));
        assert_eq!(Row::HudSize.value(&profile, Lang::En), Some(medium));
        adjusted(Row::HudSize, &mut profile.settings, 1);
        assert_eq!(profile.settings.hud_size, HudSize::Large);
        adjusted(Row::HudSize, &mut profile.settings, 1);
        assert_eq!(profile.settings.hud_size, HudSize::Small, "it wraps around");
        adjusted(Row::HudSize, &mut profile.settings, -1);
        assert_eq!(profile.settings.hud_size, HudSize::Large, "and back");
        let large = say(Lang::Tr, Key::HudSize(HudSize::Large));
        assert_eq!(Row::HudSize.value(&profile, Lang::Tr), Some(large));
        assert_eq!(erased(&profile).settings.hud_size, HudSize::Large, "a reset keeps it");
    }

    #[test]
    fn sharing_play_stats_is_shown_to_everyone_off_and_toggles() {
        for mode in [InputMode::Keyboard, InputMode::Touch] {
            assert!(Row::shown(mode).contains(&Row::Analytics));
        }
        let mut profile = Profile::default();
        assert_eq!(Row::Analytics.value(&profile, Lang::En), Some(say(Lang::En, Key::Off)));
        adjusted(Row::Analytics, &mut profile.settings, 1);
        assert!(profile.settings.analytics);
        assert_eq!(Row::Analytics.value(&profile, Lang::En), Some(say(Lang::En, Key::On)));
        adjusted(Row::Analytics, &mut profile.settings, -1);
        assert!(!profile.settings.analytics, "left turns it off again");
    }

    #[test]
    fn sound_rows_show_for_everyone_between_the_general_rows_and_reset() {
        for mode in [InputMode::Keyboard, InputMode::Touch] {
            let rows = Row::shown(mode);
            let first = rows.iter().position(|row| row.is_sound()).unwrap();
            assert_eq!(rows[first..first + Row::SOUND.len()], Row::SOUND);
            // Graphics heads the right column, over the sound rows.
            assert_eq!(rows[first - 2..first], [Row::ShowFps, Row::Graphics]);
            assert_eq!(rows[first + Row::SOUND.len()], Row::Tutorial);
            assert_eq!(rows[first + Row::SOUND.len() + 1], Row::Reset);
        }
    }

    #[test]
    fn volumes_wrap_up_but_stop_at_silent_going_down() {
        let mut settings = Settings::default();
        settings.volumes.master = Volumes::MAX;
        adjusted(Row::Volume, &mut settings, 1);
        assert_eq!(settings.volumes.master, 0, "full wraps to silent");
        adjusted(Row::Volume, &mut settings, -1);
        assert_eq!(settings.volumes.master, 0, "down stops at silent, never jumping to full");
        adjusted(Row::Volume, &mut settings, 1);
        assert_eq!(settings.volumes.master, 1);

        let effects = settings.volumes.effects;
        adjusted(Row::BusVolume(Bus::Effects), &mut settings, -1);
        assert_eq!(settings.volumes.effects, effects - 1);
        assert_eq!(settings.volumes.music, Volumes::default().music, "other buses are untouched");

        adjusted(Row::Mute, &mut settings, 1);
        assert!(settings.volumes.muted);
        adjusted(Row::Mute, &mut settings, -1);
        assert!(!settings.volumes.muted);
    }

    #[test]
    fn volumes_read_as_percentages() {
        let mut profile = Profile::default();
        profile.settings.volumes.master = Volumes::MAX;
        profile.settings.volumes.music = 0;
        assert_eq!(Row::Volume.value(&profile, Lang::En).as_deref(), Some("100%"));
        assert_eq!(Row::BusVolume(Bus::Music).value(&profile, Lang::En).as_deref(), Some("0%"));
        assert_eq!(Row::Volume.value(&profile, Lang::Tr).as_deref(), Some("%100"));
        assert_eq!(Row::Mute.value(&profile, Lang::En), Some(say(Lang::En, Key::Off)));
        assert_eq!(Row::Back.value(&profile, Lang::En), None);
        assert!(Row::Volume.adjustable() && !Row::Reset.adjustable());
    }

    #[test]
    fn the_tutorial_row_reads_on_until_the_tutorial_has_played() {
        let mut profile = Profile::default();
        assert_eq!(
            Row::Tutorial.value(&profile, Lang::En),
            Some(say(Lang::En, Key::On)),
            "a new player gets it"
        );
        profile.tutorial_done = true;
        assert_eq!(Row::Tutorial.value(&profile, Lang::En), Some(say(Lang::En, Key::Off)));
        assert!(Row::Tutorial.adjustable() && Row::Tutorial.on_the_right() && !Row::Tutorial.is_sound());
        for mode in [InputMode::Keyboard, InputMode::Touch] {
            assert!(Row::shown(mode).contains(&Row::Tutorial));
        }
        assert!(!erased(&profile).tutorial_done, "a fresh start plays it again");
    }

    #[test]
    fn erasing_progress_keeps_the_preferences() {
        let mut profile = Profile { gold: 500, scales: 30, ..Profile::default() };
        profile.settings.language = Lang::Tr;
        profile.best_run = Some(BestRun {
            dragons_slain: 1,
            level: 3,
            kills: 9,
            elapsed: 30.0,
            chain: BestRun::USUAL_CHAIN,
        });
        let fresh = erased(&profile);
        assert_eq!(fresh.settings, profile.settings);
        assert_eq!(
            fresh,
            Profile { settings: profile.settings, scales: 30, ..Profile::default() },
            "scales may be paid for"
        );
    }
}
