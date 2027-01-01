//! What a bot's run was like (`sim balance --journal FILE`): who hurt the
//! hero, how often nothing was near, and which mechanics came up. For finding
//! what is dull or unfair in the game, where the balance report only says how
//! a run ended.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use bevy::ecs::message::MessageCursor;
use bevy::prelude::*;
use emberbound_core::{ActorKind, DamageApplied, Dragon, Health, Monster, Player, RunFinds, RunStats};

use crate::balance::BotRun;

/// How near a foe is on the screen of a phone, about.
const NEAR: f32 = 150.0;
/// Gameplay steps between two looks at the field.
const LOOK_EVERY: u64 = 30;
/// Below this share of health the hero is in danger.
const DANGER: f32 = 0.3;

/// One run's journal.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Journal {
    /// The hero's health lost to each, by what stood nearest when it landed.
    pub hurt: BTreeMap<String, f32>,
    /// What stood nearest at the last blow.
    pub last: String,
    /// Looks taken, and those with no foe near.
    pub looks: u32,
    pub quiet: u32,
    /// The most looks in a row with none near.
    pub longest_quiet: u32,
    quiet_now: u32,
    /// Looks in danger, and foes near summed over all.
    pub danger: u32,
    pub crowd: u32,
    /// Looks while a boss was out, and the health lost in that time.
    pub boss: u32,
    pub boss_hurt: f32,
    /// Kills in each minute.
    pub kills: Vec<u32>,
    pub objectives: u32,
    pub items: usize,
    pub dodges: u32,
    pub crashes: u32,
    pub duets: u32,
    pub rides: u32,
    pub weather: u32,
    pub meals: u32,
    pub ribbons: u32,
    /// The seconds each boss stood, in the order they came.
    pub fights: Vec<(String, f32)>,
    /// How far ahead of a usual run the hero was (`Director::hero_ahead`), at
    /// the end of each minute.
    pub ahead: Vec<f32>,
    /// Which bosses stand now, and their place in `fights`.
    standing: Vec<(Entity, usize)>,
    steps: u64,
}

impl Journal {
    /// Counts the step for every boss that stands.
    fn time_bosses(&mut self, world: &mut World) {
        let here: Vec<(Entity, String)> = world
            .query::<(Entity, &Dragon)>()
            .iter(world)
            .map(|(entity, boss)| (entity, format!("{:?}", boss.kind)))
            .collect();
        self.standing.retain(|(boss, _)| here.iter().any(|(entity, _)| entity == boss));
        for (entity, kind) in here {
            let place = self.standing.iter().find(|(boss, _)| *boss == entity).map(|(_, place)| *place);
            let place = place.unwrap_or_else(|| {
                self.fights.push((kind, 0.0));
                self.standing.push((entity, self.fights.len() - 1));
                self.fights.len() - 1
            });
            self.fights[place].1 += 1.0 / 60.0;
        }
    }

    /// Notes what the step just played brought.
    pub(crate) fn note(&mut self, world: &mut World, cursor: &mut MessageCursor<DamageApplied>) {
        let hurt: f32 = cursor
            .read(world.resource::<Messages<DamageApplied>>())
            .filter(|hit| matches!(hit.victim, ActorKind::Hero))
            .map(|hit| hit.amount)
            .sum();
        self.steps += 1;
        self.time_bosses(world);
        if self.steps.is_multiple_of(60 * 60) {
            self.ahead.push(emberbound_monsters::hero_ahead(world));
        }
        let look = self.steps.is_multiple_of(LOOK_EVERY);
        if hurt <= 0.0 && !look {
            return;
        }
        let Some((at, health)) = world
            .query_filtered::<(&Transform, &Health), With<Player>>()
            .iter(world)
            .next()
            .map(|(at, health)| (at.translation.truncate(), health.fraction()))
        else {
            return;
        };
        let mut foes: Vec<(f32, String)> = world
            .query::<(&Transform, Option<&Monster>, Option<&Dragon>)>()
            .iter(world)
            .filter_map(|(there, monster, dragon)| {
                let kind = monster
                    .map(|foe| format!("{:?}", foe.kind))
                    .or_else(|| dragon.map(|boss| format!("{:?}!", boss.kind)))?;
                Some((there.translation.truncate().distance(at), kind))
            })
            .collect();
        foes.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let boss = foes.iter().any(|(_, kind)| kind.ends_with('!'));
        if hurt > 0.0 {
            self.boss_hurt += if boss { hurt } else { 0.0 };
            let by = foes.first().map_or_else(|| "nobody".to_owned(), |(_, kind)| kind.clone());
            *self.hurt.entry(by.clone()).or_default() += hurt;
            self.last = by;
        }
        if !look {
            return;
        }
        let near = foes.iter().filter(|(away, _)| *away <= NEAR).count() as u32;
        self.looks += 1;
        self.boss += u32::from(boss);
        self.crowd += near;
        self.danger += u32::from(health < DANGER);
        self.quiet_now = if near == 0 { self.quiet_now + 1 } else { 0 };
        self.quiet += u32::from(near == 0);
        self.longest_quiet = self.longest_quiet.max(self.quiet_now);
        let stats = world.resource::<RunStats>();
        let minute = (stats.elapsed / 60.0) as usize;
        if self.kills.len() <= minute {
            self.kills.resize(minute + 1, 0);
        }
        let before: u32 = self.kills[..minute].iter().sum();
        self.kills[minute] = stats.kills.saturating_sub(before);
        self.objectives = stats.objectives_done();
        (self.dodges, self.crashes) = (stats.perfect_dodges, stats.crashes);
        (self.duets, self.rides) = (stats.duets, stats.rides);
        (self.weather, self.meals) = (stats.weather.risen, stats.hunt.fed);
        self.ribbons = stats.wishes.tied;
        self.items = world.get_resource::<RunFinds>().map_or(0, |finds| finds.0.len());
    }
}

