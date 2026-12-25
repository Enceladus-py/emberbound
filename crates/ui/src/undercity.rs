//! The undercity (#549), down the stairs in camp: a hall for each realm, its
//! foes in stone on their plinths. One not beaten yet stands under a cloth.
//! Picking a statue reads its plaque: who it was, and how many were slain.
//! Back, or the back input, returns to the camp.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use emberbound_core::{
    ChangeScreen, GameState, Language, MenuInput, PlayerProfile, SpriteId, SpriteLibrary, Tuning, foe_sprite,
};
use emberbound_domain::bestiary::Foe;
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::profile::RealmId;
use emberbound_domain::undercity::{beaten, hall};

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{FocusRing, MenuFocus, MenuItem, MenuPressed, MenuRow, RowEntry, back_button};
use crate::theme::{self, font};
use crate::widgets::{DeviceText, label, panel, say, say_with, sprite_image, text_shadow, title_beside_back};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Visit>()
        .init_resource::<Statues>()
        .add_systems(OnEnter(GameState::Undercity), (carve, open, spawn_screen).chain())
        .add_systems(Update, (choose, fill_hall, go_back).chain().run_if(in_state(GameState::Undercity)));
}

/// Plinths side by side.
const ACROSS: usize = 6;
const PLACE: Vec2 = Vec2::new(104.0, 212.0);
/// The room a statue has over its plinth, and the most a small foe is
/// magnified to fill it.
const STATUE: Vec2 = Vec2::new(100.0, 128.0);
const LARGEST: f32 = 4.0;
const PIXEL: f32 = 3.0;
const TAB_WIDTH: f32 = 196.0;
const PLAQUE_WIDTH: f32 = 420.0;
const PLAQUE_HEIGHT: f32 = 440.0;
const LAMP_FPS: f32 = 7.0;

/// The hall walked, and the foe whose plaque is read.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Visit {
    realm: RealmId,
    foe: Option<Foe>,
}

impl Visit {
    /// `realm`'s hall, at the statue raised furthest in.
    fn to(realm: RealmId, tuning: &Tuning, profile: &PlayerProfile) -> Visit {
        let foes = hall(&tuning.realms, realm);
        let last = foes.iter().rev().find(|&&foe| profile.slain.count(foe) > 0);
        Visit { realm, foe: last.or(foes.first()).copied() }
    }
}

/// Every foe carved in stone: its picture and size, made on the first visit.
#[derive(Resource, Debug, Default)]
struct Statues(HashMap<Foe, (Handle<Image>, Vec2)>);

#[derive(Component)]
struct Back;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct RealmTab(RealmId);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct Plinth(Foe);

/// Holds the hall and the plaque, filled anew whenever [`Visit`] changes.
#[derive(Component)]
struct Board;

/// The plaque beside the hall.
#[derive(Component)]
struct Plaque;

/// `pixels` in grey stone, a little of the light kept from each colour.
fn stone(pixels: &[u8]) -> Vec<u8> {
    pixels
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|&[r, g, b, a]| {
            let light = (u32::from(r) * 30 + u32::from(g) * 59 + u32::from(b) * 11) / 100;
            let shade = (52 + light * 150 / 255) as u8;
            [shade, shade, shade.saturating_add(12), a]
        })
        .collect()
}

fn carve(library: Res<SpriteLibrary>, mut images: ResMut<Assets<Image>>, mut statues: ResMut<Statues>) {
    if !statues.0.is_empty() {
        return;
    }
    for foe in Foe::all() {
        let id = foe_sprite(foe);
        let size = library.size(id);
        let image = Image::new(
            Extent3d { width: size.x as u32, height: size.y as u32, depth_or_array_layers: 1 },
            TextureDimension::D2,
            stone(library.pixels(id, 0)),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        statues.0.insert(foe, (images.add(image), size));
    }
}

fn open(profile: Res<PlayerProfile>, tuning: Res<Tuning>, mut visit: ResMut<Visit>) {
    *visit = Visit::to(profile.selected.realm, &tuning, &profile);
}

fn spawn_screen(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    language: Res<Language>,
    visit: Res<Visit>,
    mut focus: ResMut<MenuFocus>,
) {
    let lang = language.0;
    let mut active = None;
    commands
        .spawn((
            DespawnOnExit(GameState::Undercity),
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
                label(say(lang, Key::MenuUndercity), font::TITLE, theme::EMBER),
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
                        if realm == visit.realm {
                            tab.insert(RowEntry);
                            active = Some(tab.id());
                        }
                    }
                },
            );
            root.spawn((Board, Node { column_gap: px(20), align_items: AlignItems::Center, ..default() }));
            root.spawn((Back, back_button(1000, say(lang, Key::Back), &library)));
            root.spawn((
                label("", font::SMALL, theme::MUTED),
                DeviceText { keyboard: Key::MenuKeys, touch: None },
            ));
        });
    focus.0 = active;
}

