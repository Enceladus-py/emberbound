//! The dragon step of picking a loadout, after the hero: a carousel of the
//! dragon friends ([`crate::carousel`]), each card showing the hatchling
//! (its own colours while it cannot be played yet, as a silhouette), its
//! name, what its breath does and the bond it gives the hero. Under it,
//! Back (to the heroes) and Begin, focused from the start.
//!
//! A dragon the player owns and the roster can play becomes the selected
//! loadout at once, sent as a [`Command::SetLoadout`] with the hero and
//! weapon already picked. Begin throws fuel on the fire and the run starts;
//! on a dragon that cannot be played yet it shows the selected one again
//! instead.

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, CommandQueue, GameCue, GameState, Language, MenuInput, PlayerProfile, SpriteId,
    SpriteLibrary, Tuning,
};
use emberbound_domain::command::Command;
use emberbound_domain::companion::Element;
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::profile::{DragonId, Loadout, Profile};

use crate::carousel::{self, CARD_WIDTH, CardBody, Carousel};
use crate::hearth::{HearthFire, backdrop};
use crate::menu::{MenuFocus, MenuItem, MenuPressed, MenuRow, RowEntry};
use crate::theme::{self, font};
use crate::widgets::{DeviceText, label, say, set_text, text_shadow, tinted_sprite_image};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Dragons), open)
        .add_systems(OnExit(GameState::Dragons), |mut commands: Commands| {
            commands.remove_resource::<OnShow>();
            commands.remove_resource::<Departure>();
            commands.remove_resource::<Carousel>();
        })
        .add_systems(
            Update,
            (choose, go_back, refresh, show_dragon, carousel::slide_cards, depart)
                .chain()
                .run_if(in_state(GameState::Dragons)),
        );
}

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
/// Seconds between pressing Begin and the run starting, while the fire
/// flares.
const DEPARTURE_SECONDS: f32 = 0.45;
/// Sparks thrown up by Begin.
const BEGIN_SPARKS: usize = 30;

/// Set once Begin is pressed; the run starts when it runs out.
#[derive(Resource)]
struct Departure(Timer);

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
    Begin,
}

impl Part {
    fn order(self) -> u32 {
        match self {
            Part::Dragons => 0,
            Part::Back => 1,
            Part::Begin => 2,
        }
    }
}

/// What a card was last drawn from; it is drawn again only when this
/// changes (or the tuning does).
#[derive(Component, Debug, Clone, PartialEq, Default)]
struct Drawn(Option<(bool, bool, Lang)>);

#[derive(Component)]
struct Title;
/// A button's caption.
#[derive(Component)]
struct Caption(Part);

/// Whether `dragon` can be picked: the roster plays it and the player has it.
fn playable(dragon: DragonId, profile: &Profile, tuning: &Tuning) -> bool {
    tuning.companions.is_playable(dragon) && profile.has_dragon(dragon)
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
    fn pick(self, base: Loadout, profile: &Profile, tuning: &Tuning) -> Option<Command> {
        (playable(self.0, profile, tuning) && base.dragon != self.0).then_some(Command::SetLoadout {
            hero: base.hero,
            weapon: Some(base.weapon),
            dragon: self.0,
            realm: base.realm,
        })
    }
}

/// The loadout a run would start with: the latest pick still waiting in
/// the queue (the hero screen's, which the command handler may not have
/// carried out yet), else the selected one.
fn waiting(queue: &CommandQueue, profile: &Profile) -> Loadout {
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
fn open(mut commands: Commands, fire: Res<HearthFire>, profile: Res<PlayerProfile>) {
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
        screen.spawn(backdrop(&fire, 0.8));
        screen.spawn((
            Title,
            label("", font::TITLE, theme::EMBER),
            TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
        ));
    });
    commands.entity(root).add_child(carousel);
    commands.entity(root).with_children(|screen| {
        screen.spawn((
            Node { column_gap: px(14), align_items: AlignItems::Center, ..default() },
            children![button(Part::Back), (button(Part::Begin), RowEntry)],
        ));
        screen.spawn((
            label("", font::SMALL, theme::MUTED),
            DeviceText { keyboard: Key::MenuKeys, touch: Some(Key::SwipeHint) },
            Node { min_height: px(font::SMALL * LINE_HEIGHT), ..default() },
        ));
    });
}

/// A button; [`refresh`] writes its caption.
fn button(part: Part) -> impl Bundle {
    let (size, padding) = if part == Part::Begin { (font::TITLE, 12) } else { (font::BODY, 10) };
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
        children![(Caption(part), label("", size, theme::PARCHMENT))],
    )
}

