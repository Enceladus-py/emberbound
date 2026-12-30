//! The last step of picking a loadout, after the dragon: a carousel of
//! the realms ([`crate::carousel`]), each card showing a little map of the
//! realm drawn from the world generator in its own colours, its name, what
//! it looks like and the bosses that rule it, the last one named. Under it,
//! Back (to the dragons) and Begin, focused from the start.
//!
//! A realm the game can play becomes the selected loadout at once, sent as
//! a [`Command::SetLoadout`] with the hero, weapon and dragon already
//! picked. Begin throws fuel on the fire and the run starts; on a realm
//! still to come or locked it shows the selected one again instead. A realm
//! can be played once the tuning's realms file lists it
//! ([`Realms::is_playable`]) and the player has opened it
//! ([`Profile::has_realm`]): a locked card shows how far they are. Its
//! little map is drawn from its own ground mix.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use emberbound_core::{
    ChangeScreen, CommandQueue, GameCue, GameState, Language, MenuInput, PlayerProfile, SpriteLibrary, Tuning,
};
use emberbound_domain::bestiary::BossKind;
use emberbound_domain::chunk::{CHUNK_SIZE, generate_realm_chunk};
use emberbound_domain::command::Command;
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::profile::{Loadout, Profile, RealmId, TESTING_UNLOCK_ALL};
use emberbound_domain::realm::{Realms, TerrainMix};
use emberbound_domain::world::Tile;

use crate::calendar::year_line;
use crate::carousel::{self, CARD_WIDTH, CardBody, CardDetail, Carousel};
use crate::dragons::waiting;
use crate::hearth::{HearthFire, MENU_DIM, backdrop};
use crate::menu::{MenuFocus, MenuItem, MenuPressed, MenuRow, RowEntry, back_button};
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, centered_label, label, say, say_with, set_text, text_shadow, title_beside_back,
};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Realms), open)
        .add_systems(OnExit(GameState::Realms), |mut commands: Commands| {
            commands.remove_resource::<OnShow>();
            commands.remove_resource::<Maps>();
            commands.remove_resource::<Departure>();
            commands.remove_resource::<Carousel>();
        })
        .add_systems(
            Update,
            (choose, go_back, refresh, explain_trial, show_realm, carousel::slide_cards, depart)
                .chain()
                .run_if(in_state(GameState::Realms)),
        );
}

/// The map on a card: tiles across and down, and each tile's size on screen.
const MAP_TILES: (i32, i32) = (48, 24);
const MAP_SCALE: f32 = 5.0;
/// The world seed each realm's little map is drawn from.
const MAP_SEED: u64 = 7;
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

/// The realm on show. It may be one that cannot be picked yet; the
/// selected loadout follows it whenever it can.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
struct OnShow(RealmId);

/// A part of the screen that can be focused and pressed.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    /// The carousel of realms.
    Realms,
    Back,
    Begin,
    /// The Ember Trial to play: each press picks the next open one.
    Trial,
}

impl Part {
    fn order(self) -> u32 {
        match self {
            Part::Realms => 0,
            Part::Begin => 2,
            Part::Trial => 3,
            // The corner pill comes last, after the buttons.
            Part::Back => 4,
        }
    }
}

/// The Ember Trial the next run is set to: the last one asked for and still
/// waiting, else the profile's.
fn trial_waiting(queue: &CommandQueue, profile: &Profile) -> u32 {
    queue
        .iter()
        .rev()
        .find_map(|command| match command {
            Command::SetTrial { trial } => Some(*trial),
            _ => None,
        })
        .unwrap_or(profile.trial)
}

/// The trial after `now` among those open (0 to `open`), round again to
/// none after the hardest.
fn next_trial(now: u32, open: u32) -> u32 {
    if now >= open { 0 } else { now + 1 }
}

/// What a card was last drawn from (picked, standing, boss chain
/// and whether it is shuffled, language); it is
/// drawn again only when this changes.
#[derive(Component, Debug, Clone, PartialEq, Default)]
struct Drawn(Option<(bool, Standing, Vec<Vec<BossKind>>, bool, Lang)>);

/// The lines of a card naming the bosses that rule its realm.
#[derive(Component)]
struct BossChain;

/// The line at the foot of a card: selected, locked or still to come.
#[derive(Component)]
struct CardStatus;

/// Each realm's little map, drawn once when the screen opens.
#[derive(Resource)]
struct Maps(Vec<Handle<Image>>);

#[derive(Component)]
struct Title;

