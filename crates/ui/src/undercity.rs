//! The undercity (#549), down the stairs in camp: a place to walk through, a
//! hall for each realm, one behind the other, its foes in stone on their
//! plinths. One not beaten yet stands under a cloth. Before a statue its
//! plaque shows: who it was, and how many were slain. The gate to the next
//! hall is barred until the next realm is open. Tapping a statue walks the hero
//! over to it; Back, the back input or the stairs return to the camp.
//!
//! Where everything stands and where the hero can walk is
//! `emberbound_domain::undercity`; how it is drawn is [`stage`]. Menus only:
//! nothing here runs in a run.

mod stage;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{
    ChangeScreen, CommandQueue, GameState, Halls, Language, MainCamera, MenuInput, PlayerProfile, RunSetup,
    SpriteLibrary, Tuning,
};
use emberbound_domain::bestiary::Foe;
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::profile::RealmId;
use emberbound_domain::route::Floor;
use emberbound_domain::undercity::{Near, STAIRS, START, beaten, hall};

use crate::hub::{Lens, pushed, put, veil};
use crate::menu::{FocusRing, MenuFocus, MenuItem, MenuPressed, back_button};
use crate::theme::{self, font};
use crate::widgets::{
    DeviceText, hint_backing, label, panel, say, say_with, set_text, text_shadow, title_beside_back,
};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Visitor>()
        .add_plugins(stage::plugin)
        // Before the stage is set: it stands the hero where this says.
        .add_systems(OnEnter(GameState::Undercity), enter.in_set(RunSetup::Reset).after(stage::lay_ground))
        .add_systems(
            Update,
            (choose, walk, place, read, name_hall).chain().run_if(in_state(GameState::Undercity)),
        )
        // After the menus have moved the focus for the frame.
        .add_systems(PostUpdate, hold_focus.run_if(in_state(GameState::Undercity)));
}

/// How large a statue's tap target is, about its feet, and at least how large
/// in pixels.
const TARGET: Vec2 = Vec2::new(38.0, 46.0);
const TARGET_LEAST: f32 = 56.0;
const PLAQUE_WIDTH: f32 = 400.0;
const PLAQUE_DOWN: f32 = 84.0;
const PLAQUE_ASIDE: f32 = 24.0;

/// Where a tap sends the hero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Goal {
    Statue(Foe),
    Gate,
    Stairs,
}

/// Where the hero stands in the undercity, and where they are walking to.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Visitor {
    at: (f32, f32),
    goal: Option<Goal>,
    way: Option<(f32, f32)>,
}

impl Default for Visitor {
    fn default() -> Self {
        Self { at: START, goal: None, way: None }
    }
}

impl Visitor {
    /// Walks the hero over to `foe`'s statue, as a tap on it does.
    pub fn visit(&mut self, foe: Foe) {
        self.head_for(Some(Goal::Statue(foe)));
    }

    /// Walks the hero to the shut gate, if one is left.
    pub fn try_gate(&mut self) {
        self.head_for(Some(Goal::Gate));
    }

    /// Whether they are where the last tap sent them.
    pub fn arrived(&self) -> bool {
        self.goal.is_none()
    }

    fn head_for(&mut self, goal: Option<Goal>) {
        self.goal = goal;
        self.way = None;
    }
}

/// What a tap in the undercity is on.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Statue(Foe),
    Gate,
    Stairs,
    Back,
    /// The open plaque: a tap on it is no tap on what it covers.
    Plaque,
    /// Holds the keyboard's focus and does nothing: the walk keys are the
    /// menus' keys too, and Enter must not press Back.
    Rest,
}

/// The plaque read, and what it is of.
#[derive(Component, Debug, PartialEq, Eq)]
struct Plaque(Near);

/// The name of the hall the hero is in, and how many of its foes are beaten.
#[derive(Component)]
struct HallName;
#[derive(Component)]
struct HallTally;

