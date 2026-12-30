//! The ember vale: where the spark bowl in the camp's meadow leads, and the
//! player flies the dragon itself. Embers hang over the vale in trails; the
//! stick or the keys steer, and the clock waits for the first push. Landed (or
//! gone back early), what was gathered is paid, a little more for each flight
//! in a row, and counts for that dragon's hearts. Then the bowl rests for some
//! hours.
//!
//! The rules are `emberbound_domain::flight`. Menus only: nothing here runs in
//! a run. The vale is drawn as the camp is (`crate::hub::stage`), from ordinary
//! world sprites the 3D view gives their twins.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::{
    ChangeScreen, FxRng, GameCue, GameState, Heading, HeroState, Language, MainCamera, MenuInput, Player,
    PlayerProfile, RunSetup, SpriteAnim, SpriteId, SpriteLibrary, Terrain, Today, Tuning, ViewAngle, YSort,
    animate_sprites, layer,
};
use emberbound_domain::bond::BondRules;
use emberbound_domain::flight::{Flight, FlightRules, Landing, middle};
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::ports::RandomSource;
use emberbound_domain::profile::DragonId;

use crate::achievements::TopBoard;
use crate::hub::stage::{DRAGON_FPS, HERO_MIDDLE, TORCH_FPS, camp_hero, dragon_of};
use crate::hub::{pushed, veil};
use crate::menu::{MenuFocus, MenuItem, MenuPressed, back_button, button};
use crate::theme::{self, font};
use crate::widgets::{DeviceText, hint_backing, label, panel, say, say_with, set_text, text_shadow};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Flyer>()
        .add_systems(OnEnter(GameState::EmberVale), lay_ground.in_set(RunSetup::Reset))
        .add_systems(OnEnter(GameState::EmberVale), (raise, lay_out).in_set(RunSetup::Spawn))
        .add_systems(
            Update,
            (choose, fly, move_dragon, show_embers, follow, show_board, show_landing)
                .chain()
                .before(animate_sprites)
                .run_if(in_state(GameState::EmberVale)),
        )
        // After the menus have moved the focus for the frame.
        .add_systems(PostUpdate, hold_focus.run_if(in_state(GameState::EmberVale)))
        .add_systems(OnExit(GameState::EmberVale), leave);
}

/// How high over the ground the dragon flies and the embers hang.
const HEIGHT: f32 = 24.0;
/// How far the dragon and the embers bob, and how quickly.
const DRAGON_BOB: f32 = 1.5;
const BOB: f32 = 1.6;
const BOB_RATE: f32 = 5.0;
/// How much larger than its art an ember is, plain and golden, and the share
/// of its burning it dwindles over, at the end.
const PLAIN: f32 = 1.4;
const GOLDEN: f32 = 2.0;
const GOLDEN_TINT: Color = Color::srgb(1.0, 0.92, 0.35);
const DWINDLE: f32 = 0.25;
/// How much of the dragon's way from the vale's middle the camera follows, how
/// far up the screen it looks, and how quickly it goes.
const LEASH: f32 = 0.9;
const LOOK_UP: f32 = 14.0;
const FOLLOW_RATE: f32 = 5.0;
/// The longest step in one frame, so a slow one skips no ember.
const STEP: f32 = 0.05;
/// From how many embers in a row on the chain is told.
const CHAIN_SHOWN: u32 = 3;
const BOARD_TOP: f32 = 14.0;
const BOARD_WIDTH: f32 = 460.0;
const LANDING_WIDTH: f32 = 600.0;
/// What stands in the vale: the bowl's twin in the middle, stones and torches
/// at its edge, by their feet.
const STANDS: [(SpriteId, f32, (f32, f32)); 9] = [
    (SpriteId::Hearth, 4.0, (0.0, 0.0)),
    (SpriteId::Balbal, 0.0, (-205.0, 88.0)),
    (SpriteId::Balbal, 0.0, (214.0, 82.0)),
    (SpriteId::Balbal, 0.0, (-222.0, -76.0)),
    (SpriteId::Balbal, 0.0, (206.0, -92.0)),
    (SpriteId::CampTorchLit, TORCH_FPS, (-272.0, 4.0)),
    (SpriteId::CampTorchLit, TORCH_FPS, (272.0, 4.0)),
    (SpriteId::CampTorchLit, TORCH_FPS, (-10.0, 126.0)),
    (SpriteId::CampTorchLit, TORCH_FPS, (10.0, -126.0)),
];

