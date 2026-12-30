//! The large map, over the frozen run: far more ground than the minimap,
//! with everything it marks, and beside it each boss and open objective
//! with its icon, its line and how far it is. A tap or click anywhere, Back,
//! Esc or `M` closes it and the fight goes on.
//!
//! It pauses the fight ([`Command::Pause`]) for as long as it shows: a phone
//! has no thumb to spare for reading a map in a fight. The ground beyond
//! what the run keeps loaded is the run's own, worked out on the side
//! ([`super::ground`]) a few chunks a frame from the hero outwards, and left
//! dark until it is.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{
    CommandQueue, GameState, HeroState, Language, MenuInput, OpenMap, PauseScreen, RunPhase, SpriteLibrary,
};
use emberbound_domain::command::Command;
use emberbound_domain::lexicon::{Key, Lang, text, upper};
use emberbound_domain::objective::line;
use emberbound_pixelart::MapIcon;

use super::ground::{Area, MapGround};
use super::icons::{kind_icon, lair_icon, map_icon};
use super::marks::{MarkParts, View, drawn, show, spawn_marks};
use super::sights::{Sights, paces, place_at};
use super::{crisp, snapped};
use crate::theme::{self, font};
use crate::widgets::{DeviceText, label, say, say_with, text_shadow};

/// The most entries the list beside the map has room for.
const LIST_MOST: usize = 6;
/// The map's height, and the least and most it is wide, in design pixels.
const MAP_HEIGHT: f32 = 620.0;
const MAP_WIDTH: (f32, f32) = (540.0, 1000.0);
/// The width of the list beside it, and what the rest of the screen keeps.
const LIST_WIDTH: f32 = 300.0;
const AROUND: f32 = 88.0;
/// About how wide a tile and a pixel of the ground are drawn, in design
/// pixels.
const TILE: f32 = 5.0;
const PIXEL: f32 = 2.0;
/// Chunks of ground worked out a frame.
const CHUNKS_A_FRAME: usize = 3;
/// Most monsters shown.
const MONSTERS: usize = 64;
/// Room in the pool of icons for everything else.
const OTHERS: usize = 24;
/// About how wide each pixel of an icon is drawn, on the map and in the
/// list, in design pixels.
const ICON: f32 = 3.2;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            open.run_if(in_state(RunPhase::Fighting)),
            (close, refit, draw).chain().run_if(any_with_component::<LargeMap>),
        ),
    )
    .add_systems(OnEnter(RunPhase::Paused), spawn)
    // Asked for in the very step that froze the fight for something else:
    // the next pause is no map.
    .add_systems(OnEnter(RunPhase::ChoosingBoon), forget)
    .add_systems(OnEnter(RunPhase::Fallen), forget)
    .add_observer(close_by_click);
}

/// The large map's root, over the whole screen, and the screen it was laid
/// out for.
#[derive(Component)]
struct LargeMap(Fit);

/// A screen's width in design pixels without its notch, and how many screen pixels one covers.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fit {
    width: f32,
    density: f32,
}

impl Fit {
    fn of(window: Option<&Window>, scale: &UiScale, inwards: f32) -> Self {
        let (width, factor) = window.map_or((1280.0, 1.0), |window| (window.width(), window.scale_factor()));
        Self { width: width / scale.0.max(0.01) - 2.0 * inwards, density: scale.0 * factor }
    }
}

/// Lays the map out anew when the screen changes shape under it (a phone
/// turned, a window dragged).
fn refit(
    mut commands: Commands,
    maps: Query<(Entity, &LargeMap)>,
    scale: Res<UiScale>,
    inwards: crate::notch::Inwards,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
) {
    let fit = Fit::of(window.as_deref().copied(), &scale, inwards.get());
    for (map, _) in maps.iter().filter(|(_, map)| map.0 != fit) {
        commands.entity(map).despawn();
        commands.run_system_cached(spawn);
    }
}

/// Its ground's picture, and whether all of it is worked out.
#[derive(Component)]
struct Ground {
    image: Handle<Image>,
    view: View,
    area: Area,
    whole: bool,
}

fn forget(mut screen: ResMut<PauseScreen>) {
    screen.set_if_neq(PauseScreen::Card);
}

/// A tap on the minimap or `M` freezes the fight and opens the map over it.
fn open(
    mut asked: MessageReader<OpenMap>,
    input: Res<MenuInput>,
    mut screen: ResMut<PauseScreen>,
    mut queue: ResMut<CommandQueue>,
) {
    if (asked.read().count() > 0 || input.map) && !queue.has_waiting(&Command::Pause) {
        *screen = PauseScreen::Map;
        queue.push_front(Command::Pause);
    }
}

