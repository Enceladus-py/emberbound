//! The equipment screen (#140), reached from the main menu: the gear worn
//! into every run, changed between runs.
//!
//! On the left the hero stands between the four slots (Ring and Bracers on
//! one side, Amulet and Boots on the other), each showing what is worn in
//! it, or that it is empty. On the right, the picked slot's items: a tile
//! each, with the item's picture framed and tinted in its rarity, its
//! name and rarity, and a "?" silhouette for an item not found yet. Under
//! them, the item on show: its name, its rarity and slot, what it does
//! (built from its effects in the gear table, see
//! `emberbound_domain::lexicon::effect_line`), what wearing it (or taking
//! it off) does to the selected hero's stats, and Equip or Take off.
//!
//! Pressing a slot shows its items; pressing an item shows it, and pressing
//! the item on show again equips or takes it off, like the button. Equipping
//! is sent as a [`Command::Equip`], as the hero screen sends its loadout, so
//! it is recorded and testable; the app carries it out and the profile store
//! saves it. Items have no art of their own yet: their icon is their slot's,
//! in their rarity's colour. Back, or the back input, returns to the main
//! menu.

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, CommandQueue, GameState, HeroState, Language, MenuInput, PlayerProfile, SpriteId,
    SpriteLibrary, Tuning, hero_cycle,
};
use emberbound_domain::boons::Stat;
use emberbound_domain::command::Command;
use emberbound_domain::gear::{Equipped, GearId, Rarity, Slot};
use emberbound_domain::lexicon::{Key, Lang, effect_line, stat_value, text, upper};
use emberbound_domain::profile::Profile;
use emberbound_pixelart::{GearGlyph, GearIcon};

use crate::end_screens::gear_rarity_color;
use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuItem, MenuPressed, MenuRow};
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, TITLE_ROOM, label, panel, say, say_with, set_text, sprite_image, text_shadow,
    title_beside_back,
};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<EquipmentReturn>()
        .add_systems(OnEnter(GameState::Equipment), open)
        .add_systems(OnExit(GameState::Equipment), |mut commands: Commands| {
            commands.remove_resource::<Picked>();
            // The next visit returns to the main menu unless told otherwise.
            commands.insert_resource(EquipmentReturn::default());
        })
        .add_systems(Update, (choose, go_back, refresh).chain().run_if(in_state(GameState::Equipment)));
}

/// The screen the Equipment screen's Back returns to: the main menu, or
/// the hero screen when it was opened from there.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct EquipmentReturn(pub(crate) GameState);

impl Default for EquipmentReturn {
    fn default() -> Self {
        EquipmentReturn(GameState::MainMenu)
    }
}

/// A slot's tile, beside the hero: room for the longest item name on two
/// lines of small text.
const SLOT_WIDTH: f32 = 145.0;
const SLOT_HEIGHT: f32 = 150.0;
/// An item's tile in the grid: two rows of five fit the panel (#422).
const TILE_WIDTH: f32 = 84.0;
const TILE_HEIGHT: f32 = 96.0;
/// The icons are 16 pixels, magnified.
const ICON_SCALE: f32 = 3.0;
/// The hero's magnification between the slots.
const HERO_SCALE: f32 = 5.0;
/// The right-hand panel, and the room kept for the item on show (its name,
/// rarity, two effects and two stat changes), so nothing moves as items are
/// picked.
const ITEMS_WIDTH: f32 = 480.0;
const DETAILS_HEIGHT: f32 = 170.0;
const EQUIP_WIDTH: f32 = 280.0;

/// The slots, as they stand around the hero: the left column, then the right.
const LEFT: [Slot; 2] = [Slot::Ring, Slot::Bracers];
const RIGHT: [Slot; 2] = [Slot::Amulet, Slot::Boots];

/// The menu rows: left/right walks the slots, or the items.
const SLOT_ROW: MenuRow = MenuRow(0);
const ITEM_ROW: MenuRow = MenuRow(1);

/// What a button on the screen does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Slot(Slot),
    /// The grid's tile at this place among the picked slot's items.
    Gear(usize),
    Equip,
    /// Sell a copy of the item on show (#422).
    Sell,
    /// Sell every Common copy not worn.
    SellCommons,
    Back,
}

/// The slot and the item on show.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
struct Picked {
    slot: Slot,
    item: GearId,
    /// Sell was pressed once on an Epic or Legendary item: the next press
    /// sells it.
    sell_armed: bool,
}

impl Picked {
    /// What to show of `slot` first: what is worn there, else the first
    /// item owned, else its first item.
    fn slot(slot: Slot, profile: &Profile) -> Picked {
        let items = items_of(slot);
        let item = profile
            .equipped
            .get(slot)
            .or_else(|| items.iter().copied().find(|item| profile.owns_gear(*item)))
            .unwrap_or(items[0]);
        Picked { slot, item, sell_armed: false }
    }
}

/// Every item worn in `slot`, in the gear's order.
fn items_of(slot: Slot) -> Vec<GearId> {
    GearId::ALL.iter().copied().filter(|item| item.slot() == slot).collect()
}

