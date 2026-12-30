//! The dragon step of picking a loadout, after the hero: a carousel of the
//! dragon friends ([`crate::carousel`]), each card showing the hatchling
//! (in the shade while it is locked, as a silhouette in its element's
//! colour while the roster cannot play it yet), its name, what its breath
//! does, the bond it gives the hero and, while locked, its price. Under it,
//! Back (to the heroes), an Unlock button while the dragon on show can be
//! bought, and Next, focused from the start. The wallet sits top right.
//!
//! A dragon the player owns and the roster can play becomes the selected
//! loadout at once, sent as a [`Command::SetLoadout`] with the hero and
//! weapon already picked. Unlock spends gold ([`Profile::unlock_dragon`]);
//! short of gold it does nothing. Next goes on to the realms
//! (`crate::realms`); on a dragon that cannot be played yet it shows the
//! selected one again instead.
//!
//! Opened by the camp's Dragon keeper ([`DragonsReturn`], #424), the screen
//! stands alone: Back and Done both lead back to the camp, where the dragon
//! picked trots beside the hero.

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, CommandQueue, GameCue, GameState, Language, MenuInput, PlayerProfile, SpriteId,
    SpriteLibrary, Tuning, companion_sprite,
};
use emberbound_domain::command::Command;
use emberbound_domain::companion::{Element, GrowthStage};
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::profile::{DragonId, Loadout, Profile};

use crate::carousel::{self, CARD_WIDTH, CardBody, CardDetail, Carousel};
use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::heroes::UnlockAll;
use crate::menu::{MenuFocus, MenuItem, MenuPressed, MenuRow, RowEntry, back_button};
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, label, say, say_with, set_text, text_shadow, tinted_sprite_image, title_beside_back,
};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<UnlockAll>()
        .init_resource::<DragonsReturn>()
        .add_systems(OnEnter(GameState::Dragons), open)
        .add_systems(OnExit(GameState::Dragons), |mut commands: Commands| {
            commands.remove_resource::<OnShow>();
            commands.remove_resource::<Carousel>();
            commands.insert_resource(DragonsReturn::default());
        })
        .add_systems(
            Update,
            (choose, go_back, refresh, show_dragon, carousel::slide_cards)
                .chain()
                .run_if(in_state(GameState::Dragons)),
        );
}

/// The screen that opened this one on its own (the camp), which Back and Done
/// return to; `None` as a step between the heroes and the realms. Set by
/// whoever opens it, and forgotten as it closes.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct DragonsReturn(pub(crate) Option<GameState>);

/// The hatchling's magnification on a card (it is 12 pixels), and its
/// animation's frames a second.
const PORTRAIT_SCALE: f32 = 9.0;
const PORTRAIT_FPS: f32 = 5.0;
/// Room for the hatchling above its name.
const STAGE_HEIGHT: f32 = 120.0;
/// Room kept for a blurb (two lines of small text), so cards never change
/// height.
const BLURB_HEIGHT: f32 = 2.0 * font::SMALL * LINE_HEIGHT;
const STATUS_HEIGHT: f32 = font::BODY * LINE_HEIGHT;
/// Bevy's default line height, as a share of the font size.
const LINE_HEIGHT: f32 = 1.2;
/// The dragon on show. It may be one that cannot be picked yet; the
/// selected loadout follows it whenever it can.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
struct OnShow(DragonId);

/// A part of the screen that can be focused and pressed.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    /// The carousel of dragons.
    Dragons,
    Back,
    /// Buys the dragon on show; there only while it is locked.
    Unlock,
    Next,
}

impl Part {
    /// Where the part sits in the menu's order; Unlock comes and goes
    /// before Next, and Back, in the corner, comes last.
    fn order(self) -> u32 {
        match self {
            Part::Dragons => 0,
            Part::Unlock => 2,
            Part::Next => 3,
            // The corner pill comes last, after the buttons.
            Part::Back => 4,
        }
    }
}

/// What a card was last drawn from; it is drawn again only when this
/// changes (or the tuning does).
#[derive(Component, Debug, Clone, PartialEq, Default)]
struct Drawn(Option<(Standing, bool, u32, Lang)>);

#[derive(Component)]
struct Title;
#[derive(Component)]
struct Wallet;
/// The row of buttons, which Unlock joins and leaves.
#[derive(Component)]
struct ButtonList;
/// A button's caption.
#[derive(Component)]
struct Caption(Part);

