//! Achievements context (#141): lasting feats the player unlocks once, from
//! what the game already tracks. Each has a stable slug id (mapped to the
//! phone's game service in `crate::game_account`), a [`Condition`], an optional reward
//! and a hidden flag for secret ones. The table is data
//! (`assets/data/achievements.ron`); names and descriptions are in the
//! lexicon.
//!
//! Achievements are presentation and profile only: they read a run, they
//! never change one. A [`Tracker`] follows the run under way ([`RunFeats`])
//! and asks the table what it newly meets; unlocks go in the profile
//! ([`Profile::unlock_achievement`]).

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::analytics::RunOutcome;
use crate::gear::{Found, GearId, GearTable, Rarity, Slot};
use crate::profile::{HeroId, Profile, RealmId, slug_id};
use crate::tuning::TuningError;

slug_id! {
    /// An achievement. The slug is its save key and its ID at Apple's Game Center.
    AchievementId {
        #[default]
        FirstSteps => "first_steps",
        Seasoned => "seasoned",
        FirstVictory => "first_victory",
        Champion => "champion",
        MonsterBane => "monster_bane",
        LegionBreaker => "legion_breaker",
        Dragonslayer => "dragonslayer",
        Hearthbound => "hearthbound",
        RisingFlame => "rising_flame",
        Blazing => "blazing",
        Cleaver => "cleaver",
        KutCollector => "kut_collector",
        CursedBargain => "cursed_bargain",
        SwiftHunter => "swift_hunter",
        Untouchable => "untouchable",
        SwiftVictory => "swift_victory",
        Taskmaster => "taskmaster",
        FrostWalker => "frost_walker",
        FullArmory => "full_armory",
        Fellowship => "fellowship",
        ForgeMaster => "forge_master",
        RealmWalker => "realm_walker",
        SandWalker => "sand_walker",
        ReedWalker => "reed_walker",
        AshWalker => "ash_walker",
        FiveRealms => "five_realms",
        FirstSpoils => "first_spoils",
        Heirloom => "heirloom",
        FullyGirded => "fully_girded",
        KurganHoard => "kurgan_hoard",
        DailyDevotee => "daily_devotee",
        EmberVigil => "ember_vigil",
    }
}

/// A lifetime total from the profile's [`crate::profile::LifetimeStats`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum LifetimeStat {
    Runs,
    Victories,
    /// Lesser monsters slain.
    Kills,
    DragonsSlain,
    /// Whole minutes spent fighting.
    MinutesPlayed,
    GoldEarned,
}

impl LifetimeStat {
    /// The total in `profile`.
    pub fn value(self, profile: &Profile) -> u64 {
        let stats = &profile.stats;
        match self {
            LifetimeStat::Runs => stats.runs.into(),
            LifetimeStat::Victories => stats.victories.into(),
            LifetimeStat::Kills => stats.kills,
            LifetimeStat::DragonsSlain => stats.dragons_slain,
            LifetimeStat::MinutesPlayed => (stats.seconds_played.max(0.0) / 60.0) as u64,
            LifetimeStat::GoldEarned => stats.gold_earned,
        }
    }
}

/// What unlocks an achievement. Lifetime counters and collections (gear
/// included) are read from the profile; in-a-run feats from the run under
/// way ([`RunFeats`]).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Condition {
    /// A lifetime total reaches `at_least`.
    Lifetime { stat: LifetimeStat, at_least: u64 },
    /// Reach `level` in one run.
    ReachLevel { level: u32 },
    /// Slay `kills` lesser monsters in one run.
    KillsInRun { kills: u32 },
    /// Hold `distinct` different boons at once.
    BoonsHeld { distinct: u32 },
    /// Take a cursed boon.
    CursedBoon,
    /// Slay an elder dragon within `seconds` of the run's start.
    DragonBefore { seconds: f32 },
    /// Win a run within `seconds`.
    WinWithin { seconds: f32 },
    /// Win a run of at least `seconds` without being hit from `seconds` on.
    WinUntouchedAfter { seconds: f32 },
    /// Complete every objective of a run.
    AllObjectives,
    /// Win a run in `realm`.
    WinIn { realm: RealmId },
    /// Own every weapon of one hero's armory.
    FullArmory,
    /// Own `count` heroes.
    HeroesOwned { count: u32 },
    /// Own `count` Forge nodes in one build (the start not counted; before
    /// the tree, #423, these were ranks).
    ForgeRanks { count: u32 },
    /// Clear (win a run in) each of `realms`.
    ClearRealms { realms: Vec<RealmId> },
    /// Own `count` different items of gear (the first find at 1).
    GearOwned { count: u32 },
    /// Own an item of gear of `rarity` or rarer.
    GearOfRarity { rarity: Rarity },
    /// Wear an item in every slot at once.
    FullSet,
    /// Own every item of one slot.
    WholeSlot,
    /// Do a daily mission `days` days in a row (the longest streak
    /// counts).
    DailyStreak { days: u32 },
}

/// The number or name an achievement's description fills in (`{0}`), so
/// the text follows the data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Figure {
    Number(u64),
    /// Minutes, from a condition's seconds.
    Minutes(u64),
    Realm(RealmId),
    /// A rarity of gear.
    Rarity(Rarity),
}

