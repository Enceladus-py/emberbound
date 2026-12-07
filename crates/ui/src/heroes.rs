//! The loadout screen between Play and the run: a card for the hero on show
//! (portrait, name, three stat bars, signature move, whether they can be
//! picked), rows to step through the heroes and their armory, and Begin,
//! focused from the start so a returning player starts with Enter. Left/right
//! (or Enter, a click or a tap) steps a row; a hero and weapon the player
//! owns and the roster can play become the selected loadout at once, sent as
//! a [`Command::SetLoadout`]. Locked ones show their price and an Unlock row
//! that spends gold; ones the roster cannot play yet show "Coming soon".
//! Begin throws fuel on the fire and the run starts; on a pick that cannot
//! be played it shows the selected loadout again instead.
//!
//! The rows stay put while the screen changes (only their texts do, and the
//! Unlock row comes and goes), so the focus and the pointer's hover stay on
//! the row they were on. The card and the carousel's dots are drawn again,
//! the card always the same height (its lines that come and go or wrap keep
//! their room), so nothing on the centred screen moves as the player steps.

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, CommandQueue, GameState, Language, MenuInput, PlayerProfile, SpriteLibrary, Tuning,
    hero_cycle,
};
use emberbound_domain::command::Command;
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::profile::{HeroId, Profile, TESTING_UNLOCK_ALL};
use emberbound_domain::roster::{Roster, WeaponId};

use crate::hearth::{HearthFire, backdrop};
use crate::menu::{MenuFocus, MenuItem, MenuPressed, StepBack};
use crate::theme::{self, font};
use crate::widgets::{DeviceText, label, panel, say, say_with, set_text, text_shadow, tinted_sprite_image};

pub(crate) fn plugin(app: &mut App) {
    app.insert_resource(UnlockAll(TESTING_UNLOCK_ALL))
        .add_systems(OnEnter(GameState::Heroes), open)
        .add_systems(OnExit(GameState::Heroes), |mut commands: Commands| {
            commands.remove_resource::<Browse>();
            commands.remove_resource::<Departure>();
        })
        .add_systems(Update, (choose, go_back, refresh, depart).chain().run_if(in_state(GameState::Heroes)));
}

/// Width of the card and of the rows beside it; both fit the 960 design
/// pixel minimum width.
const COLUMN_WIDTH: f32 = 420.0;
/// Room kept for the signature's blurb (two lines of small text) and the
/// status line (one line of body text), so the card's height never changes.
const BLURB_HEIGHT: f32 = 2.0 * font::SMALL * LINE_HEIGHT;
const STATUS_HEIGHT: f32 = font::BODY * LINE_HEIGHT;
/// Bevy's default line height, as a share of the font size.
const LINE_HEIGHT: f32 = 1.2;
/// Room either side of a stepping row's "<" and ">", so a finger finds them.
const ARROW_PADDING: f32 = 12.0;
/// What a full stat bar stands for.
const FULL_HEALTH: f32 = 200.0;
const FULL_SPEED: f32 = 120.0;
const FULL_ARMOR: f32 = 10.0;
/// Seconds between pressing Begin and the run starting, while the fire
/// flares.
const DEPARTURE_SECONDS: f32 = 0.45;
/// Sparks thrown up by Begin.
const BEGIN_SPARKS: usize = 30;

/// Set once Begin is pressed; the run starts when it runs out.
#[derive(Resource)]
struct Departure(Timer);

/// One row beside the card.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Hero,
    Weapon,
    Unlock,
    Begin,
    Back,
}

impl Row {
    /// Where the row sits in the menu's order; Unlock comes and goes
    /// between Weapon and Begin.
    fn order(self) -> u32 {
        match self {
            Row::Hero => 0,
            Row::Weapon => 1,
            Row::Unlock => 2,
            Row::Begin => 3,
            Row::Back => 4,
        }
    }
}

