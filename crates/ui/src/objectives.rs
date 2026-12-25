//! The run's side objectives on screen: a small tracker under the run facts
//! (one line each, with progress), a banner when one is done or missed (or
//! all of them done), and one when the run's elite comes. While a boss is
//! out the tracker folds to its title line, with how many are done, so the
//! fight has the screen; a tap or click on it opens or folds it whenever
//! the player likes, and that choice holds for the rest of the run (#406).
//!
//! What an open objective has lying in the world is drawn where it waits:
//! the glinting relic, the glowing ember to bring home, an ember shrine with
//! its ring of stones lighting up as it is kindled, beacons cold or
//! burning, the hearth at home with its ring once the ember is carried, a
//! Cull's tug (horse-tail standard) in its wider ring of stones, lighting
//! up kill by kill, and the tamga stone a Sprint races to.
//!
//! Presentation only: it reads [`RunStats::objectives`] and the [`Elite`]
//! marker, and finds completions by comparing with what it showed last
//! frame, so gameplay needs no message of its own for them.

use std::f32::consts::TAU;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use emberbound_core::{
    Announce, DailyRun, Dragon, Elite, GameState, GrudgeFoe, Language, Monster, ObjectivesButton, RunStats,
    SpriteId, SpriteLibrary, ToggleObjectives, layer,
};
use emberbound_domain::grudge::RunGrudge;
use emberbound_domain::lexicon::{Key, fill, text, upper};
use emberbound_domain::objective::{ObjectiveState, Place, elite_name};
use emberbound_domain::world::WorldMap;

use crate::map::icons::{kind_icon, map_icon, show_icon};
use crate::theme::{self, font};
use crate::widgets::{label, say, scrim, set_text};

pub(crate) use emberbound_domain::objective::line;

/// The HUD node the tracker is drawn into, under the run facts.
#[derive(Component)]
pub(crate) struct ObjectivesSlot;

/// One sprite an open objective has lying in the world.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
struct Waymark {
    sprite: SpriteId,
    /// Its centre, in world units.
    at: Vec2,
    /// The frame it shows, or `None` to loop through them all.
    frame: Option<usize>,
}

/// How fast the relic glints, in frames per second.
const RELIC_FPS: f32 = 5.0;

/// How fast the hearth and the burning beacons flicker.
const FIRE_FPS: f32 = 6.0;

/// Stones around a shrine's (or home's) ring, and the fewest round any.
const RING_STONES: usize = 10;

/// About how far apart (world units) a ring's stones stand: a wider ring,
/// such as a Cull's, has more of them.
const RING_SPACING: f32 = 25.0;

/// How many stones stand round a ring of `radius` world units.
fn ring_stones(radius: f32) -> usize {
    ((TAU * radius / RING_SPACING).round() as usize).max(RING_STONES)
}

/// The tracker's row (its icon and its line) for an objective.
#[derive(Component)]
struct ObjectiveRow;

/// The tracker's line for the run's objective at this index.
#[derive(Component)]
struct ObjectiveLine(usize);

/// The tracker's panel: a tap or click on it folds or opens it.
#[derive(Component)]
struct Tracker;

/// The icon of the run's objective at this index.
#[derive(Component)]
struct ObjectiveIcon(usize);

/// The title line's words.
#[derive(Component)]
struct TrackerTitle(Key);

/// The title line's count of objectives done, such as "1/3".
#[derive(Component)]
struct DoneCount;

/// The title line's mark: "+" while folded (a tap opens it), "-" while open.
#[derive(Component)]
struct FoldMark;

/// Whether the player has folded or opened the tracker themselves this run:
/// `None` until they do, and then their choice, which holds over the
/// fold that comes with a boss.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Fold {
    chosen: Option<bool>,
}

