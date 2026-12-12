//! Analytics context: the gameplay events worth counting to tune difficulty
//! and the economy and to see where new players quit, and the [`Analytics`]
//! port they are sent through.
//!
//! Events carry no personal data: only what happened in the game. Where
//! they go (nowhere, by default) is up to the platform adapter, so gameplay
//! code never depends on a vendor SDK.

use std::fmt::Write as _;

use crate::achievements::AchievementId;
use crate::boons::Boon;
use crate::gear::{GearId, Rarity};
use crate::profile::{DragonId, HeroId, RealmId};
use crate::tutorial::{Lesson, TutorialOutcome};

/// Port: where gameplay events are sent. Implemented by outer layers.
pub trait Analytics {
    fn record(&mut self, event: &GameEvent);
}

/// The default backend: drops every event.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoAnalytics;

impl Analytics for NoAnalytics {
    fn record(&mut self, _event: &GameEvent) {}
}

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunOutcome {
    /// Every elder dragon slain.
    Victory,
    /// The hero fell.
    Fallen,
}

impl RunOutcome {
    pub fn slug(self) -> &'static str {
        match self {
            RunOutcome::Victory => "victory",
            RunOutcome::Fallen => "fallen",
        }
    }
}

/// Something that happened in the game, worth counting.
#[derive(Debug, Clone, PartialEq)]
pub enum GameEvent {
    /// The game was opened.
    SessionStart,
    /// A run began with this loadout.
    RunStart { hero: HeroId, dragon: DragonId, realm: RealmId },
    /// A boon was picked on reaching `level`.
    BoonPicked { boon: Boon, level: u32 },
    /// A run ended.
    RunEnd {
        outcome: RunOutcome,
        seconds: f32,
        level: u32,
        kills: u32,
        dragons_slain: u32,
        objectives_done: u32,
    },
    /// An achievement was unlocked.
    AchievementUnlocked { id: AchievementId },
    /// A first-run tutorial lesson is behind the player: learned, or let go
    /// unlearned, `seconds` of fighting into the tutorial.
    TutorialStep { lesson: Lesson, learned: bool, seconds: f32 },
    /// The first-run tutorial ended; `at` is the lesson it was on (none
    /// once every lesson was behind the player), where a player who skipped
    /// or left dropped off.
    TutorialEnd { outcome: TutorialOutcome, at: Option<Lesson>, seconds: f32 },
    /// An item of gear was found (#139); `duplicate` when it was already
    /// owned, and so became gold.
    GearFound { item: GearId, rarity: Rarity, duplicate: bool },
}

/// A property value of an event.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Int(i64),
    Num(f64),
}

impl GameEvent {
    /// The event's name, as backends know it.
    pub fn name(&self) -> &'static str {
        match self {
            GameEvent::SessionStart => "session_start",
            GameEvent::RunStart { .. } => "run_start",
            GameEvent::BoonPicked { .. } => "boon_picked",
            GameEvent::RunEnd { .. } => "run_end",
            GameEvent::AchievementUnlocked { .. } => "achievement_unlocked",
            GameEvent::TutorialStep { .. } => "tutorial_step",
            GameEvent::TutorialEnd { .. } => "tutorial_end",
            GameEvent::GearFound { .. } => "gear_found",
        }
    }

    /// The event's properties, in a fixed order.
    pub fn props(&self) -> Vec<(&'static str, Value)> {
        let text = |s: &str| Value::Text(s.to_owned());
        // Whole seconds are plenty, and keep payloads tidy.
        let whole = |seconds: f32| Value::Int(seconds.max(0.0).round() as i64);
        match *self {
            GameEvent::SessionStart => Vec::new(),
            GameEvent::RunStart { hero, dragon, realm } => {
                vec![
                    ("hero", text(hero.slug())),
                    ("dragon", text(dragon.slug())),
                    ("realm", text(realm.slug())),
                ]
            }
            GameEvent::BoonPicked { boon, level } => {
                vec![("boon", Value::Text(boon_slug(boon))), ("level", Value::Int(level.into()))]
            }
            GameEvent::RunEnd { outcome, seconds, level, kills, dragons_slain, objectives_done } => vec![
                ("outcome", text(outcome.slug())),
                ("seconds", whole(seconds)),
                ("level", Value::Int(level.into())),
                ("kills", Value::Int(kills.into())),
                ("dragons_slain", Value::Int(dragons_slain.into())),
                ("objectives_done", Value::Int(objectives_done.into())),
            ],
            GameEvent::AchievementUnlocked { id } => vec![("id", text(id.slug()))],
            GameEvent::TutorialStep { lesson, learned, seconds } => vec![
                ("lesson", text(lesson.slug())),
                ("learned", Value::Int(learned.into())),
                ("seconds", whole(seconds)),
            ],
            GameEvent::TutorialEnd { outcome, at, seconds } => vec![
                ("outcome", text(outcome.slug())),
                ("at", text(at.map_or("none", Lesson::slug))),
                ("seconds", whole(seconds)),
            ],
            GameEvent::GearFound { item, rarity, duplicate } => vec![
                ("item", text(item.slug())),
                ("rarity", text(rarity.slug())),
                ("duplicate", Value::Int(duplicate.into())),
            ],
        }
    }

    /// The event as one JSON object: `{"event":"<name>",<props>}`.
    pub fn to_json(&self) -> String {
        let mut out = String::from("{\"event\":");
        push_json_string(&mut out, self.name());
        for (key, value) in self.props() {
            out.push(',');
            push_json_string(&mut out, key);
            out.push(':');
            match value {
                Value::Text(text) => push_json_string(&mut out, &text),
                Value::Int(int) => {
                    let _ = write!(out, "{int}");
                }
                Value::Num(num) if num.is_finite() => {
                    let _ = write!(out, "{num}");
                }
                Value::Num(_) => out.push_str("null"),
            }
        }
        out.push('}');
        out
    }
}

