//! The day, and what the profile keeps of its missions ([`crate::missions`]):
//! the three drawn for it and how far each has got, and the streak of days in
//! a row on which one was done. Days are counted in UTC from [`EPOCH_DAY`].

use crate::lexicon::{Key, Lang, fill, text};
use crate::missions::{Deeds, Mission, PER_DAY};
use crate::profile::RealmId;
use crate::records::BestRun;

/// Days are counted from 2026-01-01 (UTC), day 0.
pub const EPOCH_DAY: u64 = 20_454;
/// Seconds in a day.
const DAY_SECONDS: u64 = 86_400;

/// The day number for `unix_seconds` (seconds since 1970-01-01 UTC).
pub fn day_of(unix_seconds: u64) -> u32 {
    (unix_seconds / DAY_SECONDS).saturating_sub(EPOCH_DAY) as u32
}

/// What the profile keeps of the daily missions.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DailyRecord {
    /// The last day a mission was done.
    pub day: Option<u32>,
    /// Days in a row, up to `day`, on which one was.
    pub streak: u32,
    /// The longest such streak.
    pub longest: u32,
    /// The day the missions were drawn for.
    pub drawn: Option<u32>,
    pub missions: Vec<Mission>,
}

/// What a run or a flight did for the day's missions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tally {
    /// Missions it finished.
    pub done: u32,
    /// The Dragon Scales they pay.
    pub scales: u64,
}

impl DailyRecord {
    /// Whether `today` has no missions yet. A clock set back by a day keeps
    /// tomorrow's; one that was further ahead was wrong, and starts over.
    pub fn wants_missions(&self, today: u32) -> bool {
        self.missions.is_empty() || !self.drawn.is_some_and(|drawn| drawn == today || drawn == today + 1)
    }

    /// Posts `today`'s missions.
    pub fn post(&mut self, today: u32, missions: Vec<Mission>) {
        self.drawn = Some(today);
        self.missions = missions;
    }

    /// How many of the missions are done.
    pub fn done(&self) -> usize {
        self.missions.iter().filter(|mission| mission.is_done()).count()
    }

    /// Whether missions are up and every one is done.
    pub fn all_done(&self) -> bool {
        !self.missions.is_empty() && self.done() == self.missions.len()
    }

    /// Counts a finished run. A run begun before midnight still counts for
    /// the missions it was begun with.
    pub fn count_run(&mut self, run: &Deeds) -> Tally {
        self.count(|mission| mission.count_run(run))
    }

    /// Counts a flight over the ember vale that caught `points`.
    pub fn count_flight(&mut self, points: u32) -> Tally {
        self.count(|mission| mission.count_flight(points))
    }

    /// Counts something for every mission: each it finishes pays, and the
    /// day's first carries the streak on, which pays more each week.
    fn count(&mut self, mut finishes: impl FnMut(&mut Mission) -> bool) -> Tally {
        let mut tally = Tally::default();
        for mission in &mut self.missions {
            if finishes(mission) {
                tally.done += 1;
                tally.scales += mission.pay;
            }
        }
        // The day before the last one counted is a clock set back.
        let counted = |day: u32| self.day.is_some_and(|last| last == day || last == day + 1);
        if let Some(day) = self.drawn.filter(|&day| tally.done > 0 && !counted(day)) {
            self.streak = if self.day.is_some_and(|last| last + 1 == day) { self.streak + 1 } else { 1 };
            self.day = Some(day);
            self.longest = self.longest.max(self.streak);
            tally.scales += crate::looks::streak_scales(self.streak);
        }
        tally
    }

