//! The Potions screen (#421), where potions are bought with gold and the belt
//! worn into runs is filled.
//!
//! Reached from the camp's Alchemist, the Shop and the hero screen (whose
//! Back it returns to, see [`PotionsReturn`]): the belt's three slots on top,
//! each pressed to step through the potions held (or empty), then a tile for
//! each potion: its picture, name, what it does, how many are held and its
//! price. Pressing a tile buys one. The belt works by itself in a run, which
//! uses up one of each; the HUD only shows it (`crate::hud`).

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, CommandQueue, GameState, Language, MenuInput, PlayerProfile, SpriteLibrary, Tuning,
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
        .add_systems(Update, (choose, go_back, refresh).chain().run_if(in_state(GameState::Potions)));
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
                crate::notch::Edge::Right(24.0),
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

#[cfg(test)]
mod tests {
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
}