/// The line of the year the next run passes in (#624).
#[derive(Component)]
struct NextYear;
/// A button's caption.
#[derive(Component)]
struct Caption(Part);

/// Where a realm stands for the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Standing {
    /// A run can be begun in it.
    Open,
    /// The tuning lists it, but the player has done only `done` of the
    /// `needed` objectives in `before` that open it.
    Locked { before: RealmId, done: u32, needed: u32 },
    /// The tuning does not list it yet.
    ComingSoon,
}

/// Where `realm` stands: listed in `realms`, and opened by `profile` (or
/// everything is, with `unlock_all`).
fn standing(realm: RealmId, profile: &Profile, realms: &Realms, unlock_all: bool) -> Standing {
    if !realms.is_playable(realm) {
        return Standing::ComingSoon;
    }
    let needed = realms.objectives_to_unlock;
    match realm.previous() {
        Some(before) if !unlock_all && !profile.owns_realm(realm, needed) => {
            Standing::Locked { before, done: profile.realm(before).objectives_done.min(needed), needed }
        }
        _ => Standing::Open,
    }
}

/// Whether a run can be begun in `realm`.
fn playable(realm: RealmId, tuning: &Tuning, profile: &Profile) -> bool {
    standing(realm, profile, &tuning.realms, TESTING_UNLOCK_ALL) == Standing::Open
}

/// The bosses fought in `realm`, step by step (a step may bring several,
/// as Kulzar's elders come together); none for a realm still to come.
fn boss_chain(realm: RealmId, realms: &Realms) -> Vec<Vec<BossKind>> {
    realms
        .realms
        .get(&realm)
        .map(|spec| spec.bosses.iter().map(|step| step.bosses().collect()).collect())
        .unwrap_or_default()
}

/// The chain as one line, `A > B + C > D`. In a realm cleared before
/// (`shuffled`) the bosses that lead a step alone, but for the last, come in
/// any order (#605): `A, B > C`.
fn chain_line(lang: Lang, chain: &[Vec<BossKind>], shuffled: bool) -> String {
    let step = |bosses: &Vec<BossKind>| {
        bosses.iter().map(|&boss| say(lang, Key::DragonName(boss))).collect::<Vec<_>>().join(" + ")
    };
    let mut line = String::new();
    for (index, bosses) in chain.iter().enumerate() {
        if index > 0 {
            let any_order =
                shuffled && index + 1 < chain.len() && bosses.len() == 1 && chain[index - 1].len() == 1;
            line += if any_order { ", " } else { " > " };
        }
        line += &step(bosses);
    }
    line
}

/// `realm`'s card in the carousel.
fn realm_index(realm: RealmId) -> usize {
    RealmId::ALL.iter().position(|&each| each == realm).unwrap_or(0)
}

/// The colour a tile is drawn in on `realm`'s map: Yarpak Woods' own, and
/// the others' as their looks are planned in #62 (snow, dunes, marsh, ash).
pub(crate) fn tile_color(realm: RealmId, tile: Tile) -> [u8; 3] {
    use Tile::*;
    match (realm, tile) {
        (RealmId::Emberwood, Grass) => [0x4f, 0x8f, 0x4a],
        (RealmId::Emberwood, TallGrass) => [0x3d, 0x7a, 0x3e],
        (RealmId::Emberwood, Flowers) => [0x8f, 0xb0, 0x52],
        (RealmId::Emberwood, Dirt) => [0x8a, 0x6a, 0x44],
        (RealmId::Emberwood, Sand) => [0xc9, 0xb3, 0x7a],
        (RealmId::Emberwood, Water) => [0x3b, 0x6e, 0xa8],
        (RealmId::Emberwood, Tree) => [0x24, 0x4f, 0x2e],
        (RealmId::Emberwood, Rock) => [0x6e, 0x6a, 0x72],
        (RealmId::Emberwood, Ruin) => [0x9a, 0x8c, 0x7c],
        (RealmId::Frostfang, Grass | Flowers) => [0xe6, 0xee, 0xf4],
        (RealmId::Frostfang, TallGrass | Dirt | Sand) => [0xc4, 0xd6, 0xe4],
        (RealmId::Frostfang, Water) => [0x8c, 0xc8, 0xe8],
        (RealmId::Frostfang, Tree) => [0x2e, 0x4a, 0x48],
        (RealmId::Frostfang, Rock | Ruin) => [0x7e, 0x8a, 0x9a],
        (RealmId::Sunscar, Grass | TallGrass | Flowers | Sand) => [0xe0, 0xbc, 0x74],
        (RealmId::Sunscar, Dirt) => [0xc4, 0x96, 0x5a],
        (RealmId::Sunscar, Water) => [0x3a, 0x9a, 0x8e],
        (RealmId::Sunscar, Tree) => [0x5e, 0x8a, 0x3e],
        (RealmId::Sunscar, Rock | Ruin) => [0xee, 0xe2, 0xc8],
        (RealmId::Marsh, Grass | Flowers) => [0x3e, 0x55, 0x3a],
        (RealmId::Marsh, TallGrass | Sand) => [0x56, 0x66, 0x3c],
        (RealmId::Marsh, Dirt) => [0x4a, 0x44, 0x34],
        (RealmId::Marsh, Water) => [0x22, 0x33, 0x3a],
        (RealmId::Marsh, Tree) => [0x1c, 0x2c, 0x22],
        (RealmId::Marsh, Rock | Ruin) => [0x5a, 0x5e, 0x5a],
        (RealmId::Caldera, Grass | TallGrass | Flowers) => [0x3a, 0x34, 0x38],
        (RealmId::Caldera, Sand) => [0xa8, 0x3a, 0x2a],
        (RealmId::Caldera, Dirt) => [0x52, 0x46, 0x44],
        (RealmId::Caldera, Water) => [0xe4, 0x57, 0x2e],
        (RealmId::Caldera, Tree) => [0x22, 0x1e, 0x22],
        (RealmId::Caldera, Rock | Ruin) => [0x6a, 0x62, 0x66],
    }
}

