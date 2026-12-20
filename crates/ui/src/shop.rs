//! The Shop (#64, #76), reached from the main menu: looks bought with
//! Dragon Scales, and the store's real-money products.
//!
//! On the left the selected hero stands in the look they wear, over the
//! Scales held and how to earn more. On the right, a tile for each dye (and
//! one for the hero's own colours): its two colours, its name, and what
//! pressing it does: buy it for its price, wear it, or that it is worn.
//! Buying a dye dresses the hero in it at once; a dye bought once can be
//! worn by every hero. Under the tiles, the store's products with exactly
//! what they give; with no store on this platform (`NoStore`, the web
//! build) they read "On mobile soon" and can't be pressed. Back, or the
//! back input, returns to the main menu.

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, GameState, Language, MenuInput, PlayerProfile, SpriteLibrary, dye_colors, hero_cycle,
};
use emberbound_domain::lexicon::{Key, Lang, text};
use emberbound_domain::looks::{Dye, LookError};
use emberbound_domain::profile::Profile;
use emberbound_pixelart::{self as pixelart, Rgba};

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuItem, MenuPressed, MenuRow};
use crate::theme::{self, font};
use crate::widgets::{DeviceText, label, panel, say, say_with, set_text, sprite_image, text_shadow};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Shop), spawn_shop)
        .add_systems(Update, (choose, go_back, refresh).chain().run_if(in_state(GameState::Shop)));
}

/// A dye's tile.
const TILE_WIDTH: f32 = 150.0;
const TILE_HEIGHT: f32 = 118.0;
/// The tiles in a row: two rows hold the hero's own colours and every dye.
const TILES_PER_ROW: usize = 4;
const SWATCH: f32 = 26.0;
const HERO_SCALE: f32 = 8.0;
const PRODUCTS_WIDTH: f32 = 4.0 * TILE_WIDTH + 3.0 * 10.0;
const BACK_WIDTH: f32 = 220.0;

/// What a tile offers: the hero's own colours, or a dye.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct Tile(Option<Dye>);

/// A tile's last line: its price, wear, or worn.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct TileStatus(Option<Dye>);

/// The Scales held.
#[derive(Component, Debug, Clone, Copy)]
struct Balance;

/// The screen's Back button.
#[derive(Component, Debug, Clone, Copy)]
struct Back;

/// Every tile, the hero's own colours first.
fn tiles() -> impl Iterator<Item = Option<Dye>> {
    std::iter::once(None).chain(Dye::ALL.iter().copied().map(Some))
}

fn color(rgba: Rgba) -> Color {
    Color::srgba_u8(rgba[0], rgba[1], rgba[2], rgba[3])
}

/// What `tile` reads on its last line, and in what colour.
fn status(tile: Option<Dye>, profile: &Profile, lang: Lang) -> (String, Color) {
    let hero = profile.selected.hero;
    let worn = profile.wardrobe.worn_by(hero);
    match tile {
        _ if worn == tile => (say(lang, Key::ShopWorn), theme::MOSS),
        None => (say(lang, Key::ShopWear), theme::PARCHMENT),
        Some(dye) if profile.wardrobe.owns(dye) => (say(lang, Key::ShopWear), theme::PARCHMENT),
        Some(dye) if profile.scales >= dye.price() => {
            (say_with(lang, Key::ShopBuyFor, &[&dye.price()]), theme::XP)
        }
        Some(dye) => (say_with(lang, Key::ShopNeedScales, &[&(dye.price() - profile.scales)]), theme::MUTED),
    }
}

/// Presses `tile` for the selected hero: wears it, buying it first if it
/// isn't owned and the Scales are there.
fn press(tile: Option<Dye>, profile: &mut Profile) -> Result<(), LookError> {
    let hero = profile.selected.hero;
    if let Some(dye) = tile
        && !profile.wardrobe.owns(dye)
    {
        let mut scales = profile.scales;
        profile.wardrobe.buy(dye, &mut scales)?;
        profile.scales = scales;
    }
    profile.wardrobe.wear(hero, tile)
}

