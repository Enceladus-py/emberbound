//! The phone's game service (#143): Google Play Games on Android, Game Center
//! on iOS. A player who links the game to their account there sees its
//! achievements beside those of their other games. The profile is the source of
//! truth: [`marks`] says how each achievement stands, and telling the service
//! the same twice changes nothing, so what was earned before linking, or
//! offline, gets there too.
//!
//! The service has to know the achievements first. [`steps`] and [`points`] say
//! how each is set up there, and [`play_metadata`] and its neighbours write the
//! files Google Play takes them all from (`scripts/achievements.sh`).

use crate::achievements::{Achievement, AchievementId, AchievementTable};
use crate::lexicon::{Key, Lang, achievement_blurb, text};
use crate::profile::Profile;

/// Where a player's achievements can be shown outside the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Service {
    /// Google Play Games.
    PlayGames,
    /// Apple's Game Center.
    GameCenter,
}

impl Service {
    pub const ALL: [Service; 2] = [Service::PlayGames, Service::GameCenter];
}

/// How one achievement stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark {
    pub id: AchievementId,
    /// How far it has got, of `target`: all the way once it is unlocked.
    pub now: u64,
    /// 1 for a feat done in one go.
    pub target: u64,
}

impl Mark {
    /// Game Center counts in percent.
    pub fn percent(&self) -> f64 {
        self.now as f64 * 100.0 / self.target.max(1) as f64
    }
}

/// The steps an achievement is counted in, if it takes more than one.
pub fn steps(achievement: &Achievement) -> Option<u64> {
    let (_, target) = achievement.condition.progress(&Profile::default())?;
    (target > 1).then_some(target)
}

/// How every achievement stands that `profile` has begun or unlocked.
pub fn marks(table: &AchievementTable, profile: &Profile) -> Vec<Mark> {
    let mark = |achievement: &Achievement| {
        let target = steps(achievement).unwrap_or(1);
        // An unlocked one stays so: what it counted may be less by now (the
        // gear worn, say). A locked one is never said to be done.
        let now = if profile.has_achievement(achievement.id) {
            target
        } else {
            let so_far = achievement.condition.progress(profile).map_or(0, |(now, _)| now);
            so_far.min(target - 1)
        };
        Mark { id: achievement.id, now, target }
    };
    table.all().iter().map(mark).filter(|mark| mark.now > 0).collect()
}

/// What an achievement is worth on the services, in points. Google Play takes
/// multiples of 5 up to 200, Apple up to 100, and Apple 1000 for all of them
/// together: new ones need room too.
pub fn points(id: AchievementId) -> u32 {
    use AchievementId::*;
    match id {
        FirstSteps | FirstSpoils | RisingFlame | CursedBargain => 5,
        Seasoned | MonsterBane | Hearthbound | KutCollector | Taskmaster | DailyDevotee => 10,
        FirstVictory | Dragonslayer | Blazing | Cleaver | SwiftHunter | Fellowship | FullyGirded => 20,
        FullArmory | ForgeMaster | FrostWalker | SandWalker | ReedWalker | AshWalker | RealmWalker
        | EmberVigil => 25,
        Champion | SwiftVictory | Heirloom | LegionBreaker => 40,
        Untouchable | FiveRealms | KurganHoard => 50,
    }
}

/// What Google Play calls an achievement in the file of IDs it gives
/// (`mobile/android/games-ids.xml`): `achievement_` and its English name in
/// small letters, with a `_` for all else.
pub fn play_name(id: AchievementId) -> String {
    let name = text(Lang::En, Key::AchievementName(id)).to_lowercase();
    format!("achievement_{}", name.replace(|c: char| !c.is_ascii_alphanumeric(), "_"))
}

/// A picture's file for the services' forms.
pub fn icon_file(id: AchievementId) -> String {
    format!("{}.png", id.slug())
}

/// `AchievementsMetadata.csv` of Google Play's import: name, description,
/// whether it is counted in steps, how many, hidden or not, points, and its
/// place in the list.
pub fn play_metadata(table: &AchievementTable) -> String {
    let line = |(place, achievement): (usize, &Achievement)| {
        let steps = steps(achievement);
        format!(
            "{},{},{},{},{},{},{}\n",
            text(Lang::En, Key::AchievementName(achievement.id)),
            achievement_blurb(Lang::En, achievement),
            if steps.is_some() { "True" } else { "False" },
            steps.map(|steps| steps.to_string()).unwrap_or_default(),
            if achievement.hidden { "Hidden" } else { "Revealed" },
            points(achievement.id),
            place + 1,
        )
    };
    table.all().iter().enumerate().map(line).collect()
}

/// `AchievementsLocalizations.csv`: the Turkish texts. English is the default
/// language there, which the file may not repeat.
pub fn play_localizations(table: &AchievementTable) -> String {
    let line = |achievement: &Achievement| {
        format!(
            "{},{},{},tr-TR\n",
            text(Lang::En, Key::AchievementName(achievement.id)),
            text(Lang::Tr, Key::AchievementName(achievement.id)),
            achievement_blurb(Lang::Tr, achievement),
        )
    };
    table.all().iter().map(line).collect()
}

/// `AchievementsIconsMappings.csv`: each one's picture ([`icon_file`]).
pub fn play_icons(table: &AchievementTable) -> String {
    let line = |achievement: &Achievement| {
        format!("{},{}\n", text(Lang::En, Key::AchievementName(achievement.id)), icon_file(achievement.id))
    };
    table.all().iter().map(line).collect()
}