/// The journals of `runs` as a CSV table, a row a run.
pub fn csv(runs: &[BotRun]) -> String {
    let mut out = String::from(
        "bot,hero,weapon,dragon,realm,seed,outcome,seconds,level,dragons_slain,last_hurt_by,quiet,longest_quiet_s,danger,\
         crowd,kills_by_minute,objectives,items,dodges,crashes,duets,rides,weather,meals,ribbons,boss_time,boss_hurt,hurt,fights,ahead\n",
    );
    for run in runs {
        let (note, looks) = (&run.journal, run.journal.looks.max(1) as f32);
        let kills: Vec<String> = note.kills.iter().map(u32::to_string).collect();
        let hurt: Vec<String> = note.hurt.iter().map(|(by, amount)| format!("{by}:{amount:.0}")).collect();
        let fights: Vec<String> =
            note.fights.iter().map(|(boss, seconds)| format!("{boss}:{seconds:.1}")).collect();
        let ahead: Vec<String> = note.ahead.iter().map(|times| format!("{times:.1}")).collect();
        let pick = run.pick.map_or(",,".to_owned(), |pick| {
            format!("{},{},{}", pick.hero.slug(), pick.weapon.slug(), pick.dragon.slug())
        });
        let _ = writeln!(
            out,
            "{},{pick},{},{},{},{:.0},{},{},{},{:.3},{:.1},{:.3},{:.1},{},{},{},{},{},{},{},{},{},{},{:.3},{:.0},{},{},{}",
            run.bot.label(),
            run.realm.map_or("", |realm| realm.slug()),
            run.seed,
            run.outcome.map_or("timeout", |outcome| outcome.slug()),
            run.seconds,
            run.level,
            run.dragons_slain,
            note.last,
            note.quiet as f32 / looks,
            note.longest_quiet as f32 * LOOK_EVERY as f32 / 60.0,
            note.danger as f32 / looks,
            note.crowd as f32 / looks,
            kills.join(" "),
            note.objectives,
            note.items,
            note.dodges,
            note.crashes,
            note.duets,
            note.rides,
            note.weather,
            note.meals,
            note.ribbons,
            note.boss as f32 / looks,
            note.boss_hurt,
            hurt.join(" "),
            fights.join(" "),
            ahead.join(" "),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::balance::{Bot, play};
    use emberbound_domain::bot::{BoonPolicy, Policy};
    use emberbound_domain::tuning::Tables;

    #[test]
    fn a_run_keeps_a_journal_with_a_cell_for_each_column() {
        let bot = Bot { policy: Policy::Aggressive, boons: BoonPolicy::First };
        let run = play(&bot, None, None, &[], &[], 3, &Tables::shipped(), 60 * 40, false, 0);
        let note = &run.journal;
        assert!(note.looks > 10 && note.crowd > 0, "{note:?}");
        assert!(note.hurt.values().sum::<f32>() > 0.0, "a bot that never steps back is hit: {note:?}");
        assert_eq!(note.kills.iter().sum::<u32>().min(1), run.kills.min(1));
        let table = csv(&[run]);
        let cells: Vec<usize> = table.lines().map(|line| line.split(',').count()).collect();
        assert_eq!(cells, [cells[0]; 2], "{table}");
    }
}
