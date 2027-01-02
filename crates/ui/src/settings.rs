//! Settings: the player's preferences, kept in the profile, in tabs
//! ([`SettingsTab`]) so that each shows a few rows. A row steps through its
//! values with Enter, a click, a tap or left/right (volumes wrap from full
//! back to silent, so a finger can reach every step, but left stops at
//! silent). Rows that would do nothing on this device (touch controls on a
//! keyboard) are left out.
//!
//! Over a paused run ([`PauseScreen::Settings`]) the same tabs show on a veil
//! over the frozen fight, but for what is not about that run (the tutorial,
//! reset progress, the About tab), and Back leads to the pause card. The
//! run's state never changes, so nothing of it is lost.

use bevy::prelude::*;
use emberbound_core::{
    AccountAsk, CanSendStats, ChangeScreen, GameAccount, GameState, InputMode, Language, MenuInput,
    PauseScreen, PlayerProfile, Ranking, RankingAsk, RunPhase, SpriteLibrary, Standing,
};
use emberbound_domain::game_account::Service;
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::privacy;
use emberbound_domain::profile::{
    Bus, GraphicsQuality, HudSize, Profile, QualitySetBy, Settings, StickSize, TextSize, Volumes,
};
use emberbound_pixelart::SpriteId;

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuFocus, MenuItem, MenuPressed, MenuRow, RowEntry, back_button};
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, TITLE_ROOM, device_label, label, panel, say, say_with, set_text, text_shadow,
    title_beside_back,
};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<SettingsTab>()
        .init_resource::<GameAccount>()
        .init_resource::<Ranking>()
        .init_resource::<DataTakenBack>()
        .add_message::<AccountAsk>()
        .add_message::<RankingAsk>()
        .add_systems(OnEnter(GameState::Settings), spawn_settings)
        .add_systems(OnExit(GameState::Settings), |mut commands: Commands, mut open: ResMut<SettingsTab>| {
            commands.remove_resource::<Armed>();
            *open = SettingsTab::Game;
        })
        // Back where they were opened from.
        .add_systems(
            OnTransition { exited: GameState::Licences, entered: GameState::Settings },
            |mut open: ResMut<SettingsTab>| *open = SettingsTab::About,
        )
        .add_systems(Update, over_the_run.run_if(resource_exists_and_changed::<PauseScreen>))
        .add_systems(
            Update,
            (adjust, go_back, disarm_reset, refresh_values, respawn_on_change)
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
pub(crate) const PRIVACY_LINKED: bool = crate::share::OPENS_PAGES && privacy::READY;

/// Seconds Reset progress and Delete my data stay armed, waiting for a second
/// press: as long as it takes to read what the press will do.
const RESET_ARM_SECONDS: f32 = 4.0;
const DELETE_ARM_SECONDS: f32 = 12.0;
/// Seconds after the first press before the second counts: a double click is
/// one press, made before the warning could be read.
const RESET_SETTLES: f32 = 0.4;
/// Wide enough for the address to write to beside its row's name.
const ROW_WIDTH: f32 = 680.0;
/// Five of these, with their gaps, fit the narrowest layout.
const TAB_WIDTH: f32 = 216.0;
/// The tallest tab: the tabs stay where they are as others open.
const BODY_HEIGHT: f32 = 500.0;

/// A tab of the screen; as a resource, the one open.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    #[default]
    Game,
    Display,
    Sound,
    Controls,
    /// Who made the game, how to write to them, and the legal pages.
    About,
}

/// The button that opens a tab.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct TabButton(SettingsTab);

impl SettingsTab {
    pub const ALL: [SettingsTab; 5] = [
        SettingsTab::Game,
        SettingsTab::Display,
        SettingsTab::Sound,
        SettingsTab::Controls,
        SettingsTab::About,
    ];

