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
use emberbound_core::{
    AnalyticsSink, CommandQueue, Dragon, GameRng, GameState, Health, HeroState, Interpolated, Monster,
    Player, RunPhase, RunSeed, RunStats,
};
use emberbound_domain::analytics::{Analytics, GameEvent, boon_slug};
use emberbound_domain::boons::Boon;
use emberbound_domain::command::Command;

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
}

/// What a finished simulation reports.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub ticks: u64,
    pub hash: u64,
}

/// Plays `script` from a fresh run and writes JSON lines to `out`.
pub fn run(script: &[Command], options: &Options, out: &mut impl FnMut(&str)) -> Outcome {
    let recorder = Recorder::default();
    let mut app = crate::headless_gameplay();
    app.insert_resource(AnalyticsSink(Box::new(recorder.clone())));
    let mut queue = app.world_mut().resource_mut::<CommandQueue>();
    queue.push_back(Command::StartRun { seed: Some(options.seed) });
    queue.extend(script.iter().copied());

    let mut tick = 0;
    let mut started = false;
    loop {
        app.update();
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
    Outcome { ticks: tick, hash: state_hash(world) }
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
    let stats = *world.resource::<RunStats>();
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
    let _ = write!(
        out,
        "\"level\":{},\"xp\":{},\"boons\":{{{}}}}},",
        hero.progress.level(),
        hero.progress.xp(),
        boons.join(",")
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
    let next = stats.next_dragon.map_or("null".to_owned(), |kind| format!("\"{kind:?}\""));
    let _ = write!(
        out,
        "\"dragons\":[{}],\"stats\":{{\"elapsed\":{},\"kills\":{},\"dragons_slain\":{},\"lure_progress\":{},\"next_dragon\":{next}}}}}",
        dragons.join(","),
        num(stats.elapsed),
        stats.kills,
        stats.dragons_slain,
        num(stats.lure_progress),
    );
    out
}

/// A hash of everything a run has decided: screen, seed, the hero's
/// progress and stats, gameplay positions and health of every actor, the
/// run stats and the state of the run's rng. Floats are hashed by their
/// bits, so two runs agree only if they played out exactly the same.
pub fn state_hash(world: &mut World) -> u64 {
    let (state, phase) = screen(world);
    let mut text = format!(
        "{state:?} {phase:?} {} {:?} {:?} {:?}\n",
        world.resource::<RunSeed>().current,
        world.resource::<HeroState>().progress,
        world.resource::<HeroState>().stats,
        world.resource::<GameRng>(),
    );
    let stats = *world.resource::<RunStats>();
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
        let options = Options { seed, ticks: None, dump_every };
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
        let options = Options { seed: 1, ticks: Some(50), dump_every: None };
        assert_eq!(run(&script(), &options, &mut |_| {}).ticks, 50);
    }
}
