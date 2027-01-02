//! Collecting events on the device until they are sent (#71): the opt-in
//! gate ([`Collector`]), the totals each batch carries ([`Summary`]) and the
//! port a batch leaves through ([`BatchUploader`]).
//!
//! Nothing is collected until the player has turned sharing on; turning it
//! off drops whatever was waiting. A batch carries no install, device or
//! player ID: only the game's version, the batch's number this session, the
//! events and their totals, and the day's key to have it deleted by
//! ([`super::SharedStats`]).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::{Analytics, GameEvent, RunOutcome, push_json_string};

/// Port: where a finished batch goes, as one JSON document. Implemented by
/// outer layers (a log, a local file; a network backend is the owner's
/// choice to plug in).
pub trait BatchUploader {
    fn upload(&mut self, json: &str);
}

/// Sends nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoUpload;

impl BatchUploader for NoUpload {
    fn upload(&mut self, _json: &str) {}
}

/// Totals over a batch's events, so the numbers that tune the game (deaths
/// by cause and realm, gold in and out, what sells) need no event-by-event
/// counting on the other side.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Summary {
    pub sessions: u32,
    pub runs_started: u32,
    pub runs_ended: u32,
    pub victories: u32,
    /// Whole seconds of the runs that ended.
    pub seconds_played: u64,
    /// Deaths by `realm/cause/by`, e.g. `emberwood/monster/slime`.
    pub deaths: BTreeMap<String, u32>,
    /// Gold paid by the runs that ended.
    pub gold_earned: u64,
    /// Gold spent on purchases and revives.
    pub gold_spent: u64,
    /// Purchases by `kind/item`, e.g. `forge/point`.
    pub purchases: BTreeMap<String, u32>,
    pub revives: u32,
    /// Gear found by rarity.
    pub gear_found: BTreeMap<&'static str, u32>,
}

impl Summary {
    /// Counts `event` in.
    pub fn add(&mut self, event: &GameEvent) {
        match event {
            GameEvent::SessionStart => self.sessions += 1,
            GameEvent::RunStart { .. } => self.runs_started += 1,
            GameEvent::RunEnd { outcome, seconds, gold, .. } => {
                self.runs_ended += 1;
                self.victories += u32::from(*outcome == RunOutcome::Victory);
                self.seconds_played += seconds.max(0.0).round() as u64;
                self.gold_earned = self.gold_earned.saturating_add(*gold);
            }
            GameEvent::Death { cause, realm, .. } => {
                let key = format!("{}/{}/{}", realm.slug(), cause.kind(), cause.by());
                *self.deaths.entry(key).or_default() += 1;
            }
            GameEvent::Purchased { item } => {
                self.gold_spent = self.gold_spent.saturating_add(item.price());
                *self.purchases.entry(format!("{}/{}", item.kind(), item.item())).or_default() += 1;
            }
            GameEvent::ReviveUsed { price } => {
                self.revives += 1;
                self.gold_spent = self.gold_spent.saturating_add(*price);
            }
            GameEvent::GearFound { rarity, .. } => *self.gear_found.entry(rarity.slug()).or_default() += 1,
            GameEvent::BoonPicked { .. }
            | GameEvent::SynergyAwakened { .. }
            | GameEvent::AchievementUnlocked { .. }
            | GameEvent::TutorialStep { .. }
            | GameEvent::TutorialEnd { .. } => {}
        }
    }

    /// The totals as one JSON object.
    pub fn to_json(&self) -> String {
        let mut out = String::from("{");
        let _ = write!(
            out,
            "\"sessions\":{},\"runs_started\":{},\"runs_ended\":{},\"victories\":{},\"seconds_played\":{},\
             \"gold_earned\":{},\"gold_spent\":{},\"revives\":{}",
            self.sessions,
            self.runs_started,
            self.runs_ended,
            self.victories,
            self.seconds_played,
            self.gold_earned,
            self.gold_spent,
            self.revives,
        );
        push_counts(&mut out, "deaths", self.deaths.iter().map(|(key, n)| (key.as_str(), *n)));
        push_counts(&mut out, "purchases", self.purchases.iter().map(|(key, n)| (key.as_str(), *n)));
        push_counts(&mut out, "gear_found", self.gear_found.iter().map(|(key, n)| (*key, *n)));
        out.push('}');
        out
    }
}