/// What App Store Connect asks of each achievement, as a table to copy from:
/// Apple takes no file of them. The ID is the slug.
pub fn game_center_table(table: &AchievementTable) -> String {
    let mut lines =
        "ID\tPoints\tHidden\tName (en)\tDescription (en)\tName (tr)\tDescription (tr)\tImage\n".to_owned();
    for achievement in table.all() {
        let id = achievement.id;
        let words = Lang::ALL.map(|lang| {
            format!("{}\t{}", text(lang, Key::AchievementName(id)), achievement_blurb(lang, achievement))
        });
        let hidden = if achievement.hidden { "Yes" } else { "No" };
        lines +=
            &format!("{}\t{}\t{hidden}\t{}\t{}\n", id.slug(), points(id), words.join("\t"), icon_file(id));
    }
    lines
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use super::*;

    fn mark_of(profile: &Profile, id: AchievementId) -> Option<Mark> {
        marks(&AchievementTable::shipped(), profile).into_iter().find(|mark| mark.id == id)
    }

    #[test]
    fn a_new_player_has_only_their_first_hero_to_tell() {
        let first = Mark { id: AchievementId::Fellowship, now: 1, target: 3 };
        assert_eq!(marks(&AchievementTable::shipped(), &Profile::default()), [first]);
    }

    #[test]
    fn a_counter_tells_its_steps_and_an_unlock_all_of_them() {
        let mut profile = Profile::default();
        profile.stats.kills = 300;
        profile.stats.victories = 1;
        let bane = Mark { id: AchievementId::MonsterBane, now: 300, target: 1000 };
        assert_eq!(mark_of(&profile, AchievementId::MonsterBane), Some(bane));
        assert_eq!(bane.percent(), 30.0);
        // Met, but the game has yet to unlock it: not told before it is.
        assert_eq!(mark_of(&profile, AchievementId::FirstVictory), None);
        profile.stats.kills = 5000;
        assert_eq!(mark_of(&profile, AchievementId::MonsterBane).unwrap().now, 999);

        for id in [AchievementId::MonsterBane, AchievementId::FullyGirded, AchievementId::Cleaver] {
            profile.unlock_achievement(id, 1);
            let mark = mark_of(&profile, id).unwrap();
            assert_eq!((mark.now, mark.percent()), (mark.target, 100.0), "{id:?}, though nothing is worn");
        }
        assert_eq!(mark_of(&profile, AchievementId::Cleaver).unwrap().target, 1);
    }

    /// The services' own limits, so that what the script writes is taken.
    #[test]
    fn the_achievements_fit_both_stores() {
        let table = AchievementTable::shipped();
        for achievement in table.all() {
            let id = achievement.id;
            assert!(points(id).is_multiple_of(5) && (5..=100).contains(&points(id)), "{id:?}");
            assert!(steps(achievement).is_none_or(|steps| (2..=10_000).contains(&steps)), "{id:?}");
            for lang in Lang::ALL {
                let name = text(lang, Key::AchievementName(id));
                let blurb = achievement_blurb(lang, achievement);
                assert!(name.chars().count() <= 100 && blurb.chars().count() <= 500);
                assert!(!format!("{name}{blurb}").contains([',', '"', '\n', '{']), "{name}: {blurb}");
            }
        }
        let total: u32 = table.all().iter().map(|achievement| points(achievement.id)).sum();
        assert!(total <= 1000, "{total} points");
        let names: BTreeSet<_> = table.all().iter().map(|achievement| play_name(achievement.id)).collect();
        assert_eq!(names.len(), table.all().len(), "told apart by their names");
        assert!(table.all().len() <= 100);
        assert_eq!(play_name(AchievementId::Champion), "achievement_champion_of_the_flame");
    }

    #[test]
    fn the_import_files_have_a_line_for_each() {
        let table = AchievementTable::shipped();
        let metadata = play_metadata(&table);
        assert!(metadata.contains("Monster Bane,Slay 1000 monsters,True,1000,Revealed,10,5\n"), "{metadata}");
        assert!(metadata.contains("Cursed Bargain,Take a cursed kut,False,,Hidden,5,"), "{metadata}");
        assert!(metadata.lines().all(|line| line.split(',').count() == 7));
        let localized = play_localizations(&table);
        assert!(localized.contains("Monster Bane,Canavar Belası,1000 canavar öldür,tr-TR\n"), "{localized}");
        assert!(localized.lines().all(|line| line.split(',').count() == 4));
        for file in [metadata, localized, play_icons(&table)] {
            assert_eq!(file.lines().count(), table.all().len());
        }
        let apple = game_center_table(&table);
        assert!(apple.lines().all(|line| line.split('\t').count() == 8), "{apple}");
    }

    /// Once Google Play's IDs are in the repository, every achievement has one.
    #[test]
    fn every_achievement_has_a_google_play_id_once_there_are_any() {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mobile/android/games-ids.xml");
        let Ok(ids) = std::fs::read_to_string(&file) else { return };
        assert!(ids.contains("name=\"app_id\""), "the project's own ID");
        for achievement in AchievementTable::shipped().all() {
            let name = format!("name=\"{}\"", play_name(achievement.id));
            assert!(ids.contains(&name), "{} is not in games-ids.xml", play_name(achievement.id));
        }
    }
}
