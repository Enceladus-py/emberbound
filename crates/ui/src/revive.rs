//! The death screen's revive offer (#64): shown while [`RunPhase::Fallen`],
//! when the hero fell with the gold to get back up once this run. The
//! answers go to the app as a [`Command::Revive`] or a [`Command::GiveUp`].

use bevy::prelude::*;
use emberbound_core::{CommandQueue, GameState, Language, PlayerProfile, RunPhase, RunStats};
use emberbound_domain::command::Command;
use emberbound_domain::economy::revive_price;
use emberbound_domain::lexicon::Key;

use crate::menu::{MenuPressed, button, primary_button};
use crate::theme::{self, font};
use crate::widgets::{label, say, say_with, text_shadow};

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(RunPhase::Fallen), spawn_overlay)
        .add_systems(Update, answer.run_if(in_state(RunPhase::Fallen)));
}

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
) {
    let lang = language.0;
    let price = revive_price(stats.dragons_slain);
    commands.spawn((
        // The phase exit removes it; the run-scoped tag is a safety net.
        DespawnOnExit(RunPhase::Fallen),
        DespawnOnExit(GameState::InRun),
        GlobalZIndex(theme::z::BOONS),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(18),
            ..default()
        },
        BackgroundColor(theme::NIGHT.with_alpha(0.78)),
        children![
            (
                label(say(lang, Key::ReviveHeadline), font::HEADLINE, theme::HEALTH),
                TextShadow { color: theme::NIGHT, ..text_shadow(font::HEADLINE) }
            ),
            label(say_with(lang, Key::ReviveOffer, &[&price]), font::BODY, theme::PARCHMENT),
            label(say_with(lang, Key::WalletHolds, &[&profile.gold]), font::BODY, theme::XP),
            (Answer::Revive, primary_button(0, say_with(lang, Key::ReviveFor, &[&price]), 460.0)),
            (Answer::GiveUp, button(1, say(lang, Key::GiveUp), font::TITLE, 460.0)),
        ],
    ));
}

/// A press of either button sends its answer, once: a key, a tap and a
/// click in the same frame make one answer, not two.
fn answer(mut pressed: MessageReader<MenuPressed>, answers: Query<&Answer>, mut queue: ResMut<CommandQueue>) {
    let Some(answer) = pressed.read().filter_map(|press| answers.get(press.item).ok()).last() else {
        return;
    };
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
        for expected in ["YOU FELL", "REVIVE FOR 200 GOLD", "YOU HAVE 340 GOLD", "GIVE UP"] {
            assert!(texts.iter().any(|text| text == expected), "{expected:?} in {texts:?}");
        }
    }

    #[test]
    fn a_press_sends_its_answer_once() {
        let mut app = app(150, 0);
        press(&mut app, Answer::Revive);
        press(&mut app, Answer::GiveUp);
        let queue: Vec<Command> = app.world().resource::<CommandQueue>().iter().cloned().collect();
        assert_eq!(queue, vec![Command::Revive], "the first answer waits; the second is dropped");
    }
}
