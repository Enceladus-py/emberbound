//! The daily missions: three things to do in a day, of different sorts and
//! growing harder, on the camp's board. They are drawn from what the player
//! has open ([`MissionTable::draw`]): no mission names a realm, hero, weapon
//! or dragon they can't pick, nor a foe they have never slain. Every run
//! counts towards them ([`Deeds`]), whatever its loadout, and so do the
//! flights over the ember vale. The profile keeps the day's missions as they
//! were drawn ([`crate::daily::DailyRecord`]), so something opened at noon
//! changes nothing before the next day.
//!
//! The numbers are data: `assets/data/missions.ron`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::bestiary::{BossKind, Foe, MonsterKind, Slain};
use crate::hub::NpcId;
use crate::lexicon::{Key, Lang, fill, text};
use crate::profile::{DragonId, HeroId, Profile, RealmId};
use crate::roster::WeaponId;
use crate::tuning::{Tables, TuningError};

/// Missions a day: a light, a middling and a hard one.
pub const PER_DAY: usize = 3;

/// The sorts of deed: a day's missions are of a different one each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Fight,
    Skill,
    Find,
    Devotion,
}

impl Sort {
    const ALL: [Sort; 4] = [Sort::Fight, Sort::Skill, Sort::Find, Sort::Devotion];
}

/// What a mission asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Deed {
    /// Slay lesser monsters: any, of one kind, in a realm, as a hero, with a
    /// weapon.
    Slay,
    SlayKind,
    SlayIn,
    SlayAs,
    SlayWith,
    /// Slay bosses: any, or one by name.
    Bosses,
    BossKind,
    /// Make perfect dodges, knock foes into things, strike duets.
    Dodges,
    Crashes,
    Duets,
    /// In one run: slay monsters, reach a level, last some minutes, slay
    /// bosses.
    RunKills,
    RunLevel,
    RunMinutes,
    RunBosses,
    /// Complete runs' objectives, anywhere or in a realm.
    Objectives,
    ObjectivesIn,
    /// Win lairs and feed the dragon there.
    Lairs,
    /// Be carried by the dragon.
    Rides,
    /// Tie ribbons to the wishing tree.
    Wishes,
    /// Spend a run's gold at the goblin merchant.
    Merchant,
    /// Settle the grudge; beat the shade of the hero who fell last.
    Grudge,
    Shade,
    /// Fight for some minutes, with anyone or beside a dragon.
    Minutes,
    MinutesBeside,
    /// Earn gold in runs.
    Gold,
    /// Catch embers over the vale.
    Vale,
    /// Clear a realm again; win an Ember Trial.
    Clear,
    Trial,
}

impl Deed {
    pub const ALL: [Deed; 28] = [
        Deed::Slay,
        Deed::SlayKind,
        Deed::SlayIn,
        Deed::SlayAs,
        Deed::SlayWith,
        Deed::Bosses,
        Deed::BossKind,
        Deed::Dodges,
        Deed::Crashes,
        Deed::Duets,
        Deed::RunKills,
        Deed::RunLevel,
        Deed::RunMinutes,
        Deed::RunBosses,
        Deed::Objectives,
        Deed::ObjectivesIn,
        Deed::Lairs,
        Deed::Rides,
        Deed::Wishes,
        Deed::Merchant,
        Deed::Grudge,
        Deed::Shade,
        Deed::Minutes,
        Deed::MinutesBeside,
        Deed::Gold,
        Deed::Vale,
        Deed::Clear,
        Deed::Trial,
    ];

    pub fn sort(self) -> Sort {
        use Deed::*;
        match self {
            Slay | SlayKind | SlayIn | SlayAs | SlayWith | Bosses | BossKind => Sort::Fight,
            Dodges | Crashes | Duets | RunKills | RunLevel | RunMinutes | RunBosses => Sort::Skill,
            Objectives | ObjectivesIn | Lairs | Rides | Wishes | Merchant | Grudge | Shade => Sort::Find,
            Minutes | MinutesBeside | Gold | Vale | Clear | Trial => Sort::Devotion,
        }
    }

    /// Whether one run must do the whole of it.
    pub fn in_one_run(self) -> bool {
        matches!(self, Deed::RunKills | Deed::RunLevel | Deed::RunMinutes | Deed::RunBosses)
    }

