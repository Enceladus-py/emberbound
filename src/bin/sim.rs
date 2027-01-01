//! `sim`: plays a script of commands headless, as fast as the CPU allows,
//! and prints what happened as JSON lines (see `emberbound::sim`).
//!
//! ```text
//! cargo run --release --bin sim -- <script.ron> [--seed N] [--ticks N] [--dump every:N] [--data DIR]
//! cargo run --release --bin sim -- --check [--data DIR] [--bless] [--verbose] [scenarios/ | file.ron ...]
//! cargo run --release --bin sim -- --replay <replay.ron> [--until STEP]
//! cargo run --release --bin sim -- balance [--bots kite,aggressive] [--boons first|priority:a,b] [--runs N]
//!     [--loadouts all|hero:weapon[:dragon],...] [--realms all|realm,...]
//!     [--gear common|rare|epic|legendary|item,...] [--seeds N..]
//!     [--minutes M] [--undying] [--trial N] [--data DIR] [--baseline DIR] [--csv FILE] [--journal FILE] [--threads N]
//! ```
//!
//! `balance` lets bots (`emberbound::balance`) play `--runs` seeded runs each,
//! in parallel, and prints a Markdown report: clear rate, run length and
//! level percentiles, deaths by minute, and pick and win rates per boon.
//! `--loadouts` plays each bot with each listed hero, weapon and dragon
//! friend (`all`: every hero and weapon the tuning lists) and reports each
//! loadout on its own row; without it the default loadout is played.
//! `--realms` plays each bot and loadout in each listed realm (by slug:
//! `emberwood`, `frostfang`, `sunscar`, `marsh`, `caldera`; `all`: every
//! realm the tuning lists, in order), gives each its own row (`@frostfang`),
//! adds a realm-by-realm table (clear rate, runs lost, median length, level
//! and kills, bosses reached and slain of the chain, and each bot's clear
//! rate and bosses slain) and `realm` and `bosses_reached` columns to the
//! CSV; without it the first realm is played and the output is as before.
//! `--gear` has every run wear the listed items (by slug, one a slot), or
//! the set of one rarity the tuning lists (`legendary`: every Legendary).
//! `--forge blade|hearth|ember|node,...` starts every run with that Forge
//! build (a whole branch by its name, or nodes by slug), so builds compare.
//! `--baseline DIR` plays the same runs on the tuning files in `DIR` too and
//! shows the change from them; `--csv` writes one line per run,
//! `--trial N` plays every run at that Ember Trial. `--undying` heals the bots every step, to time fights rather than deaths;
//! `--journal` what each was like (see `emberbound::journal`).
//!
//! The script may also be a scenario file (`scenarios/*.ron`): its commands
//! are played from its seed for its ticks (`--seed`/`--ticks` still win; the
//! ticks count from the first frame, the start-up frames included), its
//! loadout and expectations are not used. The last lines report the cost of each
//! gameplay step in microseconds (`{"tick_time":{"p50":...}}`), and with
//! `--per-set` the share of each `GameSet` (timed by extra systems, which can
//! make the run play out slightly differently: its hash may differ). `sim --profile <file> [--per-set]`
//! prints only that, as a Markdown table (CI shows it for
//! `scenarios/stress.ron` on every PR).
//!
//! `--replay` plays a replay saved by the game (`replays/`) and checks it
//! ends in the state the game recorded; with `--until` it stops after that
//! gameplay step and dumps the state there. Either way it exits with 1 if
//! the replay cannot be played or does not match.
//!
//! `--check` plays scenarios (`emberbound_domain::scenario`) and checks their
//! expectations instead, and compares how each ended with the outcomes kept
//! in `scenarios/outcomes.txt` (`--bless` rewrites them). It prints only
//! failures and changed outcomes (`--verbose` lists every scenario) and
//! exits with 1 if any fails or changed; `--data DIR` plays edited tuning.
//!
//! The script is a RON list of commands (`-` reads it from stdin). The run
//! starts from `--seed` (0 by default) before the script's first command.
//! `--data DIR` plays with the tuning files found in `DIR` (`bestiary.ron`,
//! `director.ron`, `progression.ron`) instead of the shipped ones in
//! `assets/data/`, so a value can be tried without a rebuild.

