//! The scrolls (#548), opened by talking to the storyteller in camp: a tab
//! for each realm, the realm's scrolls as numbered tiles, and beside them the
//! page of the one picked. A scroll not found yet is a dim tile. Back, or the
//! back input, returns to the camp.

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, GameState, Language, MenuInput, PlayerProfile, RunScrolls, SpriteLibrary,
};
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::profile::RealmId;
use emberbound_domain::scrolls::{PER_REALM, ScrollId};

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuFocus, MenuItem, MenuPressed, MenuRow, RowEntry, back_button};
use crate::theme::{self, font};
use crate::widgets::{DeviceText, label, panel, say, say_with, text_shadow, title_beside_back};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<RunScrolls>()
        .init_resource::<Reading>()
        .add_systems(OnEnter(GameState::Scrolls), (open, spawn_screen).chain())
        .add_systems(Update, (choose, fill_board, go_back).chain().run_if(in_state(GameState::Scrolls)));
}

/// Tiles side by side in the grid.
const ACROSS: u8 = 6;
const TILE: f32 = 58.0;
const TAB_WIDTH: f32 = 196.0;
const PAGE_WIDTH: f32 = 680.0;
const PAGE_HEIGHT: f32 = 440.0;
/// The ink a page is written in, and its paler second hand.
const INK: Color = Color::srgb_u8(0x3a, 0x24, 0x22);
const FADED_INK: Color = Color::srgb_u8(0x7c, 0x5a, 0x48);

/// The realm shown and the scroll open; `None` before one of it is found.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Reading {
    realm: RealmId,
    scroll: Option<ScrollId>,
}

impl Reading {
    /// `realm`, open at the scroll found last.
    fn latest(realm: RealmId, profile: &PlayerProfile) -> Reading {
        let last = profile.scrolls.found(realm).checked_sub(1);
        Reading { realm, scroll: last.map(|number| ScrollId { realm, number }) }
    }
}

#[derive(Component)]
struct Back;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct RealmTab(RealmId);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct Tile(ScrollId);

/// Holds the grid and the page, filled anew whenever [`Reading`] changes.
#[derive(Component)]
struct Board;

fn open(profile: Res<PlayerProfile>, mut reading: ResMut<Reading>) {
    *reading = Reading::latest(profile.selected.realm, &profile);
}