    fn name(self) -> Key {
        match self {
            SettingsTab::Game => Key::TabGame,
            SettingsTab::Display => Key::TabDisplay,
            SettingsTab::Sound => Key::TabSound,
            SettingsTab::Controls => Key::TabControls,
            SettingsTab::About => Key::TabAbout,
        }
    }
}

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
    /// Normal or Larger (#713): the smallest text, everywhere.
    TextSize,
    Haptics,
    StickSize,
    LeftHanded,
    /// Share play stats (#71); off until the player turns it on.
    Analytics,
    /// Links the game to the player's account at the phone's game service
    /// (#143), or ends that. Named by the service.
    GameAccount(Service),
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
    /// the app.
    Privacy,
    /// Has the server delete the play stats and the results in the ranking
    /// that the player sent, and sends no more. Shown where the game can send
    /// any.
    DeleteData,
    /// Shows where to write to who made the game, and opens a mail to it.
    Contact,
    /// Opens the notices of the open-source software in the game.
    Licences,
    Back,
}

impl Row {
    /// The rows of `tab` worth showing to a player on `mode`; over a paused
    /// run, those that act on it.
    fn shown(tab: SettingsTab, mode: InputMode, over_run: bool) -> Vec<Row> {
        let mut rows = match tab {
            SettingsTab::Game => {
                vec![Row::Language, Row::SimpleMenu, Row::Tutorial, Row::Analytics, Row::Reset]
            }
            SettingsTab::Display => {
                vec![Row::Graphics, Row::HudSize, Row::TextSize, Row::ScreenShake, Row::ShowFps]
            }
            SettingsTab::Sound => vec![
                Row::Volume,
                Row::BusVolume(Bus::Music),
                Row::BusVolume(Bus::Effects),
                Row::BusVolume(Bus::Interface),
                Row::Mute,
            ],
            SettingsTab::Controls if mode == InputMode::Touch => {
                vec![Row::StickSize, Row::LeftHanded, Row::Haptics]
            }
            SettingsTab::Controls => Vec::new(),
            SettingsTab::About => vec![Row::Contact, Row::Privacy, Row::DeleteData, Row::Licences],
        };
        rows.retain(|row| match row {
            Row::Privacy => PRIVACY_LINKED,
            Row::Tutorial | Row::Reset => !over_run,
            _ => true,
        });
        rows
    }

    fn name(self) -> Key {
        match self {
            Row::Language => Key::SettingLanguage,
            Row::ScreenShake => Key::SettingScreenShake,
            Row::Graphics => Key::SettingGraphics,
            Row::HudSize => Key::SettingHudSize,
            Row::TextSize => Key::SettingTextSize,
            Row::Haptics => Key::SettingHaptics,
            Row::StickSize => Key::SettingStickSize,
            Row::LeftHanded => Key::SettingLeftHanded,
            Row::Analytics => Key::SettingAnalytics,
            Row::GameAccount(service) => Key::ServiceName(service),
            Row::ShowFps => Key::SettingShowFps,
            Row::SimpleMenu => Key::SettingSimpleMenu,
            Row::Volume => Key::SettingMasterVolume,
            Row::BusVolume(bus) => Key::SettingVolume(bus),
            Row::Mute => Key::SettingMute,
            Row::Tutorial => Key::SettingTutorial,
            Row::Reset => Key::ResetProgress,
            Row::Privacy => Key::PrivacyPolicy,
            Row::DeleteData => Key::DeleteData,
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
            Row::TextSize => Some(say(lang, Key::TextSize(settings.text_size))),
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
            // In small letters, which the font draws as capitals: Turkish ones
            // would dot the I of "gmail", which is another address.
            Row::Contact => Some(privacy::CONTACT.to_owned()),
            // The app knows how it stands, not the profile: `account_value`.
            Row::GameAccount(_) => None,
            // Nor how far the server has got: `deletion_value`.
            Row::DeleteData => None,
            Row::Reset | Row::Privacy | Row::Licences | Row::Back => None,
        }
    }

    fn adjustable(self) -> bool {
        !matches!(
            self,
            Row::GameAccount(_)
                | Row::Reset
                | Row::Privacy
                | Row::DeleteData
                | Row::Contact
                | Row::Licences
                | Row::Back
        )
    }
}

/// How the account of [`Row::GameAccount`] stands.
fn account_value(standing: Standing, lang: Lang) -> String {
    let key = match standing {
        Standing::NotLinked => Key::AccountNotLinked,
        Standing::Linking => Key::AccountLinking,
        Standing::Linked => Key::AccountLinked,
        Standing::Failed => Key::AccountFailed,
    };
    say(lang, key)
}

