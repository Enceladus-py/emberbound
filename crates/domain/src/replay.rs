//! Replay context: a run as its seed, loadout and the commands its gameplay
//! steps carried out, so it can be played again exactly (the same build on
//! the same platform plays it out the same).
//!
//! A replay is RON:
//!
//! ```ron
//! (
//!     version: "0.1.0",
//!     seed: 42,
//!     loadout: (Warrior, Cinder, Emberwood),
//!     steps: 1260,
//!     hash: Some("36b27ade8afd5f8e"),
//!     commands: [
//!         Hold(intent: (movement: (1.0, 0.0), attack: true), ticks: 600),
//!         ChooseBoon(index: 1),
//!         ...
//!     ],
//! )
//! ```
//!
//! Every gameplay step is one tick command (`Intent`, or a tick of a `Hold`
//! or `Wait`), with the debug commands and boon picks it saw in between,
//! in order. `steps` counts them; `hash` is the game's state hash when the
//! replay was saved.

use serde::{Deserialize, Serialize};

use crate::command::{Command, Intent};
use crate::profile::{DragonId, HeroId, RealmId};

/// A recorded run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Replay {
    /// The game version that recorded it; other versions refuse it.
    pub version: String,
    pub seed: u64,
    pub loadout: (HeroId, DragonId, RealmId),
    /// Gameplay steps recorded.
    pub steps: u64,
    /// The game's state hash when it was saved, as 16 hex digits.
    pub hash: Option<String>,
    pub commands: Vec<Command>,
}

/// Why a replay could not be read.
#[derive(Debug, Clone, PartialEq)]
pub enum ReplayError {
    /// Not a replay at all.
    Malformed(String),
    /// Recorded by another version of the game, which may play out
    /// differently.
    WrongVersion { recorded: String, running: String },
}

impl std::fmt::Display for ReplayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReplayError::Malformed(error) => write!(f, "not a replay: {error}"),
            ReplayError::WrongVersion { recorded, running } => write!(
                f,
                "this replay was recorded with version {recorded}, but this is version {running}; \
                 replays only play back on the version that recorded them"
            ),
        }
    }
}

impl std::error::Error for ReplayError {}

impl Replay {
    /// Writes the replay as pretty RON, one command per line.
    pub fn to_ron(&self) -> String {
        let config = ron::ser::PrettyConfig::new().depth_limit(2);
        ron::ser::to_string_pretty(self, config).expect("replays always serialise")
    }

    /// Reads a replay recorded by game version `running`.
    pub fn from_ron(text: &str, running: &str) -> Result<Replay, ReplayError> {
        let replay: Replay =
            ron::from_str(text).map_err(|error| ReplayError::Malformed(error.to_string()))?;
        if replay.version != running {
            return Err(ReplayError::WrongVersion { recorded: replay.version, running: running.to_owned() });
        }
        Ok(replay)
    }

    /// The first `steps` gameplay steps only, with what came before the
    /// next step (picks, debug commands) left out.
    pub fn truncated(&self, steps: u64) -> Replay {
        let mut left = steps;
        let mut commands = Vec::new();
        for command in &self.commands {
            // State right after the last step kept: what came after it waits.
            if left == 0 {
                break;
            }
            let ticks = tick_count(command);
            match *command {
                Command::Hold { intent, ticks } if u64::from(ticks) > left => {
                    commands.push(Command::Hold { intent, ticks: left as u32 });
                    left = 0;
                    break;
                }
                Command::Wait { ticks } if u64::from(ticks) > left => {
                    commands.push(Command::Wait { ticks: left as u32 });
                    left = 0;
                    break;
                }
                _ => {
                    commands.push(*command);
                    left -= ticks.min(left);
                }
            }
        }
        Replay { steps: steps - left, hash: None, commands, ..self.clone() }
    }
}

/// How many gameplay steps `command` takes.
pub fn tick_count(command: &Command) -> u64 {
    match command {
        Command::Intent(_) => 1,
        Command::Hold { ticks, .. } | Command::Wait { ticks } => u64::from(*ticks),
        _ => 0,
    }
}

/// Builds a replay's command list step by step, run-length encoding steps
/// with the same input into a `Hold`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Recorder {
    commands: Vec<Command>,
    steps: u64,
}

/// Commands kept at most (about a megabyte); recording stops beyond it.
pub const MAX_RECORDED: usize = 100_000;

