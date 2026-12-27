//! The simulator behind the `sim` tool: plays a script of [`Command`]s on
//! the [`crate::headless_app`] as fast as the CPU allows and reports what
//! happened as JSON lines an agent can read:
//!
//! * `{"tick":T,"event":...}`: every analytics [`GameEvent`], the same
//!   events the real game records,
//! * `{"tick":T,"dump":{...}}`: a state dump (see [`dump`]),
//! * `{"hash":"...", ...}`: the final [`state_hash`] and the speed.
//!
//! A tick is one gameplay step of game time (one `update` of the headless
//! app). Steps that are frozen (a boon choice, a pause) count too.

use std::fmt::Write as _;
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use std::time::Instant;

use emberbound_combat::Pickup;
use emberbound_core::{
    AnalyticsSink, Chilled, CommandQueue, DailyRun, Dragon, GameRng, GameSet, GameState, Health, HeroState,
    IceWall, Interpolated, Merchant, Monster, Player, PlayerProfile, Poisoned, RunPhase, RunSeed, RunStats,
    Terrain, Tuning, fighting,
};
use emberbound_domain::analytics::{Analytics, GameEvent, Value, boon_slug};
use emberbound_domain::boons::Boon;
use emberbound_domain::calendar::Year;
use emberbound_domain::command::Command;
use emberbound_domain::forge::{ForgeBuild, ForgeBuilds, ForgeNode};
use emberbound_domain::gear::GearId;
use emberbound_domain::grudge::RunGrudge;
use emberbound_domain::hunt::LairState;
use emberbound_domain::objective::{Objective, ObjectiveState, RunObjectives};
use emberbound_domain::profile::{Loadout, Profile};
use emberbound_domain::replay::{Replay, tick_count};
use emberbound_domain::scenario::{Expect, Scenario, SeenEvent, Snapshot};
use emberbound_domain::tuning::Tables;
use emberbound_domain::world::WorldMap;

/// Keeps every analytics event for the simulator to print.
#[derive(Clone, Default)]
pub struct Recorder(Arc<Mutex<Vec<GameEvent>>>);

impl Analytics for Recorder {
    fn record(&mut self, event: &GameEvent) {
        self.0.lock().expect("recorder lock").push(event.clone());
    }
}

impl Recorder {
    /// The events recorded since the last call.
    pub fn take(&self) -> Vec<GameEvent> {
        std::mem::take(&mut *self.0.lock().expect("recorder lock"))
    }
}

/// How to run a script.
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub seed: u64,
    /// Stop after this many ticks. Without it the simulation stops once the
    /// script is used up (or nothing more can happen: the run is over).
    pub ticks: Option<u64>,
    /// Print a state dump every this many ticks (and always at the end).
    pub dump_every: Option<u64>,
    /// Tuning tables to play with instead of the shipped ones (`--data`).
    pub tuning: Option<Tables>,
}

/// What a finished simulation reports.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub ticks: u64,
    pub hash: u64,
}

/// Plays `script` from a fresh run and writes JSON lines to `out`.
pub fn run(script: &[Command], options: &Options, out: &mut impl FnMut(&str)) -> Outcome {
    run_timed(script, options, false, out).0
}

/// How long gameplay steps took, in microseconds of wall time. Only ticks
/// that ran a gameplay step count (not frozen ones, which cost nothing).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TickTimes {
    /// Each gameplay step, from start to end of the app's update.
    pub ticks: Vec<f64>,
    /// With a per-set breakdown: each [`GameSet`]'s share of each step.
    pub sets: Vec<(GameSet, Vec<f64>)>,
}

/// Percentiles of a list of durations, in microseconds.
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
        let at = |p: usize| sorted[(p * sorted.len()).div_ceil(100).max(1) - 1];
        Spread {
            p50: at(50),
            p95: at(95),
            p99: at(99),
            worst: sorted[sorted.len() - 1],
            mean: sorted.iter().sum::<f64>() / sorted.len() as f64,
        }
    }

    fn json(&self) -> String {
        format!(
            "{{\"p50\":{:.1},\"p95\":{:.1},\"p99\":{:.1},\"worst\":{:.1},\"mean\":{:.1}}}",
            self.p50, self.p95, self.p99, self.worst, self.mean
        )
    }
}

impl TickTimes {
    /// One JSON object: `{"tick_time":{"unit":"us","ticks":N,"p50":...,"sets":{...}}}`.
    pub fn to_json(&self) -> String {
        let total = Spread::of(&self.ticks).json();
        let mut out = format!(
            "{{\"tick_time\":{{\"unit\":\"us\",\"ticks\":{},{}",
            self.ticks.len(),
            &total[1..total.len() - 1]
        );
        if !self.sets.is_empty() {
            let sets: Vec<String> = self
                .sets
                .iter()
                .map(|(set, times)| format!("\"{set:?}\":{}", Spread::of(times).json()))
                .collect();
            let _ = write!(out, ",\"sets\":{{{}}}", sets.join(","));
        }
        out.push_str("}}");
        out
    }

    /// A Markdown table, for people and CI job summaries.
    pub fn markdown(&self, title: &str) -> String {
        let mut out = format!(
            "### Tick time: {title}\n\n{} gameplay steps, microseconds of wall time.\n\n| | p50 | p95 | p99 | worst | mean |\n|---|---|---|---|---|---|\n",
            self.ticks.len()
        );
        let mut row = |name: &str, spread: Spread| {
            let _ = writeln!(
                out,
                "| {name} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} |",
                spread.p50, spread.p95, spread.p99, spread.worst, spread.mean
            );
        };
        row("**whole step**", Spread::of(&self.ticks));
        for (set, times) in &self.sets {
            row(&format!("{set:?}"), Spread::of(times));
        }
        out
    }
}

/// Wall-clock stamps between the [`GameSet`]s of a step, for the per-set
/// breakdown. The headless app runs on one thread, so the time between two
/// stamps is the time of the set between them (and of any unordered
/// `FixedUpdate` system the executor happened to run there).
///
/// The stamps are systems, and adding systems to `FixedUpdate` can change
/// the order the executor runs the unordered ones in, and so the order of
/// deferred spawns: a run timed per set may play out slightly differently
/// from the same run without (its hash differs). The overall step times are
/// taken without any extra system.
#[derive(Resource, Default)]
struct SetClock {
    /// A step is being timed: the first stamp saw gameplay running.
    active: bool,
    last: Option<Instant>,
    /// This step's time per set, in [`GameSet::ALL`] order.
    step: [f64; 6],
}

fn add_set_clock(app: &mut App) {
    app.init_resource::<SetClock>();
    for k in 0..=GameSet::ALL.len() {
        // Only the first stamp asks whether gameplay runs: a step that ends
        // the fight half-way (a level-up, the end of the run) still closes
        // its timing, and the sets it skipped take no time.
        let stamp = move |mut clock: ResMut<SetClock>| {
            let now = Instant::now();
            if k > 0 {
                if !clock.active {
                    return;
                }
                if let Some(last) = clock.last {
                    clock.step[k - 1] = now.duration_since(last).as_secs_f64() * 1e6;
                }
            } else {
                clock.step = [0.0; 6];
                clock.active = true;
            }
            clock.last = Some(now);
            if k == GameSet::ALL.len() {
                clock.active = false;
            }
        };
        match (k.checked_sub(1).map(|i| GameSet::ALL[i]), GameSet::ALL.get(k)) {
            (None, Some(&first)) => app.add_systems(FixedUpdate, stamp.run_if(fighting).before(first)),
            (Some(previous), Some(&next)) => app.add_systems(FixedUpdate, stamp.after(previous).before(next)),
            (Some(last), None) => app.add_systems(FixedUpdate, stamp.after(last)),
            (None, None) => unreachable!("there are game sets"),
        };
    }
}