    /// `key=value` lines for the profile, read back by [`DailyRecord::read`].
    pub fn to_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(day) = self.day {
            lines.push(format!("daily.day={day}"));
            lines.push(format!("daily.streak={}", self.streak));
            lines.push(format!("daily.longest={}", self.longest));
        }
        if let Some(drawn) = self.drawn {
            lines.push(format!("daily.drawn={drawn}"));
            let missions = self.missions.iter().filter_map(|mission| ron::to_string(mission).ok());
            lines.extend(missions.map(|mission| format!("daily.mission={mission}")));
        }
        lines
    }

    /// Reads one line [`DailyRecord::to_lines`] wrote (`field` is the key
    /// after `daily.`). Returns whether the field is one of its own. A
    /// mission it can't read is left out.
    pub fn read(&mut self, field: &str, value: &str) -> bool {
        match field {
            "day" => self.day = value.parse().ok().or(self.day),
            "streak" => self.streak = value.parse().unwrap_or(self.streak),
            "longest" => self.longest = value.parse().unwrap_or(self.longest),
            "drawn" => self.drawn = value.parse().ok().or(self.drawn),
            "mission" => {
                if self.missions.len() < PER_DAY
                    && let Ok(mission) = ron::from_str::<Mission>(value)
                {
                    self.missions.push(mission);
                }
            }
            // From when the daily was one set run: let go.
            "best" | "orders" => {}
            _ => return false,
        }
        true
    }

    /// The streak as it stands on `day`: kept while a mission was done
    /// yesterday or today, broken after a day missed.
    pub fn streak_on(&self, day: u32) -> u32 {
        match self.day {
            Some(last) if last.abs_diff(day) <= 1 => self.streak,
            _ => 0,
        }
    }
}

/// How the day stands, in a line: when the next missions come
/// (`seconds_left`) once all are done; the streak to keep, if none is done
/// yet and yesterday's was; else how many are.
pub fn status_line(lang: Lang, record: &DailyRecord, today: u32, seconds_left: u32) -> String {
    if record.all_done() {
        let minutes = seconds_left.div_ceil(60);
        return fill(lang, Key::DailyNextIn, &[&(minutes / 60), &(minutes % 60)]);
    }
    match record.streak_on(today) {
        streak if streak > 0 && record.done() == 0 => fill(lang, Key::DailyKeepStreak, &[&streak]),
        _ => fill(lang, Key::DailyTally, &[&record.done(), &record.missions.len()]),
    }
}

/// Where the game is played, for a shared result.
pub const GAME_ADDRESS: &str = "https://enceladus-py.github.io/emberbound/";