impl Recorder {
    /// A debug command or boon pick carried out before the next step.
    pub fn command(&mut self, command: Command) {
        if self.commands.len() < MAX_RECORDED {
            self.commands.push(command);
        }
    }

    /// One gameplay step played with `intent`.
    pub fn step(&mut self, intent: Intent) {
        self.steps += 1;
        match self.commands.last_mut() {
            Some(Command::Hold { intent: held, ticks }) if *held == intent && *ticks < u32::MAX => {
                *ticks += 1
            }
            Some(last @ Command::Intent(_)) if *last == Command::Intent(intent) => {
                *last = Command::Hold { intent, ticks: 2 };
            }
            _ => self.command(Command::Intent(intent)),
        }
    }

    /// Steps recorded so far.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Whether the recording hit [`MAX_RECORDED`] and is incomplete.
    pub fn is_full(&self) -> bool {
        self.commands.len() >= MAX_RECORDED
    }

    pub fn commands(&self) -> &[Command] {
        &self.commands
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walk(x: f32) -> Intent {
        Intent { movement: (x, 0.0), attack: true, ..Default::default() }
    }

    fn replay(commands: Vec<Command>, steps: u64) -> Replay {
        Replay {
            version: "1.2.3".into(),
            seed: 9,
            loadout: (HeroId::ALL[0], DragonId::ALL[0], RealmId::ALL[0]),
            steps,
            hash: Some("00000000deadbeef".into()),
            commands,
        }
    }

    #[test]
    fn steps_with_the_same_input_become_one_hold() {
        let mut recorder = Recorder::default();
        for _ in 0..3 {
            recorder.step(walk(1.0));
        }
        recorder.command(Command::ChooseBoon { index: 2 });
        recorder.step(walk(1.0));
        recorder.step(Intent { dash: true, ..walk(1.0) });
        recorder.step(walk(-0.70710677));
        recorder.step(walk(-0.70710677));
        assert_eq!(recorder.steps(), 7);
        assert_eq!(
            recorder.commands(),
            [
                Command::Hold { intent: walk(1.0), ticks: 3 },
                Command::ChooseBoon { index: 2 },
                Command::Intent(walk(1.0)),
                Command::Intent(Intent { dash: true, ..walk(1.0) }),
                Command::Hold { intent: walk(-0.70710677), ticks: 2 },
            ]
        );
        let ticks: u64 = recorder.commands().iter().map(tick_count).sum();
        assert_eq!(ticks, recorder.steps());
    }

    #[test]
    fn a_replay_round_trips_through_ron_exactly() {
        let odd = Intent { movement: (0.70710677, -0.70710677), aim: Some((0.6, -0.8)), ..walk(0.0) };
        let original = replay(vec![Command::Hold { intent: odd, ticks: 40 }, Command::Heal], 40);
        let text = original.to_ron();
        assert_eq!(Replay::from_ron(&text, "1.2.3").unwrap(), original, "{text}");
    }

    #[test]
    fn another_version_is_refused_with_a_clear_message() {
        let text = replay(vec![], 0).to_ron();
        let error = Replay::from_ron(&text, "1.3.0").unwrap_err();
        assert_eq!(error, ReplayError::WrongVersion { recorded: "1.2.3".into(), running: "1.3.0".into() });
        let message = error.to_string();
        assert!(message.contains("recorded with version 1.2.3") && message.contains("this is version 1.3.0"));
        assert!(matches!(Replay::from_ron("(nonsense)", "1.2.3"), Err(ReplayError::Malformed(_))));
    }

    #[test]
    fn a_replay_can_be_cut_after_any_step() {
        let full = replay(
            vec![
                Command::Hold { intent: walk(1.0), ticks: 5 },
                Command::ChooseBoon { index: 0 },
                Command::Wait { ticks: 3 },
                Command::Heal,
                Command::Intent(walk(0.5)),
            ],
            9,
        );
        let cut = full.truncated(7);
        assert_eq!(cut.steps, 7);
        assert_eq!(cut.hash, None, "a cut replay has no recorded end state");
        assert_eq!(
            cut.commands,
            [
                Command::Hold { intent: walk(1.0), ticks: 5 },
                Command::ChooseBoon { index: 0 },
                Command::Wait { ticks: 2 },
            ]
        );
        assert_eq!(full.truncated(5).commands.len(), 1, "a pick waits for the step after it");
        assert_eq!(full.truncated(100).steps, 9);
    }
}
