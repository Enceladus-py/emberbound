//! Balance runs: bots play many seeded runs headless (one app per thread)
//! and the results are summed up as a Markdown report and per-run CSV, so a
//! tuning change can be measured before and after (`sim balance`).
//!
//! A run is played by a [`Bot`]: a movement [`Policy`] and a [`BoonPolicy`].
//! Everything is deterministic: the same bots, seeds and tuning data give
//! the same report, whatever the number of threads.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::prelude::*;
use emberbound_core::{
    AnalyticsSink, BoonOffer, CommandQueue, Dragon, GameState, HeroState, Interpolated, Monster, Player,
    RunPhase, RunStats, Tuning,
};
use emberbound_domain::analytics::{GameEvent, RunOutcome, boon_slug};
use emberbound_domain::boons::Boon;
use emberbound_domain::bot::{BoonPolicy, Pilot, Policy, Sight};
use emberbound_domain::command::Command;
use emberbound_domain::tuning::Tables;

use crate::sim::Recorder;

/// One kind of player: how it moves and how it picks boons.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Bot {
    pub policy: Policy,
    pub boons: BoonPolicy,
}

impl Bot {
    /// `kite`, or `kite/first`, `kite/priority:fervor,keen_eye`.
    pub fn label(&self) -> String {
        format!("{}/{}", self.policy.slug(), self.boons.label())
    }
}

/// How one bot run went.
#[derive(Debug, Clone, PartialEq)]
pub struct BotRun {
    pub bot: Bot,
    pub seed: u64,
    /// `None` if the run was still going at the time limit.
    pub outcome: Option<RunOutcome>,
    /// Seconds of the run.
    pub seconds: f32,
    pub level: u32,
    pub kills: u32,
    pub dragons_slain: u32,
    /// The boons picked, in order.
    pub picks: Vec<Boon>,
}

/// Plays one run of `bot` from `seed` with `tables`, for at most
/// `max_ticks` gameplay steps.
pub fn play(bot: &Bot, seed: u64, tables: &Tables, max_ticks: u64) -> BotRun {
    let recorder = Recorder::default();
    let mut app = crate::headless_gameplay();
    app.insert_resource(AnalyticsSink(Box::new(recorder.clone()))).insert_resource(Tuning(tables.clone()));
    app.world_mut().resource_mut::<CommandQueue>().push_back(Command::StartRun { seed: Some(seed) });

    let mut run = BotRun {
        bot: bot.clone(),
        seed,
        outcome: None,
        seconds: 0.0,
        level: 1,
        kills: 0,
        dragons_slain: 0,
        picks: Vec::new(),
    };
    let mut pilot = Pilot::new(bot.policy);
    for _ in 0..max_ticks {
        let world = app.world_mut();
        if *world.resource::<State<GameState>>().get() == GameState::InRun {
            match world.get_resource::<State<RunPhase>>().map(|phase| *phase.get()) {
                // An intent queued on the tick the level-up came is left
                // waiting behind the frozen step: drop it, and pick.
                // An empty offer: the last pick is in, and the switch back
                // to fighting lands with the next step.
                Some(RunPhase::ChoosingBoon) if !world.resource::<BoonOffer>().0.is_empty() => {
                    let index = bot.boons.choose(&world.resource::<BoonOffer>().0);
                    let mut queue = world.resource_mut::<CommandQueue>();
                    if !matches!(queue.front(), Some(Command::ChooseBoon { .. })) {
                        queue.clear();
                        queue.push_back(Command::ChooseBoon { index });
                    }
                }
                Some(RunPhase::Fighting) if world.resource::<CommandQueue>().is_empty() => {
                    let intent = pilot.intent(&sight(world));
                    world.resource_mut::<CommandQueue>().push_back(Command::Intent(intent));
                }
                _ => {}
            }
        }
        app.update();
        for event in recorder.take() {
            match event {
                GameEvent::BoonPicked { boon, .. } => run.picks.push(boon),
                GameEvent::RunEnd { outcome, seconds, level, kills, dragons_slain, .. } => {
                    run.outcome = Some(outcome);
                    (run.seconds, run.level, run.kills, run.dragons_slain) =
                        (seconds, level, kills, dragons_slain);
                    return run;
                }
                _ => {}
            }
        }
    }
    let world = app.world();
    let stats = world.resource::<RunStats>().clone();
    run.seconds = stats.elapsed;
    run.level = world.resource::<HeroState>().progress.level();
    run.kills = stats.kills;
    run.dragons_slain = stats.dragons_slain;
    run
}

