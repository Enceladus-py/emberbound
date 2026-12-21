//! `stats <file>...`: the totals of a day's play stats, as Markdown.
//!
//! Reads the batches the stats receiver kept (`tools/stats-worker/`), one
//! JSON document a line, as its `/v1/day` export gives them (`-` or no file
//! reads standard input), and prints the numbers that tune the game, for
//! each game version.

// Presentation only: its maths never feeds a run, so the platform's float functions are fine here (#410).
#![allow(clippy::disallowed_methods)]

use std::io::Read as _;

fn main() {
    let mut paths: Vec<String> = std::env::args().skip(1).collect();
    if paths.is_empty() {
        paths.push("-".into());
    }
    let mut text = String::new();
    for path in &paths {
        let read = if path == "-" {
            std::io::stdin().read_to_string(&mut text).map(|_| ())
        } else {
            std::fs::read_to_string(path).map(|file| text.push_str(&file))
        };
        if let Err(error) = read {
            eprintln!("stats: {path}: {error}");
            std::process::exit(1);
        }
        text.push('\n');
    }
    let totals = emberbound_stats::Totals::from_lines(&text);
    print!("{}", totals.report());
}
