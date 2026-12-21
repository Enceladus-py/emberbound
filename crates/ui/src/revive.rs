//! The death screen's revive offer (#64): shown while [`RunPhase::Fallen`],
//! when the hero fell with the gold to get back up once this run. The
//! answers go to the app as a [`Command::Revive`] or a [`Command::GiveUp`].

use std::time::Duration;

use bevy::prelude::*;
use emberbound_core::{CommandQueue, GameState, Language, PlayerProfile, RunPhase, RunStats};
use emberbound_domain::command::Command;
use emberbound_domain::economy::revive_price;
use emberbound_domain::lexicon::Key;

use crate::menu::{MenuPressed, button, primary_button_sized};
use crate::theme::{self, font};
use crate::widgets::{FitScreen, fit_content, label, say, say_with, text_shadow};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(RunPhase::Fallen), spawn_overlay)
        .add_systems(Update, answer.run_if(in_state(RunPhase::Fallen)));
}

/// Seconds the offer ignores presses after it opens: Space attacks as well
/// as confirms, so a press meant for the fight must not buy the revive.
const ARM_SECONDS: f32 = 0.6;

/// The real time from which the offer takes answers. Real, since the run's
/// own clock is frozen while it shows.
#[derive(Component, Debug, Clone, Copy)]
struct ArmsAt(Duration);

/// What a button on the offer answers.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Revive,
    GiveUp,
}

impl Answer {
    fn command(self) -> Command {
        match self {
            Answer::Revive => Command::Revive,
            Answer::GiveUp => Command::GiveUp,
        }
    }
}

fn spawn_overlay(
    mut commands: Commands,
    language: Res<Language>,
    stats: Res<RunStats>,
    profile: Res<PlayerProfile>,
    time: Res<Time<Real>>,
) {
    let lang = language.0;
    let price = revive_price(stats.dragons_slain);
    commands.spawn((
        // The phase exit removes it; the run-scoped tag is a safety net.
        DespawnOnExit(RunPhase::Fallen),
        DespawnOnExit(GameState::InRun),
        ArmsAt(time.elapsed() + Duration::from_secs_f32(ARM_SECONDS)),
        GlobalZIndex(theme::z::BOONS),
        FitScreen,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(px(12)),
            ..default()
        },
        BackgroundColor(theme::NIGHT.with_alpha(0.78)),
        // A calm card over the fight, not a wall of words (#376).
        children![(
            fit_content(10.0),
            children![
                (
                    label(say(lang, Key::ReviveHeadline), font::TITLE, theme::HEALTH),
                    TextShadow { color: theme::NIGHT, ..text_shadow(font::TITLE) }
                ),
                label(say_with(lang, Key::ReviveOffer, &[&price]), font::SMALL, theme::PARCHMENT),
                label(say_with(lang, Key::WalletHolds, &[&profile.gold]), font::SMALL, theme::XP),
                (
                    Answer::Revive,
                    primary_button_sized(0, say_with(lang, Key::ReviveFor, &[&price]), font::TITLE, 320.0)
                ),
                (Answer::GiveUp, button(1, say(lang, Key::GiveUp), font::BODY, 320.0)),
            ],
        )],
    ));
}

/// A press of either button sends its answer, once: a key, a tap and a
/// click in the same frame make one answer, not two. Presses before the
/// offer arms are dropped.
fn answer(
    mut pressed: MessageReader<MenuPressed>,
    answers: Query<&Answer>,
    arming: Query<&ArmsAt>,
    time: Res<Time<Real>>,
    mut queue: ResMut<CommandQueue>,
) {
    let Some(answer) = pressed.read().filter_map(|press| answers.get(press.item).ok()).last() else {
        return;
    };
    if arming.iter().any(|arms| time.elapsed() < arms.0) {
        return;
    }
    let waiting = [Command::Revive, Command::GiveUp].iter().any(|command| queue.has_waiting(command));
    if !waiting {
        queue.push_back(answer.command());
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;

    use super::*;

    fn app(gold: u64, dragons_slain: u32) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, CorePlugin))
            .add_message::<MenuPressed>()
            .add_plugins(plugin);
        app.world_mut().resource_mut::<PlayerProfile>().gold = gold;
        app.world_mut().resource_mut::<RunStats>().dragons_slain = dragons_slain;
        app.insert_state(GameState::InRun);
        app.update();
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(RunPhase::Fallen);
        app.update();
        app
    }

    /// Like [`app`], with the offer already armed.
    fn armed(gold: u64, dragons_slain: u32) -> App {
        let mut app = app(gold, dragons_slain);
        let mut query = app.world_mut().query::<&mut ArmsAt>();
        for mut arms in query.iter_mut(app.world_mut()) {
            arms.0 = Duration::ZERO;
        }
        app
    }

    fn queued(app: &App) -> Vec<Command> {
        app.world().resource::<CommandQueue>().iter().cloned().collect()
    }

    fn texts(app: &mut App) -> Vec<String> {
        let mut query = app.world_mut().query::<&Text>();
        query.iter(app.world()).map(|text| text.0.clone()).collect()
    }

    fn press(app: &mut App, answer: Answer) {
        let item = {
            let mut query = app.world_mut().query::<(Entity, &Answer)>();
            query.iter(app.world()).find(|(_, a)| **a == answer).map(|(entity, _)| entity).unwrap()
        };
        app.world_mut().write_message(MenuPressed { item, step: 1 });
        app.update();
    }

    #[test]
    fn the_offer_names_the_price_and_the_wallet() {
        let mut app = app(340, 1);
        let texts = texts(&mut app);
        for expected in ["YOU FELL", "REVIVE ¤200", "YOU HAVE ¤340", "GIVE UP"] {
            assert!(texts.iter().any(|text| text == expected), "{expected:?} in {texts:?}");
        }
    }

    #[test]
    fn a_press_sends_its_answer_once() {
        let mut app = armed(150, 0);
        press(&mut app, Answer::Revive);
        press(&mut app, Answer::GiveUp);
        assert_eq!(queued(&app), vec![Command::Revive], "the first answer waits; the second is dropped");
    }

    #[test]
    fn a_press_as_the_offer_opens_buys_nothing() {
        let mut app = app(150, 0);
        press(&mut app, Answer::Revive);
        assert!(queued(&app).is_empty(), "a press meant for the fight is dropped");
    }
}
