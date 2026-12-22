//! Potions (#421): the screen where potions are bought with gold and the
//! belt carried into runs is filled, and the HUD's belt buttons.
//!
//! The screen, reached from the Shop and from the hero screen (whose Back it
//! returns to, see [`PotionsReturn`]): the belt's three slots on top, each
//! pressed to step through the potions held (or empty), then a tile for
//! each potion: its picture, name, what it does, how many are held and its
//! price. Pressing a tile buys one. Only belt potions go into a run; one
//! drunk is gone, the rest stay in the satchel.
//!
//! In a run the belt stands in a row along the bottom edge, between the
//! stick's zone and the dash button (where the touch layout,
//! [`PadLayout::potion_centers`], puts it, mirrored for left-handed
//! players): one round button per slot with its potion, keys
//! `1`-`3` beside them on desktop, darkened while the potion cooldown runs,
//! with the time left on a lasting effect above the button. Fingers on them are taken by the
//! input adapter through [`PotionButtons`]; a mouse click drinks through
//! [`drink_by_click`].

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{
    ChangeScreen, CommandQueue, GameState, InputMode, Language, MenuInput, PadLayout, PlayerProfile,
    PotionButtons, PotionEffects, RunBelt, RunPhase, RunSetup, RunStats, SpriteLibrary, Tuning,
};
use emberbound_domain::command::Command;
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::potions::{BELT_SLOTS, PotionId};
use emberbound_domain::profile::Profile;
use emberbound_pixelart::UiIcon;

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuItem, MenuPressed, MenuRow};
use crate::theme::{self, font};
use crate::widgets::{label, say, say_with, set_text, text_shadow, title_beside_back, ui_icon};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<PotionsReturn>()
        .add_systems(OnEnter(GameState::Potions), open)
        .add_systems(OnExit(GameState::Potions), |mut commands: Commands| {
            commands.insert_resource(PotionsReturn::default());
        })
        .add_systems(Update, (choose, go_back, refresh).chain().run_if(in_state(GameState::Potions)))
        .add_systems(OnEnter(GameState::InRun), spawn_belt.in_set(RunSetup::Spawn))
        .add_systems(
            Update,
            (place_belt, show_belt, place_buttons).chain().run_if(in_state(GameState::InRun)),
        )
        .add_observer(drink_by_click);
}

/// The screen the Potions screen's Back returns to: the Shop, or the hero
/// screen when it was opened from there.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PotionsReturn(pub(crate) GameState);

impl Default for PotionsReturn {
    fn default() -> Self {
        PotionsReturn(GameState::Shop)
    }
}

/// A potion's picture and the colour it is tinted.
pub(crate) fn look(potion: PotionId) -> (UiIcon, Color) {
    match potion {
        PotionId::HealingDraught => (UiIcon::PotionHeal, theme::HEALTH),
        PotionId::EmberShield => (UiIcon::PotionShield, theme::EMBER),
        PotionId::SwiftfootTonic => (UiIcon::PotionSwift, theme::FROST),
        PotionId::FuryFlask => (UiIcon::PotionFury, theme::FLAME),
        PotionId::LodestoneDust => (UiIcon::PotionMagnet, theme::XP),
    }
}

const TILE_WIDTH: f32 = 146.0;
const TILE_HEIGHT: f32 = 176.0;
const SLOT_WIDTH: f32 = 176.0;
const SLOT_HEIGHT: f32 = 76.0;

/// A belt slot on the screen.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct BeltSlot(usize);

/// What a belt slot shows: its potion's picture and name.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct BeltSlotLabel(usize);
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct BeltSlotIcon(usize);

/// A potion's tile, pressed to buy one.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct PotionTile(PotionId);

/// A tile's count and price lines.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct HeldLine(PotionId);
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct PriceLine(PotionId);

#[derive(Component)]
struct Wallet;

#[derive(Component)]
struct Back;

/// What a tile's price line reads, and in what colour.
fn price_line(potion: PotionId, profile: &Profile, tuning: &Tuning, lang: Lang) -> (String, Color) {
    let table = &tuning.potions;
    let price = table.price(potion);
    if profile.satchel.count(potion) >= table.stack_cap {
        (say(lang, Key::PotionsFull), theme::MUTED)
    } else if profile.gold >= price {
        (say_with(lang, Key::PotionBuyFor, &[&price]), theme::XP)
    } else {
        (say_with(lang, Key::PotionBuyFor, &[&price]), theme::MUTED)
    }
}

/// What a belt slot reads.
fn slot_line(slot: usize, profile: &Profile, lang: Lang) -> (String, Color) {
    match profile.satchel.belt.get(slot) {
        Some(potion) if profile.satchel.run_belt().get(slot).is_some() => {
            (say(lang, Key::PotionName(potion)), look(potion).1)
        }
        // Set, but run out: it goes into no run.
        Some(potion) => (say(lang, Key::PotionName(potion)), theme::MUTED),
        None => (say(lang, Key::PotionSlotEmpty), theme::MUTED),
    }
}

