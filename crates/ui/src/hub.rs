//! The Hearth camp (#424), where the game opens: the fire in the middle,
//! the people of the camp round it, and the hero walking among them with
//! the stick or the keys (Kivo trots behind). Near someone, a speech bubble
//! with their name shows over them and the Talk button lights; Talk (or E,
//! or Enter) has them greet the hero with one of their lines, and a second
//! Talk opens their screen: the Smith the Forge, the Quartermaster the
//! equipment, the Alchemist the potions, the Tailor the Shop, the
//! Chronicler the records, the Dragon keeper the dragons, and the realm
//! gate the hero screen, where a run begins. On touch, tapping someone
//! walks the hero over and starts the talk. Back from any of those screens
//! returns here, the hero still standing where they talked.
//!
//! Who stands where is `assets/data/hub.ron` (`emberbound_domain::hub`);
//! what each opens is [`opens`]. The wallet sits top right, Settings and the
//! Daily challenge top left. The Simple menu setting shows the old grid menu
//! (`crate::main_menu`) instead. Menus only: nothing here runs in a run.

use bevy::prelude::*;
use emberbound_core::{
    ChangeScreen, CommandQueue, DailyRun, FxRng, GameState, Language, PlayerProfile, SpriteLibrary,
    StartDaily, Tuning, hero_cycle,
};
use emberbound_domain::daily::status_line;
use emberbound_domain::hub::{HubTable, NpcId, NpcLook};
use emberbound_domain::lexicon::{Key, Lang};
use emberbound_domain::ports::RandomSource;
use emberbound_pixelart::UiIcon;

use crate::hearth::{HearthFire, backdrop};
use crate::menu::{MenuItem, MenuPressed};
use crate::potions::PotionsReturn;
use crate::theme::{self, font};
use crate::widgets::{DeviceText, label, say, say_with, set_text, sprite_image, text_shadow, ui_icon};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<CampHero>()
        .add_systems(OnEnter(GameState::Hearth), spawn_camp)
        .add_systems(Update, (choose, walk, place, show_bubble).chain().run_if(in_state(GameState::Hearth)))
        // After the menus have moved the focus for the frame.
        .add_systems(PostUpdate, keep_talk_focused.run_if(in_state(GameState::Hearth)));
}

/// The fire's dimming behind the camp.
const FIRE_DIM: f32 = 0.35;
/// Where the fire sits on the screen, and how much of it the camp's reach
/// spans each way, in percent.
const FIRE_AT: (f32, f32) = (50.0, 58.0);
const SPAN: (f32, f32) = (44.0, 30.0);
/// A figure's magnification, and its node.
const FIGURE_SCALE: f32 = 4.0;
const FIGURE: f32 = 72.0;
/// The Talk button, where the attack button sits in a run: a thumb's reach.
const TALK_SIZE: f32 = 96.0;

/// Where the hero stands in the camp, who they are walking to, and who is
/// talking to them. Kept between visits, so Back returns beside whoever
/// opened the screen.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct CampHero {
    /// Camp units from the fire; `None` until the camp is first entered.
    at: Option<(f32, f32)>,
    /// Tapped to walk to.
    target: Option<NpcId>,
    /// Greeted by, and with which line.
    talking: Option<(NpcId, u8)>,
}

/// What a button in the camp does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    /// Someone of the camp: tapped, the hero walks over and talks.
    Npc(NpcId),
    Talk,
    Settings,
    Daily,
}

/// A figure of the camp, placed by [`place`].
#[derive(Component, Debug, Clone, Copy, PartialEq)]
enum Figure {
    Npc(NpcId),
    Hero,
    /// Kivo, a step behind the hero.
    Kivo,
}

#[derive(Component)]
struct Bubble;
#[derive(Component)]
struct BubbleText;
#[derive(Component)]
struct TalkCaption;