/// Lays out the hall walked: its statues, and the plaque read.
#[allow(clippy::too_many_arguments)]
fn fill_hall(
    mut commands: Commands,
    visit: Res<Visit>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    library: Res<SpriteLibrary>,
    statues: Res<Statues>,
    boards: Query<(Entity, Ref<Board>)>,
    tabs: Query<(&RealmTab, &Children)>,
    mut colors: Query<&mut TextColor>,
    mut laid_out: Local<Option<RealmId>>,
    plaques: Query<Entity, With<Plaque>>,
) {
    let Ok((board, marker)) = boards.single() else { return };
    if !(marker.is_added() || visit.is_changed()) {
        return;
    }
    let lang = language.0;
    for (tab, children) in &tabs {
        let color = if tab.0 == visit.realm { theme::EMBER } else { theme::PARCHMENT };
        for &child in children {
            if let Ok(mut text) = colors.get_mut(child) {
                text.0 = color;
            }
        }
    }
    let foes = hall(&tuning.realms, visit.realm);
    if marker.is_added() || *laid_out != Some(visit.realm) {
        *laid_out = Some(visit.realm);
        commands.entity(board).despawn_related::<Children>();
        let room = commands.spawn((hall_room(&library), ChildOf(board))).id();
        for (row, places) in foes.chunks(ACROSS).enumerate() {
            let line = commands
                .spawn((Node { column_gap: px(6), align_items: AlignItems::End, ..default() }, ChildOf(room)))
                .id();
            commands.spawn((lamp(&library), ChildOf(line)));
            for (place, &foe) in places.iter().enumerate() {
                let count = profile.slain.count(foe);
                let order = 10 + (row * ACROSS + place) as u32;
                raise(&mut commands, line, &library, &statues, foe, count, (row as u32 + 1, order));
            }
            commands.spawn((lamp(&library), ChildOf(line)));
        }
    } else {
        for plaque in &plaques {
            commands.entity(plaque).despawn();
        }
    }
    let Some(foe) = visit.foe else { return };
    let tally = (beaten(&foes, &profile.slain), foes.len());
    commands.spawn((plaque(foe, profile.slain.count(foe), tally, lang), ChildOf(board)));
}

/// The hall itself, in dressed stone.
fn hall_room(library: &SpriteLibrary) -> impl Bundle + use<> {
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: px(12).all(),
            border: px(4).all(),
            row_gap: px(6),
            ..default()
        },
        BorderColor::all(theme::PANEL_BORDER),
        ImageNode::new(library.image(SpriteId::HallWall)).with_mode(NodeImageMode::Tiled {
            tile_x: true,
            tile_y: true,
            stretch_value: PIXEL,
        }),
    )
}

fn lamp(library: &SpriteLibrary) -> impl Bundle + use<> {
    (
        Node { margin: UiRect::bottom(px(40)), ..default() },
        Pickable::IGNORE,
        children![(sprite_image(library, SpriteId::CampTorchLit, PIXEL, LAMP_FPS), Pickable::IGNORE)],
    )
}

/// How much a statue of `size` is magnified: by whole steps while it can be,
/// so its pixels stay square.
fn magnified(size: Vec2) -> f32 {
    let fits = (STATUE / size).min_element();
    if fits >= 1.0 { fits.floor().min(LARGEST) } else { fits }
}

/// Raises `foe`'s statue in the hall's `line`, under its cloth if none was
/// slain, with how many were on its plinth.
fn raise(
    commands: &mut Commands,
    line: Entity,
    library: &SpriteLibrary,
    statues: &Statues,
    foe: Foe,
    count: u64,
    (row, order): (u32, u32),
) {
    let place = commands
        .spawn((
            Plinth(foe),
            MenuRow(row),
            MenuItem { order, adjustable: false },
            Node {
                width: px(PLACE.x),
                height: px(PLACE.y),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::End,
                ..default()
            },
            ChildOf(line),
        ))
        .id();
    if count > 0 {
        if let Some((image, size)) = statues.0.get(&foe) {
            let shown = *size * magnified(*size);
            commands.spawn((
                ImageNode::new(image.clone()),
                Node { width: px(shown.x), height: px(shown.y), flex_shrink: 0.0, ..default() },
                Pickable::IGNORE,
                ChildOf(place),
            ));
        }
    } else {
        commands.spawn((
            sprite_image(library, SpriteId::StatueCloth, PIXEL, 1.0),
            Pickable::IGNORE,
            ChildOf(place),
        ));
    }
    commands.spawn((
        sprite_image(library, SpriteId::StatuePlinth, PIXEL, 1.0),
        Pickable::IGNORE,
        ChildOf(place),
    ));
    let (text, color) = if count > 0 { (count.to_string(), theme::XP) } else { ("?".into(), theme::MUTED) };
    let tag = commands
        .spawn((
            Node {
                min_width: px(72),
                padding: UiRect::axes(px(6), px(2)),
                border: px(3).all(),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::PANEL_BORDER),
            Pickable::IGNORE,
            ChildOf(place),
            children![label(text, font::SMALL, color)],
        ))
        .id();
    commands.entity(place).insert(FocusRing(tag));
}