fn open(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    language: Res<Language>,
) {
    let lang = language.0;
    commands
        .spawn((
            DespawnOnExit(GameState::Potions),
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
                label(say(lang, Key::MenuPotions), font::TITLE, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
                title_beside_back(),
            ));
            root.spawn((Back, crate::menu::back_button(99, say(lang, Key::Back), &library)));
            root.spawn((
                Node { position_type: PositionType::Absolute, top: px(20), right: px(24), ..default() },
                children![(
                    Wallet,
                    label(say_with(lang, Key::GoldAmount, &[&profile.gold]), font::TITLE, theme::XP),
                    text_shadow(font::TITLE)
                )],
            ));
            root.spawn(label(say(lang, Key::PotionBelt), font::BODY, theme::PARCHMENT));
            root.spawn(Node { column_gap: px(12), ..default() }).with_children(|row| {
                for slot in 0..BELT_SLOTS {
                    let (line, color) = slot_line(slot, &profile, lang);
                    let icon = profile.satchel.belt.get(slot).map_or(UiIcon::Close, |p| look(p).0);
                    row.spawn((
                        BeltSlot(slot),
                        MenuItem { order: slot as u32, adjustable: false },
                        MenuRow(0),
                        Node {
                            width: px(SLOT_WIDTH),
                            height: px(SLOT_HEIGHT),
                            padding: UiRect::axes(px(10), px(6)),
                            border: px(3).all(),
                            align_items: AlignItems::Center,
                            column_gap: px(8),
                            ..default()
                        },
                        BackgroundColor(theme::PANEL),
                        BorderColor::all(theme::PANEL_BORDER),
                    ))
                    .with_children(|tile| {
                        tile.spawn((BeltSlotIcon(slot), ui_icon(&library, icon, 3.0, color)));
                        tile.spawn((
                            BeltSlotLabel(slot),
                            label(line, font::SMALL, color),
                            Node { flex_shrink: 1.0, ..default() },
                        ));
                    });
                }
            });
            root.spawn((
                label(say(lang, Key::PotionBeltHint), font::SMALL, theme::MUTED),
                TextLayout::justify(Justify::Center),
            ));
            root.spawn(Node { column_gap: px(10), ..default() }).with_children(|row| {
                for (index, &potion) in PotionId::ALL.iter().enumerate() {
                    let (icon, tint) = look(potion);
                    let (price, price_color) = price_line(potion, &profile, &tuning, lang);
                    let held = say_with(lang, Key::PotionsHeld, &[&profile.satchel.count(potion)]);
                    row.spawn((
                        PotionTile(potion),
                        MenuItem { order: (BELT_SLOTS + index) as u32, adjustable: false },
                        MenuRow(1),
                        Node {
                            width: px(TILE_WIDTH),
                            // A long name or line in one language makes it taller.
                            min_height: px(TILE_HEIGHT),
                            padding: UiRect::all(px(8)),
                            border: px(3).all(),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        },
                        BackgroundColor(theme::PANEL),
                        BorderColor::all(theme::PANEL_BORDER),
                        children![
                            ui_icon(&library, icon, 3.0, tint),
                            (
                                label(say(lang, Key::PotionName(potion)), font::SMALL, theme::PARCHMENT),
                                TextLayout::justify(Justify::Center)
                            ),
                            (
                                label(say(lang, Key::PotionBlurb(potion)), font::SMALL, theme::MUTED),
                                TextLayout::justify(Justify::Center)
                            ),
                            (HeldLine(potion), label(held, font::SMALL, theme::PARCHMENT)),
                            (PriceLine(potion), label(price, font::SMALL, price_color)),
                        ],
                    ));
                }
            });
        });
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    slots: Query<&BeltSlot>,
    tiles: Query<&PotionTile>,
    back: Query<(), With<Back>>,
    back_to: Res<PotionsReturn>,
    tuning: Res<Tuning>,
    mut profile: ResMut<PlayerProfile>,
    mut queue: ResMut<CommandQueue>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    for press in pressed.read() {
        if back.contains(press.item) {
            screens.write(ChangeScreen(back_to.0));
        } else if let Ok(&BeltSlot(slot)) = slots.get(press.item) {
            let potion = profile.satchel.next_for_slot(slot);
            queue.push_back(Command::SetBelt { slot, potion });
        } else if let Ok(&PotionTile(potion)) = tiles.get(press.item) {
            // Short of gold or full: nothing happens; the tile says why.
            let profile = &mut profile.0;
            let _ = profile.satchel.buy(potion, &tuning.potions, &mut profile.gold);
        }
    }
}

