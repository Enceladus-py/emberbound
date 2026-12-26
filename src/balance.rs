//! Balance runs: bots play many seeded runs headless (one app per thread)
//! and the results are summed up as a Markdown report and per-run CSV, so a
//! tuning change can be measured before and after (`sim balance`).
//!
//! A run is played by a [`Bot`]: a movement [`Policy`] and a [`BoonPolicy`],
//! with the default loadout or a [`Pick`] of hero, weapon and dragon friend,
//! in the first realm or one of the [`Plan`]'s realms, and the plan's gear
//! worn (none by default).
//! Everything is deterministic: the same bots, picks, seeds and tuning data
//! give the same report, whatever the number of threads.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::prelude::*;
use emberbound_core::{
    AnalyticsSink, BoonOffer, CommandQueue, Dragon, GameState, Health, HeroState, Interpolated, Monster,
    Player, PlayerProfile, RunPhase, RunSeed, RunStats, Tuning,
};
use emberbound_domain::analytics::{GameEvent, RunOutcome, boon_slug};
use emberbound_domain::bestiary::BossKind;
use emberbound_domain::boons::Boon;
use emberbound_domain::bot::{BoonPolicy, Pilot, Policy, Sight};
use emberbound_domain::command::Command;
use emberbound_domain::gear::{Equipped, GearId};
use emberbound_domain::hunt::LairState;
use emberbound_domain::profile::{DragonId, HeroId, Loadout, RealmId};
use emberbound_domain::roster::WeaponId;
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

/// A hero, weapon and dragon friend to play a balance run with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pick {
    pub hero: HeroId,
    /// A weapon from the hero's armory.
    pub weapon: WeaponId,
    pub dragon: DragonId,
}

impl Pick {
    /// `warrior:spear`, or `warrior:spear:rime` with another dragon than the
    /// default.
    pub fn label(&self) -> String {
        if self.dragon == DragonId::default() {
            format!("{}:{}", self.hero.slug(), self.weapon.slug())
        } else {
            format!("{}:{}:{}", self.hero.slug(), self.weapon.slug(), self.dragon.slug())
        }
    }

    /// Reads `hero:weapon` or `hero:weapon:dragon`; the weapon must be in
    /// the hero's armory.
    pub fn parse(text: &str) -> Result<Pick, String> {
        let mut parts = text.trim().split(':').map(str::trim);
        let (hero, weapon, dragon) = (parts.next(), parts.next(), parts.next());
        let (Some(hero), Some(weapon), None) = (hero, weapon, parts.next()) else {
            return Err(format!("loadout {text:?} should be hero:weapon or hero:weapon:dragon"));
        };
        let hero = HeroId::from_slug(hero).ok_or(format!("unknown hero {hero:?} in loadout {text:?}"))?;
        let weapon = WeaponId::from_slug(weapon)
            .filter(|weapon| hero.armory().contains(weapon))
            .ok_or(format!("{weapon:?} is not a {} weapon (loadout {text:?})", hero.slug()))?;
        let dragon = match dragon {
            Some(dragon) => {
                DragonId::from_slug(dragon).ok_or(format!("unknown dragon {dragon:?} in loadout {text:?}"))?
            }
            None => DragonId::default(),
        };
        Ok(Pick { hero, weapon, dragon })
    }

    /// Why `tables` can't play this pick as asked (it would play a stand-in
    /// for a hero, weapon or dragon it doesn't list), if it can't.
    pub fn unlisted_in(&self, tables: &Tables) -> Option<String> {
        let missing = if !tables.roster.heroes.contains_key(&self.hero) {
            self.hero.slug()
        } else if !tables.roster.weapons.contains_key(&self.weapon) {
            self.weapon.slug()
        } else if !tables.companions.dragons.contains_key(&self.dragon) {
            self.dragon.slug()
        } else {
            return None;
        };
        Some(format!("loadout {}: the tuning does not list {missing}", self.label()))
    }

    /// Every hero the tuning lists with every weapon of their armory it
    /// lists, with the default dragon.
    pub fn all(tables: &Tables) -> Vec<Pick> {
        let roster = &tables.roster;
        roster
            .heroes
            .keys()
            .flat_map(|&hero| {
                hero.armory()
                    .into_iter()
                    .filter(|weapon| roster.weapons.contains_key(weapon))
                    .map(move |weapon| Pick { hero, weapon, dragon: DragonId::default() })
            })
            .collect()
    }
}