/// The player asked for their data to be deleted since the game was opened.
#[derive(Resource, Default)]
struct DataTakenBack(bool);

/// How far the deletion the player asked for has got.
fn deletion_value(profile: &Profile, outside: &Outside, lang: Lang) -> String {
    // A result also waits to be taken off when they only left the ranking, and
    // then the stats stay.
    let asked = outside.taken_back.0 || profile.shared_stats.erasing();
    if !asked || profile.sends_data() {
        return String::new();
    }
    let key = match (profile.data_to_delete(), outside.ranking.asking) {
        (true, true) => Key::DeleteDataAsking,
        // The game tells the server at the next main menu, or as it opens.
        (true, false) => Key::DeleteDataWaits,
        // They shared again since.
        (false, _) if profile.shared_stats.key().is_some() => return String::new(),
        (false, _) => Key::DeleteDataDone,
    };
    say(lang, key)
}

/// What some rows tell of that is not the profile's: the phone's game service
/// and the server.
#[derive(bevy::ecs::system::SystemParam)]
struct Outside<'w> {
    account: Res<'w, GameAccount>,
    ranking: Res<'w, Ranking>,
    taken_back: Res<'w, DataTakenBack>,
}

/// The value at the end of any row.
fn shown_value(row: Row, profile: &Profile, outside: &Outside, lang: Lang) -> String {
    match row {
        Row::GameAccount(_) => account_value(outside.account.standing, lang),
        Row::DeleteData => deletion_value(profile, outside, lang),
        row => row.value(profile, lang).unwrap_or_default(),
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
        Row::TextSize => settings.text_size = cycle(&TextSize::ALL, settings.text_size, step),
        Row::Haptics => settings.haptics = !settings.haptics,
        Row::StickSize => settings.stick_size = cycle(&StickSize::ALL, settings.stick_size, step),
        Row::LeftHanded => settings.left_handed = !settings.left_handed,
        Row::Analytics => settings.choose_analytics(!settings.analytics),
        Row::ShowFps => settings.show_fps = !settings.show_fps,
        Row::SimpleMenu => settings.simple_menu = !settings.simple_menu,
        Row::Volume => volume(&mut settings.volumes.master),
        Row::BusVolume(bus) => volume(settings.volumes.bus_mut(bus)),
        Row::Mute => settings.volumes.muted = !settings.volumes.muted,
        Row::Tutorial
        | Row::GameAccount(_)
        | Row::Reset
        | Row::Privacy
        | Row::DeleteData
        | Row::Contact
        | Row::Licences
        | Row::Back => {}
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
    mut open: ResMut<SettingsTab>,
    mut commands: Commands,
) {
    for root in &roots {
        commands.entity(root).despawn();
    }
    open.set_if_neq(SettingsTab::Game);
    if *screen == PauseScreen::Settings && phase.is_some_and(|phase| *phase.get() == RunPhase::Paused) {
        commands.run_system_cached(spawn_settings);
    }
}

/// The text showing a row's value.
#[derive(Component)]
struct RowValue(Row);

/// The line under the rows of a tab with one that erases something: the
/// warning, then its outcome.
#[derive(Component)]
struct Notice;

/// A row that erases something was pressed once; a second press within the time
/// does it.
#[derive(Resource)]
struct Armed(Row, Timer);

fn spawn_settings(
    mut commands: Commands,
    fire: Res<HearthFire>,
    mode: Res<InputMode>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    library: Res<SpriteLibrary>,
    state: Res<State<GameState>>,
    open: Res<SettingsTab>,
    outside: Outside,
    can_send: Option<Res<CanSendStats>>,
    old_rows: Query<&Row>,
    mut focus: ResMut<MenuFocus>,
) {
    let lang = language.0;
    let open = *open;
    let over_run = *state.get() == GameState::InRun;
    // Built anew in another language, the same row stays in focus.
    let focused = focus.0.and_then(|entity| old_rows.get(entity).ok()).copied();
    let mut focus_on = None;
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
        root.spawn((Row::Back, back_button(1000, say(lang, Key::Back), &library)));
        root.spawn(Node { column_gap: px(10), ..default() }).with_children(|tabs| {
            for (order, tab) in (0..).zip(SettingsTab::ALL) {
                if over_run && tab == SettingsTab::About {
                    continue;
                }
                let mut button = tabs.spawn(tab_button(order, tab, tab == open, lang));
                if tab == open {
                    button.insert(RowEntry);
                    focus_on = Some(button.id());
                }
            }
        });
        root.spawn(Node { min_height: px(BODY_HEIGHT), ..column() }).with_children(|list| {
            let mut rows = Row::shown(open, *mode, over_run);
            if let (SettingsTab::Game, false, Some(service)) = (open, over_run, outside.account.service) {
                // Over Reset progress, which stays last.
                rows.insert(rows.len() - 1, Row::GameAccount(service));
            }
            if can_send.is_none() && !profile.data_to_delete() {
                rows.retain(|row| *row != Row::DeleteData);
            }
            for (order, row) in (10..).zip(rows) {
                let value = shown_value(row, &profile, &outside, lang);
                let id = list.spawn(row_bundle(order, row, value, lang)).id();
                if focused == Some(row) {
                    focus_on = Some(id);
                }
            }
            match open {
                SettingsTab::Game => {
                    // Right under the row it is about, where it is seen even if
                    // large text takes the notes off the screen.
                    list.spawn((Notice, note(String::new(), theme::HEALTH)));
                    // What sharing play stats sends, in plain words, and apart
                    // from that what turning it on says: the law wants the two
                    // kept separate.
                    list.spawn(note(say(lang, Key::AnalyticsNote), theme::MUTED));
                    list.spawn(note(say(lang, Key::AnalyticsConsent), theme::PARCHMENT));
                }
                SettingsTab::Controls => _ = list.spawn(how_to_play(lang)),
                SettingsTab::About => {
                    list.spawn((Notice, note(String::new(), theme::HEALTH)));
                    list.spawn(credits(&library, lang));
                }
                SettingsTab::Display | SettingsTab::Sound => {}
            }
        });
        root.spawn((
            label("", font::SMALL, theme::MUTED),
            DeviceText { keyboard: Key::MenuKeys, touch: None },
        ));
    });
    focus.0 = focus_on;
}

