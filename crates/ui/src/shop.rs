//! The Shop (#64, #76), reached from the main menu: looks bought with
//! Dragon Scales, and the store's real-money products.
//!
//! On the left the selected hero stands in the look they wear, over the
//! Scales held and how to earn more. On the right, buttons to the Skins
//! screen (every hero's skins, see [`crate::skins`]) and the Potions screen
//! (bought with gold, see [`crate::potions`]), then a tile for each
//! dye (and one for the hero's own colours): its two colours, its name, and
//! what pressing it does: buy it for its price, wear it, or that it is
//! worn. A dye not owned is tried on first: its first press shows it on
//! the hero, and pressing it again buys it. Buying a dye dresses the hero
//! in it at once; a dye bought once can be worn by every hero. A dye recolours what
//! the hero wears, their own look or a skin, which stays on and remembers
//! its colour; "own colours" gives it back its own. Under the tiles, the store's products with exactly
//! what they give; with no store on this platform (`NoStore`, the web
//! build) they read "On mobile soon" and can't be pressed. Back, or the
//! back input, returns to the main menu.

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, GameState, Language, MenuInput, PlayerProfile, SpriteLibrary, dye_colors, hero_cycle,
    look_sheet, sheet_image, skin_outfit,
};
use emberbound_domain::lexicon::{Key, Lang, text};
use emberbound_domain::looks::{Dye, LookError, Skin};
use emberbound_domain::profile::Profile;
use emberbound_pixelart::{self as pixelart, Rgba};

use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuItem, MenuPressed, MenuRow};
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, centered_label, label, panel, say, say_with, set_text, sprite_image, text_shadow,
    title_beside_back,
};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(GameState::Shop),
        (spawn_shop, |mut commands: Commands| commands.insert_resource(TryOn(None))),
    )
    .add_systems(Update, (choose, go_back, show_try_on, refresh).chain().run_if(in_state(GameState::Shop)));
}

/// The button to the Skins screen: as wide as the dye rows together.
const SKINS_HEIGHT: f32 = 64.0;
/// A dye's tile.
const TILE_WIDTH: f32 = 150.0;
const TILE_HEIGHT: f32 = 118.0;
/// The tiles in a row: two rows hold the hero's own colours and every dye.
const TILES_PER_ROW: usize = 4;
const SWATCH: f32 = 26.0;
const HERO_SCALE: f32 = 8.0;
const PRODUCTS_WIDTH: f32 = 4.0 * TILE_WIDTH + 3.0 * 10.0;

/// What a tile offers: a colour (the hero's own colours, or a dye).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pick {
    Colour(Option<Dye>),
}

/// The button to the Skins screen.
#[derive(Component, Debug, Clone, Copy)]
struct ToSkins;

/// The button to the Potions screen (#421).
#[derive(Component, Debug, Clone, Copy)]
struct ToPotions;

/// A dye not owned, shown on the hero before it is bought.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
struct TryOn(Option<Dye>);

/// The hero standing on the left, in the look they wear or the dye tried on.
#[derive(Component, Debug, Clone, Copy)]
struct ShopHero;

/// Under the hero: the dye tried on, and that pressing it again buys it.
#[derive(Component, Debug, Clone, Copy)]
struct TryOnLine;

/// What pressing a colour tile does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tap {
    /// Show a dye not owned on the hero.
    TryOn(Dye),
    /// Buy it (if it isn't owned) and wear it.
    Wear,
    /// Nothing: it is worn already.
    Nothing,
}