/// How one bot run went.
#[derive(Debug, Clone, PartialEq)]
pub struct BotRun {
    pub bot: Bot,
    /// `None` for the default loadout.
    pub pick: Option<Pick>,
    /// `None` for the first realm, played without naming it (no realm in
    /// the report).
    pub realm: Option<RealmId>,
    pub seed: u64,
    /// `None` if the run was still going at the time limit.
    pub outcome: Option<RunOutcome>,
    /// Seconds of the run.
    pub seconds: f32,
    pub level: u32,
    pub kills: u32,
    pub dragons_slain: u32,
    /// Bosses of the realm's chain that came to fight (slain or not).
    pub bosses_reached: u32,
    /// The seconds at which each first came, and at which the chain fell.
    pub boss_seconds: Vec<u32>,
    pub cleared: Option<u32>,
    /// Kut picks in the run up to the clear.
    pub picks_to_clear: usize,
    /// The boons picked, in order.
    pub picks: Vec<Boon>,
    /// How often the dragon friend was fed (#567).
    pub meals: u32,
    /// What the run was like.
    pub journal: crate::journal::Journal,
}

/// Plays one run of `bot` with `pick` (the default loadout if `None`) in
/// `realm` (the first realm if `None`), wearing `gear`, with the Forge
/// build of `forge` (a fixture, #423), from `seed` with
/// `tables`, for at most `max_ticks` gameplay steps. An `undying` hero is
/// healed every step: how long a strong player's fights last, not who survives.
#[allow(clippy::too_many_arguments)]
pub fn play(
    bot: &Bot,
    pick: Option<Pick>,
    realm: Option<RealmId>,
    gear: &[GearId],
    forge: &[emberbound_domain::forge::ForgeNode],
    seed: u64,
    tables: &Tables,
    max_ticks: u64,
    undying: bool,
) -> BotRun {
    let recorder = Recorder::default();
    let mut app = crate::headless_gameplay();
    app.insert_resource(AnalyticsSink(Box::new(recorder.clone()))).insert_resource(Tuning(tables.clone()));
    if let Some(Pick { hero, weapon, dragon }) = pick {
        // A bot's pick, not a player's: the profile owns whatever it plays.
        let loadout = Loadout::new(hero, Some(weapon), dragon, RealmId::default());
        app.world_mut().resource_mut::<PlayerProfile>().own_and_select(loadout, 0);
    }
    if let Some(realm) = realm {
        // The realm is opened as if the realm before it had its objectives
        // done, so a later realm plays without the ones before it.
        let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
        let loadout = Loadout { realm, ..profile.selected };
        profile.own_and_select(loadout, tables.realms.objectives_to_unlock);
    }
    let mut profile = app.world_mut().resource_mut::<PlayerProfile>();
    for &item in gear {
        profile.grant_gear(item);
        profile.equip(item.slot(), Some(item));
    }
    profile.forge = emberbound_domain::forge::ForgeBuilds::with_active(
        emberbound_domain::forge::ForgeBuild::of(forge.iter().copied()),
    );
    app.world_mut().resource_mut::<CommandQueue>().push_back(Command::StartRun { seed: Some(seed) });

    let mut run = BotRun {
        bot: bot.clone(),
        pick,
        realm,
        seed,
        outcome: None,
        seconds: 0.0,
        level: 1,
        kills: 0,
        dragons_slain: 0,
        bosses_reached: 0,
        boss_seconds: Vec::new(),
        cleared: None,
        picks_to_clear: 0,
        picks: Vec::new(),
        meals: 0,
        journal: Default::default(),
    };
    let mut hits = bevy::ecs::message::MessageCursor::default();
    let mut pilot = Pilot::new(bot.policy);
    let mut bosses_seen: Vec<BossKind> = Vec::new();
    let mut loadout_checked = pick.is_none() && realm.is_none() && gear.is_empty();
    for _ in 0..max_ticks {
        let world = app.world_mut();
        if *world.resource::<State<GameState>>().get() == GameState::InRun {
            if !loadout_checked {
                let hero = world.resource::<HeroState>();
                if let Some(picked) = pick {
                    let played = Pick { hero: hero.hero, weapon: hero.weapon, dragon: hero.dragon };
                    // A pick the tuning doesn't list plays a stand-in: the
                    // report would be the stand-in's under another name.
                    assert_eq!(played, picked, "balance loadout {} was not played", picked.label());
                }
                if let Some(realm) = realm {
                    assert_eq!(hero.realm, realm, "balance realm {} was not played", realm.slug());
                }
                assert_eq!(hero.gear, Equipped::of(gear.iter().copied()), "balance gear was not worn");
                loadout_checked = true;
            }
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
                // Bots take the fall, so a report doesn't hang on how much
                // gold earlier runs left in the wallet.
                Some(RunPhase::Fallen) => {
                    let mut queue = world.resource_mut::<CommandQueue>();
                    if !queue.has_waiting(&Command::GiveUp) {
                        queue.clear();
                        queue.push_back(Command::GiveUp);
                    }
                }
                Some(RunPhase::Fighting) if world.resource::<CommandQueue>().is_empty() => {
                    let intent = pilot.intent(&sight(world));
                    world.resource_mut::<CommandQueue>().push_back(Command::Intent(intent));
                }
                _ => {}
            }
        }
        if undying {
            for mut health in
                app.world_mut().query_filtered::<&mut Health, With<Player>>().iter_mut(app.world_mut())
            {
                health.heal(f32::MAX);
            }
        }
        app.update();
        run.journal.note(app.world_mut(), &mut hits);
        see_bosses(app.world_mut(), &mut bosses_seen);
        run.meals = run.meals.max(app.world().resource::<RunStats>().hunt.fed);
        run.bosses_reached = bosses_seen.len() as u32;
        let stats = app.world().resource::<RunStats>();
        if bosses_seen.len() > run.boss_seconds.len() {
            run.boss_seconds.resize(bosses_seen.len(), stats.elapsed as u32);
        }
        if stats.cleared && run.cleared.is_none() {
            run.cleared = Some(stats.elapsed as u32);
            run.picks_to_clear = run.picks.len();
        }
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

/// Adds each kind of boss now in the world that `seen` doesn't hold yet. A
/// realm's chain names each boss once, so the kinds seen are the bosses
/// reached.
fn see_bosses(world: &mut World, seen: &mut Vec<BossKind>) {
    for dragon in world.query::<&Dragon>().iter(world) {
        if !seen.contains(&dragon.kind) {
            seen.push(dragon.kind);
        }
    }
}

/// A hunting bot goes to a wishing tree this near, in units.
const RIBBON_NEAR: f32 = 500.0;
/// Below this share of health a duelling bot thinks of itself first.
const BADLY_HURT: f32 = 0.35;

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
    let reach = world.resource::<HeroState>().stats.attack_reach;
    let hurt = world
        .query_filtered::<&Health, With<Player>>()
        .iter(world)
        .any(|health| health.fraction() < BADLY_HURT);
    // Query order is not part of the contract; keep ties deterministic.
    threats.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    // A lair whose morsel waits first, then the nearest; none while they
    // sleep, as they do early on and while a boss is out.
    let awake = world.resource::<RunStats>().elapsed >= world.resource::<Tuning>().hunt.wakes_after
        && world.query_filtered::<(), With<Dragon>>().iter(world).next().is_none();
    let lair = world
        .resource::<RunStats>()
        .hunt
        .open()
        .map(|lair| {
            let at = emberbound_domain::world::WorldMap::tile_center(lair.at.0, lair.at.1);
            (
                at,
                matches!(lair.state, LairState::Ready { .. }),
                emberbound_domain::math::hypot(at.0 - hero.0, at.1 - hero.1),
            )
        })
        .filter(|&(_, morsel, _)| awake || morsel)
        .min_by(|a, b| b.1.cmp(&a.1).then(a.2.total_cmp(&b.2)));
    let morsel = lair.is_some_and(|(_, morsel, _)| morsel);
    // A ribbon of the wishing tree (#615) near by is stood by as a morsel is.
    let rules = &world.resource::<Tuning>().wishes;
    let ribbon = world
        .resource::<RunStats>()
        .wishes
        .tree
        .filter(|_| awake && !morsel)
        .map(|tree| tree.ribbon((world.resource::<RunSeed>().current % 2) as usize, rules))
        .filter(|at| emberbound_domain::math::hypot(at.0 - hero.0, at.1 - hero.1) < RIBBON_NEAR);
    if ribbon.is_some() {
        return Sight { hero, threats, lair: ribbon, morsel: true, reach, hurt };
    }
    Sight { hero, threats, lair: lair.map(|(at, ..)| at), morsel, reach, hurt }
}