impl Fold {
    /// Whether the tracker shows only its title line: the player's choice,
    /// else while a boss is out.
    fn folded(self, boss_out: bool) -> bool {
        self.chosen.unwrap_or(boss_out)
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Fold>()
        .add_systems(OnEnter(GameState::InRun), |mut fold: ResMut<Fold>| *fold = Fold::default())
        .add_systems(OnExit(GameState::InRun), |mut button: ResMut<ObjectivesButton>| button.0 = None)
        .add_systems(
            Update,
            (
                spawn_tracker,
                toggle_fold,
                update_tracker,
                fold_tracker,
                place_tracker,
                announce_changes,
                announce_elite,
                announce_settled,
                show_waymarks,
            )
                .chain()
                .run_if(in_state(GameState::InRun)),
        )
        .add_observer(toggle_by_click);
}

/// The indices of the lines that name the same objective in both lists: not
/// those of another run, or that made way for a new one (#603).
fn same_lines<'a>(
    before: &'a [ObjectiveState],
    now: &'a [ObjectiveState],
) -> impl Iterator<Item = usize> + 'a {
    (0..now.len().min(before.len())).filter(|&index| before[index].objective == now[index].objective)
}

/// The indices of the objectives done in `now` that were open in `before`.
/// None that is not the same objective in both.
fn newly_done(before: &[ObjectiveState], now: &[ObjectiveState]) -> Vec<usize> {
    same_lines(before, now).filter(|&index| now[index].is_done() && !before[index].is_done()).collect()
}

/// The indices of the objectives missed in `now` that were still open in
/// `before`. None that is not the same objective in both.
fn newly_failed(before: &[ObjectiveState], now: &[ObjectiveState]) -> Vec<usize> {
    same_lines(before, now).filter(|&index| now[index].is_failed() && !before[index].is_failed()).collect()
}

/// Fills the HUD's slot with a line per objective, once per run (the HUD,
/// and so the slot, is spawned anew for every run).
fn spawn_tracker(
    mut commands: Commands,
    stats: Res<RunStats>,
    daily: Res<DailyRun>,
    language: Res<Language>,
    library: Res<SpriteLibrary>,
    slot: Query<Entity, Added<ObjectivesSlot>>,
) {
    let Ok(slot) = slot.single() else { return };
    if stats.objectives.0.is_empty() {
        return;
    }
    let lang = language.0;
    let tracker = commands
        .spawn((
            Tracker,
            scrim(Node {
                // As wide as the run facts above it: a long objective wraps
                // instead of pushing the column off the screen.
                width: px(crate::hud::HUD_PANEL_WIDTH),
                padding: px(10).all(),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: px(6),
                ..default()
            }),
            // A tap or click folds or opens it.
            Pickable::default(),
            ChildOf(slot),
        ))
        .id();
    let wrapped = || TextLayout::justify(Justify::Left);
    // A daily with orders plays them as its objectives.
    let orders = daily.day.is_some_and(|day| emberbound_domain::daily::Daily::of(day).orders.is_some());
    let title = if orders { Key::DailyOrdersTitle } else { Key::ObjectivesTitle };
    // The title line: the title, how many are done, and the fold mark.
    commands.spawn((
        Node { width: percent(100), align_items: AlignItems::Center, column_gap: px(8), ..default() },
        Pickable::IGNORE,
        ChildOf(tracker),
        children![
            (
                TrackerTitle(title),
                label(say(lang, title), font::SMALL, theme::EMBER),
                Node { flex_grow: 1.0, ..default() }
            ),
            (DoneCount, label("", font::SMALL, theme::PARCHMENT)),
            (FoldMark, label("-", font::SMALL, theme::MUTED)),
        ],
    ));
    for (index, state) in stats.objectives.0.iter().enumerate() {
        commands.spawn((
            ObjectiveRow,
            Node { width: percent(100), align_items: AlignItems::Center, column_gap: px(8), ..default() },
            Pickable::IGNORE,
            ChildOf(tracker),
            children![
                (map_icon(&library, kind_icon(state.objective.kind()), 2.0), ObjectiveIcon(index)),
                (
                    label("", font::SMALL, theme::PARCHMENT),
                    wrapped(),
                    // It wraps in what the icon leaves of the panel.
                    Node { flex_grow: 1.0, flex_basis: px(0), min_width: px(0), ..default() },
                    ObjectiveLine(index),
                )
            ],
        ));
    }
}