fn push_counts<'a>(out: &mut String, name: &str, counts: impl Iterator<Item = (&'a str, u32)>) {
    out.push(',');
    push_json_string(out, name);
    out.push_str(":{");
    for (i, (key, count)) in counts.enumerate() {
        if i > 0 {
            out.push(',');
        }
        push_json_string(out, key);
        let _ = write!(out, ":{count}");
    }
    out.push('}');
}

/// The events collected since the last batch, and their totals.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    /// Counts the session's batches from 0, so gaps show what was lost.
    pub seq: u32,
    pub events: Vec<GameEvent>,
    pub summary: Summary,
}

impl Batch {
    /// The batch as one JSON document. `game_version` is the build's
    /// version and `key` the day's; nothing else about the device or the
    /// player goes in.
    pub fn to_json(&self, game_version: &str, key: &str) -> String {
        let mut out = String::from("{\"schema\":1,\"game_version\":");
        push_json_string(&mut out, game_version);
        out.push_str(",\"key\":");
        push_json_string(&mut out, key);
        let _ = write!(out, ",\"seq\":{},\"summary\":{},\"events\":[", self.seq, self.summary.to_json());
        for (i, event) in self.events.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&event.to_json());
        }
        out.push_str("]}");
        out
    }
}

/// The opt-in gate and the batch being filled. Events are kept only while
/// the player shares them ([`Collector::set_consent`]); before their choice
/// is known (the first frames, before the profile is read) a few are held,
/// and dropped if the answer is no.
#[derive(Debug, Clone, Default)]
pub struct Collector {
    consent: Option<bool>,
    events: Vec<GameEvent>,
    summary: Summary,
    seq: u32,
}

impl Collector {
    /// A batch this full is sent without waiting for a pause.
    pub const BATCH_EVENTS: usize = 50;
    /// The most events held while the player's choice is still unknown.
    pub const HELD_UNDECIDED: usize = 16;

    /// Whether the player shares their play stats: `None` until known.
    pub fn consent(&self) -> Option<bool> {
        self.consent
    }

    /// The player's choice. No drops everything waiting, so nothing
    /// collected before is ever sent.
    pub fn set_consent(&mut self, given: bool) {
        self.consent = Some(given);
        if !given {
            self.events.clear();
            self.summary = Summary::default();
        }
    }

    /// The events waiting for the next batch.
    pub fn pending(&self) -> &[GameEvent] {
        &self.events
    }

    /// Whether the batch is full and should go now.
    pub fn is_full(&self) -> bool {
        self.events.len() >= Collector::BATCH_EVENTS
    }

    /// The waiting events as a batch, emptying the collector. None while
    /// the player hasn't said yes or nothing is waiting.
    pub fn take_batch(&mut self) -> Option<Batch> {
        if self.consent != Some(true) || self.events.is_empty() {
            return None;
        }
        let batch = Batch {
            seq: self.seq,
            events: std::mem::take(&mut self.events),
            summary: std::mem::take(&mut self.summary),
        };
        self.seq += 1;
        Some(batch)
    }
}