/// What to play: every bot with every pick in every realm on `runs` seeds
/// from `first_seed`.
#[derive(Debug, Clone)]
pub struct Plan {
    pub bots: Vec<Bot>,
    /// Loadouts to play; none plays the default one.
    pub picks: Vec<Pick>,
    /// Realms to play each loadout in; none plays the first realm, and the
    /// report and CSV say nothing of realms, as before.
    pub realms: Vec<RealmId>,
    /// The gear every run wears, one item a slot; none by default.
    pub gear: Vec<GearId>,
    /// The Forge build every run starts with (#423); none by default.
    pub forge: Vec<emberbound_domain::forge::ForgeNode>,
    pub runs: u64,
    pub first_seed: u64,
    pub max_ticks: u64,
    pub threads: usize,
    /// Heal the hero every step (see [`play`]).
    pub undying: bool,
}

/// Plays the whole plan with `tables`, in parallel, and returns the runs in
/// plan order (bot by bot, pick by pick, realm by realm, seed by seed).
pub fn play_all(plan: &Plan, tables: &Tables) -> Vec<BotRun> {
    let picks: Vec<Option<Pick>> =
        if plan.picks.is_empty() { vec![None] } else { plan.picks.iter().copied().map(Some).collect() };
    let realms: Vec<Option<RealmId>> =
        if plan.realms.is_empty() { vec![None] } else { plan.realms.iter().copied().map(Some).collect() };
    let realms = &realms;
    let jobs: Vec<(usize, Option<Pick>, Option<RealmId>, u64)> = (0..plan.bots.len())
        .flat_map(|bot| {
            picks.iter().flat_map(move |&pick| {
                realms.iter().flat_map(move |&realm| {
                    (0..plan.runs).map(move |n| (bot, pick, realm, plan.first_seed.saturating_add(n)))
                })
            })
        })
        .collect();
    let next = AtomicUsize::new(0);
    let done = Mutex::new(vec![None; jobs.len()]);
    std::thread::scope(|scope| {
        for _ in 0..plan.threads.clamp(1, jobs.len().max(1)) {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(bot, pick, realm, seed)) = jobs.get(index) else { break };
                    let run = play(
                        &plan.bots[bot],
                        pick,
                        realm,
                        &plan.gear,
                        &plan.forge,
                        seed,
                        tables,
                        plan.max_ticks,
                        plan.undying,
                    );
                    done.lock().expect("results lock")[index] = Some(run);
                }
            });
        }
    });
    done.into_inner().expect("results lock").into_iter().map(|run| run.expect("every job ran")).collect()
}