/// The tracker's colour for an objective: green once done, dim once missed.
fn line_color(state: &ObjectiveState) -> Color {
    if state.is_done() {
        theme::MOSS
    } else if state.is_failed() {
        theme::MUTED
    } else {
        theme::PARCHMENT
    }
}

fn update_tracker(
    stats: Res<RunStats>,
    language: Res<Language>,
    mut lines: Query<(&ObjectiveLine, &mut Text, &mut TextColor)>,
    mut titles: Query<(&TrackerTitle, &mut Text), Without<ObjectiveLine>>,
    mut icons: Query<(&ObjectiveIcon, &mut ImageNode)>,
) {
    let lang = language.0;
    if language.is_changed() {
        for (title, mut shown) in &mut titles {
            set_text(&mut shown, say(lang, title.0));
        }
    }
    for (ObjectiveIcon(index), mut image) in &mut icons {
        if let Some(state) = stats.objectives.0.get(*index) {
            show_icon(&mut image, kind_icon(state.objective.kind()));
        }
    }
    for (ObjectiveLine(index), mut shown, mut color) in &mut lines {
        let Some(state) = stats.objectives.0.get(*index) else { continue };
        set_text(&mut shown, upper(lang, &line(lang, state)));
        let wanted = line_color(state);
        if color.0 != wanted {
            color.0 = wanted;
        }
    }
}

/// A tap on the tracker (through the input adapter) or a mouse click folds
/// it if it shows its lines, and opens it if it is folded.
fn toggle_fold(
    mut toggles: MessageReader<ToggleObjectives>,
    mut fold: ResMut<Fold>,
    dragons: Query<(), With<Dragon>>,
) {
    // Two presses in one frame (a finger and a click) are still one.
    if toggles.read().count() > 0 {
        fold.chosen = Some(!fold.folded(!dragons.is_empty()));
    }
}

/// A mouse click on the tracker folds or opens it; fingers go through the
/// input adapter, which knows where the tracker is from [`place_tracker`].
fn toggle_by_click(
    click: On<PointerClick>,
    trackers: Query<(), With<Tracker>>,
    mut toggles: MessageWriter<ToggleObjectives>,
) {
    if !click.pointer.id.is_touch() && trackers.contains(click.event_target()) {
        toggles.write(ToggleObjectives);
    }
}

/// Shows the tracker's lines, or folds it to its title line: while a boss
/// is out, unless the player chose otherwise. The title line counts the
/// objectives done.
fn fold_tracker(
    fold: Res<Fold>,
    stats: Res<RunStats>,
    dragons: Query<(), With<Dragon>>,
    mut lines: Query<&mut Node, With<ObjectiveRow>>,
    mut counts: Query<&mut Text, (With<DoneCount>, Without<FoldMark>)>,
    mut marks: Query<&mut Text, (With<FoldMark>, Without<DoneCount>)>,
) {
    let folded = fold.folded(!dragons.is_empty());
    let display = if folded { Display::None } else { Display::Flex };
    for mut node in &mut lines {
        if node.display != display {
            node.display = display;
        }
    }
    let objectives = &stats.objectives.0;
    let done = objectives.iter().filter(|state| state.is_done()).count();
    for mut count in &mut counts {
        set_text(&mut count, format!("{done}/{}", objectives.len()));
    }
    for mut mark in &mut marks {
        set_text(&mut mark, if folded { "+" } else { "-" }.to_string());
    }
}

/// Tells the input adapter where the tracker is, in logical pixels, so a
/// finger on it folds or opens it rather than swinging the sword.
fn place_tracker(
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    trackers: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<Tracker>>,
    mut shown: ResMut<ObjectivesButton>,
) {
    let scale = window.map_or(1.0, |window| window.scale_factor());
    let rect = trackers.iter().find(|(.., visible)| visible.get()).map(|(node, transform, _)| {
        Rect::from_center_size(transform.translation / scale, node.size() / scale)
    });
    if shown.0 != rect {
        shown.0 = rect;
    }
}