/// The screen talking to `npc` opens.
pub(crate) fn opens(npc: NpcId) -> GameState {
    match npc {
        NpcId::Smith => GameState::Forge,
        NpcId::Quartermaster => GameState::Equipment,
        NpcId::Alchemist => GameState::Potions,
        NpcId::Tailor => GameState::Shop,
        NpcId::Chronicler => GameState::Records,
        NpcId::DragonKeeper => GameState::Dragons,
        NpcId::RealmGate => GameState::Heroes,
    }
}

/// The prop beside `npc`, as an icon.
fn prop(npc: NpcId) -> UiIcon {
    match npc {
        NpcId::Smith => UiIcon::Forge,
        NpcId::Quartermaster => UiIcon::Equipment,
        NpcId::Alchemist => UiIcon::PotionHeal,
        NpcId::Tailor => UiIcon::Shop,
        NpcId::Chronicler => UiIcon::Records,
        NpcId::DragonKeeper => UiIcon::Dragon,
        NpcId::RealmGate => UiIcon::Realms,
    }
}

/// Where camp point `at` is on the screen, in percent.
fn on_screen(hub: &HubTable, (x, y): (f32, f32)) -> (f32, f32) {
    (FIRE_AT.0 + x / hub.half_size.0 * SPAN.0, FIRE_AT.1 - y / hub.half_size.1 * SPAN.1)
}

/// A node centred (feet at the bottom) on camp point `at`.
fn standing(node: &mut Node, hub: &HubTable, at: (f32, f32)) {
    let (left, top) = on_screen(hub, at);
    if node.left != percent(left) || node.top != percent(top) {
        node.left = percent(left);
        node.top = percent(top);
    }
}

fn figure_node() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: px(FIGURE),
        height: px(FIGURE),
        // Centred on its spot, its feet on it.
        margin: UiRect { left: px(-FIGURE / 2.0), top: px(-FIGURE), ..default() },
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::FlexEnd,
        ..default()
    }
}

