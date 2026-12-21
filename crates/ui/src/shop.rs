//! The Shop (#64, #76), reached from the main menu: looks bought with
//! Dragon Scales, and the store's real-money products.
//!
//! On the left the selected hero stands in the look they wear, over the
//! Scales held and how to earn more. On the right, for a hero with skins,
//! a row of outfits (their own look and each skin, shown standing), then
//! a tile for each dye (and one for the hero's own colours): its two
//! colours, its name, and what pressing it does: buy it for its price, wear
//! it, or that it is worn. Buying a look dresses the hero in it at once; a
//! dye bought once can be worn by every hero, a skin only by its own. A dye
//! recolours the hero's own look, so wearing one takes a skin off. Under the tiles, the store's products with exactly
//! what they give; with no store on this platform (`NoStore`, the web
//! build) they read "On mobile soon" and can't be pressed. Back, or the
//! back input, returns to the main menu.

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, GameState, Language, MenuInput, PlayerProfile, SpriteLibrary, dye_colors,
    first_frame_image, hero_cycle, skin_outfit,
};
use emberbound_domain::lexicon::{Key, Lang, text};
use emberbound_domain::looks::{Dye, LookError, Skin};
use emberbound_domain::profile::{HeroId, Profile};
use emberbound_pixelart::{self as pixelart, Rgba};

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuItem, MenuPressed, MenuRow};
use crate::theme::{self, font};
use crate::widgets::{DeviceText, label, panel, say, say_with, set_text, sprite_image, text_shadow};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Shop), spawn_shop)
        .add_systems(Update, (choose, go_back, refresh).chain().run_if(in_state(GameState::Shop)));
}

/// How many times its size an outfit's tile shows the hero standing.
const OUTFIT_SCALE: f32 = 3.0;
/// An outfit's tile: three to a row, as wide as the dye rows together,
/// the hero standing beside the name.
const OUTFIT_WIDTH: f32 = (PRODUCTS_WIDTH - 2.0 * 10.0) / 3.0;
const OUTFIT_HEIGHT: f32 = 84.0;
const OUTFITS_PER_ROW: usize = 3;
/// A dye's tile.
const TILE_WIDTH: f32 = 150.0;
const TILE_HEIGHT: f32 = 118.0;
/// The tiles in a row: two rows hold the hero's own colours and every dye.
const TILES_PER_ROW: usize = 4;
const SWATCH: f32 = 26.0;
const HERO_SCALE: f32 = 8.0;
const PRODUCTS_WIDTH: f32 = 4.0 * TILE_WIDTH + 3.0 * 10.0;
const BACK_WIDTH: f32 = 220.0;

/// What a tile offers: an outfit (the hero's own look, or a skin) or a
/// colour (the hero's own colours, or a dye).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pick {
    Outfit(Option<Skin>),
    Colour(Option<Dye>),
}

/// A tile, and what it offers.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct Tile(Pick);

/// A tile's last line: its price, wear, or worn.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct TileStatus(Pick);

/// The Scales held.
#[derive(Component, Debug, Clone, Copy)]
struct Balance;

/// The screen's Back button.
#[derive(Component, Debug, Clone, Copy)]
struct Back;

/// Every colour tile, the hero's own colours first.
fn tiles() -> impl Iterator<Item = Option<Dye>> {
    std::iter::once(None).chain(Dye::ALL.iter().copied().map(Some))
}

/// The outfit tiles for `hero`: their own look and each of their skins,
/// or none for a hero with no skins yet.
fn outfit_tiles(hero: HeroId) -> Vec<Option<Skin>> {
    let skins: Vec<Option<Skin>> = Skin::of(hero).map(Some).collect();
    if skins.is_empty() { skins } else { std::iter::once(None).chain(skins).collect() }
}

/// Whether the selected hero wears `pick`. A dye shows only on the hero's
/// own look, so no colour is worn while a skin is.
fn is_worn(pick: Pick, profile: &Profile) -> bool {
    let wardrobe = &profile.wardrobe;
    let hero = profile.selected.hero;
    match pick {
        Pick::Outfit(skin) => wardrobe.skin_of(hero) == skin,
        Pick::Colour(dye) => wardrobe.skin_of(hero).is_none() && wardrobe.worn_by(hero) == dye,
    }
}

fn color(rgba: Rgba) -> Color {
    Color::srgba_u8(rgba[0], rgba[1], rgba[2], rgba[3])
}