/// Whether a dragon can be picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Standing {
    Owned,
    /// Playable, but costs this much gold.
    Locked(u64),
    /// The roster cannot play it yet.
    ComingSoon,
}

/// Where `dragon` stands: the roster must play it, and the player own it
/// (or everything counts as owned).
fn standing(dragon: DragonId, profile: &Profile, tuning: &Tuning, unlock_all: UnlockAll) -> Standing {
    if !tuning.companions.is_playable(dragon) {
        Standing::ComingSoon
    } else if unlock_all.0 || profile.owns_dragon(dragon) {
        Standing::Owned
    } else {
        Standing::Locked(dragon.price())
    }
}

/// Whether `dragon` can be picked: the roster plays it and the player has it.
fn playable(dragon: DragonId, profile: &Profile, tuning: &Tuning, unlock_all: UnlockAll) -> bool {
    standing(dragon, profile, tuning, unlock_all) == Standing::Owned
}

/// `dragon`'s card in the carousel.
fn dragon_index(dragon: DragonId) -> usize {
    DragonId::ALL.iter().position(|&each| each == dragon).unwrap_or(0)
}

/// The colour of an element: the glow under a hatchling, and the shade of
/// one still to come.
fn element_color(element: Element) -> Color {
    match element {
        Element::Fire => theme::FLAME,
        Element::Frost => theme::FROST,
        Element::Storm => Color::srgb_u8(0xa0, 0x7c, 0xe8),
        Element::Earth => theme::MOSS,
        Element::Shadow => Color::srgb_u8(0x6a, 0x5a, 0x8c),
        Element::Radiant => theme::XP,
    }
}

impl OnShow {
    /// The loadout command that picks the dragon on show over `base`, if it
    /// can be picked and is not picked already.
    fn pick(
        self,
        base: Loadout,
        profile: &Profile,
        tuning: &Tuning,
        unlock_all: UnlockAll,
    ) -> Option<Command> {
        (playable(self.0, profile, tuning, unlock_all) && base.dragon != self.0).then_some(
            Command::SetLoadout {
                hero: base.hero,
                weapon: Some(base.weapon),
                dragon: self.0,
                realm: base.realm,
            },
        )
    }
}

/// The loadout a run would start with: the latest pick still waiting in
/// the queue (the hero screen's, which the command handler may not have
/// carried out yet), else the selected one.
pub(crate) fn waiting(queue: &CommandQueue, profile: &Profile) -> Loadout {
    queue
        .iter()
        .rev()
        .find_map(|command| match *command {
            Command::SetLoadout { hero, weapon, dragon, realm } => {
                Some(Loadout::new(hero, weapon, dragon, realm))
            }
            _ => None,
        })
        .unwrap_or(profile.selected)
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
    let on_show = OnShow(profile.selected.dragon);
    commands.insert_resource(on_show);
    let carousel = carousel::spawn(
        &mut commands,
        Carousel::new(DragonId::ALL.len(), dragon_index(on_show.0)),
        Part::Dragons.order(),
        Part::Dragons,
        Drawn::default(),
    );
    let root = commands
        .spawn((
            DespawnOnExit(GameState::Dragons),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(14),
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
        screen.spawn((Part::Back, back_button(Part::Back.order(), say(language.0, Key::Back), &library)));
    });
    commands.entity(root).add_child(carousel);
    commands.entity(root).with_children(|screen| {
        screen.spawn((
            ButtonList,
            Node { column_gap: px(14), align_items: AlignItems::Center, ..default() },
            children![(button(Part::Next, (String::new(), theme::EMBER)), RowEntry)],
        ));
        screen.spawn((
            label("", font::SMALL, theme::MUTED),
            DeviceText { keyboard: Key::MenuKeys, touch: Some(Key::SwipeHint) },
            Node { min_height: px(font::SMALL * LINE_HEIGHT), ..default() },
        ));
    });
}