/// What the hero can see: where it is and where every monster and dragon is.
fn sight(world: &mut World) -> Sight {
    let at = |transform: &Transform, interpolated: Option<&Interpolated>| {
        let position = interpolated.map_or(transform.translation.truncate(), Interpolated::position);
        (position.x, position.y)
    };
    let hero = world
        .query_filtered::<(&Transform, Option<&Interpolated>), With<Player>>()
        .iter(world)
        .next()
        .map_or((0.0, 0.0), |(transform, interpolated)| at(transform, interpolated));
    let mut threats: Vec<_> = world
        .query_filtered::<(&Transform, Option<&Interpolated>), Or<(With<Monster>, With<Dragon>)>>()
        .iter(world)
        .map(|(transform, interpolated)| at(transform, interpolated))
        .collect();
    // Query order is not part of the contract; keep ties deterministic.
    threats.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    Sight { hero, threats }
}

/// What to play: every bot on `runs` seeds from `first_seed`.
#[derive(Debug, Clone)]
pub struct Plan {
    pub bots: Vec<Bot>,
    pub runs: u64,
    pub first_seed: u64,
    pub max_ticks: u64,
    pub threads: usize,
}

/// Plays the whole plan with `tables`, in parallel, and returns the runs in
/// plan order (bot by bot, seed by seed).
pub fn play_all(plan: &Plan, tables: &Tables) -> Vec<BotRun> {
    let jobs: Vec<(usize, u64)> = (0..plan.bots.len())
        .flat_map(|bot| (0..plan.runs).map(move |n| (bot, plan.first_seed.saturating_add(n))))
        .collect();
    let next = AtomicUsize::new(0);
    let done = Mutex::new(vec![None; jobs.len()]);
    std::thread::scope(|scope| {
        for _ in 0..plan.threads.clamp(1, jobs.len().max(1)) {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(bot, seed)) = jobs.get(index) else { break };
                    let run = play(&plan.bots[bot], seed, tables, plan.max_ticks);
                    done.lock().expect("results lock")[index] = Some(run);
                }
            });
        }
    });
    done.into_inner().expect("results lock").into_iter().map(|run| run.expect("every job ran")).collect()
}

/// One bot's numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub bot: String,
    pub runs: usize,
    /// Share of runs won, `0..=1`.
    pub clear_rate: f32,
    /// Runs still going at the time limit.
    pub timeouts: usize,
    /// Run length in seconds: 10th, 50th and 90th percentile.
    pub seconds: [f32; 3],
    /// Level reached: 10th, 50th and 90th percentile.
    pub level: [u32; 3],
    pub kills_median: u32,
    pub dragons_mean: f32,
    /// Runs lost, by the minute they were lost in.
    pub deaths_by_minute: BTreeMap<u32, usize>,
    /// For each boon picked at least once: (runs that picked it, of those
    /// the runs won, their mean length in seconds). The length still says
    /// something when bots rarely win.
    pub boons: BTreeMap<String, (usize, usize, f32)>,
}

/// The `p`-th percentile (`0..=100`) of sorted values, nearest rank.
fn percentile<T: Copy>(sorted: &[T], p: usize) -> T {
    let rank = (p * sorted.len()).div_ceil(100).max(1);
    sorted[rank - 1]
}

