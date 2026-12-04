//! Hero selection, reached from the main menu: a card for the hero on show
//! (portrait, name, three stat bars, signature move, whether they can be
//! picked) and rows to step through the heroes and their armory. Left/right
//! (or Enter, a click or a tap) steps a row; a hero and weapon the player
//! owns and the roster can play become the selected loadout at once, sent as
//! a [`Command::SetLoadout`]. Locked ones show their price and an Unlock row
//! that spends gold; ones the roster cannot play yet show "Coming soon".

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, CommandQueue, GameState, Language, MenuInput, PlayerProfile, SpriteId, SpriteLibrary,
    Tuning,
};
use emberbound_domain::command::Command;
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::profile::{HeroId, Profile};
use emberbound_domain::roster::{Roster, WeaponId};

use crate::hearth::{HearthFire, backdrop};
use crate::menu::{MenuFocus, MenuItem, MenuPressed};
use crate::theme::{self, font};
use crate::widgets::{DeviceText, label, panel, say, say_with, text_shadow, tinted_sprite_image};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Heroes), open)
        .add_systems(OnExit(GameState::Heroes), |mut commands: Commands| {
            commands.remove_resource::<Browse>();
            commands.remove_resource::<RefocusRow>();
        })
        .add_systems(Update, (choose, go_back, rebuild, refocus).chain().run_if(in_state(GameState::Heroes)));
}

/// Width of the card and of the rows beside it; both fit the 960 design
/// pixel minimum width.
const COLUMN_WIDTH: f32 = 420.0;
/// What a full stat bar stands for.
const FULL_HEALTH: f32 = 200.0;
const FULL_SPEED: f32 = 120.0;
const FULL_ARMOR: f32 = 10.0;

/// One row under the card.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Hero,
    Weapon,
    Unlock,
    Back,
}

/// The hero and weapon on show. They may be ones the player cannot pick
/// (yet); the selected loadout follows them whenever they can be picked.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
struct Browse {
    hero: HeroId,
    weapon: WeaponId,
}

/// The row to focus once the screen is rebuilt.
#[derive(Resource, Debug, Clone, Copy)]
struct RefocusRow(Row);

#[derive(Component)]
struct HeroesRoot;

/// Whether a hero or weapon can be picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Standing {
    Owned,
    /// Playable, but costs this much gold.
    Locked(u64),
    /// The roster cannot play it yet.
    ComingSoon,
}

fn hero_standing(hero: HeroId, profile: &Profile, roster: &Roster) -> Standing {
    if !roster.is_playable(hero) {
        Standing::ComingSoon
    } else if profile.has_hero(hero) {
        Standing::Owned
    } else {
        Standing::Locked(hero.price())
    }
}

fn weapon_standing(weapon: WeaponId, profile: &Profile, roster: &Roster) -> Standing {
    if !roster.is_playable(weapon.hero()) || !roster.weapons.contains_key(&weapon) {
        Standing::ComingSoon
    } else if profile.has_weapon(weapon) {
        Standing::Owned
    } else {
        Standing::Locked(weapon.price())
    }
}