impl Condition {
    /// Whether the condition holds: `run` is the run under way or just
    /// ended, `None` outside a run (only lifetime counters and collections
    /// can hold then). `gear` says how rare each item is.
    pub fn met(&self, run: Option<&RunFeats>, profile: &Profile, gear: &GearTable) -> bool {
        let won = |run: &RunFeats| run.outcome == Some(RunOutcome::Victory);
        match self {
            Condition::Lifetime { stat, at_least } => stat.value(profile) >= *at_least,
            Condition::ReachLevel { level } => run.is_some_and(|run| run.level >= *level),
            Condition::KillsInRun { kills } => run.is_some_and(|run| run.kills >= *kills),
            Condition::BoonsHeld { distinct } => run.is_some_and(|run| run.boons_held >= *distinct),
            Condition::CursedBoon => run.is_some_and(|run| run.cursed_boons > 0),
            Condition::DragonBefore { seconds } => {
                run.is_some_and(|run| run.first_dragon_at.is_some_and(|at| at <= *seconds))
            }
            Condition::WinWithin { seconds } => run.is_some_and(|run| won(run) && run.seconds <= *seconds),
            Condition::WinUntouchedAfter { seconds } => run.is_some_and(|run| {
                won(run) && run.seconds >= *seconds && run.last_hit_at.is_none_or(|at| at < *seconds)
            }),
            Condition::AllObjectives => {
                run.is_some_and(|run| run.objectives_total > 0 && run.objectives_done >= run.objectives_total)
            }
            Condition::WinIn { realm } => run.is_some_and(|run| won(run) && run.realm == *realm),
            Condition::FullArmory => {
                HeroId::ALL.iter().any(|hero| hero.armory().iter().all(|&weapon| profile.owns_weapon(weapon)))
            }
            Condition::HeroesOwned { count } => owned_heroes(profile) >= u64::from(*count),
            Condition::ForgeRanks { count } => forge_ranks(profile) >= u64::from(*count),
            Condition::ClearRealms { realms } => cleared(realms, profile) >= realms.len() as u64,
            Condition::GearOwned { count } => gear_owned(profile) >= u64::from(*count),
            Condition::GearOfRarity { rarity } => {
                profile.owned_gear.iter().any(|&item| gear.rarity(item) >= *rarity)
            }
            Condition::FullSet => slots_worn(profile) >= Slot::ALL.len() as u64,
            Condition::DailyStreak { days } => profile.daily.longest >= *days,
            Condition::WholeSlot => Slot::ALL.iter().any(|&slot| {
                GearId::ALL.iter().filter(|item| item.slot() == slot).all(|&item| profile.owns_gear(item))
            }),
        }
    }

    /// How far the profile has got towards a counter, `(now, target)`, with
    /// `now` at most `target`; `None` for a feat done in one go.
    pub fn progress(&self, profile: &Profile) -> Option<(u64, u64)> {
        let (now, target) = match self {
            Condition::Lifetime { stat, at_least } => (stat.value(profile), *at_least),
            Condition::HeroesOwned { count } => (owned_heroes(profile), u64::from(*count)),
            Condition::ForgeRanks { count } => (forge_ranks(profile), u64::from(*count)),
            Condition::ClearRealms { realms } => (cleared(realms, profile), realms.len() as u64),
            Condition::GearOwned { count } => (gear_owned(profile), u64::from(*count)),
            Condition::FullSet => (slots_worn(profile), Slot::ALL.len() as u64),
            Condition::DailyStreak { days } => (profile.daily.longest.into(), (*days).into()),
            _ => return None,
        };
        Some((now.min(target), target))
    }

    /// What the description fills in.
    pub fn figure(&self) -> Option<Figure> {
        let minutes = |seconds: f32| Figure::Minutes((seconds / 60.0).round() as u64);
        Some(match self {
            Condition::Lifetime { stat: LifetimeStat::MinutesPlayed, at_least } => Figure::Minutes(*at_least),
            Condition::Lifetime { at_least, .. } => Figure::Number(*at_least),
            Condition::ReachLevel { level } => Figure::Number((*level).into()),
            Condition::KillsInRun { kills } => Figure::Number((*kills).into()),
            Condition::BoonsHeld { distinct } => Figure::Number((*distinct).into()),
            Condition::DragonBefore { seconds }
            | Condition::WinWithin { seconds }
            | Condition::WinUntouchedAfter { seconds } => minutes(*seconds),
            Condition::WinIn { realm } => Figure::Realm(*realm),
            Condition::HeroesOwned { count } | Condition::ForgeRanks { count } => {
                Figure::Number((*count).into())
            }
            Condition::ClearRealms { realms } => Figure::Number(realms.len() as u64),
            Condition::GearOwned { count } => Figure::Number((*count).into()),
            Condition::GearOfRarity { rarity } => Figure::Rarity(*rarity),
            Condition::FullSet => Figure::Number(Slot::ALL.len() as u64),
            Condition::DailyStreak { days } => Figure::Number((*days).into()),
            Condition::CursedBoon
            | Condition::AllObjectives
            | Condition::FullArmory
            | Condition::WholeSlot => return None,
        })
    }

    fn validate(&self, id: AchievementId) -> Result<(), TuningError> {
        let refuse = |what: &str| Err(TuningError(format!("achievements.{}: {what}", id.slug())));
        let positive = |seconds: f32| seconds.is_finite() && seconds > 0.0;
        match self {
            Condition::Lifetime { at_least: 0, .. } => refuse("at_least must be above 0"),
            Condition::ReachLevel { level: 0 } => refuse("level must be above 0"),
            Condition::KillsInRun { kills: 0 } => refuse("kills must be above 0"),
            Condition::BoonsHeld { distinct: 0 } => refuse("distinct must be above 0"),
            Condition::HeroesOwned { count: 0 }
            | Condition::ForgeRanks { count: 0 }
            | Condition::GearOwned { count: 0 } => refuse("count must be above 0"),
            Condition::GearOwned { count } if *count as usize > GearId::ALL.len() => {
                refuse(&format!("count {count} is more than the {} items of gear", GearId::ALL.len()))
            }
            Condition::DragonBefore { seconds }
            | Condition::WinWithin { seconds }
            | Condition::WinUntouchedAfter { seconds }
                if !positive(*seconds) =>
            {
                refuse(&format!("seconds must be above 0, got {seconds}"))
            }
            Condition::ClearRealms { realms } if realms.is_empty() => refuse("realms must name one at least"),
            Condition::ClearRealms { realms }
                if realms.iter().collect::<BTreeSet<_>>().len() < realms.len() =>
            {
                refuse("realms repeat")
            }
            _ => Ok(()),
        }
    }
}

