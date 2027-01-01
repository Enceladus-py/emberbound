//! Achievements (#141, #142): the Records screen's second tab, and the
//! toast an unlock shows.
//!
//! The screen lists every achievement the table offers, in its order: the
//! badge (grey while locked), name, what unlocks it, a counter's progress
//! and the reward, under a "12 / 22 unlocked" summary. A hidden one reads
//! "???" until it unlocks. On a phone with a game service (#143), a button
//! beside the summary links the game to the player's account there, and then
//! shows the achievements there. Up/down walks the rows (the list scrolls to
//! keep the one in focus in view), the wheel and a finger's drag scroll it,
//! and the tabs on top switch to the lifetime totals.
//!
//! The toast is small, at the top of the screen and never takes input: one
//! at a time, the rest queued. Unlocks that come as a run ends are listed on
//! the end screen instead.

use std::collections::VecDeque;

use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::events::{PointerDrag, PointerScroll};
use bevy::prelude::*;
use emberbound_core::{
    AccountAsk, AchievementUnlocked, ChangeScreen, GameAccount, GameState, Language, MenuInput,
    PlayerProfile, RunAchievements, RunPhase, SpriteId, SpriteLibrary, Standing, Tuning,
};
use emberbound_domain::achievements::{Achievement, AchievementId, Reward};
use emberbound_domain::game_account::Service;
use emberbound_domain::lexicon::{Key, Lang, achievement_blurb, text, upper};
use emberbound_domain::profile::Profile;

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuFocus, MenuItem, MenuPressed, RowEntry};
use crate::records::{Tab, tabs};
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, label, say, say_with, set_text, text_shadow, tinted_sprite_image, title_beside_back,
};

pub(crate) fn plugin(app: &mut App) {
    app.add_message::<AchievementUnlocked>()
        .init_resource::<RunAchievements>()
        .init_resource::<Toasts>()
        .init_resource::<GameAccount>()
        .add_message::<AccountAsk>()
        .add_systems(OnEnter(GameState::Achievements), spawn_screen)
        .add_systems(
            Update,
            (choose, go_back, scroll_to_focus, caption_account).run_if(in_state(GameState::Achievements)),
        )
        // While something else stands where a toast goes, toasts wait.
        .add_systems(
            Update,
            (
                collect_toasts,
                hide_toasts.run_if(top_taken),
                (reveal_toasts, show_next_toast, animate_toasts).chain().run_if(not(top_taken)),
            )
                .chain(),
        );
}

const LIST_WIDTH: f32 = 680.0;
/// Tall enough for four rows, short enough for the 720 design pixels.
const LIST_HEIGHT: f32 = 330.0;
/// Pixels a wheel's line scrolls.
const LINE_PIXELS: f32 = 40.0;
const BADGE_SCALE: f32 = 4.0;
/// Seconds a toast fades in, stays and fades out.
/// How far down a notice stands: under the boss bar and the Forge's tabs and
/// points, and over the banners (#544).
const TOAST_TOP: f32 = 98.0;
/// The most room a notice takes.
const TOAST_HEIGHT: f32 = 80.0;
// It ends over the banners on the least tall layout, 720 design pixels.
const _: () = assert!(TOAST_TOP + TOAST_HEIGHT < crate::announce::TOP / 100.0 * 720.0);
const TOAST_IN: f32 = 0.25;
const TOAST_HOLD: f32 = 2.6;
const TOAST_OUT: f32 = 0.45;

/// The badge's tint while locked.
const LOCKED: Color = Color::srgb(0.32, 0.3, 0.38);

/// The screen's Back button.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct Back;

/// The scrolling list.
#[derive(Component)]
struct List;

/// The button to the player's account at the phone's game service.
#[derive(Component)]
struct Account;

/// What it says, which follows how the account stands.
#[derive(Component)]
struct AccountCaption;

/// Wide enough for its longest caption, in Turkish.
const ACCOUNT_WIDTH: f32 = 400.0;

fn account_caption(service: Service, standing: Standing) -> Key {
    match standing {
        Standing::NotLinked | Standing::Failed => Key::LinkTo(service),
        Standing::Linking => Key::AccountLinking,
        Standing::Linked => Key::ShowIn(service),
    }
}

/// One achievement's row, for tests and for scrolling to it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Row {
    pub id: AchievementId,
    pub unlocked: bool,
}