/// The item `step` places from `current` in `all`, wrapping.
fn cycle<T: Copy + PartialEq>(all: &[T], current: T, step: i32) -> T {
    let at = all.iter().position(|value| *value == current).unwrap_or(0) as i32;
    all[(at + step).rem_euclid(all.len() as i32) as usize]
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

    /// The loadout command that picks what is on show, if it can be picked
    /// and is not picked already.
    fn pick(self, profile: &Profile, roster: &Roster) -> Option<Command> {
        let owned = hero_standing(self.hero, profile, roster) == Standing::Owned
            && weapon_standing(self.weapon, profile, roster) == Standing::Owned;
        let selected = profile.selected;
        let new = (self.hero, self.weapon) != (selected.hero, selected.weapon);
        (owned && new).then_some(Command::SetLoadout {
            hero: self.hero,
            weapon: Some(self.weapon),
            dragon: selected.dragon,
            realm: selected.realm,
        })
    }

    /// What the Unlock row buys: the hero first, then the weapon.
    fn to_unlock(self, profile: &Profile, roster: &Roster) -> Option<(Unlock, u64)> {
        match (hero_standing(self.hero, profile, roster), weapon_standing(self.weapon, profile, roster)) {
            (Standing::Locked(price), _) => Some((Unlock::Hero(self.hero), price)),
            (Standing::Owned, Standing::Locked(price)) => Some((Unlock::Weapon(self.weapon), price)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unlock {
    Hero(HeroId),
    Weapon(WeaponId),
}

fn open(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    language: Res<Language>,
) {
    let browse = Browse::selected(&profile);
    commands.insert_resource(browse);
    spawn_screen(&mut commands, browse, &fire, &library, &profile, &tuning.roster, language.0);
}

fn spawn_screen(
    commands: &mut Commands,
    browse: Browse,
    fire: &HearthFire,
    library: &SpriteLibrary,
    profile: &Profile,
    roster: &Roster,
    lang: Lang,
) {
    let unlock = browse.to_unlock(profile, roster);
    let mut rows = vec![Row::Hero, Row::Weapon];
    rows.extend(unlock.map(|_| Row::Unlock));
    rows.push(Row::Back);
    commands
        .spawn((
            HeroesRoot,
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
        ))
        .with_children(|root| {
            root.spawn(backdrop(fire, 0.8));
            root.spawn((
                Node { position_type: PositionType::Absolute, top: px(20), right: px(24), ..default() },
                children![(
                    label(say_with(lang, Key::GoldAmount, &[&profile.gold]), font::TITLE, theme::XP),
                    text_shadow(font::TITLE),
                )],
            ));
            root.spawn((
                label(say(lang, Key::MenuHeroes), font::HEADLINE, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::HEADLINE) },
            ));
            root.spawn(Node { column_gap: px(28), align_items: AlignItems::FlexStart, ..default() })
                .with_children(|columns| {
                    columns.spawn(card(browse, library, profile, roster, lang));
                    columns
                        .spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(8), ..default() })
                        .with_children(|list| {
                            for (order, row) in rows.into_iter().enumerate() {
                                list.spawn(row_bundle(
                                    order as u32,
                                    row,
                                    browse,
                                    unlock,
                                    profile,
                                    roster,
                                    lang,
                                ));
                            }
                        });
                });
            root.spawn(carousel_dots(browse.hero));
            root.spawn((
                label("", font::SMALL, theme::MUTED),
                DeviceText { keyboard: Key::MenuKeys, touch: None },
            ));
        });
}

/// The hero on show: portrait, name, stats, signature and standing.
fn card(
    browse: Browse,
    library: &SpriteLibrary,
    profile: &Profile,
    roster: &Roster,
    lang: Lang,
) -> impl Bundle {
    let hero = browse.hero;
    let standing = hero_standing(hero, profile, roster);
    // Heroes the roster cannot play yet are only a silhouette.
    let tint = if standing == Standing::ComingSoon { theme::PANEL_BORDER } else { Color::WHITE };
    let spec = roster.heroes.get(&hero).copied();
    let stat = |key: Key, value: Option<f32>, full: f32, color: Color| {
        stat_bar(say(lang, key), value.map_or(0.0, |value| value / full), color)
    };
    let selected = (profile.selected.hero, profile.selected.weapon) == (browse.hero, browse.weapon);
    let status = match (standing, weapon_standing(browse.weapon, profile, roster)) {
        (Standing::ComingSoon, _) | (_, Standing::ComingSoon) => say(lang, Key::ComingSoon),
        (Standing::Locked(price), _) | (_, Standing::Locked(price)) => {
            say_with(lang, Key::UnlockFor, &[&price])
        }
        (Standing::Owned, Standing::Owned) if selected => say(lang, Key::Selected),
        (Standing::Owned, Standing::Owned) => String::new(),
    };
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
            tinted_sprite_image(library, SpriteId::HeroIdle, 5.0, 4.0, tint),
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
                        Node { max_width: px(COLUMN_WIDTH - 40.0), ..default() },
                    ),
                ],
            ),
            label(status, font::BODY, if selected { theme::MOSS } else { theme::XP }),
        ],
    )
}

