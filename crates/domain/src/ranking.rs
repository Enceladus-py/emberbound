//! The day's ranking: the best run of the day of every player who joined, in
//! any realm and with any hero, among those who have as many realms open.
//!
//! A run's points ([`RankingRules::score`], numbers in
//! `assets/data/ranking.ron`) are what it did (foes, bosses, objectives), times
//! its realm's share and its Ember Trial's, and more the less Forge and gear it
//! was played with ([`RankingRules::light`]), so that playing well counts
//! for more than owning more. How they were reckoned is kept, for the player to see.
//!
//! Nobody signs in and nobody types a name: a player shows under one the game
//! made ([`RankName`]: two words of its own and a number). What marks their row
//! as theirs is a key drawn anew each day and kept on the device, so nothing
//! sent says that two days' results are one player's but the name, which they
//! can change.
//!
//! The server (`tools/stats-worker`) answers in plain lines, read by
//! [`Standings::read`]:
//!
//! ```text
//! day 365
//! league 2
//! players 128
//! you 17 3.11.42 640 frostfang 431
//! row 1 0.4.7 2210 emberwood 1204
//! ```
//!
//! `you` (left out for who has no result there) and each `row` hold a rank, a
//! name, the points, the realm and the seconds.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::gear::{Equipped, PerRarity, Rarity, Slot};
use crate::lexicon::{RANK_ANIMALS, RANK_TRAITS};
use crate::missions::Deeds;
use crate::profile::{Profile, RealmId};
use crate::tuning::{Tables, TuningError};

/// What a run is worth, as read from `assets/data/ranking.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RankingRules {
    /// Points a lesser monster, a boss and an objective are worth.
    pub kill: u32,
    pub boss: u32,
    pub objective: u32,
    /// What a realm's points count, in percent of the first's.
    pub realms: BTreeMap<RealmId, u32>,
    /// What each Ember Trial adds, in percent.
    pub trial: u32,
    /// How many percent further each point of the run's Forge build takes a
    /// hero.
    pub forge_point: f32,
    /// The same of each item worn, by its rarity. All of them compound.
    pub gear: PerRarity<f32>,
}

/// The shipped ranking file, embedded in every build.
pub const SHIPPED_RANKING: &str = include_str!("../../../assets/data/ranking.ron");

impl Default for RankingRules {
    fn default() -> Self {
        Self::shipped()
    }
}

impl RankingRules {
    /// The rules every build ships with. Its tests make sure they load.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_RANKING).unwrap_or_else(|error| panic!("assets/data/ranking.ron: {error}"))
    }

    /// Reads and validates a ranking file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let rules: RankingRules = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        let refuse = |what: String| Err(TuningError(format!("ranking: {what}")));
        for &realm in RealmId::ALL {
            if !rules.realms.get(&realm).is_some_and(|share| (50..=300).contains(share)) {
                return refuse(format!("realms needs a share from 50 to 300 for {realm:?}"));
            }
        }
        let gear = Rarity::ALL.map(|rarity| rules.gear.get(rarity));
        if !gear.iter().chain([&rules.forge_point]).all(|share| (0.0..=20.0).contains(share)) {
            return refuse("forge_point and gear must be from 0 to 20".to_owned());
        }
        if rules.trial > 50 {
            return refuse("trial must be at most 50".to_owned());
        }
        Ok(rules)
    }

    /// How many percent more a run with `forge` points and this `gear` counts:
    /// as much as it lacks of what the most points and a Legendary item in
    /// each slot would have done for it, so none with those.
    pub fn light(&self, forge: u64, gear: &Equipped, tables: &Tables) -> u32 {
        // Multiplied step by step, so every device rounds alike.
        let times =
            |percent: f32, count: u64| (0..count).fold(1.0_f32, |all, _| all * (1.0 + percent / 100.0));
        let most = tables.forge.points.most;
        let best = times(self.forge_point, most) * times(self.gear.legendary, Slot::ALL.len() as u64);
        let worn =
            gear.items().map(|item| times(self.gear.get(tables.gear.rarity(item)), 1)).product::<f32>();
        let helped = times(self.forge_point, forge.min(most)) * worn;
        ((best / helped - 1.0) * 100.0).round().max(0.0) as u32
    }

    /// What a run that did `deeds` is worth, counting `light` percent more.
    pub fn score(&self, deeds: &Deeds, light: u32) -> Score {
        let mut score = Score {
            points: 0,
            kills: deeds.kills,
            bosses: deeds.bosses,
            objectives: deeds.objectives,
            realm: deeds.realm,
            share: self.realms.get(&deeds.realm).copied().unwrap_or(100) * (100 + self.trial * deeds.trial)
                / 100,
            light,
            seconds: deeds.seconds.max(0.0) as u32,
        };
        let did = u64::from(score.kills) * u64::from(self.kill)
            + u64::from(score.bosses) * u64::from(self.boss)
            + u64::from(score.objectives) * u64::from(self.objective);
        let worth = did * u64::from(score.share) * u64::from(100 + light) / 10_000;
        score.points = worth.min(u64::from(Score::MOST)) as u32;
        score
    }
}

