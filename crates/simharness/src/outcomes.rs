//! Kept outcomes: one line per scenario saying how it ended, in a text file
//! next to the scenarios.

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Where each scenario's outcome is kept, next to the scenarios.
pub const OUTCOMES_FILE: &str = "outcomes.txt";

/// Reads an outcomes file: `name.ron: outcome` a line; `#` lines are notes.
/// A name marked `~` (`~name.ron: ...`) is kept under that marked name.
pub fn read_outcomes(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.split_once(": "))
        .map(|(name, outcome)| (name.trim().to_owned(), outcome.trim().to_owned()))
        .collect()
}

/// Marks a kept outcome as machine-sensitive: shown, never enforced. Long,
/// chaotic fights can end differently on another CPU, because the system's
/// `sin`, `cos`, `exp` and friends may differ there in the last bit.
pub const LOOSE: &str = "~";

/// Writes an outcomes file from `name -> outcome`, sorted by name, under
/// `notes` (a `#` comment line each).
pub fn write_outcomes(notes: &[&str], outcomes: &BTreeMap<String, String>) -> String {
    let mut text = String::new();
    for note in notes {
        let _ = writeln!(text, "# {note}");
    }
    for (name, outcome) in outcomes {
        let _ = writeln!(text, "{name}: {outcome}");
    }
    text
}

/// The kept outcome of `name`, and whether it is marked [`LOOSE`].
fn kept_outcome<'a>(kept: &'a BTreeMap<String, String>, name: &str) -> Option<(&'a String, bool)> {
    kept.get(name)
        .map(|outcome| (outcome, false))
        .or_else(|| kept.get(&format!("{LOOSE}{name}")).map(|outcome| (outcome, true)))
}

/// The differences between the kept outcomes and the ones just played, one
/// line each (`name: kept -> now`), for the names in `played` only: those
/// that count, then those of scenarios marked [`LOOSE`].
pub fn outcome_changes(
    kept: &BTreeMap<String, String>,
    played: &BTreeMap<String, String>,
) -> (Vec<String>, Vec<String>) {
    let (mut changes, mut loose) = (Vec::new(), Vec::new());
    for (name, now) in played {
        match kept_outcome(kept, name) {
            Some((before, _)) if before == now => {}
            Some((before, is_loose)) => {
                let line = format!("{name}: {before}\n  -> {now}");
                if is_loose { loose.push(line) } else { changes.push(line) }
            }
            None => changes.push(format!("{name}: (not kept yet)\n  -> {now}")),
        }
    }
    (changes, loose)
}

/// `kept` with the outcomes just `played` written in, keeping `~` marks.
/// With `whole` (a whole directory was played), scenarios that are gone go.
pub fn bless(
    kept: &BTreeMap<String, String>,
    played: &BTreeMap<String, String>,
    whole: bool,
) -> BTreeMap<String, String> {
    let mut merged = kept.clone();
    for (name, now) in played {
        let key = match kept_outcome(kept, name) {
            Some((_, true)) => format!("{LOOSE}{name}"),
            _ => name.clone(),
        };
        merged.insert(key, now.clone());
    }
    if whole {
        merged.retain(|name, _| played.contains_key(name.trim_start_matches(LOOSE)));
    }
    merged
}