/// [`run`], also timing every gameplay step (and, with `per_set`, each
/// [`GameSet`] of it).
pub fn run_timed(
    script: &[Command],
    options: &Options,
    per_set: bool,
    out: &mut impl FnMut(&str),
) -> (Outcome, TickTimes) {
    let recorder = Recorder::default();
    let mut app = crate::headless_gameplay();
    app.insert_resource(AnalyticsSink(Box::new(recorder.clone())));
    if let Some(tables) = &options.tuning {
        app.insert_resource(Tuning(tables.clone()));
    }
    let mut times = TickTimes::default();
    if per_set {
        add_set_clock(&mut app);
        times.sets = GameSet::ALL.iter().map(|set| (*set, Vec::new())).collect();
    }
    let mut queue = app.world_mut().resource_mut::<CommandQueue>();
    queue.push_back(Command::StartRun { seed: Some(options.seed) });
    queue.extend(script.iter().copied());

    let mut tick = 0;
    let mut started = false;
    loop {
        let before = app.world().resource::<RunStats>().elapsed;
        let clock = Instant::now();
        app.update();
        let spent = clock.elapsed().as_secs_f64() * 1e6;
        if app.world().resource::<RunStats>().elapsed != before {
            times.ticks.push(spent);
            if per_set {
                let step = app.world().resource::<SetClock>().step;
                for ((_, set), spent) in times.sets.iter_mut().zip(step) {
                    set.push(spent);
                }
            }
        }
        tick += 1;
        for event in recorder.take() {
            out(&format!("{{\"tick\":{tick},{}", &event.to_json()[1..]));
        }
        let world = app.world_mut();
        let in_run = *world.resource::<State<GameState>>().get() == GameState::InRun;
        started |= in_run;
        if options.dump_every.is_some_and(|every| every > 0 && tick % every == 0) {
            out(&format!("{{\"tick\":{tick},\"dump\":{}}}", dump(world)));
        }
        let done = match options.ticks {
            Some(limit) => tick >= limit,
            None => started && (world.resource::<CommandQueue>().is_empty() || !in_run),
        };
        if done {
            break;
        }
    }
    let world = app.world_mut();
    if options.dump_every.is_none_or(|every| every == 0 || tick % every != 0) {
        out(&format!("{{\"tick\":{tick},\"dump\":{}}}", dump(world)));
    }
    (Outcome { ticks: tick, hash: state_hash(world) }, times)
}

/// An expectation that did not hold.
#[derive(Debug, Clone, PartialEq)]
pub struct Failure {
    /// The tick it was checked at (the last tick for event expectations).
    pub tick: u64,
    pub expectation: Expect,
    /// What was wrong, one line each.
    pub problems: Vec<String>,
    /// The state dump at that tick (see [`dump`]).
    pub dump: String,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "at tick {}: {:?}", self.tick, self.expectation)?;
        for problem in &self.problems {
            writeln!(f, "  - {problem}")?;
        }
        write!(f, "  state: {}", self.dump)
    }
}

/// Selects `loadout`, wears `gear` and makes `forge` the active Forge build for
/// the next run, owning all they need: a test fixture, not a player's pick,
/// so it plays as asked whatever the profile had unlocked.
fn pick_fixture(app: &mut App, loadout: Loadout, gear: &[GearId], forge: &[ForgeNode]) {
    let needed = app.world().resource::<Tuning>().realms.objectives_to_unlock;
    let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
    profile.own_and_select(loadout, needed);
    for &item in gear {
        profile.grant_gear(item);
        profile.equip(item.slot(), Some(item));
    }
    profile.forge = ForgeBuilds::with_active(ForgeBuild::of(forge.iter().copied()));
}

/// Puts each potion of `belt` in the satchel and in its belt slot, for the
/// next run (#421): a fixture, like [`pick_fixture`].
fn belt_fixture(app: &mut App, belt: &[Option<emberbound_domain::potions::PotionId>]) {
    let cap = app.world().resource::<Tuning>().potions.stack_cap;
    let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
    for (slot, potion) in belt.iter().enumerate() {
        if let Some(potion) = *potion {
            profile.satchel.add(potion, cap);
        }
        profile.satchel.set_belt(slot, *potion);
    }
}

/// Plays `scenario` from the moment its run starts (tick 0) and checks its
/// expectations. Returns every failure, in the order they happened.
pub fn run_scenario(scenario: &Scenario) -> Vec<Failure> {
    play_scenario(scenario, None).failures
}

/// A scenario played: its failures and the one-line [`outcome`] it came to.
#[derive(Debug, Clone)]
pub struct ScenarioRun {
    pub failures: Vec<Failure>,
    pub outcome: String,
}

/// Plays `scenario` like [`run_scenario`], with `tuning` in place of the
/// shipped tables if given (`sim --check --data DIR`: no rebuild needed),
/// and also returns how the run ended, as [`outcome`] puts it.
pub fn play_scenario(scenario: &Scenario, tuning: Option<&Tables>) -> ScenarioRun {
    let recorder = Recorder::default();
    let mut app = crate::headless_gameplay();
    app.insert_resource(AnalyticsSink(Box::new(recorder.clone())));
    if let Some(tables) = tuning {
        app.insert_resource(Tuning(tables.clone()));
    }
    if scenario.boss_rush {
        app.world_mut().resource_mut::<Tuning>().rush_bosses();
    }
    if let Some(foes) = &scenario.foes {
        app.world_mut().resource_mut::<Tuning>().only_foes(foes);
    }
    let (hero, dragon, realm) = scenario.loadout.unwrap_or_else(|| {
        let Loadout { hero, dragon, realm, .. } = Loadout::default();
        (hero, dragon, realm)
    });
    pick_fixture(
        &mut app,
        Loadout::new(hero, scenario.weapon, dragon, realm),
        &scenario.gear,
        &scenario.forge,
    );
    let belt: Vec<_> = scenario.belt.iter().copied().map(Some).collect();
    belt_fixture(&mut app, &belt);
    app.world_mut().resource_mut::<PlayerProfile>().grudge = scenario.grudge;
    year_fixture(&mut app, scenario.year);
    app.world_mut().resource_mut::<PlayerProfile>().shade = scenario.shade;
    app.world_mut().resource_mut::<CommandQueue>().push_back(Command::StartRun { seed: Some(scenario.seed) });
    for _ in 0..10 {
        app.update();
        if screen(app.world()).0 == GameState::InRun {
            break;
        }
    }
    if let Some(objectives) = &scenario.objectives {
        app.world_mut().resource_mut::<RunStats>().objectives =
            RunObjectives(objectives.iter().copied().map(ObjectiveState::new).collect());
    }
    app.world_mut().resource_mut::<CommandQueue>().extend(scenario.commands.iter().copied());

    let seen = |tick, events: Vec<GameEvent>| -> Vec<SeenEvent> {
        events
            .into_iter()
            .map(|event| SeenEvent {
                tick,
                name: event.name().to_owned(),
                outcome: event.props().into_iter().find(|(key, _)| *key == "outcome").and_then(
                    |(_, value)| match value {
                        Value::Text(text) => Some(text),
                        _ => None,
                    },
                ),
            })
            .collect()
    };
    let mut events = seen(0, recorder.take());
    let mut failures = Vec::new();
    // Which expectations that need only hold once (`until`) already have.
    let mut held = vec![false; scenario.expect.len()];
    let mut check = |tick: u64, world: &mut World, failures: &mut Vec<Failure>| {
        for (index, expectation) in scenario.expect.iter().enumerate() {
            let Expect::At(conditions) = expectation else { continue };
            let last = conditions.until.unwrap_or(conditions.tick);
            if !(conditions.tick..=last).contains(&tick) || held[index] {
                continue;
            }
            let problems = conditions.failures(&snapshot(world, tick));
            if problems.is_empty() {
                held[index] = true;
            } else if tick == last {
                let problems = if conditions.until.is_some() {
                    let mut all = vec![format!("never held from tick {}; at the last:", conditions.tick)];
                    all.extend(problems);
                    all
                } else {
                    problems
                };
                failures.push(Failure {
                    tick,
                    expectation: expectation.clone(),
                    problems,
                    dump: dump(world),
                });
            }
        }
    };
    check(0, app.world_mut(), &mut failures);
    for tick in 1..=scenario.ticks {
        app.update();
        events.extend(seen(tick, recorder.take()));
        check(tick, app.world_mut(), &mut failures);
    }

    let world = app.world_mut();
    let end = scenario.ticks;
    for expectation in &scenario.expect {
        let problem = match expectation {
            Expect::At(conditions) if conditions.until.unwrap_or(conditions.tick) > end => Some(format!(
                "tick {} is past the scenario's {end} ticks",
                conditions.until.unwrap_or(conditions.tick)
            )),
            Expect::At(conditions) if conditions.until.is_some_and(|until| until < conditions.tick) => {
                Some(format!("until {:?} comes before tick {}", conditions.until, conditions.tick))
            }
            other => other.event_failure(&events),
        };
        if let Some(problem) = problem {
            failures.push(Failure {
                tick: end,
                expectation: expectation.clone(),
                problems: vec![problem],
                dump: dump(world),
            });
        }
    }
    let outcome = outcome(&snapshot(world, end));
    ScenarioRun { failures, outcome }
}