/// A boon's stable name: its variant in snake case (`WhettedEdge` is
/// `whetted_edge`).
pub fn boon_slug(boon: Boon) -> String {
    let mut slug = String::new();
    for (i, c) in format!("{boon:?}").chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            slug.push('_');
        }
        slug.push(c.to_ascii_lowercase());
    }
    slug
}

fn push_json_string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_carry_their_payloads() {
        let start = GameEvent::RunStart {
            hero: HeroId::Warrior,
            dragon: DragonId::default(),
            realm: RealmId::default(),
        };
        assert_eq!(
            start.to_json(),
            format!(
                r#"{{"event":"run_start","hero":"warrior","dragon":"{}","realm":"{}"}}"#,
                DragonId::default().slug(),
                RealmId::default().slug()
            )
        );
        let end = GameEvent::RunEnd {
            outcome: RunOutcome::Fallen,
            seconds: 401.6,
            level: 12,
            kills: 340,
            dragons_slain: 2,
            objectives_done: 1,
        };
        assert_eq!(
            end.to_json(),
            r#"{"event":"run_end","outcome":"fallen","seconds":402,"level":12,"kills":340,"dragons_slain":2,"objectives_done":1}"#
        );
        let boon = GameEvent::BoonPicked { boon: Boon::WhettedEdge, level: 3 };
        assert_eq!(boon.to_json(), r#"{"event":"boon_picked","boon":"whetted_edge","level":3}"#);
        assert_eq!(GameEvent::SessionStart.to_json(), r#"{"event":"session_start"}"#);
        let unlocked = GameEvent::AchievementUnlocked { id: AchievementId::MonsterBane };
        assert_eq!(unlocked.to_json(), r#"{"event":"achievement_unlocked","id":"monster_bane"}"#);
        let step = GameEvent::TutorialStep { lesson: Lesson::Strike, learned: true, seconds: 7.6 };
        assert_eq!(step.to_json(), r#"{"event":"tutorial_step","lesson":"strike","learned":1,"seconds":8}"#);
        let skipped = GameEvent::TutorialEnd { outcome: TutorialOutcome::Skipped, at: None, seconds: 0.0 };
        assert_eq!(
            skipped.to_json(),
            r#"{"event":"tutorial_end","outcome":"skipped","at":"none","seconds":0}"#
        );
        let left = GameEvent::TutorialEnd {
            outcome: TutorialOutcome::Left,
            at: Some(Lesson::Special),
            seconds: 20.2,
        };
        assert_eq!(
            left.to_json(),
            r#"{"event":"tutorial_end","outcome":"left","at":"special","seconds":20}"#
        );
        let found = GameEvent::GearFound { item: GearId::SwiftBoots, rarity: Rarity::Rare, duplicate: false };
        assert_eq!(
            found.to_json(),
            r#"{"event":"gear_found","item":"swift_boots","rarity":"rare","duplicate":0}"#
        );
    }

    #[test]
    fn boon_slugs_are_unique_snake_case() {
        let mut slugs: Vec<String> = Boon::ALL.into_iter().map(boon_slug).collect();
        for slug in &slugs {
            assert!(slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), "{slug}");
            assert!(!slug.starts_with('_') && !slug.ends_with('_'), "{slug}");
        }
        let total = slugs.len();
        slugs.sort();
        slugs.dedup();
        assert_eq!(slugs.len(), total);
    }

    #[test]
    fn json_strings_are_escaped() {
        let mut out = String::new();
        push_json_string(&mut out, "a\"b\\c\nd");
        assert_eq!(out, r#""a\"b\\c\u000ad""#);
    }

    #[test]
    fn a_negative_or_odd_duration_never_breaks_the_payload() {
        let end = GameEvent::RunEnd {
            outcome: RunOutcome::Victory,
            seconds: -3.0,
            level: 1,
            kills: 0,
            dragons_slain: 3,
            objectives_done: 0,
        };
        assert!(end.to_json().contains(r#""seconds":0"#));
        let end = GameEvent::RunEnd {
            outcome: RunOutcome::Victory,
            seconds: f32::NAN,
            level: 1,
            kills: 0,
            dragons_slain: 3,
            objectives_done: 0,
        };
        assert!(end.to_json().contains(r#""seconds":0"#));
    }
}