fn enter(
    mut commands: Commands,
    library: Res<SpriteLibrary>,
    language: Res<Language>,
    halls: Res<Halls>,
    mut visitor: ResMut<Visitor>,
) {
    let lang = language.0;
    *visitor = Visitor::default();
    commands.spawn(veil(GameState::Undercity));
    let statues = halls.0.halls.iter().flat_map(|hall| &hall.statues).map(|statue| Item::Statue(statue.foe));
    let gate = halls.0.shut.map(|_| Item::Gate);
    let targets: Vec<Item> = statues.chain(gate).chain([Item::Stairs]).collect();
    commands
        .spawn((
            DespawnOnExit(GameState::Undercity),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            // The halls show through, and take no taps of their own.
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            for (order, item) in targets.into_iter().enumerate() {
                let mut target = root.spawn((
                    item,
                    MenuItem { order: 10 + order as u32, adjustable: false },
                    Node { position_type: PositionType::Absolute, ..default() },
                    BackgroundColor(Color::NONE),
                ));
                // No box shows round the figure.
                let mut ring = None;
                target.with_children(|target| {
                    ring = Some(target.spawn((Node::default(), Pickable::IGNORE)).id());
                });
                target.insert(ring.map_or(FocusRing(Entity::PLACEHOLDER), FocusRing));
            }
            root.spawn((
                Item::Rest,
                MenuItem { order: 0, adjustable: false },
                Node { position_type: PositionType::Absolute, ..default() },
                BackgroundColor(Color::NONE),
                Pickable::IGNORE,
            ));
            root.spawn((Item::Back, back_button(1000, say(lang, Key::Back), &library)));
            root.spawn((
                label(say(lang, Key::MenuUndercity), font::TITLE, theme::EMBER),
                TextShadow { color: theme::FLAME, ..text_shadow(font::TITLE) },
                title_beside_back(),
            ));
            root.spawn((
                crate::notch::Edge::Right(24.0),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(18),
                    right: px(24),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::End,
                    row_gap: px(4),
                    ..default()
                },
                Pickable::IGNORE,
                children![
                    (HallName, label("", font::BODY, theme::XP), text_shadow(font::BODY)),
                    (HallTally, label("", font::SMALL, theme::PARCHMENT), text_shadow(font::SMALL)),
                ],
            ));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(14),
                    left: px(0),
                    right: px(0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
                children![(
                    label("", font::SMALL, theme::PARCHMENT),
                    text_shadow(font::SMALL),
                    hint_backing(),
                    DeviceText { keyboard: Key::HallHintKeys, touch: Some(Key::HallHintTouch) },
                )],
            ));
        });
}

/// Keeps the keyboard's focus where it does nothing ([`Item::Rest`]).
fn hold_focus(items: Query<(Entity, &Item)>, focus: Option<ResMut<MenuFocus>>) {
    let Some(mut focus) = focus else { return };
    let rest = items.iter().find(|(_, item)| **item == Item::Rest).map(|(entity, _)| entity);
    if rest.is_some() && focus.0 != rest {
        focus.0 = rest;
    }
}