use std::process::ExitCode;
use std::time::Instant;

use emberbound::balance::{self, Bot, Pick, Plan};
use emberbound::sim::{self, Options};
use emberbound_domain::bot::{BoonPolicy, Policy};
use emberbound_domain::command;
use emberbound_domain::gear::{GearId, Rarity};
use emberbound_domain::profile::RealmId;
use emberbound_domain::replay::Replay;
use emberbound_domain::scenario::Scenario;
use emberbound_domain::tuning::Tables;

const USAGE: &str = "usage: sim <script.ron | scenario.ron | -> [--seed N] [--ticks N] [--dump every:N] [--data DIR] [--per-set]\n       sim --profile <script.ron | scenario.ron> [--per-set] [...]\n       sim --check [--data DIR] [--bless] [--verbose] [scenarios/ | scenario.ron ...]\n       sim --replay <replay.ron> [--until STEP]\n       sim balance [--bots kite,aggressive] [--boons first|priority:a,b] [--runs N] [--loadouts all|hero:weapon[:dragon],...] [--realms all|realm,...] [--gear legendary|item,...] [--forge blade|node,...] [--seeds N..] [--minutes M] [--undying] [--trial N] [--data DIR] [--baseline DIR] [--csv FILE] [--journal FILE] [--threads N]";

#[derive(Debug)]
struct Args {
    script: String,
    /// A directory of tuning files (`bestiary.ron`, ...) to use instead of the shipped ones.
    data: Option<String>,
    options: Options,
    /// Time each `GameSet` of every step too.
    per_set: bool,
    seed_given: bool,
    ticks_given: bool,
}

