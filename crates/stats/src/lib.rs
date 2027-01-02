//! Totals of the play stats players share (#71): what the game sends
//! (`src/analytics.rs`, a batch of events with their totals) folded into the
//! numbers that tune the game, for each game version. Batches carry no
//! player ID, so every number is over runs and deaths, never over players.

// Presentation only: its maths never feeds a run, so the platform's float functions are fine here (#410).
#![allow(clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde_json::Value;

/// One game version's totals.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct VersionTotals {
    pub batches: u32,
    pub sessions: u64,
    pub runs_started: u64,
    pub runs_ended: u64,
    pub victories: u64,
    /// Seconds of every run that ended.
    pub run_seconds: Vec<u64>,
    pub realms: BTreeMap<String, RealmTotals>,
    /// The mechanics a player can pass by (#574), over the runs of builds
    /// that count them.
    pub uses: UseTotals,
    /// Falls by `realm/cause/by`.
    pub deaths: BTreeMap<String, u64>,
    /// Falls by the minute of the run they came in (10 and later together).
    pub falls_by_minute: BTreeMap<u64, u64>,
    pub gold_earned: u64,
    pub gold_spent: u64,
    pub revives: u64,
    /// Purchases by `kind/item`.
    pub purchases: BTreeMap<String, u64>,
    /// First-run tutorial lessons learned, by lesson.
    pub lessons_learned: BTreeMap<String, u64>,
    /// Where the first-run tutorial ended, by lesson (`none`: finished).
    pub tutorial_ends: BTreeMap<String, u64>,
}

/// One realm's runs.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RealmTotals {
    pub runs: u64,
    pub victories: u64,
    /// Runs that slew at least the realm's first boss.
    pub first_boss_slain: u64,
    pub seconds: Vec<u64>,
}

/// How far the runs used the mechanics a player can pass by: each a count of
/// runs that did at all, and how often over all of them.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct UseTotals {
    /// Runs that say; older builds don't.
    pub runs: u64,
    pub meals: (u64, u64),
    pub merchant_gold: (u64, u64),
    pub perfect_dodges: (u64, u64),
    pub grudges_met: u64,
    pub grudges_settled: u64,
}

/// Every version's totals, and the lines that were not batches.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Totals {
    pub versions: BTreeMap<String, VersionTotals>,
    pub skipped: u32,
}

impl Totals {
    /// Folds in every line of `text` that is a batch.
    pub fn from_lines(text: &str) -> Self {
        let mut totals = Totals::default();
        for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
            if !totals.add_batch(line) {
                totals.skipped += 1;
            }
        }
        totals
    }

    /// Folds in one batch; false if `json` is not one.
    pub fn add_batch(&mut self, json: &str) -> bool {
        let Ok(batch) = serde_json::from_str::<Value>(json) else { return false };
        if batch["schema"] != 1 {
            return false;
        }
        let (Some(version), Some(summary), Some(events)) =
            (batch["game_version"].as_str(), batch["summary"].as_object(), batch["events"].as_array())
        else {
            return false;
        };
        let totals = self.versions.entry(version.to_owned()).or_default();
        totals.batches += 1;
        let count = |key: &str| summary.get(key).and_then(Value::as_u64).unwrap_or(0);
        totals.sessions += count("sessions");
        totals.runs_started += count("runs_started");
        totals.runs_ended += count("runs_ended");
        totals.victories += count("victories");
        totals.gold_earned += count("gold_earned");
        totals.gold_spent += count("gold_spent");
        totals.revives += count("revives");
        add_counts(&mut totals.deaths, summary.get("deaths"));
        add_counts(&mut totals.purchases, summary.get("purchases"));
        for event in events {
            totals.add_event(event);
        }
        true
    }

    /// The totals as Markdown, a section for each version.
    pub fn report(&self) -> String {
        let mut out = String::from("# Play stats\n");
        if self.versions.is_empty() {
            out.push_str("\nNo batches.\n");
        }
        for (version, totals) in &self.versions {
            totals.write(&mut out, version);
        }
        if self.skipped > 0 {
            let _ = writeln!(out, "\n{} lines were not batches and were skipped.", self.skipped);
        }
        out
    }
}