/// The flight under way, and what the last one came to.
#[derive(Resource, Debug, Default)]
pub struct Flyer {
    flight: Option<Flight>,
    landing: Option<(DragonId, Landing)>,
    /// Nobody watches (the window lost focus): the flight waits for a push.
    waits: bool,
    /// Flies by itself, from ember to ember: for screenshots.
    pub by_itself: bool,
}

impl Flyer {
    /// The way to the nearest ember, for one that flies by itself.
    fn to_nearest(&self, rules: &FlightRules) -> Vec2 {
        let Some(flight) = &self.flight else { return Vec2::ZERO };
        let ways = flight.embers.iter().map(|ember| Vec2::from(ember.at(rules)) - Vec2::from(flight.at));
        let nearest = ways.min_by(|a, b| a.length().total_cmp(&b.length()));
        nearest.map_or(Vec2::X, |way| way.normalize_or(Vec2::X))
    }
}

/// The dragon the player is.
#[derive(Component)]
struct Flown;
/// An ember over the vale, by its number in the flight.
#[derive(Component, Debug)]
struct Lit(u32);
#[derive(Component)]
struct Board;
/// The board's lines, the large one first.
#[derive(Component)]
struct Line(usize);
/// The line that says how to fly, until the first push.
#[derive(Component)]
struct Hint;
#[derive(Component)]
struct LandingPanel;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Back,
    /// Holds the keyboard's focus and does nothing: the keys that fly are the
    /// menus' keys too, and Enter must not press Back.
    Rest,
    /// Under what the flight came to.
    Home,
}

/// Where the vale's point `at` is in the world, however the view turns it.
fn to_world(at: Vec2) -> Vec2 {
    Vec2::from(middle()) + ViewAngle::get().to_ground(at)
}

/// Lays the vale and gets the dragon ready, as the camp's setup does.
fn lay_ground(
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    mut terrain: ResMut<Terrain>,
    mut hero: ResMut<HeroState>,
    mut flyer: ResMut<Flyer>,
) {
    let angle = ViewAngle::get();
    let rules = &tuning.bond.flight;
    *terrain = Terrain::Valley(rules.ground(|step| angle.to_screen(step.into()).into()));
    *hero = camp_hero(&profile, &tuning);
    flyer.flight = Some(Flight::new(rules));
    flyer.landing = None;
    flyer.waits = false;
}

fn raise(
    mut commands: Commands,
    library: Res<SpriteLibrary>,
    tuning: Res<Tuning>,
    hero: Res<HeroState>,
    mut camera: Query<&mut Transform, With<MainCamera>>,
) {
    for (id, fps, at) in STANDS {
        let mut thing = commands.spawn((
            library.sprite(id),
            Anchor::BOTTOM_CENTER,
            Transform::from_translation(to_world(at.into()).extend(layer::ACTORS)),
            YSort,
            DespawnOnExit(GameState::EmberVale),
        ));
        if fps > 0.0 {
            thing.insert(SpriteAnim::looping(library.frames(id), fps));
        }
        if id == SpriteId::CampTorchLit {
            thing.insert(emberbound_core::TorchLight(1.0));
        }
    }
    let shown = dragon_of(&hero, &tuning);
    commands.spawn((
        // The view's ring and lantern go with whoever the player is.
        Player,
        Flown,
        library.animated(shown, DRAGON_FPS),
        Heading::default(),
        Anchor(Vec2::ZERO),
        Transform::from_translation(to_world(Vec2::Y * HERO_MIDDLE).extend(layer::ACTORS)),
        YSort,
        DespawnOnExit(GameState::EmberVale),
    ));
    if let Ok(mut camera) = camera.single_mut() {
        camera.translation = to_world(aim(Vec2::ZERO)).extend(camera.translation.z);
    }
}