fn spawn_shop(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
) {
    let lang = language.0;
    let hero = profile.selected.hero;
    let idle = hero_cycle(profile.selected.weapon, false);
    let own = pixelart::own_cloth(idle).unwrap_or(pixelart::dyes::EMBER);
    commands
        .spawn((
            DespawnOnExit(GameState::Shop),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(36),
                ..default()
            },
            BackgroundColor(theme::NIGHT),
        ))
        .with_children(|root| {
            root.spawn(backdrop(&fire, MENU_DIM));
            // The hero in their look, and the Scales.
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(12),
                width: px(300),
                ..default()
            })
            .with_children(|side| {
                side.spawn((
                    label(say(lang, Key::MenuShop), font::HEADLINE, theme::EMBER),
                    TextShadow { color: theme::FLAME, ..text_shadow(font::HEADLINE) },
                ));
                side.spawn(sprite_image(&library, idle, HERO_SCALE, 2.0));
                side.spawn(label(
                    say_with(lang, Key::ShopLooksFor, &[&text(lang, Key::Hero(hero))]),
                    font::BODY,
                    theme::PARCHMENT,
                ));
                side.spawn((
                    Balance,
                    label(say_with(lang, Key::ScalesAmount, &[&profile.scales]), font::TITLE, theme::XP),
                    text_shadow(font::TITLE),
                ));
                side.spawn((
                    label(say(lang, Key::ShopEarnHint), font::SMALL, theme::MUTED),
                    TextLayout::justify(Justify::Center),
                ));
            });
            // The tiles, the products and Back.
            root.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(10), ..default() })
                .with_children(|list| {
                    let all: Vec<Option<Dye>> = tiles().collect();
                    for (row, chunk) in all.chunks(TILES_PER_ROW).enumerate() {
                        list.spawn(Node { column_gap: px(10), ..default() }).with_children(|line| {
                            for (column, &tile) in chunk.iter().enumerate() {
                                let order = (row * TILES_PER_ROW + column) as u32;
                                let colours = tile.map_or(own, dye_colors);
                                let name = match tile {
                                    Some(dye) => say(lang, Key::DyeName(dye)),
                                    None => say(lang, Key::ShopOwnColours),
                                };
                                let (line_text, line_color) = status(tile, &profile, lang);
                                line.spawn(tile_button(
                                    tile, order, row as u32, colours, name, line_text, line_color,
                                ));
                            }
                        });
                    }
                    list.spawn(panel(Node {
                        width: px(PRODUCTS_WIDTH),
                        padding: UiRect::axes(px(16), px(8)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(6),
                        ..default()
                    }))
                    .with_children(|products| {
                        for (name, blurb) in [
                            (Key::ProductPact, Key::ProductPactBlurb),
                            (Key::ProductScales, Key::ProductScalesBlurb),
                        ] {
                            products.spawn(product_row(name, blurb, lang));
                        }
                    });
                    list.spawn(Node {
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|bottom| {
                        bottom.spawn((
                            Back,
                            crate::menu::button(
                                tiles().count() as u32,
                                say(lang, Key::Back),
                                font::BODY,
                                BACK_WIDTH,
                            ),
                        ));
                        bottom.spawn((
                            label("", font::SMALL, theme::MUTED),
                            DeviceText { keyboard: Key::MenuKeys, touch: None },
                        ));
                    });
                });
        });
}

/// A dye's tile: its two colours side by side, its name and its last line.
fn tile_button(
    tile: Option<Dye>,
    order: u32,
    row: u32,
    colours: [Rgba; 2],
    name: String,
    line: String,
    line_color: Color,
) -> impl Bundle {
    let swatch = |rgba: Rgba| {
        (
            Node { width: px(SWATCH), height: px(SWATCH), border: px(2).all(), ..default() },
            BackgroundColor(color(rgba)),
            BorderColor::all(theme::NIGHT),
        )
    };
    (
        Tile(tile),
        MenuItem { order, adjustable: false },
        MenuRow(row),
        Node {
            width: px(TILE_WIDTH),
            height: px(TILE_HEIGHT),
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
            (Node { column_gap: px(4), ..default() }, children![swatch(colours[0]), swatch(colours[1])]),
            label(name, font::BODY, theme::PARCHMENT),
            (TileStatus(tile), label(line, font::SMALL, line_color)),
        ],
    )
}