    /// Whether it is counted in seconds and told in minutes.
    fn timed(self) -> bool {
        matches!(self, Deed::RunMinutes | Deed::Minutes | Deed::MinutesBeside)
    }

    /// What of `profile`'s it can be about: what is open to them, once each.
    /// None where the deed itself is not open yet.
    fn subjects(self, profile: &Profile, tables: &Tables, least_share: f32) -> Vec<Subject> {
        let to_unlock = tables.realms.objectives_to_unlock;
        let realms = || {
            RealmId::ALL
                .iter()
                .copied()
                .filter(|&realm| tables.realms.is_playable(realm) && profile.has_realm(realm, to_unlock))
        };
        let heroes = || {
            HeroId::ALL
                .iter()
                .copied()
                .filter(|&hero| tables.roster.is_playable(hero) && profile.has_hero(hero))
        };
        // With one to pick from, the plain deed says the same.
        let choice = |list: Vec<Subject>| if list.len() > 1 { list } else { Vec::new() };
        let any = |open: bool| if open { vec![Subject::Any] } else { Vec::new() };
        match self {
            Deed::SlayKind => MonsterKind::ALL
                .into_iter()
                .filter(|&kind| profile.slain.count(Foe::Monster(kind)) > 0)
                .filter(|&kind| share(kind, realms(), tables) >= least_share)
                .map(Subject::Monster)
                .collect(),
            Deed::BossKind => realms()
                .flat_map(|realm| tables.realms.spec(realm).bosses.iter().flat_map(|step| step.bosses()))
                .filter(|&boss| profile.slain.count(Foe::Boss(boss)) > 0)
                .map(Subject::Boss)
                .collect(),
            Deed::SlayIn | Deed::ObjectivesIn => choice(realms().map(Subject::Realm).collect()),
            Deed::SlayAs => choice(heroes().map(Subject::Hero).collect()),
            Deed::SlayWith => choice(
                heroes()
                    .flat_map(|hero| hero.armory())
                    .filter(|&weapon| profile.has_weapon(weapon))
                    .filter(|&weapon| tables.roster.resolve(weapon.hero(), weapon).1 == weapon)
                    .map(Subject::Weapon)
                    .collect(),
            ),
            Deed::MinutesBeside => choice(
                DragonId::ALL
                    .iter()
                    .copied()
                    .filter(|&dragon| tables.companions.is_playable(dragon) && profile.has_dragon(dragon))
                    .map(Subject::Dragon)
                    .collect(),
            ),
            Deed::Clear => realms()
                .filter(|&realm| profile.realm(realm).best_time.is_some())
                .map(Subject::Realm)
                .collect(),
            Deed::Trial => any(realms().any(|realm| profile.realm(realm).best_time.is_some())),
            Deed::Bosses | Deed::RunBosses => any(profile.stats.dragons_slain > 0),
            Deed::Grudge => any(profile.grudge.is_some()),
            Deed::Shade => any(profile.shade.is_some()),
            // Only the camp leads there, not the simple menu.
            Deed::Vale => {
                let mut camp = tables.hub.shown(profile.camp_runs());
                any(!profile.settings.simple_menu && camp.any(|spec| spec.npc == NpcId::SparkBowl))
            }
            _ => any(true),
        }
    }