fn parse(args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut script = None;
    let mut data = None;
    let mut options = Options { seed: 0, ticks: None, dump_every: None, tuning: None };
    let (mut per_set, mut seed_given, mut ticks_given) = (false, false, false);
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or(format!("{name} needs a value"));
        match arg.as_str() {
            "--seed" => {
                options.seed = value("--seed")?.parse().map_err(|_| "--seed takes a whole number")?;
                seed_given = true;
            }
            "--ticks" => {
                options.ticks = Some(value("--ticks")?.parse().map_err(|_| "--ticks takes a whole number")?);
                ticks_given = true;
            }
            "--per-set" => per_set = true,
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
    Ok(Args { script: script.ok_or(USAGE)?, data, options, per_set, seed_given, ticks_given })
}

/// The tuning tables in `dir` (see [`emberbound::data_dir::read_tables`]).
fn read_data(dir: &str) -> Result<Tables, String> {
    emberbound::data_dir::read_tables(std::path::Path::new(dir)).map_err(|error| format!("--data {error}"))
}

/// The commands in `text`: a command list, or a scenario's commands (its
/// seed and ticks apply unless `--seed` or `--ticks` were given).
fn script_or_scenario(text: &str, args: &mut Args) -> Result<Vec<command::Command>, String> {
    let script_error = match command::from_ron(text) {
        Ok(script) => return Ok(script),
        Err(error) => error,
    };
    match Scenario::from_ron(text) {
        Ok(scenario) => {
            if !args.seed_given {
                args.options.seed = scenario.seed;
            }
            if !args.ticks_given {
                args.options.ticks = Some(scenario.ticks);
            }
            Ok(scenario.commands)
        }
        // A scenario is a `(...)` tuple, a script a `[...]` list: report
        // the error of what the file looks like.
        Err(error) if text.trim_start().starts_with('(') => Err(format!("{}: {error}", args.script)),
        Err(_) => Err(format!("{}: {script_error}", args.script)),
    }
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

/// `sim --check [--data DIR] [--bless] [--verbose] [paths]`: plays every
/// scenario and prints only what needs a look: failed expectations, and
/// outcomes that differ from `scenarios/outcomes.txt` (the black-box diff).
/// `--data DIR` plays with edited tuning files, no rebuild needed;
/// `--bless` writes the outcomes just played into the file.
fn check(args: &[String]) -> ExitCode {
    let (mut data, mut bless, mut verbose, mut paths) = (None, false, false, Vec::new());
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--data" => match args.next() {
                Some(dir) => data = Some(dir.clone()),
                None => {
                    eprintln!("--data takes a directory");
                    return ExitCode::from(2);
                }
            },
            "--bless" => bless = true,
            "--verbose" => verbose = true,
            _ => paths.push(arg.clone()),
        }
    }
    if bless && data.is_some() {
        eprintln!("--bless keeps the shipped tuning's outcomes; leave out --data");
        return ExitCode::from(2);
    }
    let tuning = match &data {
        Some(dir) => match emberbound::data_dir::read_tables(std::path::Path::new(dir)) {
            Ok(tables) => Some(tables),
            Err(error) => {
                eprintln!("--data {error}");
                return ExitCode::from(2);
            }
        },
        None => None,
    };
    let files = match scenario_files(&paths) {
        Ok(files) => files,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    let started_all = Instant::now();
    let mut failed = 0;
    // Outcomes are kept per directory, in its `outcomes.txt`.
    let mut played: std::collections::BTreeMap<
        std::path::PathBuf,
        std::collections::BTreeMap<String, String>,
    > = std::collections::BTreeMap::new();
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
        let run = sim::play_scenario(&scenario, tuning.as_ref());
        let seconds = started.elapsed().as_secs_f64();
        if run.failures.is_empty() {
            if verbose {
                println!("ok   {name} ({} ticks, {seconds:.2} s) {}", scenario.ticks, run.outcome);
            }
        } else {
            failed += 1;
            println!("FAIL {name}");
            for failure in run.failures {
                println!("{failure}");
            }
        }
        if let (Some(dir), Some(file_name)) = (file.parent(), file.file_name()) {
            played
                .entry(dir.join(sim::OUTCOMES_FILE))
                .or_default()
                .insert(file_name.to_string_lossy().into_owned(), run.outcome);
        }
    }
    let (mut changed, mut drift) = (0, 0);
    for (outcomes, here) in &played {
        // A directory with no outcomes file (scratch copies) is not compared.
        let Ok(text) = std::fs::read_to_string(outcomes)
            .or_else(|error| if bless { Ok(String::new()) } else { Err(error) })
        else {
            continue;
        };
        let kept = sim::read_outcomes(&text);
        let (changes, machine) = sim::outcome_changes(&kept, here);
        drift += machine.len();
        if verbose {
            for line in &machine {
                println!("DRIFT {line}");
            }
        }
        if bless {
            // Checking a whole directory also drops scenarios that are gone.
            let whole = paths.is_empty()
                || paths.iter().any(|path| std::path::Path::new(path).join(sim::OUTCOMES_FILE) == *outcomes);
            let merged = sim::bless(&kept, here, whole);
            if let Err(error) = std::fs::write(outcomes, sim::write_outcomes(&merged)) {
                eprintln!("{}: {error}", outcomes.display());
                return ExitCode::from(2);
            }
            if !changes.is_empty() {
                println!("blessed {} changed outcome(s) in {}", changes.len(), outcomes.display());
            }
            changed += changes.len();
        } else {
            // Twenty are enough to see a pattern; `--verbose` shows them all.
            let shown = if verbose { changes.len() } else { changes.len().min(20) };
            for change in &changes[..shown] {
                println!("CHANGED {change}");
            }
            if shown < changes.len() {
                println!("... and {} more changed (--verbose lists them all)", changes.len() - shown);
            }
            changed += changes.len();
        }
    }
    println!(
        "{} scenario(s), {failed} failed, {changed} outcome(s) changed{}{} ({:.1} s)",
        files.len(),
        if bless { " and blessed" } else { "" },
        if data.is_some() { " with --data" } else { "" },
        started_all.elapsed().as_secs_f64()
    );
    if drift > 0 {
        println!("{drift} machine-sensitive (~) outcome(s) differ here, not counted (--verbose shows them)");
    }
    if changed > 0 && !bless {
        println!("outcomes differ from the kept outcomes.txt: if meant, rerun with --bless and commit it");
    }
    if failed == 0 && (changed == 0 || bless) { ExitCode::SUCCESS } else { ExitCode::from(1) }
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