/// A store product: its name and what it gives on the left, and that it
/// comes on mobile on the right.
fn product_row(name: Key, blurb: Key, lang: Lang) -> impl Bundle {
    (
        Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: px(12),
            ..default()
        },
        children![
            (
                Node { flex_direction: FlexDirection::Column, flex_shrink: 1.0, ..default() },
                children![
                    label(say(lang, name), font::BODY, theme::PARCHMENT),
                    label(say(lang, blurb), font::SMALL, theme::MUTED),
                ],
            ),
            label(say(lang, Key::ShopOnMobile), font::SMALL, theme::EMBER),
        ],
    )
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    tiles: Query<&Tile>,
    back: Query<(), With<Back>>,
    mut profile: ResMut<PlayerProfile>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    for press_of in pressed.read() {
        if back.contains(press_of.item) {
            screens.write(ChangeScreen(GameState::MainMenu));
        } else if let Ok(&Tile(tile)) = tiles.get(press_of.item) {
            let profile = &mut profile.0;
            // A dye short of Scales does nothing: its tile says how many.
            if profile.wardrobe.worn_by(profile.selected.hero) != tile {
                let _ = press(tile, profile);
            }
        }
    }
}

fn go_back(intent: Res<MenuInput>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

/// Keeps the tiles' last lines and the Scales up to date.
fn refresh(
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    mut statuses: Query<(&TileStatus, &mut Text, &mut TextColor), Without<Balance>>,
    mut balance: Query<&mut Text, With<Balance>>,
) {
    if !profile.is_changed() && !language.is_changed() {
        return;
    }
    let lang = language.0;
    for (tile, mut line, mut colour) in &mut statuses {
        let (value, tint) = status(tile.0, &profile, lang);
        set_text(&mut line, value);
        if colour.0 != tint {
            colour.0 = tint;
        }
    }
    for mut text in &mut balance {
        set_text(&mut text, say_with(lang, Key::ScalesAmount, &[&profile.scales]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(scales: u64) -> Profile {
        Profile { scales, ..Profile::default() }
    }

    #[test]
    fn pressing_a_dye_buys_it_and_dresses_the_hero() {
        let mut profile = profile(25);
        let hero = profile.selected.hero;
        assert_eq!(press(Some(Dye::Royal), &mut profile), Err(LookError::NotEnoughScales));
        assert_eq!(profile.scales, 25, "nothing spent");
        assert_eq!(press(Some(Dye::Frost), &mut profile), Ok(()));
        assert_eq!(profile.scales, 25 - Dye::Frost.price());
        assert_eq!(profile.wardrobe.worn_by(hero), Some(Dye::Frost));
        // Wearing it again later costs nothing; the own colours are free.
        assert_eq!(press(None, &mut profile), Ok(()));
        assert_eq!(press(Some(Dye::Frost), &mut profile), Ok(()));
        assert_eq!(profile.scales, 25 - Dye::Frost.price());
    }

    #[test]
    fn each_tile_says_what_pressing_it_does() {
        let lang = Lang::En;
        let mut profile = profile(30);
        assert_eq!(status(None, &profile, lang).0, "WORN");
        assert_eq!(status(Some(Dye::Royal), &profile, lang).0, "BUY: 30 SCALES");
        assert_eq!(status(Some(Dye::Night), &profile, lang).0, "15 SCALES SHORT");
        press(Some(Dye::Royal), &mut profile).unwrap();
        assert_eq!(status(Some(Dye::Royal), &profile, lang).0, "WORN");
        assert_eq!(status(None, &profile, lang).0, "WEAR");
    }

    #[test]
    fn the_tiles_fit_two_rows() {
        assert_eq!(tiles().count().div_ceil(TILES_PER_ROW), 2);
    }
}
