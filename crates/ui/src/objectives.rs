//! The run's side objectives on screen: a small tracker under the run facts
//! (one line each, with progress), a banner when one is done (or all of
//! them), and one when the run's elite comes.
//!
//! The open relic also lies on the ground where it waits, glinting, until
//! the hero takes it.
//!
//! Presentation only: it reads [`RunStats::objectives`] and the [`Elite`]
//! marker, and finds completions by comparing with what it showed last
//! frame, so gameplay needs no message of its own for them.

use bevy::prelude::*;
use emberbound_core::{
    Announce, Elite, GameState, Language, Monster, RunStats, SpriteId, SpriteLibrary, layer,
};
use emberbound_domain::bestiary::MonsterKind;
use emberbound_domain::lexicon::{Key, Lang, fill, text, upper};
use emberbound_domain::objective::{EliteTrait, Objective, ObjectiveState};
use emberbound_domain::world::WorldMap;

use crate::theme::{self, font};
use crate::widgets::{label, say, scrim, set_text};

/// The HUD node the tracker is drawn into, under the run facts.
#[derive(Component)]
pub(crate) struct ObjectivesSlot;

/// The relic lying on the ground, at the tile it waits on.
#[derive(Component)]
struct RelicOnGround((i32, i32));

/// How fast the relic glints, in frames per second.
const RELIC_FPS: f32 = 5.0;

/// The tracker's line for the run's objective at this index.
#[derive(Component)]
struct ObjectiveLine(usize);

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (spawn_tracker, update_tracker, announce_completions, announce_elite, show_relic)
            .chain()
            .run_if(in_state(GameState::InRun)),
    );
}

/// An elite's name: its trait, then its kind.
fn elite_name(lang: Lang, kind: MonsterKind, quirk: EliteTrait) -> String {
    fill(lang, Key::EliteName, &[&text(lang, Key::EliteTrait(quirk)), &text(lang, Key::Monster(kind))])
}

/// An objective's line in the tracker (and on the end screens), in natural
/// case.
pub(crate) fn line(lang: Lang, state: &ObjectiveState) -> String {
    match state.objective {
        Objective::Relic { .. } => text(lang, Key::ObjectiveRelic).to_owned(),
        Objective::Elite { kind, quirk } => {
            fill(lang, Key::ObjectiveElite, &[&elite_name(lang, kind, quirk)])
        }
        Objective::Hunter { kind, count } => fill(
            lang,
            Key::ObjectiveHunter,
            &[&text(lang, Key::Monster(kind)), &state.progress.min(count), &count],
        ),
    }
}

/// The indices of the objectives done in `now` that were open in `before`.
/// Nothing when the two are different draws (a new run began).
fn newly_done(before: &[ObjectiveState], now: &[ObjectiveState]) -> Vec<usize> {
    let same_draw = before.len() == now.len()
        && before.iter().zip(now).all(|(before, now)| before.objective == now.objective);
    if !same_draw {
        return Vec::new();
    }
    (0..now.len()).filter(|&index| now[index].is_done() && !before[index].is_done()).collect()
}

/// Fills the HUD's slot with a line per objective, once per run (the HUD,
/// and so the slot, is spawned anew for every run).
fn spawn_tracker(
    mut commands: Commands,
    stats: Res<RunStats>,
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
                align_items: AlignItems::FlexEnd,
                row_gap: px(4),
                ..default()
            }),
            Pickable::IGNORE,
            ChildOf(slot),
        ))
        .id();
    let wrapped = || TextLayout::justify(Justify::Right);
    commands.spawn((
        label(say(lang, Key::ObjectivesTitle), font::SMALL, theme::EMBER),
        wrapped(),
        ChildOf(tracker),
    ));
    for index in 0..stats.objectives.0.len() {
        commands.spawn((
            label("", font::SMALL, theme::PARCHMENT),
            wrapped(),
            ObjectiveLine(index),
            ChildOf(tracker),
        ));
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
        let wanted = if state.is_done() { theme::MOSS } else { theme::PARCHMENT };
        if color.0 != wanted {
            color.0 = wanted;
        }
    }
}