    /// How much of it `run` did, about `subject`.
    fn done_in(self, run: &Deeds, subject: Subject) -> u64 {
        let seconds = |seconds: f32| if seconds.is_finite() { seconds.max(0.0) as u64 } else { 0 };
        let about = match subject {
            Subject::Any | Subject::Monster(_) | Subject::Boss(_) => true,
            Subject::Realm(realm) => run.realm == realm,
            Subject::Hero(hero) => run.hero == hero,
            Subject::Weapon(weapon) => run.weapon == weapon,
            Subject::Dragon(dragon) => run.dragon == dragon,
        };
        if !about {
            return 0;
        }
        match (self, subject) {
            (Deed::SlayKind, Subject::Monster(kind)) => run.slain.count(Foe::Monster(kind)),
            // An elder in his home goes by the same name as abroad.
            (Deed::BossKind, Subject::Boss(kind)) => {
                let named = |boss: &BossKind| {
                    Subject::Boss(*boss).name(Lang::En) == Subject::Boss(kind).name(Lang::En)
                };
                BossKind::ALL.iter().copied().filter(named).map(|boss| run.slain.count(Foe::Boss(boss))).sum()
            }
            (Deed::SlayKind | Deed::BossKind, _) => 0,
            (Deed::Slay | Deed::SlayIn | Deed::SlayAs | Deed::SlayWith | Deed::RunKills, _) => {
                run.kills.into()
            }
            (Deed::Bosses | Deed::RunBosses, _) => run.bosses.into(),
            (Deed::Dodges, _) => run.dodges.into(),
            (Deed::Crashes, _) => run.crashes.into(),
            (Deed::Duets, _) => run.duets.into(),
            (Deed::RunLevel, _) => run.level.into(),
            (Deed::RunMinutes | Deed::Minutes | Deed::MinutesBeside, _) => seconds(run.seconds),
            (Deed::Objectives | Deed::ObjectivesIn, _) => run.objectives.into(),
            (Deed::Lairs, _) => run.lairs.into(),
            (Deed::Rides, _) => run.rides.into(),
            (Deed::Wishes, _) => run.wishes.into(),
            (Deed::Merchant, _) => run.spent,
            (Deed::Grudge, _) => run.grudge_settled.into(),
            (Deed::Shade, _) => run.shade_beaten.into(),
            (Deed::Gold, _) => run.gold,
            (Deed::Clear, _) => run.cleared.into(),
            (Deed::Trial, _) => (run.cleared && run.trial > 0).into(),
            (Deed::Vale, _) => 0,
        }
    }
}

/// The largest share of the waves of any of `realms` that `kind` is, taken
/// over the stages up to the second boss, which most runs see.
fn share(kind: MonsterKind, realms: impl Iterator<Item = RealmId>, tables: &Tables) -> f32 {
    let in_realm = |realm: RealmId| {
        let stages = tables.realms.spec(realm).stages.iter().filter(|stage| stage.dragons_slain <= 1);
        let shares: Vec<f32> = stages
            .map(|stage| {
                let all: f32 = stage.monsters.iter().map(|(_, weight)| weight).sum();
                let its = stage.monsters.iter().filter(|(other, _)| *other == kind);
                if all > 0.0 { its.map(|(_, weight)| weight).sum::<f32>() / all } else { 0.0 }
            })
            .collect();
        shares.iter().sum::<f32>() / shares.len().max(1) as f32
    };
    realms.map(in_realm).fold(0.0, f32::max)
}

/// Who or what a mission is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Subject {
    Any,
    Monster(MonsterKind),
    Boss(BossKind),
    Realm(RealmId),
    Hero(HeroId),
    Weapon(WeaponId),
    Dragon(DragonId),
}

impl Subject {
    fn name(self, lang: Lang) -> &'static str {
        match self {
            Subject::Any => "",
            Subject::Monster(kind) => text(lang, Key::Monster(kind)),
            Subject::Boss(kind) => text(lang, Key::DragonName(kind)),
            Subject::Realm(realm) => text(lang, Key::Realm(realm)),
            Subject::Hero(hero) => text(lang, Key::Hero(hero)),
            Subject::Weapon(weapon) => text(lang, Key::Weapon(weapon)),
            Subject::Dragon(dragon) => text(lang, Key::Companion(dragon)),
        }
    }
}

/// What a finished run did, as far as missions ask.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Deeds {
    pub hero: HeroId,
    pub weapon: WeaponId,
    pub dragon: DragonId,
    pub realm: RealmId,
    /// The Ember Trial it was played at (0: none).
    pub trial: u32,
    pub cleared: bool,
    pub seconds: f32,
    pub level: u32,
    pub kills: u32,
    pub bosses: u32,
    pub slain: Slain,
    pub objectives: u32,
    pub lairs: u32,
    pub rides: u32,
    pub wishes: u32,
    pub dodges: u32,
    pub crashes: u32,
    pub duets: u32,
    pub grudge_settled: bool,
    pub shade_beaten: bool,
    /// Gold spent at the merchant, and gold brought home.
    pub spent: u64,
    pub gold: u64,
}

/// One mission of the day and how far it has got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mission {
    pub deed: Deed,
    pub about: Subject,
    /// How much of it is asked for; a timed one's in seconds.
    pub goal: u64,
    #[serde(default)]
    pub done: u64,
    /// The Dragon Scales it pays, once.
    pub pay: u64,
}

impl Mission {
    pub fn is_done(&self) -> bool {
        self.done >= self.goal
    }