/// A button with its caption; [`refresh`] keeps the caption up to date.
fn button(part: Part, (caption, color): (String, Color)) -> impl Bundle {
    let (size, padding) = if part == Part::Next { (font::TITLE, 12) } else { (font::BODY, 10) };
    (
        part,
        MenuItem { order: part.order(), adjustable: false },
        MenuRow(0),
        Node {
            min_width: px(150),
            padding: UiRect::axes(px(22), px(padding)),
            border: px(3).all(),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![(Caption(part), label(caption, size, color))],
    )
}

/// What a dragon's card shows: the hatchling, its name, breath and bond,
/// and whether it can be picked (or what it costs).
/// The bond's hearts, up the card's right edge beside the dragon: those not
/// won yet are dark.
fn hearts_row(hearts: u32, most: u32, library: &SpriteLibrary) -> impl Bundle + use<> {
    let row: Vec<_> = (0..most)
        .map(|heart| {
            let tint = if heart < hearts { Color::WHITE } else { Color::srgba(0.55, 0.6, 0.8, 0.45) };
            tinted_sprite_image(library, SpriteId::Heart, 3.0, 2.0, tint)
        })
        .collect();
    (
        CardDetail,
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            right: px(12),
            flex_direction: FlexDirection::ColumnReverse,
            row_gap: px(4),
            ..default()
        },
        Pickable::IGNORE,
        Children::spawn(SpawnIter(row.into_iter())),
    )
}

fn card(
    dragon: DragonId,
    standing: Standing,
    selected: bool,
    // The hearts of the bond with it, and the most there are (#650).
    (hearts, most): (u32, u32),
    library: &SpriteLibrary,
    lang: Lang,
) -> impl Bundle {
    let (tint, status, status_color) = match standing {
        Standing::ComingSoon => {
            (element_color(dragon.element()).darker(0.6), say(lang, Key::ComingSoon), theme::MUTED)
        }
        Standing::Locked(price) => {
            (Color::srgb(0.55, 0.55, 0.62), say_with(lang, Key::UnlockFor, &[&price]), theme::XP)
        }
        Standing::Owned if selected => (Color::WHITE, say(lang, Key::Selected), theme::MOSS),
        Standing::Owned => (Color::WHITE, String::new(), theme::MUTED),
    };
    let heading = |key: Key| label(say(lang, key), font::SMALL, theme::EMBER);
    let blurb = |key: Key| {
        (
            label(say(lang, key), font::SMALL, theme::MUTED),
            TextLayout::justify(Justify::Center),
            Node { max_width: px(CARD_WIDTH - 36.0), min_height: px(BLURB_HEIGHT), ..default() },
        )
    };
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
                    tinted_sprite_image(
                        library,
                        companion_sprite(dragon, GrowthStage::Hatchling),
                        PORTRAIT_SCALE,
                        PORTRAIT_FPS,
                        tint
                    ),
                    // A glow of its element under it.
                    (
                        Node { width: px(110), height: px(6), ..default() },
                        BackgroundColor(element_color(dragon.element()).with_alpha(0.45)),
                        Pickable::IGNORE,
                    ),
                ],
            ),
            hearts_row(hearts, most, library),
            label(say(lang, Key::Companion(dragon)), font::TITLE, theme::PARCHMENT),
            // The cards peeking in show just who each dragon is (#340).
            (label(say(lang, Key::CompanionEpithet(dragon)), font::SMALL, theme::MUTED), CardDetail),
            (heading(Key::BreathLabel), CardDetail),
            (blurb(Key::BreathBlurb(dragon.breath())), CardDetail),
            (heading(Key::BondLabel), CardDetail),
            (blurb(Key::BondBlurb(dragon.bond_perk())), CardDetail),
            (label(status, font::BODY, status_color), Node { min_height: px(STATUS_HEIGHT), ..default() }),
        ],
    )
}