/// The most items any slot holds: the grid's tiles.
fn grid_size() -> usize {
    Slot::ALL.iter().map(|slot| items_of(*slot).len()).max().unwrap_or(0)
}

/// The icon of the place an item is worn.
fn glyph(slot: Slot) -> GearGlyph {
    match slot {
        Slot::Ring => GearGlyph::Ring,
        Slot::Amulet => GearGlyph::Amulet,
        Slot::Boots => GearGlyph::Boots,
        Slot::Bracers => GearGlyph::Bracers,
    }
}

/// The picture of an item of gear.
pub(crate) fn picture(item: GearId) -> GearIcon {
    match item {
        GearId::CopperRing => GearIcon::PlainBand,
        GearId::EmberRing => GearIcon::FlameBand,
        GearId::AlazarSignet => GearIcon::WingedSignet,
        GearId::BoneCharm => GearIcon::FangCharm,
        GearId::HearthAmulet => GearIcon::HearthMedallion,
        GearId::WyrmheartAmulet => GearIcon::WingedHeart,
        GearId::LeatherBoots => GearIcon::LacedBoot,
        GearId::SwiftBoots => GearIcon::StreakBoot,
        GearId::WindstriderBoots => GearIcon::WingedBoot,
        GearId::IronBracers => GearIcon::RivetedBracer,
        GearId::ThornguardBracers => GearIcon::ThornBracer,
        GearId::FuryBracers => GearIcon::BoltBracer,
        GearId::IronBand => GearIcon::IronBandIcon,
        GearId::BoneRing => GearIcon::BoneRingIcon,
        GearId::SilverRing => GearIcon::SilverRingIcon,
        GearId::StormRing => GearIcon::StormRingIcon,
        GearId::FangRing => GearIcon::FangRingIcon,
        GearId::BlazeRing => GearIcon::BlazeRingIcon,
        GearId::WyrmEyeRing => GearIcon::WyrmEyeIcon,
        GearId::FeatherCharm => GearIcon::FeatherCharmIcon,
        GearId::ClayAmulet => GearIcon::ClayAmuletIcon,
        GearId::SpiritTotem => GearIcon::SpiritTotemIcon,
        GearId::MoonPendant => GearIcon::MoonPendantIcon,
        GearId::SunPendant => GearIcon::SunPendantIcon,
        GearId::DragonTooth => GearIcon::DragonToothIcon,
        GearId::PhoenixAmulet => GearIcon::PhoenixAmuletIcon,
        GearId::TravelerBoots => GearIcon::TravelerBootIcon,
        GearId::SoftSoles => GearIcon::SoftSoleIcon,
        GearId::MarshWaders => GearIcon::MarshWaderIcon,
        GearId::DuneRunners => GearIcon::DuneRunnerIcon,
        GearId::ShadowTreads => GearIcon::ShadowTreadIcon,
        GearId::IronGreaves => GearIcon::IronGreaveIcon,
        GearId::StormStriders => GearIcon::StormStriderIcon,
        GearId::LeatherBracers => GearIcon::LeatherBracerIcon,
        GearId::CordWraps => GearIcon::CordWrapIcon,
        GearId::ScaleBracers => GearIcon::ScaleBracerIcon,
        GearId::HunterBracers => GearIcon::HunterBracerIcon,
        GearId::BloodBracers => GearIcon::BloodBracerIcon,
        GearId::WardenBracers => GearIcon::WardenBracerIcon,
        GearId::AshenGauntlets => GearIcon::AshenGauntletIcon,
    }
}

/// What is worn in `slot` once the equip commands still waiting are carried
/// out, so a quick second press acts on the first one's result.
fn worn(profile: &Profile, queue: &CommandQueue, slot: Slot) -> Option<GearId> {
    queue
        .iter()
        .rev()
        .find_map(|command| match command {
            Command::Equip { slot: each, item } if *each == slot => Some(*item),
            _ => None,
        })
        .unwrap_or_else(|| profile.equipped.get(slot))
}

/// The command that equips `item`, or takes it off if it is worn; none for
/// an item not owned. It replaces one for the same slot still waiting.
fn toggle(item: GearId, profile: &Profile, queue: &mut CommandQueue) {
    if !profile.owns_gear(item) {
        return;
    }
    let slot = item.slot();
    let wear = (worn(profile, queue, slot) != Some(item)).then_some(item);
    queue.retain(|command| !matches!(command, Command::Equip { slot: each, .. } if *each == slot));
    queue.push_back(Command::Equip { slot, item: wear });
}

/// Whether a copy of `item` can be sold once the sales still waiting are
/// carried out: one left over, and never the last copy of one worn.
fn sellable(item: GearId, profile: &Profile, queue: &CommandQueue) -> bool {
    let waiting = queue.iter().filter(|command| **command == Command::SellGear { item }).count();
    let worn = u16::from(worn(profile, queue, item.slot()) == Some(item));
    profile.owned_gear.count(item) > worn + waiting as u16
}

/// The item name shown on a slot's tile.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct SlotText(Slot);
/// The parts of the screen drawn again as it changes.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct SlotIcon(Slot);
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct SlotTitle;
#[derive(Component)]
struct FoundCount;
#[derive(Component)]
struct Details;
/// A button's caption.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Caption {
    Equip,
    Sell,
    SellCommons,
}
/// A line of the item on show, by its place.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct DetailLine(usize);
/// The thin bar under the picked slot and item.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct PickMark(Item);