/// A banner for each objective done or missed since last frame; one for the
/// one that opens the chest, which also tells of its boon pick.
fn announce_changes(
    stats: Res<RunStats>,
    language: Res<Language>,
    mut shown: Local<Vec<ObjectiveState>>,
    mut chest: Local<bool>,
    mut announce: MessageWriter<Announce>,
) {
    let now = &stats.objectives;
    let done = newly_done(&shown, &now.0);
    let lang = language.0;
    let was_open = std::mem::replace(&mut *chest, stats.chest_open());
    let opened = stats.chest_open() && !was_open;
    // Also when the boss's fall that did the last one has already replaced it.
    if opened {
        announce.write(Announce {
            title: text(lang, Key::AllObjectivesDone).into(),
            subtitle: text(lang, Key::ChestFound).into(),
        });
    } else {
        for index in done {
            announce.write(Announce {
                title: text(lang, Key::ObjectiveDone).into(),
                subtitle: line(lang, &now.0[index]),
            });
        }
    }
    for index in newly_failed(&shown, &now.0) {
        announce.write(Announce {
            title: text(lang, Key::ObjectiveFailed).into(),
            subtitle: line(lang, &now.0[index]),
        });
    }
    if *shown != now.0 {
        shown.clone_from(&now.0);
    }
}

/// A banner when the run's elite comes onto the field, or the one that
/// remembers the hero (#559).
fn announce_elite(
    language: Res<Language>,
    arrived: Query<(&Monster, &Elite, Option<&GrudgeFoe>), Added<Elite>>,
    mut announce: MessageWriter<Announce>,
) {
    let lang = language.0;
    for (monster, elite, grudge) in &arrived {
        let kind = text(lang, Key::Monster(monster.kind));
        let (title, subtitle) = match (grudge, elite.quirk) {
            (Some(&GrudgeFoe(grudge)), _) => {
                let name = text(lang, Key::GrudgeName(grudge.name));
                (Key::GrudgeArrives, fill(lang, Key::GrudgeTitle, &[&name, &kind]))
            }
            (None, Some(quirk)) => (Key::EliteArrives, elite_name(lang, monster.kind, quirk)),
            (None, None) => (Key::EliteArrives, kind.to_owned()),
        };
        announce.write(Announce { title: text(lang, title).into(), subtitle });
    }
}

/// A banner when the hero settles the grudge, with the gold it pays.
fn announce_settled(
    stats: Res<RunStats>,
    language: Res<Language>,
    mut told: Local<bool>,
    mut announce: MessageWriter<Announce>,
) {
    let RunGrudge { foe, settled, gold, .. } = stats.grudge;
    if let Some(foe) = foe.filter(|_| settled && !*told) {
        let lang = language.0;
        announce.write(Announce {
            title: text(lang, Key::GrudgeSettled).into(),
            subtitle: fill(lang, Key::GrudgeFalls, &[&text(lang, Key::GrudgeName(foe.name)), &gold]),
        });
    }
    *told = settled;
}

/// A ring of `stones` stones around `centre`, `radius` world units out;
/// the first `lit` of them glow.
fn ring(centre: Vec2, radius: f32, stones: usize, lit: usize, marks: &mut Vec<Waymark>) {
    for stone in 0..stones {
        let angle = TAU * stone as f32 / stones as f32;
        marks.push(Waymark {
            sprite: SpriteId::ShrineStone,
            at: centre + Vec2::from_angle(angle) * radius,
            frame: Some(usize::from(stone < lit)),
        });
    }
}