#[allow(clippy::too_many_arguments)]
fn choose(
    mut pressed: MessageReader<MenuPressed>,
    input: Res<MenuInput>,
    parts: Query<&Part>,
    on_show: Option<ResMut<OnShow>>,
    mut profile: ResMut<PlayerProfile>,
    tuning: Res<Tuning>,
    unlock_all: Res<UnlockAll>,
    mut queue: ResMut<CommandQueue>,
    mut screens: MessageWriter<ChangeScreen>,
    mut cues: MessageWriter<GameCue>,
    back_to: Res<DragonsReturn>,
) {
    let Some(mut on_show) = on_show else { return };
    let step = |dragon: DragonId, by: i32| {
        let at = dragon_index(dragon) as i32 + by;
        DragonId::ALL[at.rem_euclid(DragonId::ALL.len() as i32) as usize]
    };
    let mut stepped = false;
    if input.swipe != 0 {
        on_show.0 = step(on_show.0, input.swipe);
        cues.write(GameCue::UiTap);
        stepped = true;
    }
    for press in pressed.read() {
        let Ok(&part) = parts.get(press.item) else { continue };
        stepped = true;
        match part {
            // On to the realms, with the pick made below.
            Part::Next if playable(on_show.0, &profile, &tuning, *unlock_all) => {
                screens.write(ChangeScreen(back_to.0.unwrap_or(GameState::Realms)));
            }
            // Nothing to go on with: show the dragon that would come along.
            Part::Next => on_show.0 = profile.selected.dragon,
            Part::Dragons => on_show.0 = step(on_show.0, press.step),
            // Short of gold: nothing happens, and the profile is untouched.
            Part::Unlock => {
                if let Standing::Locked(price) = standing(on_show.0, &profile, &tuning, *unlock_all)
                    && profile.gold >= price
                {
                    profile.unlock_dragon(on_show.0);
                }
            }
            Part::Back => {
                screens.write(ChangeScreen(back_to.0.unwrap_or(GameState::Heroes)));
                return;
            }
        }
    }
    if !stepped {
        return;
    }
    // The latest pick replaces one still waiting, keeping its hero and
    // weapon; with nothing to pick, a waiting hero pick stays.
    if let Some(command) = on_show.pick(waiting(&queue, &profile), &profile, &tuning, *unlock_all) {
        queue.retain(|command| !matches!(command, Command::SetLoadout { .. }));
        queue.push_back(command);
    }
}

fn go_back(intent: Res<MenuInput>, back_to: Res<DragonsReturn>, mut screens: MessageWriter<ChangeScreen>) {
    if intent.back {
        screens.write(ChangeScreen(back_to.0.unwrap_or(GameState::Heroes)));
    }
}

/// Puts the dragon on show in the middle of the carousel.
fn show_dragon(on_show: Option<Res<OnShow>>, carousel: Option<ResMut<Carousel>>) {
    if let (Some(on_show), Some(mut carousel)) = (on_show, carousel) {
        let index = dragon_index(on_show.0);
        if carousel.on_show != index {
            carousel.on_show = index;
        }
    }
}

/// A button's caption and its colour.
fn caption(
    part: Part,
    on_show: DragonId,
    profile: &Profile,
    tuning: &Tuning,
    unlock_all: UnlockAll,
    alone: bool,
    lang: Lang,
) -> (String, Color) {
    match part {
        Part::Next => {
            let ready = playable(on_show, profile, tuning, unlock_all);
            (
                say(lang, if alone { Key::ReadyStep } else { Key::NextStep }),
                if ready { theme::EMBER } else { theme::MUTED },
            )
        }
        Part::Unlock => {
            let price = match standing(on_show, profile, tuning, unlock_all) {
                Standing::Locked(price) => price,
                _ => 0,
            };
            let color = if profile.gold >= price { theme::XP } else { theme::MUTED };
            (say_with(lang, Key::UnlockFor, &[&price]), color)
        }
        Part::Back => (say(lang, Key::Back), theme::PARCHMENT),
        Part::Dragons => (String::new(), theme::PARCHMENT),
    }
}