fn owned_heroes(profile: &Profile) -> u64 {
    HeroId::ALL.iter().filter(|&&hero| profile.owns_hero(hero)).count() as u64
}

fn forge_ranks(profile: &Profile) -> u64 {
    profile.forge.most_nodes() as u64
}

fn gear_owned(profile: &Profile) -> u64 {
    profile.owned_gear.len() as u64
}

fn slots_worn(profile: &Profile) -> u64 {
    Slot::ALL.iter().filter(|&&slot| profile.equipped.get(slot).is_some()).count() as u64
}

fn cleared(realms: &[RealmId], profile: &Profile) -> u64 {
    realms.iter().filter(|&&realm| profile.realm(realm).best_time.is_some()).count() as u64
}

/// What an achievement gives when it unlocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Reward {
    /// Gold into the wallet (not counted as earned by runs).
    Gold(u64),
    /// An item of gear (#139), given at once: gear never changes the run
    /// under way, since it is worn from the next run on. An item already
    /// owned is worth its duplicate gold instead.
    Gear(GearId),
}

/// One achievement of the table.
#[derive(Debug, Clone, PartialEq)]
pub struct Achievement {
    pub id: AchievementId,
    pub condition: Condition,
    /// A secret: its name and description show only once it is unlocked.
    pub hidden: bool,
    pub reward: Option<Reward>,
}

/// The achievements file as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    achievements: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: String,
    condition: Condition,
    #[serde(default)]
    hidden: bool,
    #[serde(default)]
    reward: Option<Reward>,
}

/// Every achievement the game offers, in the order they are listed. An
/// achievement the file doesn't list can't be unlocked and isn't shown.
#[derive(Debug, Clone, PartialEq)]
pub struct AchievementTable {
    list: Vec<Achievement>,
}

/// The shipped achievements file, embedded in every build.
pub const SHIPPED_ACHIEVEMENTS: &str = include_str!("../../../assets/data/achievements.ron");

impl Default for AchievementTable {
    fn default() -> Self {
        Self::shipped()
    }
}

impl AchievementTable {
    /// The table every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_ACHIEVEMENTS)
            .unwrap_or_else(|error| panic!("assets/data/achievements.ron: {error}"))
    }

    /// Reads and validates an achievements file: every id a known snake
    /// case slug, listed once, and every target above zero.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let file: File = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        let mut list: Vec<Achievement> = Vec::with_capacity(file.achievements.len());
        for entry in file.achievements {
            let Some(id) = AchievementId::from_slug(&entry.id) else {
                return Err(TuningError(format!("achievements: unknown id {:?}", entry.id)));
            };
            if list.iter().any(|known| known.id == id) {
                return Err(TuningError(format!("achievements: {} is listed twice", id.slug())));
            }
            entry.condition.validate(id)?;
            if entry.reward == Some(Reward::Gold(0)) {
                return Err(TuningError(format!(
                    "achievements.{}: a gold reward must be above 0",
                    id.slug()
                )));
            }
            list.push(Achievement {
                id,
                condition: entry.condition,
                hidden: entry.hidden,
                reward: entry.reward,
            });
        }
        Ok(AchievementTable { list })
    }

    /// Every achievement, in the file's order.
    pub fn all(&self) -> &[Achievement] {
        &self.list
    }

    /// The achievement `id`, if the table lists it.
    pub fn get(&self, id: AchievementId) -> Option<&Achievement> {
        self.list.iter().find(|achievement| achievement.id == id)
    }

    /// How many of the table's achievements `profile` has unlocked.
    pub fn unlocked(&self, profile: &Profile) -> usize {
        self.list.iter().filter(|achievement| profile.has_achievement(achievement.id)).count()
    }

    /// The achievements whose condition holds now and that `profile` has
    /// not unlocked yet, in table order (`gear` says how rare each item
    /// is). Changes nothing.
    pub fn newly_met(
        &self,
        run: Option<&RunFeats>,
        profile: &Profile,
        gear: &GearTable,
    ) -> Vec<AchievementId> {
        self.list
            .iter()
            .filter(|achievement| !profile.has_achievement(achievement.id))
            .filter(|achievement| achievement.condition.met(run, profile, gear))
            .map(|achievement| achievement.id)
            .collect()
    }

    /// Unlocks in `profile` (as of run `at_run`) what [`Self::newly_met`]
    /// finds, and gives what was unlocked. Rewards are not paid: the caller
    /// pays them when it is safe to (a run's after the run, see
    /// [`Self::pay`]). Nothing unlocks twice.
    pub fn observe(
        &self,
        run: Option<&RunFeats>,
        profile: &mut Profile,
        gear: &GearTable,
        at_run: u32,
    ) -> Vec<AchievementId> {
        let unlocked = self.newly_met(run, profile, gear);
        for &id in &unlocked {
            profile.unlock_achievement(id, at_run);
        }
        unlocked
    }

    /// Pays the rewards of `unlocked` into `profile`'s wallet, and gives
    /// the gold paid.
    pub fn pay(&self, unlocked: &[AchievementId], profile: &mut Profile) -> u64 {
        let paid = self.gold(unlocked);
        profile.gold = profile.gold.saturating_add(paid);
        paid
    }

    /// The gold the rewards of `unlocked` come to.
    pub fn gold(&self, unlocked: &[AchievementId]) -> u64 {
        let mut gold = 0u64;
        for achievement in unlocked.iter().filter_map(|&id| self.get(id)) {
            if let Some(Reward::Gold(reward)) = achievement.reward {
                gold = gold.saturating_add(reward);
            }
        }
        gold
    }

    /// Gives `profile` the gear the rewards of `unlocked` name, and gives
    /// what was found. A duplicate's gold is not paid: the caller pays it
    /// when it is safe to, like a gold reward.
    pub fn give_gear(
        &self,
        unlocked: &[AchievementId],
        profile: &mut Profile,
        gear: &GearTable,
    ) -> Vec<Found> {
        unlocked
            .iter()
            .filter_map(|&id| match self.get(id)?.reward {
                Some(Reward::Gear(item)) => Some(profile.find_gear(item, gear)),
                _ => None,
            })
            .collect()
    }
}