/// What pressing `pick` does while `trying` is tried on: a dye not owned
/// is tried on by the first press and bought by the next; a colour owned
/// is worn at once.
fn tap(pick: Pick, trying: Option<Dye>, profile: &Profile) -> Tap {
    let Pick::Colour(dye) = pick;
    match dye {
        _ if is_worn(pick, profile) => Tap::Nothing,
        Some(dye) if !profile.wardrobe.owns(dye) && trying != Some(dye) => Tap::TryOn(dye),
        _ => Tap::Wear,
    }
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

/// How many skins there are, and how many are owned.
fn skins_owned(profile: &Profile) -> (usize, usize) {
    let owned = Skin::ALL.iter().filter(|&&skin| profile.wardrobe.owns_skin(skin)).count();
    (owned, Skin::ALL.len())
}

/// Whether what the selected hero wears is in `pick`.
fn is_worn(pick: Pick, profile: &Profile) -> bool {
    let Pick::Colour(dye) = pick;
    profile.wardrobe.worn_by(profile.selected.hero) == dye
}

fn color(rgba: Rgba) -> Color {
    Color::srgba_u8(rgba[0], rgba[1], rgba[2], rgba[3])
}

/// What `pick` reads on its last line, and in what colour.
fn status(pick: Pick, profile: &Profile, lang: Lang) -> (String, Color) {
    // The price of a look not owned yet; `None` for one owned or free.
    let price = match pick {
        Pick::Colour(Some(dye)) if !profile.wardrobe.owns(dye) => Some(dye.price()),
        Pick::Colour(_) => None,
    };
    match price {
        _ if is_worn(pick, profile) => (say(lang, Key::ShopWorn), theme::MOSS),
        None => (say(lang, Key::ShopWear), theme::PARCHMENT),
        Some(price) if profile.scales >= price => (say_with(lang, Key::ShopBuyFor, &[&price]), theme::XP),
        Some(price) => (say_with(lang, Key::ShopNeedScales, &[&(price - profile.scales)]), theme::MUTED),
    }
}

/// Presses `pick` for the selected hero: wears it, buying it first if it
/// isn't owned and the Scales are there. A colour goes on what the hero
/// wears, their own look or a skin.
fn press(pick: Pick, profile: &mut Profile) -> Result<(), LookError> {
    let hero = profile.selected.hero;
    let mut scales = profile.scales;
    let wardrobe = &mut profile.wardrobe;
    let Pick::Colour(dye) = pick;
    if let Some(dye) = dye.filter(|&dye| !wardrobe.owns(dye)) {
        wardrobe.buy(dye, &mut scales)?;
    }
    let worn = wardrobe.wear(hero, dye);
    profile.scales = scales;
    worn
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
    // The own colours of what they wear.
    let own = match profile.wardrobe.skin_of(hero) {
        Some(skin) => pixelart::outfit_cloth(skin_outfit(skin)),
        None => pixelart::own_cloth(idle).unwrap_or(pixelart::dyes::EMBER),
    };
    let (owned, skins) = skins_owned(&profile);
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
            // Back in the top-left corner, as on every screen, the title beside it.
            root.spawn((
                label(say(lang, Key::MenuShop), font::TITLE, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
                title_beside_back(),
            ));
            root.spawn((
                Back,
                crate::menu::back_button((2 + tiles().count()) as u32, say(lang, Key::Back), &library),
            ));
            // The hero in their look, and the Scales.
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(12),
                width: px(300),
                ..default()
            })
            .with_children(|side| {
                side.spawn((ShopHero, sprite_image(&library, idle, HERO_SCALE, 2.0)));
                side.spawn((
                    TryOnLine,
                    label("", font::SMALL, theme::EMBER),
                    TextLayout::justify(Justify::Center),
                ));
                side.spawn(centered_label(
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
                    list.spawn(Node { column_gap: px(10), ..default() }).with_children(|line| {
                        line.spawn((
                            ToSkins,
                            shop_button(
                                0,
                                say(lang, Key::MenuSkins),
                                say_with(lang, Key::SkinsOwned, &[&owned, &skins]),
                            ),
                        ));
                        let held: u16 = profile.satchel.held().map(|(_, count)| count).sum();
                        line.spawn((
                            ToPotions,
                            shop_button(
                                1,
                                say(lang, Key::MenuPotions),
                                say_with(lang, Key::PotionsHeld, &[&held]),
                            ),
                        ));
                    });
                    let all: Vec<Option<Dye>> = tiles().collect();
                    for (row, chunk) in all.chunks(TILES_PER_ROW).enumerate() {
                        list.spawn(Node { column_gap: px(10), ..default() }).with_children(|line| {
                            for (column, &tile) in chunk.iter().enumerate() {
                                let order = (2 + row * TILES_PER_ROW + column) as u32;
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
                                    (1 + row) as u32,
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

/// A button to another screen (Skins, Potions): its name, and how much of
/// it is owned. Two sit side by side, as wide as the dye rows together.
fn shop_button(order: u32, name: String, owned: String) -> impl Bundle {
    (
        MenuItem { order, adjustable: false },
        MenuRow(0),
        Node {
            width: px((PRODUCTS_WIDTH - 10.0) / 2.0),
            height: px(SKINS_HEIGHT),
            padding: UiRect::axes(px(16), px(8)),
            border: px(3).all(),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![label(name, font::BODY, theme::EMBER), label(owned, font::SMALL, theme::MUTED)],
    )
}

/// A store product: its name and what it gives on the left, and that it
/// comes on mobile on the right (in the app itself, only that it comes).
fn product_row(name: Key, blurb: Key, lang: Lang) -> impl Bundle {
    let on_mobile = cfg!(any(target_os = "android", target_os = "ios"));
    let soon = if on_mobile { Key::ComingSoon } else { Key::ShopOnMobile };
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
            label(say(lang, soon), font::SMALL, theme::EMBER),
        ],
    )
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    tiles: Query<&Tile>,
    back: Query<(), With<Back>>,
    to_skins: Query<(), With<ToSkins>>,
    to_potions: Query<(), With<ToPotions>>,
    mut profile: ResMut<PlayerProfile>,
    mut trying: ResMut<TryOn>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    for press_of in pressed.read() {
        if back.contains(press_of.item) {
            screens.write(ChangeScreen(GameState::MainMenu));
        } else if to_skins.contains(press_of.item) {
            screens.write(ChangeScreen(GameState::Skins));
        } else if to_potions.contains(press_of.item) {
            screens.write(ChangeScreen(GameState::Potions));
        } else if let Ok(&Tile(pick)) = tiles.get(press_of.item) {
            match tap(pick, trying.0, &profile) {
                Tap::TryOn(dye) => trying.0 = Some(dye),
                Tap::Wear => {
                    // A dye short of Scales stays tried on: its tile says
                    // how many are missing.
                    if press(pick, &mut profile.0).is_ok() {
                        trying.0 = None;
                    }
                }
                Tap::Nothing => trying.0 = None,
            }
        }
    }
}

fn go_back(intent: Res<MenuInput>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

/// Dresses the hero on the left in the dye tried on, or back in the look
/// they wear, and says which dye it is.
fn show_try_on(
    trying: Res<TryOn>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    library: Res<SpriteLibrary>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut hero: Query<&mut ImageNode, With<ShopHero>>,
    mut line: Query<&mut Text, With<TryOnLine>>,
) {
    if !trying.is_changed() && !language.is_changed() {
        return;
    }
    let lang = language.0;
    let idle = hero_cycle(profile.selected.weapon, false);
    if trying.is_changed()
        && let Ok(mut image) = hero.single_mut()
    {
        let index = image.texture_atlas.as_ref().map_or(0, |atlas| atlas.index);
        let (strip, layout) = match trying.0 {
            Some(dye) => {
                let skin = profile.wardrobe.skin_of(profile.selected.hero).map(skin_outfit);
                let (strip, layout) = sheet_image(&look_sheet(idle, skin, Some(dye_colors(dye))));
                (images.add(strip), layouts.add(layout))
            }
            None => (library.image(idle), library.layout(idle)),
        };
        image.image = strip;
        image.texture_atlas = Some(TextureAtlas { layout, index });
    }
    if let Ok(mut text) = line.single_mut() {
        let words = match trying.0 {
            Some(dye) => format!(
                "{}\n{}",
                say_with(lang, Key::ShopTryingOn, &[&say(lang, Key::DyeName(dye))]),
                say(lang, Key::SkinsPressAgain)
            ),
            None => String::new(),
        };
        set_text(&mut text, words);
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

    /// A colour picked while a skin is on recolours the skin; it never
    /// takes it off, and the own colours are the skin's own.
    #[test]
    fn a_dye_colours_the_skin_worn_and_keeps_it_on() {
        let lang = Lang::En;
        let mut profile = profile(200);
        let hero = profile.selected.hero;
        let mut scales = 200;
        let skin = Skin::of(hero).next().unwrap();
        profile.wardrobe.buy_skin(skin, &mut scales).unwrap();
        profile.wardrobe.wear_skin(hero, Some(skin)).unwrap();
        assert_eq!(status(Pick::Colour(None), &profile, lang).0, "WORN", "its own colours");
        let jade = Pick::Colour(Some(Dye::Jade));
        press(jade, &mut profile).unwrap();
        assert_eq!(profile.wardrobe.skin_of(hero), Some(skin));
        assert_eq!(status(jade, &profile, lang).0, "WORN");
        press(Pick::Colour(None), &mut profile).unwrap();
        assert_eq!(profile.wardrobe.skin_of(hero), Some(skin));
        assert_eq!(profile.wardrobe.worn_by(hero), None);
        assert_eq!(skins_owned(&profile), (1, Skin::ALL.len()));
    }

    #[test]
    fn a_dye_not_owned_is_tried_on_before_it_is_bought() {
        let mut profile = profile(25);
        let frost = Pick::Colour(Some(Dye::Frost));
        let royal = Pick::Colour(Some(Dye::Royal));
        // The first press tries it on, the next buys it.
        assert_eq!(tap(frost, None, &profile), Tap::TryOn(Dye::Frost));
        assert_eq!(tap(frost, Some(Dye::Royal), &profile), Tap::TryOn(Dye::Frost));
        assert_eq!(tap(frost, Some(Dye::Frost), &profile), Tap::Wear);
        // Short of Scales, the second press buys nothing.
        assert_eq!(tap(royal, Some(Dye::Royal), &profile), Tap::Wear);
        assert_eq!(press(royal, &mut profile), Err(LookError::NotEnoughScales));
        assert_eq!(profile.scales, 25);
        // An owned dye is worn at once, and the worn one does nothing.
        press(frost, &mut profile).unwrap();
        assert_eq!(tap(frost, None, &profile), Tap::Nothing);
        assert_eq!(tap(Pick::Colour(None), None, &profile), Tap::Wear);
    }

    #[test]
    fn the_tiles_fit_two_rows() {
        assert_eq!(tiles().count().div_ceil(TILES_PER_ROW), 2);
    }
}