/// The hero and weapon on show. They may be ones the player cannot pick
/// (yet); the selected loadout follows them whenever they can be picked.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
struct Browse {
    hero: HeroId,
    weapon: WeaponId,
}

/// Whether every hero and weapon counts as owned: [`TESTING_UNLOCK_ALL`],
/// which tests can turn off to see the shop.
#[derive(Resource, Debug, Clone, Copy)]
struct UnlockAll(bool);

/// The parts of the screen that change.
#[derive(Component)]
struct CardSlot;
#[derive(Component)]
struct DotsSlot;
#[derive(Component)]
struct RowList;
#[derive(Component)]
struct Wallet;
#[derive(Component)]
struct Title;
/// A row's caption, on its left.
#[derive(Component)]
struct RowName(Row);
/// A row's value, on its right.
#[derive(Component)]
struct RowValue(Row);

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

    /// Whether Begin starts a run with what is on show: it is the selected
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

/// Builds the screen's frame; [`refresh`] fills it in.
fn open(mut commands: Commands, fire: Res<HearthFire>, profile: Res<PlayerProfile>) {
    commands.insert_resource(Browse::selected(&profile));
    let column = || Node { flex_direction: FlexDirection::Column, row_gap: px(8), ..default() };
    commands.spawn((
        DespawnOnExit(GameState::Heroes),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(18),
            ..default()
        },
        BackgroundColor(theme::NIGHT),
        children![
            backdrop(&fire, 0.8),
            (
                Node { position_type: PositionType::Absolute, top: px(20), right: px(24), ..default() },
                children![(Wallet, label("", font::TITLE, theme::XP), text_shadow(font::TITLE))],
            ),
            (
                Title,
                label("", font::HEADLINE, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::HEADLINE) },
            ),
            (
                Node { column_gap: px(28), align_items: AlignItems::FlexStart, ..default() },
                children![
                    (CardSlot, Node::default(), Pickable::IGNORE),
                    (
                        RowList,
                        column(),
                        children![
                            blank_row(Row::Hero),
                            blank_row(Row::Weapon),
                            blank_row(Row::Begin),
                            blank_row(Row::Back)
                        ],
                    ),
                ],
            ),
            (DotsSlot, Node { column_gap: px(10), ..default() }, Pickable::IGNORE),
            (
                label("", font::SMALL, theme::MUTED),
                DeviceText { keyboard: Key::MenuKeys, touch: None },
                // Blank on touch screens; it keeps its room so nothing moves.
                Node { min_height: px(font::SMALL * LINE_HEIGHT), ..default() },
            ),
        ],
    ));
}

/// A row whose texts [`refresh`] fills in the frame it is spawned.
fn blank_row(row: Row) -> impl Bundle {
    let blank = (String::new(), theme::PARCHMENT);
    row_bundle(row, [blank.clone(), blank])
}

/// A row: its caption on the left, its value on the right. A row that steps
/// (Hero, Weapon) frames its value with "<" and ">": pressing the "<" steps
/// back, anywhere else on the row steps on.
fn row_bundle(row: Row, [(name, name_color), (value, value_color)]: [(String, Color); 2]) -> impl Bundle {
    let (size, padding) = if row == Row::Begin { (font::TITLE, 12) } else { (font::BODY, 8) };
    let adjustable = matches!(row, Row::Hero | Row::Weapon);
    // Wide enough to hit with a finger, beside a value that changes width.
    let arrow = |glyph: &'static str| {
        let text = if adjustable { glyph } else { "" };
        let pad = if adjustable { ARROW_PADDING } else { 0.0 };
        (label(text, size, theme::PARCHMENT), Node { padding: UiRect::horizontal(px(pad)), ..default() })
    };
    (
        row,
        MenuItem { order: row.order(), adjustable },
        Node {
            width: px(COLUMN_WIDTH),
            padding: UiRect::axes(px(16), px(padding)),
            border: px(3).all(),
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![
            (RowName(row), label(name, size, name_color)),
            (
                Node { align_items: AlignItems::Center, ..default() },
                Pickable::IGNORE,
                children![
                    (StepBack, arrow("<")),
                    (RowValue(row), label(value, size, value_color)),
                    arrow(">"),
                ],
            ),
        ],
    )
}

