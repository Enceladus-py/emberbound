//! Many runs at once, and the numbers and tables that sum them up.

use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Plays every job on up to `threads` threads and returns the results in the
/// order of `jobs`, so a report is the same at any thread count (as long as
/// `play` depends on nothing but its job).
pub fn play_all<J: Sync, R: Send>(jobs: &[J], threads: usize, play: impl Fn(&J) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Option<R>>> = Mutex::new(jobs.iter().map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..threads.clamp(1, jobs.len().max(1)) {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(job) = jobs.get(index) else { break };
                    let result = play(job);
                    done.lock().expect("results lock")[index] = Some(result);
                }
            });
        }
    });
    done.into_inner().expect("results lock").into_iter().map(|run| run.expect("every job ran")).collect()
}

/// `items` by their `key`, the keys in the order they first appear.
pub fn grouped<T, K: PartialEq>(
    items: impl IntoIterator<Item = T>,
    key: impl Fn(&T) -> K,
) -> Vec<(K, Vec<T>)> {
    let mut groups: Vec<(K, Vec<T>)> = Vec::new();
    for item in items {
        let key = key(&item);
        match groups.iter_mut().find(|(other, _)| *other == key) {
            Some((_, group)) => group.push(item),
            None => groups.push((key, vec![item])),
        }
    }
    groups
}

/// The `p`-th percentile (`0..=100`) of sorted values, nearest rank. Panics
/// if there are none.
pub fn percentile<T: Copy>(sorted: &[T], p: usize) -> T {
    let rank = (p * sorted.len()).div_ceil(100).max(1);
    sorted[rank - 1]
}

/// A headline number, with the change from the baseline if there is one:
/// `12.5`, or `12.5 (+2.0)`.
pub fn versus(value: f32, baseline: Option<f32>, digits: usize) -> String {
    match baseline {
        Some(base) => format!("{value:.digits$} ({:+.digits$})", value - base),
        None => format!("{value:.digits$}"),
    }
}

/// The head of a Markdown table: its column names, and the rule below them.
pub fn table_head(columns: &[&str]) -> String {
    let mut head = table_row(columns);
    let _ = writeln!(head, "|{}", "---|".repeat(columns.len()));
    head
}

/// One line of a Markdown table.
pub fn table_row(cells: &[impl AsRef<str>]) -> String {
    let mut row = String::from("|");
    for cell in cells {
        let cell = cell.as_ref();
        let _ = if cell.is_empty() { write!(row, " |") } else { write!(row, " {cell} |") };
    }
    row.push('\n');
    row
}

/// Percentiles of a list of durations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spread {
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
    pub worst: f64,
    pub mean: f64,
}

impl Spread {
    /// Nearest-rank percentiles of `values` (all zero if there are none).
    pub fn of(values: &[f64]) -> Spread {
        if values.is_empty() {
            return Spread { p50: 0.0, p95: 0.0, p99: 0.0, worst: 0.0, mean: 0.0 };
        }
        let mut sorted = values.to_vec();
        sorted.sort_by(f64::total_cmp);
        Spread {
            p50: percentile(&sorted, 50),
            p95: percentile(&sorted, 95),
            p99: percentile(&sorted, 99),
            worst: sorted[sorted.len() - 1],
            mean: sorted.iter().sum::<f64>() / sorted.len() as f64,
        }
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"p50\":{:.1},\"p95\":{:.1},\"p99\":{:.1},\"worst\":{:.1},\"mean\":{:.1}}}",
            self.p50, self.p95, self.p99, self.worst, self.mean
        )
    }
}