/// How many realms `profile` has open: who it is ranked among.
pub fn league(profile: &Profile, objectives_to_unlock: u32) -> u8 {
    RealmId::ALL.iter().filter(|&&realm| profile.has_realm(realm, objectives_to_unlock)).count() as u8
}

/// What a run was worth and how that came about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score {
    pub points: u32,
    pub kills: u32,
    pub bosses: u32,
    pub objectives: u32,
    pub realm: RealmId,
    /// What the realm and the trial made of it, in percent.
    pub share: u32,
    /// How much more it counted for the Forge and gear it went without, in
    /// percent.
    pub light: u32,
    /// Whole seconds of fighting.
    pub seconds: u32,
}

impl Score {
    /// The most points kept and sent.
    pub const MOST: u32 = 999_999;

    /// Whether it ranks above `other`: more points, then in less time.
    pub fn beats(&self, other: &Score) -> bool {
        (self.points, Reverse(self.seconds)) > (other.points, Reverse(other.seconds))
    }

    fn write(&self) -> String {
        let Score { points, kills, bosses, objectives, realm, share, light, seconds } = self;
        format!("{points},{kills},{bosses},{objectives},{},{share},{light},{seconds}", realm.slug())
    }

    fn read(text: &str) -> Option<Score> {
        let parts: Vec<&str> = text.split(',').collect();
        let [points, kills, bosses, objectives, realm, share, light, seconds] = parts[..] else {
            return None;
        };
        Some(Score {
            points: points.parse().ok().filter(|points| *points <= Score::MOST)?,
            kills: kills.parse().ok()?,
            bosses: bosses.parse().ok()?,
            objectives: objectives.parse().ok()?,
            realm: RealmId::from_slug(realm)?,
            share: share.parse().ok()?,
            light: light.parse().ok()?,
            seconds: seconds.parse().ok()?,
        })
    }
}

/// The name a player shows under, made by the game: a word of each of the
/// lexicon's two lists and a number, read in each player's own language
/// (`lexicon::rank_name`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RankName {
    pub quality: u8,
    pub animal: u8,
    pub number: u8,
}

impl RankName {
    /// The largest number a name ends in; the smallest is 1.
    pub const MOST: u8 = 99;

    /// A name from a roll of the dice.
    pub fn from_roll(roll: u64) -> RankName {
        let (words, animals) = (RANK_TRAITS.len() as u64, RANK_ANIMALS.len() as u64);
        RankName {
            quality: (roll % words) as u8,
            animal: (roll / words % animals) as u8,
            number: (roll / words / animals % u64::from(RankName::MOST)) as u8 + 1,
        }
    }

    pub fn to_text(self) -> String {
        format!("{}.{}.{}", self.quality, self.animal, self.number)
    }

    pub fn from_text(text: &str) -> Option<RankName> {
        let numbers: Vec<u8> = text.trim().split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
        let [quality, animal, number] = numbers[..] else { return None };
        let known = usize::from(quality) < RANK_TRAITS.len()
            && usize::from(animal) < RANK_ANIMALS.len()
            && (1..=RankName::MOST).contains(&number);
        known.then_some(RankName { quality, animal, number })
    }
}