/// Every sprite the open objectives' places call for.
fn waymarks(places: &[Place]) -> Vec<Waymark> {
    let mut marks = Vec::new();
    for place in places {
        let (x, y) = place.tile();
        let at = Vec2::from(WorldMap::tile_center(x, y));
        match *place {
            Place::Relic { .. } => marks.push(Waymark { sprite: SpriteId::Relic, at, frame: None }),
            Place::Ember { .. } => marks.push(Waymark { sprite: SpriteId::EmberCoal, at, frame: None }),
            Place::Shrine { radius, kindled, .. } => {
                marks.push(Waymark { sprite: SpriteId::Hearth, at, frame: None });
                let stones = ring_stones(radius);
                let lit = (kindled * stones as f32).floor() as usize;
                ring(at, radius, stones, lit.min(stones), &mut marks);
            }
            Place::Beacon { lit: true, .. } => {
                marks.push(Waymark { sprite: SpriteId::BeaconLit, at, frame: None });
            }
            Place::Beacon { lit: false, .. } => {
                marks.push(Waymark { sprite: SpriteId::BeaconCold, at, frame: Some(0) });
            }
            Place::Home { radius, .. } => {
                marks.push(Waymark { sprite: SpriteId::Hearth, at, frame: None });
                let stones = ring_stones(radius);
                ring(at, radius, stones, stones, &mut marks);
            }
            Place::Cull { radius, slain, .. } => {
                marks.push(Waymark { sprite: SpriteId::WarBanner, at, frame: None });
                let stones = ring_stones(radius);
                let lit = (slain * stones as f32).floor() as usize;
                ring(at, radius, stones, lit.min(stones), &mut marks);
            }
            Place::Stone { .. } => marks.push(Waymark { sprite: SpriteId::TamgaStone, at, frame: None }),
            Place::Shard { .. } => marks.push(Waymark { sprite: SpriteId::MirrorShard, at, frame: None }),
            Place::Wisp { .. } => marks.push(Waymark { sprite: SpriteId::MarshLight, at, frame: None }),
            Place::Cage { radius, opened: along, .. } | Place::Hoard { radius, slain: along, .. } => {
                let caged = matches!(place, Place::Cage { .. });
                let sprite = if caged { SpriteId::EagleCage } else { SpriteId::SealedHoard };
                marks.push(Waymark { sprite, at, frame: None });
                let stones = ring_stones(radius);
                let lit = (along * stones as f32).floor() as usize;
                ring(at, radius, stones, lit.min(stones), &mut marks);
            }
        }
    }
    marks
}