/// What a player shares after a run: its realm, how it ended and when, what
/// it slew and where to play. Nothing about the player.
pub fn share_text(lang: Lang, realm: RealmId, cleared: bool, run: BestRun) -> String {
    let seconds = run.elapsed.max(0.0) as u32;
    let time = format!("{:02}:{:02}", seconds / 60, seconds % 60);
    [
        fill(lang, Key::ShareRun, &[&text(lang, Key::Realm(realm))]),
        fill(lang, if cleared { Key::ShareCleared } else { Key::ShareFell }, &[&time]),
        fill(lang, Key::ShareTally, &[&run.kills, &run.dragons_slain, &run.chain]),
        GAME_ADDRESS.to_string(),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bestiary::MonsterKind;
    use crate::looks::WEEKLY_STREAK_SCALES;
    use crate::missions::{Deed, Subject};

    fn missions() -> Vec<Mission> {
        let mission = |deed, about, goal, pay| Mission { deed, about, goal, done: 0, pay };
        vec![
            mission(Deed::Slay, Subject::Any, 10, 3),
            mission(Deed::SlayKind, Subject::Monster(MonsterKind::Bat), 40, 3),
            mission(Deed::Vale, Subject::Any, 15, 5),
        ]
    }

    fn kills(kills: u32) -> Deeds {
        Deeds { kills, ..Deeds::default() }
    }

    #[test]
    fn days_count_from_new_year_2026_in_utc() {
        // 2026-01-01T00:00:00Z and a second before it.
        assert_eq!(day_of(1_767_225_600), 0);
        assert_eq!(day_of(1_767_225_599), 0, "before the epoch is day 0");
        assert_eq!(day_of(1_767_225_600 + 86_400 * 352 + 3_600), 352);
    }

    #[test]
    fn a_mission_pays_once_and_the_first_of_a_day_carries_the_streak() {
        let mut record = DailyRecord::default();
        assert_eq!(record.count_run(&kills(50)), Tally::default(), "nothing drawn, nothing paid");
        for day in 10..17 {
            assert!(record.wants_missions(day));
            record.post(day, missions());
            assert!(!record.wants_missions(day));
            assert_eq!(record.count_run(&kills(4)), Tally::default());
            assert_eq!(record.streak_on(day), day - 10, "none done yet today");
            let week = if day == 16 { WEEKLY_STREAK_SCALES } else { 0 };
            assert_eq!(record.count_run(&kills(9)), Tally { done: 1, scales: 3 + week });
            assert_eq!(record.count_run(&kills(9)), Tally::default());
            assert_eq!(record.count_flight(20), Tally { done: 1, scales: 5 }, "the streak counts a day once");
            assert_eq!((record.streak, record.done(), record.all_done()), (day - 9, 2, false));
        }
        record.post(18, missions());
        assert_eq!(record.streak_on(18), 0, "a day missed breaks it");
        record.count_flight(15);
        assert_eq!((record.streak, record.longest), (1, 7));
    }

    #[test]
    fn a_clock_set_back_a_day_neither_pays_again_nor_breaks_the_streak() {
        let mut record = DailyRecord::default();
        for day in 10..13 {
            record.post(day, missions());
            record.count_run(&kills(10));
        }
        assert!(!record.wants_missions(11), "tomorrow's stay");
        assert_eq!(record.streak_on(11), 3);
        record.post(11, missions());
        assert_eq!(record.count_run(&kills(10)).done, 1);
        assert_eq!((record.day, record.streak), (Some(12), 3));
        // One that was years ahead does not hold the missions up for years.
        record.post(9_000, missions());
        record.count_run(&kills(10));
        assert!(record.wants_missions(13));
        record.post(13, missions());
        record.count_run(&kills(10));
        assert_eq!((record.day, record.streak), (Some(13), 1));
    }

    #[test]
    fn the_record_reads_back_what_it_wrote() {
        let read = |lines: Vec<String>| {
            let mut read = DailyRecord::default();
            for line in lines {
                let (key, value) = line.split_once('=').unwrap();
                assert!(read.read(key.strip_prefix("daily.").unwrap(), value));
            }
            read
        };
        let mut record = DailyRecord::default();
        assert!(record.to_lines().is_empty(), "nothing saved before the first missions");
        record.post(3, missions());
        assert_eq!(read(record.to_lines()), record);
        record.count_run(&kills(10));
        assert_eq!(read(record.to_lines()), record);
        let mut newer = record.clone();
        newer.missions.pop();
        let before = newer.clone();
        assert!(!newer.read("future", "1"), "a field it doesn't know is left to the profile");
        assert!(newer.read("mission", "(deed:Juggle)") && newer.read("best", "1,2,3,4,5"));
        assert_eq!(newer, before, "a newer build's mission and an old daily's best change nothing");
    }

    #[test]
    fn the_line_fits_the_day() {
        let mut record = DailyRecord::default();
        record.post(10, missions());
        assert_eq!(status_line(Lang::En, &record, 10, 3_600), "0 of 3 done");
        record.count_run(&kills(10));
        assert_eq!(status_line(Lang::En, &record, 10, 3_600), "1 of 3 done");
        record.post(11, missions());
        assert_eq!(status_line(Lang::En, &record, 11, 3_600), "Keep your 1-day streak");
        for mission in &mut record.missions {
            mission.done = mission.goal;
        }
        assert_eq!(status_line(Lang::En, &record, 11, 5 * 3_600 + 12 * 60), "All done! New ones in 5h 12m");
    }

    #[test]
    fn a_shared_result_tells_the_run() {
        let run = BestRun { dragons_slain: 2, level: 14, kills: 312, elapsed: 371.9, chain: 4 };
        assert_eq!(
            share_text(Lang::En, RealmId::Marsh, false, run),
            "Alazar: Dragon of Embers - Sazkara\nFell at 06:11\n312 slain, 2/4 bosses\nhttps://enceladus-py.github.io/emberbound/"
        );
        let won = share_text(Lang::Tr, RealmId::Emberwood, true, run);
        assert!(won.contains("Yarpak Ormanı\n06:11 içinde temizlendi"), "{won}");
    }
}