/// One player's place in the day's ranking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    /// From 1; players who did the same share one.
    pub rank: u32,
    pub name: RankName,
    pub points: u32,
    pub realm: RealmId,
    pub seconds: u32,
}

impl Row {
    fn read(text: &str) -> Option<Row> {
        let parts: Vec<&str> = text.split_whitespace().collect();
        let [rank, name, points, realm, seconds] = parts[..] else { return None };
        Some(Row {
            rank: rank.parse().ok().filter(|rank| *rank > 0)?,
            name: RankName::from_text(name)?,
            points: points.parse().ok()?,
            realm: RealmId::from_slug(realm)?,
            seconds: seconds.parse().ok()?,
        })
    }
}

/// The day's ranking as the server tells it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Standings {
    pub day: u32,
    /// The realms its players have open.
    pub league: u8,
    /// Players with a result in it.
    pub players: u32,
    /// Where the one who asked stands, if they have a result there.
    pub you: Option<Row>,
    /// The best, the first first.
    pub top: Vec<Row>,
}

impl Standings {
    /// Reads the server's answer; `None` for anything else (a page of a café's
    /// network, say). A line it doesn't know is a newer server's, and a row
    /// with a name it doesn't know is left out.
    pub fn read(text: &str) -> Option<Standings> {
        let (mut day, mut league, mut players) = (None, None, None);
        let (mut you, mut top) = (None, Vec::new());
        for line in text.lines() {
            match line.split_once(' ') {
                Some(("day", value)) => day = value.trim().parse().ok(),
                Some(("league", value)) => league = value.trim().parse().ok(),
                Some(("players", value)) => players = value.trim().parse().ok(),
                Some(("you", row)) => you = Row::read(row),
                Some(("row", row)) => top.extend(Row::read(row)),
                _ => {}
            }
        }
        Some(Standings { day: day?, league: league?, players: players?, you, top })
    }
}

/// What is asked of the server about a day's ranking, among the players with
/// `league` realms open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// How it stands, and where the one with `key` (if they have a result).
    Look { day: u32, league: u8, key: Option<String> },
    /// This is my result: it keeps the better of it and the one it has, under
    /// this name and in this league. Answered as a look is.
    Send { day: u32, league: u8, key: String, name: RankName, score: Score },
    /// Take my result off. Answered as a look is.
    Leave { day: u32, league: u8, key: String },
}

impl Request {
    /// The day and the league it is about.
    pub fn about(&self) -> (u32, u8) {
        match self {
            Request::Look { day, league, .. }
            | Request::Send { day, league, .. }
            | Request::Leave { day, league, .. } => (*day, *league),
        }
    }

    /// The JSON the server reads.
    pub fn to_json(&self) -> String {
        let (kind, day, league, key) = match self {
            Request::Look { day, league, key } => ("look", day, league, key.as_ref()),
            Request::Send { day, league, key, .. } => ("send", day, league, Some(key)),
            Request::Leave { day, league, key } => ("leave", day, league, Some(key)),
        };
        let mut out = format!("{{\"schema\":1,\"ask\":\"{kind}\",\"day\":{day},\"league\":{league}");
        if let Some(key) = key {
            let _ = write!(out, ",\"key\":\"{key}\"");
        }
        if let Request::Send { name, score, .. } = self {
            let _ = write!(
                out,
                ",\"name\":\"{}\",\"points\":{},\"realm\":\"{}\",\"kills\":{},\"bosses\":{},\"objectives\":{},\"seconds\":{}",
                name.to_text(),
                score.points,
                score.realm.slug(),
                score.kills,
                score.bosses,
                score.objectives,
                score.seconds
            );
        }
        out.push('}');
        out
    }
}

/// A key: 32 hex digits from two rolls of good dice.
pub fn key_of(high: u64, low: u64) -> String {
    format!("{high:016x}{low:016x}")
}