/// What a dragon's card shows: the hatchling, its name, breath and bond,
/// and whether it can be picked.
fn card(
    dragon: DragonId,
    playable: bool,
    selected: bool,
    library: &SpriteLibrary,
    lang: Lang,
) -> impl Bundle {
    let tint = if playable { Color::WHITE } else { element_color(dragon.element()).darker(0.6) };
    let (status, status_color) = if !playable {
        (say(lang, Key::ComingSoon), theme::MUTED)
    } else if selected {
        (say(lang, Key::Selected), theme::MOSS)
    } else {
        (String::new(), theme::MUTED)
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
                        SpriteId::CompanionHatchling,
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
            label(say(lang, Key::Companion(dragon)), font::TITLE, theme::PARCHMENT),
            label(say(lang, Key::CompanionEpithet(dragon)), font::SMALL, theme::MUTED),
            heading(Key::BreathLabel),
            blurb(Key::BreathBlurb(dragon.breath())),
            heading(Key::BondLabel),
            blurb(Key::BondBlurb(dragon.bond_perk())),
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
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    departure: Option<Res<Departure>>,
    mut fire: ResMut<HearthFire>,
    mut queue: ResMut<CommandQueue>,
    mut screens: MessageWriter<ChangeScreen>,
    mut cues: MessageWriter<GameCue>,
    mut commands: Commands,
) {
    let Some(mut on_show) = on_show else { return };
    if departure.is_some() {
        // Setting off: the picks are made.
        pressed.clear();
        return;
    }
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
            Part::Begin if playable(on_show.0, &profile, &tuning) => {
                fire.flare();
                fire.burst(BEGIN_SPARKS);
                commands.insert_resource(Departure(Timer::from_seconds(DEPARTURE_SECONDS, TimerMode::Once)));
                break;
            }
            // Nothing to begin with: show the dragon that would come along.
            Part::Begin => on_show.0 = profile.selected.dragon,
            Part::Dragons => on_show.0 = step(on_show.0, press.step),
            Part::Back => {
                screens.write(ChangeScreen(GameState::Heroes));
                return;
            }
        }
    }
    if !stepped {
        return;
    }
    // The latest pick replaces one still waiting, keeping its hero and
    // weapon; with nothing to pick, a waiting hero pick stays.
    if let Some(command) = on_show.pick(waiting(&queue, &profile), &profile, &tuning) {
        queue.retain(|command| !matches!(command, Command::SetLoadout { .. }));
        queue.push_back(command);
    }
}

fn go_back(
    intent: Res<MenuInput>,
    departure: Option<Res<Departure>>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    if intent.back && departure.is_none() {
        screens.write(ChangeScreen(GameState::Heroes));
    }
}

