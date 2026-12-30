//! The loadout screen between Play and the run. Heroes stand in a carousel:
//! the one on show in a big card in the middle, their neighbours peeking in
//! either side, smaller and dimmed. Each card shows the hero (idling, and
//! for the one on show striking in their weapon's pose now and then), their
//! name, three stat bars, their signature move and whether they can be
//! picked. Under it, a tile per weapon in the hero's armory, with its icon
//! and, while locked, its price. Under those, Back, an Unlock button while
//! there is something to buy, and Next, focused from the start so a
//! returning player goes on with Enter.
//!
//! Left/right (or a click or tap on a side card, or a swipe) steps
//! the carousel; the cards slide to the next hero. Left/right on the weapon
//! row, or a click or tap on a tile, picks a weapon. A hero and weapon the
//! player owns and the roster can play become the selected loadout at once,
//! sent as a [`Command::SetLoadout`]. Locked ones show their price, and
//! Unlock spends gold; ones the roster cannot play yet show "Coming soon".
//! Next goes on to the dragons (`crate::dragons`); on a pick that cannot
//! be played it shows the selected loadout again instead.
//!
//! The cards, tiles and buttons stay put while the screen changes (only
//! what is inside them is drawn again, and Unlock comes and goes), so the
//! focus and the pointer's hover stay where they were, and every card keeps
//! the same size, so nothing moves as the player steps.

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, CommandQueue, GameCue, GameState, Language, MenuInput, PlayerProfile, SpriteId,
    SpriteLibrary, Tuning, hero_cycle, hero_strike,
};
use emberbound_domain::command::Command;
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::profile::{HeroId, Profile, TESTING_UNLOCK_ALL};
use emberbound_domain::roster::{Roster, WeaponId};
use emberbound_domain::strength;

use crate::carousel::{self, CARD_WIDTH, CardBody, CardDetail, Carousel};
use crate::equipment::EquipmentReturn;
use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuFocus, MenuItem, MenuPressed, MenuRow, RowEntry, StepBy, back_button};
use crate::pad::attack_glyph;
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, TITLE_ROOM, label, say, say_with, set_text, text_shadow, tinted_sprite_image,
    title_beside_back,
};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<UnlockAll>()
        .init_resource::<EquipmentReturn>()
        .init_resource::<BackFromGear>()
        .init_resource::<crate::potions::PotionsReturn>()
        .add_systems(OnEnter(GameState::Heroes), open)
        .add_systems(OnExit(GameState::Heroes), |mut commands: Commands| {
            commands.remove_resource::<Browse>();
            commands.remove_resource::<Carousel>();
        })
        .add_systems(
            Update,
            (choose, go_back, refresh, show_browse, carousel::slide_cards, show_off)
                .chain()
                .run_if(in_state(GameState::Heroes)),
        );
}

/// The hero sprite's magnification on a card, and its idle animation's
/// frames a second.
const PORTRAIT_SCALE: f32 = 6.0;
const PORTRAIT_FPS: f32 = 4.0;
/// Room for the hero (16 x 17 pixels magnified) above their name.
const STAGE_HEIGHT: f32 = 112.0;
/// The hero on show strikes this long after coming to the middle, holds the
/// pose this long, and strikes again after idling this long.
const FIRST_STRIKE_SECONDS: f32 = 0.25;
const STRIKE_SECONDS: f32 = 0.45;
const IDLE_SECONDS: f32 = 2.4;
/// A weapon tile, and its icon's magnification (icons are 16 pixels).
const TILE_WIDTH: f32 = 160.0;
const TILE_HEIGHT: f32 = 100.0;
const ICON_SCALE: f32 = 3.0;
/// Room kept for the signature's blurb (two lines of small text) and the
/// status line (one line of body text), so the card's height never changes.
const BLURB_HEIGHT: f32 = 2.0 * font::SMALL * LINE_HEIGHT;
const STATUS_HEIGHT: f32 = font::BODY * LINE_HEIGHT;
/// Bevy's default line height, as a share of the font size.
const LINE_HEIGHT: f32 = 1.2;
/// What a full stat bar stands for.
const FULL_HEALTH: f32 = 200.0;
const FULL_SPEED: f32 = 120.0;
/// Damage a second of the weapon in hand (`strength::of_weapon`).
const FULL_ATTACK: f32 = 60.0;

/// Set when Equipment is pressed, so the screen reopens with focus there
/// when the Equipment screen's Back returns to it.
#[derive(Resource, Default)]
struct BackFromGear(bool);

/// A part of the screen that can be focused and pressed.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    /// The carousel of heroes.
    Hero,
    /// The armory's tiles.
    Weapon,
    Back,
    Unlock,
    /// To the Equipment screen, whose Back returns here.
    Gear,
    /// To the Potions screen to fill the belt (#421), whose Back returns here.
    Belt,
    Next,
}

impl Row {
    /// Where the part sits in the menu's order, top to bottom and left to
    /// right; Unlock comes and goes before Gear, and Back, in the corner,
    /// comes last.
    fn order(self) -> u32 {
        match self {
            Row::Hero => 0,
            Row::Weapon => 1,
            Row::Unlock => 3,
            Row::Gear => 4,
            Row::Belt => 5,
            Row::Next => 6,
            // The corner pill comes last, after the buttons.
            Row::Back => 7,
        }
    }
}

/// The buttons' [`MenuRow`]: left/right walks along them.
const BUTTON_ROW: MenuRow = MenuRow(0);

/// The hero and weapon on show. They may be ones the player cannot pick
/// (yet); the selected loadout follows them whenever they can be picked.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
struct Browse {
    hero: HeroId,
    weapon: WeaponId,
}

/// Whether every hero, weapon and dragon counts as owned:
/// [`TESTING_UNLOCK_ALL`], which tests can turn off to see the shop.
#[derive(Resource, Debug, Clone, Copy)]
pub(crate) struct UnlockAll(pub(crate) bool);

impl Default for UnlockAll {
    fn default() -> Self {
        UnlockAll(TESTING_UNLOCK_ALL)
    }
}

/// One of the three weapon tiles, by its place in the armory.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
struct WeaponTile(usize);
/// The parts of the screen that change.
#[derive(Component)]
struct ButtonList;
#[derive(Component)]
struct Wallet;
#[derive(Component)]
struct Title;
/// A button's caption.
#[derive(Component)]
struct Caption(Row);