/// `realm`'s little map as RGBA rows, top row first: the same stretch of
/// the world, generated from `mix` (the realm's own ground, or Emberwood's
/// for a realm still to come), in the realm's own colours.
fn map_pixels(realm: RealmId, mix: &TerrainMix) -> Vec<u8> {
    let (width, height) = MAP_TILES;
    let chunks: Vec<_> = (0..=(width - 1) / CHUNK_SIZE)
        .flat_map(|cx| (0..=(height - 1) / CHUNK_SIZE).map(move |cy| (cx, cy)))
        .map(|(cx, cy)| ((cx, cy), generate_realm_chunk(MAP_SEED, mix, cx, cy)))
        .collect();
    let tile = |x: i32, y: i32| {
        let at = (x / CHUNK_SIZE, y / CHUNK_SIZE);
        let (_, chunk) = chunks.iter().find(|(coords, _)| *coords == at).expect("every chunk is drawn");
        chunk.tile(x % CHUNK_SIZE, y % CHUNK_SIZE)
    };
    // Images run top-down, the world bottom-up.
    (0..height)
        .rev()
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .flat_map(|(x, y)| {
            let [r, g, b] = tile_color(realm, tile(x, y));
            [r, g, b, 255]
        })
        .collect()
}

/// Draws every realm's little map into an image, each from its ground in
/// `realms`.
fn draw_maps(images: &mut Assets<Image>, realms: &Realms) -> Maps {
    let (width, height) = MAP_TILES;
    let size = Extent3d { width: width as u32, height: height as u32, depth_or_array_layers: 1 };
    Maps(
        RealmId::ALL
            .iter()
            .map(|&realm| {
                images.add(Image::new(
                    size,
                    TextureDimension::D2,
                    map_pixels(realm, &realms.spec(realm).terrain),
                    TextureFormat::Rgba8UnormSrgb,
                    RenderAssetUsages::RENDER_WORLD,
                ))
            })
            .collect(),
    )
}

impl OnShow {
    /// The loadout command that picks the realm on show over `base`, if it
    /// can be played and is not picked already.
    fn pick(self, base: Loadout, tuning: &Tuning, profile: &Profile) -> Option<Command> {
        (playable(self.0, tuning, profile) && base.realm != self.0).then_some(Command::SetLoadout {
            hero: base.hero,
            weapon: Some(base.weapon),
            dragon: base.dragon,
            realm: self.0,
        })
    }
}