/// The "12 / 22 unlocked" line.
#[derive(Component)]
struct Summary;

/// The filled share (`0..=1`) of a counter's progress bar.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct ProgressFill(pub f32);

/// A counter's bar, filled to `fraction`.
fn progress_bar(fraction: f32) -> impl Bundle {
    let fraction = fraction.clamp(0.0, 1.0);
    (
        Node { width: px(220), height: px(12), border: px(2).all(), ..default() },
        BackgroundColor(theme::NIGHT.with_alpha(0.85)),
        BorderColor::all(theme::PANEL_BORDER),
        Pickable::IGNORE,
        children![(
            ProgressFill(fraction),
            Node { width: percent(fraction * 100.0), height: percent(100), ..default() },
            BackgroundColor(theme::XP),
            Pickable::IGNORE,
        )],
    )
}

/// An achievement's name as the player may see it: "???" for a locked
/// secret.
pub(crate) fn name(lang: Lang, achievement: &Achievement, unlocked: bool) -> String {
    if achievement.hidden && !unlocked {
        return say(lang, Key::AchievementSecret);
    }
    say(lang, Key::AchievementName(achievement.id))
}

/// What unlocks it, with the number, minutes, realm or rarity its condition names
/// filled in; a secret until unlocked.
fn blurb(lang: Lang, achievement: &Achievement, unlocked: bool) -> String {
    if achievement.hidden && !unlocked {
        return say(lang, Key::AchievementSecretBlurb);
    }
    upper(lang, &achievement_blurb(lang, achievement))
}

fn spawn_screen(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    account: Res<GameAccount>,
    mut focus: ResMut<MenuFocus>,
) {
    let lang = language.0;
    let table = &tuning.achievements;
    let summary = say_with(lang, Key::AchievementsUnlocked, &[&table.unlocked(&profile), &table.all().len()]);
    let root = commands
        .spawn((
            DespawnOnExit(GameState::Achievements),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(14),
                ..default()
            },
            BackgroundColor(theme::NIGHT),
        ))
        .id();
    let mut active_tab = None;
    commands.entity(root).with_children(|root| {
        root.spawn(backdrop(&fire, MENU_DIM));
        root.spawn((
            label(say(lang, Key::MenuRecords), font::TITLE, theme::EMBER),
            TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
            title_beside_back(),
        ));
        root.spawn(tabs()).with_children(|row| {
            for (order, tab) in Tab::ALL.into_iter().enumerate() {
                let mut button =
                    row.spawn(crate::records::tab_button(tab, Tab::Achievements, order as u32, lang));
                if tab == Tab::Achievements {
                    button.insert(RowEntry);
                    active_tab = Some(button.id());
                }
            }
        });
        root.spawn(Node { align_items: AlignItems::Center, column_gap: px(24), ..default() }).with_children(
            |line| {
                line.spawn((Summary, label(summary, font::BODY, theme::XP)));
                if let Some(service) = account.service {
                    let caption = say(lang, account_caption(service, account.standing));
                    line.spawn((Account, account_button(Tab::ALL.len() as u32, caption)));
                }
            },
        );
        root.spawn((
            List,
            Node {
                width: px(LIST_WIDTH),
                height: px(LIST_HEIGHT),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
        ))
        .observe(scroll_by_wheel)
        .observe(scroll_by_drag)
        .with_children(|list| {
            for (index, achievement) in table.all().iter().enumerate() {
                list.spawn(row(
                    achievement,
                    &profile,
                    &library,
                    Tab::ALL.len() as u32 + 1 + index as u32,
                    lang,
                ));
            }
        });
        root.spawn((Back, crate::menu::back_button(1000, say(lang, Key::Back), &library)));
        root.spawn((
            label("", font::SMALL, theme::MUTED),
            DeviceText { keyboard: Key::MenuKeys, touch: None },
        ));
    });
    // The tab this screen is, rather than the first item.
    focus.0 = active_tab;
}

