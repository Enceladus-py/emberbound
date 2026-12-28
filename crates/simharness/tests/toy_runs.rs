//! Many runs of a tiny game (roll a die until a six) summed up as a report.

use std::sync::atomic::{AtomicUsize, Ordering};

use simharness::{Spread, grouped, percentile, play_all, table_head, table_row, versus};

/// Rolls until a `target`, seeded: how many rolls it took.
fn rolls(seed: u64, target: u64) -> u32 {
    let mut state = seed;
    for roll in 1.. {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        if (state >> 33) % 6 < target {
            return roll;
        }
    }
    unreachable!()
}

#[test]
fn results_come_in_job_order_at_any_thread_count() {
    let jobs: Vec<u64> = (0..200).collect();
    let one = play_all(&jobs, 1, |&seed| (seed, rolls(seed, 1)));
    assert!(one.iter().map(|(seed, _)| *seed).eq(0..200));
    for threads in [0, 3, 500] {
        assert_eq!(play_all(&jobs, threads, |&seed| (seed, rolls(seed, 1))), one);
    }
    assert_eq!(play_all(&[] as &[u64], 4, |&seed| seed), []);
}

#[test]
fn every_job_is_played_once() {
    let played = AtomicUsize::new(0);
    play_all(&[(); 64], 8, |()| played.fetch_add(1, Ordering::Relaxed));
    assert_eq!(played.into_inner(), 64);
}

#[test]
fn a_report_compares_with_its_baseline() {
    let jobs: Vec<(&str, u64)> =
        ["six", "five or six"].into_iter().flat_map(|bot| (1..=50).map(move |seed| (bot, seed))).collect();
    let runs = play_all(&jobs, 4, |&(bot, seed)| (bot, rolls(seed, if bot == "six" { 1 } else { 2 })));
    let medians: Vec<(&str, f32)> = grouped(&runs, |run| run.0)
        .into_iter()
        .map(|(bot, runs)| {
            let mut rolls: Vec<u32> = runs.iter().map(|run| run.1).collect();
            rolls.sort_unstable();
            (bot, percentile(&rolls, 50) as f32)
        })
        .collect();
    assert_eq!(medians.iter().map(|(bot, _)| *bot).collect::<Vec<_>>(), ["six", "five or six"]);
    assert!(medians[0].1 > medians[1].1, "{medians:?}");

    let mut report = table_head(&["bot", "rolls p50", ""]);
    report += &table_row(&["six".to_owned(), versus(4.0, Some(2.5), 1), String::new()]);
    report += &table_row(&["none".to_owned(), versus(4.0, None, 0), "#".to_owned()]);
    assert_eq!(report, "| bot | rolls p50 | |\n|---|---|---|\n| six | 4.0 (+1.5) | |\n| none | 4 | # |\n");
}

#[test]
fn percentiles_are_by_nearest_rank() {
    let values: Vec<u32> = (1..=10).collect();
    assert_eq!([0, 10, 50, 90, 100].map(|p| percentile(&values, p)), [1, 1, 5, 9, 10]);
    let spread = Spread::of(&[3.0, 1.0, 2.0]);
    assert_eq!((spread.p50, spread.worst, spread.mean), (2.0, 3.0, 2.0));
    assert_eq!(Spread::of(&[]).worst, 0.0);
}