fn column() -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(8), ..default() }
}

fn note(words: String, color: Color) -> impl Bundle {
    (label(words, font::SMALL, color), Node { max_width: px(ROW_WIDTH), ..default() })
}

fn tab_button(order: u32, tab: SettingsTab, open: bool, lang: Lang) -> impl Bundle {
    let caption = if open { theme::EMBER } else { theme::PARCHMENT };
    (
        TabButton(tab),
        MenuRow(0),
        MenuItem { order, adjustable: false },
        Node {
            width: px(TAB_WIDTH),
            padding: UiRect::axes(px(8), px(10)),
            border: px(3).all(),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![label(say(lang, tab.name()), font::BODY, caption)],
    )
}

/// Who made the game, for those who never walk to the camp's cliff: the
/// thanks go to a name in its own lettering. Then the version.
fn credits(library: &SpriteLibrary, lang: Lang) -> impl Bundle + use<> {
    let size = library.size(SpriteId::ThanksName) * 3.0;
    (
        Node {
            width: px(ROW_WIDTH),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(16),
            margin: UiRect::top(px(28)),
            ..default()
        },
        children![
            label(say(lang, Key::CreditsAuthor), font::BODY, theme::PARCHMENT),
            (
                Node { align_items: AlignItems::Center, column_gap: px(14), ..default() },
                children![
                    label(say(lang, Key::CreditsThanks), font::BODY, theme::MUTED),
                    (
                        ImageNode::from_atlas_image(
                            library.image(SpriteId::ThanksName),
                            TextureAtlas { layout: library.layout(SpriteId::ThanksName), index: 0 },
                        ),
                        Node { width: px(size.x), height: px(size.y), ..default() },
                    ),
                ],
            ),
            label(build_version(), font::SMALL, theme::MUTED),
        ],
    )
}

fn row_bundle(order: u32, row: Row, value: String, lang: Lang) -> impl Bundle + use<> {
    let name_color =
        if matches!(row, Row::Reset | Row::DeleteData) { theme::HEALTH } else { theme::PARCHMENT };
    (
        row,
        MenuItem { order, adjustable: row.adjustable() },
        Node {
            width: px(ROW_WIDTH),
            padding: UiRect::axes(px(16), px(10)),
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

/// The controls, for keys or fingers: one line each.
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
    tabs: Query<&TabButton>,
    mut open: ResMut<SettingsTab>,
    armed: Option<Res<Armed>>,
    mut commands: Commands,
    mut profile: ResMut<PlayerProfile>,
    mut leaving: Leaving,
    mut asks: MessageWriter<AccountAsk>,
    mut server: MessageWriter<RankingAsk>,
    mut taken_back: ResMut<DataTakenBack>,
    mut notice: Query<&mut Text, With<Notice>>,
    language: Res<Language>,
) {
    let settled = armed.as_ref().is_some_and(|armed| armed.1.elapsed_secs() >= RESET_SETTLES);
    let mut armed = armed.map(|armed| armed.0);
    for press in pressed.read() {
        if let Ok(&TabButton(tab)) = tabs.get(press.item)
            && open.set_if_neq(tab)
        {
            // The warning goes with its tab, so the reset it is about does too.
            commands.remove_resource::<Armed>();
            armed = None;
        }
        let Ok(&row) = rows.get(press.item) else { continue };
        let say_notice = |notice: &mut Query<&mut Text, With<Notice>>, key: Key| {
            if let Ok(mut text) = notice.single_mut() {
                set_text(&mut text, say(language.0, key));
            }
        };
        // Any other row calls it off, and its warning with it.
        if armed.is_some_and(|armed| armed != row) {
            commands.remove_resource::<Armed>();
            armed = None;
            if let Ok(mut text) = notice.single_mut() {
                set_text(&mut text, String::new());
            }
        }
        match row {
            Row::Back => leaving.leave(),
            Row::Reset | Row::DeleteData if armed.is_some() && !settled => {}
            Row::Reset if armed.is_some() => {
                armed = None;
                profile.0 = profile.erased();
                commands.remove_resource::<Armed>();
                say_notice(&mut notice, Key::ProgressErased);
            }
            Row::DeleteData if armed.is_some() => {
                armed = None;
                profile.take_back_data();
                taken_back.0 = true;
                server.write(RankingAsk::CatchUp);
                commands.remove_resource::<Armed>();
                if let Ok(mut text) = notice.single_mut() {
                    set_text(&mut text, String::new());
                }
            }
            Row::Reset | Row::DeleteData => {
                let (seconds, warning) = match row {
                    Row::Reset => (RESET_ARM_SECONDS, Key::ResetConfirm),
                    _ => (DELETE_ARM_SECONDS, Key::DeleteDataConfirm),
                };
                commands.insert_resource(Armed(row, Timer::from_seconds(seconds, TimerMode::Once)));
                say_notice(&mut notice, warning);
            }
            Row::Privacy => {
                crate::share::open_page(&privacy::address(language.0));
            }
            Row::Contact => {
                crate::share::open_page(&privacy::contact_mail(&build_version()));
            }
            Row::Licences => leaving.read_licences(),
            Row::GameAccount(_) => {
                let linked = profile.settings.game_account;
                asks.write(if linked { AccountAsk::Unlink } else { AccountAsk::Link });
            }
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

/// An armed row that isn't pressed again in time stands down.
fn disarm_reset(
    time: Res<Time>,
    armed: Option<ResMut<Armed>>,
    mut commands: Commands,
    mut notice: Query<&mut Text, With<Notice>>,
) {
    if let Some(mut armed) = armed
        && armed.1.tick(time.delta()).just_finished()
    {
        commands.remove_resource::<Armed>();
        if let Ok(mut text) = notice.single_mut() {
            set_text(&mut text, String::new());
        }
    }
}

fn refresh_values(
    profile: Res<PlayerProfile>,
    outside: Outside,
    language: Res<Language>,
    mut values: Query<(&RowValue, &mut Text)>,
) {
    if !profile.is_changed() && !outside.account.is_changed() && !outside.ranking.is_changed() {
        return;
    }
    for (value, mut text) in &mut values {
        set_text(&mut text, shown_value(value.0, &profile, &outside, language.0));
    }
}

/// Another tab, or a new language, which rewrites every line: the screen is
/// built again.
fn respawn_on_change(
    language: Res<Language>,
    open: Res<SettingsTab>,
    state: Res<State<GameState>>,
    screen: Option<Res<PauseScreen>>,
    roots: Query<Entity, With<SettingsRoot>>,
    mut commands: Commands,
) {
    if !(language.is_changed() && !language.is_added() || open.is_changed() && !open.is_added()) {
        return;
    }
    // Closed over a run in this very frame: `over_the_run` clears them away.
    if *state.get() == GameState::InRun && screen.is_none_or(|screen| *screen != PauseScreen::Settings) {
        return;
    }
    // The new one first, while the row in focus can still be told.
    commands.run_system_cached(spawn_settings);
    for root in &roots {
        commands.entity(root).despawn();
    }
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

    fn rows(mode: InputMode, over_run: bool) -> Vec<Row> {
        SettingsTab::ALL.into_iter().flat_map(|tab| Row::shown(tab, mode, over_run)).collect()
    }

    #[test]
    fn touch_rows_only_show_for_touch_players() {
        let keyboard = rows(InputMode::Keyboard, false);
        assert!(!keyboard.contains(&Row::StickSize) && !keyboard.contains(&Row::Haptics));
        assert!(rows(InputMode::Touch, false).contains(&Row::LeftHanded));
        for tab in SettingsTab::ALL {
            assert!(Row::shown(tab, InputMode::Touch, false).len() <= 5, "{tab:?} stays short");
        }
    }

    #[test]
    fn over_a_run_the_same_rows_show_but_for_those_about_other_runs() {
        for mode in [InputMode::Keyboard, InputMode::Touch] {
            let over_run = rows(mode, true);
            let gone: Vec<Row> =
                rows(mode, false).into_iter().filter(|row| !over_run.contains(row)).collect();
            assert_eq!(gone, [Row::Tutorial, Row::Reset]);
        }
    }

    fn settings_app() -> App {
        use bevy::state::app::StatesPlugin;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, emberbound_core::CorePlugin))
            .init_resource::<MenuFocus>()
            .add_message::<MenuPressed>()
            .insert_resource(crate::hearth::light_hearth(&mut Assets::default()))
            .add_plugins(plugin);
        app
    }

    fn press<T: Component + PartialEq>(app: &mut App, wanted: T) {
        let mut items = app.world_mut().query::<(Entity, &T)>();
        let item = items.iter(app.world()).find(|(_, each)| **each == wanted).unwrap().0;
        app.world_mut().resource_mut::<MenuFocus>().0 = Some(item);
        app.world_mut().write_message(MenuPressed { item, step: 1 });
        app.update();
        app.update();
    }

    fn on_show(app: &mut App) -> Vec<Row> {
        let mut rows: Vec<_> = app
            .world_mut()
            .query::<(&MenuItem, &Row)>()
            .iter(app.world())
            .map(|(at, row)| (at.order, *row))
            .collect();
        rows.sort_by_key(|(order, _)| *order);
        rows.into_iter().map(|(_, row)| row).filter(|row| *row != Row::Back).collect()
    }

    #[test]
    fn a_tab_shows_its_own_rows_and_leaving_it_disarms_a_reset() {
        let mut app = settings_app();
        app.insert_state(GameState::Settings);
        app.update();
        app.update();
        assert!(on_show(&mut app).contains(&Row::Language));
        press(&mut app, Row::Reset);
        assert!(app.world().contains_resource::<Armed>());
        press(&mut app, TabButton(SettingsTab::Sound));
        assert!(!app.world().contains_resource::<Armed>());
        assert_eq!(on_show(&mut app), Row::shown(SettingsTab::Sound, InputMode::Keyboard, false));
        let focus = app.world().resource::<MenuFocus>().0.unwrap();
        assert_eq!(
            app.world().get::<TabButton>(focus),
            Some(&TabButton(SettingsTab::Sound)),
            "the tab keeps the focus"
        );
    }

    #[test]
    fn only_a_second_look_at_reset_erases() {
        let mut app = settings_app();
        app.insert_state(GameState::Settings);
        let frame = std::time::Duration::from_millis(100);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(frame));
        app.world_mut().resource_mut::<PlayerProfile>().gold = 70;
        app.update();
        app.update();
        let gold = |app: &App| app.world().resource::<PlayerProfile>().gold;
        let warning = |app: &mut App| {
            app.world_mut().query_filtered::<&Text, With<Notice>>().single(app.world()).unwrap().0.clone()
        };
        for other in [Row::Language, Row::Tutorial] {
            press(&mut app, Row::Reset);
            assert!(app.world().contains_resource::<Armed>());
            assert!(!warning(&mut app).is_empty());
            press(&mut app, other);
            assert!(!app.world().contains_resource::<Armed>(), "{other:?} calls it off");
            assert!(warning(&mut app).is_empty());
        }

        press(&mut app, Row::Reset);
        press(&mut app, Row::Reset);
        assert_eq!(gold(&app), 70, "a double click is one press");
        for _ in 0..5 {
            app.update();
        }
        press(&mut app, Row::Reset);
        assert_eq!(gold(&app), 0);
        assert!(!app.world().contains_resource::<Armed>());
    }

    #[test]
    fn deleting_ones_data_takes_a_second_look_and_says_how_far_it_has_got() {
        use emberbound_domain::ranking::key_of;

        let mut app = settings_app();
        app.insert_resource(SettingsTab::About).insert_state(GameState::Settings);
        let frame = std::time::Duration::from_millis(500);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(frame));
        app.update();
        app.update();
        assert!(!on_show(&mut app).contains(&Row::DeleteData), "this build sends nothing");
        app.insert_resource(CanSendStats);
        press(&mut app, TabButton(SettingsTab::Sound));
        press(&mut app, TabButton(SettingsTab::About));
        assert!(on_show(&mut app).contains(&Row::DeleteData));
        {
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            profile.gold = 70;
            profile.settings.choose_analytics(true);
            profile.shared_stats.begin(3, key_of(1, 1));
        }
        let value = |app: &mut App| {
            let mut values = app.world_mut().query::<(&RowValue, &Text)>();
            values.iter(app.world()).find(|(value, _)| value.0 == Row::DeleteData).unwrap().1.0.clone()
        };
        let asked = |app: &mut App| -> Vec<RankingAsk> {
            app.world_mut().resource_mut::<Messages<RankingAsk>>().drain().collect()
        };
        press(&mut app, Row::DeleteData);
        press(&mut app, Row::Contact);
        press(&mut app, Row::DeleteData);
        assert!(asked(&mut app).is_empty() && !app.world().resource::<PlayerProfile>().data_to_delete());
        assert_eq!(value(&mut app), "");
        press(&mut app, Row::DeleteData);
        assert_eq!(asked(&mut app), [RankingAsk::CatchUp]);
        let profile = app.world().resource::<PlayerProfile>();
        assert!(profile.data_to_delete() && !profile.settings.analytics && profile.gold == 70);
        assert_eq!(value(&mut app), "WHEN ONLINE");
        app.world_mut().resource_mut::<Ranking>().asking = true;
        app.update();
        assert_eq!(value(&mut app), "DELETING...");
        app.world_mut().resource_mut::<Ranking>().asking = false;
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        let keys = profile.shared_stats.to_erase(3).unwrap();
        profile.shared_stats.answered(3, &keys, "erased");
        app.update();
        assert_eq!(value(&mut app), "DELETED");
        // They share again, and stop: that is on the server.
        for share in [true, false] {
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            profile.settings.choose_analytics(share);
            profile.shared_stats.begin(3, key_of(2, 2));
            app.update();
            assert_eq!(value(&mut app), "");
        }
    }

    #[test]
    fn leaving_the_ranking_does_not_read_as_deleting_the_stats() {
        let mut app = settings_app();
        app.insert_resource(CanSendStats);
        app.insert_state(GameState::Settings);
        let key = emberbound_domain::ranking::key_of;
        {
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            profile.shared_stats.begin(3, key(1, 1));
            profile.ranking.leaving.push((3, key(2, 2)));
        }
        app.update();
        app.update();
        press(&mut app, TabButton(SettingsTab::About));
        let mut values = app.world_mut().query::<(&RowValue, &Text)>();
        let (_, text) = values.iter(app.world()).find(|(value, _)| value.0 == Row::DeleteData).unwrap();
        assert_eq!(text.0, "");
    }

    #[test]
    fn a_phone_with_a_game_service_has_a_row_for_it() {
        let mut app = settings_app();
        app.insert_resource(GameAccount { service: Some(Service::GameCenter), ..default() });
        app.insert_state(GameState::Settings);
        app.update();
        app.update();
        let row = Row::GameAccount(Service::GameCenter);
        let rows = on_show(&mut app);
        assert_eq!(rows[rows.len() - 2..], [row, Row::Reset]);
        let value = |app: &mut App| {
            let mut values = app.world_mut().query::<(&RowValue, &Text)>();
            values.iter(app.world()).find(|(value, _)| value.0 == row).unwrap().1.0.clone()
        };
        assert_eq!(value(&mut app), "NOT LINKED");
        let asked = |app: &mut App| -> Vec<AccountAsk> {
            app.world_mut().resource_mut::<Messages<AccountAsk>>().drain().collect()
        };
        press(&mut app, row);
        assert_eq!(asked(&mut app), [AccountAsk::Link]);
        app.world_mut().resource_mut::<PlayerProfile>().settings.game_account = true;
        app.world_mut().resource_mut::<GameAccount>().standing = Standing::Linked;
        app.update();
        assert_eq!(value(&mut app), "LINKED");
        press(&mut app, row);
        assert_eq!(asked(&mut app), [AccountAsk::Unlink]);
    }

    #[test]
    fn a_new_language_keeps_its_row_in_focus() {
        let mut app = settings_app();
        app.insert_state(GameState::Settings);
        app.update();
        app.update();
        press(&mut app, Row::Language);
        app.world_mut().resource_mut::<Language>().0 = Lang::Tr;
        app.update();
        let focus = app.world().resource::<MenuFocus>().0.unwrap();
        assert_eq!(app.world().get::<Row>(focus), Some(&Row::Language));
    }

    #[test]
    fn the_licences_lead_back_to_the_about_tab() {
        let mut app = settings_app();
        app.insert_state(GameState::Licences);
        app.update();
        let go = |app: &mut App, screen| {
            app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
            app.update();
            app.update();
        };
        go(&mut app, GameState::Settings);
        assert!(on_show(&mut app).contains(&Row::Licences));
        go(&mut app, GameState::MainMenu);
        go(&mut app, GameState::Settings);
        assert!(on_show(&mut app).contains(&Row::Language), "opened anew, they start from the first");
    }

    /// Seen without pressing it, and never with a Turkish capital.
    #[test]
    fn the_address_to_write_to_is_written_out() {
        for lang in Lang::ALL {
            assert_eq!(Row::Contact.value(&Profile::default(), lang).as_deref(), Some(privacy::CONTACT));
        }
    }

    #[test]
    fn closing_them_over_a_run_leaves_none_behind_even_as_the_language_changes() {
        let mut app = settings_app();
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
            assert!(rows(mode, false).contains(&Row::Graphics));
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
            assert!(rows(mode, false).contains(&Row::HudSize));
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
        assert_eq!(profile.erased().settings.hud_size, HudSize::Large, "a reset keeps it");
    }

    #[test]
    fn sharing_play_stats_is_shown_to_everyone_off_and_toggles() {
        for mode in [InputMode::Keyboard, InputMode::Touch] {
            assert!(rows(mode, false).contains(&Row::Analytics));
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
        assert!(Row::Tutorial.adjustable());
        for mode in [InputMode::Keyboard, InputMode::Touch] {
            assert!(rows(mode, false).contains(&Row::Tutorial));
        }
        assert!(!profile.erased().tutorial_done, "a fresh start plays it again");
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
        let fresh = profile.erased();
        assert_eq!(fresh.settings, profile.settings);
        assert_eq!(
            fresh,
            Profile { settings: profile.settings, scales: 30, ..Profile::default() },
            "scales may be paid for"
        );
    }
}
