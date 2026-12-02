//! `sim`: plays a script of commands headless, as fast as the CPU allows,
//! and prints what happened as JSON lines (see `emberbound::sim`).
//!
//! ```text
//! cargo run --release --bin sim -- <script.ron> [--seed N] [--ticks N] [--dump every:N] [--data DIR]
//! cargo run --release --bin sim -- --check [scenarios/ | file.ron ...]
//! cargo run --release --bin sim -- --replay <replay.ron> [--until STEP]
//! ```
//!
//! `--replay` plays a replay saved by the game (`replays/`) and checks it
//! ends in the state the game recorded; with `--until` it stops after that
//! gameplay step and dumps the state there. Either way it exits with 1 if
//! the replay cannot be played or does not match.
//!
//! `--check` plays scenarios (`emberbound_domain::scenario`) and checks their
//! expectations instead; it exits with 1 if any fails.
//!
//! The script is a RON list of commands (`-` reads it from stdin). The run
//! starts from `--seed` (0 by default) before the script's first command.
//! `--data DIR` plays with the tuning files found in `DIR` (`bestiary.ron`,
//! `director.ron`, `progression.ron`) instead of the shipped ones in
//! `assets/data/`, so a value can be tried without a rebuild.

use std::process::ExitCode;
use std::time::Instant;

use emberbound::sim::{self, Options};
use emberbound_domain::command;
use emberbound_domain::replay::Replay;
use emberbound_domain::scenario::Scenario;
use emberbound_domain::tuning::{self, Tables};

const USAGE: &str = "usage: sim <script.ron | -> [--seed N] [--ticks N] [--dump every:N] [--data DIR]\n       sim --check [scenarios/ | scenario.ron ...]\n       sim --replay <replay.ron> [--until STEP]";

#[derive(Debug)]
struct Args {
    script: String,
    /// A directory of tuning files (`bestiary.ron`, ...) to use instead of the shipped ones.
    data: Option<String>,
    options: Options,
}

fn parse(args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut script = None;
    let mut data = None;
    let mut options = Options { seed: 0, ticks: None, dump_every: None, tuning: None };
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or(format!("{name} needs a value"));
        match arg.as_str() {
            "--seed" => options.seed = value("--seed")?.parse().map_err(|_| "--seed takes a whole number")?,
            "--ticks" => {
                options.ticks = Some(value("--ticks")?.parse().map_err(|_| "--ticks takes a whole number")?)
            }
            "--dump" => {
                let every = value("--dump")?;
                let every = every.strip_prefix("every:").ok_or("--dump takes every:N")?;
                options.dump_every = Some(every.parse().map_err(|_| "--dump every:N takes a whole number")?);
            }
            "--data" => data = Some(value("--data")?),
            "-h" | "--help" => return Err(USAGE.into()),
            flag if flag.starts_with("--") => return Err(format!("unknown option {flag}")),
            path if script.is_none() => script = Some(path.to_owned()),
            extra => return Err(format!("unexpected argument {extra}")),
        }
    }
    Ok(Args { script: script.ok_or(USAGE)?, data, options })
}

/// The tuning tables in `dir`: each file found there (`bestiary.ron`, ...)
/// replaces the shipped table, the others stay as shipped.
fn read_data(dir: &str) -> Result<Tables, String> {
    let dir = std::path::Path::new(dir);
    if !dir.is_dir() {
        return Err(format!("--data {}: not a directory", dir.display()));
    }
    let mut found = std::collections::HashMap::new();
    for file in tuning::FILES {
        let path = dir.join(file);
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                found.insert(file, text);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("--data {}: {error}", path.display())),
        }
    }
    if found.is_empty() {
        return Err(format!("--data {}: none of {} found", dir.display(), tuning::FILES.join(", ")));
    }
    Tables::with_files(|file| found.remove(file)).map_err(|error| format!("--data {}/{error}", dir.display()))
}

fn read_script(path: &str) -> Result<String, String> {
    if path == "-" {
        std::io::read_to_string(std::io::stdin()).map_err(|error| format!("stdin: {error}"))
    } else {
        std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))
    }
}

/// The scenario files named by `paths` (directories give their `.ron`
/// files, sorted); `scenarios/` if none.
fn scenario_files(paths: &[String]) -> Result<Vec<std::path::PathBuf>, String> {
    let paths = if paths.is_empty() { vec!["scenarios".to_owned()] } else { paths.to_vec() };
    let mut files = Vec::new();
    for path in paths {
        let path = std::path::PathBuf::from(path);
        if path.is_dir() {
            let entries = std::fs::read_dir(&path).map_err(|error| format!("{}: {error}", path.display()))?;
            let mut found: Vec<_> = entries
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .filter(|file| file.extension().is_some_and(|ext| ext == "ron"))
                .collect();
            found.sort();
            files.extend(found);
        } else {
            files.push(path);
        }
    }
    Ok(files)
}