    /// Counts a finished run. Whether that did the mission.
    pub fn count_run(&mut self, run: &Deeds) -> bool {
        self.count(self.deed.done_in(run, self.about))
    }

    /// Counts a flight over the vale that caught `points`. Whether that did
    /// the mission.
    pub fn count_flight(&mut self, points: u32) -> bool {
        self.count(if self.deed == Deed::Vale { points.into() } else { 0 })
    }

    fn count(&mut self, more: u64) -> bool {
        if self.is_done() {
            return false;
        }
        let done = if self.deed.in_one_run() { self.done.max(more) } else { self.done.saturating_add(more) };
        self.done = done.min(self.goal);
        self.is_done()
    }

    /// How much is done and asked for, as the player reads it.
    pub fn progress(&self) -> (u64, u64) {
        let unit = if self.deed.timed() { 60 } else { 1 };
        (self.done.min(self.goal) / unit, self.goal / unit)
    }

    /// What it asks for, in words.
    pub fn line(&self, lang: Lang) -> String {
        let key = if self.deed == Deed::BossKind && self.goal == 1 {
            Key::MissionBoss
        } else {
            Key::Mission(self.deed)
        };
        fill(lang, key, &[&self.progress().1, &self.about.name(lang)])
    }
}

/// The goals of the light, the middling and the hard mission; 0: never that
/// one.
type Goals = (u64, u64, u64);

/// One deed's numbers.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeedSpec {
    pub goals: Goals,
    /// Whether they grow with the runs behind the player.
    #[serde(default)]
    pub grows: bool,
    /// Runs a player finishes before it is asked for.
    #[serde(default)]
    pub after_runs: u32,
}

/// How far goals grow: `times` as far after `runs` runs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seasoned {
    pub runs: u32,
    pub times: f32,
}

/// The missions' numbers, as read from `assets/data/missions.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MissionTable {
    pub pay: Goals,
    pub seasoned: Seasoned,
    pub least_share: f32,
    pub deeds: BTreeMap<Deed, DeedSpec>,
}

/// The shipped missions file, embedded in every build.
pub const SHIPPED_MISSIONS: &str = include_str!("../../../assets/data/missions.ron");

impl Default for MissionTable {
    fn default() -> Self {
        Self::shipped()
    }
}

/// `goals`' number for the day's mission `index`.
fn of(goals: Goals, index: usize) -> u64 {
    [goals.0, goals.1, goals.2][index.min(PER_DAY - 1)]
}

/// `goal` as a number people would set: whole fives from 20, tens from 100.
fn round(goal: f32) -> u64 {
    let step = match goal {
        goal if goal >= 100.0 => 10.0,
        goal if goal >= 20.0 => 5.0,
        _ => 1.0,
    };
    ((goal / step).round() * step).max(1.0) as u64
}