fn choose(
    mut pressed: MessageReader<MenuPressed>,
    intent: Res<MenuInput>,
    items: Query<&Item>,
    mut visitor: ResMut<Visitor>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    let mut leaves = intent.back;
    for press in pressed.read() {
        match items.get(press.item) {
            Ok(&Item::Statue(foe)) => visitor.visit(foe),
            Ok(Item::Gate) => visitor.try_gate(),
            Ok(Item::Stairs) => visitor.head_for(Some(Goal::Stairs)),
            Ok(Item::Back) => leaves = true,
            Ok(Item::Plaque | Item::Rest) | Err(_) => {}
        }
    }
    if leaves {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

/// Walks the hero: by the stick or the keys, or towards whatever was tapped.
/// The stairs lead back to the camp.
fn walk(
    time: Res<Time>,
    queue: Res<CommandQueue>,
    tuning: Res<Tuning>,
    halls: Res<Halls>,
    mut visitor: ResMut<Visitor>,
    mut screens: MessageWriter<ChangeScreen>,
) {
    let undercity = &halls.0;
    // As fast as in the camp.
    let stride = tuning.hub.speed * time.delta_secs().min(0.1);
    let (movement, at) = (pushed(&queue), visitor.at);
    if movement != Vec2::ZERO {
        visitor.head_for(None);
        visitor.at = undercity.walk(at, (movement * stride).into());
    } else if let Some(goal) = visitor.goal {
        let to = match goal {
            Goal::Statue(foe) => undercity.statue(foe).map(|statue| statue.before()),
            Goal::Gate => undercity.before_gate(),
            // The first step up.
            Goal::Stairs => Some((STAIRS.0, STAIRS.1 - 12.0)),
        };
        match to.and_then(|to| undercity.step_to(at, to, stride, &mut visitor.way)) {
            Some(next) => visitor.at = next,
            None => visitor.head_for(None),
        }
    } else {
        return;
    }
    if undercity.on_stairs(visitor.at) && !undercity.on_stairs(at) {
        screens.write(ChangeScreen(GameState::MainMenu));
    }
}

/// Keeps every tap target on what it is of as the camera moves.
fn place(
    halls: Res<Halls>,
    window: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Option<Res<UiScale>>,
    camera: Query<(&Transform, &Projection), With<MainCamera>>,
    mut items: Query<(&Item, &mut Node)>,
) {
    let (Ok(window), Ok(camera)) = (window.single(), camera.single()) else { return };
    let scale = ui_scale.map_or(1.0, |scale| scale.0);
    let Some(lens) = Lens::of(window, scale, camera, Halls::from_world) else { return };
    for (item, mut node) in &mut items {
        let foot = match *item {
            Item::Statue(foe) => halls.0.statue(foe).map(|statue| statue.at),
            Item::Gate => halls.0.before_gate(),
            Item::Stairs => Some(STAIRS),
            Item::Back | Item::Plaque | Item::Rest => None,
        };
        let Some(foot) = foot else { continue };
        let size = (TARGET * lens.scale).max(Vec2::splat(TARGET_LEAST));
        put(&mut node, lens.show(foot.into()) - Vec2::new(size.x * 0.5, size.y));
        if node.width != px(size.x) {
            node.width = px(size.x);
            node.height = px(size.y);
        }
    }
}

/// Shows the plaque of whatever the hero stands before, on the side of the
/// screen away from it.
fn read(
    mut commands: Commands,
    halls: Res<Halls>,
    visitor: Res<Visitor>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    plaques: Query<(Entity, &Plaque)>,
) {
    // Nobody stops at every plaque they are sent past.
    let near = if visitor.arrived() { halls.0.near(visitor.at) } else { None };
    let shown = plaques.iter().next();
    if shown.map(|(_, plaque)| plaque.0) == near {
        return;
    }
    for (plaque, _) in &plaques {
        commands.entity(plaque).despawn();
    }
    let Some(near) = near else { return };
    let left = visitor.at.0 >= 0.0;
    commands.spawn((Plaque(near), plaque(near, &profile, left, language.0)));
}

/// What there is to read of `near`.
fn plaque(near: Near, profile: &PlayerProfile, left: bool, lang: Lang) -> impl Bundle {
    let none = String::new;
    let (name, epithet, tally, lore) = match near {
        Near::Gate(realm) => {
            let realm = say(lang, Key::Realm(realm));
            let shut = say_with(lang, Key::HallShut, &[&realm]);
            (realm, none(), none(), shut)
        }
        Near::Statue(foe) => match (profile.slain.count(foe), foe) {
            (0, _) => (say(lang, Key::FoeUnknown), none(), none(), say(lang, Key::FoeUnknownBlurb)),
            (count, foe) => {
                let (name, epithet) = match foe {
                    Foe::Monster(kind) => (say(lang, Key::Monster(kind)), none()),
                    Foe::Boss(kind) => {
                        (say(lang, Key::DragonName(kind)), say(lang, Key::DragonEpithet(kind)))
                    }
                };
                (name, epithet, say_with(lang, Key::FoeSlain, &[&count]), say(lang, Key::FoeLore(foe)))
            }
        },
    };
    let shows = |line: &String| Node {
        display: if line.is_empty() { Display::None } else { Display::Flex },
        ..default()
    };
    let (epithet_shows, tally_shows) = (shows(&epithet), shows(&tally));
    let (aside, auto) = (px(PLAQUE_ASIDE), Val::Auto);
    (
        DespawnOnExit(GameState::Undercity),
        Item::Plaque,
        MenuItem { order: 1001, adjustable: false },
        // It keeps its own frame, focused or not.
        FocusRing(Entity::PLACEHOLDER),
        GlobalZIndex(1),
        panel(Node {
            position_type: PositionType::Absolute,
            top: px(PLAQUE_DOWN),
            left: if left { aside } else { auto },
            right: if left { auto } else { aside },
            width: px(PLAQUE_WIDTH),
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(22), px(18)),
            row_gap: px(10),
            ..default()
        }),
        children![
            label(name, font::TITLE, theme::EMBER),
            (epithet_shows, children![label(epithet, font::BODY, theme::PARCHMENT)]),
            (tally_shows, children![label(tally, font::BODY, theme::XP)]),
            (label(lore, font::BODY, theme::PARCHMENT), bevy::text::LineHeight::RelativeToFont(1.35)),
        ],
    )
}

/// Names the hall the hero is in, and how many of its foes they have beaten.
fn name_hall(
    halls: Res<Halls>,
    visitor: Res<Visitor>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    mut names: Query<&mut Text, (With<HallName>, Without<HallTally>)>,
    mut tallies: Query<&mut Text, With<HallTally>>,
) {
    let lang = language.0;
    let realm = halls.0.hall_at(visitor.at).map_or(RealmId::default(), |hall| hall.realm);
    let foes = hall(&tuning.realms, realm);
    for mut text in &mut names {
        set_text(&mut text, say(lang, Key::Realm(realm)));
    }
    for mut text in &mut tallies {
        let beaten = beaten(&foes, &profile.slain);
        set_text(&mut text, say_with(lang, Key::HallBeaten, &[&beaten, &foes.len()]));
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::{CorePlugin, Stone};
    use emberbound_domain::bestiary::{BossKind, MonsterKind};
    use emberbound_domain::command::Intent;
    use emberbound_domain::lexicon::{text, upper};
    use emberbound_domain::undercity::WALL;

    use super::*;

    const SLIME: Foe = Foe::Monster(MonsterKind::Slime);
    const WYRM: Foe = Foe::Boss(BossKind::MossWyrm);

    /// The undercity of someone who has slain 42 slimes, in the first `realms`
    /// realms.
    fn app(realms: usize) -> App {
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
        let needed = app.world().resource::<Tuning>().realms.objectives_to_unlock;
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        profile.slain.add(SLIME, 42);
        for &realm in &RealmId::ALL[..realms - 1] {
            profile.record_realm_run(realm, needed, 60.0, false);
        }
        app.add_systems(
            OnEnter(GameState::Undercity),
            // Builds for testing open every realm.
            (move |mut halls: ResMut<Halls>| {
                halls.0.halls.truncate(realms);
                halls.0.shut = RealmId::ALL.get(realms).copied();
            })
            .in_set(RunSetup::Reset)
            .after(stage::lay_ground)
            .before(enter),
        );
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Undercity);
        app.update();
        app.update();
        app
    }

    fn shows(app: &mut App, key: Key) -> bool {
        let line = upper(Lang::En, text(Lang::En, key));
        app.world_mut().query::<&Text>().iter(app.world()).any(|text| text.0 == line)
    }

    fn tap(app: &mut App, wanted: Item) {
        let mut items = app.world_mut().query::<(Entity, &Item)>();
        let item = items.iter(app.world()).find(|(_, item)| **item == wanted).unwrap().0;
        app.world_mut().write_message(MenuPressed { item, step: 1 });
        app.update();
        for _ in 0..600 {
            if app.world().resource::<Visitor>().arrived() {
                break;
            }
            app.update();
        }
        app.update();
        app.update();
    }

    fn screens(app: &mut App) -> Vec<ChangeScreen> {
        app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
    }

    #[test]
    fn a_tapped_statue_is_walked_to_and_read_and_an_unbeaten_one_stays_covered() {
        let mut app = app(1);
        assert_eq!(app.world_mut().query::<&Plaque>().iter(app.world()).count(), 0, "nothing at the stairs");
        tap(&mut app, Item::Statue(SLIME));
        assert!(shows(&mut app, Key::FoeLore(SLIME)));
        tap(&mut app, Item::Statue(WYRM));
        assert!(shows(&mut app, Key::FoeUnknownBlurb));
        assert!(!shows(&mut app, Key::FoeLore(WYRM)), "its story waits until it is beaten");
        assert!(!shows(&mut app, Key::FoeLore(SLIME)), "one plaque at a time");
        let at = app.world().resource::<Visitor>().at;
        tap(&mut app, Item::Plaque);
        assert_eq!(app.world().resource::<Visitor>().at, at, "a tap on the plaque sends nobody off");
        assert!(shows(&mut app, Key::FoeUnknownBlurb), "and leaves it open");
        assert_eq!(app.world_mut().query::<&Stone>().iter(app.world()).count(), 1, "one is uncovered");
        assert!(screens(&mut app).is_empty());
    }

    #[test]
    fn the_gate_is_barred_until_the_next_realm_opens() {
        let mut shut = app(1);
        tap(&mut shut, Item::Gate);
        let mut plaques = shut.world_mut().query::<&Plaque>();
        assert_eq!(plaques.single(shut.world()).unwrap().0, Near::Gate(RealmId::Frostfang));
        let up = |app: &mut App| {
            for _ in 0..120 {
                let up = emberbound_core::ViewAngle::get().steer(Vec2::Y);
                let live = Intent { movement: up.into(), ..default() };
                app.world_mut().resource_mut::<CommandQueue>().set_live(live);
                app.update();
            }
            app.world().resource::<Visitor>().at.1
        };
        assert!(up(&mut shut) < WALL);
        let mut open = app(2);
        open.world_mut().resource_mut::<Visitor>().at = (0.0, 0.0);
        assert!(up(&mut open) > WALL + 60.0, "through to the second hall");
        assert!(shows(&mut open, Key::Realm(RealmId::Frostfang)), "which is named");
    }

    #[test]
    fn the_stairs_and_back_lead_up_to_the_camp() {
        for item in [Item::Stairs, Item::Back] {
            let mut app = app(1);
            let mut items = app.world_mut().query::<(Entity, &Item)>();
            let entity = items.iter(app.world()).find(|(_, each)| **each == item).unwrap().0;
            app.world_mut().write_message(MenuPressed { item: entity, step: 1 });
            let mut asked = Vec::new();
            for _ in 0..200 {
                app.update();
                asked.extend(screens(&mut app));
            }
            assert_eq!(asked, [ChangeScreen(GameState::MainMenu)], "{item:?}");
        }
    }
}