/// As [`button`](crate::menu::button), low enough for the line it stands in.
fn account_button(order: u32, caption: String) -> impl Bundle {
    (
        MenuItem { order, adjustable: false },
        Node {
            width: px(ACCOUNT_WIDTH),
            padding: UiRect::axes(px(12), px(8)),
            border: px(3).all(),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![(AccountCaption, label(caption, font::SMALL, theme::EMBER))],
    )
}

/// The button's caption follows the account: the service answers in its own time.
fn caption_account(
    account: Res<GameAccount>,
    language: Res<Language>,
    mut captions: Query<&mut Text, With<AccountCaption>>,
) {
    let (Some(service), Ok(mut caption)) = (account.service, captions.single_mut()) else { return };
    set_text(&mut caption, say(language.0, account_caption(service, account.standing)));
}

/// One achievement: badge, name, what unlocks it, a counter's progress,
/// and its reward.
fn row(
    achievement: &Achievement,
    profile: &Profile,
    library: &SpriteLibrary,
    order: u32,
    lang: Lang,
) -> impl Bundle {
    let unlocked = profile.has_achievement(achievement.id);
    let (badge, title) = if unlocked { (Color::WHITE, theme::PARCHMENT) } else { (LOCKED, theme::MUTED) };
    let progress = (!unlocked).then(|| achievement.condition.progress(profile)).flatten();
    let reward = match achievement.reward {
        Some(Reward::Gold(gold)) if !(achievement.hidden && !unlocked) => {
            say_with(lang, Key::AchievementReward, &[&gold])
        }
        Some(Reward::Gear(item)) if !(achievement.hidden && !unlocked) => {
            say_with(lang, Key::AchievementGearReward, &[&text(lang, Key::GearName(item))])
        }
        _ => String::new(),
    };
    let (shown, fraction, counter) = match progress {
        Some((now, target)) => (
            Display::Flex,
            now as f32 / target.max(1) as f32,
            say_with(lang, Key::AchievementProgress, &[&now, &target]),
        ),
        None => (Display::None, 0.0, String::new()),
    };
    (
        Row { id: achievement.id, unlocked },
        MenuItem { order, adjustable: false },
        Node {
            width: percent(100),
            flex_shrink: 0.0,
            padding: UiRect::axes(px(12), px(8)),
            border: px(3).all(),
            column_gap: px(14),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![
            tinted_sprite_image(library, SpriteId::Badge, BADGE_SCALE, 1.0, badge),
            (
                Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, row_gap: px(4), ..default() },
                Pickable::IGNORE,
                children![
                    label(name(lang, achievement, unlocked), font::BODY, title),
                    label(blurb(lang, achievement, unlocked), font::SMALL, theme::MUTED),
                    (
                        Node {
                            display: shown,
                            column_gap: px(10),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        Pickable::IGNORE,
                        children![progress_bar(fraction), label(counter, font::SMALL, theme::PARCHMENT),],
                    ),
                ],
            ),
            label(reward, font::SMALL, theme::XP),
        ],
    )
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    tabs: Query<&Tab>,
    back: Query<(), With<Back>>,
    to_account: Query<(), With<Account>>,
    account: Res<GameAccount>,
    mut asks: MessageWriter<AccountAsk>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    for press in pressed.read() {
        if to_account.contains(press.item) {
            let linked = account.standing == Standing::Linked;
            asks.write(if linked { AccountAsk::Show } else { AccountAsk::Link });
        }
        if back.contains(press.item) || tabs.get(press.item) == Ok(&Tab::Stats) {
            let screen = if back.contains(press.item) { GameState::MainMenu } else { GameState::Records };
            screens.write(ChangeScreen(screen));
        }
    }
}

fn go_back(intent: Res<MenuInput>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

/// The list follows the row in focus, whenever focus moves (after the
/// menu's navigation, in whichever order the two run). A row a mouse
/// hovers is already in view, so the wheel's scroll stays.
fn scroll_to_focus(
    focus: Res<MenuFocus>,
    rows: Query<(&ComputedNode, &UiGlobalTransform), With<Row>>,
    mut list: Query<(&ComputedNode, &UiGlobalTransform, &mut ScrollPosition), With<List>>,
) {
    if !focus.is_changed() {
        return;
    }
    let Some((row, row_at)) = focus.0.and_then(|entity| rows.get(entity).ok()) else { return };
    let Ok((view, view_at, mut scroll)) = list.single_mut() else { return };
    // Layout is in physical pixels; the scroll offset in logical ones.
    let scale = view.inverse_scale_factor();
    let top = (row_at.translation.y - row.size().y / 2.0) - (view_at.translation.y - view.size().y / 2.0);
    let bottom = top + row.size().y;
    if top < 0.0 {
        scroll.0.y += top * scale;
    } else if bottom > view.size().y {
        scroll.0.y += (bottom - view.size().y) * scale;
    }
    scroll.0.y = scroll.0.y.max(0.0);
}

/// Moves the list by `by` design pixels, no further than its ends. The
/// layout clamps only what it draws: a position left past the last row would
/// have to be scrolled all the way back before the list moved again.
fn scroll_list(view: &ComputedNode, scroll: &mut ScrollPosition, by: f32) {
    let end = (view.content_size().y - view.size().y).max(0.0) * view.inverse_scale_factor();
    scroll.0.y = (scroll.0.y + by).clamp(0.0, end);
}

fn scroll_by_wheel(
    wheel: On<PointerScroll>,
    ui_scale: Res<UiScale>,
    mut list: Query<(&ComputedNode, &mut ScrollPosition), With<List>>,
) {
    let Ok((view, mut scroll)) = list.single_mut() else { return };
    let lines = match wheel.unit {
        MouseScrollUnit::Line => wheel.y * LINE_PIXELS,
        MouseScrollUnit::Pixel => wheel.y / ui_scale.0,
    };
    scroll_list(view, &mut scroll, -lines);
}

/// A row stays under the finger: drags come in window pixels, and the list
/// scrolls in design ones.
fn scroll_by_drag(
    drag: On<PointerDrag>,
    ui_scale: Res<UiScale>,
    mut list: Query<(&ComputedNode, &mut ScrollPosition), With<List>>,
) {
    if let Ok((view, mut scroll)) = list.single_mut() {
        scroll_list(view, &mut scroll, -drag.delta.y / ui_scale.0);
    }
}

/// Unlocks waiting for the toast on screen to go.
#[derive(Resource, Default)]
struct Toasts(VecDeque<AchievementId>);

/// The toast on screen and how long it has been there.
#[derive(Component)]
pub(crate) struct Toast {
    age: f32,
}

fn collect_toasts(mut unlocked: MessageReader<AchievementUnlocked>, mut toasts: ResMut<Toasts>) {
    toasts.0.extend(unlocked.read().filter(|unlock| !unlock.at_run_end).map(|unlock| unlock.id));
}

fn show_next_toast(
    mut commands: Commands,
    mut toasts: ResMut<Toasts>,
    shown: Query<(), With<Toast>>,
    tuning: Res<Tuning>,
    library: Option<Res<SpriteLibrary>>,
    language: Res<Language>,
) {
    if !shown.is_empty() {
        return;
    }
    let Some(id) = toasts.0.pop_front() else { return };
    let Some(achievement) = tuning.achievements.get(id) else { return };
    let lang = language.0;
    let mut toast = commands.spawn((
        Toast { age: 0.0 },
        GlobalZIndex(theme::z::TOAST),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            top: px(TOAST_TOP),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        UiTransform::IDENTITY,
    ));
    toast.with_children(|top| {
        top.spawn((
            Node {
                padding: UiRect::axes(px(16), px(8)),
                border: px(3).all(),
                column_gap: px(12),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(theme::PANEL.with_alpha(0.92)),
            BorderColor::all(theme::EMBER),
            Pickable::IGNORE,
        ))
        .with_children(|panel| {
            if let Some(library) = &library {
                panel.spawn(tinted_sprite_image(library, SpriteId::Badge, 3.0, 1.0, Color::WHITE));
            }
            panel.spawn((
                Node { flex_direction: FlexDirection::Column, row_gap: px(2), ..default() },
                Pickable::IGNORE,
                children![
                    label(say(lang, Key::AchievementUnlocked), font::SMALL, theme::EMBER),
                    label(name(lang, achievement, true), font::BODY, theme::PARCHMENT),
                ],
            ));
        });
    });
}

/// A board that stands where a toast goes: toasts wait while it is shown.
#[derive(Component)]
pub(crate) struct TopBoard;

/// Whether kut on offer, whose title is where a toast goes, or a
/// [`TopBoard`] take the toasts' place.
fn top_taken(phase: Option<Res<State<RunPhase>>>, boards: Query<&Visibility, With<TopBoard>>) -> bool {
    phase.is_some_and(|phase| *phase.get() == RunPhase::ChoosingBoon)
        || boards.iter().any(|board| *board != Visibility::Hidden)
}

/// Hides the toast on screen; its time stands still meanwhile.
fn hide_toasts(mut toasts: Query<&mut Visibility, With<Toast>>) {
    for mut visibility in &mut toasts {
        visibility.set_if_neq(Visibility::Hidden);
    }
}

/// Shows it again.
fn reveal_toasts(mut toasts: Query<&mut Visibility, With<Toast>>) {
    for mut visibility in &mut toasts {
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// Slides the toast in from the top, holds it and slides it away.
fn animate_toasts(
    time: Res<Time>,
    mut commands: Commands,
    mut toasts: Query<(Entity, &mut Toast, &mut UiTransform)>,
) {
    for (entity, mut toast, mut transform) in &mut toasts {
        toast.age += time.delta_secs();
        let total = TOAST_IN + TOAST_HOLD + TOAST_OUT;
        if toast.age >= total {
            commands.entity(entity).despawn();
            continue;
        }
        let shown =
            (toast.age / TOAST_IN).clamp(0.0, 1.0).min(((total - toast.age) / TOAST_OUT).clamp(0.0, 1.0));
        transform.translation.y = px(-(TOAST_TOP + TOAST_HEIGHT) * (1.0 - shown));
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    fn app(edit: impl FnOnce(&mut Profile)) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_plugins((crate::menu::plugin, crate::hearth::plugin, crate::records::plugin, plugin));
        app.world_mut().spawn((Window::default(), bevy::window::PrimaryWindow));
        edit(&mut app.world_mut().resource_mut::<PlayerProfile>());
        app.update();
        app
    }

    fn open(app: &mut App) {
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Achievements);
        app.update();
    }

    fn rows(app: &mut App) -> Vec<Row> {
        let mut query = app.world_mut().query::<(&Row, &MenuItem)>();
        let mut rows: Vec<_> = query.iter(app.world()).map(|(row, item)| (item.order, *row)).collect();
        rows.sort_by_key(|(order, _)| *order);
        rows.into_iter().map(|(_, row)| row).collect()
    }

    fn texts(app: &mut App) -> Vec<String> {
        let mut query = app.world_mut().query::<&Text>();
        query.iter(app.world()).map(|text| text.0.clone()).collect()
    }

    fn screens(app: &mut App) -> Vec<ChangeScreen> {
        app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
    }

    #[test]
    fn a_fresh_profile_sees_every_achievement_locked_with_no_progress() {
        let mut app = app(|_| {});
        open(&mut app);
        let table = app.world().resource::<Tuning>().achievements.clone();
        let rows = rows(&mut app);
        assert_eq!(
            rows.iter().map(|row| row.id).collect::<Vec<_>>(),
            table.all().iter().map(|a| a.id).collect::<Vec<_>>()
        );
        assert!(rows.iter().all(|row| !row.unlocked));
        let texts = texts(&mut app);
        assert!(texts.contains(&format!("0 / {} UNLOCKED", table.all().len())), "{texts:?}");
        assert!(texts.contains(&"0 / 1000".to_owned()), "Monster Bane's counter: {texts:?}");
        assert!(texts.contains(&"SLAY 1000 MONSTERS".to_owned()), "{texts:?}");
        assert!(texts.contains(&"???".to_owned()), "a secret stays secret: {texts:?}");
        assert!(!texts.contains(&"UNTOUCHABLE".to_owned()), "{texts:?}");
        assert!(texts.contains(&"WIN A RUN IN BUZKAR".to_owned()), "the realm's name: {texts:?}");
    }

    #[test]
    fn the_screen_shows_unlocks_and_progress() {
        let mut app = app(|profile| {
            profile.stats.kills = 734;
            profile.unlock_achievement(AchievementId::FirstSteps, 1);
            profile.unlock_achievement(AchievementId::Untouchable, 4);
        });
        open(&mut app);
        let rows = rows(&mut app);
        let unlocked: Vec<_> = rows.iter().filter(|row| row.unlocked).map(|row| row.id).collect();
        assert_eq!(unlocked, [AchievementId::FirstSteps, AchievementId::Untouchable]);
        let texts = texts(&mut app);
        assert!(
            texts.iter().any(|text| text.starts_with("2 / ") && text.ends_with(" UNLOCKED")),
            "{texts:?}"
        );
        assert!(texts.contains(&"734 / 1000".to_owned()), "{texts:?}");
        let fills: Vec<f32> =
            app.world_mut().query::<&ProgressFill>().iter(app.world()).map(|fill| fill.0).collect();
        assert!(fills.contains(&0.734), "{fills:?}");
        assert!(texts.contains(&"UNTOUCHABLE".to_owned()), "an unlocked secret shows: {texts:?}");
        assert!(texts.contains(&"+¤500".to_owned()), "its reward: {texts:?}");
    }

    #[test]
    fn the_account_is_offered_only_where_there_is_a_service_and_shows_once_linked() {
        fn button(app: &mut App) -> Option<Entity> {
            app.world_mut().query_filtered::<Entity, With<Account>>().single(app.world()).ok()
        }
        fn press(app: &mut App) -> Vec<AccountAsk> {
            let item = button(app).unwrap();
            app.world_mut().write_message(MenuPressed { item, step: 1 });
            app.update();
            app.world_mut().resource_mut::<Messages<AccountAsk>>().drain().collect()
        }
        let mut app = app(|_| {});
        open(&mut app);
        assert_eq!(button(&mut app), None, "neither the web nor a computer has one");

        let mut app = self::app(|_| {});
        app.insert_resource(GameAccount { service: Some(Service::PlayGames), ..default() });
        open(&mut app);
        assert!(texts(&mut app).contains(&"LINK GOOGLE PLAY GAMES".to_owned()));
        assert_eq!(press(&mut app), [AccountAsk::Link]);
        for (standing, caption) in
            [(Standing::Linking, "LINKING..."), (Standing::Linked, "SHOW IN GOOGLE PLAY GAMES")]
        {
            app.world_mut().resource_mut::<GameAccount>().standing = standing;
            app.update();
            assert!(texts(&mut app).contains(&caption.to_owned()), "{caption}");
        }
        assert_eq!(press(&mut app), [AccountAsk::Show]);
    }

    /// On a phone (design pixels drawn at half size) the list moves as far as
    /// the finger, stops at its ends, and turns round at once there.
    #[test]
    fn the_list_follows_the_finger_and_stops_at_its_ends() {
        use bevy::camera::NormalizedRenderTarget;
        use bevy::picking::pointer::{Location, PointerButton, PointerId};

        let mut app = app(|_| {});
        open(&mut app);
        app.insert_resource(UiScale(0.5));
        let list = app.world_mut().query_filtered::<Entity, With<List>>().single(app.world()).unwrap();
        // 330 design pixels of a list 1330 long, at half size.
        app.world_mut().entity_mut(list).insert(ComputedNode {
            size: Vec2::new(340.0, 165.0),
            content_size: Vec2::new(340.0, 665.0),
            inverse_scale_factor: 2.0,
            ..ComputedNode::DEFAULT
        });
        let mut drag = |up: f32| {
            let location = Location {
                target: NormalizedRenderTarget::None { width: 844, height: 390 },
                position: Vec2::ZERO,
            };
            app.world_mut().trigger(PointerDrag {
                entity: list,
                pointer: Pointer::new(PointerId::Touch(1), location),
                button: PointerButton::Primary,
                distance: Vec2::new(0.0, -up),
                delta: Vec2::new(0.0, -up),
            });
            app.world().get::<ScrollPosition>(list).unwrap().0.y
        };
        assert_eq!(drag(100.0), 200.0, "100 pixels of the screen are 200 of the design");
        assert_eq!(drag(5_000.0), 1_000.0, "the last row at the bottom");
        assert_eq!(drag(-50.0), 900.0, "and back up at once");
        assert_eq!(drag(-5_000.0), 0.0);
    }

    #[test]
    fn the_stats_tab_and_back_leave_the_screen() {
        let mut app = app(|_| {});
        open(&mut app);
        let focus = app.world().resource::<MenuFocus>().0;
        let tab = app
            .world_mut()
            .query::<(Entity, &Tab)>()
            .iter(app.world())
            .find(|(_, tab)| **tab == Tab::Achievements)
            .map(|(entity, _)| entity);
        assert_eq!(focus, tab, "the screen's own tab is in focus");
        let stats = app
            .world_mut()
            .query::<(Entity, &Tab)>()
            .iter(app.world())
            .find(|(_, tab)| **tab == Tab::Stats)
            .unwrap()
            .0;
        app.world_mut().write_message(MenuPressed { item: stats, step: 1 });
        app.update();
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::Records)]);
        let back = app.world_mut().query_filtered::<Entity, With<Back>>().single(app.world()).unwrap();
        app.world_mut().write_message(MenuPressed { item: back, step: 1 });
        app.update();
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::MainMenu)]);
    }

    #[test]
    fn an_unlock_shows_a_toast_but_a_run_end_unlock_does_not() {
        let mut app = app(|_| {});
        app.world_mut().write_message(AchievementUnlocked { id: AchievementId::Cleaver, at_run_end: true });
        app.update();
        app.update();
        assert!(
            app.world_mut().query::<&Toast>().iter(app.world()).next().is_none(),
            "listed at the end instead"
        );
        app.world_mut().write_message(AchievementUnlocked { id: AchievementId::Blazing, at_run_end: false });
        app.world_mut().write_message(AchievementUnlocked { id: AchievementId::Cleaver, at_run_end: false });
        app.update();
        app.update();
        assert_eq!(app.world_mut().query::<&Toast>().iter(app.world()).count(), 1, "one at a time");
        let shown = texts(&mut app);
        assert!(shown.contains(&"ACHIEVEMENT UNLOCKED".to_owned()), "{shown:?}");
        assert!(shown.contains(&"BLAZING".to_owned()), "{shown:?}");
        assert!(!shown.contains(&"CLEAVER".to_owned()), "queued: {shown:?}");
        // The first goes, and the queued one follows.
        let frame = std::time::Duration::from_millis(200);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(frame));
        let lasts = TOAST_IN + TOAST_HOLD + TOAST_OUT;
        for _ in 0..((lasts + 1.0) / frame.as_secs_f32()) as usize {
            app.update();
        }
        let shown = texts(&mut app);
        assert!(shown.contains(&"CLEAVER".to_owned()), "{shown:?}");
        assert!(!shown.contains(&"BLAZING".to_owned()), "{shown:?}");
    }

    /// Regression (#578): a toast covered the "Level up" title.
    #[test]
    fn toasts_wait_while_kut_are_on_offer() {
        fn phase(app: &mut App, phase: RunPhase) {
            app.world_mut().resource_mut::<NextState<RunPhase>>().set(phase);
            app.update();
        }
        fn toasts(app: &mut App) -> Vec<(f32, Visibility)> {
            let mut toasts = app.world_mut().query::<(&Toast, &Visibility)>();
            toasts.iter(app.world()).map(|(toast, &visibility)| (toast.age, visibility)).collect()
        }
        let mut app = app(|_| {});
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::InRun);
        app.update();
        phase(&mut app, RunPhase::ChoosingBoon);
        app.world_mut().write_message(AchievementUnlocked { id: AchievementId::Blazing, at_run_end: false });
        app.update();
        app.update();
        assert_eq!(toasts(&mut app), [], "waits for the pick");
        let frame = std::time::Duration::from_millis(200);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(frame));
        phase(&mut app, RunPhase::Fighting);
        app.update();
        let shown = toasts(&mut app);
        assert!(matches!(shown[..], [(_, Visibility::Inherited)]), "{shown:?}");
        phase(&mut app, RunPhase::ChoosingBoon);
        let hidden = toasts(&mut app);
        for _ in 0..50 {
            app.update();
        }
        assert!(matches!(hidden[..], [(_, Visibility::Hidden)]), "{hidden:?}");
        assert_eq!(toasts(&mut app), hidden, "its time stands still");
        phase(&mut app, RunPhase::Fighting);
        let back = toasts(&mut app);
        assert!(matches!(back[..], [(_, Visibility::Inherited)]), "{back:?}");
        // So it is under a board that stands there, until that is gone.
        let board = app.world_mut().spawn((TopBoard, Visibility::Inherited)).id();
        app.update();
        let under = toasts(&mut app);
        assert!(matches!(under[..], [(_, Visibility::Hidden)]), "{under:?}");
        app.update();
        assert_eq!(toasts(&mut app), under, "its time stands still");
        *app.world_mut().get_mut::<Visibility>(board).unwrap() = Visibility::Hidden;
        app.update();
        let back = toasts(&mut app);
        assert!(matches!(back[..], [(_, Visibility::Inherited)]), "{back:?}");
    }
}