/// Keeps one sprite for each waymark the open objectives call for, and none
/// once they are done (or the run has none). The set changes seldom (a
/// relic taken, a beacon lit, a stone kindled), so on any change it is
/// drawn anew.
fn show_waymarks(
    mut commands: Commands,
    stats: Res<RunStats>,
    library: Res<SpriteLibrary>,
    shown: Query<(Entity, &Waymark)>,
) {
    let wanted = waymarks(&stats.objectives.places());
    let unchanged =
        shown.iter().count() == wanted.len() && shown.iter().all(|(_, mark)| wanted.contains(mark));
    if unchanged {
        return;
    }
    for (entity, _) in &shown {
        commands.entity(entity).despawn();
    }
    for mark in wanted {
        let transform = Transform::from_translation(mark.at.extend(layer::PICKUP));
        let fps = if mark.sprite == SpriteId::Relic { RELIC_FPS } else { FIRE_FPS };
        match mark.frame {
            None => commands.spawn((
                library.animated(mark.sprite, fps),
                transform,
                mark,
                DespawnOnExit(GameState::InRun),
            )),
            Some(frame) => commands.spawn((
                library.sprite_frame(mark.sprite, frame),
                transform,
                mark,
                DespawnOnExit(GameState::InRun),
            )),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberbound_domain::bestiary::MonsterKind;
    use emberbound_domain::lexicon::Lang;
    use emberbound_domain::objective::Objective;

    fn hunt(progress: u32) -> ObjectiveState {
        ObjectiveState {
            progress,
            ..ObjectiveState::new(Objective::Hunter { kind: MonsterKind::Bat, count: 3 })
        }
    }

    fn relic(progress: u32) -> ObjectiveState {
        ObjectiveState { progress, ..ObjectiveState::new(Objective::Relic { at: (4, 5) }) }
    }

    fn reckoning(failed: bool) -> ObjectiveState {
        ObjectiveState { failed, ..ObjectiveState::new(Objective::Reckoning { minutes: 6 }) }
    }

    #[test]
    fn the_tracker_reads_the_domains_lines_and_colours_them_by_state() {
        assert_eq!(line(Lang::En, &hunt(2)), "Hunt Dusk Bat: 2/3");
        assert_eq!(line(Lang::En, &relic(0)), "Recover the relic");
        assert_eq!(line_color(&hunt(2)), theme::PARCHMENT);
        assert_eq!(line_color(&hunt(3)), theme::MOSS);
        assert_eq!(line_color(&reckoning(true)), theme::MUTED);
    }

    fn marks_on_ground(app: &mut App) -> Vec<(SpriteId, Vec2)> {
        app.world_mut()
            .query::<(&Waymark, &Transform)>()
            .iter(app.world())
            .map(|(mark, transform)| (mark.sprite, transform.translation.truncate()))
            .collect()
    }

    #[test]
    fn the_open_relic_lies_on_its_tile_until_taken() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin, emberbound_core::CorePlugin))
            .add_systems(Update, show_waymarks);
        app.world_mut().resource_mut::<RunStats>().objectives.0 = vec![hunt(0), relic(0)];
        app.update();
        app.update();
        let centre = Vec2::from(WorldMap::tile_center(4, 5));
        assert_eq!(marks_on_ground(&mut app), [(SpriteId::Relic, centre)], "one relic, on its tile");

        app.world_mut().resource_mut::<RunStats>().objectives.0[1].progress = 1;
        app.update();
        assert!(marks_on_ground(&mut app).is_empty(), "taken");

        app.world_mut().resource_mut::<RunStats>().objectives.0 = vec![relic(0)];
        app.update();
        assert_eq!(marks_on_ground(&mut app).len(), 1, "the next run's relic");
        app.world_mut().resource_mut::<RunStats>().objectives.0.clear();
        app.update();
        assert!(marks_on_ground(&mut app).is_empty(), "a run with no relic");
    }

    #[test]
    fn a_shrine_lights_its_ring_as_it_is_kindled_and_beacons_burn_once_lit() {
        let shrine = |kindled| Place::Shrine { at: (0, 0), radius: 40.0, kindled };
        let lit = |marks: &[Waymark]| {
            marks.iter().filter(|mark| mark.sprite == SpriteId::ShrineStone && mark.frame == Some(1)).count()
        };
        assert_eq!(waymarks(&[shrine(0.0)]).len(), 1 + RING_STONES, "the hearth and its stones");
        assert_eq!(lit(&waymarks(&[shrine(0.0)])), 0);
        assert_eq!(lit(&waymarks(&[shrine(0.5)])), RING_STONES / 2);
        assert_eq!(lit(&waymarks(&[shrine(1.0)])), RING_STONES);
        let centre = Vec2::from(WorldMap::tile_center(0, 0));
        assert!(
            waymarks(&[shrine(0.0)])
                .iter()
                .filter(|mark| mark.sprite == SpriteId::ShrineStone)
                .all(|mark| (mark.at.distance(centre) - 40.0).abs() < 0.01),
            "the stones stand on the ring"
        );

        let beacons =
            waymarks(&[Place::Beacon { at: (1, 1), lit: false }, Place::Beacon { at: (2, 2), lit: true }]);
        let sprites: Vec<SpriteId> = beacons.iter().map(|mark| mark.sprite).collect();
        assert_eq!(sprites, [SpriteId::BeaconCold, SpriteId::BeaconLit]);
        let home = waymarks(&[Place::Home { at: (3, 3), radius: 32.0 }]);
        assert_eq!(home[0].sprite, SpriteId::Hearth);
        assert_eq!(lit(&home), RING_STONES, "home's ring glows to guide the ember back");
    }

    #[test]
    fn a_cull_ring_is_wider_lights_kill_by_kill_and_a_sprint_shows_its_stone() {
        let cull = |slain| Place::Cull { at: (5, 5), radius: 64.0, slain };
        let stones = |marks: &[Waymark]| marks.iter().filter(|m| m.sprite == SpriteId::ShrineStone).count();
        let lit = |marks: &[Waymark]| {
            marks.iter().filter(|mark| mark.sprite == SpriteId::ShrineStone && mark.frame == Some(1)).count()
        };
        let cold = waymarks(&[cull(0.0)]);
        assert_eq!(cold[0].sprite, SpriteId::WarBanner, "the tug stands at its heart");
        assert_eq!(stones(&cold), 16, "a wider ring has more stones than a shrine's");
        assert_eq!(lit(&cold), 0);
        assert_eq!(lit(&waymarks(&[cull(0.5)])), 8);
        assert_eq!(lit(&waymarks(&[cull(1.0)])), 16);
        let centre = Vec2::from(WorldMap::tile_center(5, 5));
        assert!(
            cold.iter().filter(|mark| mark.sprite == SpriteId::ShrineStone).all(|mark| (mark
                .at
                .distance(centre)
                - 64.0)
                .abs()
                < 0.01),
            "the stones stand on the ring"
        );
        let cage = |opened| Place::Cage { at: (5, 5), radius: 48.0, opened };
        let glowing = |place| waymarks(&[place]).iter().filter(|mark| mark.frame == Some(1)).count();
        assert_eq!((glowing(cage(0.0)), glowing(cage(1.0))), (0, ring_stones(48.0)));
        assert_eq!(waymarks(&[cage(0.5)])[0].sprite, SpriteId::EagleCage);
        let hoard = waymarks(&[Place::Hoard { at: (5, 5), radius: 72.0, slain: 0.0 }]);
        assert_eq!(hoard[0].sprite, SpriteId::SealedHoard);
        assert_eq!(waymarks(&[Place::Shard { at: (1, 0) }, Place::Wisp { at: (2, 0) }]).len(), 2);
        let stone = waymarks(&[Place::Stone { at: (40, 0) }]);
        assert_eq!(
            stone,
            [Waymark {
                sprite: SpriteId::TamgaStone,
                at: Vec2::from(WorldMap::tile_center(40, 0)),
                frame: None
            }]
        );
    }

    #[test]
    fn the_ember_to_carry_home_does_not_look_like_the_relic() {
        let both = waymarks(&[Place::Relic { at: (1, 1) }, Place::Ember { at: (2, 2) }]);
        let sprites: Vec<SpriteId> = both.iter().map(|mark| mark.sprite).collect();
        assert_eq!(sprites, [SpriteId::Relic, SpriteId::EmberCoal]);
    }

    #[test]
    fn only_objectives_done_since_last_frame_are_new_and_a_new_draw_announces_nothing() {
        assert_eq!(newly_done(&[hunt(2), relic(0)], &[hunt(3), relic(0)]), [0]);
        assert_eq!(newly_done(&[hunt(3), relic(0)], &[hunt(3), relic(1)]), [1]);
        assert!(newly_done(&[hunt(3), relic(1)], &[hunt(3), relic(1)]).is_empty(), "done once");
        assert!(newly_done(&[], &[hunt(3), relic(1)]).is_empty(), "a new run");
        assert!(newly_done(&[relic(0), hunt(0)], &[hunt(3), relic(1)]).is_empty(), "another draw");
    }

    #[test]
    fn the_tracker_folds_while_a_boss_is_out_unless_the_player_chose() {
        let untouched = Fold::default();
        assert!(!untouched.folded(false), "open between fights");
        assert!(untouched.folded(true), "one line while a boss is out");
        let opened = Fold { chosen: Some(false) };
        assert!(!opened.folded(true), "opened by the player, it stays open in a fight");
        let folded = Fold { chosen: Some(true) };
        assert!(folded.folded(false), "folded by the player, it stays folded");
    }

    #[test]
    fn a_missed_objective_is_told_once() {
        assert_eq!(newly_failed(&[hunt(0), reckoning(false)], &[hunt(0), reckoning(true)]), [1]);
        assert!(newly_failed(&[hunt(0), reckoning(true)], &[hunt(0), reckoning(true)]).is_empty());
        assert!(newly_failed(&[], &[reckoning(true)]).is_empty(), "a new run");
        assert!(newly_done(&[reckoning(false)], &[reckoning(true)]).is_empty(), "missed is not done");
    }
}