/// Sums up the runs of each bot, in the order the bots first appear.
pub fn summarize(runs: &[BotRun]) -> Vec<Summary> {
    let mut order: Vec<String> = Vec::new();
    for run in runs {
        let label = run.bot.label();
        if !order.contains(&label) {
            order.push(label);
        }
    }
    order
        .into_iter()
        .map(|label| {
            let mine: Vec<&BotRun> = runs.iter().filter(|run| run.bot.label() == label).collect();
            let won = |run: &BotRun| run.outcome == Some(RunOutcome::Victory);
            let mut seconds: Vec<f32> = mine.iter().map(|run| run.seconds).collect();
            seconds.sort_by(f32::total_cmp);
            let mut levels: Vec<u32> = mine.iter().map(|run| run.level).collect();
            levels.sort_unstable();
            let mut kills: Vec<u32> = mine.iter().map(|run| run.kills).collect();
            kills.sort_unstable();
            let mut deaths_by_minute = BTreeMap::new();
            for run in mine.iter().filter(|run| run.outcome == Some(RunOutcome::Fallen)) {
                *deaths_by_minute.entry((run.seconds / 60.0) as u32).or_insert(0) += 1;
            }
            let mut boons = BTreeMap::new();
            for run in &mine {
                let mut picked: Vec<Boon> = run.picks.clone();
                picked.sort_by_key(|boon| *boon as usize);
                picked.dedup();
                for boon in picked {
                    let entry = boons.entry(boon_slug(boon)).or_insert((0, 0, 0.0));
                    entry.0 += 1;
                    entry.1 += usize::from(won(run));
                    entry.2 += run.seconds;
                }
            }
            let count = mine.len();
            Summary {
                bot: label,
                runs: count,
                clear_rate: mine.iter().filter(|run| won(run)).count() as f32 / count as f32,
                timeouts: mine.iter().filter(|run| run.outcome.is_none()).count(),
                seconds: [10, 50, 90].map(|p| percentile(&seconds, p)),
                level: [10, 50, 90].map(|p| percentile(&levels, p)),
                kills_median: percentile(&kills, 50),
                dragons_mean: mine.iter().map(|run| run.dragons_slain as f32).sum::<f32>() / count as f32,
                deaths_by_minute,
                boons: boons
                    .into_iter()
                    .map(|(boon, (picked, won, seconds))| (boon, (picked, won, seconds / picked as f32)))
                    .collect(),
            }
        })
        .collect()
}

/// A headline number, with the change from the baseline if there is one.
fn versus(value: f32, baseline: Option<f32>, digits: usize) -> String {
    match baseline {
        Some(base) => format!("{value:.digits$} ({:+.digits$})", value - base),
        None => format!("{value:.digits$}"),
    }
}

/// The report as Markdown. With `baseline` (the same plan on other data),
/// headline numbers show their change from it.
pub fn markdown(summaries: &[Summary], baseline: Option<&[Summary]>) -> String {
    let mut out = String::from("# Balance report\n\n");
    if baseline.is_some() {
        out.push_str("Numbers in brackets are the change from the baseline.\n\n");
    }
    out.push_str("| bot | runs | clear rate % | timeouts | length p10 / p50 / p90 (s) | level p10 / p50 / p90 | kills p50 | dragons slain (mean) |\n");
    out.push_str("|---|---|---|---|---|---|---|---|\n");
    for summary in summaries {
        let base = baseline.and_then(|base| base.iter().find(|other| other.bot == summary.bot));
        let [s10, s50, s90] = summary.seconds;
        let [l10, l50, l90] = summary.level;
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {s10:.0} / {} / {s90:.0} | {l10} / {} / {l90} | {} | {} |",
            summary.bot,
            summary.runs,
            versus(summary.clear_rate * 100.0, base.map(|b| b.clear_rate * 100.0), 1),
            summary.timeouts,
            versus(s50, base.map(|b| b.seconds[1]), 0),
            versus(l50 as f32, base.map(|b| b.level[1] as f32), 0),
            versus(summary.kills_median as f32, base.map(|b| b.kills_median as f32), 0),
            versus(summary.dragons_mean, base.map(|b| b.dragons_mean), 2),
        );
    }
    for summary in summaries {
        let _ = writeln!(out, "\n## {}\n", summary.bot);
        if summary.deaths_by_minute.is_empty() {
            out.push_str("No run was lost.\n");
        } else {
            out.push_str("Runs lost, by minute:\n\n| minute | runs lost | |\n|---|---|---|\n");
            for (minute, count) in &summary.deaths_by_minute {
                let _ = writeln!(out, "| {minute}-{} | {count} | {} |", minute + 1, "#".repeat(*count));
            }
        }
        if !summary.boons.is_empty() {
            out.push_str(
                "\n| boon | pick rate % | win rate when picked % | mean length when picked (s) |\n|---|---|---|---|\n",
            );
            let mut boons: Vec<_> = summary.boons.iter().collect();
            boons.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.0.cmp(b.0)));
            for (boon, (picked, won, seconds)) in boons {
                let _ = writeln!(
                    out,
                    "| {boon} | {:.1} | {:.1} | {seconds:.0} |",
                    *picked as f32 * 100.0 / summary.runs as f32,
                    *won as f32 * 100.0 / *picked as f32
                );
            }
        }
    }
    out
}