/// What `pick` reads on its last line, and in what colour.
fn status(pick: Pick, profile: &Profile, lang: Lang) -> (String, Color) {
    // The price of a look not owned yet; `None` for one owned or free.
    let price = match pick {
        Pick::Outfit(Some(skin)) if !profile.wardrobe.owns_skin(skin) => Some(skin.price()),
        Pick::Colour(Some(dye)) if !profile.wardrobe.owns(dye) => Some(dye.price()),
        _ => None,
    };
    match price {
        _ if is_worn(pick, profile) => (say(lang, Key::ShopWorn), theme::MOSS),
        None => (say(lang, Key::ShopWear), theme::PARCHMENT),
        Some(price) if profile.scales >= price => (say_with(lang, Key::ShopBuyFor, &[&price]), theme::XP),
        Some(price) => (say_with(lang, Key::ShopNeedScales, &[&(price - profile.scales)]), theme::MUTED),
    }
}

/// Presses `pick` for the selected hero: wears it, buying it first if it
/// isn't owned and the Scales are there. A colour dresses the hero's own
/// look, so it takes off any skin.
fn press(pick: Pick, profile: &mut Profile) -> Result<(), LookError> {
    let hero = profile.selected.hero;
    let mut scales = profile.scales;
    let wardrobe = &mut profile.wardrobe;
    let worn = match pick {
        Pick::Outfit(skin) => {
            if let Some(skin) = skin.filter(|&skin| !wardrobe.owns_skin(skin)) {
                wardrobe.buy_skin(skin, &mut scales)?;
            }
            wardrobe.wear_skin(hero, skin)
        }
        Pick::Colour(dye) => {
            if let Some(dye) = dye.filter(|&dye| !wardrobe.owns(dye)) {
                wardrobe.buy(dye, &mut scales)?;
            }
            wardrobe.wear(hero, dye).and_then(|()| wardrobe.wear_skin(hero, None))
        }
    };
    profile.scales = scales;
    worn
}