/// `sim --check`: plays every scenario and reports each one.
fn check(paths: &[String]) -> ExitCode {
    let files = match scenario_files(paths) {
        Ok(files) => files,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    let mut failed = 0;
    for file in &files {
        let name = file.display();
        let scenario = match std::fs::read_to_string(file)
            .map_err(|error| error.to_string())
            .and_then(|text| Scenario::from_ron(&text).map_err(|error| error.to_string()))
        {
            Ok(scenario) => scenario,
            Err(error) => {
                println!("FAIL {name}: {error}");
                failed += 1;
                continue;
            }
        };
        let started = Instant::now();
        let failures = sim::run_scenario(&scenario);
        let seconds = started.elapsed().as_secs_f64();
        if failures.is_empty() {
            println!("ok   {name} ({} ticks, {seconds:.2} s)", scenario.ticks);
        } else {
            failed += 1;
            println!("FAIL {name}");
            for failure in failures {
                println!("{failure}");
            }
        }
    }
    println!("{} scenario(s), {failed} failed", files.len());
    if failed == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

/// `sim --replay`: plays a saved replay and compares the end state.
fn replay(args: &[String]) -> ExitCode {
    let (path, until) = match args {
        [path] => (path, None),
        [path, flag, step] if flag == "--until" => match step.parse::<u64>() {
            Ok(step) => (path, Some(step)),
            Err(_) => {
                eprintln!("--until takes a whole number of steps");
                return ExitCode::from(2);
            }
        },
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("{path}: {error}");
            return ExitCode::from(2);
        }
    };
    let recorded = match Replay::from_ron(&text, emberbound::GAME_VERSION) {
        Ok(replay) => replay,
        Err(error) => {
            eprintln!("{path}: {error}");
            return ExitCode::from(1);
        }
    };
    let to_play = until.map_or_else(|| recorded.clone(), |step| recorded.truncated(step));
    let started = Instant::now();
    let (hash, dump) = match sim::play_replay(&to_play) {
        Ok(end) => end,
        Err(error) => {
            eprintln!("{path}: {error}");
            return ExitCode::from(1);
        }
    };
    let hash = format!("{hash:016x}");
    println!("{{\"step\":{},\"dump\":{dump}}}", to_play.steps);
    let matches = to_play.hash.as_ref().map(|recorded| *recorded == hash);
    let recorded_hash = to_play.hash.as_ref().map_or("null".to_owned(), |hash| format!("\"{hash}\""));
    let matched = matches.map_or("null".to_owned(), |matched| matched.to_string());
    println!(
        "{{\"replay\":\"{path}\",\"steps\":{},\"hash\":\"{hash}\",\"recorded_hash\":{recorded_hash},\"match\":{matched},\"seconds\":{:.3}}}",
        to_play.steps,
        started.elapsed().as_secs_f64()
    );
    if matches == Some(false) {
        eprintln!("{path}: the replay ended in a different state than the game recorded");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    match raw.first().map(String::as_str) {
        Some("--check") => return check(&raw[1..]),
        Some("--replay") => return replay(&raw[1..]),
        _ => {}
    }
    let mut args = match parse(raw.into_iter()) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    let script = match read_script(&args.script)
        .and_then(|text| command::from_ron(&text).map_err(|error| format!("{}: {error}", args.script)))
    {
        Ok(script) => script,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };

    if let Some(dir) = &args.data {
        match read_data(dir) {
            Ok(tables) => args.options.tuning = Some(tables),
            Err(message) => {
                eprintln!("{message}");
                return ExitCode::from(2);
            }
        }
    }

    let started = Instant::now();
    let outcome = sim::run(&script, &args.options, &mut |line| println!("{line}"));
    let seconds = started.elapsed().as_secs_f64();
    println!(
        "{{\"hash\":\"{:016x}\",\"ticks\":{},\"game_seconds\":{:.3},\"seconds\":{seconds:.3},\"ticks_per_second\":{:.0}}}",
        outcome.hash,
        outcome.ticks,
        outcome.ticks as f64 / emberbound_core::FIXED_HZ,
        outcome.ticks as f64 / seconds.max(1e-9),
    );
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &str) -> Result<Args, String> {
        parse(line.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn options_are_read() {
        let parsed = args("walk.ron --seed 9 --ticks 36000 --dump every:600 --data tuning").unwrap();
        assert_eq!(parsed.script, "walk.ron");
        assert_eq!(parsed.data.as_deref(), Some("tuning"));
        let options = Options { seed: 9, ticks: Some(36000), dump_every: Some(600), tuning: None };
        assert_eq!(parsed.options, options);
        let defaults = Options { seed: 0, ticks: None, dump_every: None, tuning: None };
        assert_eq!(args("-").unwrap().options, defaults);
    }

    #[test]
    fn bad_options_are_explained() {
        assert!(args("").is_err(), "a script is needed");
        assert!(args("a.ron --seed x").unwrap_err().contains("--seed"));
        assert!(args("a.ron --dump 5").unwrap_err().contains("every:N"));
        assert!(args("a.ron --data").unwrap_err().contains("--data"));
        assert!(args("a.ron b.ron").is_err());
    }
}
