//! `sim`: plays a script of commands headless, as fast as the CPU allows,
//! and prints what happened as JSON lines (see `emberbound::sim`).
//!
//! ```text
//! cargo run --release --bin sim -- <script.ron> [--seed N] [--ticks N] [--dump every:N]
//! ```
//!
//! The script is a RON list of commands (`-` reads it from stdin). The run
//! starts from `--seed` (0 by default) before the script's first command.

use std::process::ExitCode;
use std::time::Instant;

use emberbound::sim::{self, Options};
use emberbound_domain::command;

const USAGE: &str = "usage: sim <script.ron | -> [--seed N] [--ticks N] [--dump every:N]";

#[derive(Debug)]
struct Args {
    script: String,
    options: Options,
}

fn parse(args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut script = None;
    let mut options = Options { seed: 0, ticks: None, dump_every: None };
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
            "--data" => return Err("--data: tuning data files arrive with #95".into()),
            "-h" | "--help" => return Err(USAGE.into()),
            flag if flag.starts_with("--") => return Err(format!("unknown option {flag}")),
            path if script.is_none() => script = Some(path.to_owned()),
            extra => return Err(format!("unexpected argument {extra}")),
        }
    }
    Ok(Args { script: script.ok_or(USAGE)?, options })
}

fn read_script(path: &str) -> Result<String, String> {
    if path == "-" {
        std::io::read_to_string(std::io::stdin()).map_err(|error| format!("stdin: {error}"))
    } else {
        std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))
    }
}

fn main() -> ExitCode {
    let args = match parse(std::env::args().skip(1)) {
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
        let parsed = args("walk.ron --seed 9 --ticks 36000 --dump every:600").unwrap();
        assert_eq!(parsed.script, "walk.ron");
        assert_eq!(parsed.options, Options { seed: 9, ticks: Some(36000), dump_every: Some(600) });
        assert_eq!(args("-").unwrap().options, Options { seed: 0, ticks: None, dump_every: None });
    }

    #[test]
    fn bad_options_are_explained() {
        assert!(args("").is_err(), "a script is needed");
        assert!(args("a.ron --seed x").unwrap_err().contains("--seed"));
        assert!(args("a.ron --dump 5").unwrap_err().contains("every:N"));
        assert!(args("a.ron --data tuning").unwrap_err().contains("#95"));
        assert!(args("a.ron b.ron").is_err());
    }
}