fn spawn_camp(
    mut commands: Commands,
    fire: Res<HearthFire>,
    library: Res<SpriteLibrary>,
    profile: Res<PlayerProfile>,
    tuning: Res<Tuning>,
    language: Res<Language>,
    daily: Res<DailyRun>,
    mut hero: ResMut<CampHero>,
) {
    let lang = language.0;
    let hub = &tuning.hub;
    if hero.at.is_none() {
        hero.at = Some(hub.start);
    }
    hero.target = None;
    // A screen visited is a talk ended: back here, they greet anew.
    hero.talking = None;
    let runs = profile.stats.runs;
    let weapon = profile.selected.weapon;
    commands
        .spawn((
            DespawnOnExit(GameState::Hearth),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            BackgroundColor(theme::NIGHT),
        ))
        .with_children(|root| {
            root.spawn(backdrop(&fire, FIRE_DIM));
            for spec in hub.shown(runs) {
                let figure = match spec.look {
                    NpcLook::Hero(who) => {
                        sprite_image(&library, hero_cycle(who.starting_weapon(), false), FIGURE_SCALE, 3.0)
                    }
                    NpcLook::Gate => {
                        sprite_image(&library, emberbound_core::SpriteId::ShrineStone, FIGURE_SCALE, 1.0)
                    }
                };
                // A first-time player is shown the gate and the Smith.
                let hint = runs == 0 && matches!(spec.npc, NpcId::RealmGate | NpcId::Smith);
                let mut npc_item = root.spawn((
                    Item::Npc(spec.npc),
                    Figure::Npc(spec.npc),
                    MenuItem { order: 10 + spec.npc as u32, adjustable: false },
                    figure_node(),
                    BackgroundColor(Color::NONE),
                ));
                let mut ring = None;
                npc_item.with_children(|npc| {
                    // Its focus shows on a ring of its own, so the figure
                    // keeps no box round it.
                    ring = Some(npc.spawn((Node::default(), Pickable::IGNORE)).id());
                    if hint {
                        npc.spawn((label("!", font::TITLE, theme::XP), text_shadow(font::TITLE)));
                    }
                    npc.spawn(ui_icon(&library, prop(spec.npc), 1.5, theme::EMBER));
                    npc.spawn((figure, Pickable::IGNORE));
                    npc.spawn((
                        label(say(lang, Key::NpcName(spec.npc)), font::SMALL, theme::PARCHMENT),
                        text_shadow(font::SMALL),
                    ));
                });
                if let Some(ring) = ring {
                    npc_item.insert(crate::menu::FocusRing(ring));
                }
            }
            root.spawn((Figure::Kivo, figure_node(), Pickable::IGNORE)).with_children(|kivo| {
                kivo.spawn((
                    sprite_image(
                        &library,
                        emberbound_core::SpriteId::CompanionHatchling,
                        FIGURE_SCALE * 0.6,
                        4.0,
                    ),
                    Pickable::IGNORE,
                ));
            });
            root.spawn((Figure::Hero, figure_node(), Pickable::IGNORE)).with_children(|figure| {
                figure.spawn((
                    sprite_image(&library, hero_cycle(weapon, false), FIGURE_SCALE, 4.0),
                    Pickable::IGNORE,
                ));
            });
            // The speech bubble, over whoever is in reach.
            root.spawn((
                Bubble,
                Pickable::IGNORE,
                Visibility::Hidden,
                crate::widgets::panel(Node {
                    position_type: PositionType::Absolute,
                    padding: UiRect::axes(px(12), px(6)),
                    margin: UiRect { left: px(-140.0), top: px(-FIGURE - 56.0), ..default() },
                    width: px(280),
                    justify_content: JustifyContent::Center,
                    ..default()
                }),
                children![(
                    BubbleText,
                    label("", font::SMALL, theme::PARCHMENT),
                    TextLayout::justify(Justify::Center)
                )],
            ));
            // Talk, bottom right, where a thumb finds the attack button.
            root.spawn((
                Item::Talk,
                MenuItem { order: 0, adjustable: false },
                Node {
                    position_type: PositionType::Absolute,
                    right: px(48),
                    bottom: px(40),
                    width: px(TALK_SIZE),
                    height: px(TALK_SIZE),
                    border: px(3).all(),
                    border_radius: BorderRadius::MAX,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(theme::PANEL.with_alpha(0.85)),
                BorderColor::all(theme::PANEL_BORDER),
                children![(TalkCaption, label(say(lang, Key::HubTalk), font::BODY, theme::MUTED))],
            ));
            // Settings and the daily challenge, top left; the wallet top right.
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: px(20),
                top: px(16),
                column_gap: px(10),
                ..default()
            })
            .with_children(|corner| {
                corner.spawn(pill(
                    Item::Settings,
                    1,
                    ui_icon(&library, UiIcon::Settings, 2.0, theme::PARCHMENT),
                    say(lang, Key::MenuSettings),
                ));
                let line = emberbound_domain::lexicon::upper(
                    lang,
                    &status_line(lang, &profile.daily, daily.today, daily.seconds_left),
                );
                corner.spawn(pill(Item::Daily, 2, ui_icon(&library, UiIcon::Daily, 2.0, theme::XP), line));
            });
            root.spawn((
                Node { position_type: PositionType::Absolute, top: px(20), right: px(24), ..default() },
                children![(
                    label(say_with(lang, Key::GoldAmount, &[&profile.gold]), font::TITLE, theme::XP),
                    text_shadow(font::TITLE),
                )],
            ));
            root.spawn((
                Node { position_type: PositionType::Absolute, bottom: px(14), left: px(24), ..default() },
                Pickable::IGNORE,
                children![(
                    label("", font::SMALL, theme::MUTED),
                    text_shadow(font::SMALL),
                    DeviceText { keyboard: Key::HubHintKeys, touch: Some(Key::HubHintTouch) },
                )],
            ));
        });
}