/// What the plaque says of `foe`, `count` of which were slain, and how many
/// of the hall's foes were beaten.
fn plaque(foe: Foe, count: u64, (beaten, all): (usize, usize), lang: Lang) -> impl Bundle {
    let (name, epithet, tally, lore) = if count > 0 {
        let (name, epithet) = match foe {
            Foe::Monster(kind) => (say(lang, Key::Monster(kind)), String::new()),
            Foe::Boss(kind) => (say(lang, Key::DragonName(kind)), say(lang, Key::DragonEpithet(kind))),
        };
        (name, epithet, say_with(lang, Key::FoeSlain, &[&count]), say(lang, Key::FoeLore(foe)))
    } else {
        (say(lang, Key::FoeUnknown), String::new(), String::new(), say(lang, Key::FoeUnknownBlurb))
    };
    let shows = |line: &String| if line.is_empty() { Display::None } else { Display::Flex };
    let (epithet_shows, tally_shows) = (shows(&epithet), shows(&tally));
    (
        Plaque,
        panel(Node {
            width: px(PLAQUE_WIDTH),
            min_height: px(PLAQUE_HEIGHT),
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(26), px(22)),
            row_gap: px(14),
            ..default()
        }),
        children![
            label(say_with(lang, Key::HallBeaten, &[&beaten, &all]), font::SMALL, theme::MUTED),
            label(name, font::TITLE, theme::EMBER),
            (
                Node { display: epithet_shows, ..default() },
                children![label(epithet, font::BODY, theme::PARCHMENT)]
            ),
            (Node { display: tally_shows, ..default() }, children![label(tally, font::BODY, theme::XP)]),
            (label(lore, font::BODY, theme::PARCHMENT), bevy::text::LineHeight::RelativeToFont(1.35)),
        ],
    )
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    back: Query<(), With<Back>>,
    tabs: Query<&RealmTab>,
    plinths: Query<&Plinth>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    mut visit: ResMut<Visit>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    for press in pressed.read() {
        if back.contains(press.item) {
            screens.write(ChangeScreen(GameState::MainMenu));
        } else if let Ok(tab) = tabs.get(press.item) {
            visit.set_if_neq(Visit::to(tab.0, &tuning, &profile));
        } else if let Ok(plinth) = plinths.get(press.item) {
            let realm = visit.realm;
            visit.set_if_neq(Visit { realm, foe: Some(plinth.0) });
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
    use emberbound_domain::bestiary::{BossKind, MonsterKind};
    use emberbound_domain::lexicon::{text, upper};

    use super::*;

    const SLIME: Foe = Foe::Monster(MonsterKind::Slime);
    const WYRM: Foe = Foe::Boss(BossKind::MossWyrm);

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<MenuFocus>()
            .add_message::<MenuPressed>()
            .add_plugins((crate::hearth::plugin, plugin));
        app.world_mut().resource_mut::<PlayerProfile>().slain.add(SLIME, 42);
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Undercity);
        app.update();
        app.update();
        app
    }

    fn shows(app: &mut App, key: Key) -> bool {
        let line = upper(Lang::En, text(Lang::En, key));
        app.world_mut().query::<&Text>().iter(app.world()).any(|text| text.0 == line)
    }

    #[test]
    fn a_beaten_foe_is_told_of_and_an_unbeaten_one_stays_covered() {
        let mut app = app();
        assert!(shows(&mut app, Key::FoeLore(SLIME)), "the one beaten is read first");
        assert!(app.world_mut().query::<&Text>().iter(app.world()).any(|text| text.0 == "42"));
        let mut plinths = app.world_mut().query::<(Entity, &Plinth)>();
        let item = plinths.iter(app.world()).find(|(_, plinth)| plinth.0 == WYRM).unwrap().0;
        app.world_mut().write_message(MenuPressed { item, step: 1 });
        app.update();
        app.update();
        assert!(shows(&mut app, Key::FoeUnknownBlurb));
        assert!(!shows(&mut app, Key::FoeLore(WYRM)), "its story waits until it is beaten");
        assert!(!shows(&mut app, Key::FoeLore(SLIME)), "one plaque at a time");
    }

    #[test]
    fn every_statue_fits_over_its_plinth() {
        let mut app = app();
        for realm in RealmId::ALL {
            let tuning = app.world().resource::<Tuning>();
            assert!(hall(&tuning.realms, *realm).len() <= 2 * ACROSS, "{realm:?} fits in two rows");
        }
        let statues = app.world_mut().remove_resource::<Statues>().unwrap();
        for foe in Foe::all() {
            let size = statues.0[&foe].1;
            assert!((size * magnified(size)).cmple(STATUE + 0.01).all(), "{foe:?}");
        }
    }
}