/// How a run stands, in one short line of what a player would see: the
/// screen, the hero's health, level, kills, bosses slain, whether the realm
/// was cleared, monsters alive and the bosses alive with their health.
/// `scenarios/outcomes.txt` keeps each scenario's, so a change to gameplay
/// shows up as a plain diff of results (`sim --check`), not only as failed
/// expectations. Rounded so that only a visible difference changes it.
pub fn outcome(snapshot: &Snapshot) -> String {
    let hero = snapshot.hero_health.map_or_else(|| "-".to_owned(), |(now, max)| format!("{now:.0}/{max:.0}"));
    // Sorted: the order a query meets the bosses in is ECS storage order,
    // which an unrelated change (such as a new resource) can reshuffle.
    let mut dragons: Vec<String> = snapshot
        .dragons
        .iter()
        .zip(&snapshot.dragon_health)
        .map(|(kind, health)| format!("{kind}@{:.0}%", health * 100.0))
        .collect();
    dragons.sort();
    format!(
        "{} hero={hero} lv={} kills={} slain={}{} monsters={} bosses=[{}] objectives={}",
        snapshot.screen,
        snapshot.level,
        snapshot.kills,
        snapshot.dragons_slain,
        if snapshot.cleared { " cleared" } else { "" },
        snapshot.monsters.len(),
        dragons.join(","),
        snapshot.objectives_done,
    )
}

/// Where each scenario's [`outcome`] is kept, next to the scenarios.
pub const OUTCOMES_FILE: &str = "outcomes.txt";

/// Reads an outcomes file: `name.ron: outcome` a line; `#` lines are notes.
/// A name marked `~` (`~name.ron: ...`) is kept under that marked name.
pub fn read_outcomes(text: &str) -> std::collections::BTreeMap<String, String> {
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

/// Writes an outcomes file from `name -> outcome`, sorted by name.
pub fn write_outcomes(outcomes: &std::collections::BTreeMap<String, String>) -> String {
    let mut text = String::from(
        "# How each scenario ends (`sim::outcome`). A gameplay change that moves one shows as a\n\
         # diff here. Check it makes sense, then refresh with `scripts/sim.sh --check --bless`.\n\
         # `~name`: may end differently on another machine (CPU maths); shown, not enforced.\n",
    );
    for (name, outcome) in outcomes {
        let _ = writeln!(text, "{name}: {outcome}");
    }
    text
}

/// The kept outcome of `name`, and whether it is marked [`LOOSE`].
fn kept_outcome<'a>(
    kept: &'a std::collections::BTreeMap<String, String>,
    name: &str,
) -> Option<(&'a String, bool)> {
    kept.get(name)
        .map(|outcome| (outcome, false))
        .or_else(|| kept.get(&format!("{LOOSE}{name}")).map(|outcome| (outcome, true)))
}

/// The differences between the kept outcomes and the ones just played, one
/// line each (`name: kept -> now`), for the names in `played` only: those
/// that count, then those of scenarios marked [`LOOSE`].
pub fn outcome_changes(
    kept: &std::collections::BTreeMap<String, String>,
    played: &std::collections::BTreeMap<String, String>,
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
    kept: &std::collections::BTreeMap<String, String>,
    played: &std::collections::BTreeMap<String, String>,
    whole: bool,
) -> std::collections::BTreeMap<String, String> {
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

/// The game at `tick`, as scenario expectations see it.
pub fn snapshot(world: &mut World, tick: u64) -> Snapshot {
    let (state, phase) = screen(world);
    let hero = *world.resource::<HeroState>();
    let stats = world.resource::<RunStats>().clone();
    let hero_health = world
        .query_filtered::<&Health, With<Player>>()
        .iter(world)
        .next()
        .map(|health| (health.current(), health.max()));
    let (hero_at, hero_pace, hero_poisoned) = world
        .query_filtered::<(&Transform, Option<&Chilled>, Has<Poisoned>), With<Player>>()
        .iter(world)
        .next()
        .map_or((None, 1.0, false), |(transform, chilled, poisoned)| {
            let at = transform.translation.truncate();
            let weather = stats.weather.pace(at.into(), at.into(), true);
            (Some(at), chilled.map_or(1.0, |chill| 1.0 - chill.slow) * weather, poisoned)
        });
    let (monsters, monster_distances) = world
        .query::<(&Monster, &Transform)>()
        .iter(world)
        .map(|(monster, transform)| {
            let distance =
                hero_at.map_or(f32::INFINITY, |hero| transform.translation.truncate().distance(hero));
            (format!("{:?}", monster.kind), distance)
        })
        .unzip();
    let (dragons, dragon_health) = world
        .query::<(&Dragon, &Health)>()
        .iter(world)
        .map(|(dragon, health)| (format!("{:?}", dragon.kind), health.fraction()))
        .unzip();
    let ice_walls = world.query::<&IceWall>().iter(world).count();
    let loot: Vec<Vec2> = world.query::<&Pickup>().iter(world).map(Pickup::position).collect();
    let ground = world.resource::<Terrain>().tiles();
    let on_foot = |at: &Vec2| {
        let (x, y) = WorldMap::tile_coords(at.x, at.y);
        ground.tile(x, y).is_walkable()
    };
    let stranded_loot = loot.iter().filter(|at| !on_foot(at)).count();
    Snapshot {
        tick,
        screen: format!("{state:?}"),
        phase: phase.map(|phase| format!("{phase:?}")),
        hero_health,
        level: hero.progress.level(),
        kills: stats.kills,
        dragons_slain: stats.dragons_slain,
        cleared: stats.cleared,
        monsters,
        monster_distances,
        hero_pace,
        hero_poisoned,
        dragons,
        dragon_health,
        ice_walls,
        objectives_done: stats.objectives_done(),
        // Run variety: synergies
        synergies: hero.stats.awakened().iter().map(|synergy| format!("{synergy:?}")).collect(),
        meals: stats.hunt.held.iter().map(|meal| format!("{meal:?}")).collect(),
        field_gear: world
            .resource::<emberbound_core::RunFinds>()
            .0
            .iter()
            .map(|item| format!("{item:?}"))
            .collect(),
        gold_spent: stats.gold_spent,
        stranded_loot,
        grudge_arrived: stats.grudge.arrived,
        grudge_settled: stats.grudge.settled,
        shade_risen: stats.shade.risen,
        shade_beaten: stats.shade.beaten,
        perfect_dodges: stats.perfect_dodges,
        crashes: stats.crashes,
        duets: stats.duets,
        rides: stats.rides,
        lairs_opened: stats.hunt.opened,
        lairs_open: stats.hunt.open().count(),
        weather: stats.weather.now.map(|now| format!("{:?}", now.spec.kind)).unwrap_or_default(),
        weather_risen: stats.weather.risen,
        herds: stats.herd.came,
        trampled: stats.herd.trampled,
        wish: stats.wishes.bound.map(|(wish, _)| format!("{wish:?}")).unwrap_or_default(),
        ribbons_tied: stats.wishes.tied,
    }
}

/// Has the next run pass in `year` (#624): the profile has played as many.
fn year_fixture(app: &mut App, year: Option<Year>) {
    let runs = year.map_or(0, |year| app.world().resource::<Tuning>().calendar.runs_before(year));
    app.world_mut().resource_mut::<PlayerProfile>().stats.runs = runs;
}

/// Gives `profile` what `replay`'s run was set up with, so that a run begun
/// from it is that run.
pub(crate) fn prepare(profile: &mut Profile, replay: &Replay, tuning: &Tables) {
    let (hero, dragon, realm) = replay.loadout;
    profile
        .own_and_select(Loadout::new(hero, replay.weapon, dragon, realm), tuning.realms.objectives_to_unlock);
    profile.equipped = Default::default();
    for &item in &replay.gear {
        profile.grant_gear(item);
        profile.equip(item.slot(), Some(item));
    }
    profile.forge = ForgeBuilds::with_active(ForgeBuild::of(replay.forge.iter().copied()));
    profile.satchel = Default::default();
    for (slot, potion) in replay.belt.iter().enumerate() {
        if let Some(potion) = *potion {
            profile.satchel.add(potion, tuning.potions.stack_cap);
        }
        profile.satchel.set_belt(slot, *potion);
    }
    profile.grudge = replay.grudge;
    profile.shade = replay.shade;
    // Its year goes by the runs played before it.
    profile.stats.runs = replay.year.map_or(0, |year| tuning.calendar.runs_before(year));
    profile.bonds.remove(&dragon);
    if replay.hearts > 0 {
        profile.bonds.insert(dragon, tuning.bond.with_hearts(replay.hearts));
    }
    // The wallet the run started with: whether a fall offers the revive.
    profile.gold = replay.gold;
    // The Ember Trial it was played at, open as it was then.
    profile.trial = replay.trial;
    profile.open_trials(realm, replay.trial.max(u32::from(replay.cleared)));
}

/// Plays `replay` headless and returns the state hash and the state dump
/// at its end, to compare with what the game recorded.
pub fn play_replay(replay: &Replay) -> Result<(u64, String), String> {
    let mut app = crate::headless_gameplay();
    let tuning = app.world().resource::<Tuning>().clone();
    prepare(&mut app.world_mut().resource_mut::<PlayerProfile>(), replay, &tuning);
    // A daily's day: one with orders plays them as its objectives.
    app.world_mut().resource_mut::<DailyRun>().day = replay.daily;
    // Queued with the start, so the run's very first step is a recorded one.
    let mut queue = app.world_mut().resource_mut::<CommandQueue>();
    queue.push_back(Command::StartRun { seed: Some(replay.seed) });
    queue.extend(replay.commands.iter().copied());

    let ticking = |app: &App| app.world().resource::<CommandQueue>().iter().any(|c| tick_count(c) > 0);
    let limit = replay.steps * 2 + 10_000;
    let mut frames = 0;
    while ticking(&app) {
        if frames == limit {
            let (state, phase) = screen(app.world());
            return Err(format!(
                "the replay stalled on {state:?} {phase:?} with steps left to play; is a boon pick missing?"
            ));
        }
        app.update();
        frames += 1;
    }
    // Let screen changes and picks after the last step settle, without
    // playing another step.
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::ZERO));
    for _ in 0..5 {
        app.update();
    }
    let world = app.world_mut();
    Ok((state_hash(world), dump(world)))
}