/// A row's caption and value, with their colours.
fn row_texts(row: Row, browse: Browse, shop: &Shop, lang: Lang) -> [(String, Color); 2] {
    let value_color =
        |standing: Standing| if standing == Standing::Owned { theme::EMBER } else { theme::MUTED };
    match row {
        Row::Hero => [
            (say(lang, Key::HeroLabel), theme::PARCHMENT),
            (say(lang, Key::Hero(browse.hero)), value_color(shop.hero(browse.hero))),
        ],
        Row::Weapon => [
            (say(lang, Key::ArmoryWeapon), theme::PARCHMENT),
            (say(lang, Key::Weapon(browse.weapon)), value_color(shop.weapon(browse.weapon))),
        ],
        Row::Unlock => {
            let price = browse.to_unlock(shop).map_or(0, |(_, price)| price);
            let color = if shop.profile.gold >= price { theme::XP } else { theme::MUTED };
            [(say_with(lang, Key::UnlockFor, &[&price]), color), (String::new(), color)]
        }
        Row::Begin => {
            let color = if browse.can_begin(shop) { theme::EMBER } else { theme::MUTED };
            [(say(lang, Key::BeginRun), color), (String::new(), color)]
        }
        Row::Back => [(say(lang, Key::Back), theme::PARCHMENT), (String::new(), theme::PARCHMENT)],
    }
}

/// The hero on show: portrait, name, stats, signature and standing.
fn card(browse: Browse, library: &SpriteLibrary, shop: &Shop, lang: Lang) -> impl Bundle {
    let hero = browse.hero;
    // Heroes the roster cannot play yet are only a silhouette.
    let tint = if shop.hero(hero) == Standing::ComingSoon { theme::PANEL_BORDER } else { Color::WHITE };
    let spec = shop.roster.heroes.get(&hero).copied();
    let stat = |key: Key, value: Option<f32>, full: f32, color: Color| {
        stat_bar(say(lang, key), value.map_or(0.0, |value| value / full), color)
    };
    let (status, status_color) = browse.status(shop, lang);
    let signature = hero.signature();
    (
        panel(Node {
            width: px(COLUMN_WIDTH),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(8),
            padding: UiRect::axes(px(16), px(12)),
            ..default()
        }),
        Pickable::IGNORE,
        children![
            tinted_sprite_image(library, hero_cycle(browse.weapon, false), 5.0, 4.0, tint),
            label(say(lang, Key::Hero(hero)), font::TITLE, theme::PARCHMENT),
            label(say(lang, Key::HeroEpithet(hero)), font::SMALL, theme::MUTED),
            stat(Key::StatHealth, spec.map(|spec| spec.max_health), FULL_HEALTH, theme::HEALTH),
            stat(Key::StatSpeed, spec.map(|spec| spec.move_speed), FULL_SPEED, theme::FROST),
            stat(Key::StatArmor, spec.map(|spec| spec.armor), FULL_ARMOR, theme::MOSS),
            (
                Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() },
                children![
                    label(
                        format!(
                            "{}: {}",
                            say(lang, Key::SignatureMove),
                            say(lang, Key::Signature(signature))
                        ),
                        font::BODY,
                        theme::EMBER
                    ),
                    (
                        label(say(lang, Key::SignatureBlurb(signature)), font::SMALL, theme::MUTED),
                        TextLayout::justify(Justify::Center),
                        Node {
                            max_width: px(COLUMN_WIDTH - 40.0),
                            min_height: px(BLURB_HEIGHT),
                            ..default()
                        },
                    ),
                ],
            ),
            (label(status, font::BODY, status_color), Node { min_height: px(STATUS_HEIGHT), ..default() }),
        ],
    )
}