fn go_back(intent: Res<MenuInput>, back_to: Res<PotionsReturn>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(back_to.0));
    }
}

type Lines<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        &'static mut TextColor,
        Option<&'static HeldLine>,
        Option<&'static PriceLine>,
        Option<&'static BeltSlotLabel>,
        Has<Wallet>,
    ),
    Or<(With<HeldLine>, With<PriceLine>, With<BeltSlotLabel>, With<Wallet>)>,
>;

/// Keeps counts, prices, the wallet and the belt up to date.
fn refresh(
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    mut lines: Lines,
    mut icons: Query<(&BeltSlotIcon, &mut ImageNode)>,
) {
    if !profile.is_changed() && !language.is_changed() {
        return;
    }
    let lang = language.0;
    for (mut text, mut color, held, price, slot, wallet) in &mut lines {
        let (value, tint) = if let Some(&HeldLine(potion)) = held {
            (say_with(lang, Key::PotionsHeld, &[&profile.satchel.count(potion)]), theme::PARCHMENT)
        } else if let Some(&PriceLine(potion)) = price {
            price_line(potion, &profile, &tuning, lang)
        } else if let Some(&BeltSlotLabel(slot)) = slot {
            slot_line(slot, &profile, lang)
        } else if wallet {
            (say_with(lang, Key::GoldAmount, &[&profile.gold]), theme::XP)
        } else {
            continue;
        };
        set_text(&mut text, value);
        if color.0 != tint {
            color.0 = tint;
        }
    }
    for (&BeltSlotIcon(slot), mut image) in &mut icons {
        let (icon, tint) = match profile.satchel.belt.get(slot) {
            Some(potion) => (look(potion).0, slot_line(slot, &profile, lang).1),
            None => (UiIcon::Close, theme::MUTED),
        };
        if let Some(atlas) = image.texture_atlas.as_mut() {
            atlas.index = icon as usize;
        }
        image.color = tint;
    }
}

/// A belt button on the HUD, and the potion it was spawned with.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct BeltButton(usize, PotionId);
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct BeltButtonIcon(usize, PotionId);
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct BeltButtonTimer(usize, PotionId);