/// Where gameplay has an entity: its fixed-step position, not the blend
/// drawn between steps.
fn position(transform: &Transform, interpolated: Option<&Interpolated>) -> Vec2 {
    interpolated.map_or(transform.translation.truncate(), Interpolated::position)
}

fn screen(world: &World) -> (GameState, Option<RunPhase>) {
    let state = *world.resource::<State<GameState>>().get();
    (state, world.get_resource::<State<RunPhase>>().map(|phase| *phase.get()))
}

/// A number as JSON: finite floats as they are, the rest as `null`.
fn num(value: f32) -> String {
    if value.is_finite() { format!("{value}") } else { "null".into() }
}

/// The game as one JSON object: tick-independent facts an agent needs to
/// see where a run is.
pub fn dump(world: &mut World) -> String {
    let (state, phase) = screen(world);
    let seed = world.resource::<RunSeed>().current;
    let hero = *world.resource::<HeroState>();
    let stats = world.resource::<RunStats>().clone();
    let mut out = String::new();
    let phase = phase.map_or("null".to_owned(), |phase| format!("\"{phase:?}\""));
    let _ = write!(out, "{{\"state\":\"{state:?}\",\"phase\":{phase},\"seed\":{seed},");

    let boons: Vec<String> = Boon::ALL
        .iter()
        .filter(|boon| hero.stats.stacks(**boon) > 0)
        .map(|boon| format!("\"{}\":{}", boon_slug(*boon), hero.stats.stacks(*boon)))
        .collect();
    let player = world
        .query_filtered::<(&Transform, Option<&Interpolated>, &Health), With<Player>>()
        .iter(world)
        .next()
        .map(|(transform, interpolated, health)| (position(transform, interpolated), *health));
    match player {
        Some((at, health)) => {
            let _ = write!(
                out,
                "\"hero\":{{\"x\":{},\"y\":{},\"health\":{},\"max_health\":{},",
                num(at.x),
                num(at.y),
                num(health.current()),
                num(health.max())
            );
        }
        None => out.push_str("\"hero\":{"),
    }
    // Run variety: the synergies awake, by slug.
    let synergies: Vec<String> =
        hero.stats.awakened().iter().map(|synergy| format!("\"{}\"", synergy.slug())).collect();
    let _ = write!(
        out,
        "\"level\":{},\"xp\":{},\"boons\":{{{}}},\"synergies\":[{}]}},",
        hero.progress.level(),
        hero.progress.xp(),
        boons.join(","),
        synergies.join(",")
    );

    // Monsters by kind, each with its positions, in a stable order.
    let mut monsters: Vec<(String, Vec2)> = world
        .query::<(&Monster, &Transform, Option<&Interpolated>)>()
        .iter(world)
        .map(|(monster, transform, interpolated)| {
            (format!("{:?}", monster.kind), position(transform, interpolated))
        })
        .collect();
    monsters.sort_by(|a, b| {
        (&a.0, a.1.x.to_bits(), a.1.y.to_bits()).cmp(&(&b.0, b.1.x.to_bits(), b.1.y.to_bits()))
    });
    let _ = write!(out, "\"monster_count\":{},\"monsters\":{{", monsters.len());
    for (i, chunk) in monsters.chunk_by(|a, b| a.0 == b.0).enumerate() {
        let at: Vec<String> = chunk.iter().map(|(_, at)| format!("[{},{}]", num(at.x), num(at.y))).collect();
        let _ = write!(out, "{}\"{}\":[{}]", if i > 0 { "," } else { "" }, chunk[0].0, at.join(","));
    }
    out.push_str("},");

    let dragons: Vec<String> = world
        .query::<(&Dragon, &Transform, Option<&Interpolated>, &Health)>()
        .iter(world)
        .map(|(dragon, transform, interpolated, health)| {
            let at = position(transform, interpolated);
            format!(
                "{{\"kind\":\"{:?}\",\"x\":{},\"y\":{},\"health\":{},\"max_health\":{}}}",
                dragon.kind,
                num(at.x),
                num(at.y),
                num(health.current()),
                num(health.max())
            )
        })
        .collect();
    let objectives: Vec<String> = stats
        .objectives
        .0
        .iter()
        .map(|state| {
            let tile = |at: (i32, i32)| format!("[{},{}]", at.0, at.1);
            let tiles = |at: &[(i32, i32)], count: u32| {
                at.iter().take(count as usize).map(|&at| tile(at)).collect::<Vec<_>>().join(",")
            };
            let what = match state.objective {
                Objective::Relic { at } => format!("\"at\":{}", tile(at)),
                Objective::Elite { kind, quirk } => {
                    format!("\"monster\":\"{kind:?}\",\"quirk\":\"{quirk:?}\"")
                }
                Objective::Hunter { kind, .. } => format!("\"monster\":\"{kind:?}\""),
                Objective::Shrine { at, radius, .. } => {
                    format!("\"at\":{},\"radius\":{},\"clock\":{}", tile(at), num(radius), num(state.clock))
                }
                Objective::Beacons { at, count } => {
                    format!("\"at\":[{}],\"lit\":{}", tiles(&at, count), state.lit)
                }
                Objective::Shards { at, count } => {
                    format!("\"at\":[{}],\"found\":{}", tiles(&at, count), state.lit)
                }
                Objective::Captive { at, radius, .. } => {
                    format!("\"at\":{},\"radius\":{},\"clock\":{}", tile(at), num(radius), num(state.clock))
                }
                Objective::Cache { at, radius, kind, .. } => {
                    let roused = state.is_roused();
                    format!(
                        "\"at\":{},\"radius\":{},\"monster\":\"{kind:?}\",\"roused\":{roused}",
                        tile(at),
                        num(radius)
                    )
                }
                Objective::Wisp { at, count } => format!("\"at\":[{}]", tiles(&at, count)),
                Objective::Homecoming { ember, home, radius } => {
                    format!("\"ember\":{},\"home\":{},\"radius\":{}", tile(ember), tile(home), num(radius))
                }
                Objective::Untouched { .. } => format!("\"clock\":{}", num(state.clock)),
                Objective::Frenzy { gap, .. } => format!("\"gap\":{gap},\"clock\":{}", num(state.clock)),
                Objective::Reckoning { minutes } => format!("\"minutes\":{minutes}"),
                Objective::Ascent { level, minutes } => format!("\"level\":{level},\"minutes\":{minutes}"),
                Objective::Cull { at, radius, .. } => {
                    format!("\"at\":{},\"radius\":{}", tile(at), num(radius))
                }
                Objective::Sprint { at, minutes } => format!("\"at\":{},\"minutes\":{minutes}", tile(at)),
                Objective::Purge { kind, minutes, .. } => {
                    format!("\"monster\":\"{kind:?}\",\"minutes\":{minutes}")
                }
                Objective::Wander { .. } => {
                    format!("\"walked\":{}", num(state.clock / emberbound_domain::world::TILE_SIZE))
                }
                Objective::Keen { .. } | Objective::Embers { .. } => String::new(),
            };
            let what = if what.is_empty() { what } else { format!(",{what}") };
            format!(
                "{{\"kind\":\"{:?}\",\"title\":{}{what},\"progress\":{},\"goal\":{},\"failed\":{}}}",
                state.objective.kind(),
                state.title,
                state.progress,
                state.objective.goal(),
                state.failed
            )
        })
        .collect();
    let _ = write!(out, "\"objectives\":[{}],", objectives.join(","));
    let lairs: Vec<String> = stats
        .hunt
        .lairs
        .iter()
        .map(|lair| {
            let state = match lair.state {
                LairState::Quiet => "quiet",
                LairState::Held { .. } => "held",
                LairState::Roused => "roused",
                LairState::Ready { .. } => "ready",
                LairState::Shut => "shut",
            };
            format!(
                "{{\"meal\":\"{:?}\",\"challenge\":\"{:?}\",\"at\":[{},{}],\"state\":\"{state}\"}}",
                lair.meal, lair.challenge, lair.at.0, lair.at.1
            )
        })
        .collect();
    let held: Vec<String> = stats.hunt.held.iter().map(|meal| format!("\"{meal:?}\"")).collect();
    let _ = write!(out, "\"lairs\":[{}],\"meals\":[{}],", lairs.join(","), held.join(","));
    let wishes = world.resource::<RunStats>().wishes;
    if let Some(tree) = wishes.tree {
        let ribbons = [0, 1].map(|index| {
            let (x, y) = tree.ribbon(index, &world.resource::<Tuning>().wishes);
            format!("{{\"wish\":\"{:?}\",\"at\":[{x:.0},{y:.0}]}}", tree.ribbons[index])
        });
        let _ = write!(out, "\"tree\":[{}],", ribbons.join(","));
    }
    if let Some(herd) = stats.herd.now {
        let ((x, y), (a, b)) = (herd.middle, herd.way);
        let _ = write!(out, "\"herd\":{{\"middle\":[{x:.0},{y:.0}],\"way\":[{a:.2},{b:.2}]}},");
    }
    if let Some((x, y)) = stats.shade.stone {
        let _ = write!(out, "\"balbal\":[{x:.0},{y:.0}],");
    }
    if let Some((year, _)) = wishes.year {
        let _ = write!(out, "\"year\":\"{year:?}\",");
    }
    if let Some(grudge) = stats.grudge.foe {
        let RunGrudge { arrived, settled, .. } = stats.grudge;
        let _ = write!(
            out,
            "\"grudge\":{{\"monster\":\"{:?}\",\"name\":\"{:?}\",\"arrived\":{arrived},\"settled\":{settled}}},",
            grudge.kind, grudge.name
        );
    }
    let merchant = world.query::<(&Merchant, &Transform, Option<&Interpolated>)>().iter(world).next().map_or(
        "null".to_owned(),
        |(merchant, transform, interpolated)| {
            let at = position(transform, interpolated);
            format!(
                "{{\"x\":{},\"y\":{},\"errand\":\"{:?}\",\"ware\":\"{:?}\",\"price\":{}}}",
                num(at.x),
                num(at.y),
                merchant.errand,
                merchant.call.ware,
                merchant.call.price
            )
        },
    );
    let _ = write!(out, "\"merchant\":{merchant},");
    let next = stats.next_dragon.map_or("null".to_owned(), |kind| format!("\"{kind:?}\""));
    let _ = write!(
        out,
        "\"dragons\":[{}],\"stats\":{{\"elapsed\":{},\"kills\":{},\"dragons_slain\":{},\"lure_progress\":{},\"next_dragon\":{next},\"purse\":{},\"gold_spent\":{},\"perfect_dodges\":{},\"crashes\":{},\"duets\":{},\"rides\":{}}}}}",
        dragons.join(","),
        num(stats.elapsed),
        stats.kills,
        stats.dragons_slain,
        num(stats.lure_progress),
        stats.purse(),
        stats.gold_spent,
        stats.perfect_dodges,
        stats.crashes,
        stats.duets,
        stats.rides,
    );
    out
}