/// What a run has done so far, as achievements read it. Filled by the app
/// from the run's state; read only.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RunFeats {
    pub hero: HeroId,
    pub realm: RealmId,
    /// Seconds of fighting.
    pub seconds: f32,
    pub level: u32,
    /// Lesser monsters slain.
    pub kills: u32,
    pub dragons_slain: u32,
    /// Different boons held.
    pub boons_held: u32,
    /// Different cursed boons held.
    pub cursed_boons: u32,
    pub objectives_done: u32,
    pub objectives_total: u32,
    /// When the first elder dragon fell, in seconds of the run.
    pub first_dragon_at: Option<f32>,
    /// When the hero was last hit, in seconds of the run.
    pub last_hit_at: Option<f32>,
    /// How the run ended; `None` while it goes on.
    pub outcome: Option<RunOutcome>,
}

/// Follows achievements through the session: the run under way, if any,
/// and which run of the profile it is.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tracker {
    run: Option<RunFeats>,
    /// The run's number in the profile (1 for the first).
    number: u32,
    /// Unlocked during the run under way (or the run just ended).
    this_run: Vec<AchievementId>,
}

impl Tracker {
    /// A run begins: the profile's next.
    pub fn start_run(&mut self, hero: HeroId, realm: RealmId, profile: &Profile) {
        self.run = Some(RunFeats { hero, realm, level: 1, ..RunFeats::default() });
        self.number = profile.stats.runs.saturating_add(1);
        self.this_run.clear();
    }

    /// The run under way, if any.
    pub fn run(&self) -> Option<&RunFeats> {
        self.run.as_ref()
    }

    /// The run under way, to fill in; `None` outside a run.
    pub fn run_mut(&mut self) -> Option<&mut RunFeats> {
        self.run.as_mut()
    }

    /// The hero was hit `at` seconds into the run.
    pub fn hero_hit(&mut self, at: f32) {
        if let Some(run) = &mut self.run {
            run.last_hit_at = Some(run.last_hit_at.map_or(at, |last| last.max(at)));
        }
    }

    /// An elder dragon fell `at` seconds into the run.
    pub fn dragon_slain(&mut self, at: f32) {
        if let Some(run) = &mut self.run {
            run.first_dragon_at = Some(run.first_dragon_at.map_or(at, |first| first.min(at)));
        }
    }

    /// What [`Self::observe`] would unlock now. Changes nothing, so a
    /// caller can leave the profile untouched when nothing is due.
    pub fn newly_met(
        &self,
        table: &AchievementTable,
        gear: &GearTable,
        profile: &Profile,
    ) -> Vec<AchievementId> {
        if self.awaits_end(profile) {
            return Vec::new();
        }
        table.newly_met(self.run.as_ref(), profile, gear)
    }

    /// The profile has recorded the run under way, so it is over: what it
    /// unlocks waits for [`Self::end_run`] (and the end screen).
    fn awaits_end(&self, profile: &Profile) -> bool {
        self.run.is_some_and(|run| run.outcome.is_none()) && profile.stats.runs >= self.number
    }

    /// What is newly unlocked, in the run under way or (outside one) from
    /// the profile alone. Nothing, once the profile has recorded the run
    /// under way but [`Self::end_run`] has not been told how it ended.
    pub fn observe(
        &mut self,
        table: &AchievementTable,
        gear: &GearTable,
        profile: &mut Profile,
    ) -> Vec<AchievementId> {
        if self.awaits_end(profile) {
            return Vec::new();
        }
        let at_run = if self.run.is_some() { self.number } else { profile.stats.runs };
        let unlocked = table.observe(self.run.as_ref(), profile, gear, at_run);
        if self.run.is_some() {
            self.this_run.extend(&unlocked);
        }
        unlocked
    }

    /// The run ended with `outcome` (after the profile recorded it): what
    /// its end newly unlocks. Then no run is under way.
    pub fn end_run(
        &mut self,
        outcome: RunOutcome,
        table: &AchievementTable,
        gear: &GearTable,
        profile: &mut Profile,
    ) -> Vec<AchievementId> {
        let Some(run) = &mut self.run else { return Vec::new() };
        run.outcome = Some(outcome);
        let unlocked = self.observe(table, gear, profile);
        self.run = None;
        unlocked
    }

    /// The run was left before it ended (back to the menu): no run is under
    /// way, and nothing more unlocks from it.
    pub fn abandon_run(&mut self) {
        self.run = None;
    }

