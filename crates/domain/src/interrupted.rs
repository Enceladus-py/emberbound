//! A run cut short because the game closed (a phone takes a game in the
//! background away whenever it likes), as it is kept to go on with: its
//! replay so far, and what the replay alone does not say.
//!
//! The text is one line of RON (everything but the commands), then a line a
//! command, inputs packed: a run steered by thumbs has another input nearly
//! every step, and a browser keeps only a few megabytes.

use serde::{Deserialize, Serialize};

use crate::command::{Command, Intent, Point};
use crate::replay::Replay;
use crate::scrolls::ScrollId;

/// Times a run is taken up again without getting there (the game closed or
/// crashed on the way) before it is let go, so that it can never keep the
/// game from starting.
pub const MOST_TRIES: u32 = 3;

/// A run to go on with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Interrupted {
    /// The build that played it: another one may play the same inputs out
    /// differently.
    pub build: String,
    /// Times it was taken up without getting there.
    pub tries: u32,
    /// The gold it had earned, paid if it can't be gone on with.
    pub payout: u64,
    /// The lore scrolls found in it, which the profile already keeps.
    pub scrolls: Vec<ScrollId>,
    /// The gold its spare scrolls pay when it ends.
    pub spare_gold: u64,
    pub replay: Replay,
}

impl Interrupted {
    pub fn to_text(&self) -> String {
        let head = Interrupted { replay: Replay { commands: vec![], ..self.replay.clone() }, ..self.clone() };
        let mut text = ron::to_string(&head).expect("a run always serialises");
        for command in &self.replay.commands {
            text.push('\n');
            pack(command, &mut text);
        }
        text
    }

    /// Reads [`Interrupted::to_text`]; `None` for anything else.
    pub fn from_text(text: &str) -> Option<Interrupted> {
        let mut lines = text.lines();
        let mut run: Interrupted = ron::from_str(lines.next()?).ok()?;
        run.replay.commands = lines.map(unpack).collect::<Option<_>>()?;
        Some(run)
    }

    /// What is paid when it can't be gone on with: all the gold it had earned.
    pub fn owed(&self) -> u64 {
        self.payout.saturating_add(self.spare_gold)
    }

    /// Whether `build` can go on with it.
    pub fn fits(&self, build: &str) -> bool {
        self.build == build && self.tries < MOST_TRIES
    }
}

const ATTACK: u8 = 1;
const DASH: u8 = 2;
const MOVES: u8 = 4;
const AIMS: u8 = 8;

/// `#<ticks> <what is pressed> <the bits of each number, in hex>` for a
/// step's input, RON for the rest. Bits, so not a hair is lost.
fn pack(command: &Command, text: &mut String) {
    use std::fmt::Write as _;
    let (intent, ticks) = match *command {
        Command::Intent(intent) => (intent, 1),
        Command::Hold { intent, ticks } => (intent, ticks),
        _ => {
            text.push_str(&ron::to_string(command).expect("commands always serialise"));
            return;
        }
    };
    let moves = intent.movement != (0.0, 0.0);
    let pressed =
        [(intent.attack, ATTACK), (intent.dash, DASH), (moves, MOVES), (intent.aim.is_some(), AIMS)]
            .into_iter()
            .filter(|(on, _)| *on)
            .fold(0, |all, (_, bit)| all | bit);
    let _ = write!(text, "#{ticks} {pressed}");
    for (x, y) in moves.then_some(intent.movement).into_iter().chain(intent.aim) {
        let _ = write!(text, " {:x} {:x}", x.to_bits(), y.to_bits());
    }
}

fn unpack(line: &str) -> Option<Command> {
    let Some(packed) = line.strip_prefix('#') else { return ron::from_str(line).ok() };
    let mut parts = packed.split(' ');
    let ticks = parts.next()?.parse().ok()?;
    let pressed: u8 = parts.next()?.parse().ok()?;
    let mut point = || -> Option<Point> {
        let mut number = || Some(f32::from_bits(u32::from_str_radix(parts.next()?, 16).ok()?));
        Some((number()?, number()?))
    };
    let movement = if pressed & MOVES != 0 { point()? } else { (0.0, 0.0) };
    let aim = if pressed & AIMS != 0 { Some(point()?) } else { None };
    let intent = Intent { movement, attack: pressed & ATTACK != 0, dash: pressed & DASH != 0, aim };
    Some(if ticks == 1 { Command::Intent(intent) } else { Command::Hold { intent, ticks } })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::{DragonId, HeroId, RealmId};

    fn run(commands: Vec<Command>) -> Interrupted {
        Interrupted {
            build: "abc".into(),
            tries: 0,
            payout: 120,
            scrolls: ScrollId::of(RealmId::ALL[0]).take(2).collect(),
            spare_gold: 5,
            replay: Replay {
                version: "1.2.3".into(),
                seed: 9,
                loadout: (HeroId::ALL[0], DragonId::ALL[0], RealmId::ALL[0]),
                weapon: None,
                gear: vec![],
                forge: vec![],
                belt: vec![],
                grudge: None,
                shade: None,
                year: None,
                hearts: 2,
                gold: 40,
                trial: 0,
                cleared: true,
                daily: Some(7),
                steps: 12,
                hash: None,
                commands,
            },
        }
    }

    #[test]
    fn a_run_is_read_back_exactly() {
        let intent =
            Intent { movement: (0.1, -0.70710677), attack: true, dash: true, aim: Some((1e-7, -1.0)) };
        let run = run(vec![
            Command::Intent(intent),
            Command::Hold { intent: Intent { aim: None, ..intent }, ticks: 9 },
            Command::ChooseBoon { index: 2 },
            Command::Intent(Intent::default()),
            Command::Revive,
            Command::Teleport { pos: (1.5, -2.0) },
            Command::Wait { ticks: 4 },
        ]);
        assert_eq!(Interrupted::from_text(&run.to_text()), Some(run));
    }

    #[test]
    fn a_damaged_run_is_none() {
        let text = run(vec![Command::Heal, Command::Intent(Intent::default())]).to_text();
        assert_eq!(Interrupted::from_text(""), None);
        assert_eq!(Interrupted::from_text(&format!("{text}\n#1 4 zz")), None);
        assert_eq!(Interrupted::from_text(&text[..text.len() / 3]), None);
    }

    #[test]
    fn only_its_own_build_goes_on_with_it_and_not_for_ever() {
        let run = run(vec![]);
        assert!(run.fits("abc") && !run.fits("abd"));
        assert!(!Interrupted { tries: MOST_TRIES, ..run }.fits("abc"));
    }

    /// Fifteen minutes of thumbs that never rest stay well under what a
    /// browser keeps for a page.
    #[test]
    fn a_long_run_stays_small() {
        let commands = (0..15 * 60 * 60)
            .map(|step| {
                let turn = step as f32 * 0.01;
                let at = (crate::math::cos(turn), crate::math::sin(turn));
                Command::Intent(Intent { movement: at, attack: true, dash: false, aim: Some(at) })
            })
            .collect();
        let size = run(commands).to_text().len();
        assert!(size < 2_300_000, "{size} bytes");
    }
}