/// A hash of everything a run has decided: screen, seed, the hero's
/// progress and stats, gameplay positions and health of every actor, the
/// run stats and the state of the run's rng. Floats are hashed by their
/// bits, so two runs agree only if they played out exactly the same.
///
/// A pause counts as fighting: pausing never changes a run, so a replay
/// (which never pauses) of a run saved while paused still matches.
pub fn state_hash(world: &mut World) -> u64 {
    let (state, phase) = screen(world);
    let phase = phase.map(|phase| if phase == RunPhase::Paused { RunPhase::Fighting } else { phase });
    let mut text = format!(
        "{state:?} {phase:?} {} {:?} {:?} {:?}\n",
        world.resource::<RunSeed>().current,
        world.resource::<HeroState>().progress,
        world.resource::<HeroState>().stats,
        world.resource::<GameRng>(),
    );
    let stats = world.resource::<RunStats>().clone();
    let _ = writeln!(
        text,
        "{} {} {} {} {:?}",
        stats.elapsed.to_bits(),
        stats.kills,
        stats.dragons_slain,
        stats.lure_progress.to_bits(),
        stats.next_dragon
    );
    let mut actors: Vec<String> = world
        .query::<(&Transform, Option<&Interpolated>, &Health, Option<&Monster>, Option<&Dragon>, Has<Player>)>()
        .iter(world)
        .map(|(transform, interpolated, health, monster, dragon, player)| {
            let at = position(transform, interpolated);
            format!(
                "{:?} {:?} {player} {} {} {} {}",
                monster.map(|m| m.kind),
                dragon.map(|d| d.kind),
                at.x.to_bits(),
                at.y.to_bits(),
                health.current().to_bits(),
                health.max().to_bits()
            )
        })
        .collect();
    actors.sort();
    for actor in actors {
        text.push_str(&actor);
        text.push('\n');
    }
    fnv1a(text.as_bytes())
}