    /// Everything unlocked in the run under way or the one just ended, in
    /// the order unlocked.
    pub fn this_run(&self) -> &[AchievementId] {
        &self.this_run
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roster::WeaponId;

    fn table() -> AchievementTable {
        AchievementTable::shipped()
    }

    fn gear() -> GearTable {
        GearTable::shipped()
    }

    fn condition(id: AchievementId) -> Condition {
        table().get(id).unwrap().condition.clone()
    }

    /// Coming back each day is rewarded: three days in a row of a mission,
    /// then seven, by the longest streak, so a broken streak keeps what it
    /// earned.
    #[test]
    fn daily_streaks_unlock_their_achievements() {
        let table = AchievementTable::shipped();
        let gear = GearTable::shipped();
        let devotee = table.get(AchievementId::DailyDevotee).unwrap();
        let vigil = table.get(AchievementId::EmberVigil).unwrap();
        let mut profile = Profile::default();
        let mission = |day: u32, profile: &mut Profile| {
            use crate::missions::{Deed, Deeds, Mission, Subject};
            let slay = Mission { deed: Deed::Slay, about: Subject::Any, goal: 1, done: 0, pay: 3 };
            profile.daily.post(day, vec![slay]);
            profile.record_missions(&Deeds { kills: 1, ..Deeds::default() });
        };
        for day in 0..3 {
            mission(day, &mut profile);
        }
        assert!(devotee.condition.met(None, &profile, &gear));
        assert!(!vigil.condition.met(None, &profile, &gear));
        assert_eq!(vigil.condition.progress(&profile), Some((3, 7)));
        // A day missed, then back: the longest streak still counts.
        mission(5, &mut profile);
        assert!(devotee.condition.met(None, &profile, &gear));
        assert_eq!(vigil.condition.figure(), Some(Figure::Number(7)));
    }

    #[test]
    fn the_shipped_table_lists_every_achievement_once_by_a_snake_case_slug() {
        let table = table();
        let ids: Vec<AchievementId> = table.all().iter().map(|achievement| achievement.id).collect();
        assert_eq!(ids.len(), AchievementId::ALL.len(), "every achievement is in the file");
        for &id in AchievementId::ALL {
            assert!(ids.contains(&id), "{id:?} missing from achievements.ron");
            let slug = id.slug();
            assert!(
                slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'),
                "{slug}"
            );
            assert!(!slug.starts_with('_') && !slug.ends_with('_') && !slug.contains("__"), "{slug}");
            assert_eq!(AchievementId::from_slug(slug), Some(id));
        }
        let slugs: BTreeSet<&str> = AchievementId::ALL.iter().map(|id| id.slug()).collect();
        assert_eq!(slugs.len(), AchievementId::ALL.len(), "slugs are unique");
        assert!((18..=36).contains(&ids.len()), "about twenty to start, a few more since");
        assert!(table.all().iter().any(|achievement| achievement.hidden), "a secret or two");
        assert!(table.all().iter().any(|achievement| achievement.reward.is_some()), "some pay gold");
    }

    #[test]
    fn a_broken_file_is_refused() {
        let refused = |from: &str, to: &str| {
            let text = SHIPPED_ACHIEVEMENTS.replacen(from, to, 1);
            assert_ne!(text, SHIPPED_ACHIEVEMENTS, "{from}");
            AchievementTable::from_ron(&text).unwrap_err().0
        };
        assert!(refused("\"seasoned\"", "\"first_steps\"").contains("twice"));
        assert!(refused("\"seasoned\"", "\"Seasoned\"").contains("unknown id"));
        assert!(refused("\"seasoned\"", "\"not_a_feat\"").contains("unknown id"));
        assert!(refused("at_least: 1000)", "at_least: 0)").contains("at_least"));
        assert!(refused("level: 10", "level: 0").contains("level"));
        assert!(refused("seconds: 240.0", "seconds: -1.0").contains("seconds"));
        assert!(refused("seconds: 240.0", "seconds: inf").contains("seconds"));
        assert!(refused("Gold(100)", "Gold(0)").contains("gold"));
        assert!(refused("realms: [Emberwood, Frostfang]", "realms: []").contains("realms"));
        assert!(
            refused("realms: [Emberwood, Frostfang]", "realms: [Emberwood, Emberwood]").contains("repeat")
        );
        assert!(refused("GearOwned(count: 1)", "GearOwned(count: 0)").contains("count"));
        assert!(refused("GearOwned(count: 1)", "GearOwned(count: 99)").contains("more than"));
        assert!(
            refused("GearOfRarity(rarity: Legendary)", "GearOfRarity(rarity: Mythic)").contains("Mythic")
        );
        assert!(
            AchievementTable::from_ron(&SHIPPED_ACHIEVEMENTS.replacen(", hidden: true", ", secret: true", 1))
                .is_err()
        );
        assert!(AchievementTable::from_ron("(").is_err());
    }

    #[test]
    fn a_file_that_lists_fewer_offers_fewer() {
        let table = AchievementTable::from_ron(
            "(achievements: [(id: \"first_steps\", condition: Lifetime(stat: Runs, at_least: 1))])",
        )
        .unwrap();
        assert_eq!(table.all().len(), 1);
        let mut profile = Profile::default();
        profile.stats.victories = 50;
        profile.stats.runs = 50;
        assert_eq!(table.newly_met(None, &profile, &gear()), [AchievementId::FirstSteps]);
        assert!(table.get(AchievementId::Champion).is_none());
    }

    #[test]
    fn lifetime_counters_unlock_from_the_profile_and_show_their_progress() {
        let table = table();
        let mut profile = Profile::default();
        assert!(table.newly_met(None, &profile, &gear()).is_empty(), "a fresh profile has done nothing");
        let bane = condition(AchievementId::MonsterBane);
        profile.stats.kills = 734;
        assert_eq!(bane.progress(&profile), Some((734, 1000)));
        assert!(!bane.met(None, &profile, &gear()));
        profile.stats.kills = 1200;
        assert_eq!(bane.progress(&profile), Some((1000, 1000)), "progress stops at the target");
        assert!(bane.met(None, &profile, &gear()));
        profile.stats.seconds_played = 3600.0;
        profile.stats.runs = 1;
        let unlocked = table.observe(None, &mut profile, &gear(), 1);
        assert_eq!(
            unlocked,
            [AchievementId::FirstSteps, AchievementId::MonsterBane, AchievementId::Hearthbound]
        );
        assert_eq!(profile.achievements[&AchievementId::MonsterBane].at_run, 1);
        assert!(table.observe(None, &mut profile, &gear(), 2).is_empty(), "nothing unlocks twice");
        assert_eq!(profile.achievements[&AchievementId::MonsterBane].at_run, 1, "the first unlock stays");
        assert_eq!(table.unlocked(&profile), 3);
    }

    #[test]
    fn in_a_run_feats_unlock_from_the_run() {
        let table = table();
        let mut profile = Profile::default();
        let mut tracker = Tracker::default();
        assert!(tracker.observe(&table, &gear(), &mut profile).is_empty());
        tracker.start_run(HeroId::Ranger, RealmId::Emberwood, &profile);
        let run = tracker.run_mut().unwrap();
        run.seconds = 200.0;
        run.level = 10;
        run.kills = 120;
        run.boons_held = 5;
        assert_eq!(
            tracker.observe(&table, &gear(), &mut profile),
            [AchievementId::RisingFlame, AchievementId::KutCollector]
        );
        let run = tracker.run_mut().unwrap();
        run.level = 20;
        run.kills = 500;
        run.cursed_boons = 1;
        run.objectives_total = 3;
        run.objectives_done = 3;
        assert_eq!(
            tracker.observe(&table, &gear(), &mut profile),
            [
                AchievementId::Blazing,
                AchievementId::Cleaver,
                AchievementId::CursedBargain,
                AchievementId::Taskmaster
            ]
        );
        tracker.dragon_slain(230.0);
        tracker.dragon_slain(700.0);
        assert_eq!(tracker.run().unwrap().first_dragon_at, Some(230.0));
        assert_eq!(tracker.observe(&table, &gear(), &mut profile), [AchievementId::SwiftHunter]);
        assert!(tracker.observe(&table, &gear(), &mut profile).is_empty(), "nothing unlocks twice");
        assert_eq!(profile.achievements[&AchievementId::Blazing].at_run, 1, "the first run");
        assert_eq!(tracker.this_run().len(), 7);
    }

    #[test]
    fn a_recorded_run_waits_for_its_end_to_unlock() {
        let table = table();
        let mut profile = Profile::default();
        let mut tracker = Tracker::default();
        tracker.start_run(HeroId::Warrior, RealmId::Emberwood, &profile);
        profile.stats.runs = 1; // the session recorded the run; its end screen follows
        assert!(tracker.newly_met(&table, &gear(), &profile).is_empty());
        assert!(tracker.observe(&table, &gear(), &mut profile).is_empty(), "not as an in-run unlock");
        assert_eq!(
            tracker.end_run(RunOutcome::Fallen, &table, &gear(), &mut profile),
            [AchievementId::FirstSteps]
        );
        assert!(tracker.newly_met(&table, &gear(), &profile).is_empty());
    }

    #[test]
    fn a_late_dragon_and_a_loss_unlock_no_win() {
        let table = table();
        let mut profile = Profile::default();
        let mut tracker = Tracker::default();
        tracker.start_run(HeroId::Warrior, RealmId::Frostfang, &profile);
        tracker.dragon_slain(481.0);
        tracker.run_mut().unwrap().seconds = 600.0;
        profile.stats.runs = 1; // as the session records the run before its end is seen
        let unlocked = tracker.end_run(RunOutcome::Fallen, &table, &gear(), &mut profile);
        assert_eq!(unlocked, [AchievementId::FirstSteps]);
        assert!(tracker.run().is_none());
        assert!(
            tracker.end_run(RunOutcome::Victory, &table, &gear(), &mut profile).is_empty(),
            "no run to end"
        );
    }

    #[test]
    fn a_win_unlocks_the_victory_feats_at_the_end() {
        let table = table();
        let mut profile = Profile::default();
        let mut tracker = Tracker::default();
        tracker.start_run(HeroId::Warrior, RealmId::Frostfang, &profile);
        tracker.hero_hit(120.0);
        tracker.hero_hit(299.0);
        let run = tracker.run_mut().unwrap();
        run.seconds = 700.0;
        run.dragons_slain = 2;
        profile.stats.runs = 1;
        profile.stats.victories = 1;
        profile.realm_progress.entry(RealmId::Frostfang).or_default().best_time = Some(700.0);
        let unlocked = tracker.end_run(RunOutcome::Victory, &table, &gear(), &mut profile);
        assert_eq!(
            unlocked,
            [
                AchievementId::FirstSteps,
                AchievementId::FirstVictory,
                AchievementId::Untouchable,
                AchievementId::SwiftVictory,
                AchievementId::FrostWalker,
            ]
        );
        assert_eq!(profile.achievements[&AchievementId::Untouchable].at_run, 1);
        assert_eq!(tracker.this_run(), unlocked, "listed on the end screen");
    }

    #[test]
    fn a_hit_after_the_mark_spoils_the_untouched_win() {
        let untouched = condition(AchievementId::Untouchable);
        let profile = Profile::default();
        let won = RunFeats { seconds: 900.0, outcome: Some(RunOutcome::Victory), ..RunFeats::default() };
        assert!(untouched.met(Some(&won), &profile, &gear()), "never hit");
        assert!(untouched.met(Some(&RunFeats { last_hit_at: Some(299.9), ..won }), &profile, &gear()));
        assert!(!untouched.met(Some(&RunFeats { last_hit_at: Some(300.0), ..won }), &profile, &gear()));
        assert!(!untouched.met(Some(&RunFeats { seconds: 200.0, ..won }), &profile, &gear()), "too short");
        assert!(!untouched.met(Some(&RunFeats { outcome: None, ..won }), &profile, &gear()), "not won yet");
        assert!(!untouched.met(None, &profile, &gear()), "no run");
    }

    #[test]
    fn collections_unlock_from_what_the_profile_owns() {
        let table = table();
        let mut profile = Profile::default();
        assert!(!condition(AchievementId::FullArmory).met(None, &profile, &gear()));
        profile.unlocked_weapons.extend([WeaponId::Greatsword, WeaponId::Spear]);
        assert!(condition(AchievementId::FullArmory).met(None, &profile, &gear()), "the Warrior's armory");

        let fellowship = condition(AchievementId::Fellowship);
        assert_eq!(fellowship.progress(&profile), Some((1, 3)), "the Warrior comes free");
        profile.unlocked_heroes.extend([HeroId::Ranger, HeroId::Bastion]);
        assert!(fellowship.met(None, &profile, &gear()));

        profile.forge.builds[2] =
            crate::forge::ForgeBuild::of(crate::forge::ForgeNode::ALL.iter().copied().take(13));
        assert!(condition(AchievementId::ForgeMaster).met(None, &profile, &gear()));

        let walker = condition(AchievementId::RealmWalker);
        profile.realm_progress.entry(RealmId::Emberwood).or_default().best_time = Some(700.0);
        assert_eq!(walker.progress(&profile), Some((1, 2)));
        profile.realm_progress.entry(RealmId::Frostfang).or_default().objectives_done = 9;
        assert!(!walker.met(None, &profile, &gear()), "objectives are not a clear");
        profile.realm_progress.entry(RealmId::Frostfang).or_default().best_time = Some(900.0);
        assert!(walker.met(None, &profile, &gear()));

        assert_eq!(
            table.observe(None, &mut profile, &gear(), 0),
            [
                AchievementId::FullArmory,
                AchievementId::Fellowship,
                AchievementId::ForgeMaster,
                AchievementId::RealmWalker
            ]
        );
    }

    /// A won (or lost) run in `realm`.
    fn ended_in(realm: RealmId, outcome: RunOutcome) -> RunFeats {
        RunFeats { realm, seconds: 900.0, outcome: Some(outcome), ..RunFeats::default() }
    }

    #[test]
    fn a_win_in_each_realm_meets_its_own_walker_and_no_other() {
        let walkers = [
            (AchievementId::FrostWalker, RealmId::Frostfang),
            (AchievementId::SandWalker, RealmId::Sunscar),
            (AchievementId::ReedWalker, RealmId::Marsh),
            (AchievementId::AshWalker, RealmId::Caldera),
        ];
        let (table, profile) = (table(), Profile::default());
        for realm in RealmId::ALL.iter().copied() {
            let won = ended_in(realm, RunOutcome::Victory);
            for (id, home) in walkers {
                let walker = condition(id);
                assert_eq!(
                    walker.met(Some(&won), &profile, &gear()),
                    realm == home,
                    "{id:?} after {realm:?}"
                );
                assert!(!walker.met(Some(&ended_in(realm, RunOutcome::Fallen)), &profile, &gear()));
                assert!(!walker.met(None, &profile, &gear()), "{id:?} needs a run");
            }
        }
        // The rewards grow realm by realm.
        let gold: Vec<u64> = walkers.iter().map(|&(id, _)| table.gold(&[id])).collect();
        assert!(gold.windows(2).all(|pair| pair[0] < pair[1]), "{gold:?}");
        assert_eq!(condition(AchievementId::AshWalker).figure(), Some(Figure::Realm(RealmId::Caldera)));
    }

    #[test]
    fn the_five_realms_ask_for_a_clear_in_every_realm() {
        use crate::gear::Rarity;

        let table = table();
        let five = condition(AchievementId::FiveRealms);
        assert_eq!(five.figure(), Some(Figure::Number(RealmId::ALL.len() as u64)));
        let mut profile = Profile::default();
        assert_eq!(five.progress(&profile), Some((0, 5)));
        for (cleared, &realm) in RealmId::ALL.iter().enumerate() {
            assert!(!five.met(None, &profile, &gear()), "{cleared} cleared");
            profile.realm_progress.entry(realm).or_default().best_time = Some(800.0);
            assert_eq!(five.progress(&profile), Some((cleared as u64 + 1, 5)));
        }
        assert!(five.met(None, &profile, &gear()));
        assert!(condition(AchievementId::RealmWalker).met(None, &profile, &gear()), "kept as it was");
        let Some(Reward::Gear(item)) = table.get(AchievementId::FiveRealms).unwrap().reward else {
            panic!("the five realms give an item");
        };
        assert!(gear().rarity(item) >= Rarity::Epic, "{item:?}");
    }

    #[test]
    fn gear_conditions_unlock_from_what_the_profile_owns_and_wears() {
        use crate::gear::{Equipped, Rarity};

        let table = table();
        let (spoils, heirloom, girded, hoard) = (
            condition(AchievementId::FirstSpoils),
            condition(AchievementId::Heirloom),
            condition(AchievementId::FullyGirded),
            condition(AchievementId::KurganHoard),
        );
        let gear_ids = [
            AchievementId::FirstSpoils,
            AchievementId::Heirloom,
            AchievementId::FullyGirded,
            AchievementId::KurganHoard,
        ];
        let met = |profile: &Profile| -> Vec<AchievementId> {
            table.newly_met(None, profile, &gear()).into_iter().filter(|id| gear_ids.contains(id)).collect()
        };
        let mut profile = Profile::default();
        assert!(met(&profile).is_empty(), "a fresh profile has found nothing");
        assert_eq!(spoils.progress(&profile), Some((0, 1)));
        assert_eq!(girded.progress(&profile), Some((0, 4)));
        assert_eq!((heirloom.progress(&profile), hoard.progress(&profile)), (None, None));

        profile.grant_gear(GearId::CopperRing);
        assert_eq!(met(&profile), [AchievementId::FirstSpoils], "the first find");
        assert_eq!(spoils.progress(&profile), Some((1, 1)));

        profile.grant_gear(GearId::HearthAmulet);
        assert_eq!(gear().rarity(GearId::HearthAmulet), Rarity::Epic);
        assert!(!heirloom.met(None, &profile, &gear()), "an Epic is not a Legendary");
        let epic = Condition::GearOfRarity { rarity: Rarity::Epic };
        assert!(epic.met(None, &profile, &gear()), "at least that rarity");
        assert!(Condition::GearOfRarity { rarity: Rarity::Common }.met(None, &profile, &gear()));
        assert_eq!(heirloom.figure(), Some(Figure::Rarity(Rarity::Legendary)));

        profile.grant_gear(GearId::EmberRing);
        assert!(!hoard.met(None, &profile, &gear()), "two rings of ten");
        profile.grant_gear(GearId::AlazarSignet);
        for &ring in GearId::ALL.iter().filter(|item| item.slot() == crate::gear::Slot::Ring) {
            profile.grant_gear(ring);
        }
        assert_eq!(gear().rarity(GearId::AlazarSignet), Rarity::Legendary);
        assert_eq!(
            met(&profile),
            [AchievementId::FirstSpoils, AchievementId::Heirloom, AchievementId::KurganHoard]
        );

        // Owned is not worn: a set needs an item in each slot at once.
        for item in [GearId::LeatherBoots, GearId::IronBracers] {
            profile.grant_gear(item);
        }
        assert!(!girded.met(None, &profile, &gear()));
        profile.equipped = Equipped::of([GearId::AlazarSignet, GearId::HearthAmulet, GearId::LeatherBoots]);
        assert_eq!(girded.progress(&profile), Some((3, 4)));
        assert!(!girded.met(None, &profile, &gear()));
        profile.equipped.wear(GearId::IronBracers);
        assert!(girded.met(None, &profile, &gear()));
        assert_eq!(girded.figure(), Some(Figure::Number(4)));

        assert_eq!(
            table
                .observe(None, &mut profile, &gear(), 3)
                .into_iter()
                .filter(|id| gear_ids.contains(id))
                .collect::<Vec<_>>(),
            gear_ids
        );
        assert!(met(&profile).is_empty(), "nothing unlocks twice");
        assert!(table.get(AchievementId::KurganHoard).unwrap().hidden, "the hoard is a secret");
    }

    #[test]
    fn new_achievements_are_saved_by_slug_and_an_old_save_loads_unchanged() {
        let old = Profile::from_text(
            "version=1\ngold=120\nheroes=warrior\nstats.runs=3\nachievement.first_steps=1\nachievement.frost_walker=2\n",
        );
        assert_eq!(
            old.achievements.keys().copied().collect::<Vec<_>>(),
            [AchievementId::FirstSteps, AchievementId::FrostWalker]
        );
        assert_eq!(Profile::from_text(&old.to_text()), old);
        let mut profile = old.clone();
        for id in [AchievementId::AshWalker, AchievementId::FiveRealms, AchievementId::Heirloom] {
            profile.unlock_achievement(id, 3);
        }
        let saved = profile.to_text();
        for slug in ["ash_walker", "five_realms", "heirloom"] {
            assert!(saved.contains(&format!("achievement.{slug}=3")), "{saved}");
        }
        assert_eq!(Profile::from_text(&saved), profile);
    }

    #[test]
    fn a_gear_reward_gives_its_item_and_a_second_one_is_worth_gold() {
        use crate::gear::Rarity;

        let (table, gear) = (table(), GearTable::shipped());
        let mut profile = Profile::default();
        let unlocked = [AchievementId::KutCollector, AchievementId::FirstSteps];
        let found = table.give_gear(&unlocked, &mut profile, &gear);
        assert_eq!(found, [Found { item: GearId::EmberRing, rarity: Rarity::Rare, duplicate_gold: None }]);
        assert!(profile.owns_gear(GearId::EmberRing));
        assert_eq!(table.gold(&unlocked), 0, "an item, not gold");
        let again = table.give_gear(&unlocked, &mut profile, &gear);
        assert_eq!(again[0].duplicate_gold, None, "a second copy is kept (#422)");
        assert_eq!(profile.owned_gear.count(GearId::EmberRing), 2);
    }

    #[test]
    fn rewards_pay_gold_once_asked() {
        let table = table();
        let mut profile = Profile { gold: 10, ..Profile::default() };
        let paying: Vec<AchievementId> = table
            .all()
            .iter()
            .filter(|achievement| achievement.reward.is_some())
            .map(|achievement| achievement.id)
            .collect();
        let expected: u64 = paying
            .iter()
            .map(|&id| match table.get(id).unwrap().reward {
                Some(Reward::Gold(gold)) => gold,
                Some(Reward::Gear(_)) | None => 0,
            })
            .sum();
        assert!(expected > 0);
        assert_eq!(table.pay(&paying, &mut profile), expected);
        assert_eq!(profile.gold, 10 + expected);
        assert_eq!(profile.stats.gold_earned, 0, "a reward is not a run's earnings");
        assert_eq!(table.pay(&[AchievementId::FirstSteps], &mut profile), 0, "no reward");
    }

    #[test]
    fn descriptions_fill_in_the_data() {
        assert_eq!(condition(AchievementId::MonsterBane).figure(), Some(Figure::Number(1000)));
        assert_eq!(condition(AchievementId::SwiftHunter).figure(), Some(Figure::Minutes(4)));
        assert_eq!(condition(AchievementId::Hearthbound).figure(), Some(Figure::Minutes(60)));
        assert_eq!(condition(AchievementId::FrostWalker).figure(), Some(Figure::Realm(RealmId::Frostfang)));
        assert_eq!(condition(AchievementId::Taskmaster).figure(), None);
    }

    #[test]
    fn leaving_a_run_ends_it_without_an_outcome() {
        let table = table();
        let mut profile = Profile::default();
        let mut tracker = Tracker::default();
        tracker.start_run(HeroId::Warrior, RealmId::Emberwood, &profile);
        tracker.run_mut().unwrap().level = 10;
        tracker.abandon_run();
        assert!(tracker.observe(&table, &gear(), &mut profile).is_empty());
        tracker.hero_hit(3.0);
        assert!(tracker.run().is_none());
    }
}