/// A well-mixed number from `day` and `salt`.
fn mix(day: u32, salt: u64) -> u64 {
    let mut x = u64::from(day).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// One of `list` (not empty), picked by `roll`.
fn pick<T: Copy>(list: &[T], roll: u64) -> T {
    list[(roll % list.len() as u64) as usize]
}

impl MissionTable {
    /// The table every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_MISSIONS).unwrap_or_else(|error| panic!("assets/data/missions.ron: {error}"))
    }

    /// Reads and validates a missions file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let table: MissionTable = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        let refuse = |what: String| Err(TuningError(format!("missions: {what}")));
        if !(table.seasoned.times.is_finite() && table.seasoned.times >= 1.0) {
            return refuse(format!("seasoned.times must be 1 or more, got {}", table.seasoned.times));
        }
        if !(table.least_share > 0.0 && table.least_share <= 1.0) {
            return refuse(format!("least_share must be above 0 and at most 1, got {}", table.least_share));
        }
        for deed in Deed::ALL {
            match table.deeds.get(&deed) {
                None => return refuse(format!("deeds: {deed:?} is missing")),
                Some(spec) if spec.goals == (0, 0, 0) => {
                    return refuse(format!("deeds.{deed:?}: one goal at least must be above 0"));
                }
                Some(_) => {}
            }
        }
        // Whatever is open, a day can be filled: these need nothing.
        for deed in [Deed::Slay, Deed::Dodges, Deed::Objectives, Deed::Minutes] {
            let DeedSpec { goals, after_runs, .. } = table.deeds[&deed];
            if goals.0 == 0 || goals.1 == 0 || goals.2 == 0 || after_runs > 0 {
                return refuse(format!(
                    "deeds.{deed:?} must be there for everyone, light, middling and hard"
                ));
            }
        }
        Ok(table)
    }

    /// The missions of `day` for `profile`: a light, a middling and a hard
    /// one, of different sorts, about what is open to them. None is a deed
    /// of `last`, the missions of the day before, where there is another.
    pub fn draw(&self, day: u32, profile: &Profile, tables: &Tables, last: &[Mission]) -> Vec<Mission> {
        let mut sorts = Sort::ALL.to_vec();
        let mut drawn = Vec::with_capacity(PER_DAY);
        for index in 0..PER_DAY {
            let roll = |salt: u64| mix(day, index as u64 * 8 + salt);
            let open: Vec<(Deed, Vec<Subject>)> = Deed::ALL
                .into_iter()
                .filter(|deed| sorts.contains(&deed.sort()))
                .filter(|deed| {
                    let spec = &self.deeds[deed];
                    of(spec.goals, index) > 0 && profile.stats.runs >= spec.after_runs
                })
                .map(|deed| (deed, deed.subjects(profile, tables, self.least_share)))
                .filter(|(_, subjects)| !subjects.is_empty())
                .collect();
            // One not of the day before, unless nothing else is left.
            let is_fresh = |deed: Deed| last.iter().all(|mission| mission.deed != deed);
            let fresh: Vec<_> = open.iter().filter(|(deed, _)| is_fresh(*deed)).collect();
            let open = if fresh.is_empty() { open.iter().collect() } else { fresh };
            let there = |sort: Sort| open.iter().any(|(deed, _)| deed.sort() == sort);
            let left: Vec<Sort> = sorts.iter().copied().filter(|&sort| there(sort)).collect();
            if left.is_empty() {
                break;
            }
            let sort = pick(&left, roll(1));
            sorts.retain(|&other| other != sort);
            let of_sort: Vec<_> = open.into_iter().filter(|(deed, _)| deed.sort() == sort).collect();
            let (deed, subjects) = pick(&of_sort, roll(2));
            let about = pick(subjects, roll(3));
            drawn.push(Mission {
                deed: *deed,
                about,
                goal: self.goal(*deed, about, index, profile, tables),
                done: 0,
                pay: of(self.pay, index),
            });
        }
        drawn
    }

    /// What the day's mission `index` asks of `deed` about `about`.
    fn goal(&self, deed: Deed, about: Subject, index: usize, profile: &Profile, tables: &Tables) -> u64 {
        let spec = &self.deeds[&deed];
        let mut goal = of(spec.goals, index) as f32;
        if spec.grows {
            let way = (profile.stats.runs as f32 / self.seasoned.runs.max(1) as f32).min(1.0);
            goal *= 1.0 + (self.seasoned.times - 1.0) * way;
        }
        if let Subject::Monster(kind) = about {
            let to_unlock = tables.realms.objectives_to_unlock;
            let open = RealmId::ALL.iter().copied().filter(|&realm| profile.has_realm(realm, to_unlock));
            goal *= share(kind, open, tables);
        }
        round(goal) * if deed.timed() { 60 } else { 1 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::RealmProgress;

    /// A player with `runs` runs who has met every foe but opened nothing.
    fn player(runs: u32) -> Profile {
        let mut profile = Profile::default();
        profile.stats.runs = runs;
        profile.stats.dragons_slain = 3;
        for foe in Foe::all() {
            profile.slain.add(foe, 1);
        }
        profile
    }

    /// A year of `profile`'s missions, each day's drawn after the last's.
    fn year(profile: &Profile) -> Vec<Vec<Mission>> {
        let (table, tables) = (MissionTable::shipped(), Tables::shipped());
        let mut last = Vec::new();
        (300..665)
            .map(|day| {
                last = table.draw(day, profile, &tables, &last);
                last.clone()
            })
            .collect()
    }

    #[test]
    fn a_day_has_three_missions_of_three_sorts_and_none_of_yesterdays() {
        for profile in [Profile::default(), player(3), player(200)] {
            let days = year(&profile);
            for missions in &days {
                assert_eq!(missions.len(), PER_DAY);
                for (index, mission) in missions.iter().enumerate() {
                    assert!(mission.goal > 0 && mission.done == 0 && mission.pay > 0, "{mission:?}");
                    let others = missions.iter().skip(index + 1);
                    assert!(others.into_iter().all(|other| other.deed.sort() != mission.deed.sort()));
                }
            }
            for pair in days.windows(2) {
                let again = pair[1].iter().filter(|next| pair[0].iter().any(|m| m.deed == next.deed)).count();
                assert_eq!(again, 0, "{pair:?}");
            }
        }
    }

    /// The bug this replaced: a daily asked for Sazkara before it was open.
    #[test]
    #[cfg(not(feature = "unlocked"))]
    fn no_mission_names_what_is_locked() {
        let mut profile = player(20);
        let mission = |profile: &Profile| year(profile).into_iter().flatten().collect::<Vec<_>>();
        for Mission { deed, about, .. } in mission(&profile) {
            let fine = match about {
                Subject::Any => true,
                Subject::Monster(kind) => {
                    Tables::shipped().realms.spec(RealmId::Emberwood).monsters(false).contains(&kind)
                }
                Subject::Boss(boss) => Tables::shipped().realms.home_of(boss) == Some(RealmId::Emberwood),
                Subject::Weapon(weapon) => profile.has_weapon(weapon),
                // With one realm, hero and dragon there is nothing to pick.
                Subject::Realm(_) | Subject::Hero(_) | Subject::Dragon(_) => false,
            };
            assert!(fine, "{deed:?} about {about:?}");
            assert!(!matches!(deed, Deed::Clear | Deed::Trial | Deed::Grudge | Deed::Shade), "{deed:?}");
        }
        // Once the next realm is open, it is asked for; the third still not.
        profile.realm_progress.insert(
            RealmId::ALL[0],
            RealmProgress { objectives_done: 50, best_time: Some(600.0), trials: 0 },
        );
        let named: Vec<Subject> = mission(&profile).into_iter().map(|mission| mission.about).collect();
        assert!(named.contains(&Subject::Realm(RealmId::ALL[1])));
        assert!(!named.contains(&Subject::Realm(RealmId::ALL[2])));
    }

    #[test]
    fn a_player_with_everything_sees_every_deed_in_a_year() {
        use crate::grudge::Grudge;
        use crate::shade::Shade;
        let mut profile = player(200);
        profile.open_everything(&Tables::shipped());
        profile.grudge = Grudge::from_slug("bat:kindar");
        profile.shade = Some(Shade { weapon: WeaponId::ALL[0], boon: crate::boons::Boon::KeenEye });
        assert!(profile.grudge.is_some());
        let days = year(&profile);
        for deed in Deed::ALL {
            assert!(days.iter().flatten().any(|mission| mission.deed == deed), "{deed:?} never comes");
        }
    }

    #[test]
    fn goals_grow_with_the_runs_behind_a_player_and_with_the_mission() {
        let (table, tables) = (MissionTable::shipped(), Tables::shipped());
        let goal = |deed, index, runs| table.goal(deed, Subject::Any, index, &player(runs), &tables);
        assert_eq!((goal(Deed::Slay, 0, 0), goal(Deed::Slay, 2, 0)), (150, 600));
        assert_eq!((goal(Deed::Slay, 0, 60), goal(Deed::Slay, 0, 9_000)), (300, 300));
        assert_eq!(goal(Deed::Minutes, 0, 9_000), 8 * 60, "counted in seconds, and never grows");
        let common = table.goal(Deed::SlayKind, Subject::Monster(MonsterKind::Slime), 0, &player(0), &tables);
        let rarer = table.goal(Deed::SlayKind, Subject::Monster(MonsterKind::Goblin), 0, &player(0), &tables);
        assert!(rarer < common && rarer >= 10, "{rarer} goblins, {common} slimes");
    }

    fn mission(deed: Deed, about: Subject, goal: u64) -> Mission {
        Mission { deed, about, goal, done: 0, pay: 3 }
    }

    #[test]
    fn runs_add_up_and_a_feat_of_one_run_starts_afresh() {
        let run = Deeds { kills: 60, ..Deeds::default() };
        let mut slay = mission(Deed::Slay, Subject::Any, 100);
        let mut feat = mission(Deed::RunKills, Subject::Any, 100);
        assert!(!slay.count_run(&run) && !feat.count_run(&run));
        assert!(slay.count_run(&run), "60 and 60");
        assert!(!slay.count_run(&run), "done once");
        assert!(!feat.count_run(&run), "60 at most in one run");
        assert_eq!((slay.progress(), feat.progress()), ((100, 100), (60, 100)));
        assert!(feat.count_run(&Deeds { kills: 100, ..run }));
    }

    #[test]
    fn only_what_a_mission_names_counts() {
        let mut slain = Slain::default();
        slain.add(Foe::Monster(MonsterKind::Bat), 7);
        slain.add(Foe::Monster(MonsterKind::Slime), 2);
        let run = Deeds { kills: 9, slain, seconds: 130.0, ..Deeds::default() };
        let done = |deed, about| {
            let mut mission = mission(deed, about, 1_000);
            mission.count_run(&run);
            mission.done
        };
        assert_eq!(done(Deed::SlayKind, Subject::Monster(MonsterKind::Bat)), 7);
        assert_eq!(done(Deed::SlayIn, Subject::Realm(RealmId::Marsh)), 0);
        assert_eq!(done(Deed::SlayIn, Subject::Realm(run.realm)), 9);
        assert_eq!(done(Deed::SlayAs, Subject::Hero(run.hero)), 9);
        assert_eq!(done(Deed::MinutesBeside, Subject::Dragon(run.dragon)), 130);
        assert_eq!(done(Deed::Trial, Subject::Any), 0);
        assert_eq!(done(Deed::Vale, Subject::Any), 0, "no run counts for a flight");
        let mut vale = mission(Deed::Vale, Subject::Any, 30);
        assert!(!vale.count_flight(20) && vale.count_flight(20));
        assert!(!mission(Deed::Slay, Subject::Any, 1).count_flight(20));
    }

    /// Buzhan and Kulhan are met abroad and at home, as two kinds of boss.
    #[test]
    fn a_boss_counts_wherever_it_goes_by_that_name() {
        let mut slain = Slain::default();
        slain.add(Foe::Boss(BossKind::FrostDrake), 1);
        slain.add(Foe::Boss(BossKind::FrostDrakeTrue), 1);
        slain.add(Foe::Boss(BossKind::AshenTyrant), 1);
        let run = Deeds { slain, ..Deeds::default() };
        for boss in [BossKind::FrostDrake, BossKind::FrostDrakeTrue] {
            assert!(mission(Deed::BossKind, Subject::Boss(boss), 2).count_run(&run), "{boss:?}");
        }
        assert!(!mission(Deed::BossKind, Subject::Boss(BossKind::MossWyrm), 1).count_run(&run));
    }

    #[test]
    fn the_vale_is_asked_for_only_where_the_camp_leads_there() {
        let mut profile = player(200);
        let asked = |profile: &Profile| year(profile).iter().flatten().any(|m| m.deed == Deed::Vale);
        assert!(asked(&profile));
        profile.settings.simple_menu = true;
        assert!(!asked(&profile));
    }

    #[test]
    fn every_mission_reads_with_its_number_and_its_name() {
        let everyone = || {
            let mut profile = player(200);
            profile.open_everything(&Tables::shipped());
            profile
        };
        for mission in year(&everyone()).into_iter().flatten() {
            for lang in Lang::ALL {
                let line = mission.line(lang);
                assert!(!line.contains('{'), "{line}");
                assert!(line.contains(mission.about.name(lang)), "{line}");
                let goal = mission.progress().1;
                assert!(goal == 1 || line.contains(&goal.to_string()), "{line}: {goal}");
                assert!(line.chars().count() <= 62, "too long for the board: {line}");
            }
        }
    }

    #[test]
    fn a_table_that_cannot_fill_a_day_is_refused() {
        let broken = |from: &str, to: &str| {
            assert!(SHIPPED_MISSIONS.contains(from), "{from}");
            MissionTable::from_ron(&SHIPPED_MISSIONS.replace(from, to)).unwrap_err().to_string()
        };
        assert!(broken("        Rides: (goals: (2, 4, 8)),", "").contains("Rides is missing"));
        assert!(
            broken("Minutes: (goals: (8, 15, 25))", "Minutes: (goals: (0, 15, 25))").contains("everyone")
        );
        assert!(broken("Lairs: (goals: (2, 5, 8))", "Lairs: (goals: (0, 0, 0))").contains("Lairs"));
        assert!(broken("times: 2.0", "times: 0.5").contains("seasoned"));
    }
}