/// A stat's name over a bar filled `0..=1`.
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
fn carousel_dots(shown: HeroId) -> impl Bundle {
    (
        Node { column_gap: px(10), ..default() },
        Pickable::IGNORE,
        Children::spawn(SpawnIter(HeroId::ALL.iter().map(move |&hero| {
            let color = if hero == shown { theme::EMBER } else { theme::PANEL_BORDER };
            (Node { width: px(12), height: px(12), ..default() }, BackgroundColor(color))
        }))),
    )
}

fn row_bundle(
    order: u32,
    row: Row,
    browse: Browse,
    unlock: Option<(Unlock, u64)>,
    profile: &Profile,
    roster: &Roster,
    lang: Lang,
) -> impl Bundle + use<> {
    let stepper = |name: String| format!("<  {name}  >");
    let (name, value) = match row {
        Row::Hero => (say(lang, Key::MenuHeroes), stepper(say(lang, Key::Hero(browse.hero)))),
        Row::Weapon => (say(lang, Key::ArmoryWeapon), stepper(say(lang, Key::Weapon(browse.weapon)))),
        Row::Unlock => {
            let price = unlock.map_or(0, |(_, price)| price);
            (say_with(lang, Key::UnlockFor, &[&price]), String::new())
        }
        Row::Back => (say(lang, Key::Back), String::new()),
    };
    let affordable = unlock.is_some_and(|(_, price)| profile.gold >= price);
    let name_color = match row {
        Row::Unlock if !affordable => theme::MUTED,
        Row::Unlock => theme::XP,
        _ => theme::PARCHMENT,
    };
    let value_color = match row {
        Row::Weapon if weapon_standing(browse.weapon, profile, roster) != Standing::Owned => theme::MUTED,
        Row::Hero if hero_standing(browse.hero, profile, roster) != Standing::Owned => theme::MUTED,
        _ => theme::EMBER,
    };
    (
        row,
        MenuItem { order, adjustable: matches!(row, Row::Hero | Row::Weapon) },
        Node {
            width: px(COLUMN_WIDTH),
            padding: UiRect::axes(px(16), px(8)),
            border: px(3).all(),
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![label(name, font::BODY, name_color), label(value, font::BODY, value_color)],
    )
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    rows: Query<&Row>,
    browse: Option<ResMut<Browse>>,
    mut profile: ResMut<PlayerProfile>,
    tuning: Res<Tuning>,
    mut queue: ResMut<CommandQueue>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    let Some(mut browse) = browse else { return };
    // One press a frame: the screen is rebuilt after it.
    let Some((press, &row)) =
        pressed.read().find_map(|press| rows.get(press.item).ok().map(|row| (press, row)))
    else {
        return;
    };
    match row {
        Row::Hero => *browse = browse.step_hero(press.step, &profile),
        Row::Weapon => *browse = browse.step_weapon(press.step),
        Row::Unlock => match browse.to_unlock(&profile, &tuning.roster) {
            Some((Unlock::Hero(hero), _)) => {
                profile.unlock_hero(hero);
            }
            Some((Unlock::Weapon(weapon), _)) => {
                profile.unlock_weapon(weapon);
            }
            None => {}
        },
        Row::Back => {
            screens.write(ChangeScreen(GameState::MainMenu));
            return;
        }
    }
    if let Some(command) = browse.pick(&profile, &tuning.roster)
        && !queue.has_waiting(&command)
    {
        queue.push_back(command);
    }
}

fn go_back(intent: Res<MenuInput>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

/// What is shown changed (the hero or weapon on show, the profile once a
/// pick or a purchase lands, the language): the screen is built again.
fn rebuild(
    mut commands: Commands,
    browse: Option<Res<Browse>>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    tuning: Res<Tuning>,
    roots: Query<Entity, With<HeroesRoot>>,
    rows: Query<&Row>,
    focus: Res<MenuFocus>,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
) {
    let Some(browse) = browse else { return };
    let changed = browse.is_changed() || profile.is_changed() || language.is_changed() || tuning.is_changed();
    if !changed || browse.is_added() || roots.is_empty() {
        return;
    }
    if let Some(&row) = focus.0.and_then(|item| rows.get(item).ok()) {
        commands.insert_resource(RefocusRow(row));
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    spawn_screen(&mut commands, *browse, &fire, &library, &profile, &tuning.roster, language.0);
}

/// Keeps the focus on the row it was on once the screen is built again.
fn refocus(
    wanted: Option<Res<RefocusRow>>,
    rows: Query<(Entity, &Row)>,
    mut focus: ResMut<MenuFocus>,
    mut commands: Commands,
) {
    let Some(wanted) = wanted else { return };
    if let Some((entity, _)) = rows.iter().find(|(_, row)| **row == wanted.0) {
        focus.0 = Some(entity);
    }
    commands.remove_resource::<RefocusRow>();
}

#[cfg(test)]
mod tests {
    use emberbound_domain::profile::{DragonId, RealmId};
    use emberbound_domain::roster::WeaponSpec;

    use super::*;

    /// The shipped roster with the Ranger and the Spear playable too.
    fn roster() -> Roster {
        let mut roster = Roster::shipped();
        let warrior = roster.heroes[&HeroId::Warrior];
        let longsword = roster.weapons[&WeaponId::Longsword];
        roster.heroes.insert(HeroId::Ranger, warrior);
        roster.weapons.insert(WeaponId::Longbow, longsword);
        roster.weapons.insert(WeaponId::Spear, WeaponSpec { reach: 40.0, ..longsword });
        roster
    }

    #[test]
    fn heroes_and_weapons_the_roster_lacks_are_coming_soon() {
        let (profile, roster) = (Profile::default(), roster());
        assert_eq!(hero_standing(HeroId::Warrior, &profile, &roster), Standing::Owned);
        assert_eq!(hero_standing(HeroId::Bastion, &profile, &roster), Standing::ComingSoon);
        assert_eq!(weapon_standing(WeaponId::Greatsword, &profile, &roster), Standing::ComingSoon);
        assert_eq!(weapon_standing(WeaponId::Spear, &profile, &roster), Standing::Owned);
        assert_eq!(
            weapon_standing(WeaponId::Longbow, &profile, &Roster::shipped()),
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
        let browse = Browse::selected(&profile);
        assert_eq!(browse.pick(&profile, &roster), None, "already selected");
        assert_eq!(
            browse.step_weapon(-1).pick(&profile, &roster),
            Some(Command::SetLoadout {
                hero: HeroId::Warrior,
                weapon: Some(WeaponId::Spear),
                dragon: DragonId::Rime,
                realm: RealmId::Marsh,
            })
        );
        assert_eq!(browse.step_weapon(1).pick(&profile, &roster), None, "the Greatsword is coming soon");
        let bastion = Browse { hero: HeroId::Bastion, weapon: WeaponId::ShieldMace };
        assert_eq!(bastion.pick(&profile, &roster), None, "the Bastion is coming soon");
    }

    #[test]
    fn locked_picks_offer_an_unlock() {
        let (profile, roster) = (Profile::default(), roster());
        let ranger = Browse { hero: HeroId::Ranger, weapon: WeaponId::Longbow };
        let spear = Browse { hero: HeroId::Warrior, weapon: WeaponId::Spear };
        if emberbound_domain::profile::TESTING_UNLOCK_ALL {
            assert_eq!(ranger.to_unlock(&profile, &roster), None, "everything is unlocked for testing");
            assert_eq!(spear.to_unlock(&profile, &roster), None);
        } else {
            assert_eq!(ranger.to_unlock(&profile, &roster), Some((Unlock::Hero(HeroId::Ranger), 2_500)));
            assert_eq!(spear.to_unlock(&profile, &roster), Some((Unlock::Weapon(WeaponId::Spear), 800)));
        }
        let soon = Browse { hero: HeroId::Bastion, weapon: WeaponId::ShieldMace };
        assert_eq!(soon.to_unlock(&profile, &roster), None, "nothing to buy that cannot be played");
    }
}
