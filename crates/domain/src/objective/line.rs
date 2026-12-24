//! How an objective reads on screen: its title, with its numbers filled in.

use super::{EliteTrait, Objective, ObjectiveState};
use crate::bestiary::MonsterKind;
use crate::lexicon::{Key, Lang, fill, text};

/// An elite's name: its trait, then its kind.
pub fn elite_name(lang: Lang, kind: MonsterKind, quirk: EliteTrait) -> String {
    fill(lang, Key::EliteName, &[&text(lang, Key::EliteTrait(quirk)), &text(lang, Key::Monster(kind))])
}

/// An objective's line in the tracker (and on the end screens), in natural
/// case: the title it was drawn with, and how far it has got.
pub fn line(lang: Lang, state: &ObjectiveState) -> String {
    let kind = state.objective.kind();
    let key = Key::ObjectiveTitle(kind, state.title % kind.titles());
    let so_far = state.progress.min(state.objective.goal());
    match state.objective {
        Objective::Relic { .. } => text(lang, key).to_owned(),
        Objective::Elite { kind, quirk } => fill(lang, key, &[&elite_name(lang, kind, quirk)]),
        Objective::Hunter { kind, count } => {
            fill(lang, key, &[&text(lang, Key::Monster(kind)), &so_far, &count])
        }
        Objective::Shrine { seconds: goal, .. }
        | Objective::Untouched { seconds: goal }
        | Objective::Captive { seconds: goal, .. } => fill(lang, key, &[&so_far, &goal]),
        Objective::Beacons { count: goal, .. }
        | Objective::Keen { count: goal }
        | Objective::Embers { amount: goal }
        | Objective::Cull { count: goal, .. }
        | Objective::Shards { count: goal, .. }
        | Objective::Cache { count: goal, .. }
        | Objective::Wisp { count: goal, .. }
        | Objective::Wander { tiles: goal } => fill(lang, key, &[&so_far, &goal]),
        Objective::Homecoming { .. } => {
            let stage = if state.progress == 0 { Key::HomecomingFind } else { Key::HomecomingCarry };
            fill(lang, key, &[&text(lang, stage)])
        }
        Objective::Frenzy { count, gap } => fill(lang, key, &[&so_far, &count, &gap]),
        Objective::Reckoning { minutes } => fill(lang, key, &[&minutes]),
        Objective::Ascent { level, minutes } => fill(lang, key, &[&level, &minutes]),
        Objective::Sprint { minutes, .. } => fill(lang, key, &[&minutes]),
        Objective::Purge { kind, count, minutes } => {
            fill(lang, key, &[&text(lang, Key::Monster(kind)), &so_far, &count, &minutes])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objective::{MAX_BEACONS, MAX_HOPS, MAX_SHARDS, ObjectiveKind};

    fn with(objective: Objective, progress: u32, title: u8) -> ObjectiveState {
        ObjectiveState { progress, title, ..ObjectiveState::new(objective) }
    }

    fn sample(kind: ObjectiveKind) -> Objective {
        match kind {
            ObjectiveKind::Relic => Objective::Relic { at: (4, 5) },
            ObjectiveKind::Elite => {
                Objective::Elite { kind: MonsterKind::Slime, quirk: EliteTrait::Shielded }
            }
            ObjectiveKind::Hunter => Objective::Hunter { kind: MonsterKind::Bat, count: 3 },
            ObjectiveKind::Shrine => Objective::Shrine { at: (1, 1), seconds: 12, radius: 40.0 },
            ObjectiveKind::Beacons => Objective::Beacons { at: [(0, 0); MAX_BEACONS], count: 3 },
            ObjectiveKind::Homecoming => Objective::Homecoming { ember: (9, 9), home: (0, 0), radius: 32.0 },
            ObjectiveKind::Untouched => Objective::Untouched { seconds: 30 },
            ObjectiveKind::Frenzy => Objective::Frenzy { count: 20, gap: 2 },
            ObjectiveKind::Keen => Objective::Keen { count: 15 },
            ObjectiveKind::Reckoning => Objective::Reckoning { minutes: 6 },
            ObjectiveKind::Embers => Objective::Embers { amount: 300 },
            ObjectiveKind::Ascent => Objective::Ascent { level: 8, minutes: 5 },
            ObjectiveKind::Cull => Objective::Cull { at: (20, 4), radius: 64.0, count: 20 },
            ObjectiveKind::Sprint => Objective::Sprint { at: (40, 0), minutes: 2 },
            ObjectiveKind::Purge => Objective::Purge { kind: MonsterKind::Bat, count: 15, minutes: 6 },
            ObjectiveKind::Wander => Objective::Wander { tiles: 400 },
            ObjectiveKind::Shards => Objective::Shards { at: [(0, 0); MAX_SHARDS], count: 5 },
            ObjectiveKind::Captive => Objective::Captive { at: (20, 4), radius: 36.0, seconds: 6 },
            ObjectiveKind::Cache => {
                Objective::Cache { at: (20, 4), radius: 72.0, kind: MonsterKind::Bat, count: 10 }
            }
            ObjectiveKind::Wisp => Objective::Wisp { at: [(0, 0); MAX_HOPS], count: 4 },
        }
    }

    #[test]
    fn lines_name_the_objective_and_its_progress_in_each_language() {
        let hunt = sample(ObjectiveKind::Hunter);
        assert_eq!(line(Lang::En, &with(hunt, 2, 0)), "Hunt Dusk Bat: 2/3");
        assert_eq!(line(Lang::Tr, &with(hunt, 2, 0)), "Akşam Yarasası avla: 2/3");
        assert_eq!(line(Lang::En, &with(hunt, 9, 1)), "Great hunt: Dusk Bat 3/3", "capped at the goal");
        assert_eq!(line(Lang::En, &with(sample(ObjectiveKind::Relic), 0, 0)), "Recover the relic");
        let elite = with(sample(ObjectiveKind::Elite), 0, 0);
        assert_eq!(line(Lang::En, &elite), "Slay the elite: Shielded Bog Slime");
        assert_eq!(line(Lang::Tr, &elite), "Seçkin düşmanı yen: Kalkanlı Bataklık Balçığı");
        assert_eq!(
            line(Lang::En, &with(sample(ObjectiveKind::Shrine), 5, 0)),
            "Kindle the ember shrine: 5/12 s"
        );
        assert_eq!(line(Lang::Tr, &with(sample(ObjectiveKind::Shrine), 5, 1)), "Ocağı tüttür: 5/12 sn");
        assert_eq!(line(Lang::En, &with(sample(ObjectiveKind::Beacons), 1, 0)), "Light the beacons: 1/3");
        let home = sample(ObjectiveKind::Homecoming);
        assert_eq!(line(Lang::En, &with(home, 0, 0)), "Bring the ember home: find it");
        assert_eq!(line(Lang::En, &with(home, 1, 0)), "Bring the ember home: carry it back");
        assert_eq!(
            line(Lang::En, &with(sample(ObjectiveKind::Frenzy), 7, 0)),
            "Frenzy: 7/20 slain, 2 s apart"
        );
        assert_eq!(line(Lang::En, &with(sample(ObjectiveKind::Reckoning), 0, 0)), "Slay a boss within 6 min");
        assert_eq!(
            line(Lang::Tr, &with(sample(ObjectiveKind::Ascent), 0, 0)),
            "5 dakika içinde 8. seviyeye ulaş"
        );
        let cull = with(sample(ObjectiveKind::Cull), 7, 0);
        assert_eq!(line(Lang::En, &cull), "Slay in the marked ring: 7/20");
        assert_eq!(line(Lang::Tr, &cull), "İşaretli halkada öldür: 7/20");
        assert_eq!(
            line(Lang::En, &with(sample(ObjectiveKind::Sprint), 0, 0)),
            "Reach the far stone within 2 min"
        );
        assert_eq!(
            line(Lang::Tr, &with(sample(ObjectiveKind::Sprint), 0, 0)),
            "2 dakika içinde uzak taşa ulaş"
        );
        let purge = with(sample(ObjectiveKind::Purge), 4, 0);
        assert_eq!(line(Lang::En, &purge), "Purge Dusk Bat: 4/15 within 6 min");
        assert_eq!(line(Lang::Tr, &purge), "6 dakikada Akşam Yarasası temizle: 4/15");
        assert_eq!(
            line(Lang::En, &with(sample(ObjectiveKind::Wander), 120, 0)),
            "Roam the land: 120/400 steps"
        );
        assert_eq!(line(Lang::Tr, &with(sample(ObjectiveKind::Wander), 120, 1)), "Göçer yolu: 120/400 adım");
        let shards = with(sample(ObjectiveKind::Shards), 2, 0);
        assert_eq!(line(Lang::En, &shards), "Gather the mirror's shards: 2/5");
        assert_eq!(line(Lang::Tr, &shards), "Ayna kırıklarını topla: 2/5");
        assert_eq!(
            line(Lang::En, &with(sample(ObjectiveKind::Captive), 3, 0)),
            "Free the caged eagle: 3/6 s unhurt"
        );
        assert_eq!(line(Lang::Tr, &with(sample(ObjectiveKind::Wisp), 1, 0)), "Bataklık ışığını izle: 1/4");
    }

    #[test]
    fn every_title_of_a_kind_reads_with_its_numbers_and_no_blank_left() {
        for kind in ObjectiveKind::ALL {
            for title in 0..kind.titles() {
                for lang in [Lang::En, Lang::Tr] {
                    let shown = line(lang, &with(sample(kind), 1, title));
                    assert!(!shown.contains('{'), "{kind:?} {title} {lang:?}: {shown}");
                    assert!(shown.chars().count() <= 48, "{kind:?} {title} {lang:?} is long: {shown}");
                }
                let numbers = |text: &str| {
                    text.split(|c: char| !c.is_ascii_digit()).filter(|part| !part.is_empty()).count()
                };
                let first = line(Lang::En, &with(sample(kind), 1, 0));
                let this = line(Lang::En, &with(sample(kind), 1, title));
                assert_eq!(numbers(&this), numbers(&first), "{kind:?} {title}: {this} vs {first}");
            }
        }
    }

    #[test]
    fn a_title_out_of_range_falls_back_to_one_that_exists() {
        let state = with(sample(ObjectiveKind::Keen), 0, 200);
        assert!(!line(Lang::En, &state).is_empty());
    }
}