fn spawn_screen(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    language: Res<Language>,
    reading: Res<Reading>,
    mut focus: ResMut<MenuFocus>,
) {
    let lang = language.0;
    let mut active = None;
    commands
        .spawn((
            DespawnOnExit(GameState::Scrolls),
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
        .with_children(|root| {
            root.spawn(backdrop(&fire, MENU_DIM));
            root.spawn((
                label(say(lang, Key::MenuScrolls), font::TITLE, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
                title_beside_back(),
            ));
            root.spawn(Node { column_gap: px(8), margin: UiRect::top(px(48)), ..default() }).with_children(
                |row| {
                    for (order, &realm) in RealmId::ALL.iter().enumerate() {
                        let mut tab = row.spawn((
                            RealmTab(realm),
                            MenuRow(0),
                            MenuItem { order: order as u32, adjustable: false },
                            Node {
                                width: px(TAB_WIDTH),
                                padding: UiRect::axes(px(8), px(10)),
                                border: px(3).all(),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(theme::PANEL),
                            BorderColor::all(theme::PANEL_BORDER),
                            children![(
                                label(say(lang, Key::Realm(realm)), font::BODY, theme::PARCHMENT),
                                TextLayout::justify(Justify::Center),
                            )],
                        ));
                        if realm == reading.realm {
                            tab.insert(RowEntry);
                            active = Some(tab.id());
                        }
                    }
                },
            );
            root.spawn((Board, Node { column_gap: px(20), align_items: AlignItems::Start, ..default() }));
            root.spawn((Back, back_button(1000, say(lang, Key::Back), &library)));
            root.spawn((
                label("", font::SMALL, theme::MUTED),
                DeviceText { keyboard: Key::MenuKeys, touch: None },
            ));
        });
    focus.0 = active;
}

/// Lays out the realm shown: its tiles, and the page open.
fn fill_board(
    mut commands: Commands,
    reading: Res<Reading>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    boards: Query<(Entity, Ref<Board>)>,
    tabs: Query<(&RealmTab, &Children)>,
    tiles: Query<(&Tile, &Children)>,
    mut colors: Query<&mut TextColor>,
    mut laid_out: Local<Option<RealmId>>,
    pages: Query<Entity, With<PageOf>>,
) {
    let Ok((board, marker)) = boards.single() else { return };
    if !(marker.is_added() || reading.is_changed()) {
        return;
    }
    let lang = language.0;
    for (tab, children) in &tabs {
        let color = if tab.0 == reading.realm { theme::EMBER } else { theme::PARCHMENT };
        for &child in children {
            if let Ok(mut text) = colors.get_mut(child) {
                text.0 = color;
            }
        }
    }
    if marker.is_added() || *laid_out != Some(reading.realm) {
        *laid_out = Some(reading.realm);
        commands.entity(board).despawn_related::<Children>();
        let found = profile.scrolls.found(reading.realm);
        commands.entity(board).with_children(|board| {
            board.spawn(panel(column(12.0))).with_children(|side| {
                side.spawn(label(
                    say_with(lang, Key::ScrollsFound, &[&found, &PER_REALM]),
                    font::BODY,
                    theme::XP,
                ));
                for first in (0..PER_REALM).step_by(usize::from(ACROSS)) {
                    side.spawn(Node { column_gap: px(8), ..default() }).with_children(|row| {
                        for number in first..(first + ACROSS).min(PER_REALM) {
                            let scroll = ScrollId { realm: reading.realm, number };
                            row.spawn(tile(scroll, number < found, reading.scroll == Some(scroll)));
                        }
                    });
                }
            });
        });
    } else {
        for (tile, children) in &tiles {
            for &child in children {
                if let Ok(mut text) = colors.get_mut(child) {
                    text.0 = ink(profile.scrolls.has(tile.0), reading.scroll == Some(tile.0));
                }
            }
        }
        for page in &pages {
            commands.entity(page).despawn();
        }
    }
    commands.spawn((page(*reading, lang), ChildOf(board)));
}

fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        padding: px(14).all(),
        row_gap: px(gap),
        ..default()
    }
}

/// A tile's number: bright once found, golden while its page is open.
fn ink(found: bool, open: bool) -> Color {
    match (found, open) {
        (_, true) => theme::XP,
        (true, false) => theme::PARCHMENT,
        (false, false) => theme::PANEL_BORDER,
    }
}

fn tile(scroll: ScrollId, found: bool, open: bool) -> impl Bundle {
    (
        Tile(scroll),
        MenuRow(1 + u32::from(scroll.number / ACROSS)),
        MenuItem { order: 10 + u32::from(scroll.number), adjustable: false },
        Node {
            width: px(TILE),
            height: px(TILE),
            border: px(3).all(),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![label((scroll.number + 1).to_string(), font::BODY, ink(found, open))],
    )
}

/// The page beside the grid, for tests and for turning it.
#[derive(Component)]
struct PageOf;

/// The scroll open, on parchment: its title, then its words. Before any of
/// the realm is found, how to find one.
fn page(reading: Reading, lang: Lang) -> impl Bundle {
    let (title, text, color) = match reading.scroll {
        Some(scroll) => (say(lang, Key::ScrollTitle(scroll)), say(lang, Key::ScrollText(scroll)), INK),
        None => (say(lang, Key::ScrollMissing), say(lang, Key::ScrollsNone), FADED_INK),
    };
    (
        PageOf,
        Node {
            width: px(PAGE_WIDTH),
            min_height: px(PAGE_HEIGHT),
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(32), px(24)),
            border: px(4).all(),
            row_gap: px(16),
            ..default()
        },
        BackgroundColor(theme::PARCHMENT),
        BorderColor::all(FADED_INK),
        Pickable::IGNORE,
        children![
            (
                Text::new(title),
                theme::text_font(font::TITLE),
                TextColor(theme::FLAME.mix(&INK, 0.35)),
                Pickable::IGNORE
            ),
            (
                Text::new(text),
                theme::text_font(font::BODY),
                TextColor(color),
                bevy::text::LineHeight::RelativeToFont(1.35),
                Pickable::IGNORE
            ),
        ],
    )
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    back: Query<(), With<Back>>,
    tabs: Query<&RealmTab>,
    tiles: Query<&Tile>,
    profile: Res<PlayerProfile>,
    mut reading: ResMut<Reading>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    for press in pressed.read() {
        if back.contains(press.item) {
            screens.write(ChangeScreen(GameState::MainMenu));
        } else if let Ok(tab) = tabs.get(press.item) {
            reading.set_if_neq(Reading::latest(tab.0, &profile));
        } else if let Ok(tile) = tiles.get(press.item)
            && profile.scrolls.has(tile.0)
        {
            reading.set_if_neq(Reading { realm: tile.0.realm, scroll: Some(tile.0) });
        }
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
    use emberbound_domain::lexicon::{text, upper};

    use super::*;

    fn app(found: u8) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<MenuFocus>()
            .add_message::<MenuPressed>()
            .add_plugins((crate::hearth::plugin, plugin));
        for _ in 0..found {
            app.world_mut().resource_mut::<PlayerProfile>().scrolls.find(RealmId::Emberwood);
        }
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Scrolls);
        app.update();
        app.update();
        app
    }

    fn shows(app: &mut App, key: Key) -> bool {
        let line = upper(Lang::En, text(Lang::En, key));
        app.world_mut().query::<&Text>().iter(app.world()).any(|text| text.0 == line)
    }

    fn press(app: &mut App, item: Entity) {
        app.world_mut().write_message(MenuPressed { item, step: 1 });
        app.update();
        app.update();
    }

    fn scroll(number: u8) -> ScrollId {
        ScrollId { realm: RealmId::Emberwood, number }
    }

    fn tile_of(app: &mut App, number: u8) -> Entity {
        let mut tiles = app.world_mut().query::<(Entity, &Tile)>();
        tiles.iter(app.world()).find(|(_, tile)| tile.0 == scroll(number)).unwrap().0
    }

    #[test]
    fn the_last_scroll_found_is_open_and_only_found_ones_can_be_read() {
        let mut app = app(3);
        assert!(shows(&mut app, Key::ScrollText(scroll(2))));
        let first = tile_of(&mut app, 0);
        press(&mut app, first);
        assert!(shows(&mut app, Key::ScrollText(scroll(0))));
        assert!(!shows(&mut app, Key::ScrollText(scroll(2))), "one page at a time");
        let missing = tile_of(&mut app, 3);
        press(&mut app, missing);
        assert!(!shows(&mut app, Key::ScrollText(scroll(3))), "not found yet");
    }

    #[test]
    fn a_realm_without_a_scroll_says_how_to_find_one() {
        let mut app = app(3);
        let mut tabs = app.world_mut().query::<(Entity, &RealmTab)>();
        let marsh = tabs.iter(app.world()).find(|(_, tab)| tab.0 == RealmId::Marsh).unwrap().0;
        press(&mut app, marsh);
        assert!(shows(&mut app, Key::ScrollsNone));
        assert_eq!(app.world_mut().query::<&Tile>().iter(app.world()).count(), usize::from(PER_REALM));
    }
}