/// What a card or tile was last drawn from; it is drawn again only when
/// this changes (or the tuning does).
#[derive(Component, Debug, Clone, PartialEq, Default)]
struct Drawn(Option<(Browse, bool, String, Lang)>);

/// A hero on a card. The one on show strikes now and then.
#[derive(Component, Debug)]
struct Portrait {
    weapon: WeaponId,
    tint: Color,
    lively: bool,
    striking: bool,
    timer: Timer,
}

/// Whether a hero or weapon can be picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Standing {
    Owned,
    /// Playable, but costs this much gold.
    Locked(u64),
    /// The roster cannot play it yet.
    ComingSoon,
}

/// What picks are judged by: the profile, the roster, and whether
/// everything counts as unlocked for testing.
#[derive(Clone, Copy)]
struct Shop<'a> {
    profile: &'a Profile,
    roster: &'a Roster,
    unlock_all: bool,
}

impl<'a> Shop<'a> {
    fn new(profile: &'a Profile, roster: &'a Roster, unlock_all: UnlockAll) -> Self {
        Shop { profile, roster, unlock_all: unlock_all.0 }
    }

    fn hero(&self, hero: HeroId) -> Standing {
        if !self.roster.is_playable(hero) {
            Standing::ComingSoon
        } else if self.unlock_all || self.profile.owns_hero(hero) {
            Standing::Owned
        } else {
            Standing::Locked(hero.price())
        }
    }

    fn weapon(&self, weapon: WeaponId) -> Standing {
        if !self.roster.is_playable(weapon.hero()) || !self.roster.weapons.contains_key(&weapon) {
            Standing::ComingSoon
        } else if self.unlock_all || self.profile.owns_weapon(weapon) {
            Standing::Owned
        } else {
            Standing::Locked(weapon.price())
        }
    }
}