/// One line per run, for spreadsheets.
pub fn csv(runs: &[BotRun]) -> String {
    let mut out = String::from("bot,seed,outcome,seconds,level,kills,dragons_slain,picks\n");
    for run in runs {
        let outcome = run.outcome.map_or("timeout", RunOutcome::slug);
        let picks: Vec<String> = run.picks.iter().map(|boon| boon_slug(*boon)).collect();
        let _ = writeln!(
            out,
            "{},{},{outcome},{:.1},{},{},{},{}",
            run.bot.label(),
            run.seed,
            run.seconds,
            run.level,
            run.kills,
            run.dragons_slain,
            picks.join(" ")
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bot(policy: Policy) -> Bot {
        Bot { policy, boons: BoonPolicy::First }
    }

    fn fake(policy: Policy, seed: u64, outcome: Option<RunOutcome>, seconds: f32, picks: &[Boon]) -> BotRun {
        BotRun {
            bot: bot(policy),
            seed,
            outcome,
            seconds,
            level: seed as u32,
            kills: seed as u32 * 10,
            dragons_slain: u32::from(outcome == Some(RunOutcome::Victory)) * 3,
            picks: picks.to_vec(),
        }
    }

    #[test]
    fn bots_play_and_the_same_plan_gives_the_same_report() {
        let plan = Plan {
            bots: vec![bot(Policy::Aggressive), bot(Policy::Idle)],
            runs: 2,
            first_seed: 5,
            max_ticks: 900,
            threads: 3,
        };
        let tables = Tables::shipped();
        let runs = play_all(&plan, &tables);
        assert_eq!(
            runs.iter().map(|run| (run.bot.policy, run.seed)).collect::<Vec<_>>(),
            [(Policy::Aggressive, 5), (Policy::Aggressive, 6), (Policy::Idle, 5), (Policy::Idle, 6)]
        );
        assert!(runs.iter().all(|run| run.seconds > 10.0), "{runs:?}");
        let (aggressive, idle) = (&runs[0], &runs[2]);
        assert!(aggressive.kills > idle.kills, "fighting kills more: {aggressive:?} vs {idle:?}");
        let again = play_all(&Plan { threads: 1, ..plan }, &tables);
        assert_eq!(markdown(&summarize(&again), None), markdown(&summarize(&runs), None));
        assert_eq!(csv(&again), csv(&runs));
    }

    #[test]
    fn a_bot_picks_boons_when_it_levels_up() {
        let tables = Tables::shipped();
        let run = play(&bot(Policy::Aggressive), 3, &tables, 3600);
        assert!(run.level > 1 && !run.picks.is_empty(), "{run:?}");
        assert_eq!(run.picks.len() as u32, run.level - 1);
    }

    #[test]
    fn summaries_count_wins_deaths_and_boons() {
        let runs = vec![
            fake(Policy::Kite, 1, Some(RunOutcome::Victory), 600.0, &[Boon::Fervor, Boon::Fervor]),
            fake(Policy::Kite, 2, Some(RunOutcome::Fallen), 70.0, &[Boon::Fervor, Boon::Thornhide]),
            fake(Policy::Kite, 3, Some(RunOutcome::Fallen), 100.0, &[]),
            fake(Policy::Kite, 4, None, 1200.0, &[]),
        ];
        let [summary] = summarize(&runs).try_into().unwrap();
        assert_eq!(summary.bot, "kite/first");
        assert_eq!((summary.runs, summary.clear_rate, summary.timeouts), (4, 0.25, 1));
        assert_eq!(summary.seconds, [70.0, 100.0, 1200.0]);
        assert_eq!(summary.level, [1, 2, 4]);
        assert_eq!(summary.deaths_by_minute, BTreeMap::from([(1, 2)]));
        assert_eq!(summary.boons["fervor"], (2, 1, 335.0));
        assert_eq!(summary.boons["thornhide"], (1, 0, 70.0));
        assert_eq!(summary.dragons_mean, 0.75);

        let report = markdown(std::slice::from_ref(&summary), None);
        assert!(report.contains("| kite/first | 4 | 25.0 | 1 | 70 / 100 / 1200 | 1 / 2 / 4 |"), "{report}");
        assert!(report.contains("| fervor | 50.0 | 50.0 | 335 |"), "{report}");
        let mut baseline = summary.clone();
        baseline.clear_rate = 0.5;
        let compared = markdown(&[summary], Some(&[baseline]));
        assert!(compared.contains("25.0 (-25.0)"), "{compared}");
        let table = csv(&runs);
        assert!(table.contains("kite/first,1,victory,600.0,1,10,3,fervor fervor\n"), "{table}");
        assert!(table.contains("kite/first,4,timeout,"), "{table}");
    }
}
