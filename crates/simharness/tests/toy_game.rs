//! A second, tiny game on the harness: a ball that falls, bounces and
//! settles. It shares nothing with Alazar, so it shows what the crate asks
//! of a game.

use std::collections::BTreeMap;

use serde::Deserialize;
use simharness::{
    Conditions, Expect, Game, Played, SeenEvent, bless, outcome_changes, play, read_outcomes, write_outcomes,
};

#[derive(Default)]
struct Ball {
    height: i32,
    speed: i32,
    bounces: u32,
    events: Vec<(&'static str, Option<&'static str>)>,
}

#[derive(Debug, Clone)]
struct Seen {
    height: i32,
    bounces: u32,
}

impl Game for Ball {
    type Snapshot = Seen;

    fn step(&mut self) {
        self.speed -= 1;
        self.height += self.speed;
        if self.height <= 0 && self.speed < 0 {
            self.height = 0;
            self.speed = -self.speed / 2;
            self.bounces += 1;
            self.events.push(("bounce", Some(if self.speed == 0 { "rest" } else { "up" })));
        }
    }

    fn snapshot(&mut self, _tick: u64) -> Seen {
        Seen { height: self.height, bounces: self.bounces }
    }

    fn dump(&mut self) -> String {
        format!("height={} speed={}", self.height, self.speed)
    }

    fn take_events(&mut self, tick: u64) -> Vec<SeenEvent> {
        let events = std::mem::take(&mut self.events);
        events
            .into_iter()
            .map(|(name, outcome)| SeenEvent {
                tick,
                name: name.to_owned(),
                outcome: outcome.map(str::to_owned),
            })
            .collect()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
struct Wanted {
    tick: u64,
    until: Option<u64>,
    height: Option<i32>,
    bounces_at_least: Option<u32>,
}

impl Conditions for Wanted {
    type Snapshot = Seen;

    fn tick(&self) -> u64 {
        self.tick
    }

    fn until(&self) -> Option<u64> {
        self.until
    }

    fn failures(&self, seen: &Seen) -> Vec<String> {
        let mut failures = Vec::new();
        if let Some(height) = self.height.filter(|height| *height != seen.height) {
            failures.push(format!("height is {}, expected {height}", seen.height));
        }
        if let Some(least) = self.bounces_at_least.filter(|least| seen.bounces < *least) {
            failures.push(format!("bounces is {}, expected >= {least}", seen.bounces));
        }
        failures
    }
}

/// Drops a ball from 10 for 10 ticks: it lands at tick 4, and is up again at 5.
fn drop_ball(expect: &str) -> Played<Wanted, Seen> {
    let options = ron::Options::default()
        .with_default_extension(ron::extensions::Extensions::UNWRAP_VARIANT_NEWTYPES)
        .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
    let expect: Vec<Expect<Wanted>> = options.from_str(expect).unwrap();
    play(&mut Ball { height: 10, ..Ball::default() }, 10, &expect)
}

fn problems(expect: &str) -> Vec<(u64, Vec<String>)> {
    drop_ball(expect).failures.into_iter().map(|failure| (failure.tick, failure.problems)).collect()
}

#[test]
fn what_holds_is_not_reported() {
    let held = problems(
        r#"[
            At(tick: 0, height: 10),
            At(tick: 1, until: 6, height: 0),
            At(tick: 10, bounces_at_least: 1),
            Event(name: "bounce", outcome: "up", by_tick: 4),
            NoEvent(name: "lost"),
        ]"#,
    );
    assert_eq!(held, []);
}

#[test]
fn what_does_not_hold_names_its_tick_and_the_state() {
    let played = drop_ball("[At(tick: 2, height: 9)]");
    assert_eq!(played.end.bounces, 5);
    let failure = &played.failures[0];
    assert_eq!((failure.tick, failure.dump.as_str()), (2, "height=7 speed=-2"));
    let text = failure.to_string();
    assert!(text.starts_with("at tick 2: At(") && text.ends_with("state: height=7 speed=-2"), "{text}");
}

#[test]
fn a_window_that_never_holds_fails_once_at_its_end() {
    assert_eq!(
        problems("[At(tick: 1, until: 3, height: 99)]"),
        [(3, vec!["never held from tick 1; at the last:".into(), "height is 4, expected 99".into()])]
    );
}

#[test]
fn checks_that_can_never_run_are_failures() {
    let failed = problems("[At(tick: 11), At(tick: 5, until: 3)]");
    assert_eq!(failed.len(), 2);
    assert!(failed[0].1[0].contains("past the scenario's 10 ticks"), "{failed:?}");
    assert!(failed[1].1[0].contains("comes before tick 5"), "{failed:?}");
}

#[test]
fn events_are_checked_by_name_outcome_and_time() {
    let failed = problems(
        r#"[
            Event(name: "bounce", by_tick: 3),
            Event(name: "bounce", outcome: "sideways"),
            NoEvent(name: "bounce"),
        ]"#,
    );
    assert_eq!(failed.len(), 3, "{failed:?}");
    assert!(failed.iter().all(|(tick, _)| *tick == 10));
}

fn outcomes(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(name, outcome)| ((*name).to_owned(), (*outcome).to_owned())).collect()
}

#[test]
fn outcomes_survive_a_round_trip_under_their_notes() {
    let kept = outcomes(&[("a.ron", "rest: yes"), ("~b.ron", "up")]);
    let text = write_outcomes(&["How each drop ends."], &kept);
    assert_eq!(text, "# How each drop ends.\na.ron: rest: yes\n~b.ron: up\n");
    assert_eq!(read_outcomes(&text), kept);
}

#[test]
fn changed_outcomes_are_told_apart_and_blessed() {
    let kept = outcomes(&[("a.ron", "up"), ("~b.ron", "up"), ("gone.ron", "up")]);
    let played = outcomes(&[("a.ron", "rest"), ("b.ron", "rest"), ("new.ron", "up")]);
    let (changes, loose) = outcome_changes(&kept, &played);
    assert_eq!(changes, ["a.ron: up\n  -> rest", "new.ron: (not kept yet)\n  -> up"]);
    assert_eq!(loose, ["b.ron: up\n  -> rest"]);

    let whole = outcomes(&[("a.ron", "rest"), ("~b.ron", "rest"), ("new.ron", "up")]);
    assert_eq!(bless(&kept, &played, true), whole);
    assert!(bless(&kept, &played, false).contains_key("gone.ron"));
}