/// 64-bit FNV-1a: stable across builds and platforms, unlike `std`'s hasher.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use emberbound_domain::command::Intent;
    use emberbound_domain::math;
    use emberbound_domain::scenario::Scenario;

    use super::*;

    fn script() -> Vec<Command> {
        let walk = |x, y| Intent { movement: (x, y), attack: true, ..Default::default() };
        let mut script = vec![
            Command::Hold { intent: walk(1.0, 0.0), ticks: 600 },
            Command::Intent(Intent { dash: true, ..walk(0.0, 1.0) }),
            Command::Hold { intent: walk(0.0, 1.0), ticks: 600 },
        ];
        script.extend((0..10).map(|_| Command::ChooseBoon { index: 0 }));
        script
    }

    fn simulate(seed: u64, dump_every: Option<u64>) -> (Outcome, Vec<String>) {
        let mut lines = Vec::new();
        let options = Options { seed, ticks: None, dump_every, tuning: None };
        let outcome = run(&script(), &options, &mut |line| lines.push(line.to_owned()));
        (outcome, lines)
    }

    #[test]
    fn the_same_script_and_seed_give_the_same_hash() {
        let (first, lines) = simulate(42, Some(300));
        assert_eq!(simulate(42, None).0, first, "dumps change nothing");
        assert_ne!(simulate(43, None).0.hash, first.hash, "another seed, another run");
        assert!(first.ticks >= 1201, "every tick of the script was played: {}", first.ticks);
        assert!(lines.iter().any(|line| line.contains("\"event\":\"run_start\"")), "{lines:?}");
        let dumps = lines.iter().filter(|line| line.contains("\"dump\":")).count();
        assert_eq!(dumps as u64, first.ticks.div_ceil(300), "one every 300 ticks and one at the end");
    }

    #[test]
    fn a_dump_is_one_line_of_balanced_json() {
        let (_, lines) = simulate(5, Some(600));
        for line in &lines {
            assert!(!line.contains('\n'));
            assert!(line.starts_with('{') && line.ends_with('}'), "{line}");
            let depth = line.chars().try_fold(0i32, |depth, c| {
                let depth = depth + i32::from(c == '{' || c == '[') - i32::from(c == '}' || c == ']');
                (depth >= 0).then_some(depth)
            });
            assert_eq!(depth, Some(0), "{line}");
        }
        let last = lines.last().unwrap();
        for key in
            ["\"hero\":", "\"level\":", "\"monster_count\":", "\"dragons\":", "\"stats\":", "\"elapsed\":"]
        {
            assert!(last.contains(key), "{key} missing from {last}");
        }
    }

    #[test]
    fn a_tick_limit_stops_early() {
        let options = Options { seed: 1, ticks: Some(50), dump_every: None, tuning: None };
        assert_eq!(run(&script(), &options, &mut |_| {}).ticks, 50);
    }

    #[test]
    fn edited_tuning_data_changes_the_run() {
        // Each edit must change this seed's run. (On seed 7 the rarer
        // commons happen to offer the same first pick within these 20 s.)
        let options = |tuning| Options { seed: 3, ticks: Some(1200), dump_every: None, tuning };
        // Embers up front, so boons are offered whatever the opening brings.
        let script = || {
            let mut with_embers = vec![Command::GrantEmbers { amount: 60 }];
            with_embers.extend(script());
            with_embers
        };
        let shipped = run(&script(), &options(None), &mut |_| {});
        let edited = emberbound_domain::bestiary::SHIPPED_BESTIARY.replace("speed: 34.0", "speed: 20.0");
        let tables = Tables::with_files(|file| {
            (file == emberbound_domain::tuning::BESTIARY_FILE).then(|| edited.clone())
        })
        .unwrap();
        assert_eq!(run(&script(), &options(Some(Tables::shipped())), &mut |_| {}), shipped);
        assert_ne!(run(&script(), &options(Some(tables)), &mut |_| {}).hash, shipped.hash);
        let edited = emberbound_domain::encounter::SHIPPED_PACING.replace("base: 1.4", "base: 0.5");
        let tables = Tables::with_files(|file| {
            (file == emberbound_domain::tuning::DIRECTOR_FILE).then(|| edited.clone())
        })
        .unwrap();
        assert_ne!(run(&script(), &options(Some(tables)), &mut |_| {}).hash, shipped.hash);
        let edited =
            emberbound_domain::boons::SHIPPED_BOONS.replace("common: (base: 60.0", "common: (base: 0.1");
        let tables = Tables::with_files(|file| {
            (file == emberbound_domain::tuning::BOONS_FILE).then(|| edited.clone())
        })
        .unwrap();
        assert_ne!(run(&script(), &options(Some(tables)), &mut |_| {}).hash, shipped.hash);
        let edited =
            emberbound_domain::roster::SHIPPED_ROSTER.replace("move_speed: 78.0", "move_speed: 90.0");
        let tables = Tables::with_files(|file| {
            (file == emberbound_domain::tuning::HEROES_FILE).then(|| edited.clone())
        })
        .unwrap();
        assert_ne!(run(&script(), &options(Some(tables)), &mut |_| {}).hash, shipped.hash);
    }

    /// Every scenario in `scenarios/` holds. Add a file there to add one.
    #[test]
    fn every_scenario_passes() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenarios");
        let mut files: Vec<_> = std::fs::read_dir(&dir)
            .expect("scenarios/")
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "ron"))
            .collect();
        files.sort();
        assert!(files.len() >= 3, "{files:?}");
        let mut report = String::new();
        let mut played = std::collections::BTreeMap::new();
        for file in &files {
            let text = std::fs::read_to_string(file).unwrap();
            let scenario =
                Scenario::from_ron(&text).unwrap_or_else(|error| panic!("{}: {error}", file.display()));
            let run = play_scenario(&scenario, None);
            for failure in run.failures {
                report.push_str(&format!("{}\n{failure}\n", file.display()));
            }
            played.insert(file.file_name().unwrap().to_string_lossy().into_owned(), run.outcome);
        }
        assert!(report.is_empty(), "scenarios failed:\n{report}");

        // The black-box check: every scenario still ends as kept.
        let kept = read_outcomes(&std::fs::read_to_string(dir.join(OUTCOMES_FILE)).unwrap_or_default());
        let (mut changes, _machine_sensitive) = outcome_changes(&kept, &played);
        changes.extend(
            kept.keys()
                .filter(|name| !played.contains_key(name.trim_start_matches(LOOSE)))
                .map(|name| format!("{name}: no such scenario any more")),
        );
        assert!(
            changes.is_empty(),
            "scenario outcomes changed. If the change is meant, check each makes sense, run \
             `scripts/sim.sh --check --bless` and commit scenarios/{OUTCOMES_FILE}:\n{}",
            changes.join("\n")
        );
    }

    /// The weapons and signatures that no scenario covers. A scenario
    /// covers its weapon (the `weapon:` it names, or its hero's starting
    /// weapon) and, if any of its intents dashes, its hero's signature.
    fn coverage_gaps<'a>(scenarios: impl IntoIterator<Item = &'a Scenario>) -> Vec<String> {
        use emberbound_domain::profile::{HeroId, Profile};
        use emberbound_domain::roster::WeaponId;

        let mut weapons = std::collections::HashSet::new();
        let mut signatures = std::collections::HashSet::new();
        for scenario in scenarios {
            let hero = scenario.loadout.map_or(Profile::default().selected.hero, |(hero, ..)| hero);
            // As the run plays it: a weapon outside the hero's armory is
            // swapped for their starting one.
            let wielded = scenario.weapon.filter(|weapon| hero.armory().contains(weapon));
            weapons.insert(wielded.unwrap_or(hero.starting_weapon()));
            let dashes = scenario.commands.iter().any(|command| match command {
                Command::Intent(intent) | Command::Hold { intent, .. } => intent.dash,
                _ => false,
            });
            if dashes {
                signatures.insert(hero.signature());
            }
        }
        let mut gaps: Vec<String> = WeaponId::ALL
            .iter()
            .filter(|weapon| !weapons.contains(*weapon))
            .map(|weapon| format!("no scenario plays the {weapon:?}"))
            .collect();
        let mut missing = Vec::new();
        for signature in HeroId::ALL.iter().map(|hero| hero.signature()) {
            if !signatures.contains(&signature) && !missing.contains(&signature) {
                missing.push(signature);
            }
        }
        gaps.extend(missing.iter().map(|signature| format!("no scenario dashes with the {signature:?}")));
        gaps
    }

    fn committed_scenarios() -> Vec<Scenario> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenarios");
        let mut scenarios = Vec::new();
        for entry in std::fs::read_dir(&dir).expect("scenarios/") {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "ron") {
                let text = std::fs::read_to_string(&path).unwrap();
                scenarios.push(
                    Scenario::from_ron(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display())),
                );
            }
        }
        scenarios
    }

    /// Every weapon and every hero's signature has a scenario (#160): a new
    /// one needs its own, or a regression in it would pass CI.
    #[test]
    fn every_weapon_and_signature_has_a_scenario() {
        let gaps = coverage_gaps(&committed_scenarios());
        assert!(gaps.is_empty(), "add a scenario for each:\n{}", gaps.join("\n"));
    }

    /// The coverage check names what removed scenarios left uncovered: the
    /// Warrior's Dash, and the Spear.
    #[test]
    fn a_weapon_or_signature_without_a_scenario_is_named() {
        use emberbound_domain::profile::HeroId;
        use emberbound_domain::roster::WeaponId;

        let without_warriors: Vec<_> = committed_scenarios()
            .into_iter()
            .filter(|scenario| {
                let hero = scenario.loadout.map(|(hero, ..)| hero);
                hero != Some(HeroId::Warrior) && scenario.weapon != Some(WeaponId::Longsword)
            })
            .collect();
        let gaps = coverage_gaps(&without_warriors);
        assert!(gaps.iter().any(|gap| gap.contains("Dash")), "{gaps:?}");

        let without_spears: Vec<_> = committed_scenarios()
            .into_iter()
            .filter(|scenario| scenario.weapon != Some(WeaponId::Spear))
            .collect();
        let gaps = coverage_gaps(&without_spears);
        assert_eq!(gaps, vec!["no scenario plays the Spear".to_owned()]);
    }

    #[test]
    fn a_failure_names_the_tick_the_expectation_and_the_state() {
        let scenario = Scenario::from_ron(
            r#"(seed: 3, ticks: 120, expect: [
                At(tick: 60, dragons: 2, screen: "InRun"),
                Event(name: "run_end"),
                At(tick: 500),
            ])"#,
        )
        .unwrap();
        let failures = run_scenario(&scenario);
        assert_eq!(failures.len(), 3, "{failures:#?}");
        assert_eq!(failures[0].tick, 60);
        assert_eq!(failures[0].problems, ["dragons are [], expected 2"]);
        let text = failures[0].to_string();
        assert!(text.starts_with("at tick 60: At("), "{text}");
        assert!(text.contains("state: {\"state\":\"InRun\""), "{text}");
        assert!(failures[1].problems[0].contains("run_end"));
        assert!(failures[2].problems[0].contains("past the scenario"));
    }

    /// Plays like a person at the keyboard would: the devices' intent
    /// changes from frame to frame, frames run 0, 1 or 2 steps, a cheat
    /// lands now and then and every offer gets a pick. Then the recording
    /// is saved as the game would, and played back.
    fn record_and_replay(frames: usize, doom: bool) -> (u64, u64, Replay) {
        record_and_replay_wearing(&[], frames, doom)
    }

    /// [`record_and_replay`] with `gear` worn into the run.
    fn record_and_replay_wearing(gear: &[GearId], frames: usize, doom: bool) -> (u64, u64, Replay) {
        record_and_replay_from(&Start { gear: gear.to_vec(), ..Start::default() }, frames, doom)
    }

    /// What the profile brings into a recorded run.
    #[derive(Default)]
    struct Start {
        gear: Vec<GearId>,
        forge: Vec<ForgeNode>,
        gold: u64,
    }

    /// [`record_and_replay`] from a profile holding `start`. A fall that
    /// offers the revive takes it.
    fn record_and_replay_from(start: &Start, frames: usize, doom: bool) -> (u64, u64, Replay) {
        use bevy::time::TimeUpdateStrategy;
        use emberbound_core::RunPhase;

        let mut app = if start.gear.is_empty() && start.forge.is_empty() && start.gold == 0 {
            crate::headless_app(11)
        } else {
            let mut app = crate::headless_gameplay();
            pick_fixture(&mut app, Loadout::default(), &start.gear, &start.forge);
            app.world_mut().resource_mut::<PlayerProfile>().gold = start.gold;
            app.world_mut().resource_mut::<CommandQueue>().push_back(Command::StartRun { seed: Some(11) });
            for _ in 0..10 {
                if screen(app.world()).0 == GameState::InRun {
                    break;
                }
                app.update();
            }
            assert_eq!(screen(app.world()).0, GameState::InRun);
            app
        };
        let step = app.world().resource::<Time<Fixed>>().timestep();
        let pacing = [0.7, 1.3, 2.0, 0.4, 1.0];
        for frame in 0..frames {
            let angle = frame as f32 * 0.05;
            let phase = app.world().get_resource::<State<RunPhase>>().map(|phase| *phase.get());
            let mut queue = app.world_mut().resource_mut::<CommandQueue>();
            queue.set_live(Intent {
                movement: (math::cos(angle), math::sin(angle)),
                attack: frame % 7 != 0,
                dash: frame % 97 == 0,
                aim: (frame % 3 == 0).then_some((math::sin(angle), math::cos(angle))),
            });
            if frame % 400 == 10 {
                queue.push_back(Command::SpawnHorde { count: 15 });
            }
            if !doom && frame % 120 == 0 {
                queue.push_back(Command::Heal);
            }
            if doom && frame == 300 {
                queue.push_back(Command::SetHealth { value: 1.0 });
                queue.push_back(Command::SpawnHorde { count: 60 });
            }
            if phase == Some(RunPhase::ChoosingBoon) && !queue.has_waiting(&Command::ChooseBoon { index: 0 })
            {
                queue.push_back(Command::ChooseBoon { index: frame % 3 });
            }
            if phase == Some(RunPhase::Fallen) && !queue.has_waiting(&Command::Revive) {
                queue.push_back(Command::Revive);
            }
            app.insert_resource(TimeUpdateStrategy::ManualDuration(
                step.mul_f64(pacing[frame % pacing.len()]),
            ));
            app.update();
        }
        let world = app.world_mut();
        let live = state_hash(world);
        let recorded = world.resource::<crate::commands::RunRecording>().replay(Some(live));
        let text = recorded.to_ron();
        let replay = Replay::from_ron(&text, crate::GAME_VERSION).expect("a saved replay reads back");
        let (replayed, _) = play_replay(&replay).expect("the replay plays");
        (live, replayed, replay)
    }

    #[test]
    fn a_recorded_run_replays_to_the_same_state() {
        let (live, replayed, replay) = record_and_replay(1500, false);
        assert!(replay.steps > 1000, "{} steps", replay.steps);
        assert!(replay.commands.iter().any(|c| matches!(c, Command::SpawnHorde { .. })));
        assert!(
            replay.commands.iter().any(|c| matches!(c, Command::ChooseBoon { .. })),
            "offers were answered"
        );
        assert_eq!(format!("{replayed:016x}"), format!("{live:016x}"));
    }

    #[test]
    fn a_run_recorded_with_gear_replays_to_the_same_state() {
        let gear = [GearId::AlazarSignet, GearId::WyrmheartAmulet, GearId::SwiftBoots, GearId::FuryBracers];
        let (live, replayed, replay) = record_and_replay_wearing(&gear, 600, false);
        assert_eq!(replay.gear, gear, "recorded in slot order");
        assert_eq!(format!("{replayed:016x}"), format!("{live:016x}"));
        // And the gear makes a difference: the same start without it is
        // another state (before a level-up, which the bare run would not
        // answer the same).
        let start = replay.truncated(30);
        let geared = play_replay(&start).expect("the replay plays").0;
        let bare = play_replay(&Replay { gear: vec![], ..start }).expect("the replay plays").0;
        assert_ne!(bare, geared);
    }

    #[test]
    fn a_run_recorded_with_a_forge_build_replays_to_the_same_state() {
        let forge = vec![ForgeNode::BladeEdge, ForgeNode::HearthVigor, ForgeNode::EmberCoin];
        let start = Start { forge: forge.clone(), ..Start::default() };
        let (live, replayed, replay) = record_and_replay_from(&start, 600, false);
        assert_eq!(replay.forge, forge);
        assert_eq!(format!("{replayed:016x}"), format!("{live:016x}"));
        // And the ranks make a difference: the same start without them is
        // another state.
        let opening = replay.truncated(30);
        let strong = play_replay(&opening).expect("the replay plays").0;
        let weak = play_replay(&Replay { forge: vec![], ..opening }).expect("the replay plays").0;
        assert_ne!(weak, strong);
    }

    #[test]
    fn a_recorded_revive_replays_to_the_same_end() {
        let start = Start { gold: 10_000, ..Start::default() };
        let (live, replayed, replay) = record_and_replay_from(&start, 900, true);
        assert_eq!(replay.gold, 10_000);
        assert!(replay.commands.contains(&Command::Revive), "the fall was offered the revive and took it");
        assert_eq!(format!("{replayed:016x}"), format!("{live:016x}"));
        // With an empty wallet the fall offers nothing, so the revive
        // never comes and the replay stalls or ends elsewhere.
        let broke = play_replay(&Replay { gold: 0, ..replay });
        assert!(!matches!(broke, Ok((hash, _)) if hash == live), "the wallet decides the revive");
    }

    /// A realm cleared before sends its first bosses in another order, seed by
    /// seed (#605); a first visit and a daily keep the listed one.
    #[test]
    fn a_cleared_realm_changes_the_order_of_its_bosses() {
        use emberbound_domain::profile::RealmId;
        let first = |cleared: bool, daily: Option<u32>, seed: u64| {
            let mut app = crate::headless_gameplay();
            if cleared {
                app.world_mut().resource_mut::<PlayerProfile>().open_trials(RealmId::Emberwood, 1);
            }
            app.world_mut().resource_mut::<DailyRun>().day = daily;
            let start = Command::StartRun { seed: Some(seed) };
            app.world_mut().resource_mut::<CommandQueue>().push_back(start);
            for _ in 0..5 {
                app.update();
            }
            app.world().resource::<RunStats>().next_dragon.expect("a boss is lured")
        };
        let seen = |cleared, daily| {
            let mut bosses: Vec<_> = (1..12).map(|seed| first(cleared, daily, seed)).collect();
            bosses.dedup();
            bosses.len()
        };
        assert_eq!(seen(false, None), 1, "a first visit");
        assert_eq!(seen(true, Some(1)), 1, "a daily");
        assert!(seen(true, None) > 1, "cleared before");
    }

    #[test]
    fn a_replay_wears_the_belt_it_records() {
        use emberbound_domain::potions::PotionId;
        use emberbound_domain::profile::{DragonId, HeroId, RealmId};
        let replay = Replay {
            version: crate::GAME_VERSION.to_owned(),
            seed: 11,
            loadout: (HeroId::Warrior, DragonId::Cinder, RealmId::Emberwood),
            weapon: None,
            gear: vec![],
            forge: vec![],
            belt: vec![None, Some(PotionId::HealingDraught), None],
            grudge: None,
            year: None,
            shade: None,
            hearts: 0,
            gold: 0,
            trial: 0,
            cleared: false,
            daily: None,
            steps: 12,
            hash: None,
            commands: vec![
                Command::SetHealth { value: 20.0 },
                Command::Wait { ticks: 1 },
                Command::Wait { ticks: 11 },
            ],
        };
        let (drunk, dump) = play_replay(&replay).expect("the replay plays");
        assert!(dump.contains("\"health\":60"), "healed: {dump}");
        assert_eq!(play_replay(&replay).unwrap().0, drunk, "the same every time");
        let (dry, _) = play_replay(&Replay { belt: vec![], ..replay }).unwrap();
        assert_ne!(dry, drunk, "no belt, no potion");
    }

    #[test]
    fn a_replay_brings_the_grudge_it_records() {
        use emberbound_domain::bestiary::MonsterKind;
        use emberbound_domain::grudge::{Grudge, GrudgeName};
        let mut commands = Vec::new();
        // Only healed, never smiting: enough kills would lure a boss, and the
        // grudge elite waits for one to fall.
        for _ in 0..66 {
            commands.extend([Command::Heal, Command::Wait { ticks: 90 }]);
        }
        // Level-ups are answered whenever they come.
        commands.extend([Command::ChooseBoon { index: 0 }; 60]);
        let grudge = Grudge { kind: MonsterKind::Yeti, name: GrudgeName::Kindar };
        let (live, recorded) = {
            let mut app = crate::headless_gameplay();
            app.world_mut().resource_mut::<PlayerProfile>().grudge = Some(grudge);
            let mut queue = app.world_mut().resource_mut::<CommandQueue>();
            queue.push_back(Command::StartRun { seed: Some(5) });
            queue.extend(commands);
            for _ in 0..5_800 {
                app.update();
            }
            assert!(app.world().resource::<RunStats>().grudge.arrived, "{}", dump(app.world_mut()));
            let hash = state_hash(app.world_mut());
            (hash, app.world().resource::<crate::commands::RunRecording>().replay(Some(hash)))
        };
        assert_eq!(recorded.grudge, Some(grudge));
        let read = Replay::from_ron(&recorded.to_ron(), crate::GAME_VERSION).unwrap();
        assert_eq!(play_replay(&read).unwrap().0, live);
        // Another run may level up at other times than the recorded picks.
        if let Ok((without, _)) = play_replay(&Replay { grudge: None, ..read }) {
            assert_ne!(without, live, "without it another run");
        }
    }

    #[test]
    fn a_run_passes_in_its_year_and_replays_in_it() {
        let play = |runs: u32, day: Option<u32>| {
            let mut app = crate::headless_gameplay();
            app.world_mut().resource_mut::<PlayerProfile>().stats.runs = runs;
            app.world_mut().resource_mut::<DailyRun>().day = day;
            let mut queue = app.world_mut().resource_mut::<CommandQueue>();
            queue.push_back(Command::StartRun { seed: Some(5) });
            queue.extend([Command::Heal, Command::Wait { ticks: 300 }]);
            for _ in 0..320 {
                app.update();
            }
            let year = app.world().resource::<RunStats>().wishes.year.map(|(year, _)| year);
            let hash = state_hash(app.world_mut());
            (year, hash, app.world().resource::<crate::commands::RunRecording>().replay(Some(hash)))
        };
        let runs = Tuning::default().calendar.runs_before(Year::Horse);
        let (year, live, recorded) = play(runs, None);
        assert_eq!((year, recorded.year), (Some(Year::Horse), Some(Year::Horse)));
        let read = Replay::from_ron(&recorded.to_ron(), crate::GAME_VERSION).unwrap();
        assert_eq!(play_replay(&read).unwrap().0, live);
        assert_eq!(play(0, None).0, None, "a player's first runs have none");
        assert_eq!(play(runs, Some(20_000)).0, None, "nor has a daily");
    }

    #[test]
    fn a_recorded_death_replays_to_the_same_end() {
        let (live, replayed, replay) = record_and_replay(900, true);
        assert!(replay.commands.contains(&Command::SetHealth { value: 1.0 }));
        assert_eq!(format!("{replayed:016x}"), format!("{live:016x}"));
    }

    #[test]
    fn recording_costs_well_under_a_tenth_of_a_millisecond_per_frame() {
        use emberbound_domain::replay::Recorder;
        // A frame runs at most a few steps; time ten minutes of them.
        let mut recorder = Recorder::default();
        let started = std::time::Instant::now();
        for step in 0..36_000u32 {
            let angle = step as f32 * 0.01;
            recorder.step(Intent {
                movement: (math::cos(angle), math::sin(angle)),
                attack: step % 5 != 0,
                ..Default::default()
            });
        }
        let per_step = started.elapsed().as_secs_f64() * 1000.0 / 36_000.0;
        println!("recording: {:.6} ms per step", per_step);
        assert!(per_step < 0.01, "{per_step} ms per step");
    }

    /// Every replay committed in `scenarios/replays/` (runs played in the
    /// real game) plays back to the state the game recorded.
    #[test]
    fn every_committed_replay_reproduces_its_run() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenarios/replays");
        let mut files: Vec<_> = std::fs::read_dir(&dir)
            .expect("scenarios/replays/")
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "ron"))
            .collect();
        files.sort();
        assert!(!files.is_empty(), "no committed replay in {}", dir.display());
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap();
            let replay = Replay::from_ron(&text, crate::GAME_VERSION)
                .unwrap_or_else(|error| panic!("{}: {error}", file.display()));
            let (hash, dump) =
                play_replay(&replay).unwrap_or_else(|error| panic!("{}: {error}", file.display()));
            assert_eq!(
                Some(format!("{hash:016x}")),
                replay.hash,
                "{} ended in another state than the game recorded:\n{dump}",
                file.display()
            );
        }
    }

    #[derive(Component)]
    struct Nudge;

    /// Reshuffles monsters between tables the way presentation does when it
    /// adds and removes its own components, without touching gameplay data.
    fn reshuffle(
        mut frame: Local<u32>,
        monsters: Query<(Entity, Has<Nudge>), With<Monster>>,
        mut commands: Commands,
    ) {
        *frame += 1;
        for (i, (entity, nudged)) in monsters.iter().enumerate() {
            if (i as u32 + *frame).is_multiple_of(5) {
                if nudged {
                    commands.entity(entity).remove::<Nudge>();
                } else {
                    commands.entity(entity).insert(Nudge);
                }
            }
        }
    }

    /// A healed hero walking a square for 40 s, with monsters reshuffled
    /// between tables every frame if `shuffle`.
    fn probe_run(shuffle: bool) -> String {
        let mut app = crate::headless_app(11);
        if shuffle {
            app.add_systems(Update, reshuffle);
        }
        let mut queue = app.world_mut().resource_mut::<CommandQueue>();
        for i in 0..20 {
            let side = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][i % 4];
            queue.push_back(Command::Heal);
            queue.push_back(Command::Hold {
                intent: Intent { movement: side, attack: true, ..Default::default() },
                ticks: 120,
            });
        }
        queue.extend((0..20).map(|_| Command::ChooseBoon { index: 0 }));
        for _ in 0..2400 {
            app.update();
        }
        let world = app.world_mut();
        format!("{:016x}\n{}", state_hash(world), dump(world))
    }

    /// Presentation adds and removes its own components on gameplay
    /// entities, which moves them between tables and changes the order
    /// queries visit them in. A run must not depend on that order, or the
    /// game and its headless replay would part ways.
    #[test]
    fn a_run_does_not_depend_on_which_table_its_monsters_are_in() {
        let plain = probe_run(false);
        let shuffled = probe_run(true);
        assert_eq!(plain.lines().next(), shuffled.lines().next(), "\nplain: {plain}\nshuffled: {shuffled}");
    }

    #[test]
    fn a_pause_does_not_change_the_state_hash() {
        use emberbound_core::RunPhase;
        let mut app = crate::headless_app(4);
        for _ in 0..30 {
            app.update();
        }
        let fighting = state_hash(app.world_mut());
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::ZERO));
        app.world_mut().resource_mut::<NextState<RunPhase>>().set(RunPhase::Paused);
        app.update();
        assert_eq!(*app.world().resource::<State<RunPhase>>().get(), RunPhase::Paused);
        assert_eq!(state_hash(app.world_mut()), fighting);
    }

    #[test]
    fn steps_are_timed_overall_and_per_set() {
        let options = Options { seed: 2, ticks: Some(120), dump_every: None, tuning: None };
        let (timed, times) = run_timed(&script(), &options, true, &mut |_| {});
        assert_eq!(timed.ticks, 120);
        // Overall timing adds no system: the run is exactly the untimed one.
        let untimed = run(&script(), &options, &mut |_| {});
        assert_eq!(run_timed(&script(), &options, false, &mut |_| {}).0, untimed);
        assert!(times.ticks.len() > 100 && times.ticks.iter().all(|spent| *spent > 0.0), "{times:?}");
        assert_eq!(times.sets.len(), GameSet::ALL.len());
        assert!(times.sets.iter().all(|(_, spent)| spent.len() == times.ticks.len()));
        let total: f64 = times.ticks.iter().sum();
        let sets: f64 = times.sets.iter().flat_map(|(_, spent)| spent).sum();
        assert!(sets > 0.0 && sets < total, "sets {sets} within steps {total}");
        let json = times.to_json();
        assert!(
            json.starts_with("{\"tick_time\":{\"unit\":\"us\",\"ticks\":")
                && json.contains("\"Resolve\":{\"p50\":"),
            "{json}"
        );
        assert!(times.markdown("t").contains("| Movement |"));
        assert!(!run_timed(&script(), &options, false, &mut |_| {}).1.to_json().contains("sets"));
    }

    #[test]
    fn spreads_use_nearest_rank() {
        let values: Vec<f64> = (1..=100).map(f64::from).collect();
        let spread = Spread::of(&values);
        assert_eq!(
            (spread.p50, spread.p95, spread.p99, spread.worst, spread.mean),
            (50.0, 95.0, 99.0, 100.0, 50.5)
        );
        assert_eq!(Spread::of(&[]).worst, 0.0);
    }
}