fn open(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
) {
    commands.insert_resource(Picked::slot(Slot::Ring, &profile));
    spawn_screen(&mut commands, &fire, &library, &profile, language.0);
}

fn spawn_screen(
    commands: &mut Commands,
    fire: &HearthFire,
    library: &SpriteLibrary,
    profile: &Profile,
    lang: Lang,
) {
    commands
        .spawn((
            DespawnOnExit(GameState::Equipment),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(14),
                // Clear of the title and the count in the corners above.
                padding: UiRect::top(px(TITLE_ROOM)),
                ..default()
            },
            BackgroundColor(theme::NIGHT),
        ))
        .with_children(|root| {
            root.spawn(backdrop(fire, MENU_DIM));
            root.spawn((
                Node { position_type: PositionType::Absolute, top: px(20), right: px(24), ..default() },
                Pickable::IGNORE,
                children![(FoundCount, label("", font::BODY, theme::PARCHMENT), text_shadow(font::BODY))],
            ));
            root.spawn((
                label(say(lang, Key::MenuEquipment), font::TITLE, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
                title_beside_back(),
            ));
            root.spawn((
                Node { column_gap: px(20), align_items: AlignItems::Stretch, ..default() },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((
                    panel(Node {
                        padding: UiRect::all(px(10)),
                        column_gap: px(10),
                        align_items: AlignItems::Center,
                        ..default()
                    }),
                    Pickable::IGNORE,
                ))
                .with_children(|doll| {
                    let column = || {
                        (
                            Node { flex_direction: FlexDirection::Column, row_gap: px(12), ..default() },
                            Pickable::IGNORE,
                        )
                    };
                    doll.spawn(column()).with_children(|side| {
                        for slot in LEFT {
                            side.spawn(slot_tile(slot));
                        }
                    });
                    doll.spawn((
                        sprite_image(library, hero_cycle(profile.selected.weapon, false), HERO_SCALE, 4.0),
                        Pickable::IGNORE,
                    ));
                    doll.spawn(column()).with_children(|side| {
                        for slot in RIGHT {
                            side.spawn(slot_tile(slot));
                        }
                    });
                });
                row.spawn((
                    panel(Node {
                        width: px(ITEMS_WIDTH),
                        padding: UiRect::all(px(10)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(10),
                        ..default()
                    }),
                    Pickable::IGNORE,
                ))
                .with_children(|items| {
                    items.spawn((SlotTitle, label("", font::TITLE, theme::EMBER)));
                    items
                        .spawn((
                            Node {
                                width: percent(100),
                                flex_wrap: FlexWrap::Wrap,
                                justify_content: JustifyContent::Center,
                                column_gap: px(6),
                                row_gap: px(6),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|grid| {
                            for index in 0..grid_size() {
                                grid.spawn(item_tile(index));
                            }
                        });
                    items.spawn((
                        Details,
                        Node {
                            width: percent(100),
                            height: px(DETAILS_HEIGHT),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(4),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ));
                    items.spawn((Node { column_gap: px(8), ..default() }, Pickable::IGNORE)).with_children(
                        |buttons| {
                            for (item, caption, order, width) in [
                                (Item::Equip, Caption::Equip, 30, EQUIP_WIDTH / 1.6),
                                (Item::Sell, Caption::Sell, 31, EQUIP_WIDTH / 1.6),
                            ] {
                                buttons.spawn((
                                    item,
                                    MenuItem { order, adjustable: false },
                                    MenuRow(2),
                                    Node {
                                        width: px(width),
                                        min_height: px(48),
                                        padding: UiRect::axes(px(10), px(8)),
                                        border: px(3).all(),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(theme::PANEL),
                                    BorderColor::all(theme::PANEL_BORDER),
                                    children![(caption, label("", font::SMALL, theme::PARCHMENT))],
                                ));
                            }
                        },
                    );
                    items.spawn((
                        Item::SellCommons,
                        MenuItem { order: 32, adjustable: false },
                        Node {
                            padding: UiRect::axes(px(12), px(6)),
                            border: px(2).all(),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(theme::PANEL),
                        BorderColor::all(theme::PANEL_BORDER),
                        children![(Caption::SellCommons, label("", font::SMALL, theme::MUTED))],
                    ));
                });
            });
            root.spawn((Item::Back, crate::menu::back_button(40, say(lang, Key::Back), library)));
            root.spawn((
                label("", font::SMALL, theme::MUTED),
                DeviceText { keyboard: Key::MenuKeys, touch: None },
            ));
        });
}

/// The thin bar under a tile that marks it picked.
fn pick_mark(item: Item) -> impl Bundle {
    (
        PickMark(item),
        Node { width: percent(70), height: px(4), margin: UiRect::top(Val::Auto), ..default() },
        BackgroundColor(Color::NONE),
        Pickable::IGNORE,
    )
}

/// An icon in its frame: filled in by [`refresh`].
fn icon_frame(marker: impl Component) -> impl Bundle {
    let size = 16.0 * ICON_SCALE;
    (
        Node {
            border: px(3).all(),
            padding: UiRect::all(px(3)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(theme::NIGHT),
        BorderColor::all(theme::PANEL_BORDER),
        Pickable::IGNORE,
        children![(marker, Node { width: px(size), height: px(size), ..default() }, Pickable::IGNORE,)],
    )
}

/// A slot beside the hero: its name, its icon and what is worn in it.
fn slot_tile(slot: Slot) -> impl Bundle {
    // Left to right, then down, as they stand.
    let order = match slot {
        Slot::Ring => 0,
        Slot::Amulet => 1,
        Slot::Bracers => 2,
        Slot::Boots => 3,
    };
    (
        Item::Slot(slot),
        MenuItem { order, adjustable: false },
        SLOT_ROW,
        Node {
            width: px(SLOT_WIDTH),
            height: px(SLOT_HEIGHT),
            padding: UiRect::all(px(4)),
            border: px(3).all(),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![
            (SlotName(slot), label("", font::SMALL, theme::MUTED)),
            icon_frame(SlotIcon(slot)),
            (SlotText(slot), label("", font::SMALL, theme::PARCHMENT), TextLayout::justify(Justify::Center),),
            pick_mark(Item::Slot(slot)),
        ],
    )
}

/// A slot's own name, over its tile.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct SlotName(Slot);

/// The icon of the grid's tile at `index`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct TileIcon(usize);
/// The "?" over a tile whose item is not found yet.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct TileMystery(usize);
/// A tile's item name, and its rarity (or that it is worn).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct TileName(usize);
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct TileNote(usize);

/// The grid's tile at `index`; what it shows follows the picked slot.
fn item_tile(index: usize) -> impl Bundle {
    (
        Item::Gear(index),
        MenuItem { order: 10 + index as u32, adjustable: false },
        ITEM_ROW,
        Node {
            width: px(TILE_WIDTH),
            height: px(TILE_HEIGHT),
            padding: UiRect::all(px(4)),
            border: px(3).all(),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![
            (
                Node {
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
                children![
                    icon_frame(TileIcon(index)),
                    (
                        TileMystery(index),
                        Node { position_type: PositionType::Absolute, ..default() },
                        Pickable::IGNORE,
                        children![(label("?", font::TITLE, theme::MUTED), text_shadow(font::TITLE))],
                    ),
                ],
            ),
            (TileNote(index), label("", font::SMALL, theme::MUTED)),
            pick_mark(Item::Gear(index)),
        ],
    )
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    items: Query<&Item>,
    profile: Res<PlayerProfile>,
    picked: Option<ResMut<Picked>>,
    mut queue: ResMut<CommandQueue>,
    back_to: Res<EquipmentReturn>,
    tuning: Res<Tuning>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    let Some(mut picked) = picked else { return };
    for press in pressed.read() {
        let armed = std::mem::take(&mut picked.sell_armed);
        match items.get(press.item) {
            Ok(&Item::Slot(slot)) if slot != picked.slot => *picked = Picked::slot(slot, &profile),
            Ok(&Item::Gear(index)) => {
                let Some(&item) = items_of(picked.slot).get(index) else { continue };
                // The item on show again: wear it, or take it off.
                if item == picked.item {
                    toggle(item, &profile, &mut queue);
                } else {
                    picked.item = item;
                }
            }
            Ok(&Item::Equip) => toggle(picked.item, &profile, &mut queue),
            // Epic and up ask for a second press; the last worn copy never sells.
            Ok(&Item::Sell) if sellable(picked.item, &profile, &queue) => {
                if armed || tuning.gear.rarity(picked.item) < Rarity::Epic {
                    queue.push_back(Command::SellGear { item: picked.item });
                } else {
                    picked.sell_armed = true;
                }
            }
            Ok(&Item::SellCommons) => queue.push_back(Command::SellCommons),
            Ok(&Item::Back) => {
                screens.write(ChangeScreen(back_to.0));
            }
            _ => {}
        }
    }
}

fn go_back(intent: Res<MenuInput>, back_to: Res<EquipmentReturn>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(back_to.0));
    }
}

type Texts<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        &'static mut TextColor,
        Option<&'static SlotName>,
        Option<&'static SlotText>,
        Option<&'static TileName>,
        Option<&'static TileNote>,
        Has<SlotTitle>,
        Has<FoundCount>,
        Option<&'static Caption>,
    ),
    Or<(
        With<SlotName>,
        With<SlotText>,
        With<TileName>,
        With<TileNote>,
        With<SlotTitle>,
        With<FoundCount>,
        With<Caption>,
    )>,
>;

/// The pictures that follow what is worn and picked: icons, their frames,
/// the "?"s and the pick marks.
type Looks<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static SlotIcon>,
        Option<&'static TileIcon>,
        Option<&'static TileMystery>,
        Option<&'static PickMark>,
    ),
    Or<(With<SlotIcon>, With<TileIcon>, With<TileMystery>, With<PickMark>)>,
>;

/// Everything the profile, the language or the pick changes is drawn
/// again (all of it on the screen's first frame, when the pick is new).
#[allow(clippy::too_many_arguments)]
fn refresh(
    mut commands: Commands,
    picked: Option<Res<Picked>>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    mut texts: Texts,
    looks: Looks,
    details: Query<Entity, With<Details>>,
) {
    let Some(picked) = picked else { return };
    let lang = language.0;
    let changed = picked.is_changed() || profile.is_changed() || language.is_changed() || tuning.is_changed();
    if !changed {
        return;
    }
    let shown = items_of(picked.slot);
    let found = |item: GearId| profile.owns_gear(item);
    for (mut text, mut color, slot_name, slot_text, tile_name, tile_note, title, count, caption) in &mut texts
    {
        let (words, tint) = if let Some(SlotName(slot)) = slot_name {
            (say(lang, Key::GearSlot(*slot)), theme::MUTED)
        } else if let Some(SlotText(slot)) = slot_text {
            match profile.equipped.get(*slot) {
                Some(item) => (say(lang, Key::GearName(item)), gear_rarity_color(tuning.gear.rarity(item))),
                None => (say(lang, Key::SlotEmpty), theme::MUTED),
            }
        } else if let Some(TileName(index)) = tile_name {
            match shown.get(*index) {
                Some(&item) if found(item) => {
                    (say(lang, Key::GearName(item)), gear_rarity_color(tuning.gear.rarity(item)))
                }
                Some(_) => (say(lang, Key::GearUnknown), theme::MUTED),
                None => (String::new(), theme::MUTED),
            }
        } else if let Some(TileNote(index)) = tile_note {
            // How many are owned; green for the item worn.
            match shown.get(*index) {
                Some(&item) if found(item) => {
                    let count = say_with(lang, Key::GearCount, &[&profile.owned_gear.count(item)]);
                    let worn = profile.equipped.get(item.slot()) == Some(item);
                    (count, if worn { theme::MOSS } else { gear_rarity_color(tuning.gear.rarity(item)) })
                }
                _ => (String::new(), theme::MUTED),
            }
        } else if title {
            (say(lang, Key::GearSlot(picked.slot)), theme::EMBER)
        } else if count {
            let owned = GearId::ALL.iter().filter(|item| found(**item)).count();
            (say_with(lang, Key::GearFoundOf, &[&owned, &GearId::ALL.len()]), theme::PARCHMENT)
        } else if let Some(caption) = caption {
            let price = tuning.gear.sell_gold(picked.item);
            match caption {
                Caption::Equip => {
                    match (found(picked.item), profile.equipped.get(picked.slot) == Some(picked.item)) {
                        (false, _) => (say(lang, Key::GearNotFound), theme::MUTED),
                        (true, true) => (say(lang, Key::GearUnequip), theme::PARCHMENT),
                        (true, false) => (say(lang, Key::GearEquip), theme::XP),
                    }
                }
                Caption::Sell if picked.sell_armed => {
                    (say_with(lang, Key::GearSellConfirm, &[&price]), theme::HEALTH)
                }
                Caption::Sell if profile.can_sell_gear(picked.item) => {
                    (say_with(lang, Key::GearSell, &[&price]), theme::XP)
                }
                Caption::Sell => (say_with(lang, Key::GearSell, &[&price]), theme::MUTED),
                Caption::SellCommons => (say(lang, Key::GearSellCommons), theme::MUTED),
            }
        } else {
            continue;
        };
        set_text(&mut text, words);
        color.set_if_neq(TextColor(tint));
    }

    for (entity, slot_icon, tile_icon, mystery, mark) in &looks {
        if let Some(SlotIcon(slot)) = slot_icon {
            let node = match profile.equipped.get(*slot) {
                Some(item) => item_icon(&library, item, gear_rarity_color(tuning.gear.rarity(item))),
                None => icon(&library, *slot, theme::PANEL_BORDER),
            };
            commands.entity(entity).insert(node);
        } else if let Some(TileIcon(index)) = tile_icon {
            match shown.get(*index) {
                Some(&item) => {
                    let node = if found(item) {
                        item_icon(&library, item, gear_rarity_color(tuning.gear.rarity(item)))
                    } else {
                        icon(&library, picked.slot, theme::NIGHT)
                    };
                    commands.entity(entity).insert(node);
                }
                None => _ = commands.entity(entity).remove::<ImageNode>(),
            }
        } else if let Some(TileMystery(index)) = mystery {
            let hidden = shown.get(*index).is_none_or(|item| found(*item));
            commands.entity(entity).insert(if hidden { Visibility::Hidden } else { Visibility::Inherited });
        } else if let Some(PickMark(item)) = mark {
            let on = match item {
                Item::Slot(slot) => *slot == picked.slot,
                Item::Gear(index) => shown.get(*index) == Some(&picked.item),
                _ => false,
            };
            commands.entity(entity).insert(BackgroundColor(if on { theme::EMBER } else { Color::NONE }));
        }
    }

    for entity in &details {
        let lines = detail_lines(&picked, &profile, &tuning, lang);
        let mut panel = commands.entity(entity);
        panel.despawn_related::<Children>();
        panel.with_children(|parent| {
            for (index, (words, size, tint)) in lines.into_iter().enumerate() {
                parent.spawn((
                    DetailLine(index),
                    label(words, size, tint),
                    TextLayout::justify(Justify::Center),
                ));
            }
        });
    }
}

/// The gear icon of `slot`, tinted.
pub(crate) fn icon(library: &SpriteLibrary, slot: Slot, tint: Color) -> ImageNode {
    ImageNode::from_atlas_image(
        library.image(SpriteId::GearGlyphs),
        TextureAtlas { layout: library.layout(SpriteId::GearGlyphs), index: glyph(slot) as usize },
    )
    .with_color(tint)
}

/// The picture of `item`, tinted.
pub(crate) fn item_icon(library: &SpriteLibrary, item: GearId, tint: Color) -> ImageNode {
    ImageNode::from_atlas_image(
        library.image(SpriteId::GearIcons),
        TextureAtlas { layout: library.layout(SpriteId::GearIcons), index: picture(item) as usize },
    )
    .with_color(tint)
}

/// The item on show, line by line, with each line's size and colour: its
/// name, its rarity and slot, what it does, and what wearing it (or taking
/// it off) does to the selected hero.
fn detail_lines(
    picked: &Picked,
    profile: &Profile,
    tuning: &Tuning,
    lang: Lang,
) -> Vec<(String, f32, Color)> {
    let item = picked.item;
    if !profile.owns_gear(item) {
        return vec![
            (say(lang, Key::GearUnknown), font::BODY, theme::MUTED),
            (say(lang, Key::GearNotFound), font::SMALL, theme::MUTED),
        ];
    }
    let spec = tuning.gear.spec(item);
    let mut lines = vec![
        (say(lang, Key::GearName(item)), font::BODY, gear_rarity_color(spec.rarity)),
        (
            say_with(
                lang,
                Key::GearKind,
                &[&text(lang, Key::GearRarity(spec.rarity)), &text(lang, Key::GearSlot(item.slot()))],
            ),
            font::SMALL,
            theme::MUTED,
        ),
    ];
    lines.extend(
        spec.effects
            .iter()
            .map(|effect| (upper(lang, &effect_line(lang, effect)), font::SMALL, theme::PARCHMENT)),
    );
    lines.extend(
        stat_changes(item, profile, tuning, lang).into_iter().map(|line| (line, font::SMALL, theme::FROST)),
    );
    lines
}

/// What equipping `item` (or taking it off, when it is worn) does to the
/// selected hero's starting stats: one line per stat it changes.
fn stat_changes(item: GearId, profile: &Profile, tuning: &Tuning, lang: Lang) -> Vec<String> {
    let selected = profile.selected;
    let stats_with = |gear: &Equipped| {
        let mut hero = HeroState::new(tuning, selected.hero, selected.weapon);
        hero.equip(tuning, *gear);
        hero.stats
    };
    let now = profile.equipped;
    let mut then = now;
    if now.get(item.slot()) == Some(item) {
        then.take_off(item.slot());
    } else {
        then.wear(item);
    }
    let (before, after) = (stats_with(&now), stats_with(&then));
    let mut stats: Vec<Stat> = Vec::new();
    for effect in &tuning.gear.spec(item).effects {
        if !stats.contains(&effect.stat) {
            stats.push(effect.stat);
        }
    }
    stats
        .into_iter()
        .map(|stat| {
            say_with(
                lang,
                Key::StatChange,
                &[
                    &text(lang, Key::StatName(stat)),
                    &stat_value(lang, stat, stat.get(&before)),
                    &stat_value(lang, stat, stat.get(&after)),
                ],
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    /// The screen on its own, opened for a profile that owns `owned` and
    /// wears `worn`.
    fn app(owned: &[GearId], worn: &[GearId]) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_message::<MenuPressed>()
            .add_plugins((crate::hearth::plugin, plugin));
        {
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            profile.owned_gear.extend(owned.iter().copied());
            for item in worn {
                assert!(profile.equip(item.slot(), Some(*item)));
            }
        }
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Equipment);
        app.update();
        app.update();
        app
    }

    fn press(app: &mut App, wanted: Item) {
        let mut items = app.world_mut().query::<(Entity, &Item)>();
        let item = items.iter(app.world()).find(|(_, item)| **item == wanted).map(|(entity, _)| entity);
        app.world_mut().write_message(MenuPressed { item: item.unwrap(), step: 1 });
        app.update();
    }

    /// The equip commands the screen queued, carried out as the app does.
    fn carry_out(app: &mut App) -> Vec<Command> {
        let sent: Vec<Command> = app.world_mut().resource_mut::<CommandQueue>().drain(..).collect();
        for command in &sent {
            let table = app.world().resource::<Tuning>().gear.clone();
            let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
            match *command {
                Command::Equip { slot, item } => assert!(profile.equip(slot, item), "{command:?}"),
                Command::SellGear { item } => {
                    assert!(profile.sell_gear(item, &table).is_some(), "{command:?}")
                }
                Command::SellCommons => _ = profile.sell_spare_commons(&table),
                _ => {}
            }
        }
        app.update();
        sent
    }

    fn texts<C: Component + Copy + PartialEq>(app: &mut App, marker: C) -> String {
        let mut texts = app.world_mut().query::<(&C, &Text)>();
        texts.iter(app.world()).find(|(each, _)| **each == marker).unwrap().1.0.clone()
    }

    fn details(app: &mut App) -> Vec<String> {
        let mut lines = app.world_mut().query::<(&DetailLine, &Text)>();
        let mut lines: Vec<_> =
            lines.iter(app.world()).map(|(line, text)| (line.0, text.0.clone())).collect();
        lines.sort();
        lines.into_iter().map(|(_, text)| text).collect()
    }

    fn caption(app: &mut App) -> String {
        texts(app, Caption::Equip)
    }

    fn equipped(app: &App) -> Equipped {
        app.world().resource::<PlayerProfile>().equipped
    }

    #[test]
    fn a_fresh_profile_shows_empty_slots_and_nothing_found() {
        let mut app = app(&[], &[]);
        for slot in Slot::ALL {
            assert_eq!(texts(&mut app, SlotText(*slot)), "EMPTY", "{slot:?}");
        }
        for index in 0..grid_size() {
            assert_eq!(texts(&mut app, TileNote(index)), "", "nothing owned");
        }
        assert_eq!(details(&mut app), ["???", "NOT FOUND YET"]);
        assert_eq!(caption(&mut app), "NOT FOUND YET");
        let mut found = app.world_mut().query_filtered::<&Text, With<FoundCount>>();
        assert_eq!(found.single(app.world()).unwrap().0, "0 / 40 FOUND");

        press(&mut app, Item::Equip);
        press(&mut app, Item::Gear(1));
        press(&mut app, Item::Gear(1));
        assert!(carry_out(&mut app).is_empty(), "nothing found, nothing to wear");
    }

    #[test]
    fn the_slots_show_what_is_worn_and_the_items_what_they_do() {
        let mut app =
            app(&[GearId::CopperRing, GearId::AlazarSignet, GearId::SwiftBoots], &[GearId::SwiftBoots]);
        assert_eq!(texts(&mut app, SlotText(Slot::Boots)), "SWIFT BOOTS");
        assert_eq!(texts(&mut app, SlotText(Slot::Ring)), "EMPTY");
        // The rings: the first owned one is on show, the Ember Ring is not found.
        assert_eq!(texts(&mut app, SlotTitle), "RING");
        assert_eq!(texts(&mut app, TileNote(0)), "X1");
        assert_eq!(texts(&mut app, TileNote(1)), "", "not found");
        assert_eq!(texts(&mut app, TileNote(2)), "X1");
        assert_eq!(
            details(&mut app),
            ["COPPER RING", "COMMON RING", "+5% ATTACK DAMAGE", "ATTACK DAMAGE: 13.5 > 14.17"]
        );
        assert_eq!(caption(&mut app), "EQUIP");

        press(&mut app, Item::Gear(2));
        assert_eq!(
            details(&mut app),
            [
                "ALAZAR SIGNET",
                "LEGENDARY RING",
                "+12% ATTACK DAMAGE",
                "-5% MOVEMENT SPEED",
                "ATTACK DAMAGE: 13.5 > 15.12",
                "MOVEMENT SPEED: 83.46 > 79.29",
            ],
            "the speed already counts the Swift Boots worn"
        );

        press(&mut app, Item::Slot(Slot::Boots));
        assert_eq!(texts(&mut app, SlotTitle), "BOOTS");
        assert_eq!(texts(&mut app, TileNote(1)), "X1");
        assert_eq!(caption(&mut app), "TAKE OFF", "the boots worn are on show");
    }

    /// The sheet and frame an icon shows.
    fn shown<C: Component + PartialEq>(app: &mut App, marker: C) -> (Handle<Image>, usize) {
        let mut icons = app.world_mut().query::<(&C, &ImageNode)>();
        let node = icons.iter(app.world()).find(|(each, _)| **each == marker).unwrap().1;
        (node.image.clone(), node.texture_atlas.as_ref().unwrap().index)
    }

    #[test]
    fn copies_are_sold_but_never_the_last_worn_and_epics_ask_twice() {
        let mut app = app(&[GearId::CopperRing, GearId::CopperRing, GearId::FangRing], &[GearId::CopperRing]);
        let tuning = Tuning::default();
        assert_eq!(texts(&mut app, TileNote(0)), "X2");
        press(&mut app, Item::Sell);
        assert_eq!(carry_out(&mut app), [Command::SellGear { item: GearId::CopperRing }]);
        assert_eq!(app.world().resource::<PlayerProfile>().gold, tuning.gear.sell_gold(GearId::CopperRing));
        press(&mut app, Item::Sell);
        assert!(carry_out(&mut app).is_empty(), "the last copy is worn");

        let fang = items_of(Slot::Ring).iter().position(|&item| item == GearId::FangRing).unwrap();
        press(&mut app, Item::Gear(fang));
        press(&mut app, Item::Sell);
        assert!(carry_out(&mut app).is_empty(), "an Epic asks first");
        assert!(texts(&mut app, Caption::Sell).starts_with("TAP AGAIN"));
        press(&mut app, Item::Sell);
        assert_eq!(carry_out(&mut app), [Command::SellGear { item: GearId::FangRing }]);
        assert!(!app.world().resource::<PlayerProfile>().owns_gear(GearId::FangRing));
    }

    #[test]
    fn every_item_has_a_picture_of_its_own() {
        let mut pictures: Vec<_> = GearId::ALL.iter().map(|item| picture(*item)).collect();
        pictures.sort_by_key(|icon| *icon as usize);
        pictures.dedup();
        assert_eq!(pictures.len(), GearId::ALL.len());
    }

    #[test]
    fn found_and_worn_items_show_their_own_picture_and_the_rest_their_slot() {
        let mut app = app(&[GearId::CopperRing, GearId::SwiftBoots], &[GearId::SwiftBoots]);
        let (items, slots) = {
            let library = app.world().resource::<SpriteLibrary>();
            (library.image(SpriteId::GearIcons), library.image(SpriteId::GearGlyphs))
        };
        let boots = (items.clone(), GearIcon::StreakBoot as usize);
        assert_eq!(shown(&mut app, SlotIcon(Slot::Boots)), boots);
        assert_eq!(shown(&mut app, SlotIcon(Slot::Ring)), (slots.clone(), GearGlyph::Ring as usize));
        assert_eq!(shown(&mut app, TileIcon(0)), (items.clone(), GearIcon::PlainBand as usize));
        assert_eq!(shown(&mut app, TileIcon(1)), (slots.clone(), GearGlyph::Ring as usize), "not found");
        assert_eq!(shown(&mut app, TileIcon(2)), (slots, GearGlyph::Ring as usize), "not found");
    }

    #[test]
    fn equipping_and_taking_off_go_through_the_command_and_into_the_profile() {
        let mut app = app(&[GearId::CopperRing, GearId::AlazarSignet], &[]);
        press(&mut app, Item::Equip);
        assert_eq!(
            carry_out(&mut app),
            [Command::Equip { slot: Slot::Ring, item: Some(GearId::CopperRing) }]
        );
        assert_eq!(equipped(&app), Equipped::of([GearId::CopperRing]));
        assert_eq!(texts(&mut app, SlotText(Slot::Ring)), "COPPER RING");
        assert_eq!(caption(&mut app), "TAKE OFF");

        // Picking the signet, then pressing it again, wears it instead.
        press(&mut app, Item::Gear(2));
        assert!(carry_out(&mut app).is_empty(), "the first press only shows it");
        press(&mut app, Item::Gear(2));
        assert_eq!(
            carry_out(&mut app),
            [Command::Equip { slot: Slot::Ring, item: Some(GearId::AlazarSignet) }]
        );
        assert_eq!(equipped(&app), Equipped::of([GearId::AlazarSignet]));

        press(&mut app, Item::Equip);
        assert_eq!(carry_out(&mut app), [Command::Equip { slot: Slot::Ring, item: None }]);
        assert!(equipped(&app).is_empty());
        assert_eq!(texts(&mut app, SlotText(Slot::Ring)), "EMPTY");
        assert_eq!(caption(&mut app), "EQUIP");
    }

    #[test]
    fn a_second_press_before_the_first_is_carried_out_undoes_it() {
        let mut app = app(&[GearId::CopperRing], &[]);
        press(&mut app, Item::Equip);
        press(&mut app, Item::Equip);
        assert_eq!(carry_out(&mut app), [Command::Equip { slot: Slot::Ring, item: None }]);
        assert!(equipped(&app).is_empty());
    }

    #[test]
    fn the_screen_speaks_turkish() {
        let mut app = app(&[GearId::IronBracers], &[]);
        app.world_mut().resource_mut::<Language>().0 = Lang::Tr;
        press(&mut app, Item::Slot(Slot::Bracers));
        assert_eq!(texts(&mut app, SlotTitle), "BİLEKLİK");
        assert_eq!(details(&mut app)[..3], ["DEMİR BİLEKLİK", "SIRADAN BİLEKLİK", "+0,5 ZIRH"]);
        assert_eq!(caption(&mut app), "KUŞAN");
    }

    #[test]
    fn back_and_the_back_input_return_to_the_main_menu() {
        let mut app = app(&[], &[]);
        let screens = |app: &mut App| -> Vec<ChangeScreen> {
            app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
        };
        press(&mut app, Item::Back);
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::MainMenu)]);
        app.world_mut().resource_mut::<MenuInput>().back = true;
        app.update();
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::MainMenu)]);
    }

    #[test]
    fn opened_from_the_hero_screen_back_returns_there() {
        let mut app = app(&[], &[]);
        let screens = |app: &mut App| -> Vec<ChangeScreen> {
            app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
        };
        app.world_mut().insert_resource(EquipmentReturn(GameState::Heroes));
        press(&mut app, Item::Back);
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::Heroes)]);
        app.world_mut().resource_mut::<MenuInput>().back = true;
        app.update();
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::Heroes)]);
        app.world_mut().resource_mut::<MenuInput>().back = false;
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::MainMenu);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<EquipmentReturn>(),
            EquipmentReturn(GameState::MainMenu),
            "leaving forgets it, so the main menu's visits return there"
        );
    }
}
