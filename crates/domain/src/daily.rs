//! Daily challenge: one run a day that every player plays the same way.
//!
//! Each day (counted in UTC from [`EPOCH_DAY`]) draws a seed, a hero with a
//! weapon from their armory, a dragon friend, a realm and two boons to start
//! with. The draw is a pure function of the day, so every player gets the
//! same challenge without a server, and it uses heroes, dragons and realms
//! whether or not the player has unlocked them yet: a taste of what is still
//! to come. The profile keeps the day's best run and the streak of days in a
//! row a daily was played ([`DailyRecord`]).

use crate::boons::Boon;
use crate::lexicon::{Key, Lang, fill};
use crate::profile::{DragonId, HeroId, Loadout, RealmId};
use crate::records::BestRun;

/// Days are counted from 2026-01-01 (UTC), day 0.
pub const EPOCH_DAY: u64 = 20_454;
/// Seconds in a day.
const DAY_SECONDS: u64 = 86_400;

/// Boons a daily may start with: plain, strong and easy to read on the
/// first screen, never a curse or a pact.
const STARTERS: [Boon; 16] = [
    Boon::WhettedEdge,
    Boon::WardensVigor,
    Boon::Fleetfoot,
    Boon::KeenEye,
    Boon::EmberHeart,
    Boon::Wingbeat,
    Boon::Lodestone,
    Boon::Scalemail,
    Boon::SweepingArc,
    Boon::Kindling,
    Boon::Fervor,
    Boon::Thornhide,
    Boon::CrescentWave,
    Boon::TwinFlame,
    Boon::Wildfire,
    Boon::EmberWake,
];

/// The day number for `unix_seconds` (seconds since 1970-01-01 UTC).
pub fn day_of(unix_seconds: u64) -> u32 {
    (unix_seconds / DAY_SECONDS).saturating_sub(EPOCH_DAY) as u32
}

/// One day's challenge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Daily {
    pub day: u32,
    pub seed: u64,
    pub loadout: Loadout,
    pub boons: [Boon; 2],
    /// Two days in seven, from [`TWISTS_FROM`] on, the day's twist: a
    /// cursed pact to start with, great power at a price.
    pub twist: Option<Boon>,
}

/// The first day with twists (2026-12-21): the days before keep the
/// challenge they were played with.
pub const TWISTS_FROM: u32 = 354;

/// The pacts a twist may start a daily with.
const TWISTS: [Boon; 3] = [Boon::MoltenHeart, Boon::BloodPact, Boon::WindbornPact];