/// What `sim balance` was asked for.
#[derive(Debug)]
struct BalanceArgs {
    plan: Plan,
    /// `--loadouts all`: every hero and weapon the `--data` tuning lists.
    all_loadouts: bool,
    /// `--realms all`: every realm the `--data` tuning lists.
    all_realms: bool,
    /// `--gear <rarity>`: wear every item of that rarity the `--data` tuning lists.
    gear_rarity: Option<Rarity>,
    data: Option<String>,
    baseline: Option<String>,
    csv: Option<String>,
    journal: Option<String>,
}

fn parse_balance(args: &[String]) -> Result<BalanceArgs, String> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut plan = Plan {
        bots: Vec::new(),
        picks: Vec::new(),
        realms: Vec::new(),
        gear: Vec::new(),
        forge: Vec::new(),
        runs: 50,
        first_seed: 1,
        max_ticks: 20 * 60 * 60,
        threads,
        undying: false,
        trial: 0,
    };
    let mut all_loadouts = false;
    let mut all_realms = false;
    let mut gear_rarity = None;
    let (mut policies, mut boons) = (vec![Policy::Kite, Policy::Aggressive], BoonPolicy::First);
    let (mut data, mut baseline, mut csv, mut journal) = (None, None, None, None);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().cloned().ok_or(format!("{name} needs a value"));
        let whole = |name: &str, text: String| {
            text.parse::<u64>().map_err(|_| format!("{name} takes a whole number"))
        };
        match arg.as_str() {
            "--bots" => {
                policies = value("--bots")?
                    .split(',')
                    .map(|slug| {
                        Policy::from_slug(slug.trim())
                            .ok_or(format!("unknown bot {slug:?}: idle, kite, aggressive, hunt or duel"))
                    })
                    .collect::<Result<_, _>>()?
            }
            "--boons" => boons = BoonPolicy::parse(&value("--boons")?)?,
            "--loadouts" => {
                let list = value("--loadouts")?;
                all_loadouts = list.trim() == "all";
                plan.picks.clear();
                if !all_loadouts {
                    for pick in list.split(',').map(Pick::parse) {
                        let pick = pick?;
                        if !plan.picks.contains(&pick) {
                            plan.picks.push(pick);
                        }
                    }
                }
            }
            "--realms" => {
                let list = value("--realms")?;
                all_realms = list.trim() == "all";
                plan.realms.clear();
                if !all_realms {
                    for slug in list.split(',') {
                        let realm = RealmId::from_slug(slug).ok_or_else(|| {
                            let known: Vec<&str> = RealmId::ALL.iter().map(|realm| realm.slug()).collect();
                            format!("unknown realm {:?}: all, or some of {}", slug.trim(), known.join(", "))
                        })?;
                        if !plan.realms.contains(&realm) {
                            plan.realms.push(realm);
                        }
                    }
                }
            }
            "--gear" => {
                let list = value("--gear")?;
                plan.gear.clear();
                gear_rarity = Rarity::ALL
                    .into_iter()
                    .find(|rarity| format!("{rarity:?}").eq_ignore_ascii_case(list.trim()));
                if gear_rarity.is_none() {
                    for slug in list.split(',') {
                        let item = GearId::from_slug(slug).ok_or(format!("unknown gear {slug:?}"))?;
                        if let Some(worn) = plan.gear.iter().find(|worn| worn.slot() == item.slot()) {
                            return Err(format!("--gear wears one item a slot: {slug} and {}", worn.slug()));
                        }
                        plan.gear.push(item);
                    }
                }
            }
            "--forge" => {
                // A branch's name takes the whole branch; else node slugs.
                use emberbound_domain::forge::{Branch, ForgeNode};
                let list = value("--forge")?;
                plan.forge.clear();
                for word in list.split(',').map(str::trim) {
                    let branch = match word {
                        "blade" => Some(Branch::Blade),
                        "hearth" => Some(Branch::Hearth),
                        "ember" => Some(Branch::Ember),
                        _ => None,
                    };
                    match branch {
                        Some(branch) => {
                            plan.forge.extend(ForgeNode::ALL.iter().filter(|node| node.branch() == branch))
                        }
                        None => plan
                            .forge
                            .push(ForgeNode::from_slug(word).ok_or(format!("unknown Forge node {word:?}"))?),
                    }
                }
            }
            "--runs" => plan.runs = whole("--runs", value("--runs")?)?,
            "--seeds" => {
                // `N..` starts at N; `N..M` also sets the runs to M - N.
                let seeds = value("--seeds")?;
                let (from, to) = seeds.split_once("..").unwrap_or((&seeds, ""));
                plan.first_seed = whole("--seeds", from.to_owned())?;
                if !to.is_empty() {
                    let to = whole("--seeds", to.to_owned())?;
                    plan.runs = to
                        .checked_sub(plan.first_seed)
                        .filter(|runs| *runs > 0)
                        .ok_or("--seeds N..M needs M above N")?;
                }
            }
            "--minutes" => plan.max_ticks = whole("--minutes", value("--minutes")?)?.saturating_mul(60 * 60),
            "--undying" => plan.undying = true,
            "--trial" => {
                plan.trial =
                    whole("--trial", value("--trial")?)?.try_into().map_err(|_| "--trial is too large")?
            }
            "--threads" => plan.threads = whole("--threads", value("--threads")?)?.max(1) as usize,
            "--data" => data = Some(value("--data")?),
            "--baseline" => baseline = Some(value("--baseline")?),
            "--csv" => csv = Some(value("--csv")?),
            "--journal" => journal = Some(value("--journal")?),
            other => return Err(format!("unknown balance option {other}\n{USAGE}")),
        }
    }
    for policy in policies {
        let bot = Bot { policy, boons: boons.clone() };
        if !plan.bots.contains(&bot) {
            plan.bots.push(bot);
        }
    }
    Ok(BalanceArgs { plan, all_loadouts, all_realms, gear_rarity, data, baseline, csv, journal })
}