fn spawn_shop(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    mut images: ResMut<Assets<Image>>,
) {
    let lang = language.0;
    let hero = profile.selected.hero;
    let idle = hero_cycle(profile.selected.weapon, false);
    let own = pixelart::own_cloth(idle).unwrap_or(pixelart::dyes::EMBER);
    let outfits = outfit_tiles(hero);
    // Each outfit standing, facing the camera: the hero's own look, or the
    // skin, as it would be worn.
    let stills: Vec<Handle<Image>> = outfits
        .iter()
        .map(|&skin| {
            let sheet = skin
                .and_then(|skin| pixelart::outfit_sheet(idle, skin_outfit(skin)))
                .unwrap_or_else(|| pixelart::sheet(idle));
            images.add(first_frame_image(&sheet))
        })
        .collect();
    let outfit_rows = outfits.len().div_ceil(OUTFITS_PER_ROW);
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
                    let size = library.size(idle) * OUTFIT_SCALE;
                    for (row, chunk) in outfits.chunks(OUTFITS_PER_ROW).enumerate() {
                        list.spawn(Node { column_gap: px(10), ..default() }).with_children(|line| {
                            for (column, &skin) in chunk.iter().enumerate() {
                                let index = row * OUTFITS_PER_ROW + column;
                                let pick = Pick::Outfit(skin);
                                let name = match skin {
                                    Some(skin) => say(lang, Key::SkinName(skin)),
                                    None => say(lang, Key::ShopOwnLook),
                                };
                                let (line_text, line_color) = status(pick, &profile, lang);
                                let still = (
                                    ImageNode::new(stills[index].clone()),
                                    Node {
                                        width: px(size.x),
                                        height: px(size.y),
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                );
                                line.spawn(outfit_button(
                                    pick,
                                    index as u32,
                                    row as u32,
                                    still,
                                    name,
                                    line_text,
                                    line_color,
                                ));
                            }
                        });
                    }
                    let all: Vec<Option<Dye>> = tiles().collect();
                    for (row, chunk) in all.chunks(TILES_PER_ROW).enumerate() {
                        list.spawn(Node { column_gap: px(10), ..default() }).with_children(|line| {
                            for (column, &tile) in chunk.iter().enumerate() {
                                let order = (outfits.len() + row * TILES_PER_ROW + column) as u32;
                                let colours = tile.map_or(own, dye_colors);
                                let name = match tile {
                                    Some(dye) => say(lang, Key::DyeName(dye)),
                                    None => say(lang, Key::ShopOwnColours),
                                };
                                let pick = Pick::Colour(tile);
                                let (line_text, line_color) = status(pick, &profile, lang);
                                line.spawn(tile_button(
                                    pick,
                                    order,
                                    (outfit_rows + row) as u32,
                                    swatches(colours),
                                    name,
                                    line_text,
                                    line_color,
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
                                (outfits.len() + tiles().count()) as u32,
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

/// A dye's two colours side by side.
fn swatches(colours: [Rgba; 2]) -> impl Bundle {
    let swatch = |rgba: Rgba| {
        (
            Node { width: px(SWATCH), height: px(SWATCH), border: px(2).all(), ..default() },
            BackgroundColor(color(rgba)),
            BorderColor::all(theme::NIGHT),
        )
    };
    (Node { column_gap: px(4), ..default() }, children![swatch(colours[0]), swatch(colours[1])])
}

/// A look's tile: what it looks like (a dye's colours, an outfit's hero
/// standing), its name and its last line.
fn tile_button(
    pick: Pick,
    order: u32,
    row: u32,
    look: impl Bundle,
    name: String,
    line: String,
    line_color: Color,
) -> impl Bundle {
    (
        Tile(pick),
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
            look,
            label(name, font::BODY, theme::PARCHMENT),
            (TileStatus(pick), label(line, font::SMALL, line_color)),
        ],
    )
}

/// An outfit's tile: the hero standing in it on the left, its name and
/// its last line on the right.
fn outfit_button(
    pick: Pick,
    order: u32,
    row: u32,
    still: impl Bundle,
    name: String,
    line: String,
    line_color: Color,
) -> impl Bundle {
    (
        Tile(pick),
        MenuItem { order, adjustable: false },
        MenuRow(row),
        Node {
            width: px(OUTFIT_WIDTH),
            height: px(OUTFIT_HEIGHT),
            padding: UiRect::all(px(8)),
            border: px(3).all(),
            align_items: AlignItems::Center,
            column_gap: px(8),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![
            still,
            (
                Node { flex_direction: FlexDirection::Column, row_gap: px(4), flex_shrink: 1.0, ..default() },
                children![
                    label(name, font::SMALL, theme::PARCHMENT),
                    (TileStatus(pick), label(line, font::SMALL, line_color)),
                ],
            ),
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
        } else if let Ok(&Tile(pick)) = tiles.get(press_of.item) {
            let profile = &mut profile.0;
            // A look short of Scales does nothing: its tile says how many.
            if !is_worn(pick, profile) {
                let _ = press(pick, profile);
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
        assert_eq!(press(Pick::Colour(Some(Dye::Royal)), &mut profile), Err(LookError::NotEnoughScales));
        assert_eq!(profile.scales, 25, "nothing spent");
        assert_eq!(press(Pick::Colour(Some(Dye::Frost)), &mut profile), Ok(()));
        assert_eq!(profile.scales, 25 - Dye::Frost.price());
        assert_eq!(profile.wardrobe.worn_by(hero), Some(Dye::Frost));
        // Wearing it again later costs nothing; the own colours are free.
        assert_eq!(press(Pick::Colour(None), &mut profile), Ok(()));
        assert_eq!(press(Pick::Colour(Some(Dye::Frost)), &mut profile), Ok(()));
        assert_eq!(profile.scales, 25 - Dye::Frost.price());
    }

    #[test]
    fn each_tile_says_what_pressing_it_does() {
        let lang = Lang::En;
        let mut profile = profile(30);
        assert_eq!(status(Pick::Colour(None), &profile, lang).0, "WORN");
        assert_eq!(status(Pick::Colour(Some(Dye::Royal)), &profile, lang).0, "BUY: 30 SCALES");
        assert_eq!(status(Pick::Colour(Some(Dye::Night)), &profile, lang).0, "15 SCALES SHORT");
        press(Pick::Colour(Some(Dye::Royal)), &mut profile).unwrap();
        assert_eq!(status(Pick::Colour(Some(Dye::Royal)), &profile, lang).0, "WORN");
        assert_eq!(status(Pick::Colour(None), &profile, lang).0, "WEAR");
    }

    #[test]
    fn a_skin_is_bought_and_worn_and_a_dye_takes_it_off() {
        let lang = Lang::En;
        let mut profile = profile(100);
        profile.selected.hero = HeroId::Warrior;
        let skin = Pick::Outfit(Some(Skin::Ashsteppe));
        assert_eq!(status(Pick::Outfit(None), &profile, lang).0, "WORN");
        assert_eq!(status(skin, &profile, lang).0, format!("BUY: {} SCALES", Skin::Ashsteppe.price()));
        press(skin, &mut profile).unwrap();
        assert_eq!(profile.scales, 100 - Skin::Ashsteppe.price());
        assert_eq!(status(skin, &profile, lang).0, "WORN");
        assert_eq!(status(Pick::Colour(None), &profile, lang).0, "WEAR", "no colour shows on a skin");
        press(Pick::Colour(None), &mut profile).unwrap();
        assert_eq!(profile.wardrobe.skin_of(HeroId::Warrior), None);
        assert_eq!(status(skin, &profile, lang).0, "WEAR", "owned, so free to wear again");
        // Every hero has their own look and skins in the outfit row.
        assert_eq!(outfit_tiles(HeroId::Ranger)[0], None);
        assert!(outfit_tiles(HeroId::Ranger).len() >= 3);
        assert_eq!(outfit_tiles(HeroId::Warrior)[0], None);
    }

    #[test]
    fn the_tiles_fit_two_rows() {
        assert_eq!(tiles().count().div_ceil(TILES_PER_ROW), 2);
    }
}