/// The run's belt: a round button per potion, placed by [`place_belt`] in
/// a row along the bottom edge (mirrored for left-handed players, clear of
/// the stick, the dash button and the HUD's panels). A run without potions shows none.
fn spawn_belt(mut commands: Commands, belt: Res<RunBelt>, library: Res<SpriteLibrary>) {
    for slot in 0..BELT_SLOTS {
        let Some(potion) = belt.get(slot) else { continue };
        let (icon, tint) = look(potion);
        commands
            .spawn((
                BeltButton(slot, potion),
                DespawnOnExit(GameState::InRun),
                GlobalZIndex(theme::z::HUD),
                Pickable::default(),
                Node {
                    position_type: PositionType::Absolute,
                    border: px(3).all(),
                    border_radius: BorderRadius::MAX,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(theme::PANEL.with_alpha(0.8)),
                BorderColor::all(tint),
            ))
            .with_children(|button| {
                button.spawn((BeltButtonIcon(slot, potion), ui_icon(&library, icon, 2.0, tint)));
                // The key, or a lasting effect's seconds left, above it.
                button.spawn((
                    BeltButtonTimer(slot, potion),
                    label("", font::SMALL, theme::PARCHMENT),
                    text_shadow(font::SMALL),
                    Node { position_type: PositionType::Absolute, ..default() },
                ));
            });
    }
}

/// Keeps the belt buttons where the touch layout puts them, in window
/// pixels (the UI's are scaled by `UiScale`), so they stay thumb-sized on a
/// phone and follow the handedness setting.
fn place_belt(
    scale: Res<UiScale>,
    profile: Res<PlayerProfile>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut buttons: Query<(&BeltButton, &mut Node), Without<BeltButtonTimer>>,
    mut timers: Query<(&BeltButtonTimer, &mut Node), Without<BeltButton>>,
) {
    let layout = PadLayout::for_window_with(window.size(), &profile.settings);
    let radius = layout.potion_radius;
    for (&BeltButton(slot, _), mut node) in &mut buttons {
        let center = layout.potion_centers[slot];
        let wanted = (
            px((center.x - radius) / scale.0),
            px((center.y - radius) / scale.0),
            px(radius * 2.0 / scale.0),
        );
        if (node.left, node.top, node.width) != wanted {
            node.left = wanted.0;
            node.top = wanted.1;
            node.width = wanted.2;
            node.height = wanted.2;
        }
    }
    // Above each button.
    for (_, mut node) in &mut timers {
        if node.bottom != percent(105) {
            node.bottom = percent(105);
        }
    }
}

/// Dims a spent slot or one waiting on the cooldown, and shows a lasting
/// effect's seconds left above its button (or its key on desktop).
fn show_belt(
    belt: Res<RunBelt>,
    effects: Res<PotionEffects>,
    run: Res<RunStats>,
    mode: Res<InputMode>,
    mut icons: Query<(&BeltButtonIcon, &mut ImageNode)>,
    mut borders: Query<(&BeltButton, &mut BorderColor)>,
    mut timers: Query<(&BeltButtonTimer, &mut Text)>,
) {
    let now = run.elapsed;
    let cooling = !effects.ready(now);
    let full = |slot: usize| belt.get(slot).is_some();
    for (&BeltButtonIcon(slot, potion), mut image) in &mut icons {
        let alpha = if !full(slot) {
            0.2
        } else if cooling {
            0.45
        } else {
            1.0
        };
        let tint = look(potion).1.with_alpha(alpha);
        if image.color != tint {
            image.color = tint;
        }
    }
    for (&BeltButton(slot, potion), mut border) in &mut borders {
        let color = if full(slot) && !cooling { look(potion).1 } else { theme::PANEL_BORDER };
        if border.top != color {
            border.set_all(color);
        }
    }
    for (&BeltButtonTimer(slot, potion), mut text) in &mut timers {
        let left = if full(slot) { 0.0 } else { effects.left(potion, now) };
        let line = if left > 0.0 {
            format!("{}", left.ceil() as u32)
        } else if full(slot) && *mode != InputMode::Touch {
            format!("{}", slot + 1)
        } else {
            String::new()
        };
        set_text(&mut text, line);
    }
}

/// Tells the input adapter where the belt buttons are, in logical pixels.
fn place_buttons(
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    buttons: Query<(&BeltButton, &ComputedNode, &UiGlobalTransform, &InheritedVisibility)>,
    mut shown: ResMut<PotionButtons>,
) {
    let scale = window.map_or(1.0, |window| window.scale_factor());
    let mut rects = [None; BELT_SLOTS];
    for (&BeltButton(slot, _), node, transform, visible) in &buttons {
        if visible.get() {
            rects[slot] = Some(Rect::from_center_size(transform.translation / scale, node.size() / scale));
        }
    }
    if shown.0 != rects {
        shown.0 = rects;
    }
}

/// A mouse click on a belt button drinks its potion; fingers go through
/// the input adapter.
fn drink_by_click(
    click: On<PointerClick>,
    buttons: Query<&BeltButton>,
    phase: Option<Res<State<RunPhase>>>,
    mut queue: ResMut<CommandQueue>,
) {
    let fighting = phase.is_some_and(|phase| *phase.get() == RunPhase::Fighting);
    if let Ok(&BeltButton(slot, _)) = buttons.get(click.event_target())
        && !click.pointer.id.is_touch()
        && fighting
    {
        queue.push_back(Command::UsePotion { slot });
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn every_potion_has_its_own_picture() {
        let icons: std::collections::BTreeSet<usize> =
            PotionId::ALL.iter().map(|&potion| look(potion).0 as usize).collect();
        assert_eq!(icons.len(), PotionId::ALL.len());
    }

    #[test]
    fn a_tile_says_when_the_satchel_is_full() {
        let tuning = Tuning::default();
        let mut profile = Profile { gold: 0, ..Profile::default() };
        let (_, color) = price_line(PotionId::FuryFlask, &profile, &tuning, Lang::En);
        assert_eq!(color, theme::MUTED, "short of gold");
        for _ in 0..tuning.potions.stack_cap {
            profile.satchel.add(PotionId::FuryFlask, tuning.potions.stack_cap);
        }
        assert_eq!(price_line(PotionId::FuryFlask, &profile, &tuning, Lang::En).0, "FULL");
    }

    /// A run with potions in its belt starts and shows a button for each:
    /// the buttons once panicked as they were spawned, which froze the game
    /// on the web for everyone who carried a potion.
    #[test]
    fn a_run_with_a_full_belt_shows_a_button_for_each_potion() {
        use bevy::state::app::StatesPlugin;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(emberbound_core::CorePlugin)
            .add_systems(Update, show_belt);
        for potions in PotionId::ALL.windows(BELT_SLOTS) {
            let belt = std::array::from_fn(|slot| Some(potions[slot]));
            app.world_mut().resource_mut::<RunBelt>().0 = emberbound_domain::potions::Belt(belt);
            app.world_mut().run_system_once(spawn_belt).unwrap();
        }
        app.update();
        let mut buttons = app.world_mut().query::<&BeltButton>();
        assert!(buttons.iter(app.world()).count() >= PotionId::ALL.len());
        let mut timers = app.world_mut().query_filtered::<&Text, With<BeltButtonTimer>>();
        assert!(timers.iter(app.world()).all(|text| !text.0.is_empty()), "each shows its key");
    }
}