fn is_key(text: &str) -> bool {
    text.len() == 32 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// What the profile keeps of the ranking.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RankRecord {
    /// The player joined: their results are sent.
    pub joined: bool,
    /// The name they show under, once they have looked at the ranking.
    pub name: Option<RankName>,
    /// The last day a run was finished, the key of that day and its best.
    pub day: Option<u32>,
    pub key: Option<String>,
    pub best: Option<Score>,
    /// The server has that best, under that name and in this league.
    pub sent: Option<u8>,
    /// The day and the key of a result the player wants off the ranking and the
    /// server has not taken off yet, as far as is known.
    pub leaving: Option<(u32, String)>,
}

/// How long after midnight a run begun the day before may still be sent, in
/// seconds: an hour less than the server takes one, for clocks that differ.
const LATE_SECONDS: u32 = 2 * 3600;
const DAY_SECONDS: u32 = 86_400;

impl RankRecord {
    /// Counts a finished run of `day`. Returns whether it is the day's best.
    pub fn record(&mut self, day: u32, score: Score) -> bool {
        if self.day != Some(day) {
            *self = RankRecord {
                joined: self.joined,
                name: self.name,
                leaving: self.leaving.take(),
                day: Some(day),
                ..Default::default()
            };
        }
        let better = score.points > 0 && self.best.is_none_or(|best| score.beats(&best));
        if better {
            self.best = Some(score);
            self.sent = None;
        }
        better
    }

    /// The best of `day`, if a run was finished then.
    pub fn best_on(&self, day: u32) -> Option<Score> {
        self.best.filter(|_| self.day == Some(day))
    }

    /// The name, made from `roll` if there is none yet.
    pub fn named(&mut self, roll: u64) -> RankName {
        *self.name.get_or_insert_with(|| RankName::from_roll(roll))
    }

    /// Another name than the one before; the server is to hear of it.
    pub fn rename(&mut self, roll: u64) {
        let other = RankName::from_roll(roll);
        self.name = Some(if self.name == Some(other) { RankName::from_roll(roll + 1) } else { other });
        self.sent = None;
    }

    /// Joins: from now on the results are sent.
    pub fn join(&mut self) {
        self.joined = true;
        self.sent = None;
    }

    /// The result to send, and its day: the player joined and the server does
    /// not have it in this league. Yesterday's too while the server still takes
    /// it, for a run that ended past midnight.
    fn to_send(&self, day: u32, seconds_left: u32, league: u8) -> Option<(u32, Score)> {
        let of = self.day.filter(|_| self.joined && self.sent != Some(league))?;
        let late = day.checked_sub(1) == Some(of) && DAY_SECONDS.saturating_sub(seconds_left) < LATE_SECONDS;
        Some((of, self.best.filter(|_| of == day || late)?))
    }

    /// The result to take off: the server drops older ones by itself.
    fn to_take_off(&self, day: u32) -> Option<&(u32, String)> {
        self.leaving.as_ref().filter(|(of, _)| *of >= day.saturating_sub(1))
    }

    /// Whether the server is yet to hear of something, `seconds_left` before the
    /// end of `day`.
    pub fn waits(&self, day: u32, seconds_left: u32, league: u8) -> bool {
        self.to_take_off(day).is_some() || self.to_send(day, seconds_left, league).is_some()
    }

    /// What to ask next, `seconds_left` before the end of `day`, among the
    /// players with `league` realms open: first what [waits](RankRecord::waits),
    /// one at a time, else how the day stands. `dice` are rolled for a name or a
    /// key that is missing.
    pub fn ask(&mut self, day: u32, seconds_left: u32, league: u8, mut dice: impl FnMut() -> u64) -> Request {
        if let Some((day, key)) = self.to_take_off(day).cloned() {
            return Request::Leave { day, league, key };
        }
        if let Some((day, score)) = self.to_send(day, seconds_left, league) {
            let name = self.named(dice());
            let key = self.key.get_or_insert_with(|| key_of(dice(), dice())).clone();
            return Request::Send { day, league, key, name, score };
        }
        self.look(day, league)
    }

    /// Asks how `day` stands, and where the player does if they are in it.
    pub fn look(&self, day: u32, league: u8) -> Request {
        Request::Look { day, league, key: self.key.clone().filter(|_| self.joined && self.day == Some(day)) }
    }