type ScreenTexts<'w, 's> = Query<
    'w,
    's,
    (&'static mut Text, &'static mut TextColor, Option<&'static Caption>, Has<Wallet>),
    Or<(With<Caption>, With<Wallet>, With<Title>)>,
>;

/// Shows what is on show: the cards that changed drawn again, the captions
/// in place, and the Unlock button while the dragon on show can be bought.
#[allow(clippy::too_many_arguments)]
fn refresh(
    mut commands: Commands,
    on_show: Option<Res<OnShow>>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    tuning: Res<Tuning>,
    unlock_all: Res<UnlockAll>,
    library: Res<SpriteLibrary>,
    mut bodies: Query<(Entity, &CardBody, &mut Drawn)>,
    parts: Query<(Entity, &Part)>,
    list: Query<Entity, With<ButtonList>>,
    mut focus: ResMut<MenuFocus>,
    mut texts: ScreenTexts,
    back_to: Res<DragonsReturn>,
) {
    let Some(on_show) = on_show else { return };
    let changed = on_show.is_changed()
        || profile.is_changed()
        || language.is_changed()
        || tuning.is_changed()
        || unlock_all.is_changed();
    if !changed {
        return;
    }
    let (lang, unlock_all) = (language.0, *unlock_all);
    let alone = back_to.0.is_some();
    let find = |wanted: Part| parts.iter().find(|(_, part)| **part == wanted).map(|(entity, _)| entity);
    // The screen opens on Next, so a returning player only presses Enter.
    if on_show.is_added()
        && let Some(begin) = find(Part::Next)
    {
        focus.0 = Some(begin);
    }
    // The Unlock button, first in the button row, while there is something to buy.
    let locked = matches!(standing(on_show.0, &profile, &tuning, unlock_all), Standing::Locked(_));
    match (locked, find(Part::Unlock), list.single()) {
        (true, None, Ok(list)) => {
            let shown = caption(Part::Unlock, on_show.0, &profile, &tuning, unlock_all, alone, lang);
            // Before Next, which would put the owned dragon back.
            let unlock = commands.spawn((button(Part::Unlock, shown), RowEntry)).id();
            commands.entity(list).insert_children(0, &[unlock]);
        }
        (false, Some(unlock), _) => {
            if focus.0 == Some(unlock) {
                focus.0 = find(Part::Next);
            }
            commands.entity(unlock).despawn();
        }
        _ => {}
    }
    for (mut text, mut color, caption_of, wallet) in &mut texts {
        let (shown, shown_color) = match caption_of {
            Some(&Caption(part)) => caption(part, on_show.0, &profile, &tuning, unlock_all, alone, lang),
            None if wallet => (say_with(lang, Key::GoldAmount, &[&profile.gold]), theme::XP),
            None => (say(lang, Key::MenuDragons), theme::EMBER),
        };
        set_text(&mut text, shown);
        color.set_if_neq(TextColor(shown_color));
    }
    for (body, &CardBody(index), mut drawn) in &mut bodies {
        let dragon = DragonId::ALL[index];
        let shown = standing(dragon, &profile, &tuning, unlock_all);
        let selected = profile.selected.dragon == dragon;
        let hearts = tuning.bond.hearts(profile.bond(dragon));
        let key = Drawn(Some((shown, selected, hearts, lang)));
        if *drawn == key && !tuning.is_changed() {
            continue;
        }
        *drawn = key;
        let mut body = commands.entity(body);
        body.despawn_related::<Children>();
        let bond = (hearts, tuning.bond.most_hearts());
        body.with_child(card(dragon, shown, selected, bond, &library, lang));
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::profile::{HeroId, RealmId};
    use emberbound_domain::roster::WeaponId;

    use super::*;

    /// The screen on its own, with the clock stepping a tenth of a second
    /// each update, and the Ranger with the Crossbow picked.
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
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        profile.selected.hero = HeroId::Ranger;
        profile.selected.weapon = WeaponId::Crossbow;
        profile.selected.realm = RealmId::Emberwood;
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Dragons);
        app.update();
        app.update();
        app
    }

    /// Rime belongs to the player, in builds without `unlocked` too.
    fn own_rime(app: &mut App) {
        app.world_mut().resource_mut::<PlayerProfile>().unlocked_dragons.insert(DragonId::Rime);
    }

    fn part(app: &mut App, wanted: Part) -> Entity {
        let mut parts = app.world_mut().query::<(Entity, &Part)>();
        parts.iter(app.world()).find(|(_, part)| **part == wanted).map(|(entity, _)| entity).unwrap()
    }

    fn press(app: &mut App, wanted: Part, step: i32) {
        let item = part(app, wanted);
        app.world_mut().resource_mut::<MenuFocus>().0 = Some(item);
        app.world_mut().write_message(MenuPressed { item, step });
        app.update();
    }

    fn on_show(app: &App) -> DragonId {
        app.world().resource::<OnShow>().0
    }

    fn screens(app: &mut App) -> Vec<ChangeScreen> {
        app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
    }

    #[test]
    fn it_opens_on_the_selected_dragon_with_next_focused() {
        let mut app = app();
        assert_eq!(on_show(&app), DragonId::Cinder);
        let begin = part(&mut app, Part::Next);
        assert_eq!(app.world().resource::<MenuFocus>().0, Some(begin));
        assert_eq!(app.world().resource::<Carousel>().on_show, 0);
    }

    #[test]
    fn a_dragon_still_to_come_is_shown_but_not_picked_and_next_brings_back_the_selected_one() {
        let mut app = app();
        // As if Rime, next to Kivo, were not listed in `dragons.ron` yet.
        app.world_mut().resource_mut::<Tuning>().companions.dragons.remove(&DragonId::Rime);
        press(&mut app, Part::Dragons, 1);
        assert_eq!(on_show(&app), DragonId::Rime);
        assert_eq!(app.world().resource::<Carousel>().on_show, 1);
        assert!(app.world().resource::<CommandQueue>().is_empty(), "Rime cannot be played yet");
        press(&mut app, Part::Next, 1);
        assert!(screens(&mut app).is_empty());
        assert_eq!(on_show(&app), DragonId::Cinder);
    }

    #[test]
    fn a_playable_dragon_is_picked_with_the_hero_and_weapon_already_chosen() {
        let mut app = app();
        // The player has Kivo's rival picked.
        app.world_mut().resource_mut::<PlayerProfile>().selected.dragon = DragonId::Rime;
        let kivo = OnShow(DragonId::Cinder);
        let profile = app.world().resource::<PlayerProfile>().clone();
        assert_eq!(
            kivo.pick(profile.selected, &profile, app.world().resource::<Tuning>(), UnlockAll(true)),
            Some(Command::SetLoadout {
                hero: HeroId::Ranger,
                weapon: Some(WeaponId::Crossbow),
                dragon: DragonId::Cinder,
                realm: RealmId::Emberwood,
            })
        );
        let mut profile = profile;
        profile.selected.dragon = DragonId::Cinder;
        assert_eq!(
            kivo.pick(profile.selected, &profile, app.world().resource::<Tuning>(), UnlockAll(true)),
            None,
            "already picked"
        );
    }

    #[test]
    fn a_hero_pick_still_waiting_survives_the_dragon_step_and_carries_into_its_pick() {
        let mut app = app();
        // As if Rime, next to Kivo, were not listed in `dragons.ron` yet.
        app.world_mut().resource_mut::<Tuning>().companions.dragons.remove(&DragonId::Rime);
        let hero_pick = Command::SetLoadout {
            hero: HeroId::Bastion,
            weapon: Some(WeaponId::Halberd),
            dragon: DragonId::Cinder,
            realm: RealmId::Emberwood,
        };
        app.world_mut().resource_mut::<CommandQueue>().push_back(hero_pick);
        press(&mut app, Part::Dragons, 1);
        press(&mut app, Part::Dragons, -1);
        let queue: Vec<Command> = app.world().resource::<CommandQueue>().iter().copied().collect();
        assert_eq!(queue, vec![hero_pick], "no dragon to pick: the hero pick stays");

        // With another dragon selected, picking Kivo keeps the waiting hero.
        let profile = app.world().resource::<PlayerProfile>().clone();
        let base = waiting(app.world().resource::<CommandQueue>(), &profile);
        assert_eq!((base.hero, base.weapon), (HeroId::Bastion, WeaponId::Halberd));
        let base = Loadout { dragon: DragonId::Rime, ..base };
        assert!(matches!(
            OnShow(DragonId::Cinder).pick(base, &profile, app.world().resource::<Tuning>(), UnlockAll(true)),
            Some(Command::SetLoadout { hero: HeroId::Bastion, weapon: Some(WeaponId::Halberd), .. })
        ));
    }

    #[test]
    fn rime_can_be_picked() {
        let mut app = app();
        own_rime(&mut app);
        press(&mut app, Part::Dragons, 1);
        assert_eq!(on_show(&app), DragonId::Rime);
        let queue: Vec<Command> = app.world().resource::<CommandQueue>().iter().copied().collect();
        assert!(
            matches!(queue.as_slice(), [Command::SetLoadout { dragon: DragonId::Rime, .. }]),
            "{queue:?}"
        );
    }

    #[test]
    fn a_swipe_turns_the_carousel_back_round() {
        let mut app = app();
        app.world_mut().resource_mut::<MenuInput>().swipe = -1;
        app.update();
        assert_eq!(on_show(&app), DragonId::Aurelion, "the last is left of the first");
    }

    #[test]
    fn next_on_kivo_goes_on_to_the_realms() {
        let mut app = app();
        press(&mut app, Part::Next, 1);
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::Realms)]);
    }

    fn find(app: &mut App, wanted: Part) -> Option<Entity> {
        let mut parts = app.world_mut().query::<(Entity, &Part)>();
        parts.iter(app.world()).find(|(_, part)| **part == wanted).map(|(entity, _)| entity)
    }

    fn caption_of(app: &mut App, wanted: Part) -> Option<String> {
        let mut captions = app.world_mut().query::<(&Caption, &Text)>();
        captions.iter(app.world()).find(|(Caption(part), _)| *part == wanted).map(|(_, text)| text.0.clone())
    }

    #[test]
    fn a_locked_dragon_is_bought_from_its_unlock_button() {
        let mut app = app();
        app.world_mut().insert_resource(UnlockAll(false));
        app.update();
        assert_eq!(find(&mut app, Part::Unlock), None, "Kivo comes free");
        press(&mut app, Part::Dragons, 1);
        assert_eq!(on_show(&app), DragonId::Rime);
        app.update();
        assert!(app.world().resource::<CommandQueue>().is_empty(), "Rime is locked");
        assert_eq!(caption_of(&mut app, Part::Unlock).as_deref(), Some("UNLOCK ¤1500"));

        // Next on a locked dragon brings back the selected one.
        press(&mut app, Part::Next, 1);
        assert!(screens(&mut app).is_empty());
        assert_eq!(on_show(&app), DragonId::Cinder);
        press(&mut app, Part::Dragons, 1);
        app.update();

        press(&mut app, Part::Unlock, 1);
        let profile = app.world().resource::<PlayerProfile>();
        assert!(
            !profile.owns_dragon(DragonId::Rime) && profile.gold == 0,
            "too little gold: nothing happens"
        );

        app.world_mut().resource_mut::<PlayerProfile>().gold = 1_600;
        app.update();
        press(&mut app, Part::Unlock, 1);
        let profile = app.world().resource::<PlayerProfile>();
        assert!(profile.owns_dragon(DragonId::Rime) && profile.gold == 100);
        let queue: Vec<Command> = app.world().resource::<CommandQueue>().iter().copied().collect();
        assert!(
            matches!(queue.as_slice(), [Command::SetLoadout { dragon: DragonId::Rime, .. }]),
            "bought, Rime is picked at once: {queue:?}"
        );
        app.update();
        assert_eq!(find(&mut app, Part::Unlock), None, "nothing left to buy on show");
        let next = find(&mut app, Part::Next);
        assert_eq!(app.world().resource::<MenuFocus>().0, next, "the focus moves on to Next");
        press(&mut app, Part::Next, 1);
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::Realms)]);
    }

    #[test]
    fn back_returns_to_the_heroes() {
        let mut app = app();
        press(&mut app, Part::Back, 1);
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::Heroes)]);
        app.world_mut().resource_mut::<MenuInput>().back = true;
        app.update();
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::Heroes)]);
    }

    #[test]
    fn opened_by_the_dragon_keeper_it_picks_a_dragon_and_returns_to_the_camp() {
        for leave in [Part::Next, Part::Back] {
            let mut app = app();
            own_rime(&mut app);
            app.world_mut().resource_mut::<DragonsReturn>().0 = Some(GameState::Hearth);
            let rime = dragon_index(DragonId::Rime) as i32 - dragon_index(on_show(&app)) as i32;
            press(&mut app, Part::Dragons, rime);
            assert_eq!(caption_of(&mut app, Part::Next).as_deref(), Some("DONE"));
            press(&mut app, leave, 1);
            assert_eq!(screens(&mut app), [ChangeScreen(GameState::Hearth)], "{leave:?}");
            let queue = app.world().resource::<CommandQueue>();
            assert_eq!(waiting(queue, &app.world().resource::<PlayerProfile>().0).dragon, DragonId::Rime);
            // Left, it is a step between the heroes and the realms again.
            app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Hearth);
            app.update();
            assert_eq!(*app.world().resource::<DragonsReturn>(), DragonsReturn::default());
        }
    }
}
