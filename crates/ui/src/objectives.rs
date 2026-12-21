//! The run's side objectives on screen: a small tracker under the run facts
//! (one line each, with progress), a banner when one is done or missed (or
//! all of them done), and one when the run's elite comes.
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
use emberbound_core::{
    Announce, DailyRun, Elite, GameState, Language, Monster, RunStats, SpriteId, SpriteLibrary, layer,
};
use emberbound_domain::lexicon::{Key, text, upper};
use emberbound_domain::objective::{ObjectiveState, Place, elite_name};
use emberbound_domain::world::WorldMap;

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

/// The tracker's line for the run's objective at this index.
#[derive(Component)]
struct ObjectiveLine(usize);

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (spawn_tracker, update_tracker, announce_changes, announce_elite, show_waymarks)
            .chain()
            .run_if(in_state(GameState::InRun)),
    );
}

/// Whether two lists are the same draw (and so can be compared line by
/// line): not when a new run began between them.
fn same_draw(before: &[ObjectiveState], now: &[ObjectiveState]) -> bool {
    before.len() == now.len() && before.iter().zip(now).all(|(before, now)| before.objective == now.objective)
}

/// The indices of the objectives done in `now` that were open in `before`.
/// Nothing when the two are different draws (a new run began).
fn newly_done(before: &[ObjectiveState], now: &[ObjectiveState]) -> Vec<usize> {
    if !same_draw(before, now) {
        return Vec::new();
    }
    (0..now.len()).filter(|&index| now[index].is_done() && !before[index].is_done()).collect()
}

/// The indices of the objectives missed in `now` that were still open in
/// `before`. Nothing when the two are different draws.
fn newly_failed(before: &[ObjectiveState], now: &[ObjectiveState]) -> Vec<usize> {
    if !same_draw(before, now) {
        return Vec::new();
    }
    (0..now.len()).filter(|&index| now[index].is_failed() && !before[index].is_failed()).collect()
}

/// Fills the HUD's slot with a line per objective, once per run (the HUD,
/// and so the slot, is spawned anew for every run).
fn spawn_tracker(
    mut commands: Commands,
    stats: Res<RunStats>,
    daily: Res<DailyRun>,
    language: Res<Language>,
    slot: Query<Entity, Added<ObjectivesSlot>>,
) {
    let Ok(slot) = slot.single() else { return };
    if stats.objectives.0.is_empty() {
        return;
    }
    let lang = language.0;
    let tracker = commands
        .spawn((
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
            Pickable::IGNORE,
            ChildOf(slot),
        ))
        .id();
    let wrapped = || TextLayout::justify(Justify::Left);
    // A daily with orders plays them as its objectives.
    let orders = daily.day.is_some_and(|day| emberbound_domain::daily::Daily::of(day).orders.is_some());
    let title = if orders { Key::DailyOrdersTitle } else { Key::ObjectivesTitle };
    commands.spawn((label(say(lang, title), font::SMALL, theme::EMBER), wrapped(), ChildOf(tracker)));
    for index in 0..stats.objectives.0.len() {
        commands.spawn((
            label("", font::SMALL, theme::PARCHMENT),
            wrapped(),
            ObjectiveLine(index),
            ChildOf(tracker),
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
) {
    let lang = language.0;
    for (ObjectiveLine(index), mut shown, mut color) in &mut lines {
        let Some(state) = stats.objectives.0.get(*index) else { continue };
        set_text(&mut shown, upper(lang, &line(lang, state)));
        let wanted = line_color(state);
        if color.0 != wanted {
            color.0 = wanted;
        }
    }
}

/// A banner for each objective done or missed since last frame; one for the
/// lot when that finished them all, which also tells of the chest's boon
/// pick.
fn announce_changes(
    stats: Res<RunStats>,
    language: Res<Language>,
    mut shown: Local<Vec<ObjectiveState>>,
    mut announce: MessageWriter<Announce>,
) {
    let now = &stats.objectives;
    let done = newly_done(&shown, &now.0);
    let lang = language.0;
    if !done.is_empty() && now.all_done() {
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

/// A banner when the run's elite comes onto the field.
fn announce_elite(
    language: Res<Language>,
    arrived: Query<(&Monster, &Elite), Added<Elite>>,
    mut announce: MessageWriter<Announce>,
) {
    let lang = language.0;
    for (monster, elite) in &arrived {
        announce.write(Announce {
            title: text(lang, Key::EliteArrives).into(),
            subtitle: elite_name(lang, monster.kind, elite.quirk),
        });
    }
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
    fn a_missed_objective_is_told_once() {
        assert_eq!(newly_failed(&[hunt(0), reckoning(false)], &[hunt(0), reckoning(true)]), [1]);
        assert!(newly_failed(&[hunt(0), reckoning(true)], &[hunt(0), reckoning(true)]).is_empty());
        assert!(newly_failed(&[], &[reckoning(true)]).is_empty(), "a new run");
        assert!(newly_done(&[reckoning(false)], &[reckoning(true)]).is_empty(), "missed is not done");
    }
}