    /// The server answered `request`: it has what was sent, unless that changed
    /// meanwhile, or took off what it was to.
    pub fn answered(&mut self, request: &Request) {
        match request {
            Request::Send { day, league, key, name, score }
                if (self.best_on(*day), self.name, self.key.as_ref())
                    == (Some(*score), Some(*name), Some(key)) =>
            {
                self.sent = Some(*league);
            }
            Request::Leave { key, .. } if self.leaving.as_ref().is_some_and(|(_, of)| of == key) => {
                self.leaving = None;
            }
            _ => {}
        }
    }

    /// Leaves: nothing more is sent, and what the server may have is to be taken
    /// off. Joining again goes by a new key.
    pub fn leave(&mut self) {
        self.joined = false;
        self.sent = None;
        // With an older one still to take off no key has been sent since: that
        // goes first.
        if let Some(mine) = self.day.zip(self.key.take()) {
            self.leaving = Some(mine);
        }
    }

    /// What is left of it when the player erases their progress: what the
    /// server is to take off.
    pub fn erased(&self) -> RankRecord {
        let mut gone = self.clone();
        gone.leave();
        RankRecord { leaving: gone.leaving, ..Default::default() }
    }

    /// `key=value` lines for the profile, read back by [`RankRecord::read`].
    pub fn to_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if self.joined {
            lines.push("ranking.joined=true".to_owned());
        }
        if let Some(name) = self.name {
            lines.push(format!("ranking.name={}", name.to_text()));
        }
        if let Some(day) = self.day {
            lines.push(format!("ranking.day={day}"));
            lines.extend(self.key.iter().map(|key| format!("ranking.key={key}")));
            lines.extend(self.best.iter().map(|best| format!("ranking.best={}", best.write())));
            lines.extend(self.sent.iter().map(|league| format!("ranking.sent={league}")));
        }
        lines.extend(self.leaving.iter().map(|(day, key)| format!("ranking.leaving={day},{key}")));
        lines
    }

    /// Reads one line [`RankRecord::to_lines`] wrote (`field` is the key after
    /// `ranking.`). Returns whether the field is one of its own.
    pub fn read(&mut self, field: &str, value: &str) -> bool {
        match field {
            "joined" => self.joined = value == "true",
            "name" => self.name = RankName::from_text(value),
            "day" => self.day = value.parse().ok(),
            "key" => self.key = is_key(value).then(|| value.to_owned()),
            "best" => self.best = Score::read(value),
            "sent" => self.sent = value.parse().ok(),
            "leaving" => {
                self.leaving = value
                    .split_once(',')
                    .filter(|(_, key)| is_key(key))
                    .and_then(|(day, key)| Some((day.parse().ok()?, key.to_owned())));
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gear::GearId;
    use crate::lexicon::{Lang, rank_name};

    fn score(points: u32, seconds: u32) -> Score {
        let realm = RealmId::Frostfang;
        Score { points, kills: 212, bosses: 1, objectives: 2, realm, share: 110, light: 10, seconds }
    }

    /// Seconds left of a day at its noon.
    const NOON: u32 = DAY_SECONDS / 2;

    /// Dice that always roll on.
    fn dice() -> impl FnMut() -> u64 {
        let mut last = 6_000_u64;
        move || {
            last += 1;
            last
        }
    }

    fn deeds(realm: RealmId) -> Deeds {
        Deeds { realm, kills: 300, bosses: 2, objectives: 3, seconds: 400.7, ..Deeds::default() }
    }

    #[test]
    fn a_run_is_worth_what_it_did_times_its_realm() {
        let rules = RankingRules::shipped();
        let plain = rules.score(&deeds(RealmId::Emberwood), 0);
        let did = 300 * rules.kill + 2 * rules.boss + 3 * rules.objective;
        assert_eq!((plain.points, plain.share, plain.seconds), (did, 100, 400));
        for &realm in RealmId::ALL {
            let there = rules.score(&deeds(realm), 0);
            assert_eq!(there.points, did * rules.realms[&realm] / 100, "{realm:?}");
        }
        let tried = rules.score(&Deeds { trial: 2, ..deeds(RealmId::Emberwood) }, 0);
        assert_eq!(tried.share, 100 + 2 * rules.trial);
        assert!(tried.points > plain.points);
        assert_eq!(rules.score(&deeds(RealmId::Emberwood), 25).points, did * 125 / 100);
        let endless = Deeds { kills: u32::MAX, ..deeds(RealmId::Emberwood) };
        assert_eq!(rules.score(&endless, 0).points, Score::MOST);
    }

    #[test]
    fn the_less_a_run_was_helped_the_more_it_counts() {
        let tables = Tables::shipped();
        let rules = &tables.ranking;
        let of = |rarity: Rarity| {
            let every = GearId::ALL.iter().copied().filter(|&item| tables.gear.rarity(item) == rarity);
            Equipped::of(every)
        };
        let light = |forge: u64, gear: &Equipped| rules.light(forge, gear, &tables);
        let (bare, most) = (Equipped::default(), tables.forge.points.most);
        let steps = [
            light(0, &bare),
            light(5, &bare),
            light(5, &of(Rarity::Common)),
            light(5, &of(Rarity::Legendary)),
            light(most, &of(Rarity::Legendary)),
        ];
        assert!(steps.is_sorted_by(|a, b| a > b), "{steps:?}");
        assert_eq!(steps[4], 0, "who has it all gets nothing for it");
        assert!((100..400).contains(&steps[0]), "{steps:?}");
        assert_eq!(light(10_000, &of(Rarity::Legendary)), 0);
    }

    #[test]
    fn a_broken_file_is_refused() {
        for (from, to) in [("Caldera", "// Caldera"), ("legendary", "// legendary"), ("trial: ", "trial: 99")]
        {
            assert!(SHIPPED_RANKING.contains(from));
            let broken = SHIPPED_RANKING.replace(from, to);
            assert!(RankingRules::from_ron(&broken).is_err(), "{to}");
        }
    }

    #[test]
    fn players_are_ranked_among_those_with_as_many_realms_open() {
        let needed = 5;
        let mut profile = Profile::default();
        let fresh = league(&profile, needed);
        profile.realm_progress.entry(RealmId::Emberwood).or_default().objectives_done = needed;
        if fresh == 1 {
            assert_eq!(league(&profile, needed), 2);
        } else {
            assert_eq!(usize::from(fresh), RealmId::ALL.len(), "a build with everything open");
        }
    }

    #[test]
    fn more_points_come_first_then_the_quicker() {
        assert!(score(641, 900).beats(&score(640, 10)));
        assert!(score(640, 89).beats(&score(640, 90)));
        assert!(!score(640, 90).beats(&score(640, 90)), "a tie is no better");
    }

    /// The same answer and requests the server's own tests go by
    /// (`tools/stats-worker/test/daily.test.js`).
    #[test]
    fn the_servers_answer_is_read_and_its_requests_are_written() {
        let standings = Standings::read(include_str!("../../../tools/stats-worker/test/answer.txt")).unwrap();
        assert_eq!((standings.day, standings.league, standings.players), (365, 2, 3));
        assert_eq!(standings.top.len(), 3);
        let you = standings.you.unwrap();
        assert_eq!((you.rank, you.points, you.realm, you.seconds), (2, 640, RealmId::Frostfang, 431));
        assert_eq!(standings.top[1], you);
        assert_eq!(rank_name(Lang::En, you.name), "Golden Fox 42");
        assert_eq!(rank_name(Lang::Tr, you.name), "Altın Tilki 42");

        let (key, name) = (key_of(1, 2), you.name);
        let asks = [
            Request::Look { day: 365, league: 2, key: None },
            Request::Look { day: 365, league: 2, key: Some(key.clone()) },
            Request::Send { day: 365, league: 2, key: key.clone(), name, score: score(640, 431) },
            Request::Leave { day: 365, league: 2, key },
        ];
        let written: Vec<String> = asks.iter().map(Request::to_json).collect();
        let kept: Vec<&str> = include_str!("../../../tools/stats-worker/test/requests.txt").lines().collect();
        assert_eq!(written, kept);
    }

    #[test]
    fn anything_else_is_no_answer() {
        assert_eq!(Standings::read(""), None);
        assert_eq!(Standings::read("<html>Sign in to the café's network</html>"), None);
        let newer = "day 3\nleague 1\nplayers 9\nseason 2\nrow 1 200.200.1 1 emberwood 1\n\
                     row 2 0.0.1 5 the_moon 3\nrow 3 0.0.1 5 emberwood 3\n";
        let standings = Standings::read(newer).unwrap();
        assert_eq!((standings.top.len(), standings.top[0].rank, standings.you), (1, 3, None));
    }

    #[test]
    fn names_come_from_the_lists_and_read_back() {
        for roll in 0..60_000 {
            let name = RankName::from_roll(roll);
            assert_eq!(RankName::from_text(&name.to_text()), Some(name));
        }
        for broken in ["", "1.2", "1.2.0", "1.2.100", "99.2.3", "1.99.3", "1.2.3.4", "a.b.c"] {
            assert_eq!(RankName::from_text(broken), None, "{broken}");
        }
    }

    #[test]
    fn nothing_is_sent_before_the_player_joins() {
        let mut record = RankRecord::default();
        let mut dice = dice();
        assert!(record.record(365, score(90, 200)));
        assert_eq!(record.ask(365, NOON, 2, &mut dice), Request::Look { day: 365, league: 2, key: None });
        record.join();
        let sent = record.ask(365, NOON, 2, &mut dice);
        let Request::Send { ref key, name, score: best, .. } = sent else { panic!("{sent:?}") };
        assert_eq!((best, Some(name), Some(key)), (score(90, 200), record.name, record.key.as_ref()));
        assert!(is_key(key));
        assert_eq!(record.ask(365, NOON, 2, &mut dice), sent, "asked again until the server has it");
        record.answered(&sent);
        let look = Request::Look { day: 365, league: 2, key: Some(key.clone()) };
        assert_eq!(record.ask(365, NOON, 2, &mut dice), look);
        let moved = record.ask(365, NOON, 3, &mut dice);
        assert!(matches!(moved, Request::Send { league: 3, .. }), "a realm opened: {moved:?}");
    }

    #[test]
    fn a_better_run_while_the_answer_was_on_its_way_is_still_to_send() {
        let mut record = RankRecord { joined: true, ..Default::default() };
        record.record(365, score(90, 200));
        let sent = record.ask(365, NOON, 1, dice());
        record.record(365, score(95, 200));
        record.answered(&sent);
        assert!(matches!(
            record.ask(365, NOON, 1, dice()),
            Request::Send { score: Score { points: 95, .. }, .. }
        ));
    }

    #[test]
    fn only_a_better_run_is_sent_and_each_day_has_a_key_of_its_own() {
        let mut record = RankRecord { joined: true, ..Default::default() };
        let mut dice = dice();
        record.record(365, score(200, 400));
        let first = record.ask(365, NOON, 1, &mut dice);
        record.answered(&first);
        assert!(!record.record(365, score(150, 300)));
        assert_eq!(record.sent, Some(1), "the server has the better one");
        assert!(record.record(365, score(300, 400)) && record.sent.is_none());
        assert_eq!(record.best_on(365), Some(score(300, 400)));

        let name = record.name;
        assert!(record.record(366, score(9, 9)), "a new day starts over");
        assert_eq!((record.best_on(365), record.name), (None, name));
        let today = record.ask(366, NOON, 1, &mut dice);
        assert!(!first.to_json().contains(record.key.as_ref().unwrap()));
        record.answered(&today);
        assert_eq!(record.ask(367, NOON, 1, &mut dice), Request::Look { day: 367, league: 1, key: None });
        assert!(!record.record(367, score(0, 3)), "a run that did nothing is no result");
    }

    #[test]
    fn leaving_takes_the_days_result_off_and_sends_no_more() {
        let mut record = RankRecord::default();
        record.join();
        record.leave();
        assert!(record.leaving.is_none(), "nothing was sent");
        record.join();
        record.record(365, score(200, 400));
        let sent = record.ask(365, NOON, 1, dice());
        let key = record.key.clone().unwrap();
        record.leave();
        // Sent or not by now, it is to go, and until the server says so.
        record.answered(&sent);
        let off = Request::Leave { day: 365, league: 1, key };
        for _ in 0..2 {
            assert!(record.waits(365, NOON, 1));
            assert_eq!(record.ask(365, NOON, 1, dice()), off);
        }
        record.answered(&off);
        assert!(!record.waits(365, NOON, 1));
        let look = Request::Look { day: 365, league: 1, key: None };
        assert_eq!(record.ask(365, NOON, 1, dice()), look, "nothing says who asks");
        assert!(record.best_on(365).is_some(), "the result stays on the device");
    }

    #[test]
    fn who_joins_again_before_the_old_result_is_off_sends_it_anew_after() {
        let mut dice = dice();
        let mut record = RankRecord { joined: true, ..Default::default() };
        record.record(365, score(200, 400));
        record.ask(365, NOON, 1, &mut dice);
        let old = record.key.clone();
        record.leave();
        record.join();
        record.leave();
        record.join();
        let off = record.ask(365, NOON, 1, &mut dice);
        assert!(matches!(&off, Request::Leave { key, .. } if Some(key) == old.as_ref()), "{off:?}");
        record.answered(&off);
        let sent = record.ask(365, NOON, 1, &mut dice);
        assert!(matches!(&sent, Request::Send { key, .. } if Some(key) != old.as_ref()), "{sent:?}");
    }

    #[test]
    fn what_is_to_go_outlives_the_day_and_the_players_progress() {
        let mut record = RankRecord { joined: true, ..Default::default() };
        record.record(365, score(200, 400));
        record.ask(365, NOON, 1, dice());
        let key = record.key.clone().unwrap();
        let mut erased = record.erased();
        assert_eq!(erased, RankRecord { leaving: Some((365, key.clone())), ..Default::default() });
        erased.record(366, score(5, 5));
        assert!(erased.waits(366, NOON, 1));
        assert!(!erased.waits(367, NOON, 1), "the server drops it by itself");
        assert_eq!(erased.ask(366, NOON, 1, dice()), Request::Leave { day: 365, league: 1, key });
    }

    #[test]
    fn a_run_that_ends_past_midnight_is_still_sent_for_its_day() {
        let mut record = RankRecord { joined: true, ..Default::default() };
        record.record(365, score(200, 400));
        let just_past = DAY_SECONDS - 300;
        let sent = record.ask(366, just_past, 1, dice());
        assert!(matches!(sent, Request::Send { day: 365, .. }), "{sent:?}");
        assert!(!record.waits(366, NOON, 1), "too late by noon");
        assert!(matches!(record.ask(366, NOON, 1, dice()), Request::Look { day: 366, .. }));
        record.answered(&sent);
        assert!(!record.waits(366, just_past, 1));
        assert_eq!(record.ask(366, just_past, 1, dice()), Request::Look { day: 366, league: 1, key: None });
    }

    #[test]
    fn another_name_is_another_and_is_sent() {
        let mut record = RankRecord { joined: true, sent: Some(1), ..Default::default() };
        let name = record.named(77);
        assert_eq!(record.named(1_234), name, "kept once made");
        record.rename(77);
        assert!(record.name != Some(name) && record.sent.is_none());
    }

    #[test]
    fn the_record_reads_back_what_it_wrote() {
        let mut record = RankRecord::default();
        assert!(record.to_lines().is_empty());
        record.join();
        record.record(365, score(640, 431));
        record.ask(365, NOON, 2, dice());
        for sent in [None, Some(2)] {
            record.sent = sent;
            record.leaving = sent.map(|_| (364, key_of(3, 4)));
            let mut read = RankRecord::default();
            for line in record.to_lines() {
                let (key, value) = line.split_once('=').unwrap();
                assert!(read.read(key.strip_prefix("ranking.").unwrap(), value), "{line}");
            }
            assert_eq!(read, record);
        }
        assert!(!record.read("future", "1"));
        assert!(record.read("key", "no key") && record.key.is_none());
    }
}