/// A small button in a corner: an icon and a caption.
fn pill(item: Item, order: u32, icon: impl Bundle, caption: String) -> impl Bundle {
    (
        item,
        MenuItem { order, adjustable: false },
        Node {
            min_height: px(48),
            padding: UiRect::axes(px(12), px(6)),
            border: px(2).all(),
            border_radius: BorderRadius::MAX,
            column_gap: px(8),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_BORDER),
        children![icon, label(caption, font::SMALL, theme::PARCHMENT)],
    )
}

/// Keeps the keyboard's focus on Talk: the walk keys are the menus' keys
/// too, and must not move it to Settings or a far NPC, so Enter talks.
fn keep_talk_focused(items: Query<(Entity, &Item)>, focus: Option<ResMut<crate::menu::MenuFocus>>) {
    let Some(mut focus) = focus else { return };
    let talk = items.iter().find(|(_, item)| **item == Item::Talk).map(|(entity, _)| entity);
    if talk.is_some() && focus.0 != talk {
        focus.0 = talk;
    }
}

/// What a press of Talk (or E, or a tap on whoever is in reach) does: the
/// first greets, the second opens their screen.
fn talk(
    hero: &mut CampHero,
    near: Option<NpcId>,
    hub: &HubTable,
    rng: &mut FxRng,
    screens: &mut MessageWriter<ChangeScreen>,
    potions_return: &mut PotionsReturn,
) {
    let Some(npc) = near else { return };
    match hero.talking {
        Some((talking, _)) if talking == npc => {
            if npc == NpcId::Alchemist {
                potions_return.0 = GameState::Hearth;
            }
            screens.write(ChangeScreen(opens(npc)));
        }
        _ => {
            let lines = hub.spec(npc).map_or(1, |spec| spec.greetings).max(1);
            // Cosmetic: which line never changes anything else.
            let line = rng.index(usize::from(lines)) as u8;
            hero.talking = Some((npc, line));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn choose(
    mut pressed: MessageReader<MenuPressed>,
    items: Query<&Item>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    mut hero: ResMut<CampHero>,
    mut rng: ResMut<FxRng>,
    mut screens: MessageWriter<ChangeScreen>,
    mut daily: MessageWriter<StartDaily>,
    mut potions_return: ResMut<PotionsReturn>,
) {
    let hub = &tuning.hub;
    let near = hero.at.and_then(|at| hub.in_reach(at, profile.stats.runs));
    let mut wants_talk = keys.is_some_and(|keys| keys.just_pressed(KeyCode::KeyE));
    for press in pressed.read() {
        match items.get(press.item) {
            Ok(Item::Talk) => wants_talk = true,
            Ok(&Item::Npc(npc)) if near == Some(npc) => wants_talk = true,
            Ok(&Item::Npc(npc)) => hero.target = Some(npc),
            Ok(Item::Settings) => _ = screens.write(ChangeScreen(GameState::Settings)),
            Ok(Item::Daily) => _ = daily.write(StartDaily),
            Err(_) => {}
        }
    }
    if wants_talk {
        talk(&mut hero, near, hub, &mut rng, &mut screens, &mut potions_return);
    }
}

/// Walks the hero: by the stick or the keys, or towards whoever was tapped
/// (then greets them on arrival). Walking off ends a talk.
fn walk(
    time: Res<Time>,
    queue: Res<CommandQueue>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    mut hero: ResMut<CampHero>,
    mut rng: ResMut<FxRng>,
) {
    let hub = &tuning.hub;
    let Some(at) = hero.at else { return };
    let dt = time.delta_secs().min(0.1);
    // The input adapter turned the stick onto a run's slanted ground; the
    // camp is drawn flat on the screen, so turn it back.
    let ground = Vec2::from(queue.live().movement);
    let movement = if ground == Vec2::ZERO {
        ground
    } else {
        emberbound_core::ViewAngle::get().to_screen(ground).normalize_or_zero() * ground.length().min(1.0)
    };
    let next = if movement != Vec2::ZERO {
        hero.target = None;
        Some(hub.walk(at, (movement.x * hub.speed * dt, movement.y * hub.speed * dt)))
    } else if let Some(target) = hero.target {
        match hub.step_towards(at, target, dt) {
            Some(next) => Some(next),
            None => {
                // Arrived: they greet the hero.
                hero.target = None;
                if hero.talking.is_none_or(|(npc, _)| npc != target) {
                    let lines = hub.spec(target).map_or(1, |spec| spec.greetings).max(1);
                    hero.talking = Some((target, rng.index(usize::from(lines)) as u8));
                }
                None
            }
        }
    } else {
        None
    };
    if let Some(next) = next {
        hero.at = Some(next);
    }
    let near = hero.at.and_then(|at| hub.in_reach(at, profile.stats.runs));
    if hero.talking.is_some_and(|(npc, _)| Some(npc) != near) {
        hero.talking = None;
    }
}

/// Stands every figure where the camp puts it.
fn place(tuning: Res<Tuning>, hero: Res<CampHero>, mut figures: Query<(&Figure, &mut Node)>) {
    let hub = &tuning.hub;
    let Some(at) = hero.at else { return };
    for (figure, mut node) in &mut figures {
        let spot = match figure {
            Figure::Hero => at,
            // A step behind, towards the fire.
            Figure::Kivo => (at.0 - at.0.signum() * 18.0, at.1 + 6.0),
            Figure::Npc(npc) => match hub.spec(*npc) {
                Some(spec) => spec.at,
                None => continue,
            },
        };
        standing(&mut node, hub, spot);
    }
}

/// The bubble over whoever is in reach: their name, or their greeting once
/// they talk; and the Talk button's caption.
#[allow(clippy::type_complexity)]
fn show_bubble(
    tuning: Res<Tuning>,
    hero: Res<CampHero>,
    profile: Res<PlayerProfile>,
    language: Res<Language>,
    mut bubble: Query<(&mut Node, &mut Visibility), With<Bubble>>,
    mut texts: Query<(&mut Text, &mut TextColor, Has<BubbleText>), Or<(With<BubbleText>, With<TalkCaption>)>>,
) {
    let hub = &tuning.hub;
    let lang: Lang = language.0;
    let near = hero.at.and_then(|at| hub.in_reach(at, profile.stats.runs));
    for (mut node, mut visibility) in &mut bubble {
        let shown = if near.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        visibility.set_if_neq(shown);
        if let Some(spec) = near.and_then(|npc| hub.spec(npc)) {
            standing(&mut node, hub, spec.at);
        }
    }
    for (mut text, mut color, is_bubble) in &mut texts {
        let (words, tint) = match (near, hero.talking, is_bubble) {
            (Some(npc), Some((talking, line)), true) if talking == npc => {
                (say(lang, Key::NpcGreeting(npc, line)), theme::PARCHMENT)
            }
            (Some(npc), _, true) => (say(lang, Key::NpcName(npc)), theme::EMBER),
            (Some(npc), Some((talking, _)), false) if talking == npc => (say(lang, Key::HubOpen), theme::XP),
            (Some(_), _, false) => (say(lang, Key::HubTalk), theme::EMBER),
            (None, _, true) => (String::new(), theme::PARCHMENT),
            (None, _, false) => (say(lang, Key::HubTalk), theme::MUTED),
        };
        set_text(&mut text, words);
        color.set_if_neq(TextColor(tint));
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .add_message::<MenuPressed>()
            .init_resource::<PotionsReturn>()
            .add_plugins((crate::hearth::plugin, plugin));
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Hearth);
        app.update();
        app
    }

    fn press(app: &mut App, wanted: Item) {
        let mut items = app.world_mut().query::<(Entity, &Item)>();
        let item = items.iter(app.world()).find(|(_, item)| **item == wanted).map(|(entity, _)| entity);
        app.world_mut().write_message(MenuPressed { item: item.unwrap(), step: 1 });
        app.update();
    }

    fn screens(app: &mut App) -> Vec<ChangeScreen> {
        app.world_mut().resource_mut::<Messages<ChangeScreen>>().drain().collect()
    }

    fn stand_by(app: &mut App, npc: NpcId) {
        let at = app.world().resource::<Tuning>().hub.spec(npc).unwrap().at;
        app.world_mut().resource_mut::<CampHero>().at = Some((at.0 + 5.0, at.1));
        app.update();
    }

    #[test]
    fn every_npc_opens_its_screen_on_the_second_talk() {
        for &npc in NpcId::ALL {
            let mut app = app();
            stand_by(&mut app, npc);
            press(&mut app, Item::Talk);
            assert!(screens(&mut app).is_empty(), "{npc:?}: the first talk greets");
            assert_eq!(app.world().resource::<CampHero>().talking.map(|(who, _)| who), Some(npc));
            press(&mut app, Item::Talk);
            assert_eq!(screens(&mut app), [ChangeScreen(opens(npc))], "{npc:?}");
        }
    }

    #[test]
    fn the_gate_starts_a_run_through_the_hero_screen_and_the_alchemist_returns_here() {
        assert_eq!(opens(NpcId::RealmGate), GameState::Heroes);
        let mut app = app();
        stand_by(&mut app, NpcId::Alchemist);
        press(&mut app, Item::Talk);
        press(&mut app, Item::Talk);
        assert_eq!(app.world().resource::<PotionsReturn>().0, GameState::Hearth);
    }

    #[test]
    fn talking_far_from_anyone_does_nothing_and_a_tap_walks_over_and_greets() {
        let mut app = app();
        press(&mut app, Item::Talk);
        assert!(screens(&mut app).is_empty());
        assert_eq!(app.world().resource::<CampHero>().talking, None);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ));
        press(&mut app, Item::Npc(NpcId::Chronicler));
        // Walk there, a frame at a time.
        for _ in 0..2_000 {
            app.update();
            if app.world().resource::<CampHero>().talking.is_some() {
                break;
            }
        }
        let hero = *app.world().resource::<CampHero>();
        assert_eq!(hero.talking.map(|(who, _)| who), Some(NpcId::Chronicler), "{hero:?}");
    }

    #[test]
    fn the_keys_walk_across_the_screen_and_never_move_the_focus_off_talk() {
        let mut app = app();
        app.add_plugins(crate::menu::plugin);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ));
        app.update();
        // D, as the input adapter hands it on: turned onto the run's ground.
        let right = emberbound_core::ViewAngle::get().steer(Vec2::X);
        app.world_mut()
            .resource_mut::<CommandQueue>()
            .set_live(emberbound_domain::command::Intent { movement: (right.x, right.y), ..default() });
        let before = app.world().resource::<CampHero>().at.unwrap();
        app.update();
        app.update();
        let after = app.world().resource::<CampHero>().at.unwrap();
        assert!(after.0 > before.0 && (after.1 - before.1).abs() < 1e-3, "{before:?} -> {after:?}");

        // S, then Enter: the menu's keys may not open Settings.
        app.world_mut().resource_mut::<emberbound_core::MenuInput>().navigate = IVec2::new(0, -1);
        app.update();
        app.update();
        let mut items = app.world_mut().query::<(Entity, &Item)>();
        let talk = items.iter(app.world()).find(|(_, item)| **item == Item::Talk).map(|(entity, _)| entity);
        assert_eq!(app.world().resource::<crate::menu::MenuFocus>().0, talk, "the focus stays on Talk");
        app.world_mut().resource_mut::<emberbound_core::MenuInput>().navigate = IVec2::ZERO;
        app.world_mut().resource_mut::<emberbound_core::MenuInput>().confirm = true;
        app.update();
        assert!(!screens(&mut app).contains(&ChangeScreen(GameState::Settings)));
    }

    #[test]
    fn back_finds_the_hero_where_they_talked() {
        let mut app = app();
        stand_by(&mut app, NpcId::Smith);
        let at = app.world().resource::<CampHero>().at;
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Forge);
        app.update();
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Hearth);
        app.update();
        assert_eq!(app.world().resource::<CampHero>().at, at);
    }
}