fn depart(time: Res<Time>, departure: Option<ResMut<Departure>>, mut screens: MessageWriter<ChangeScreen>) {
    if let Some(mut departure) = departure
        && departure.0.tick(time.delta()).just_finished()
    {
        screens.write(ChangeScreen(GameState::InRun));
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

/// Shows what is on show: the cards that changed drawn again, and the
/// captions in place.
#[allow(clippy::too_many_arguments)]
fn refresh(
    mut commands: Commands,
    on_show: Option<Res<OnShow>>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    mut bodies: Query<(Entity, &CardBody, &mut Drawn)>,
    parts: Query<(Entity, &Part)>,
    mut focus: ResMut<MenuFocus>,
    mut texts: Query<(&mut Text, &mut TextColor, Option<&Caption>), Or<(With<Caption>, With<Title>)>>,
) {
    let Some(on_show) = on_show else { return };
    if !(on_show.is_changed() || profile.is_changed() || language.is_changed() || tuning.is_changed()) {
        return;
    }
    let lang = language.0;
    // The screen opens on Begin, so a returning player only presses Enter.
    if on_show.is_added()
        && let Some((begin, _)) = parts.iter().find(|(_, part)| **part == Part::Begin)
    {
        focus.0 = Some(begin);
    }
    for (mut text, mut color, caption) in &mut texts {
        let (shown, shown_color) = match caption {
            Some(Caption(Part::Begin)) => {
                let ready = playable(on_show.0, &profile, &tuning);
                (say(lang, Key::BeginRun), if ready { theme::EMBER } else { theme::MUTED })
            }
            Some(Caption(Part::Back)) => (say(lang, Key::Back), theme::PARCHMENT),
            Some(Caption(Part::Dragons)) => continue,
            None => (say(lang, Key::MenuDragons), theme::EMBER),
        };
        set_text(&mut text, shown);
        color.set_if_neq(TextColor(shown_color));
    }
    for (body, &CardBody(index), mut drawn) in &mut bodies {
        let dragon = DragonId::ALL[index];
        let can = playable(dragon, &profile, &tuning);
        let selected = profile.selected.dragon == dragon;
        let key = Drawn(Some((can, selected, lang)));
        if *drawn == key && !tuning.is_changed() {
            continue;
        }
        *drawn = key;
        let mut body = commands.entity(body);
        body.despawn_related::<Children>();
        body.with_child(card(dragon, can, selected, &library, lang));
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
    fn it_opens_on_the_selected_dragon_with_begin_focused() {
        let mut app = app();
        assert_eq!(on_show(&app), DragonId::Cinder);
        let begin = part(&mut app, Part::Begin);
        assert_eq!(app.world().resource::<MenuFocus>().0, Some(begin));
        assert_eq!(app.world().resource::<Carousel>().on_show, 0);
    }

    #[test]
    fn a_dragon_still_to_come_is_shown_but_not_picked_and_begin_brings_back_the_selected_one() {
        let mut app = app();
        press(&mut app, Part::Dragons, 1);
        assert_eq!(on_show(&app), DragonId::Rime);
        assert_eq!(app.world().resource::<Carousel>().on_show, 1);
        assert!(app.world().resource::<CommandQueue>().is_empty(), "Rime cannot be played yet");
        press(&mut app, Part::Begin, 1);
        assert!(!app.world().contains_resource::<Departure>());
        assert_eq!(on_show(&app), DragonId::Cinder);
    }

    #[test]
    fn a_playable_dragon_is_picked_with_the_hero_and_weapon_already_chosen() {
        let mut app = app();
        // As if Rime were playable and the player had Kivo's rival picked.
        app.world_mut().resource_mut::<PlayerProfile>().selected.dragon = DragonId::Rime;
        let kivo = OnShow(DragonId::Cinder);
        let profile = app.world().resource::<PlayerProfile>().clone();
        assert_eq!(
            kivo.pick(profile.selected, &profile, app.world().resource::<Tuning>()),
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
            kivo.pick(profile.selected, &profile, app.world().resource::<Tuning>()),
            None,
            "already picked"
        );
    }

    #[test]
    fn a_hero_pick_still_waiting_survives_the_dragon_step_and_carries_into_its_pick() {
        let mut app = app();
        let hero_pick = Command::SetLoadout {
            hero: HeroId::Bastion,
            weapon: Some(WeaponId::Halberd),
            dragon: DragonId::Cinder,
            realm: RealmId::Emberwood,
        };
        app.world_mut().resource_mut::<CommandQueue>().push_back(hero_pick.clone());
        press(&mut app, Part::Dragons, 1);
        press(&mut app, Part::Dragons, -1);
        let queue: Vec<Command> = app.world().resource::<CommandQueue>().iter().cloned().collect();
        assert_eq!(queue, vec![hero_pick], "no dragon to pick: the hero pick stays");

        // With another dragon selected, picking Kivo keeps the waiting hero.
        let profile = app.world().resource::<PlayerProfile>().clone();
        let base = waiting(app.world().resource::<CommandQueue>(), &profile);
        assert_eq!((base.hero, base.weapon), (HeroId::Bastion, WeaponId::Halberd));
        let base = Loadout { dragon: DragonId::Rime, ..base };
        assert!(matches!(
            OnShow(DragonId::Cinder).pick(base, &profile, app.world().resource::<Tuning>()),
            Some(Command::SetLoadout { hero: HeroId::Bastion, weapon: Some(WeaponId::Halberd), .. })
        ));
    }

    #[test]
    fn a_swipe_turns_the_carousel_back_round() {
        let mut app = app();
        app.world_mut().resource_mut::<MenuInput>().swipe = -1;
        app.update();
        assert_eq!(on_show(&app), DragonId::Aurelion, "the last is left of the first");
    }

    #[test]
    fn begin_on_kivo_starts_the_run_after_the_flare() {
        let mut app = app();
        press(&mut app, Part::Begin, 1);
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
    fn back_returns_to_the_heroes() {
        let mut app = app();
        press(&mut app, Part::Back, 1);
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::Heroes)]);
        app.world_mut().resource_mut::<MenuInput>().back = true;
        app.update();
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::Heroes)]);
    }
}
