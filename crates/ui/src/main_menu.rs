//! The main menu, over the Hearth, shown with the Simple menu setting (the
//! game otherwise opens into the Hearth camp, `crate::hub`, #424): the logotype over Play and a grid of
//! Forge / Equipment / Records / Settings on the left, the hero silhouetted
//! against the fire with Kivo asleep beside it, and on the right the wallet,
//! the day's missions and the Shop's card. Tapping or clicking the fire puffs
//! sparks. Play opens the hero screen, where the run's loadout is picked and
//! the run begins; Forge opens the Forge (`crate::forge`), Equipment the gear
//! worn into every run (`crate::equipment`), Records the lifetime totals
//! (`crate::records`).

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{
    CatchingUp, ChangeScreen, GameState, Language, MenuInput, PlayerProfile, SpriteId, SpriteLibrary, Today,
    hero_cycle,
};
use emberbound_domain::daily::status_line;
use emberbound_domain::lexicon::{Key, Lang, upper};
use emberbound_domain::missions::Mission;
use emberbound_domain::roster::WeaponId;
use emberbound_pixelart::UiIcon;

use crate::hearth::{HearthBackdrop, HearthFire, backdrop};
use crate::menu::{MenuItem, MenuPressed, MenuRow, tap_hits_item};
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, label, say, say_with, sprite_image, text_shadow, tinted_sprite_image, ui_icon,
};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::MainMenu), spawn_menu)
        .add_systems(
            Update,
            (choose, turn_panel, tell_prize, puff_sparks, breathe).run_if(in_state(GameState::MainMenu)),
        )
        .add_observer(puff_sparks_on_click);
}

/// Sparks puffed by a tap on the fire.
const TAP_SPARKS: usize = 10;

/// What a main-menu button does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    Play,
    Forge,
    Equipment,
    Records,
    Settings,
    Shop,
    Ranking,
}

/// Kivo, asleep by the fire.
#[derive(Component)]
struct Kivo;

fn spawn_menu(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    daily: Res<Today>,
    language: Res<Language>,
    mut next: ResMut<NextState<GameState>>,
    resuming: Option<Res<CatchingUp>>,
) {
    // A run cut short is on its way back: nothing opens before it.
    if resuming.is_some() {
        return;
    }
    // The game opens into the Hearth camp (#424), and every Back to the
    // main menu lands there, unless the Simple menu setting asks for this.
    // A new player is put straight into a first run with the hero and dragon
    // everyone starts with; the camp and its story come after it.
    if !profile.settings.simple_menu {
        next.set(if profile.is_newcomer() { GameState::InRun } else { GameState::Hearth });
        return;
    }
    let lang = language.0;
    let lib = &*library;
    commands.spawn((
        DespawnOnExit(GameState::MainMenu),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(theme::NIGHT),
        children![
            backdrop(&fire, FIRE_DIM),
            // The night deepens towards the left, where the buttons stand,
            // so they read without a box round them.
            (
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                BackgroundGradient::from(LinearGradient::to_right(vec![
                    ColorStop::new(theme::NIGHT.with_alpha(0.92), percent(0)),
                    ColorStop::new(theme::NIGHT.with_alpha(0.6), percent(32)),
                    ColorStop::new(theme::NIGHT.with_alpha(0.0), percent(55)),
                ])),
            ),
            campfire_cast(lib, profile.selected.weapon),
            (
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(6),
                    top: px(0),
                    height: percent(100),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    row_gap: px(TILE_GAP),
                    ..default()
                },
                children![
                    (
                        label(say(lang, Key::GameName), font::LOGO, theme::EMBER),
                        TextShadow { color: theme::FLAME, ..text_shadow(font::LOGO) },
                        Node { margin: UiRect::bottom(px(12)), ..default() },
                    ),
                    (Choice::Play, play_button(0, say(lang, Key::MenuPlay), lib)),
                    (
                        Node { column_gap: px(TILE_GAP), ..default() },
                        children![
                            (Choice::Forge, tile(1, 1, UiIcon::Forge, say(lang, Key::MenuForge), lib)),
                            (
                                Choice::Equipment,
                                tile(2, 1, UiIcon::Equipment, say(lang, Key::MenuEquipment), lib)
                            ),
                        ],
                    ),
                    (
                        Node { column_gap: px(TILE_GAP), ..default() },
                        children![
                            (Choice::Records, tile(3, 2, UiIcon::Records, say(lang, Key::MenuRecords), lib)),
                            (
                                Choice::Settings,
                                tile(4, 2, UiIcon::Settings, say(lang, Key::MenuSettings), lib)
                            ),
                        ],
                    ),
                ],
            ),
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: px(20),
                    right: px(28),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    row_gap: px(12),
                    ..default()
                },
                children![
                    // The wallet: gold, and the Scales the Shop takes.
                    (
                        Node { column_gap: px(10), ..default() },
                        children![
                            chip(None, say_with(lang, Key::GoldAmount, &[&profile.gold]), theme::XP, lib),
                            chip(Some(UiIcon::Scales), profile.scales.to_string(), theme::FROST, lib),
                        ],
                    ),
                    // The day's missions.
                    daily_panel(lib, &profile, &daily, lang),
                    // The day's ranking, with the best of the day.
                    (
                        Choice::Ranking,
                        RankingCard(profile.ranking.prize().is_some()),
                        ranking_card(&profile, &daily, lang, lib)
                    ),
                    // Looks for Scales.
                    (
                        Choice::Shop,
                        side_card(
                            6,
                            UiIcon::Shop,
                            say(lang, Key::MenuShop),
                            say_with(lang, Key::ScalesAmount, &[&profile.scales]),
                            theme::FROST,
                            lib,
                        )
                    ),
                ],
            ),
            (
                Node { position_type: PositionType::Absolute, bottom: px(14), left: px(20), ..default() },
                children![(
                    label("", font::SMALL, theme::MUTED),
                    DeviceText { keyboard: Key::MenuKeys, touch: None },
                )],
            ),
        ],
    ));
}