/// A well-mixed number from `day` and `salt`.
fn mix(day: u32, salt: u64) -> u64 {
    let mut x = (day as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// One of `list`, picked by `roll`.
fn pick<T: Copy>(list: &[T], roll: u64) -> T {
    list[(roll % list.len() as u64) as usize]
}

impl Daily {
    /// The challenge of `day`.
    pub fn of(day: u32) -> Self {
        let hero = pick(HeroId::ALL, mix(day, 1));
        let weapon = pick(&hero.armory(), mix(day, 2));
        let dragon = pick(DragonId::ALL, mix(day, 3));
        let realm = pick(RealmId::ALL, mix(day, 4));
        let first = pick(&STARTERS, mix(day, 5));
        let others: Vec<Boon> = STARTERS.iter().copied().filter(|&boon| boon != first).collect();
        let second = pick(&others, mix(day, 6));
        Self {
            day,
            seed: mix(day, 7) >> 1,
            loadout: Loadout { hero, weapon, dragon, realm },
            boons: [first, second],
            twist: (day >= TWISTS_FROM && mix(day, 8) % 7 < 2).then(|| pick(&TWISTS, mix(day, 9))),
        }
    }
}

/// What the profile keeps of the daily challenges.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DailyRecord {
    /// The last day a daily was played, and its best run.
    pub day: Option<u32>,
    pub best: Option<BestRun>,
    /// Days in a row, up to `day`, on which a daily was played.
    pub streak: u32,
    /// The longest such streak.
    pub longest: u32,
}

impl DailyRecord {
    /// Records a finished daily run of `day`. Returns whether it is the
    /// day's new best.
    pub fn record(&mut self, day: u32, run: BestRun) -> bool {
        match self.day {
            Some(last) if last == day => {}
            Some(last) if last + 1 == day => {
                self.streak += 1;
                self.best = None;
            }
            _ => {
                self.streak = 1;
                self.best = None;
            }
        }
        self.day = Some(day);
        self.longest = self.longest.max(self.streak);
        let better = self.best.is_none_or(|best| run.beats(&best));
        if better {
            self.best = Some(run);
        }
        better
    }

    /// The best run of `day`, if one was played that day.
    pub fn best_on(&self, day: u32) -> Option<BestRun> {
        if self.day == Some(day) { self.best } else { None }
    }

    /// `key=value` lines for the profile, read back by [`DailyRecord::read`].
    pub fn to_lines(&self) -> Vec<String> {
        let Some(day) = self.day else { return Vec::new() };
        let mut lines = vec![
            format!("daily.day={day}"),
            format!("daily.streak={}", self.streak),
            format!("daily.longest={}", self.longest),
        ];
        if let Some(best) = self.best {
            lines.push(format!(
                "daily.best={},{},{},{},{}",
                best.dragons_slain, best.level, best.kills, best.elapsed, best.chain
            ));
        }
        lines
    }

    /// Reads one line [`DailyRecord::to_lines`] wrote (`field` is the key
    /// after `daily.`). Returns whether the field is one of its own.
    pub fn read(&mut self, field: &str, value: &str) -> bool {
        match field {
            "day" => self.day = value.parse().ok().or(self.day),
            "streak" => self.streak = value.parse().unwrap_or(self.streak),
            "longest" => self.longest = value.parse().unwrap_or(self.longest),
            "best" => {
                let parts: Vec<&str> = value.split(',').map(str::trim).collect();
                if let [dragons, level, kills, elapsed, chain] = parts[..]
                    && let (Ok(dragons_slain), Ok(level), Ok(kills), Ok(elapsed), Ok(chain)) =
                        (dragons.parse(), level.parse(), kills.parse(), elapsed.parse::<f32>(), chain.parse())
                    && elapsed.is_finite()
                {
                    self.best = Some(BestRun { dragons_slain, level, kills, elapsed, chain });
                }
            }
            _ => return false,
        }
        true
    }

    /// The streak as it stands on `day`: kept while yesterday's or today's
    /// daily was played, broken after a day missed.
    pub fn streak_on(&self, day: u32) -> u32 {
        match self.day {
            Some(last) if last == day || last + 1 == day => self.streak,
            _ => 0,
        }
    }
}

/// The line under the main menu's daily button: once today's is played,
/// when the next comes (`seconds_left`); with yesterday's played, the
/// streak to keep; else today's realm, to tempt.
pub fn status_line(lang: Lang, record: &DailyRecord, today: u32, seconds_left: u32) -> String {
    if record.best_on(today).is_some() {
        let minutes = seconds_left.div_ceil(60);
        return fill(lang, Key::DailyNextIn, &[&(minutes / 60), &(minutes % 60)]);
    }
    let daily = Daily::of(today);
    let realm = crate::lexicon::text(lang, Key::Realm(daily.loadout.realm));
    match record.streak_on(today) {
        0 => match daily.twist {
            Some(twist) => fill(
                lang,
                Key::DailyTodayTwist,
                &[&realm, &crate::lexicon::text(lang, Key::BoonTitle(twist))],
            ),
            None => fill(lang, Key::DailyToday, &[&realm]),
        },
        streak => fill(lang, Key::DailyKeepStreak, &[&streak]),
    }
}

/// Where the game is played, for a shared result.
pub const GAME_ADDRESS: &str = "https://enceladus-py.github.io/emberbound/";

/// What a player shares after a daily run, to compare with friends who
/// played the same day: the day and its realm, how the run ended and when,
/// what it slew, the streak (from two days on) and where to play. Nothing
/// about the player.
pub fn share_text(lang: Lang, day: u32, realm: RealmId, cleared: bool, run: BestRun, streak: u32) -> String {
    let seconds = run.elapsed.max(0.0) as u32;
    let time = format!("{:02}:{:02}", seconds / 60, seconds % 60);
    let mut lines = vec![
        fill(lang, Key::ShareDaily, &[&(day + 1), &crate::lexicon::text(lang, Key::Realm(realm))]),
        fill(lang, if cleared { Key::ShareCleared } else { Key::ShareFell }, &[&time]),
        fill(lang, Key::ShareTally, &[&run.kills, &run.dragons_slain, &run.chain]),
    ];
    if streak > 1 {
        lines.push(fill(lang, Key::DailyStreak, &[&streak]));
    }
    lines.push(GAME_ADDRESS.to_string());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(dragons: u32, level: u32) -> BestRun {
        BestRun { dragons_slain: dragons, level, kills: 10, elapsed: 60.0, chain: 3 }
    }

    /// The daily button says when the next daily comes once today's is
    /// played, the streak to keep when only yesterday's is, and else
    /// From the first twist day on, about two days in seven start with a
    /// cursed pact, always one of the twists, the same for every player;
    /// the days before keep their challenge.
    #[test]
    fn some_days_bring_a_twist() {
        assert!((0..TWISTS_FROM).all(|day| Daily::of(day).twist.is_none()));
        let twisted: Vec<Boon> =
            (TWISTS_FROM..TWISTS_FROM + 700).filter_map(|day| Daily::of(day).twist).collect();
        assert!((150..250).contains(&twisted.len()), "{} of 700 days", twisted.len());
        assert!(twisted.iter().all(|boon| boon.is_cursed()));
        for pact in TWISTS {
            assert!(twisted.contains(&pact), "{pact:?} never comes");
        }
        let day = (TWISTS_FROM..).find(|&day| Daily::of(day).twist.is_some()).unwrap();
        let line = status_line(Lang::En, &DailyRecord::default(), day, 3_600);
        let pact = crate::lexicon::text(Lang::En, Key::BoonTitle(Daily::of(day).twist.unwrap()));
        assert!(line.ends_with(&format!("with {pact}")), "{line}");
    }

    /// today's realm.
    #[test]
    fn the_daily_line_fits_the_day() {
        let run = BestRun { dragons_slain: 1, level: 9, kills: 120, elapsed: 200.0, chain: 3 };
        let mut record = DailyRecord::default();
        let fresh = status_line(Lang::En, &record, 10, 3_600);
        assert_eq!(
            fresh,
            format!("Today: {}", crate::lexicon::text(Lang::En, Key::Realm(Daily::of(10).loadout.realm)))
        );
        record.record(9, run);
        record.record(10, run);
        assert_eq!(status_line(Lang::En, &record, 10, 5 * 3_600 + 12 * 60), "Done! Next in 5h 12m");
        assert_eq!(status_line(Lang::En, &record, 11, 86_400), "Keep your 2-day streak");
    }

    /// A shared result names the day, the realm, the outcome and the tally,
    /// the streak once there is one, and where to play.
    #[test]
    fn a_shared_result_tells_the_day_and_the_run() {
        let run = BestRun { dragons_slain: 2, level: 14, kills: 312, elapsed: 371.9, chain: 4 };
        let text = share_text(Lang::En, 41, RealmId::Marsh, false, run, 3);
        assert_eq!(
            text,
            "Alaz daily #42 - Sazkara\nFell at 06:11\n312 slain, 2/4 bosses\n3 days in a row\nhttps://enceladus-py.github.io/emberbound/"
        );
        let first = share_text(Lang::Tr, 0, RealmId::Emberwood, true, run, 1);
        assert!(
            first.starts_with("Alaz günün sınavı #1 - Yarpak Ormanı\n06:11 içinde temizlendi"),
            "{first}"
        );
        assert!(!first.contains("gün üst üste"), "no streak on a first day: {first}");
    }

    #[test]
    fn days_count_from_new_year_2026_in_utc() {
        // 2026-01-01T00:00:00Z and a second before it.
        assert_eq!(day_of(1_767_225_600), 0);
        assert_eq!(day_of(1_767_225_599), 0, "before the epoch is day 0");
        assert_eq!(day_of(1_767_225_600 + 86_400 * 352 + 3_600), 352);
    }

    #[test]
    fn every_player_gets_the_same_challenge_each_day() {
        assert_eq!(Daily::of(42), Daily::of(42));
        assert_ne!(Daily::of(42).seed, Daily::of(43).seed);
    }

    #[test]
    fn a_daily_is_playable_and_varied() {
        let days: Vec<Daily> = (0..365).map(Daily::of).collect();
        for daily in &days {
            assert!(daily.loadout.hero.armory().contains(&daily.loadout.weapon));
            assert_ne!(daily.boons[0], daily.boons[1]);
            assert!(daily.boons.iter().all(|boon| !boon.is_cursed()));
        }
        for realm in RealmId::ALL {
            assert!(days.iter().any(|d| d.loadout.realm == *realm), "{realm:?} comes up in a year");
        }
        for hero in HeroId::ALL {
            assert!(days.iter().any(|d| d.loadout.hero == *hero), "{hero:?} comes up in a year");
        }
        let repeats = days.windows(2).filter(|pair| pair[0].loadout == pair[1].loadout).count();
        assert!(repeats < 10, "two days running rarely play the same way ({repeats})");
    }

    #[test]
    fn the_record_keeps_the_days_best_and_the_streak() {
        let mut record = DailyRecord::default();
        assert!(record.record(10, run(0, 4)));
        assert!(!record.record(10, run(0, 3)), "a worse run is not the best");
        assert!(record.record(10, run(1, 3)), "a boss slain beats levels");
        assert_eq!(record.best_on(10), Some(run(1, 3)));
        assert_eq!(record.streak_on(10), 1);

        assert!(record.record(11, run(0, 2)), "a new day starts a new best");
        assert_eq!(record.best_on(11), Some(run(0, 2)));
        assert_eq!(record.best_on(10), None);
        assert_eq!((record.streak_on(11), record.streak_on(12), record.streak_on(13)), (2, 2, 0));

        record.record(14, run(0, 2));
        assert_eq!((record.streak, record.longest), (1, 2), "a missed day breaks the streak");
    }

    #[test]
    fn the_record_reads_back_what_it_wrote() {
        let mut record = DailyRecord::default();
        assert!(record.to_lines().is_empty(), "nothing saved before the first daily");
        record.record(3, run(1, 5));
        record.record(4, run(2, 7));
        let mut read = DailyRecord::default();
        for line in record.to_lines() {
            let (key, value) = line.split_once('=').unwrap();
            assert!(read.read(key.strip_prefix("daily.").unwrap(), value));
        }
        assert_eq!(read, record);
        assert!(!read.read("future", "1"), "a field it doesn't know is left to the profile");
        read.read("best", "garbage");
        assert_eq!(read.best, record.best, "a damaged value keeps what was read");
    }
}