impl Analytics for Collector {
    fn record(&mut self, event: &GameEvent) {
        match self.consent {
            Some(false) => return,
            None if self.events.len() >= Collector::HELD_UNDECIDED => return,
            _ => {}
        }
        self.summary.add(event);
        self.events.push(event.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analytics::{DeathCause, Purchase};
    use crate::bestiary::MonsterKind;
    use crate::gear::{GearId, Rarity};
    use crate::profile::{HeroId, RealmId};

    fn run_end(gold: u64) -> GameEvent {
        GameEvent::RunEnd {
            outcome: RunOutcome::Fallen,
            realm: RealmId::Emberwood,
            seconds: 61.4,
            level: 4,
            kills: 30,
            dragons_slain: 0,
            objectives_done: 0,
            gold,
            used: Default::default(),
        }
    }

    fn death() -> GameEvent {
        GameEvent::Death {
            cause: DeathCause::Monster(MonsterKind::SnowWolf),
            realm: RealmId::Frostfang,
            seconds: 61.4,
            level: 4,
        }
    }

    #[test]
    fn nothing_is_kept_without_consent() {
        let mut refused = Collector::default();
        refused.set_consent(false);
        refused.record(&GameEvent::SessionStart);
        assert!(refused.pending().is_empty());
        assert_eq!(refused.take_batch(), None);
    }

    #[test]
    fn events_held_before_the_choice_go_only_with_a_yes() {
        let mut held = Collector::default();
        held.record(&GameEvent::SessionStart);
        assert_eq!(held.take_batch(), None, "nothing leaves before the player says yes");
        let mut yes = held.clone();
        yes.set_consent(true);
        assert_eq!(yes.take_batch().map(|batch| batch.events), Some(vec![GameEvent::SessionStart]));
        held.set_consent(false);
        assert!(held.pending().is_empty(), "a no drops what was held");
        held.set_consent(true);
        assert_eq!(held.take_batch(), None, "and a later yes doesn't bring it back");
    }

    #[test]
    fn only_a_few_events_are_held_while_the_choice_is_unknown() {
        let mut held = Collector::default();
        for _ in 0..100 {
            held.record(&GameEvent::SessionStart);
        }
        assert_eq!(held.pending().len(), Collector::HELD_UNDECIDED);
    }

    #[test]
    fn turning_sharing_off_drops_the_waiting_batch() {
        let mut collector = Collector::default();
        collector.set_consent(true);
        collector.record(&death());
        collector.set_consent(false);
        collector.set_consent(true);
        assert_eq!(collector.take_batch(), None);
    }

    #[test]
    fn batches_are_numbered_and_carry_their_totals() {
        let mut collector = Collector::default();
        collector.set_consent(true);
        assert!(!collector.is_full());
        collector.record(&GameEvent::RunStart {
            hero: HeroId::Warrior,
            dragon: Default::default(),
            realm: RealmId::Frostfang,
        });
        collector.record(&death());
        collector.record(&run_end(130));
        collector.record(&GameEvent::Purchased { item: Purchase::ForgePoint { price: 60 } });
        collector.record(&GameEvent::ReviveUsed { price: 100 });
        collector.record(&GameEvent::GearFound {
            item: GearId::SwiftBoots,
            rarity: Rarity::Rare,
            duplicate: false,
        });
        let first = collector.take_batch().expect("a batch");
        assert_eq!(first.seq, 0);
        assert_eq!(first.events.len(), 6);
        let summary = &first.summary;
        assert_eq!((summary.runs_started, summary.runs_ended, summary.victories), (1, 1, 0));
        assert_eq!(summary.seconds_played, 61);
        assert_eq!(summary.gold_earned, 130);
        assert_eq!(summary.gold_spent, 100 + 60);
        assert_eq!(summary.revives, 1);
        assert_eq!(summary.deaths.get("frostfang/monster/snow_wolf"), Some(&1));
        assert_eq!(summary.purchases.get("forge/point"), Some(&1));
        assert_eq!(summary.gear_found.get("rare"), Some(&1));
        assert_eq!(collector.take_batch(), None, "the collector is empty again");

        collector.record(&run_end(5));
        let second = collector.take_batch().expect("a second batch");
        assert_eq!(second.seq, 1);
        assert_eq!(second.summary.gold_earned, 5, "totals start over each batch");
    }

    #[test]
    fn a_full_batch_asks_to_go() {
        let mut collector = Collector::default();
        collector.set_consent(true);
        for _ in 0..Collector::BATCH_EVENTS {
            collector.record(&death());
        }
        assert!(collector.is_full());
    }

    #[test]
    fn a_batch_reads_as_json_with_no_id_but_the_days_key() {
        let mut summary = Summary::default();
        summary.add(&GameEvent::SessionStart);
        summary.add(&death());
        let batch = Batch { seq: 3, events: vec![GameEvent::SessionStart], summary };
        assert_eq!(
            batch.to_json("0.1.1", "00ff"),
            r#"{"schema":1,"game_version":"0.1.1","key":"00ff","seq":3,"summary":{"sessions":1,"runs_started":0,"runs_ended":0,"victories":0,"seconds_played":0,"gold_earned":0,"gold_spent":0,"revives":0,"deaths":{"frostfang/monster/snow_wolf":1},"purchases":{},"gear_found":{}},"events":[{"event":"session_start"}]}"#
        );
    }
}