/// How far the fire behind the main menu is dimmed: it is the screen's
/// picture, but a softer one, so it does not tire the eyes.
const FIRE_DIM: f32 = 0.3;
/// The width of the left column's buttons, and the gap between them.
const COLUMN_WIDTH: f32 = 340.0;
const TILE_GAP: f32 = 10.0;

/// Play: the one big button, with its arrow.
fn play_button(order: u32, caption: String, library: &SpriteLibrary) -> impl Bundle + use<> {
    (
        MenuItem { order, adjustable: false },
        Node {
            width: px(COLUMN_WIDTH),
            padding: UiRect::axes(px(20), px(12)),
            border: px(3).all(),
            border_radius: BorderRadius::all(px(10)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(16),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![
            ui_icon(library, UiIcon::Play, 3.0, theme::EMBER),
            label(caption, font::HEADLINE, theme::EMBER)
        ],
    )
}

/// One of the four smaller buttons under Play, two to a row: an icon
/// beside its name.
fn tile(order: u32, row: u32, icon: UiIcon, caption: String, library: &SpriteLibrary) -> impl Bundle + use<> {
    (
        MenuItem { order, adjustable: false },
        MenuRow(row),
        Node {
            width: px((COLUMN_WIDTH - TILE_GAP) / 2.0),
            padding: UiRect::axes(px(12), px(10)),
            border: px(2).all(),
            border_radius: BorderRadius::all(px(8)),
            align_items: AlignItems::Center,
            column_gap: px(10),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![ui_icon(library, icon, 2.0, theme::MUTED), label(caption, font::SMALL, theme::PARCHMENT)],
    )
}

/// A small rounded count in the top right: the wallet.
fn chip(icon: Option<UiIcon>, words: String, color: Color, library: &SpriteLibrary) -> impl Bundle + use<> {
    let icon = icon.map(|icon| ui_icon(library, icon, 2.0, color));
    (
        Node {
            align_items: AlignItems::Center,
            column_gap: px(6),
            padding: UiRect::axes(px(14), px(6)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(theme::NIGHT.with_alpha(0.7)),
        Children::spawn((SpawnIter(icon.into_iter()), Spawn(label(words, font::BODY, color)))),
    )
}

/// The day's missions, on the right.
#[derive(Component)]
struct DailyPanel(Vec<Mission>, String);

/// The width of the cards on the right.
const SIDE_WIDTH: f32 = 380.0;

fn daily_panel(
    library: &SpriteLibrary,
    profile: &PlayerProfile,
    today: &Today,
    lang: Lang,
) -> impl Bundle + use<> {
    let status = status_line(lang, &profile.daily, today.day, today.seconds_left);
    (
        DailyPanel(profile.daily.missions.clone(), status.clone()),
        Node {
            width: px(SIDE_WIDTH),
            padding: UiRect::axes(px(12), px(8)),
            border: px(2).all(),
            border_radius: BorderRadius::all(px(8)),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            ..default()
        },
        BackgroundColor(theme::NIGHT.with_alpha(0.7)),
        BorderColor::all(theme::PANEL_BORDER),
        children![
            (
                Node { align_items: AlignItems::Center, column_gap: px(8), ..default() },
                children![
                    ui_icon(library, UiIcon::Daily, 1.0, theme::EMBER),
                    label(say(lang, Key::MenuDaily), font::BODY, theme::EMBER),
                ],
            ),
            label(upper(lang, &status), font::SMALL, theme::MUTED),
            crate::missions::rows(&profile.daily.missions, lang, library),
        ],
    )
}

/// Shows the missions anew when they or the line over them change: the menu
/// may stay open past midnight.
fn turn_panel(
    mut commands: Commands,
    panels: Query<(Entity, &DailyPanel)>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    today: Res<Today>,
    language: Res<Language>,
) {
    for (panel, shown) in &panels {
        let status = status_line(language.0, &profile.daily, today.day, today.seconds_left);
        if shown.0 != profile.daily.missions || shown.1 != status {
            commands
                .entity(panel)
                .despawn_related::<Children>()
                .insert(daily_panel(&library, &profile, &today, language.0));
        }
    }
}

/// The day's ranking on the right, and whether it told of a prize that waits.
#[derive(Component)]
struct RankingCard(bool);

/// The player's best of the day, or the prize that waits there.
fn ranking_card(
    profile: &PlayerProfile,
    today: &Today,
    lang: Lang,
    library: &SpriteLibrary,
) -> impl Bundle + use<> {
    let line = match (profile.ranking.prize(), profile.ranking.best_on(today.day)) {
        (Some(prize), _) => say_with(lang, Key::PrizeWaits, &[&prize.gold]),
        (None, Some(best)) => say_with(lang, Key::RankingPoints, &[&best.points]),
        (None, None) => say(lang, Key::RankingNone),
    };
    side_card(5, UiIcon::Records, say(lang, Key::Ranking), line, theme::XP, library)
}

/// Tells of a prize as the server's word of it comes, with the menu open.
fn tell_prize(
    mut commands: Commands,
    cards: Query<(Entity, &RankingCard)>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    today: Res<Today>,
    language: Res<Language>,
) {
    let waits = profile.ranking.prize().is_some();
    for (card, _) in cards.iter().filter(|(_, told)| told.0 != waits) {
        commands
            .entity(card)
            .despawn_related::<Children>()
            .insert((RankingCard(waits), ranking_card(&profile, &today, language.0, &library)));
    }
}

/// The Shop's card on the right: an icon beside a title and a line under it.
fn side_card(
    order: u32,
    icon: UiIcon,
    caption: String,
    line: String,
    color: Color,
    library: &SpriteLibrary,
) -> impl Bundle + use<> {
    (
        MenuItem { order, adjustable: false },
        Node {
            width: px(SIDE_WIDTH),
            padding: UiRect::axes(px(12), px(8)),
            border: px(2).all(),
            border_radius: BorderRadius::all(px(8)),
            align_items: AlignItems::Center,
            column_gap: px(12),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![
            ui_icon(library, icon, 2.0, color),
            (
                Node { flex_direction: FlexDirection::Column, row_gap: px(2), ..default() },
                children![label(caption, font::BODY, color), label(line, font::SMALL, theme::MUTED)],
            ),
        ],
    )
}

/// Tamrin's silhouette on one side of the fire and Kivo curled up on the
/// other.
fn campfire_cast(library: &SpriteLibrary, weapon: WeaponId) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            bottom: percent(1),
            width: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::FlexEnd,
            ..default()
        },
        Pickable::IGNORE,
        children![
            // Backlit by the fire: only her outline shows.
            tinted_sprite_image(library, hero_cycle(weapon, false), 9.0, 4.0, theme::NIGHT),
            (Node { width: percent(16), ..default() },),
            (Kivo, sprite_image(library, SpriteId::CompanionHatchling, 6.0, 0.5)),
        ],
    )
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    choices: Query<&Choice>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    for press in pressed.read() {
        match choices.get(press.item) {
            Ok(Choice::Play) => {
                screens.write(ChangeScreen(GameState::Heroes));
            }
            Ok(Choice::Forge) => {
                screens.write(ChangeScreen(GameState::Forge));
            }
            Ok(Choice::Equipment) => {
                screens.write(ChangeScreen(GameState::Equipment));
            }
            Ok(Choice::Records) => {
                screens.write(ChangeScreen(GameState::Records));
            }
            Ok(Choice::Settings) => {
                screens.write(ChangeScreen(GameState::Settings));
            }
            Ok(Choice::Ranking) => _ = screens.write(ChangeScreen(GameState::Ranking)),
            Ok(Choice::Shop) => {
                screens.write(ChangeScreen(GameState::Shop));
            }
            Err(_) => {}
        }
    }
}

/// A tap that misses the buttons pokes the fire.
fn puff_sparks(
    intent: Res<MenuInput>,
    window: Single<&Window, With<PrimaryWindow>>,
    items: Query<(Entity, &ComputedNode, &UiGlobalTransform), With<MenuItem>>,
    mut fire: ResMut<HearthFire>,
) {
    if let Some(tap) = intent.tap
        && !tap_hits_item(tap, &window, &items)
    {
        fire.burst(TAP_SPARKS);
    }
}

/// So does a click on the fire.
fn puff_sparks_on_click(
    click: On<PointerClick>,
    backdrops: Query<(), With<HearthBackdrop>>,
    fire: Option<ResMut<HearthFire>>,
) {
    if !click.pointer.id.is_touch()
        && backdrops.contains(click.event_target())
        && let Some(mut fire) = fire
    {
        fire.burst(TAP_SPARKS);
    }
}

/// Kivo breathes slowly in its sleep.
fn breathe(time: Res<Time>, mut kivo: Query<&mut UiTransform, With<Kivo>>) {
    let t = time.elapsed_secs();
    for mut transform in &mut kivo {
        transform.scale = Vec2::new(1.0, 1.0 + 0.04 * (t * 1.6).sin());
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    /// The main menu with its menu controls, on a window.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_plugins((crate::menu::plugin, crate::hearth::plugin, plugin));
        // The grid menu shows with the Simple menu setting (#424).
        app.world_mut().resource_mut::<PlayerProfile>().settings.simple_menu = true;
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        app.update();
        app
    }

    /// One frame of `edit`ed input, then a quiet one, and the screens asked for.
    fn input(app: &mut App, edit: impl FnOnce(&mut MenuInput)) -> Vec<ChangeScreen> {
        edit(&mut app.world_mut().resource_mut::<MenuInput>());
        app.update();
        *app.world_mut().resource_mut::<MenuInput>() = MenuInput::default();
        app.update();
        app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
    }

    /// Where the game opens for `profile`.
    fn opens(profile: emberbound_domain::profile::Profile) -> GameState {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_plugins((crate::menu::plugin, crate::hearth::plugin, plugin));
        app.world_mut().resource_mut::<PlayerProfile>().0 = profile;
        app.update();
        app.update();
        *app.world().resource::<State<GameState>>().get()
    }

    #[test]
    fn a_new_player_starts_in_a_run_and_everyone_else_in_the_camp() {
        use emberbound_domain::profile::Profile;
        assert_eq!(opens(Profile::default()), GameState::InRun);
        let left = Profile { tutorial_done: true, ..Profile::default() };
        assert_eq!(opens(left), GameState::Hearth, "left the first run early");
        assert_eq!(opens(Profile::from_text("stats.runs=1\n")), GameState::Hearth);
    }

    #[test]
    fn the_menu_reads_play_forge_equipment_records_settings_and_opens_with_enter() {
        let mut app = app();
        let mut choices = app.world_mut().query::<(&Choice, &MenuItem)>();
        let mut order: Vec<_> =
            choices.iter(app.world()).map(|(choice, item)| (item.order, *choice)).collect();
        order.sort_by_key(|(order, _)| *order);
        assert_eq!(
            order.into_iter().map(|(_, choice)| choice).collect::<Vec<_>>(),
            [
                Choice::Play,
                Choice::Forge,
                Choice::Equipment,
                Choice::Records,
                Choice::Settings,
                Choice::Ranking,
                Choice::Shop,
            ]
        );

        assert!(input(&mut app, |intent| intent.navigate.y = -1).is_empty(), "down moves the focus");
        assert_eq!(input(&mut app, |intent| intent.confirm = true), [ChangeScreen(GameState::Forge)]);
        assert!(input(&mut app, |intent| intent.navigate.x = 1).is_empty(), "along the row of tiles");
        assert_eq!(input(&mut app, |intent| intent.confirm = true), [ChangeScreen(GameState::Equipment)]);
        assert!(input(&mut app, |intent| intent.navigate.y = -1).is_empty());
        assert_eq!(input(&mut app, |intent| intent.confirm = true), [ChangeScreen(GameState::Records)]);
    }
}