fn lay_out(mut commands: Commands, library: Res<SpriteLibrary>, language: Res<Language>) {
    let lang = language.0;
    commands.spawn(veil(GameState::EmberVale));
    commands
        .spawn((
            DespawnOnExit(GameState::EmberVale),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            // The vale shows through, and the stick takes the touches.
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            root.spawn((
                Item::Rest,
                MenuItem { order: 0, adjustable: false },
                Node { position_type: PositionType::Absolute, ..default() },
                BackgroundColor(Color::NONE),
                Pickable::IGNORE,
            ));
            root.spawn((Item::Back, back_button(1000, say(lang, Key::Back), &library)));
            root.spawn(across(Val::Auto, px(BOARD_TOP))).with_children(|middle| {
                middle.spawn((
                    Board,
                    TopBoard,
                    Visibility::Inherited,
                    Pickable::IGNORE,
                    panel(Node {
                        width: px(BOARD_WIDTH),
                        padding: UiRect::axes(px(14), px(8)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(4),
                        ..default()
                    }),
                    children![
                        (
                            Line(0),
                            label("", font::TITLE, theme::XP),
                            TextLayout::new(Justify::Center, LineBreak::NoWrap),
                            text_shadow(font::TITLE)
                        ),
                        (
                            Line(1),
                            label("", font::SMALL, theme::PARCHMENT),
                            TextLayout::justify(Justify::Center),
                            text_shadow(font::SMALL)
                        ),
                    ],
                ));
            });
            root.spawn((
                Hint,
                across(px(14), Val::Auto),
                children![(
                    label("", font::SMALL, theme::PARCHMENT),
                    text_shadow(font::SMALL),
                    hint_backing(),
                    DeviceText { keyboard: Key::FlightHintKeys, touch: Some(Key::FlightHintTouch) },
                )],
            ));
        });
}

/// A row across the screen, its content in the middle.
fn across(bottom: Val, top: Val) -> impl Bundle {
    (
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            top,
            bottom,
            left: px(0),
            right: px(0),
            justify_content: JustifyContent::Center,
            ..default()
        },
    )
}