impl VersionTotals {
    fn add_event(&mut self, event: &Value) {
        let text = |key: &str| event[key].as_str().unwrap_or("unknown").to_owned();
        let number = |key: &str| event[key].as_u64().unwrap_or(0);
        match event["event"].as_str() {
            Some("run_end") => {
                let realm = self.realms.entry(text("realm")).or_default();
                realm.runs += 1;
                realm.seconds.push(number("seconds"));
                if event["outcome"] == "victory" {
                    realm.victories += 1;
                }
                if number("dragons_slain") >= 1 {
                    realm.first_boss_slain += 1;
                }
                self.run_seconds.push(number("seconds"));
                if event.get("meals").is_some() {
                    let uses = &mut self.uses;
                    uses.runs += 1;
                    for (key, (runs, total)) in [
                        ("meals", &mut uses.meals),
                        ("merchant_gold", &mut uses.merchant_gold),
                        ("perfect_dodges", &mut uses.perfect_dodges),
                    ] {
                        *runs += u64::from(number(key) > 0);
                        *total += number(key);
                    }
                    match event["grudge"].as_str() {
                        Some("met") => uses.grudges_met += 1,
                        Some("settled") => {
                            uses.grudges_met += 1;
                            uses.grudges_settled += 1;
                        }
                        _ => {}
                    }
                }
            }
            Some("death") => {
                *self.falls_by_minute.entry((number("seconds") / 60).min(10)).or_default() += 1;
            }
            Some("tutorial_step") if event["learned"] == 1 => {
                *self.lessons_learned.entry(text("lesson")).or_default() += 1;
            }
            Some("tutorial_end") => {
                *self.tutorial_ends.entry(text("at")).or_default() += 1;
            }
            _ => {}
        }
    }

    fn write(&self, out: &mut String, version: &str) {
        let _ = writeln!(out, "\n## Version {version}\n");
        let _ = writeln!(
            out,
            "{} batches, {} sessions, {} runs started, {} ended, {} won. Run length: {}.",
            self.batches,
            self.sessions,
            self.runs_started,
            self.runs_ended,
            self.victories,
            spread(&self.run_seconds)
        );
        let _ = writeln!(
            out,
            "Gold: {} earned, {} spent; {} revives.",
            self.gold_earned, self.gold_spent, self.revives
        );
        if !self.realms.is_empty() {
            out.push_str("\n| realm | runs | first boss slain | won | run length |\n|---|---|---|---|---|\n");
            for (realm, totals) in &self.realms {
                let _ = writeln!(
                    out,
                    "| {realm} | {} | {} | {} | {} |",
                    totals.runs,
                    share(totals.first_boss_slain, totals.runs),
                    share(totals.victories, totals.runs),
                    spread(&totals.seconds)
                );
            }
        }
        if self.uses.runs > 0 {
            let UseTotals { runs, meals, merchant_gold, perfect_dodges, .. } = self.uses;
            out.push_str("\n| used in a run | runs | a run (mean) |\n|---|---|---|\n");
            for (what, (any, total)) in
                [("meals", meals), ("merchant gold", merchant_gold), ("perfect dodges", perfect_dodges)]
            {
                let _ =
                    writeln!(out, "| {what} | {} | {:.1} |", share(any, runs), total as f64 / runs as f64);
            }
            let _ = writeln!(
                out,
                "\nGrudge elites: met in {} runs, settled in {}.",
                share(self.uses.grudges_met, runs),
                share(self.uses.grudges_settled, self.uses.grudges_met)
            );
        }
        if !self.falls_by_minute.is_empty() {
            out.push_str("\n| minute of the fall | falls |\n|---|---|\n");
            for (minute, falls) in &self.falls_by_minute {
                let label = if *minute >= 10 {
                    "10 and later".to_owned()
                } else {
                    format!("{}-{}", minute, minute + 1)
                };
                let _ = writeln!(out, "| {label} | {falls} |");
            }
        }
        write_top(out, "what felled the hero (realm/cause/by)", &self.deaths, 15);
        write_top(out, "purchases (kind/item)", &self.purchases, 15);
        write_top(out, "tutorial lessons learned", &self.lessons_learned, 15);
        write_top(out, "where the tutorial ended (none: finished)", &self.tutorial_ends, 15);
    }
}

fn add_counts(into: &mut BTreeMap<String, u64>, counts: Option<&Value>) {
    for (key, count) in counts.and_then(Value::as_object).into_iter().flatten() {
        *into.entry(key.clone()).or_default() += count.as_u64().unwrap_or(0);
    }
}

fn write_top(out: &mut String, title: &str, counts: &BTreeMap<String, u64>, most: usize) {
    if counts.is_empty() {
        return;
    }
    let mut rows: Vec<_> = counts.iter().collect();
    rows.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let _ = writeln!(out, "\n| {title} | count |\n|---|---|");
    for (key, count) in rows.into_iter().take(most) {
        let _ = writeln!(out, "| {key} | {count} |");
    }
}

/// `part` of `whole` as a percentage, with the count.
fn share(part: u64, whole: u64) -> String {
    if whole == 0 { "-".into() } else { format!("{:.0}% ({part})", part as f64 * 100.0 / whole as f64) }
}