/// Any press closes it; the run goes on.
fn close(input: Res<MenuInput>, mut queue: ResMut<CommandQueue>) {
    if input.tap.is_some() || input.back || input.pause || input.confirm || input.map {
        resume(&mut queue);
    }
}

fn close_by_click(click: On<PointerClick>, maps: Query<(), With<LargeMap>>, mut queue: ResMut<CommandQueue>) {
    if !click.pointer.id.is_touch() && maps.contains(click.event_target()) {
        resume(&mut queue);
    }
}

fn resume(queue: &mut CommandQueue) {
    if !queue.has_waiting(&Command::Resume) {
        queue.push_back(Command::Resume);
    }
}

/// The map's size on a screen `width` design pixels wide.
fn map_size(width: f32) -> Vec2 {
    Vec2::new((width - LIST_WIDTH - AROUND).clamp(MAP_WIDTH.0, MAP_WIDTH.1), MAP_HEIGHT)
}

fn spawn(
    mut commands: Commands,
    screen: Res<PauseScreen>,
    language: Res<Language>,
    library: Res<SpriteLibrary>,
    run: Res<HeroState>,
    scale: Res<UiScale>,
    inwards: crate::notch::Inwards,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    sights: Sights,
    mut images: ResMut<Assets<Image>>,
) {
    if *screen != PauseScreen::Map {
        return;
    }
    let lang = language.0;
    let fit = Fit::of(window.as_deref().copied(), &scale, inwards.get());
    let density = fit.density;
    let hero = sights.hero().unwrap_or_default();
    let view = View {
        centre: hero,
        size: snapped(map_size(fit.width), density),
        tile: crisp(TILE, density),
        density,
    };
    let pixel = crisp(PIXEL, density);
    let area = Area::around(hero, view.size / pixel, view.tile / pixel);
    let image = images.add(MapGround::None.bake(run.realm, Area::default()));
    let (corner, size) = view.picture(area);

    commands
        .spawn((
            LargeMap(fit),
            Pickable::default(),
            DespawnOnExit(RunPhase::Paused),
            DespawnOnExit(GameState::InRun),
            GlobalZIndex(theme::z::PAUSE_SCREEN),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(24),
                ..default()
            },
            BackgroundColor(theme::NIGHT),
        ))
        .with_children(|root| {
            root.spawn((
                Node { border: px(3).all(), flex_shrink: 0.0, ..default() },
                BorderColor::all(theme::PANEL_BORDER),
                BackgroundColor(theme::NIGHT),
                Pickable::IGNORE,
            ))
            .with_children(|frame| {
                frame
                    .spawn((
                        Node {
                            width: px(view.size.x),
                            height: px(view.size.y),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|canvas| {
                        let placed = UiTransform { translation: Val2::px(corner.x, corner.y), ..default() };
                        canvas.spawn((
                            ImageNode::new(image.clone()),
                            Ground { image, view, area, whole: false },
                            placed,
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(0),
                                top: px(0),
                                width: px(size.x),
                                height: px(size.y),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                        spawn_marks(canvas, &library, MONSTERS + OTHERS, ICON);
                    });
            });
            root.spawn((
                Node {
                    width: px(LIST_WIDTH),
                    height: px(view.size.y),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(18),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|list| {
                list.spawn((
                    label(say(lang, Key::MapTitle), font::TITLE, theme::EMBER),
                    text_shadow(font::TITLE),
                ));
                for entry in entries(&sights, hero, lang) {
                    list.spawn(row(&library, entry));
                }
                list.spawn((Node { flex_grow: 1.0, ..default() }, Pickable::IGNORE));
                list.spawn((
                    label("", font::SMALL, theme::MUTED),
                    DeviceText { keyboard: Key::MapCloseKeys, touch: Some(Key::MapCloseTouch) },
                ));
            });
        });
}

/// A line of the list.
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    icon: MapIcon,
    text: String,
    /// How far it is, if it is anywhere.
    away: Option<String>,
    boss: bool,
}

/// The bosses out, then the open objectives in the order they were drawn,
/// each with how far its nearest place is, then the lairs worth going to.
fn entries(sights: &Sights, hero: Vec2, lang: Lang) -> Vec<Entry> {
    let away = |at: Vec2| say_with(lang, Key::Paces, &[&paces(hero, at)]);
    let mut entries: Vec<Entry> = sights
        .bosses(hero)
        .into_iter()
        .map(|(at, kind)| Entry {
            icon: MapIcon::Boss,
            text: say(lang, Key::DragonName(kind)),
            away: Some(away(at)),
            boss: true,
        })
        .collect();
    for state in sights.stats.objectives.0.iter().filter(|state| !state.is_done() && !state.is_failed()) {
        let kind = state.objective.kind();
        let nearest = state
            .places()
            .iter()
            .filter(|place| place.is_open())
            .map(place_at)
            .min_by(|a, b| a.distance_squared(hero).total_cmp(&b.distance_squared(hero)));
        // The elite walks; it has a place once it has come.
        let elite =
            (kind == emberbound_domain::objective::ObjectiveKind::Elite).then(|| sights.elite()).flatten();
        entries.push(Entry {
            icon: kind_icon(kind),
            text: upper(lang, &line(lang, state)),
            away: nearest.or(elite).map(away),
            boss: false,
        });
    }
    // The nearest, as many as the list has room for; the map marks them all.
    let room = LIST_MOST.saturating_sub(entries.len()).max(1);
    entries.extend(sights.lairs(hero).into_iter().take(room).map(|(at, lair)| Entry {
        icon: lair_icon(lair.challenge),
        text: upper(
            lang,
            &say_with(
                lang,
                Key::LairLine,
                &[
                    &text(lang, Key::Monster(lair.meal.kind())),
                    &text(lang, Key::LairAsks(lair.challenge)),
                    &text(lang, Key::MealPower(lair.meal)),
                ],
            ),
        ),
        away: Some(away(at)),
        boss: false,
    }));
    entries
}

fn row(library: &SpriteLibrary, entry: Entry) -> impl Bundle + use<> {
    let color = if entry.boss { theme::FLAME } else { theme::PARCHMENT };
    (
        Node { column_gap: px(12), align_items: AlignItems::FlexStart, flex_shrink: 0.0, ..default() },
        Pickable::IGNORE,
        children![
            map_icon(library, entry.icon, ICON),
            (
                Node { width: px(LIST_WIDTH - 56.0), ..default() },
                Pickable::IGNORE,
                // One text, so the distance always comes after the last line: as
                // two, a long Turkish line lay over it (#632).
                children![(
                    label(entry.text, font::SMALL, color),
                    Children::spawn(SpawnIter(entry.away.into_iter().map(|away| {
                        let away = TextSpan::new(format!("\n{away}"));
                        (away, theme::text_font(font::SMALL), TextColor(theme::XP))
                    }))),
                )],
            ),
        ],
    )
}

/// Works out more of the ground until all of it shows, and places the icons
/// (which stand still, as the fight does).
fn draw(
    run: Res<HeroState>,
    sights: Sights,
    mut world: ResMut<MapGround>,
    mut ground: Query<(&mut Ground, &ChildOf)>,
    children: Query<&Children>,
    mut marks: Query<MarkParts>,
    mut images: ResMut<Assets<Image>>,
) {
    let Ok((mut ground, canvas)) = ground.single_mut() else { return };
    let view = ground.view;
    if !ground.whole {
        let (_, whole) = world.load(ground.area, CHUNKS_A_FRAME);
        if let Some(mut image) = images.get_mut(&ground.image) {
            *image = world.bake(run.realm, ground.area);
        }
        ground.whole = whole;
    }
    let Ok(children) = children.get(canvas.parent()) else { return };
    show(&mut marks, children, &drawn(&view, &sights, MONSTERS, ICON), &view, ICON);
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, CorePlugin));
        app.insert_state(GameState::InRun);
        app.add_systems(Update, open.run_if(in_state(RunPhase::Fighting)));
        app.add_systems(OnEnter(RunPhase::ChoosingBoon), forget);
        app.update();
        app
    }

    #[test]
    fn a_tap_on_the_minimap_freezes_the_fight_for_the_map() {
        let mut app = app();
        app.world_mut().write_message(OpenMap);
        app.update();
        assert_eq!(*app.world().resource::<PauseScreen>(), PauseScreen::Map);
        assert!(app.world().resource::<CommandQueue>().has_waiting(&Command::Pause));
        // The fight froze for a kut instead: the next pause is a plain one.
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(RunPhase::ChoosingBoon);
        app.update();
        assert_eq!(*app.world().resource::<PauseScreen>(), PauseScreen::Card);
    }

    #[test]
    fn the_map_and_its_list_fit_every_screen() {
        // A portrait phone's 960 design pixels up to an ultra-wide.
        for width in [960.0, 1280.0, 1560.0, 1720.0] {
            let size = map_size(width);
            assert!(size.x + LIST_WIDTH + 24.0 + 6.0 <= width, "{width}: {size}");
        }
    }
}