/// Keeps the keyboard's focus where it does nothing in flight, and on the way
/// home after it.
fn hold_focus(items: Query<(Entity, &Item)>, focus: Option<ResMut<MenuFocus>>) {
    let Some(mut focus) = focus else { return };
    let of = |wanted: Item| items.iter().find(|(_, item)| **item == wanted).map(|(entity, _)| entity);
    let held = of(Item::Home).or_else(|| of(Item::Rest));
    if held.is_some() && focus.0 != held {
        focus.0 = held;
    }
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    intent: Res<MenuInput>,
    items: Query<&Item>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    let chosen = |press: &MenuPressed| matches!(items.get(press.item), Ok(Item::Back | Item::Home));
    if pressed.read().any(chosen) || intent.back {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

/// Flies the dragon where it is steered, and lands it once the time is up.
fn fly(
    time: Res<Time>,
    (queue, input): (Res<emberbound_core::CommandQueue>, Res<MenuInput>),
    tuning: Res<Tuning>,
    hero: Res<HeroState>,
    clock: Res<Today>,
    mut flyer: ResMut<Flyer>,
    mut profile: ResMut<PlayerProfile>,
    mut rng: ResMut<FxRng>,
    mut cues: MessageWriter<GameCue>,
) {
    let rules = &tuning.bond.flight;
    let push = if flyer.by_itself { flyer.to_nearest(rules) } else { pushed(&queue) };
    flyer.waits = input.unwatched || (flyer.waits && push == Vec2::ZERO);
    if flyer.waits {
        return;
    }
    let Some(flight) = &mut flyer.flight else { return };
    let caught = flight.step(time.delta_secs().min(STEP), push.into(), rules, || rng.range(-1.0, 1.0));
    if caught > 0 {
        cues.write(GameCue::Spark { streak: flight.chain.min(u32::from(u8::MAX)) as u8 });
    }
    if flight.over() {
        let landing = land(&mut flyer, &mut profile, &tuning.bond, hero.dragon, clock.now);
        if landing.is_some_and(|landing| landing.hearts > 0) {
            cues.write(GameCue::Wish);
        }
    }
}

/// Ends the flight and pays what it gathered.
fn land(
    flyer: &mut Flyer,
    profile: &mut PlayerProfile,
    rules: &BondRules,
    dragon: DragonId,
    now: u64,
) -> Option<Landing> {
    let points = flyer.flight.take()?.points;
    let landing = profile.land(rules, dragon, points, now);
    flyer.landing = Some((dragon, landing));
    Some(landing)
}

/// Gone back in the middle of a flight, what it gathered is kept.
fn leave(
    tuning: Res<Tuning>,
    hero: Res<HeroState>,
    clock: Res<Today>,
    mut flyer: ResMut<Flyer>,
    mut profile: ResMut<PlayerProfile>,
) {
    if flyer.flight.as_ref().is_some_and(|flight| flight.points > 0) {
        land(&mut flyer, &mut profile, &tuning.bond, hero.dragon, clock.now);
    }
    flyer.flight = None;
}

fn move_dragon(
    time: Res<Time>,
    flyer: Res<Flyer>,
    tuning: Res<Tuning>,
    hero: Res<HeroState>,
    library: Res<SpriteLibrary>,
    dragon: Single<(&mut Transform, &mut Anchor, &mut Sprite, &mut SpriteAnim, &mut Heading), With<Flown>>,
) {
    let (mut transform, mut anchor, mut sprite, mut anim, mut heading) = dragon.into_inner();
    let shown = dragon_of(&hero, &tuning);
    // Drawn above where it is over the ground, so its shadow falls there.
    let bob = (time.elapsed_secs() * BOB_RATE).sin() * DRAGON_BOB;
    anchor.0.y = -(HEIGHT - HERO_MIDDLE + bob) / library.size(shown).y.max(1.0);
    // Landed, it hovers where it is.
    let mut look = Vec2::ZERO;
    if let Some(flight) = &flyer.flight {
        let to = to_world(Vec2::from(flight.at) + Vec2::Y * HERO_MIDDLE);
        transform.translation = to.extend(transform.translation.z);
        look = flight.velocity.into();
    }
    // Barely moving, it keeps its side.
    let look = if look.length() > 4.0 { look } else { Vec2::ZERO };
    let facing = heading.turn(look, time.delta_secs());
    library.face(&mut sprite, &mut anim, shown, facing, None);
}

/// Draws every ember where the flight has it.
fn show_embers(
    time: Res<Time>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    flyer: Res<Flyer>,
    mut lit: Query<(Entity, &Lit, &mut Transform)>,
    mut commands: Commands,
) {
    let rules = &tuning.bond.flight;
    let embers = flyer.flight.as_ref().map_or(&[][..], |flight| &flight.embers);
    let stand = |ember: &emberbound_domain::flight::Ember| {
        let bob = (time.elapsed_secs() * BOB_RATE + ember.id as f32).sin() * BOB;
        let at = Vec2::from(ember.at(rules)) + Vec2::Y * (HEIGHT + bob);
        let full = if ember.golden { GOLDEN } else { PLAIN };
        let size = full * (ember.left(rules) / DWINDLE).clamp(0.1, 1.0);
        Transform::from_translation(to_world(at).extend(layer::ACTORS)).with_scale(Vec3::splat(size))
    };
    for (entity, &Lit(id), mut transform) in &mut lit {
        match embers.iter().find(|ember| ember.id == id) {
            // The y-sort owns its depth.
            Some(ember) => {
                let to = stand(ember);
                transform.translation = to.translation.truncate().extend(transform.translation.z);
                transform.scale = to.scale;
            }
            None => commands.entity(entity).despawn(),
        }
    }
    for ember in embers.iter().filter(|ember| !lit.iter().any(|(_, lit, _)| lit.0 == ember.id)) {
        let mut sprite = library.sprite(SpriteId::EmberOrb);
        if ember.golden {
            sprite.color = GOLDEN_TINT;
        }
        commands.spawn((Lit(ember.id), sprite, stand(ember), YSort, DespawnOnExit(GameState::EmberVale)));
    }
}

/// The point the camera looks at with the dragon over `at`.
fn aim(at: Vec2) -> Vec2 {
    at * LEASH + Vec2::Y * LOOK_UP
}

fn follow(time: Res<Time>, flyer: Res<Flyer>, mut camera: Query<&mut Transform, With<MainCamera>>) {
    let (Some(flight), Ok(mut camera)) = (&flyer.flight, camera.single_mut()) else { return };
    let ease = 1.0 - (-FOLLOW_RATE * time.delta_secs()).exp();
    let to = camera.translation.truncate().lerp(to_world(aim(flight.at.into())), ease);
    camera.translation = to.extend(camera.translation.z);
}

/// What the next heart needs, after `points`.
fn next_heart(rules: &BondRules, points: u32, lang: Lang) -> String {
    match rules.next_medal(points) {
        Some(points) => say_with(lang, Key::FlightNext, &[&points]),
        None => say(lang, Key::FlightAll),
    }
}

/// Keeps the board on the flight, and takes it and the hint away in their time.
fn show_board(
    tuning: Res<Tuning>,
    language: Res<Language>,
    flyer: Res<Flyer>,
    mut board: Query<&mut Visibility, (With<Board>, Without<Hint>)>,
    mut hint: Query<&mut Visibility, With<Hint>>,
    mut texts: Query<(&Line, &mut Text)>,
) {
    let (lang, flight) = (language.0, flyer.flight.as_ref());
    let shows = |shown: bool| if shown { Visibility::Inherited } else { Visibility::Hidden };
    for mut visibility in &mut board {
        visibility.set_if_neq(shows(flight.is_some()));
    }
    for mut visibility in &mut hint {
        visibility.set_if_neq(shows(flight.is_some_and(|flight| !flight.begun())));
    }
    let Some(flight) = flight else { return };
    for (&Line(index), mut text) in &mut texts {
        let line = match index {
            0 => say_with(lang, Key::FlightScore, &[&flight.points, &(flight.left.ceil() as u32)]),
            _ if flight.chain >= CHAIN_SHOWN => say_with(lang, Key::FlightChain, &[&flight.chain]),
            _ => next_heart(&tuning.bond, flight.points, lang),
        };
        set_text(&mut text, line);
    }
}

/// What `landing` came to, line by line, the large one first.
fn landing_lines(dragon: DragonId, landing: &Landing, rules: &BondRules, lang: Lang) -> Vec<String> {
    let mut lines = vec![say_with(lang, Key::FlightResult, &[&landing.points, &landing.best])];
    if landing.gold > 0 {
        lines.push(say_with(lang, Key::FlightPaid, &[&landing.gold]));
    }
    let bonus = rules.flight.streak_bonus(landing.streak);
    if bonus > 0 {
        lines.push(say_with(lang, Key::FlightStreak, &[&landing.streak, &bonus]));
    }
    if let Some((done, scales)) = crate::missions::finished(landing.missions, lang) {
        lines.push(format!("{done} {scales}"));
    }
    lines.push(if landing.hearts > 0 {
        let name = say(lang, Key::Companion(dragon));
        let percent = (rules.breath * 100.0).round() as u32 * landing.hearts;
        say_with(lang, Key::FlightWon, &[&name, &landing.hearts, &percent])
    } else {
        next_heart(rules, landing.best, lang)
    });
    lines
}

/// `seconds` until the next flight, in words.
pub(crate) fn rests(seconds: u64, lang: Lang) -> String {
    let minutes = seconds.div_ceil(60);
    say_with(lang, Key::FlightRests, &[&(minutes / 60), &(minutes % 60)])
}

/// Shows what the flight came to, and the way home.
fn show_landing(
    mut commands: Commands,
    tuning: Res<Tuning>,
    language: Res<Language>,
    profile: Res<PlayerProfile>,
    clock: Res<Today>,
    flyer: Res<Flyer>,
    shown: Query<(), With<LandingPanel>>,
) {
    let Some((dragon, landing)) = flyer.landing.filter(|_| shown.is_empty()) else { return };
    let lang = language.0;
    let mut lines = landing_lines(dragon, &landing, &tuning.bond, lang);
    let wait = profile.flights.ready_in(clock.now, &tuning.bond.flight);
    if wait > 0 {
        lines.push(rests(wait, lang));
    }
    commands
        .spawn((
            LandingPanel,
            DespawnOnExit(GameState::EmberVale),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn(panel(Node {
                width: px(LANDING_WIDTH),
                padding: UiRect::axes(px(24), px(20)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(12),
                ..default()
            }))
            .with_children(|page| {
                page.spawn((
                    label(say(lang, Key::ValeName), font::TITLE, theme::EMBER),
                    text_shadow(font::TITLE),
                ));
                for (index, line) in lines.into_iter().enumerate() {
                    let color = if index == 0 { theme::XP } else { theme::PARCHMENT };
                    page.spawn((label(line, font::BODY, color), TextLayout::justify(Justify::Center)));
                }
                page.spawn((Item::Home, button(1, say(lang, Key::Back), font::BODY, 240.0)));
            });
        });
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::{CommandQueue, CorePlugin};
    use emberbound_domain::command::Intent;

    use super::*;

    const NOW: u64 = 1_800_000_000;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<MenuFocus>()
            .add_message::<MenuPressed>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(33),
            ))
            .add_plugins(plugin);
        app.world_mut().resource_mut::<Today>().now = NOW;
        app.update();
        go(&mut app, GameState::EmberVale);
        app
    }

    fn go(app: &mut App, screen: GameState) {
        app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
        app.update();
    }

    fn count<T: Component>(app: &mut App) -> usize {
        app.world_mut().query::<&T>().iter(app.world()).count()
    }

    fn profile(app: &App) -> &PlayerProfile {
        app.world().resource::<PlayerProfile>()
    }

    /// The player is the dragon: a push moves it, and only then the clock runs.
    #[test]
    fn a_push_flies_the_dragon_and_starts_the_clock() {
        let mut app = app();
        for _ in 0..30 {
            app.update();
        }
        let left = |app: &App| app.world().resource::<Flyer>().flight.as_ref().unwrap().left;
        let whole = app.world().resource::<Tuning>().bond.flight.seconds;
        assert_eq!(left(&app), whole, "it waits for the first push");
        let right = ViewAngle::get().steer(Vec2::X);
        let live = Intent { movement: right.into(), ..default() };
        app.world_mut().resource_mut::<CommandQueue>().set_live(live);
        for _ in 0..30 {
            app.update();
        }
        assert!(left(&app) < whole);
        let at = app.world().resource::<Flyer>().flight.as_ref().unwrap().at;
        assert!(at.0 > 40.0 && at.1.abs() < 1.0, "{at:?}");
        let mut dragons = app.world_mut().query_filtered::<&Transform, (With<Flown>, With<Player>)>();
        let drawn = dragons.single(app.world()).unwrap().translation.truncate();
        assert!(drawn.distance(to_world(Vec2::from(at) + Vec2::Y * HERO_MIDDLE)) < 0.01);
    }

    /// Behind another window the clock stands still, until the next push.
    #[test]
    fn a_flight_nobody_watches_waits() {
        let mut app = app();
        let left = |app: &App| app.world().resource::<Flyer>().flight.as_ref().unwrap().left;
        let push = |app: &mut App, movement: Vec2| {
            let live = Intent { movement: movement.into(), ..default() };
            app.world_mut().resource_mut::<CommandQueue>().set_live(live);
            for _ in 0..10 {
                app.update();
            }
        };
        push(&mut app, Vec2::X);
        app.world_mut().resource_mut::<MenuInput>().unwatched = true;
        push(&mut app, Vec2::ZERO);
        app.world_mut().resource_mut::<MenuInput>().unwatched = false;
        let before = left(&app);
        push(&mut app, Vec2::ZERO);
        assert_eq!(left(&app), before);
        push(&mut app, Vec2::X);
        assert!(left(&app) < before);
    }

    /// A whole flight: it is paid once, wins hearts, and shows what it came to.
    #[test]
    fn a_flight_is_flown_to_its_end_and_paid() {
        let mut app = app();
        app.world_mut().resource_mut::<Flyer>().by_itself = true;
        let mut steps = 0;
        while app.world().resource::<Flyer>().flight.is_some() {
            app.update();
            let embers = app.world().resource::<Flyer>().flight.as_ref().map_or(0, |f| f.embers.len());
            assert_eq!(count::<Lit>(&mut app), embers);
            steps += 1;
            assert!(steps < 3_000, "it never ends");
        }
        app.update();
        let (_, landing) = app.world().resource::<Flyer>().landing.unwrap();
        assert!(landing.points > 0 && landing.hearts > 0 && landing.streak == 1, "{landing:?}");
        assert_eq!(profile(&app).gold, landing.gold);
        assert_eq!(profile(&app).bond(DragonId::Cinder).best, landing.points);
        assert_eq!(profile(&app).flights.last, Some(NOW));
        assert_eq!(count::<LandingPanel>(&mut app), 1);
        go(&mut app, GameState::Hearth);
        assert_eq!(profile(&app).gold, landing.gold, "leaving pays nothing twice");
        assert_eq!(count::<Lit>(&mut app) + count::<LandingPanel>(&mut app), 0);
    }

    #[test]
    fn going_back_early_keeps_what_was_gathered_and_an_empty_flight_costs_nothing() {
        let mut app = app();
        go(&mut app, GameState::Hearth);
        assert_eq!(profile(&app).flights.last, None, "nothing caught, nothing used up");
        go(&mut app, GameState::EmberVale);
        app.world_mut().resource_mut::<Flyer>().by_itself = true;
        while app.world().resource::<Flyer>().flight.as_ref().unwrap().points < 3 {
            app.update();
        }
        go(&mut app, GameState::Hearth);
        assert!(profile(&app).gold >= 3);
        assert_eq!(profile(&app).flights.streak, 1);
    }

    #[test]
    fn back_and_the_back_input_lead_to_the_camp() {
        let mut app = app();
        let mut items = app.world_mut().query::<(Entity, &Item)>();
        let back = items.iter(app.world()).find(|(_, item)| **item == Item::Back).unwrap().0;
        app.world_mut().write_message(MenuPressed { item: back, step: 1 });
        app.update();
        let asked: Vec<_> = app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect();
        assert_eq!(asked, [ChangeScreen(GameState::MainMenu)]);
    }
}