/// One bot's numbers, with one loadout, in one realm.
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    /// The bot, then the loadout if one was picked, then the realm if one
    /// was named: `kite/first warrior:spear @frostfang`.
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
    /// How often the dragon friend was fed (#567).
    pub meals_mean: f32,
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

/// What a run is summed up under: its bot, its loadout if one was picked,
/// and its realm if one was named.
fn row(run: &BotRun) -> String {
    let mut label = run.bot.label();
    if let Some(pick) = run.pick {
        let _ = write!(label, " {}", pick.label());
    }
    if let Some(realm) = run.realm {
        let _ = write!(label, " @{}", realm.slug());
    }
    label
}

/// Sums up the runs of each bot and loadout, in the order they first appear.
pub fn summarize(runs: &[BotRun]) -> Vec<Summary> {
    let mut order: Vec<String> = Vec::new();
    for run in runs {
        let label = row(run);
        if !order.contains(&label) {
            order.push(label);
        }
    }
    order
        .into_iter()
        .map(|label| {
            let mine: Vec<&BotRun> = runs.iter().filter(|run| row(run) == label).collect();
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
                meals_mean: mine.iter().map(|run| run.meals as f32).sum::<f32>() / count as f32,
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
            if summary.meals_mean > 0.0 {
                let _ = writeln!(out, "Meals eaten (mean): {:.2}\n", summary.meals_mean);
            }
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

/// How every bot and loadout did in one realm, all their runs together.
#[derive(Debug, Clone, PartialEq)]
pub struct RealmSummary {
    pub realm: RealmId,
    pub runs: usize,
    /// Share of runs won, `0..=1`.
    pub clear_rate: f32,
    /// Runs still going at the time limit.
    pub timeouts: usize,
    /// Runs lost.
    pub lost: usize,
    /// Median run length in seconds.
    pub seconds_median: f32,
    pub level_median: u32,
    pub kills_median: u32,
    /// Bosses of the chain that came to fight, and that were slain, per run.
    pub bosses_reached_mean: f32,
    pub dragons_mean: f32,
    /// Bosses in the realm's chain (as the tuning has it).
    pub chain: u32,
    /// Each bot's (label) clear rate and bosses slain per run here, in the
    /// order the bots first appear.
    pub by_bot: Vec<(String, f32, f32)>,
}

/// Sums up the runs of each named realm, in the order the realms first
/// appear; runs in no named realm are left out.
pub fn summarize_realms(runs: &[BotRun], tables: &Tables) -> Vec<RealmSummary> {
    let mut order: Vec<RealmId> = Vec::new();
    for realm in runs.iter().filter_map(|run| run.realm) {
        if !order.contains(&realm) {
            order.push(realm);
        }
    }
    let won = |run: &&&BotRun| run.outcome == Some(RunOutcome::Victory);
    let mean = |runs: &[&BotRun], of: fn(&BotRun) -> u32| {
        runs.iter().map(|run| of(run) as f32).sum::<f32>() / runs.len().max(1) as f32
    };
    order
        .into_iter()
        .map(|realm| {
            let mine: Vec<&BotRun> = runs.iter().filter(|run| run.realm == Some(realm)).collect();
            let median = |of: fn(&BotRun) -> f32| {
                let mut values: Vec<f32> = mine.iter().map(|run| of(run)).collect();
                values.sort_by(f32::total_cmp);
                percentile(&values, 50)
            };
            let mut bots: Vec<String> = Vec::new();
            for run in &mine {
                let label = run.bot.label();
                if !bots.contains(&label) {
                    bots.push(label);
                }
            }
            let by_bot = bots
                .into_iter()
                .map(|label| {
                    let theirs: Vec<&BotRun> =
                        mine.iter().copied().filter(|run| run.bot.label() == label).collect();
                    let clear = theirs.iter().filter(won).count() as f32 / theirs.len() as f32;
                    (label, clear, mean(&theirs, |run| run.dragons_slain))
                })
                .collect();
            RealmSummary {
                realm,
                runs: mine.len(),
                clear_rate: mine.iter().filter(won).count() as f32 / mine.len() as f32,
                timeouts: mine.iter().filter(|run| run.outcome.is_none()).count(),
                lost: mine.iter().filter(|run| run.outcome == Some(RunOutcome::Fallen)).count(),
                seconds_median: median(|run| run.seconds),
                level_median: median(|run| run.level as f32) as u32,
                kills_median: median(|run| run.kills as f32) as u32,
                bosses_reached_mean: mean(&mine, |run| run.bosses_reached),
                dragons_mean: mean(&mine, |run| run.dragons_slain),
                chain: tables.realms.spec(realm).chain_length(),
                by_bot,
            }
        })
        .collect()
}

/// The realm-by-realm table, as a Markdown section. With `baseline` (the
/// same plan on other data), headline numbers show their change from it.
pub fn realm_markdown(realms: &[RealmSummary], baseline: Option<&[RealmSummary]>) -> String {
    let mut out = String::from("\n## By realm\n\n");
    out.push_str("Every bot and loadout together, realm by realm. Bosses: reached and slain per run, of the realm's chain.\n\n");
    out.push_str("| realm | runs | clear rate % | lost | timeouts | length p50 (s) | level p50 | kills p50 | bosses reached | bosses slain | chain | clear % / slain by bot |\n");
    out.push_str("|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for summary in realms {
        let base = baseline.and_then(|base| base.iter().find(|other| other.realm == summary.realm));
        let by_bot: Vec<String> = summary
            .by_bot
            .iter()
            .map(|(bot, clear, slain)| format!("{bot} {:.1} / {slain:.2}", clear * 100.0))
            .collect();
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            summary.realm.slug(),
            summary.runs,
            versus(summary.clear_rate * 100.0, base.map(|b| b.clear_rate * 100.0), 1),
            summary.lost,
            summary.timeouts,
            versus(summary.seconds_median, base.map(|b| b.seconds_median), 0),
            summary.level_median,
            versus(summary.kills_median as f32, base.map(|b| b.kills_median as f32), 0),
            versus(summary.bosses_reached_mean, base.map(|b| b.bosses_reached_mean), 2),
            versus(summary.dragons_mean, base.map(|b| b.dragons_mean), 2),
            summary.chain,
            by_bot.join(", "),
        );
    }
    out
}

/// One line per run, for spreadsheets. When loadouts were picked, each line
/// also says its hero, weapon and dragon; when realms were named, its realm
/// and the bosses it reached.
pub fn csv(runs: &[BotRun]) -> String {
    let picked = runs.iter().any(|run| run.pick.is_some());
    let realmed = runs.iter().any(|run| run.realm.is_some());
    let mut out = String::from(if picked { "bot,hero,weapon,dragon," } else { "bot," });
    out.push_str(if realmed { "realm," } else { "" });
    out.push_str("seed,outcome,seconds,level,kills,dragons_slain,");
    out.push_str(if realmed {
        "bosses_reached,boss_seconds,cleared,picks_to_clear,picks\n"
    } else {
        "picks\n"
    });
    for run in runs {
        let outcome = run.outcome.map_or("timeout", RunOutcome::slug);
        let picks: Vec<String> = run.picks.iter().map(|boon| boon_slug(*boon)).collect();
        let loadout = match (picked, run.pick) {
            (false, _) => String::new(),
            (true, Some(Pick { hero, weapon, dragon })) => {
                format!(",{},{},{}", hero.slug(), weapon.slug(), dragon.slug())
            }
            (true, None) => ",,,".to_owned(),
        };
        let (realm, reached) = match (realmed, run.realm) {
            (false, _) => (String::new(), String::new()),
            (true, realm) => {
                let came: Vec<String> = run.boss_seconds.iter().map(u32::to_string).collect();
                let cleared = run.cleared.map(|at| at.to_string()).unwrap_or_default();
                (
                    format!(",{}", realm.map_or("", RealmId::slug)),
                    format!("{},{},{cleared},{},", run.bosses_reached, came.join(" "), run.picks_to_clear),
                )
            }
        };
        let _ = writeln!(
            out,
            "{}{loadout}{realm},{},{outcome},{:.1},{},{},{},{reached}{}",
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
            pick: None,
            realm: None,
            seed,
            outcome,
            seconds,
            level: seed as u32,
            kills: seed as u32 * 10,
            dragons_slain: u32::from(outcome == Some(RunOutcome::Victory)) * 3,
            bosses_reached: u32::from(outcome == Some(RunOutcome::Victory)) * 3,
            boss_seconds: Vec::new(),
            cleared: None,
            picks_to_clear: 0,
            picks: picks.to_vec(),
            meals: 0,
            journal: Default::default(),
        }
    }

    #[test]
    fn bots_play_and_the_same_plan_gives_the_same_report() {
        let plan = Plan {
            bots: vec![bot(Policy::Aggressive), bot(Policy::Idle)],
            picks: Vec::new(),
            realms: Vec::new(),
            gear: Vec::new(),
            forge: Vec::new(),
            runs: 2,
            first_seed: 5,
            max_ticks: 900,
            threads: 3,
            undying: false,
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
    fn each_pick_plays_its_own_loadout_and_gets_its_own_row() {
        let spear = Pick { hero: HeroId::Warrior, weapon: WeaponId::Spear, dragon: DragonId::default() };
        let tables = Tables::shipped();
        let rime = Pick { dragon: DragonId::Rime, ..spear };
        let plan = Plan {
            bots: vec![bot(Policy::Aggressive)],
            picks: vec![spear, rime],
            realms: Vec::new(),
            gear: Vec::new(),
            forge: Vec::new(),
            runs: 2,
            first_seed: 3,
            max_ticks: 600,
            threads: 2,
            undying: false,
        };
        // `play` checks that each run played its pick.
        let runs = play_all(&plan, &tables);
        assert_eq!(
            runs.iter().map(|run| (run.pick, run.seed)).collect::<Vec<_>>(),
            [(Some(spear), 3), (Some(spear), 4), (Some(rime), 3), (Some(rime), 4)]
        );
        let summaries = summarize(&runs);
        let rows: Vec<&str> = summaries.iter().map(|summary| summary.bot.as_str()).collect();
        assert_eq!(rows, ["aggressive/first warrior:spear", "aggressive/first warrior:spear:rime"]);
        let again = play_all(&Plan { threads: 1, ..plan }, &tables);
        assert_eq!(markdown(&summarize(&again), None), markdown(&summaries, None));
        let table = csv(&again);
        assert_eq!(table, csv(&runs));
        assert!(table.starts_with("bot,hero,weapon,dragon,seed,"), "{table}");
        assert!(table.contains("\naggressive/first,warrior,spear,rime,3,"), "{table}");
    }

    #[test]
    fn each_realm_is_played_and_summed_up_on_its_own() {
        let spear = Pick { hero: HeroId::Warrior, weapon: WeaponId::Spear, dragon: DragonId::default() };
        let tables = Tables::shipped();
        let plan = Plan {
            bots: vec![bot(Policy::Aggressive)],
            picks: vec![spear],
            realms: vec![RealmId::Caldera, RealmId::Frostfang],
            gear: Vec::new(),
            forge: Vec::new(),
            runs: 2,
            first_seed: 3,
            max_ticks: 600,
            threads: 3,
            undying: false,
        };
        // `play` checks that each run played its realm.
        let runs = play_all(&plan, &tables);
        assert_eq!(
            runs.iter().map(|run| (run.realm, run.seed)).collect::<Vec<_>>(),
            [
                (Some(RealmId::Caldera), 3),
                (Some(RealmId::Caldera), 4),
                (Some(RealmId::Frostfang), 3),
                (Some(RealmId::Frostfang), 4)
            ]
        );
        let summaries = summarize(&runs);
        let rows: Vec<&str> = summaries.iter().map(|summary| summary.bot.as_str()).collect();
        assert_eq!(
            rows,
            ["aggressive/first warrior:spear @caldera", "aggressive/first warrior:spear @frostfang"]
        );
        let realms = summarize_realms(&runs, &tables);
        assert_eq!(
            realms.iter().map(|realm| realm.realm).collect::<Vec<_>>(),
            [RealmId::Caldera, RealmId::Frostfang]
        );
        assert_eq!((realms[0].runs, realms[0].chain, realms[1].chain), (2, 7, 3));
        assert_eq!(realms[0].by_bot.len(), 1);
        let again = play_all(&Plan { threads: 1, ..plan }, &tables);
        assert_eq!(realm_markdown(&summarize_realms(&again, &tables), None), realm_markdown(&realms, None));
        let table = csv(&again);
        assert_eq!(table, csv(&runs));
        assert!(table.starts_with("bot,hero,weapon,dragon,realm,seed,outcome,seconds,level,kills,dragons_slain,bosses_reached,boss_seconds,cleared,picks_to_clear,picks\n"), "{table}");
        assert!(table.contains("\naggressive/first,warrior,spear,cinder,caldera,3,"), "{table}");
    }

    #[test]
    fn a_boss_that_comes_to_fight_is_reached() {
        // Each kind is counted once, however many times it is seen.
        let mut app = crate::headless_gameplay();
        let mut seen = Vec::new();
        see_bosses(app.world_mut(), &mut seen);
        assert!(seen.is_empty());
        app.world_mut().spawn(Dragon { kind: BossKind::MossWyrm, xp_reward: 0 });
        app.world_mut().spawn(Dragon { kind: BossKind::MossWyrm, xp_reward: 0 });
        app.world_mut().spawn(Dragon { kind: BossKind::FrostDrake, xp_reward: 0 });
        see_bosses(app.world_mut(), &mut seen);
        see_bosses(app.world_mut(), &mut seen);
        assert_eq!(seen.len(), 2, "{seen:?}");
        assert!(seen.contains(&BossKind::MossWyrm) && seen.contains(&BossKind::FrostDrake));
    }

    #[test]
    fn realm_summaries_and_the_csv_say_the_realm() {
        let mut runs = vec![
            fake(Policy::Kite, 1, Some(RunOutcome::Victory), 600.0, &[]),
            fake(Policy::Kite, 2, Some(RunOutcome::Fallen), 70.0, &[]),
            fake(Policy::Aggressive, 3, Some(RunOutcome::Fallen), 100.0, &[]),
            fake(Policy::Kite, 4, None, 1200.0, &[]),
        ];
        for (run, realm) in
            runs.iter_mut().zip([RealmId::Sunscar, RealmId::Sunscar, RealmId::Sunscar, RealmId::Marsh])
        {
            run.realm = Some(realm);
        }
        let tables = Tables::shipped();
        let [sunscar, marsh] = summarize_realms(&runs, &tables).try_into().unwrap();
        assert_eq!(
            (sunscar.realm, sunscar.runs, sunscar.lost, sunscar.timeouts),
            (RealmId::Sunscar, 3, 2, 0)
        );
        assert_eq!((sunscar.seconds_median, sunscar.kills_median, sunscar.level_median), (100.0, 20, 2));
        assert_eq!((sunscar.bosses_reached_mean, sunscar.dragons_mean, sunscar.chain), (1.0, 1.0, 3));
        assert_eq!(
            sunscar.by_bot,
            [("kite/first".to_owned(), 0.5, 1.5), ("aggressive/first".to_owned(), 0.0, 0.0)]
        );
        assert_eq!((marsh.runs, marsh.timeouts, marsh.chain), (1, 1, 4));
        let report = realm_markdown(&[sunscar.clone(), marsh], None);
        assert!(report.contains("| sunscar | 3 | 33.3 | 2 | 0 | 100 | 2 | 20 | 1.00 | 1.00 | 3 | kite/first 50.0 / 1.50, aggressive/first 0.0 / 0.00 |"), "{report}");
        let mut baseline = sunscar.clone();
        baseline.clear_rate = 0.0;
        assert!(realm_markdown(&[sunscar], Some(&[baseline])).contains("33.3 (+33.3)"));
        let table = csv(&runs);
        assert!(
            table.starts_with(
                "bot,realm,seed,outcome,seconds,level,kills,dragons_slain,bosses_reached,boss_seconds,cleared,picks_to_clear,picks\n"
            ),
            "{table}"
        );
        assert!(table.contains("\nkite/first,sunscar,1,victory,600.0,1,10,3,3,,,0,\n"), "{table}");
        assert!(table.contains("\nkite/first,marsh,4,timeout,1200.0,4,40,0,0,,,0,\n"), "{table}");
        assert!(summarize(&runs).iter().any(|summary| summary.bot == "kite/first @marsh"));
    }

    #[test]
    fn picks_parse_and_all_lists_every_listed_weapon() {
        let spear = Pick { hero: HeroId::Warrior, weapon: WeaponId::Spear, dragon: DragonId::default() };
        assert_eq!(Pick::parse(" warrior:spear "), Ok(spear));
        assert_eq!(Pick::parse("warrior:spear:rime"), Ok(Pick { dragon: DragonId::Rime, ..spear }));
        assert_eq!(Pick::parse("warrior:spear").map(|pick| pick.label()), Ok("warrior:spear".to_owned()));
        assert!(Pick::parse("wizard:spear").unwrap_err().contains("wizard"));
        assert!(Pick::parse("warrior:longbow").unwrap_err().contains("not a warrior weapon"));
        assert!(Pick::parse("warrior:spear:smaug").unwrap_err().contains("smaug"));
        assert!(Pick::parse("warrior").is_err() && Pick::parse("warrior:spear:rime:x").is_err());

        let tables = Tables::shipped();
        let all = Pick::all(&tables);
        let listed = tables.roster.heroes.len() * 3;
        assert_eq!(all.len(), listed, "{all:?}");
        assert!(all.contains(&spear));
        assert!(all.iter().all(|pick| pick.hero.armory().contains(&pick.weapon)));
        assert!(all.iter().all(|pick| pick.unlisted_in(&tables).is_none()));
        let mut fewer = tables.clone();
        fewer.roster.weapons.remove(&WeaponId::Spear);
        assert!(spear.unlisted_in(&fewer).unwrap().contains("spear"));
    }

    #[test]
    fn a_bot_picks_boons_when_it_levels_up() {
        let tables = Tables::shipped();
        let run = play(&bot(Policy::Aggressive), None, None, &[], &[], 3, &tables, 3600, false);
        assert!(run.level > 1 && !run.picks.is_empty(), "{run:?}");
        assert_eq!(run.picks.len() as u32, run.level - 1);
    }

    #[test]
    fn a_bot_wears_the_plans_gear() {
        // `play` checks that the run wore it.
        let tables = Tables::shipped();
        let gear = [GearId::SwiftBoots, GearId::BoneCharm];
        let run = play(&bot(Policy::Kite), None, None, &gear, &[], 3, &tables, 120, false);
        assert_eq!(run.seed, 3);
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