/// Builds the screen's frame; [`refresh`] fills it in and
/// [`carousel::slide_cards`] places the cards.
fn open(
    mut commands: Commands,
    fire: Res<HearthFire>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    library: Res<SpriteLibrary>,
    mut images: ResMut<Assets<Image>>,
) {
    let on_show = OnShow(profile.selected.realm);
    commands.insert_resource(on_show);
    commands.insert_resource(draw_maps(&mut images, &tuning.realms));
    let carousel = carousel::spawn(
        &mut commands,
        Carousel::new(RealmId::ALL.len(), realm_index(on_show.0)),
        Part::Realms.order(),
        Part::Realms,
        Drawn::default(),
    );
    let root = commands
        .spawn((
            DespawnOnExit(GameState::Realms),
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
        // The year the run will pass in (#624); empty in a player's first runs.
        screen.spawn((
            NextYear,
            label("", font::SMALL, theme::XP),
            Node { min_height: px(font::SMALL * LINE_HEIGHT), ..default() },
        ));
        screen.spawn((
            Node { column_gap: px(14), align_items: AlignItems::Center, ..default() },
            children![(button(Part::Begin), RowEntry), button(Part::Trial)],
        ));
        // With a trial picked, what it changes stands where the keys do.
        screen.spawn((
            TrialHint,
            label("", font::SMALL, theme::EMBER),
            TextLayout::justify(Justify::Center),
            Node { display: Display::None, min_height: px(font::SMALL * LINE_HEIGHT), ..default() },
        ));
        screen.spawn((
            KeysHint,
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

/// What a realm's card shows: its little map, name and looks, the bosses
/// that rule it (`chain`, the last one named), and where it stands.
fn card(
    realm: RealmId,
    map: Handle<Image>,
    selected: bool,
    standing: Standing,
    (chain, shuffled): (&[Vec<BossKind>], bool),
    lang: Lang,
) -> impl Bundle {
    let (status, status_size, status_color) = match standing {
        Standing::ComingSoon => (say(lang, Key::ComingSoon), font::BODY, theme::MUTED),
        Standing::Locked { before, done, needed } => (
            say_with(
                lang,
                Key::RealmLocked,
                &[&done, &needed, &emberbound_domain::lexicon::text(lang, Key::Realm(before))],
            ),
            font::SMALL,
            theme::MUTED,
        ),
        Standing::Open if selected => (say(lang, Key::Selected), font::BODY, theme::MOSS),
        Standing::Open => (String::new(), font::BODY, theme::MUTED),
    };
    // The last boss is named; the line under it shows the chain to it.
    let (ruler, chain) = match chain.last().and_then(|step| step.first()) {
        Some(&last) => (
            say(lang, Key::DragonName(last)),
            if chain.len() > 1 { chain_line(lang, chain, shuffled) } else { String::new() },
        ),
        None => (say(lang, Key::RealmElder(realm)), String::new()),
    };
    let (width, height) = MAP_TILES;
    // Realms still to come or locked are seen through a haze.
    let can = standing == Standing::Open;
    let haze = if can { Color::WHITE } else { Color::srgb(0.6, 0.6, 0.66) };
    (
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            // A side card shows just its top lines: they sit in the middle.
            justify_content: JustifyContent::Center,
            row_gap: px(6),
            padding: UiRect::axes(px(14), px(12)),
            ..default()
        },
        Pickable::IGNORE,
        children![
            (
                ImageNode { color: haze, ..ImageNode::new(map) },
                Node {
                    width: px(width as f32 * MAP_SCALE),
                    height: px(height as f32 * MAP_SCALE),
                    border: px(3).all(),
                    margin: UiRect::bottom(px(4)),
                    ..default()
                },
                BorderColor::all(theme::PANEL_BORDER),
                Pickable::IGNORE,
            ),
            label(say(lang, Key::Realm(realm)), font::TITLE, theme::PARCHMENT),
            // The cards peeking in show just which realm each is (#340).
            (
                label(say(lang, Key::RealmBlurb(realm)), font::SMALL, theme::MUTED),
                TextLayout::justify(Justify::Center),
                Node { max_width: px(CARD_WIDTH - 36.0), min_height: px(BLURB_HEIGHT), ..default() },
                CardDetail,
            ),
            (label(say(lang, Key::ElderLabel), font::SMALL, theme::EMBER), CardDetail),
            (BossChain, label(ruler, font::BODY, theme::PARCHMENT), CardDetail),
            (BossChain, centered_label(chain, font::SMALL, theme::MUTED), CardDetail),
            (
                CardStatus,
                label(status, status_size, status_color),
                TextLayout::justify(Justify::Center),
                Node { max_width: px(CARD_WIDTH - 36.0), min_height: px(STATUS_HEIGHT), ..default() },
            ),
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
    let step = |realm: RealmId, by: i32| {
        let at = realm_index(realm) as i32 + by;
        RealmId::ALL[at.rem_euclid(RealmId::ALL.len() as i32) as usize]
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
            Part::Begin if playable(on_show.0, &tuning, &profile) => {
                fire.flare();
                fire.burst(BEGIN_SPARKS);
                commands.insert_resource(Departure(Timer::from_seconds(DEPARTURE_SECONDS, TimerMode::Once)));
                break;
            }
            // Nothing to begin with: show the realm that would be played.
            Part::Begin => on_show.0 = waiting(&queue, &profile).realm,
            Part::Realms => on_show.0 = step(on_show.0, press.step),
            Part::Trial => {
                let open = profile.trials_open(on_show.0, tuning.director.trials.most);
                let next = next_trial(trial_waiting(&queue, &profile).min(open), open);
                queue.retain(|command| !matches!(command, Command::SetTrial { .. }));
                queue.push_back(Command::SetTrial { trial: next });
                cues.write(GameCue::UiTap);
            }
            Part::Back => {
                screens.write(ChangeScreen(GameState::Dragons));
                return;
            }
        }
    }
    if !stepped {
        return;
    }
    // The latest pick replaces one still waiting, keeping its hero, weapon
    // and dragon; with nothing to pick, a waiting pick stays.
    if let Some(command) = on_show.pick(waiting(&queue, &profile), &tuning, &profile) {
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
        screens.write(ChangeScreen(GameState::Dragons));
    }
}

fn depart(time: Res<Time>, departure: Option<ResMut<Departure>>, mut screens: MessageWriter<ChangeScreen>) {
    if let Some(mut departure) = departure
        && departure.0.tick(time.delta()).just_finished()
    {
        screens.write(ChangeScreen(GameState::InRun));
    }
}

/// Puts the realm on show in the middle of the carousel.
fn show_realm(on_show: Option<Res<OnShow>>, carousel: Option<ResMut<Carousel>>) {
    if let (Some(on_show), Some(mut carousel)) = (on_show, carousel) {
        let index = realm_index(on_show.0);
        if carousel.on_show != index {
            carousel.on_show = index;
        }
    }
}

/// The line under the buttons that says what the picked trial changes (#712).
#[derive(Component)]
struct TrialHint;

/// The line there without one: how to move about the screen.
#[derive(Component)]
struct KeysHint;

fn explain_trial(
    on_show: Option<Res<OnShow>>,
    profile: Res<PlayerProfile>,
    queue: Res<CommandQueue>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    mut hints: Query<(&mut Text, &mut Node), With<TrialHint>>,
    mut keys: Query<&mut Node, (With<KeysHint>, Without<TrialHint>)>,
) {
    let Some(on_show) = on_show else { return };
    let trials = &tuning.director.trials;
    let trial = trial_waiting(&queue, &profile).min(profile.trials_open(on_show.0, trials.most));
    let shown = |on: bool| if on { Display::Flex } else { Display::None };
    for (mut text, mut node) in &mut hints {
        if node.display != shown(trial > 0) {
            node.display = shown(trial > 0);
        }
        if trial > 0 {
            let (health, pay) = (trials.boss_health_percent_at(trial), trials.gold_percent_at(trial));
            set_text(&mut text, say_with(language.0, Key::TrialHint, &[&health, &pay]));
        }
    }
    for mut node in &mut keys {
        if node.display != shown(trial == 0) {
            node.display = shown(trial == 0);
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
    maps: Option<Res<Maps>>,
    queue: Res<CommandQueue>,
    mut bodies: Query<(Entity, &CardBody, &mut Drawn)>,
    parts: Query<(Entity, &Part)>,
    mut focus: ResMut<MenuFocus>,
    mut texts: Query<
        (&mut Text, &mut TextColor, Option<&Caption>, Has<NextYear>),
        Or<(With<Caption>, With<Title>, With<NextYear>)>,
    >,
) {
    let (Some(on_show), Some(maps)) = (on_show, maps) else { return };
    if !(on_show.is_changed()
        || profile.is_changed()
        || language.is_changed()
        || queue.is_changed()
        || tuning.is_changed())
    {
        return;
    }
    let lang = language.0;
    // The screen opens on Begin, so a returning player only presses Enter.
    if on_show.is_added()
        && let Some((begin, _)) = parts.iter().find(|(_, part)| **part == Part::Begin)
    {
        focus.0 = Some(begin);
    }
    for (mut text, mut color, caption, next_year) in &mut texts {
        let (shown, shown_color) = match caption {
            _ if next_year => {
                let year = tuning.calendar.year(profile.stats.runs);
                (year.map(|year| year_line(year, lang)).unwrap_or_default(), theme::XP)
            }
            Some(Caption(Part::Begin)) => {
                let ready = playable(on_show.0, &tuning, &profile);
                (say(lang, Key::BeginRun), if ready { theme::EMBER } else { theme::MUTED })
            }
            Some(Caption(Part::Back)) => (say(lang, Key::Back), theme::PARCHMENT),
            Some(Caption(Part::Trial)) => {
                let open = profile.trials_open(on_show.0, tuning.director.trials.most);
                match trial_waiting(&queue, &profile).min(open) {
                    _ if open == 0 => (say(lang, Key::TrialLocked), theme::MUTED),
                    0 => (say(lang, Key::TrialOff), theme::PARCHMENT),
                    trial => (say_with(lang, Key::TrialLevel, &[&trial]), theme::EMBER),
                }
            }
            Some(Caption(Part::Realms)) => continue,
            None => (say(lang, Key::MenuRealms), theme::EMBER),
        };
        set_text(&mut text, shown);
        color.set_if_neq(TextColor(shown_color));
    }
    let picked = waiting(&queue, &profile).realm;
    for (body, &CardBody(index), mut drawn) in &mut bodies {
        let realm = RealmId::ALL[index];
        let shown = standing(realm, &profile, &tuning.realms, TESTING_UNLOCK_ALL);
        let chain = boss_chain(realm, &tuning.realms);
        let shuffled = profile.realm(realm).best_time.is_some();
        let key = Drawn(Some((picked == realm, shown, chain.clone(), shuffled, lang)));
        if *drawn == key {
            continue;
        }
        *drawn = key;
        let mut body = commands.entity(body);
        body.despawn_related::<Children>();
        body.with_child(card(realm, maps.0[index].clone(), picked == realm, shown, (&chain, shuffled), lang));
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::profile::{DragonId, HeroId};
    use emberbound_domain::roster::WeaponId;

    use super::*;

    /// The screen on its own, with the clock stepping a tenth of a second
    /// each update, and the Ranger with the Crossbow picked.
    fn app() -> App {
        app_with(|_| {})
    }

    /// Kulzar, the last realm, is listed since #195: these tests take it
    /// out to show a realm still to come.
    fn without_kulzar(realms: &mut Realms) {
        realms.realms.remove(&RealmId::Caldera);
    }

    /// The realms screen, with the tuning edited before it opens.
    fn app_with(edit: impl FnOnce(&mut Tuning)) -> App {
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
        edit(&mut app.world_mut().resource_mut::<Tuning>());
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        profile.selected.hero = HeroId::Ranger;
        profile.selected.weapon = WeaponId::Crossbow;
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Realms);
        app.update();
        app.update();
        app
    }

    /// Emberwood's objectives are done, which opens Frostfang in builds
    /// without `unlocked` too.
    fn open_frostfang(app: &mut App) {
        let needed = app.world().resource::<Tuning>().realms.objectives_to_unlock;
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        profile.realm_progress.entry(RealmId::Emberwood).or_default().objectives_done = needed;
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

    fn on_show(app: &App) -> RealmId {
        app.world().resource::<OnShow>().0
    }

    fn screens(app: &mut App) -> Vec<ChangeScreen> {
        app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
    }

    fn queued(app: &App) -> Vec<Command> {
        app.world().resource::<CommandQueue>().iter().copied().collect()
    }

    #[test]
    fn the_trial_button_steps_through_the_open_trials_and_round_again() {
        assert_eq!(next_trial(0, 0), 0, "none open: stays a plain run");
        assert_eq!((next_trial(0, 2), next_trial(1, 2), next_trial(2, 2)), (1, 2, 0));
        let profile = Profile { trial: 2, ..Profile::default() };
        let mut queue = CommandQueue::default();
        assert_eq!(trial_waiting(&queue, &profile), 2);
        queue.push_back(Command::SetTrial { trial: 1 });
        assert_eq!(trial_waiting(&queue, &profile), 1, "the waiting pick wins");
    }

    #[test]
    fn every_realm_has_its_own_little_map() {
        let realms = Realms::shipped();
        let maps: Vec<Vec<u8>> =
            RealmId::ALL.iter().map(|&realm| map_pixels(realm, &realms.spec(realm).terrain)).collect();
        let (width, height) = MAP_TILES;
        for (realm, map) in RealmId::ALL.iter().zip(&maps) {
            assert_eq!(map.len(), (width * height * 4) as usize, "{realm:?}");
        }
        for (i, a) in maps.iter().enumerate() {
            for b in &maps[i + 1..] {
                assert_ne!(a, b, "two realms look alike");
            }
        }
        // The woods have trees and grass on them, not one flat colour.
        let woods: std::collections::BTreeSet<_> = maps[0].chunks(4).collect();
        assert!(woods.len() >= 4, "{} colours", woods.len());
    }

    #[test]
    fn a_realms_little_map_is_drawn_from_its_own_ground() {
        let woods = TerrainMix::default();
        let flooded = TerrainMix { water: 0.9, sand: 0.95, ..woods };
        let water = tile_color(RealmId::Frostfang, Tile::Water);
        let count = |mix: &TerrainMix| {
            map_pixels(RealmId::Frostfang, mix).chunks(4).filter(|pixel| pixel[..3] == water).count()
        };
        assert!(count(&flooded) > count(&woods), "more water drawn for a wetter mix");
    }

    #[test]
    fn a_realm_the_tuning_lists_can_be_picked_and_begun() {
        let mut app = app();
        let woods = app.world().resource::<Tuning>().realms.spec(RealmId::Emberwood).clone();
        app.world_mut().resource_mut::<Tuning>().realms.realms.insert(RealmId::Frostfang, woods);
        open_frostfang(&mut app);
        press(&mut app, Part::Realms, 1);
        assert_eq!(on_show(&app), RealmId::Frostfang);
        assert_eq!(
            queued(&app),
            vec![Command::SetLoadout {
                hero: HeroId::Ranger,
                weapon: Some(WeaponId::Crossbow),
                dragon: DragonId::Cinder,
                realm: RealmId::Frostfang,
            }]
        );
        press(&mut app, Part::Begin, 1);
        assert!(app.world().contains_resource::<Departure>());
    }

    #[test]
    fn a_realm_is_open_locked_until_the_one_before_gives_its_objectives_or_still_to_come() {
        let mut realms = Realms::shipped();
        without_kulzar(&mut realms);
        let woods = realms.spec(RealmId::Emberwood).clone();
        realms.realms.insert(RealmId::Frostfang, woods);
        let needed = realms.objectives_to_unlock;
        let mut profile = Profile::default();
        assert_eq!(standing(RealmId::Emberwood, &profile, &realms, false), Standing::Open, "always open");
        assert_eq!(
            standing(RealmId::Frostfang, &profile, &realms, false),
            Standing::Locked { before: RealmId::Emberwood, done: 0, needed },
            "listed but locked"
        );
        assert_eq!(standing(RealmId::Caldera, &profile, &realms, false), Standing::ComingSoon);
        profile.record_realm_run(RealmId::Emberwood, needed - 1, 60.0, false);
        assert_eq!(
            standing(RealmId::Frostfang, &profile, &realms, false),
            Standing::Locked { before: RealmId::Emberwood, done: needed - 1, needed }
        );
        profile.record_realm_run(RealmId::Emberwood, 9, 60.0, false);
        assert_eq!(standing(RealmId::Frostfang, &profile, &realms, false), Standing::Open, "unlocked");
        assert_eq!(
            standing(RealmId::Caldera, &profile, &realms, true),
            Standing::ComingSoon,
            "unlock-all lists nothing"
        );
        assert_eq!(standing(RealmId::Frostfang, &Profile::default(), &realms, true), Standing::Open);
    }

    #[test]
    fn a_locked_card_says_what_opens_it() {
        let line = |lang| {
            say_with(
                lang,
                Key::RealmLocked,
                &[&3, &5, &emberbound_domain::lexicon::text(lang, Key::Realm(RealmId::Emberwood))],
            )
        };
        assert_eq!(line(Lang::En), "LOCKED: 3/5 OBJECTIVES IN YARPAK WOODS");
        assert_eq!(line(Lang::Tr), "KİLİTLİ: YARPAK ORMANI DİYARINDA 3/5 GÖREV");
    }

    #[test]
    fn a_listed_realms_card_names_its_last_boss_over_the_chain() {
        let mut app = app();
        let lang = app.world().resource::<Language>().0;
        let chain = boss_chain(RealmId::Emberwood, &app.world().resource::<Tuning>().realms);
        assert_eq!(chain, [[BossKind::MossWyrm], [BossKind::FrostDrake], [BossKind::AshenTyrant]]);
        let mut lines = app.world_mut().query_filtered::<&Text, With<BossChain>>();
        let lines: Vec<String> = lines.iter(app.world()).map(|text| text.0.clone()).collect();
        let named = say(lang, Key::DragonName(BossKind::AshenTyrant));
        assert!(lines.contains(&named), "the last boss is named: {lines:?}");
        assert!(lines.contains(&chain_line(lang, &chain, false)), "and the chain to it: {lines:?}");
        assert_eq!(chain_line(Lang::En, &chain, false), "YOSGAR > BUZHAN > KULHAN");
        assert_eq!(chain_line(Lang::En, &chain, true), "YOSGAR, BUZHAN > KULHAN", "any order once cleared");
        let kulzar = boss_chain(RealmId::Caldera, &app.world().resource::<Tuning>().realms);
        assert_eq!(
            chain_line(Lang::En, &kulzar, false),
            "KORDAG > CINKAGAN > YELTUN > YOSGAR + BUZHAN + SAHRAK > KULHAN",
            "the elders come together"
        );
        let mut realms = Realms::shipped();
        without_kulzar(&mut realms);
        assert!(boss_chain(RealmId::Caldera, &realms).is_empty(), "a realm still to come has none");
    }

    #[test]
    fn it_opens_on_the_selected_realm_with_begin_focused() {
        let mut app = app();
        assert_eq!(on_show(&app), RealmId::Emberwood);
        let begin = part(&mut app, Part::Begin);
        assert_eq!(app.world().resource::<MenuFocus>().0, Some(begin));
        assert_eq!(app.world().resource::<Maps>().0.len(), RealmId::ALL.len());
    }

    #[test]
    fn a_realm_still_to_come_is_shown_but_not_picked_and_begin_brings_back_the_selected_one() {
        let mut app = app_with(|tuning| without_kulzar(&mut tuning.realms));
        // One step back from the woods wraps round to the last realm.
        press(&mut app, Part::Realms, -1);
        assert_eq!(on_show(&app), RealmId::Caldera);
        assert_eq!(app.world().resource::<Carousel>().on_show, RealmId::ALL.len() - 1);
        assert!(queued(&app).is_empty(), "Caldera cannot be played yet");
        press(&mut app, Part::Begin, 1);
        assert!(!app.world().contains_resource::<Departure>());
        assert_eq!(on_show(&app), RealmId::Emberwood);
    }

    /// Buzkar is listed (#190): showing it picks it, and Begin sets off.
    #[test]
    fn buzkar_can_be_picked_and_begun() {
        let mut app = app();
        open_frostfang(&mut app);
        press(&mut app, Part::Realms, 1);
        assert_eq!(on_show(&app), RealmId::Frostfang);
        let picked = queued(&app);
        assert!(matches!(picked[..], [Command::SetLoadout { realm: RealmId::Frostfang, .. }]), "{picked:?}");
        press(&mut app, Part::Begin, 1);
        assert!(app.world().contains_resource::<Departure>());
    }

    #[test]
    fn picking_the_woods_keeps_the_hero_weapon_and_dragon_waiting() {
        let mut app = app_with(|tuning| without_kulzar(&mut tuning.realms));
        let waiting_pick = Command::SetLoadout {
            hero: HeroId::Bastion,
            weapon: Some(WeaponId::Halberd),
            dragon: DragonId::Cinder,
            realm: RealmId::Marsh,
        };
        app.world_mut().resource_mut::<CommandQueue>().push_back(waiting_pick);
        press(&mut app, Part::Realms, -1);
        assert_eq!(queued(&app), vec![waiting_pick], "nothing to pick: the waiting pick stays");
        press(&mut app, Part::Realms, 1);
        assert_eq!(
            queued(&app),
            vec![Command::SetLoadout {
                hero: HeroId::Bastion,
                weapon: Some(WeaponId::Halberd),
                dragon: DragonId::Cinder,
                realm: RealmId::Emberwood,
            }]
        );
    }

    #[test]
    fn begin_on_the_woods_starts_the_run_after_the_flare() {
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
    fn back_returns_to_the_dragons() {
        let mut app = app();
        press(&mut app, Part::Back, 1);
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::Dragons)]);
        app.world_mut().resource_mut::<MenuInput>().back = true;
        app.update();
        assert_eq!(screens(&mut app), [ChangeScreen(GameState::Dragons)]);
    }
}