/// A banner for each objective done since last frame; one for the lot when
/// that finished them all, which also tells of the chest's boon pick.
fn announce_completions(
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

/// Keeps one relic sprite on the open relic's tile, and none once it is
/// taken (or the run has none).
fn show_relic(
    mut commands: Commands,
    stats: Res<RunStats>,
    library: Res<SpriteLibrary>,
    shown: Query<(Entity, &RelicOnGround)>,
) {
    let open = stats.objectives.open_relic();
    let mut kept = false;
    for (entity, RelicOnGround(at)) in &shown {
        if Some(*at) == open && !kept {
            kept = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    if let (Some(at), false) = (open, kept) {
        let centre = Vec2::from(WorldMap::tile_center(at.0, at.1));
        commands.spawn((
            library.animated(SpriteId::Relic, RELIC_FPS),
            Transform::from_translation(centre.extend(layer::PICKUP)),
            RelicOnGround(at),
            DespawnOnExit(GameState::InRun),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hunt(progress: u32) -> ObjectiveState {
        ObjectiveState {
            progress,
            ..ObjectiveState::new(Objective::Hunter { kind: MonsterKind::Bat, count: 3 })
        }
    }

    fn relic(progress: u32) -> ObjectiveState {
        ObjectiveState { progress, ..ObjectiveState::new(Objective::Relic { at: (4, 5) }) }
    }

    #[test]
    fn lines_name_the_objective_and_its_progress_in_each_language() {
        assert_eq!(line(Lang::En, &hunt(2)), "Hunt Dusk Bat: 2/3");
        assert_eq!(line(Lang::Tr, &hunt(2)), "Akşam Yarasası avla: 2/3");
        assert_eq!(line(Lang::En, &relic(0)), "Recover the relic");
        let elite =
            ObjectiveState::new(Objective::Elite { kind: MonsterKind::Slime, quirk: EliteTrait::Shielded });
        assert_eq!(line(Lang::En, &elite), "Slay the elite: Shielded Bog Slime");
        assert_eq!(line(Lang::Tr, &elite), "Seçkin düşmanı yen: Kalkanlı Bataklık Balçığı");
    }

    fn relics_on_ground(app: &mut App) -> Vec<(i32, i32, Vec2)> {
        app.world_mut()
            .query::<(&RelicOnGround, &Transform)>()
            .iter(app.world())
            .map(|(RelicOnGround(at), transform)| (at.0, at.1, transform.translation.truncate()))
            .collect()
    }

    #[test]
    fn the_open_relic_lies_on_its_tile_until_taken() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin, emberbound_core::CorePlugin))
            .add_systems(Update, show_relic);
        app.world_mut().resource_mut::<RunStats>().objectives.0 = vec![hunt(0), relic(0)];
        app.update();
        app.update();
        let centre = Vec2::from(WorldMap::tile_center(4, 5));
        assert_eq!(relics_on_ground(&mut app), [(4, 5, centre)], "one relic, on its tile");

        app.world_mut().resource_mut::<RunStats>().objectives.0[1].progress = 1;
        app.update();
        assert!(relics_on_ground(&mut app).is_empty(), "taken");

        app.world_mut().resource_mut::<RunStats>().objectives.0 = vec![relic(0)];
        app.update();
        assert_eq!(relics_on_ground(&mut app).len(), 1, "the next run's relic");
        app.world_mut().resource_mut::<RunStats>().objectives.0.clear();
        app.update();
        assert!(relics_on_ground(&mut app).is_empty(), "a run with no relic");
    }

    #[test]
    fn only_objectives_done_since_last_frame_are_new_and_a_new_draw_announces_nothing() {
        assert_eq!(newly_done(&[hunt(2), relic(0)], &[hunt(3), relic(0)]), [0]);
        assert_eq!(newly_done(&[hunt(3), relic(0)], &[hunt(3), relic(1)]), [1]);
        assert!(newly_done(&[hunt(3), relic(1)], &[hunt(3), relic(1)]).is_empty(), "done once");
        assert!(newly_done(&[], &[hunt(3), relic(1)]).is_empty(), "a new run");
        assert!(newly_done(&[relic(0), hunt(0)], &[hunt(3), relic(1)]).is_empty(), "another draw");
    }
}