/// The item `step` places from `current` in `all`, wrapping.
fn cycle<T: Copy + PartialEq>(all: &[T], current: T, step: i32) -> T {
    let at = all.iter().position(|value| *value == current).unwrap_or(0) as i32;
    all[(at + step).rem_euclid(all.len() as i32) as usize]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unlock {
    Hero(HeroId),
    Weapon(WeaponId),
}

impl Browse {
    /// What to show first: the selected loadout.
    fn selected(profile: &Profile) -> Browse {
        Browse { hero: profile.selected.hero, weapon: profile.selected.weapon }
    }

    /// The next or previous hero, with the weapon they would fight with.
    fn step_hero(self, step: i32, profile: &Profile) -> Browse {
        let hero = cycle(HeroId::ALL, self.hero, step);
        let weapon =
            if hero == profile.selected.hero { profile.selected.weapon } else { hero.starting_weapon() };
        Browse { hero, weapon }
    }

    fn step_weapon(self, step: i32) -> Browse {
        Browse { weapon: cycle(&self.hero.armory(), self.weapon, step), ..self }
    }

    fn is_selected(self, profile: &Profile) -> bool {
        (self.hero, self.weapon) == (profile.selected.hero, profile.selected.weapon)
    }

    /// The loadout command that picks what is on show, if it can be picked
    /// and is not picked already.
    fn pick(self, shop: &Shop) -> Option<Command> {
        let owned = shop.hero(self.hero) == Standing::Owned && shop.weapon(self.weapon) == Standing::Owned;
        let selected = shop.profile.selected;
        (owned && !self.is_selected(shop.profile)).then_some(Command::SetLoadout {
            hero: self.hero,
            weapon: Some(self.weapon),
            dragon: selected.dragon,
            realm: selected.realm,
        })
    }

    /// Whether Next can go on with what is on show: it is the selected
    /// loadout, or can become it.
    fn can_begin(self, shop: &Shop) -> bool {
        self.is_selected(shop.profile) || self.pick(shop).is_some()
    }

    /// What the Unlock row buys, and for how much: the hero first, then the
    /// weapon.
    fn to_unlock(self, shop: &Shop) -> Option<(Unlock, u64)> {
        match (shop.hero(self.hero), shop.weapon(self.weapon)) {
            (Standing::Locked(price), _) => Some((Unlock::Hero(self.hero), price)),
            (Standing::Owned, Standing::Locked(price)) => Some((Unlock::Weapon(self.weapon), price)),
            _ => None,
        }
    }

    /// The line under the card, and its colour.
    fn status(self, shop: &Shop, lang: Lang) -> (String, Color) {
        match (shop.hero(self.hero), shop.weapon(self.weapon)) {
            (Standing::ComingSoon, _) | (_, Standing::ComingSoon) => {
                (say(lang, Key::ComingSoon), theme::MUTED)
            }
            (Standing::Locked(price), _) | (_, Standing::Locked(price)) => {
                (say_with(lang, Key::UnlockFor, &[&price]), theme::XP)
            }
            (Standing::Owned, Standing::Owned) if self.is_selected(shop.profile) => {
                (say(lang, Key::Selected), theme::MOSS)
            }
            (Standing::Owned, Standing::Owned) => (String::new(), theme::MUTED),
        }
    }
}

/// The weapon a hero's card shows: the one on show for the hero on show,
/// the selected one for the selected hero, else the hero's own.
fn shown_weapon(hero: HeroId, browse: Browse, profile: &Profile) -> WeaponId {
    if hero == browse.hero {
        browse.weapon
    } else if hero == profile.selected.hero {
        profile.selected.weapon
    } else {
        hero.starting_weapon()
    }
}

/// `hero`'s card in the carousel.
fn hero_index(hero: HeroId) -> usize {
    HeroId::ALL.iter().position(|&each| each == hero).unwrap_or(0)
}

/// Builds the screen's frame; [`refresh`] fills it in and
/// [`carousel::slide_cards`] places the cards.
fn open(
    mut commands: Commands,
    fire: Res<HearthFire>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    library: Res<SpriteLibrary>,
) {
    let browse = Browse::selected(&profile);
    commands.insert_resource(browse);
    let carousel = carousel::spawn(
        &mut commands,
        Carousel::new(HeroId::ALL.len(), hero_index(browse.hero)),
        Row::Hero.order(),
        Row::Hero,
        Drawn::default(),
    );

    let root = commands
        .spawn((
            DespawnOnExit(GameState::Heroes),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(14),
                // Room for Back and the title in the corner above the cards.
                padding: UiRect::top(px(TITLE_ROOM)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(theme::NIGHT),
        ))
        .id();
    commands.entity(root).with_children(|screen| {
        screen.spawn(backdrop(&fire, MENU_DIM));
        screen.spawn((
            crate::notch::Edge::Right(24.0),
            Node { position_type: PositionType::Absolute, top: px(20), right: px(24), ..default() },
            children![(Wallet, label("", font::TITLE, theme::XP), text_shadow(font::TITLE))],
        ));
        screen.spawn((
            Title,
            label("", font::TITLE, theme::EMBER),
            TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
            title_beside_back(),
        ));
        // Back waits in the top-left corner, where a thumb looks for it.
        screen.spawn((Row::Back, back_button(Row::Back.order(), say(language.0, Key::Back), &library)));
    });
    commands.entity(root).add_child(carousel);
    commands.entity(root).with_children(|screen| {
        screen.spawn((
            Row::Weapon,
            MenuItem { order: Row::Weapon.order(), adjustable: true },
            crate::menu::EnterGoesOn,
            Node { padding: px(6).all(), border: px(3).all(), column_gap: px(10), ..default() },
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::PANEL_BORDER),
            children![weapon_tile(0), weapon_tile(1), weapon_tile(2)],
        ));
        screen.spawn((
            ButtonList,
            Node { column_gap: px(14), align_items: AlignItems::Center, ..default() },
            children![
                button(Row::Gear, String::new(), theme::PARCHMENT),
                button(Row::Belt, String::new(), theme::PARCHMENT),
                // Up/down from the tiles lands here, not on Gear.
                (button(Row::Next, String::new(), theme::EMBER), RowEntry)
            ],
        ));
        screen.spawn((
            label("", font::SMALL, theme::MUTED),
            DeviceText { keyboard: Key::MenuKeys, touch: Some(Key::SwipeHint) },
            // It keeps its room, so nothing moves when the wording changes.
            Node { min_height: px(font::SMALL * LINE_HEIGHT), ..default() },
        ));
    });
}

/// An empty weapon tile; [`refresh`] fills it in.
fn weapon_tile(place: usize) -> impl Bundle {
    (
        WeaponTile(place),
        Drawn::default(),
        StepBy(0),
        Node {
            width: px(TILE_WIDTH),
            height: px(TILE_HEIGHT),
            border: px(3).all(),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(2),
            ..default()
        },
        BackgroundColor(theme::NIGHT),
        BorderColor::all(theme::PANEL_BORDER),
    )
}

/// A button with its caption.
fn button(row: Row, caption: String, color: Color) -> impl Bundle {
    let (size, padding) = if row == Row::Next { (font::TITLE, 12) } else { (font::BODY, 10) };
    (
        row,
        MenuItem { order: row.order(), adjustable: false },
        BUTTON_ROW,
        Node {
            min_width: px(150),
            padding: UiRect::axes(px(22), px(padding)),
            border: px(3).all(),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![(Caption(row), label(caption, size, color))],
    )
}

/// A button's caption and its colour.
fn caption(row: Row, browse: Browse, shop: &Shop, lang: Lang) -> (String, Color) {
    match row {
        Row::Unlock => {
            let price = browse.to_unlock(shop).map_or(0, |(_, price)| price);
            let color = if shop.profile.gold >= price { theme::XP } else { theme::MUTED };
            (say_with(lang, Key::UnlockFor, &[&price]), color)
        }
        Row::Next => {
            let color = if browse.can_begin(shop) { theme::EMBER } else { theme::MUTED };
            (say(lang, Key::NextStep), color)
        }
        Row::Back => (say(lang, Key::Back), theme::PARCHMENT),
        Row::Gear => (say(lang, Key::MenuEquipment), theme::PARCHMENT),
        Row::Belt => {
            let filled = shop.profile.satchel.run_belt().potions().count();
            let slots = emberbound_domain::potions::BELT_SLOTS;
            (say_with(lang, Key::PotionBeltCount, &[&filled, &slots]), theme::PARCHMENT)
        }
        Row::Hero | Row::Weapon => (String::new(), theme::PARCHMENT),
    }
}

/// What a hero's card shows: the hero, name, stats, signature and standing.
/// `shown` is the hero with the weapon they hold on it.
fn card(
    shown: Browse,
    lively: bool,
    attack: Option<f32>,
    library: &SpriteLibrary,
    shop: &Shop,
    lang: Lang,
) -> impl Bundle {
    let hero = shown.hero;
    let standing = shop.hero(hero);
    // Heroes the roster cannot play yet are only a silhouette; locked ones
    // stand in the shade.
    let tint = match standing {
        Standing::ComingSoon => theme::PANEL_BORDER,
        Standing::Locked(_) => Color::srgb(0.55, 0.55, 0.62),
        Standing::Owned => Color::WHITE,
    };
    let lively = lively && standing != Standing::ComingSoon;
    let portrait = Portrait {
        weapon: shown.weapon,
        tint,
        lively,
        striking: false,
        timer: Timer::from_seconds(FIRST_STRIKE_SECONDS, TimerMode::Once),
    };
    let spec = shop.roster.heroes.get(&hero).copied();
    let stat = |key: Key, value: Option<f32>, full: f32, color: Color| {
        stat_bar(say(lang, key), value.map_or(0.0, |value| value / full), color)
    };
    let (status, status_color) = shown.status(shop, lang);
    let signature = hero.signature();
    (
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            // A side card shows just its top lines: they sit in the middle.
            justify_content: JustifyContent::Center,
            row_gap: px(6),
            padding: UiRect::axes(px(14), px(10)),
            ..default()
        },
        Pickable::IGNORE,
        children![
            (
                Node {
                    width: percent(100),
                    height: px(STAGE_HEIGHT),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::FlexEnd,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
                children![
                    (
                        portrait,
                        tinted_sprite_image(
                            library,
                            hero_cycle(shown.weapon, false),
                            PORTRAIT_SCALE,
                            PORTRAIT_FPS,
                            tint
                        ),
                    ),
                    // An ember glow under their feet.
                    (
                        Node { width: px(120), height: px(6), ..default() },
                        BackgroundColor(theme::FLAME.with_alpha(0.45)),
                        Pickable::IGNORE,
                    ),
                ],
            ),
            label(say(lang, Key::Hero(hero)), font::TITLE, theme::PARCHMENT),
            (label(say(lang, Key::HeroEpithet(hero)), font::SMALL, theme::MUTED), CardDetail),
            (stat(Key::StatHealth, spec.map(|spec| spec.max_health), FULL_HEALTH, theme::HEALTH), CardDetail),
            (stat(Key::StatSpeed, spec.map(|spec| spec.move_speed), FULL_SPEED, theme::FROST), CardDetail),
            (stat(Key::StatAttack, attack, FULL_ATTACK, theme::FLAME), CardDetail),
            (
                label(
                    format!("{}: {}", say(lang, Key::SignatureMove), say(lang, Key::Signature(signature))),
                    font::SMALL,
                    theme::EMBER
                ),
                CardDetail,
            ),
            (
                label(say(lang, Key::SignatureBlurb(signature)), font::SMALL, theme::MUTED),
                TextLayout::justify(Justify::Center),
                Node { max_width: px(CARD_WIDTH - 36.0), min_height: px(BLURB_HEIGHT), ..default() },
                CardDetail,
            ),
            (label(status, font::BODY, status_color), Node { min_height: px(STATUS_HEIGHT), ..default() }),
        ],
    )
}

/// A stat's name beside a bar filled `0..=1`.
fn stat_bar(name: String, fill: f32, color: Color) -> impl Bundle {
    (
        Node {
            width: px(CARD_WIDTH - 48.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        },
        Pickable::IGNORE,
        children![
            label(name, font::SMALL, theme::MUTED),
            (
                Node { width: px(170), height: px(12), border: px(2).all(), ..default() },
                BackgroundColor(theme::NIGHT),
                BorderColor::all(theme::PANEL_BORDER),
                Pickable::IGNORE,
                children![(
                    Node { width: percent(fill.clamp(0.0, 1.0) * 100.0), height: percent(100), ..default() },
                    BackgroundColor(color),
                    Pickable::IGNORE,
                )],
            ),
        ],
    )
}

/// What a weapon tile shows: the weapon's icon, its name and, while
/// locked, its price.
fn tile_contents(weapon: WeaponId, shop: &Shop, library: &SpriteLibrary, lang: Lang) -> impl Bundle {
    let standing = shop.weapon(weapon);
    let (tint, name_color, price) = match standing {
        Standing::Owned => (Color::WHITE, theme::PARCHMENT, String::new()),
        Standing::Locked(price) => (theme::MUTED, theme::MUTED, say_with(lang, Key::GoldAmount, &[&price])),
        Standing::ComingSoon => (theme::PANEL_BORDER, theme::MUTED, say(lang, Key::ComingSoon)),
    };
    let icon = 16.0 * ICON_SCALE;
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(2),
            ..default()
        },
        Pickable::IGNORE,
        children![
            (
                ImageNode::from_atlas_image(
                    library.image(SpriteId::PadGlyphs),
                    TextureAtlas {
                        layout: library.layout(SpriteId::PadGlyphs),
                        index: attack_glyph(weapon) as usize
                    },
                )
                .with_color(tint),
                Node { width: px(icon), height: px(icon), ..default() },
                Pickable::IGNORE,
            ),
            // Long names wrap onto a second line, centred.
            (
                label(say(lang, Key::Weapon(weapon)), font::SMALL, name_color),
                TextLayout::justify(Justify::Center),
                Node { max_width: px(TILE_WIDTH - 12.0), ..default() },
            ),
            (
                label(price, font::SMALL, theme::XP),
                Node { min_height: px(font::SMALL * LINE_HEIGHT), ..default() }
            ),
        ],
    )
}

#[allow(clippy::too_many_arguments)]
fn choose(
    mut pressed: MessageReader<MenuPressed>,
    input: Res<MenuInput>,
    rows: Query<&Row>,
    browse: Option<ResMut<Browse>>,
    mut profile: ResMut<PlayerProfile>,
    tuning: Res<Tuning>,
    unlock_all: Res<UnlockAll>,
    mut queue: ResMut<CommandQueue>,
    mut equipment_return: ResMut<EquipmentReturn>,
    mut back_from_gear: ResMut<BackFromGear>,
    mut potions_return: ResMut<crate::potions::PotionsReturn>,
    mut screens: MessageWriter<ChangeScreen>,
    mut cues: MessageWriter<GameCue>,
) {
    let Some(mut browse) = browse else { return };
    let mut stepped = false;
    // A finger flicked across the screen: the carousel turns.
    if input.swipe != 0 {
        *browse = browse.step_hero(input.swipe, &profile);
        cues.write(GameCue::UiTap);
        stepped = true;
    }
    for press in pressed.read() {
        let Ok(&row) = rows.get(press.item) else { continue };
        stepped = true;
        match row {
            // On to the dragons, with the pick made below.
            Row::Next if browse.can_begin(&Shop::new(&profile, &tuning.roster, *unlock_all)) => {
                screens.write(ChangeScreen(GameState::Dragons));
            }
            // Nothing to go on with: show what would be played.
            Row::Next => *browse = Browse::selected(&profile),
            // The card or tile already on show.
            Row::Hero | Row::Weapon if press.step == 0 => {}
            Row::Hero => *browse = browse.step_hero(press.step, &profile),
            Row::Weapon => *browse = browse.step_weapon(press.step),
            Row::Unlock => {
                let offer = browse.to_unlock(&Shop::new(&profile, &tuning.roster, *unlock_all));
                // Short of gold: nothing happens, and the profile is untouched.
                match offer.filter(|(_, price)| profile.gold >= *price) {
                    Some((Unlock::Hero(hero), _)) => _ = profile.unlock_hero(hero),
                    Some((Unlock::Weapon(weapon), _)) => _ = profile.unlock_weapon(weapon),
                    None => {}
                }
            }
            // The pick made so far is queued below, so the Equipment screen
            // shows what the gear does to it.
            Row::Gear => {
                equipment_return.0 = GameState::Heroes;
                back_from_gear.0 = true;
                screens.write(ChangeScreen(GameState::Equipment));
            }
            Row::Belt => {
                potions_return.0 = GameState::Heroes;
                screens.write(ChangeScreen(GameState::Potions));
            }
            Row::Back => {
                screens.write(ChangeScreen(GameState::MainMenu));
                return;
            }
        }
    }
    if !stepped {
        return;
    }
    // The latest pick replaces one still waiting.
    queue.retain(|command| !matches!(command, Command::SetLoadout { .. }));
    if let Some(command) = browse.pick(&Shop::new(&profile, &tuning.roster, *unlock_all)) {
        queue.push_back(command);
    }
}

fn go_back(intent: Res<MenuInput>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

type ScreenTexts<'w, 's> = Query<
    'w,
    's,
    (&'static mut Text, &'static mut TextColor, Option<&'static Caption>, Has<Wallet>, Has<Title>),
    Or<(With<Caption>, With<Wallet>, With<Title>)>,
>;

type Tiles<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static WeaponTile,
        &'static mut Drawn,
        &'static mut StepBy,
        &'static mut BorderColor,
        &'static mut BackgroundColor,
    ),
>;

/// Shows what is on show: every card and tile drawn again, the captions in
/// place, and the Unlock button while there is something to buy.
#[allow(clippy::too_many_arguments)]
fn refresh(
    mut commands: Commands,
    browse: Option<Res<Browse>>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    tuning: Res<Tuning>,
    unlock_all: Res<UnlockAll>,
    library: Res<SpriteLibrary>,
    mut bodies: Query<(Entity, &CardBody, &mut Drawn), Without<WeaponTile>>,
    mut tiles: Tiles,
    list: Query<Entity, With<ButtonList>>,
    rows: Query<(Entity, &Row)>,
    mut focus: ResMut<MenuFocus>,
    mut back_from_gear: ResMut<BackFromGear>,
    mut texts: ScreenTexts,
) {
    let Some(browse) = browse else { return };
    let changed = browse.is_changed()
        || profile.is_changed()
        || language.is_changed()
        || tuning.is_changed()
        || unlock_all.is_changed();
    if !changed {
        return;
    }
    let (shop, lang) = (Shop::new(&profile, &tuning.roster, *unlock_all), language.0);

    // The screen opens on Next, so a returning player only presses Enter;
    // back from the Equipment screen, it opens on Equipment.
    let find = |wanted: Row| rows.iter().find(|(_, row)| **row == wanted).map(|(entity, _)| entity);
    if browse.is_added() {
        let first = if std::mem::take(&mut back_from_gear.0) { Row::Gear } else { Row::Next };
        if let Some(begin) = find(first) {
            focus.0 = Some(begin);
        }
    }
    // The Unlock button, first in the button row, while there is something to buy.
    match (browse.to_unlock(&shop), find(Row::Unlock), list.single()) {
        (Some(_), None, Ok(list)) => {
            let (text, color) = caption(Row::Unlock, *browse, &shop, lang);
            // Before Next, which would put the owned loadout back.
            let unlock = commands.spawn((button(Row::Unlock, text, color), RowEntry)).id();
            commands.entity(list).insert_children(0, &[unlock]);
        }
        (None, Some(unlock), _) => {
            if focus.0 == Some(unlock) {
                focus.0 = find(Row::Next);
            }
            commands.entity(unlock).despawn();
        }
        _ => {}
    }

    for (mut text, mut color, row, wallet, title) in &mut texts {
        let shown = if let Some(Caption(row)) = row {
            caption(*row, *browse, &shop, lang)
        } else if wallet {
            (say_with(lang, Key::GoldAmount, &[&profile.gold]), theme::XP)
        } else if title {
            (say(lang, Key::MenuHeroes), theme::EMBER)
        } else {
            continue;
        };
        set_text(&mut text, shown.0);
        color.set_if_neq(TextColor(shown.1));
    }

    // Only what changed is drawn again, so the other cards keep idling.
    for (body, &CardBody(index), mut drawn) in &mut bodies {
        let hero = HeroId::ALL[index];
        let shown = Browse { hero, weapon: shown_weapon(hero, *browse, &profile) };
        let lively = hero == browse.hero;
        let key = Drawn(Some((shown, lively, format!("{:?}", shown.status(&shop, lang)), lang)));
        if *drawn == key && !tuning.is_changed() {
            continue;
        }
        *drawn = key;
        let mut body = commands.entity(body);
        body.despawn_related::<Children>();
        let known = shop.weapon(shown.weapon) != Standing::ComingSoon;
        let attack = known.then(|| strength::of_weapon(&tuning, hero, shown.weapon));
        body.with_child(card(shown, lively, attack, &library, &shop, lang));
    }

    let armory = browse.hero.armory();
    let on_show = armory.iter().position(|&weapon| weapon == browse.weapon).unwrap_or(0);
    for (entity, &WeaponTile(place), mut drawn, mut step, mut border, mut fill) in &mut tiles {
        let Some(&weapon) = armory.get(place) else { continue };
        let lit = place == on_show;
        step.set_if_neq(StepBy(place as i32 - on_show as i32));
        border.set_if_neq(BorderColor::all(if lit { theme::EMBER } else { theme::PANEL_BORDER }));
        fill.set_if_neq(BackgroundColor(if lit { theme::PANEL_FOCUS } else { theme::NIGHT }));
        let shown = Browse { hero: browse.hero, weapon };
        let key = Drawn(Some((shown, false, format!("{:?}", shop.weapon(weapon)), lang)));
        if *drawn == key && !tuning.is_changed() {
            continue;
        }
        *drawn = key;
        let mut tile = commands.entity(entity);
        tile.despawn_related::<Children>();
        tile.with_child(tile_contents(weapon, &shop, &library, lang));
    }
}

/// Puts the hero on show in the middle of the carousel.
fn show_browse(browse: Option<Res<Browse>>, carousel: Option<ResMut<Carousel>>) {
    if let (Some(browse), Some(mut carousel)) = (browse, carousel) {
        let index = hero_index(browse.hero);
        if carousel.on_show != index {
            carousel.on_show = index;
        }
    }
}

/// The hero on show strikes in their weapon's pose for a moment, then idles
/// a while, and again.
fn show_off(
    time: Res<Time>,
    library: Res<SpriteLibrary>,
    mut commands: Commands,
    mut portraits: Query<(Entity, &mut Portrait)>,
) {
    for (entity, mut portrait) in &mut portraits {
        if !portrait.lively || !portrait.timer.tick(time.delta()).just_finished() {
            continue;
        }
        portrait.striking = !portrait.striking;
        let (sprite, hold) = if portrait.striking {
            (hero_strike(portrait.weapon), STRIKE_SECONDS)
        } else {
            (hero_cycle(portrait.weapon, false), IDLE_SECONDS)
        };
        portrait.timer = Timer::from_seconds(hold, TimerMode::Once);
        commands.entity(entity).insert(tinted_sprite_image(
            &library,
            sprite,
            PORTRAIT_SCALE,
            PORTRAIT_FPS,
            portrait.tint,
        ));
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::profile::{DragonId, RealmId};
    use emberbound_domain::roster::WeaponSpec;

    use super::*;
    use crate::carousel::{CarouselCard, SIDE_SCALE};

    /// The shipped roster with the Ranger playable too, and without the
    /// Greatsword and the Wyrmcaller, so one of the Warrior's weapons and
    /// one hero are still to come.
    fn roster() -> Roster {
        let mut roster = Roster::shipped();
        let warrior = roster.heroes[&HeroId::Warrior];
        let longsword = roster.weapons[&WeaponId::Longsword];
        roster.heroes.insert(HeroId::Ranger, warrior);
        roster.weapons.insert(WeaponId::Longbow, WeaponSpec { reach: 140.0, ..longsword });
        roster.weapons.remove(&WeaponId::Greatsword);
        roster.heroes.remove(&HeroId::Wyrmcaller);
        roster
    }

    fn shop<'a>(profile: &'a Profile, roster: &'a Roster) -> Shop<'a> {
        Shop { profile, roster, unlock_all: false }
    }

    #[test]
    fn heroes_and_weapons_the_roster_lacks_are_coming_soon() {
        let (mut profile, roster) = (Profile::default(), roster());
        profile.unlocked_weapons.insert(WeaponId::Spear);
        let shop = shop(&profile, &roster);
        assert_eq!(shop.hero(HeroId::Warrior), Standing::Owned);
        assert_eq!(shop.hero(HeroId::Wyrmcaller), Standing::ComingSoon);
        assert_eq!(shop.weapon(WeaponId::Greatsword), Standing::ComingSoon);
        assert_eq!(shop.weapon(WeaponId::Spear), Standing::Owned);
        assert_eq!(Shop { unlock_all: true, ..shop }.weapon(WeaponId::Longbow), Standing::Owned);
        // The Longbow is listed, the Ranger is not.
        let mut no_ranger = Roster::shipped();
        no_ranger.heroes.remove(&HeroId::Ranger);
        assert_eq!(
            Shop { roster: &no_ranger, unlock_all: true, ..shop }.weapon(WeaponId::Longbow),
            Standing::ComingSoon,
            "a weapon is only as playable as its hero"
        );
    }

    #[test]
    fn stepping_wraps_and_a_new_hero_shows_their_weapon() {
        let profile = Profile::default();
        let browse = Browse::selected(&profile);
        assert_eq!(browse, Browse { hero: HeroId::Warrior, weapon: WeaponId::Longsword });
        let back = browse.step_hero(-1, &profile);
        assert_eq!(back, Browse { hero: HeroId::Wyrmcaller, weapon: WeaponId::BoneStaff });
        assert_eq!(back.step_hero(1, &profile), browse);
        assert_eq!(browse.step_weapon(1).weapon, WeaponId::Greatsword);
        assert_eq!(browse.step_weapon(-1).weapon, WeaponId::Spear);
        assert_eq!(browse.step_weapon(3), browse);
    }

    #[test]
    fn only_owned_playable_picks_become_the_loadout() {
        let (mut profile, roster) = (Profile::default(), roster());
        profile.selected.dragon = DragonId::Rime;
        profile.selected.realm = RealmId::Marsh;
        let locked = shop(&profile, &roster);
        let browse = Browse::selected(&profile);
        assert_eq!(browse.pick(&locked), None, "already selected");
        assert_eq!(browse.step_weapon(-1).pick(&locked), None, "the Spear is not bought");
        let unlocked = Shop { unlock_all: true, ..locked };
        assert_eq!(
            browse.step_weapon(-1).pick(&unlocked),
            Some(Command::SetLoadout {
                hero: HeroId::Warrior,
                weapon: Some(WeaponId::Spear),
                dragon: DragonId::Rime,
                realm: RealmId::Marsh,
            })
        );
        assert_eq!(browse.step_weapon(1).pick(&unlocked), None, "the Greatsword is coming soon");
        let wyrmcaller = Browse { hero: HeroId::Wyrmcaller, weapon: WeaponId::BoneStaff };
        assert_eq!(wyrmcaller.pick(&unlocked), None, "the Wyrmcaller is coming soon");
    }

    #[test]
    fn locked_picks_offer_an_unlock_and_show_their_price() {
        let (mut profile, roster) = (Profile::default(), roster());
        let ranger = Browse { hero: HeroId::Ranger, weapon: WeaponId::Longbow };
        let spear = Browse { hero: HeroId::Warrior, weapon: WeaponId::Spear };
        let soon = Browse { hero: HeroId::Wyrmcaller, weapon: WeaponId::BoneStaff };
        let locked = shop(&profile, &roster);
        assert_eq!(ranger.to_unlock(&locked), Some((Unlock::Hero(HeroId::Ranger), 2_500)));
        assert_eq!(spear.to_unlock(&locked), Some((Unlock::Weapon(WeaponId::Spear), 1_200)));
        assert_eq!(soon.to_unlock(&locked), None, "nothing to buy that cannot be played");
        assert_eq!(ranger.status(&locked, Lang::En).0, "UNLOCK ¤2500");
        assert_eq!(soon.status(&locked, Lang::En).0, "COMING SOON");
        assert_eq!(Browse::selected(&profile).status(&locked, Lang::En), ("SELECTED".into(), theme::MOSS));
        let everything = Shop { unlock_all: true, ..locked };
        assert_eq!(ranger.to_unlock(&everything), None, "everything is unlocked for testing");

        profile.unlocked_heroes = BTreeSet::from([HeroId::Warrior, HeroId::Ranger]);
        assert_eq!(ranger.to_unlock(&shop(&profile, &roster)), None, "bought");
    }

    /// The screen on its own, with a roster where the Warrior's Spear can be
    /// played, and the clock stepping a tenth of a second each update.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<MenuFocus>()
            .add_message::<MenuPressed>()
            .add_plugins((crate::hearth::plugin, plugin))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(100),
            ));
        app.world_mut().resource_mut::<Tuning>().roster = roster();
        app.world_mut().resource_mut::<PlayerProfile>().unlocked_weapons.insert(WeaponId::Spear);
        // The shop as players will see it once testing ends.
        app.insert_resource(UnlockAll(false));
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Heroes);
        app.update();
        app.update();
        app
    }

    fn row(app: &mut App, wanted: Row) -> Option<Entity> {
        let mut rows = app.world_mut().query::<(Entity, &Row)>();
        rows.iter(app.world()).find(|(_, row)| **row == wanted).map(|(entity, _)| entity)
    }

    fn browse(app: &App) -> Browse {
        *app.world().resource::<Browse>()
    }

    fn caption_of(app: &mut App, wanted: Row) -> Option<String> {
        let mut captions = app.world_mut().query::<(&Caption, &Text)>();
        captions.iter(app.world()).find(|(caption, _)| caption.0 == wanted).map(|(_, text)| text.0.clone())
    }

    fn press(app: &mut App, wanted: Row, step: i32) {
        let item = row(app, wanted).unwrap();
        app.world_mut().resource_mut::<MenuFocus>().0 = Some(item);
        app.world_mut().write_message(MenuPressed { item, step });
        app.update();
    }

    #[test]
    fn stepping_the_weapon_picks_it_and_keeps_the_tiles() {
        let mut app = app();
        assert_eq!(browse(&app), Browse { hero: HeroId::Warrior, weapon: WeaponId::Longsword });
        let weapon = row(&mut app, Row::Weapon).unwrap();
        let mut tiles = app.world_mut().query_filtered::<Entity, With<WeaponTile>>();
        let before: Vec<Entity> = tiles.iter(app.world()).collect();
        press(&mut app, Row::Weapon, -1);

        let queue = app.world().resource::<CommandQueue>();
        assert!(
            queue.iter().any(|command| matches!(
                command,
                Command::SetLoadout { hero: HeroId::Warrior, weapon: Some(WeaponId::Spear), .. }
            )),
            "{queue:?}"
        );
        assert_eq!(browse(&app).weapon, WeaponId::Spear);
        // The app's handler carries the pick out; the tiles stay the same entities.
        app.world_mut().resource_mut::<PlayerProfile>().selected.weapon = WeaponId::Spear;
        app.update();
        assert_eq!(tiles.iter(app.world()).collect::<Vec<_>>(), before);
        assert_eq!(app.world().resource::<MenuFocus>().0, Some(weapon));
        assert_eq!(row(&mut app, Row::Unlock), None, "nothing to buy: the Spear is owned");
    }

    #[test]
    fn each_weapon_tile_steps_to_its_weapon() {
        let mut app = app();
        // Longsword, Greatsword, Spear: the Longsword is on show.
        let steps = |app: &mut App| {
            let mut tiles = app.world_mut().query::<(&WeaponTile, &StepBy)>();
            let mut steps: Vec<_> = tiles.iter(app.world()).map(|(tile, step)| (tile.0, step.0)).collect();
            steps.sort();
            steps
        };
        assert_eq!(steps(&mut app), vec![(0, 0), (1, 1), (2, 2)]);
        press(&mut app, Row::Weapon, 2);
        assert_eq!(browse(&app).weapon, WeaponId::Spear);
        assert_eq!(steps(&mut app), vec![(0, -2), (1, -1), (2, 0)]);
        press(&mut app, Row::Weapon, 0);
        assert_eq!(browse(&app).weapon, WeaponId::Spear, "the tile on show stays");
    }

    fn card(app: &mut App, hero: HeroId) -> (StepBy, Visibility, UiTransform) {
        let mut cards = app.world_mut().query::<(&CarouselCard, &StepBy, &Visibility, &UiTransform)>();
        let (_, step, visibility, transform) =
            cards.iter(app.world()).find(|(card, ..)| card.0 == hero_index(hero)).unwrap();
        (*step, *visibility, *transform)
    }

    #[test]
    fn the_carousel_slides_to_the_hero_on_show_with_their_neighbours_beside_them() {
        let mut app = app();
        let (step, visibility, transform) = card(&mut app, HeroId::Warrior);
        assert_eq!((step, visibility, transform.scale), (StepBy(0), Visibility::Inherited, Vec2::ONE));
        // The Wyrmcaller wraps round to the Warrior's left.
        assert_eq!(card(&mut app, HeroId::Wyrmcaller).0, StepBy(-1));
        assert_eq!(card(&mut app, HeroId::Duelist).0, StepBy(1));
        assert_eq!(card(&mut app, HeroId::Ranger).1, Visibility::Hidden, "three away");

        press(&mut app, Row::Hero, 1);
        assert_eq!(browse(&app).hero, HeroId::Duelist);
        let sliding = card(&mut app, HeroId::Duelist).2;
        assert!(sliding.scale.x < 1.0 && sliding.scale.x > SIDE_SCALE, "on the way: {sliding:?}");
        for _ in 0..20 {
            app.update();
        }
        let (step, _, transform) = card(&mut app, HeroId::Duelist);
        assert_eq!((step, transform.translation), (StepBy(0), Val2::px(0.0, 0.0)), "at rest in the middle");
        assert_eq!(card(&mut app, HeroId::Warrior).0, StepBy(-1));
        assert_eq!(card(&mut app, HeroId::Wyrmcaller).1, Visibility::Hidden);
    }

    #[test]
    fn stepping_keeps_the_cards_and_draws_again_only_those_that_changed() {
        let mut app = app();
        let contents = |app: &mut App| {
            let mut bodies = app.world_mut().query::<(&CardBody, &Children)>();
            let mut all: Vec<_> =
                bodies.iter(app.world()).map(|(body, children)| (body.0, children[0])).collect();
            all.sort_by_key(|(index, _)| *index);
            all.into_iter().map(|(index, child)| (HeroId::ALL[index], child)).collect::<Vec<_>>()
        };
        let mut cards = app.world_mut().query_filtered::<Entity, With<CarouselCard>>();
        let before_cards: Vec<Entity> = cards.iter(app.world()).collect();
        let before = contents(&mut app);
        press(&mut app, Row::Hero, 1);
        app.update();
        let after = contents(&mut app);
        assert_eq!(cards.iter(app.world()).collect::<Vec<_>>(), before_cards);
        let redrawn: Vec<HeroId> =
            before.iter().zip(&after).filter(|(old, new)| old.1 != new.1).map(|(old, _)| old.0).collect();
        // The Warrior leaves the middle, the Duelist comes to it.
        assert_eq!(redrawn, vec![HeroId::Warrior, HeroId::Duelist]);
    }

    #[test]
    fn a_swipe_turns_the_carousel() {
        let mut app = app();
        app.world_mut().resource_mut::<MenuInput>().swipe = -1;
        app.update();
        app.world_mut().resource_mut::<MenuInput>().swipe = 0;
        assert_eq!(browse(&app), Browse { hero: HeroId::Wyrmcaller, weapon: WeaponId::BoneStaff });
        press(&mut app, Row::Hero, 0);
        assert_eq!(browse(&app).hero, HeroId::Wyrmcaller, "the card on show stays");
    }

    #[test]
    fn the_hero_on_show_strikes_now_and_then() {
        let mut app = app();
        let strike = app.world().resource::<SpriteLibrary>().image(hero_strike(WeaponId::Longsword));
        let idle = app.world().resource::<SpriteLibrary>().image(hero_cycle(WeaponId::Longsword, false));
        let mut seen = Vec::new();
        for _ in 0..40 {
            app.update();
            let mut portraits = app.world_mut().query::<(&Portrait, &ImageNode)>();
            let lively: Vec<_> = portraits
                .iter(app.world())
                .filter(|(portrait, _)| portrait.lively)
                .map(|(_, image)| image.image.clone())
                .collect();
            assert_eq!(lively.len(), 1, "only the hero on show");
            seen.push(lively[0] == strike);
        }
        let strikes = seen.windows(2).filter(|pair| !pair[0] && pair[1]).count();
        assert!(seen[0] || seen[1] || seen[2], "a strike soon after showing up: {seen:?}");
        assert!(strikes >= 1 && seen.iter().filter(|&&striking| striking).count() < 20, "{seen:?}");
        assert_ne!(strike, idle);
    }

    #[test]
    fn a_locked_hero_is_bought_from_its_unlock_button() {
        let mut app = app();
        press(&mut app, Row::Hero, 3);
        assert_eq!(browse(&app).hero, HeroId::Ranger);
        assert_eq!(caption_of(&mut app, Row::Unlock).as_deref(), Some("UNLOCK ¤2500"));
        assert!(app.world().resource::<CommandQueue>().is_empty(), "a locked hero is not picked");

        press(&mut app, Row::Unlock, 1);
        let profile = app.world().resource::<PlayerProfile>();
        assert!(!profile.owns_hero(HeroId::Ranger) && profile.gold == 0, "too little gold: nothing happens");
        assert_eq!(caption_of(&mut app, Row::Unlock).as_deref(), Some("UNLOCK ¤2500"));

        app.world_mut().resource_mut::<PlayerProfile>().gold = 2_500;
        app.update();
        press(&mut app, Row::Unlock, 1);
        let profile = app.world().resource::<PlayerProfile>();
        assert!(profile.owns_hero(HeroId::Ranger) && profile.gold == 0);
        let queue = app.world().resource::<CommandQueue>();
        assert!(
            queue.iter().any(|command| matches!(
                command,
                Command::SetLoadout { hero: HeroId::Ranger, weapon: Some(WeaponId::Longbow), .. }
            )),
            "{queue:?}"
        );
        app.update();
        assert_eq!(row(&mut app, Row::Unlock), None, "bought");
        let begin = row(&mut app, Row::Next);
        assert_eq!(app.world().resource::<MenuFocus>().0, begin, "its neighbour");
    }

    fn screens(app: &mut App) -> Vec<ChangeScreen> {
        app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
    }

    #[test]
    fn next_is_focused_and_goes_on_to_the_dragons() {
        let mut app = app();
        let next = row(&mut app, Row::Next);
        assert!(next.is_some());
        assert_eq!(app.world().resource::<MenuFocus>().0, next, "Enter alone goes on");
        press(&mut app, Row::Next, 1);
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::Dragons)]);
    }

    #[test]
    fn next_on_a_pick_that_cannot_be_played_shows_the_selected_loadout() {
        let mut app = app();
        press(&mut app, Row::Hero, 4);
        assert_eq!(browse(&app).hero, HeroId::Bastion);
        press(&mut app, Row::Next, 1);
        assert!(screens(&mut app).is_empty());
        assert_eq!(browse(&app), Browse { hero: HeroId::Warrior, weapon: WeaponId::Longsword });
    }

    #[test]
    fn equipment_opens_the_equipment_screen_whose_back_returns_here() {
        let mut app = app();
        assert!(row(&mut app, Row::Gear).is_some());
        press(&mut app, Row::Gear, 1);
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::Equipment)]);
        assert_eq!(*app.world().resource::<EquipmentReturn>(), EquipmentReturn(GameState::Heroes));
    }

    /// Leaves for `away` and comes back to the hero screen.
    fn away_and_back(app: &mut App, away: GameState) {
        app.world_mut().resource_mut::<NextState<GameState>>().set(away);
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Heroes);
        app.update();
        app.update();
    }

    #[test]
    fn back_from_the_equipment_screen_the_focus_is_on_equipment() {
        let mut app = app();
        press(&mut app, Row::Gear, 1);
        away_and_back(&mut app, GameState::Equipment);
        let gear = row(&mut app, Row::Gear);
        assert!(gear.is_some());
        assert_eq!(app.world().resource::<MenuFocus>().0, gear);

        // Any other way back opens on Next again.
        away_and_back(&mut app, GameState::MainMenu);
        let next = row(&mut app, Row::Next);
        assert_eq!(app.world().resource::<MenuFocus>().0, next);
    }

    #[test]
    fn back_returns_to_the_main_menu() {
        let mut app = app();
        app.world_mut().resource_mut::<MenuInput>().back = true;
        app.update();
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::MainMenu)]);
    }
}