/// A stat's name beside a bar filled `0..=1`.
fn stat_bar(name: String, fill: f32, color: Color) -> impl Bundle {
    (
        Node {
            width: px(COLUMN_WIDTH - 48.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            label(name, font::SMALL, theme::MUTED),
            (
                Node { width: px(220), height: px(12), border: px(2).all(), ..default() },
                BackgroundColor(theme::NIGHT),
                BorderColor::all(theme::PANEL_BORDER),
                children![(
                    Node { width: percent(fill.clamp(0.0, 1.0) * 100.0), height: percent(100), ..default() },
                    BackgroundColor(color),
                )],
            ),
        ],
    )
}

/// One mark per hero, the one on show lit.
fn dot(lit: bool) -> impl Bundle {
    let color = if lit { theme::EMBER } else { theme::PANEL_BORDER };
    (Node { width: px(12), height: px(12), ..default() }, BackgroundColor(color))
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    rows: Query<&Row>,
    browse: Option<ResMut<Browse>>,
    mut profile: ResMut<PlayerProfile>,
    tuning: Res<Tuning>,
    unlock_all: Res<UnlockAll>,
    departure: Option<Res<Departure>>,
    mut fire: ResMut<HearthFire>,
    mut queue: ResMut<CommandQueue>,
    mut screens: MessageWriter<ChangeScreen>,
    mut commands: Commands,
) {
    let Some(mut browse) = browse else { return };
    if departure.is_some() {
        // Setting off: the picks are made.
        pressed.clear();
        return;
    }
    let mut stepped = false;
    for press in pressed.read() {
        let Ok(&row) = rows.get(press.item) else { continue };
        stepped = true;
        match row {
            Row::Begin if browse.can_begin(&Shop::new(&profile, &tuning.roster, *unlock_all)) => {
                fire.flare();
                fire.burst(BEGIN_SPARKS);
                commands.insert_resource(Departure(Timer::from_seconds(DEPARTURE_SECONDS, TimerMode::Once)));
                break;
            }
            // Nothing to begin with what is on show: show what would be played.
            Row::Begin => *browse = Browse::selected(&profile),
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

fn go_back(
    intent: Res<MenuInput>,
    departure: Option<Res<Departure>>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    if intent.back && departure.is_none() {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

fn depart(time: Res<Time>, departure: Option<ResMut<Departure>>, mut screens: MessageWriter<ChangeScreen>) {
    if let Some(mut departure) = departure
        && departure.0.tick(time.delta()).just_finished()
    {
        screens.write(ChangeScreen(GameState::InRun));
    }
}

type ScreenTexts<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        &'static mut TextColor,
        Option<&'static RowName>,
        Option<&'static RowValue>,
        Has<Wallet>,
        Has<Title>,
    ),
    Or<(With<RowName>, With<RowValue>, With<Wallet>, With<Title>)>,
>;

/// Shows what is on show: row texts in place, the Unlock row when there is
/// something to buy, and the card and dots drawn again.
#[allow(clippy::too_many_arguments)]
fn refresh(
    mut commands: Commands,
    browse: Option<Res<Browse>>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    tuning: Res<Tuning>,
    unlock_all: Res<UnlockAll>,
    library: Res<SpriteLibrary>,
    slots: Query<(Entity, Has<CardSlot>), Or<(With<CardSlot>, With<DotsSlot>)>>,
    list: Query<Entity, With<RowList>>,
    rows: Query<(Entity, &Row)>,
    mut focus: ResMut<MenuFocus>,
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

    // The Unlock row, between Weapon and Back, while there is something to buy.
    // The screen opens on Begin, so a returning player only presses Enter.
    if browse.is_added()
        && let Some((begin, _)) = rows.iter().find(|(_, row)| **row == Row::Begin)
    {
        focus.0 = Some(begin);
    }
    let unlock_row = rows.iter().find(|(_, row)| **row == Row::Unlock).map(|(entity, _)| entity);
    match (browse.to_unlock(&shop), unlock_row, list.single()) {
        (Some(_), None, Ok(list)) => {
            let texts = row_texts(Row::Unlock, *browse, &shop, lang);
            let unlock = commands.spawn(row_bundle(Row::Unlock, texts)).id();
            commands.entity(list).insert_children(2, &[unlock]);
        }
        (None, Some(unlock), _) => {
            if focus.0 == Some(unlock) {
                focus.0 = rows.iter().find(|(_, row)| **row == Row::Weapon).map(|(entity, _)| entity);
            }
            commands.entity(unlock).despawn();
        }
        _ => {}
    }

    for (mut text, mut color, name, value, wallet, title) in &mut texts {
        let shown = if let Some(RowName(row)) = name {
            let [name, _] = row_texts(*row, *browse, &shop, lang);
            Some(name)
        } else if let Some(RowValue(row)) = value {
            let [_, value] = row_texts(*row, *browse, &shop, lang);
            Some(value)
        } else if wallet {
            Some((say_with(lang, Key::GoldAmount, &[&profile.gold]), theme::XP))
        } else if title {
            Some((say(lang, Key::MenuHeroes), theme::EMBER))
        } else {
            None
        };
        if let Some((shown, shown_color)) = shown {
            set_text(&mut text, shown);
            color.set_if_neq(TextColor(shown_color));
        }
    }

    for (slot, is_card) in &slots {
        let mut slot = commands.entity(slot);
        slot.despawn_related::<Children>();
        if is_card {
            slot.with_child(card(*browse, &library, &shop, lang));
        } else {
            slot.with_children(|dots| {
                for &hero in HeroId::ALL {
                    dots.spawn(dot(hero == browse.hero));
                }
            });
        }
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
        assert_eq!(ranger.status(&locked, Lang::En).0, "UNLOCK FOR 2500 GOLD");
        assert_eq!(soon.status(&locked, Lang::En).0, "COMING SOON");
        assert_eq!(Browse::selected(&profile).status(&locked, Lang::En), ("SELECTED".into(), theme::MOSS));
        let everything = Shop { unlock_all: true, ..locked };
        assert_eq!(ranger.to_unlock(&everything), None, "everything is unlocked for testing");

        profile.unlocked_heroes = BTreeSet::from([HeroId::Warrior, HeroId::Ranger]);
        assert_eq!(ranger.to_unlock(&shop(&profile, &roster)), None, "bought");
    }

    /// The screen on its own, with a roster where the Warrior's Spear can be
    /// played.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<MenuFocus>()
            .add_message::<MenuPressed>()
            .add_plugins((crate::hearth::plugin, plugin));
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

    fn value(app: &mut App, wanted: Row) -> String {
        let mut values = app.world_mut().query::<(&RowValue, &Text)>();
        values.iter(app.world()).find(|(value, _)| value.0 == wanted).map(|(_, text)| text.0.clone()).unwrap()
    }

    #[test]
    fn stepping_the_weapon_picks_it_and_keeps_the_row() {
        let mut app = app();
        assert_eq!(value(&mut app, Row::Hero), "TAMRIN");
        assert_eq!(value(&mut app, Row::Weapon), "LONGSWORD");
        let weapon = row(&mut app, Row::Weapon).unwrap();
        app.world_mut().resource_mut::<MenuFocus>().0 = Some(weapon);
        app.world_mut().write_message(MenuPressed { item: weapon, step: -1 });
        app.update();

        let queue = app.world().resource::<CommandQueue>();
        assert!(
            queue.iter().any(|command| matches!(
                command,
                Command::SetLoadout { hero: HeroId::Warrior, weapon: Some(WeaponId::Spear), .. }
            )),
            "{queue:?}"
        );
        assert_eq!(value(&mut app, Row::Weapon), "SPEAR");
        // The app's handler carries the pick out; the rows stay the same entities.
        app.world_mut().resource_mut::<PlayerProfile>().selected.weapon = WeaponId::Spear;
        app.update();
        assert_eq!(row(&mut app, Row::Weapon), Some(weapon));
        assert_eq!(app.world().resource::<MenuFocus>().0, Some(weapon));
        assert_eq!(row(&mut app, Row::Unlock), None, "nothing to buy: the Spear is owned");
    }

    fn name(app: &mut App, wanted: Row) -> Option<String> {
        let mut names = app.world_mut().query::<(&RowName, &Text)>();
        names.iter(app.world()).find(|(name, _)| name.0 == wanted).map(|(_, text)| text.0.clone())
    }

    fn press(app: &mut App, wanted: Row, step: i32) {
        let item = row(app, wanted).unwrap();
        app.world_mut().resource_mut::<MenuFocus>().0 = Some(item);
        app.world_mut().write_message(MenuPressed { item, step });
        app.update();
    }

    #[test]
    fn a_locked_hero_is_bought_from_its_unlock_row() {
        let mut app = app();
        let (hero, weapon) = (row(&mut app, Row::Hero).unwrap(), row(&mut app, Row::Weapon).unwrap());
        press(&mut app, Row::Hero, 3);
        assert_eq!(value(&mut app, Row::Hero), "TOZGUN");
        assert_eq!(name(&mut app, Row::Unlock).as_deref(), Some("UNLOCK FOR 2500 GOLD"));
        assert!(app.world().resource::<CommandQueue>().is_empty(), "a locked hero is not picked");

        press(&mut app, Row::Unlock, 1);
        let profile = app.world().resource::<PlayerProfile>();
        assert!(!profile.owns_hero(HeroId::Ranger) && profile.gold == 0, "too little gold: nothing happens");
        assert_eq!(name(&mut app, Row::Unlock).as_deref(), Some("UNLOCK FOR 2500 GOLD"));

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
        assert_eq!(app.world().resource::<MenuFocus>().0, Some(weapon));
        assert_eq!((row(&mut app, Row::Hero), row(&mut app, Row::Weapon)), (Some(hero), Some(weapon)));
    }

    fn screens(app: &mut App) -> Vec<ChangeScreen> {
        app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
    }

    #[test]
    fn begin_is_focused_and_starts_the_run_after_the_flare() {
        let mut app = app();
        let begin = row(&mut app, Row::Begin);
        assert!(begin.is_some());
        assert_eq!(app.world().resource::<MenuFocus>().0, begin, "Enter alone starts a run");
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(100),
        ));
        press(&mut app, Row::Begin, 1);
        assert!(app.world().contains_resource::<Departure>());
        let mut seen = screens(&mut app);
        assert!(!seen.contains(&ChangeScreen(GameState::InRun)), "the fire flares first");
        for _ in 0..8 {
            app.update();
            seen.extend(screens(&mut app));
        }
        assert_eq!(seen, [ChangeScreen(GameState::InRun)]);
    }

    #[test]
    fn begin_on_a_pick_that_cannot_be_played_shows_the_selected_loadout() {
        let mut app = app();
        press(&mut app, Row::Hero, 4);
        assert_eq!(value(&mut app, Row::Hero), "TASKURT");
        press(&mut app, Row::Begin, 1);
        assert!(!app.world().contains_resource::<Departure>());
        assert_eq!(value(&mut app, Row::Hero), "TAMRIN");
        assert_eq!(value(&mut app, Row::Weapon), "LONGSWORD");
    }

    #[test]
    fn back_returns_to_the_main_menu() {
        let mut app = app();
        app.world_mut().resource_mut::<MenuInput>().back = true;
        app.update();
        let screens: Vec<ChangeScreen> =
            app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect();
        assert_eq!(screens, [ChangeScreen(GameState::MainMenu)]);
    }
}