/// The median and the 10th and 90th percentiles, in seconds.
fn spread(seconds: &[u64]) -> String {
    if seconds.is_empty() {
        return "-".into();
    }
    let mut sorted = seconds.to_vec();
    sorted.sort_unstable();
    let at = |q: f64| sorted[((sorted.len() - 1) as f64 * q).round() as usize];
    format!("p10 {} s, median {} s, p90 {} s", at(0.1), at(0.5), at(0.9))
}

#[cfg(test)]
mod tests {
    use super::*;
    use emberbound_domain::analytics::Analytics;
    use emberbound_domain::analytics::{Collector, DeathCause, GameEvent, GrudgeEnd, RunOutcome, RunUses};
    use emberbound_domain::bestiary::MonsterKind;
    use emberbound_domain::profile::RealmId;

    /// A batch exactly as the game writes it.
    fn game_batch(events: &[GameEvent]) -> String {
        let mut collector = Collector::default();
        collector.set_consent(true);
        for event in events {
            collector.record(event);
        }
        collector.take_batch().expect("a batch").to_json("0.1.1", "00ff")
    }

    fn run_end(realm: RealmId, seconds: f32, dragons_slain: u32, outcome: RunOutcome) -> GameEvent {
        GameEvent::RunEnd {
            outcome,
            realm,
            seconds,
            level: 5,
            kills: 60,
            dragons_slain,
            objectives_done: 0,
            gold: 120,
            used: Default::default(),
        }
    }

    #[test]
    fn the_games_own_batches_add_up() {
        let first = game_batch(&[
            GameEvent::SessionStart,
            run_end(RealmId::Marsh, 95.0, 1, RunOutcome::Fallen),
            GameEvent::Death {
                cause: DeathCause::Monster(MonsterKind::Leech),
                realm: RealmId::Marsh,
                seconds: 95.0,
                level: 5,
            },
        ]);
        let second = game_batch(&[
            run_end(RealmId::Marsh, 61.0, 0, RunOutcome::Fallen),
            run_end(RealmId::Emberwood, 700.0, 3, RunOutcome::Victory),
        ]);
        let totals = Totals::from_lines(&format!("{first}\n\nnot json\n{second}\n"));
        assert_eq!(totals.skipped, 1);
        let version = &totals.versions["0.1.1"];
        assert_eq!(version.batches, 2);
        assert_eq!(version.sessions, 1);
        assert_eq!(version.runs_ended, 3, "the summaries' totals add up");
        assert_eq!(version.victories, 1);
        assert_eq!(version.gold_earned, 360);
        let marsh = &version.realms["marsh"];
        assert_eq!((marsh.runs, marsh.first_boss_slain, marsh.victories), (2, 1, 0));
        assert_eq!(version.falls_by_minute[&1], 1);
        assert_eq!(version.deaths.values().sum::<u64>(), 1);
        let report = totals.report();
        assert!(report.contains("| marsh | 2 | 50% (1) | 0% (0) |"), "{report}");
        assert!(report.contains("1 lines were not batches"), "{report}");
    }

    #[test]
    fn the_uses_count_only_runs_that_tell_them() {
        let mut fed = run_end(RealmId::Emberwood, 100.0, 0, RunOutcome::Fallen);
        if let GameEvent::RunEnd { used, .. } = &mut fed {
            *used = RunUses { meals: 3, merchant_gold: 0, perfect_dodges: 1, grudge: GrudgeEnd::Settled };
        }
        let new = game_batch(&[fed, run_end(RealmId::Marsh, 50.0, 0, RunOutcome::Fallen)]);
        // As a build before these counts wrote it.
        let old = r#"{"schema":1,"game_version":"0.1.1","summary":{"runs_ended":1},"events":[{"event":"run_end","realm":"marsh","seconds":9}]}"#;
        let totals = Totals::from_lines(&format!("{new}\n{old}"));
        let version = &totals.versions["0.1.1"];
        assert_eq!((version.runs_ended, version.uses.runs), (3, 2));
        assert_eq!((version.uses.meals, version.uses.perfect_dodges), ((1, 3), (1, 1)));
        let report = totals.report();
        assert!(report.contains("| meals | 50% (1) | 1.5 |"), "{report}");
        assert!(report.contains("Grudge elites: met in 50% (1) runs, settled in 100% (1)."), "{report}");
    }

    #[test]
    fn spread_and_share_read_plainly() {
        assert_eq!(spread(&[]), "-");
        assert_eq!(spread(&[30, 10, 20]), "p10 10 s, median 20 s, p90 30 s");
        assert_eq!(share(1, 4), "25% (1)");
        assert_eq!(share(0, 0), "-");
    }

    #[test]
    fn something_else_is_not_a_batch() {
        let mut totals = Totals::default();
        assert!(!totals.add_batch("{\"schema\":2}"));
        assert!(!totals.add_batch("[1,2]"));
        assert!(!totals.add_batch("{\"schema\":1,\"game_version\":\"x\"}"));
        assert!(totals.versions.is_empty());
    }
}