/// `sim balance`: bots play seeded runs and the results are reported.
fn balance(args: &[String]) -> ExitCode {
    let args = match parse_balance(args) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    let tables = |dir: &Option<String>, flag: &str| match dir {
        Some(dir) => emberbound::data_dir::read_tables(std::path::Path::new(dir))
            .map_err(|error| format!("{flag} {error}")),
        None => Ok(Tables::shipped()),
    };
    let (data, baseline) = match (
        tables(&args.data, "--data"),
        args.baseline.as_ref().map(|_| tables(&args.baseline, "--baseline")),
    ) {
        (Ok(data), None) => (data, None),
        (Ok(data), Some(Ok(baseline))) => (data, Some(baseline)),
        (Err(message), _) | (_, Some(Err(message))) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    let mut args = args;
    if args.all_loadouts {
        args.plan.picks = Pick::all(&data);
    }
    if args.all_realms {
        args.plan.realms = data.realms.realms.keys().copied().collect();
    }
    if let Some(rarity) = args.gear_rarity {
        // At most one item a slot: the first of that rarity in each.
        let mut worn = emberbound_domain::gear::Equipped::default();
        for &item in GearId::ALL.iter().rev().filter(|&&item| data.gear.rarity(item) == rarity) {
            worn.wear(item);
        }
        args.plan.gear = worn.items().collect();
    }
    if !args.plan.gear.is_empty() {
        let names: Vec<&str> = args.plan.gear.iter().map(|item| item.slug()).collect();
        eprintln!("every run wears {}", names.join(", "));
    }
    let unlisted =
        args.plan.picks.iter().find_map(|pick| {
            std::iter::once(&data).chain(&baseline).find_map(|tables| pick.unlisted_in(tables))
        });
    if let Some(message) = unlisted {
        eprintln!("{message}");
        return ExitCode::from(2);
    }
    // A realm the tuning doesn't list plays Emberwood: the report would be
    // Emberwood's under another name.
    let unlisted = args.plan.realms.iter().find(|realm| {
        std::iter::once(&data).chain(&baseline).any(|tables| !tables.realms.realms.contains_key(realm))
    });
    if let Some(realm) = unlisted {
        eprintln!("realm {}: the tuning does not list it", realm.slug());
        return ExitCode::from(2);
    }
    let started = Instant::now();
    let runs = balance::play_all(&args.plan, &data);
    let base_runs = baseline.as_ref().map(|tables| balance::play_all(&args.plan, tables));
    let base = base_runs.as_deref().map(balance::summarize);
    print!("{}", balance::markdown(&balance::summarize(&runs), base.as_deref()));
    if !args.plan.realms.is_empty() {
        let base_realms = base_runs
            .as_deref()
            .zip(baseline.as_ref())
            .map(|(runs, tables)| balance::summarize_realms(runs, tables));
        print!(
            "{}",
            balance::realm_markdown(&balance::summarize_realms(&runs, &data), base_realms.as_deref())
        );
    }
    if let Some(path) = &args.csv
        && let Err(error) = std::fs::write(path, balance::csv(&runs))
    {
        eprintln!("{path}: {error}");
        return ExitCode::from(1);
    }
    if let Some(path) = &args.journal
        && let Err(error) = std::fs::write(path, emberbound::journal::csv(&runs))
    {
        eprintln!("{path}: {error}");
        return ExitCode::from(1);
    }
    let played = runs.len() * if base.is_some() { 2 } else { 1 };
    eprintln!("{played} runs in {:.1} s on {} threads", started.elapsed().as_secs_f64(), args.plan.threads);
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let profile = raw.first().is_some_and(|first| first == "--profile");
    let raw = if profile { raw[1..].to_vec() } else { raw };
    match raw.first().map(String::as_str) {
        Some("balance") => return balance(&raw[1..]),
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
    let script = match read_script(&args.script).and_then(|text| script_or_scenario(&text, &mut args)) {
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
    let (outcome, times) = sim::run_timed(&script, &args.options, args.per_set, &mut |line| {
        if !profile {
            println!("{line}");
        }
    });
    let seconds = started.elapsed().as_secs_f64();
    if profile {
        print!("{}", times.markdown(&args.script));
        println!(
            "\n{} ticks ({:.0} s of game time) in {seconds:.2} s: {:.0} ticks per second.",
            outcome.ticks,
            outcome.ticks as f64 / emberbound_core::FIXED_HZ,
            outcome.ticks as f64 / seconds.max(1e-9)
        );
        return ExitCode::SUCCESS;
    }
    println!("{}", times.to_json());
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
        assert!(args("a.ron --per-set").unwrap().per_set);
    }

    #[test]
    fn a_scenario_plays_as_a_script_from_its_seed_for_its_ticks() {
        let text =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/scenarios/stress.ron")).unwrap();
        let mut parsed = args("scenarios/stress.ron").unwrap();
        let script = script_or_scenario(&text, &mut parsed).unwrap();
        assert!(script.len() > 50);
        assert_eq!((parsed.options.seed, parsed.options.ticks), (1, Some(3600)));
        let mut parsed = args("scenarios/stress.ron --seed 4 --ticks 10").unwrap();
        script_or_scenario(&text, &mut parsed).unwrap();
        assert_eq!((parsed.options.seed, parsed.options.ticks), (4, Some(10)));
        assert!(script_or_scenario("[Oops]", &mut parsed).is_err());
    }

    #[test]
    fn bad_options_are_explained() {
        assert!(args("").is_err(), "a script is needed");
        assert!(args("a.ron --seed x").unwrap_err().contains("--seed"));
        assert!(args("a.ron --dump 5").unwrap_err().contains("every:N"));
        assert!(args("a.ron --data").unwrap_err().contains("--data"));
        assert!(args("a.ron b.ron").is_err());
    }

    #[test]
    fn balance_options_parse() {
        let words = |text: &str| text.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        let parsed = parse_balance(&words(
            "--bots idle,kite --boons priority:fervor --runs 200 --seeds 7.. --minutes 5 --threads 2 --baseline old --csv runs.csv",
        ))
        .unwrap();
        assert_eq!(parsed.plan.bots.len(), 2);
        assert_eq!(parsed.plan.bots[1].label(), "kite/priority:fervor");
        assert_eq!((parsed.plan.runs, parsed.plan.first_seed, parsed.plan.max_ticks), (200, 7, 5 * 3600));
        assert_eq!(parsed.plan.threads, 2);
        assert_eq!((parsed.baseline.as_deref(), parsed.csv.as_deref()), (Some("old"), Some("runs.csv")));
        let defaults = parse_balance(&[]).unwrap();
        assert_eq!(
            defaults.plan.bots.iter().map(Bot::label).collect::<Vec<_>>(),
            ["kite/first", "aggressive/first"]
        );
        assert!(parse_balance(&words("--bots sleepy")).unwrap_err().contains("sleepy"));
        let range = parse_balance(&words("--seeds 10..60 --bots kite,kite")).unwrap();
        assert_eq!((range.plan.first_seed, range.plan.runs, range.plan.bots.len()), (10, 50, 1));
        assert!(parse_balance(&words("--seeds 5..5")).is_err());
        assert!(parse_balance(&words("--runs")).unwrap_err().contains("needs a value"));
    }

    #[test]
    fn balance_loadouts_parse() {
        let words = |text: &str| text.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        let defaults = parse_balance(&[]).unwrap();
        assert!(defaults.plan.picks.is_empty() && !defaults.all_loadouts);
        let listed =
            parse_balance(&words("--loadouts warrior:spear,ranger:glaive:rime,warrior:spear")).unwrap();
        let labels: Vec<String> = listed.plan.picks.iter().map(Pick::label).collect();
        assert_eq!(labels, ["warrior:spear", "ranger:glaive:rime"]);
        let all = parse_balance(&words("--loadouts all")).unwrap();
        assert!(all.all_loadouts && all.plan.picks.is_empty());
        assert!(parse_balance(&words("--loadouts wizard:spear")).unwrap_err().contains("wizard"));
        assert!(
            parse_balance(&words("--loadouts warrior:longbow")).unwrap_err().contains("not a warrior weapon")
        );
        assert!(parse_balance(&words("--loadouts")).unwrap_err().contains("needs a value"));
    }

    #[test]
    fn balance_realms_parse() {
        let words = |text: &str| text.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        let defaults = parse_balance(&[]).unwrap();
        assert!(defaults.plan.realms.is_empty() && !defaults.all_realms);
        let listed = parse_balance(&words("--realms caldera,emberwood,caldera, --runs 3")).unwrap_err();
        assert!(listed.contains("unknown realm \"\""), "{listed}");
        let listed = parse_balance(&words("--realms caldera,emberwood,caldera,marsh")).unwrap();
        assert_eq!(listed.plan.realms, [RealmId::Caldera, RealmId::Emberwood, RealmId::Marsh]);
        assert!(!listed.all_realms);
        let all = parse_balance(&words("--realms all --loadouts all")).unwrap();
        assert!(all.all_realms && all.all_loadouts && all.plan.realms.is_empty());
        let again = parse_balance(&words("--realms all --realms frostfang")).unwrap();
        assert!(!again.all_realms && again.plan.realms == [RealmId::Frostfang]);
        let unknown = parse_balance(&words("--realms frostfang,kumsar")).unwrap_err();
        assert!(unknown.contains("kumsar") && unknown.contains("sunscar"), "{unknown}");
        assert!(parse_balance(&words("--realms")).unwrap_err().contains("needs a value"));
    }

    #[test]
    fn balance_gear_parses() {
        let words = |text: &str| text.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        let defaults = parse_balance(&[]).unwrap();
        assert!(defaults.plan.gear.is_empty() && defaults.gear_rarity.is_none());
        let listed = parse_balance(&words("--gear swift_boots,bone_charm")).unwrap();
        assert_eq!(listed.plan.gear, [GearId::SwiftBoots, GearId::BoneCharm]);
        let forge = parse_balance(&words("--forge hearth,blade_edge")).unwrap();
        assert_eq!(forge.plan.forge.len(), 10, "the Hearth branch and one Blade node");
        assert!(parse_balance(&words("--forge anvil")).unwrap_err().contains("anvil"));
        let set = parse_balance(&words("--gear legendary")).unwrap();
        assert_eq!((set.gear_rarity, set.plan.gear.len()), (Some(Rarity::Legendary), 0));
        assert!(parse_balance(&words("--gear mithril_ring")).unwrap_err().contains("mithril_ring"));
        assert!(
            parse_balance(&words("--gear swift_boots,leather_boots"))
                .unwrap_err()
                .contains("one item a slot")
        );
    }
}
