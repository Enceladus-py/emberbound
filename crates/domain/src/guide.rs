//! The guide for newcomers to the Hearth camp: the story told the first time
//! the camp opens, what each of its people says about themselves the first
//! time they are talked to, and the guide's pages, to look things up later.
//!
//! The people join the camp a few at a time (`after_runs` in
//! `assets/data/hub.ron`), and so do the pages ([`Topic::after_runs`]), so
//! nobody has everything explained to them at once. The texts are the
//! lexicon's; what of it a player has seen is [`Guide`], kept in the profile.
//! Nothing here touches gameplay.

use std::collections::BTreeSet;

use crate::hub::NpcId;

/// Who speaks a line of the opening story.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Speaker {
    Storyteller,
    Tamrin,
    Kivo,
}

/// Who speaks each line of the opening story, in order. The words are
/// `Key::StoryText`.
pub const STORY: [Speaker; 8] = [
    Speaker::Storyteller,
    Speaker::Storyteller,
    Speaker::Storyteller,
    Speaker::Tamrin,
    Speaker::Kivo,
    Speaker::Storyteller,
    Speaker::Tamrin,
    Speaker::Storyteller,
];

/// How many lines the opening story has.
pub const STORY_PAGES: u8 = STORY.len() as u8;

/// The most letters a line of it has: it is heard once, after the first run, so
/// it is a few words to tap through, not pages to read.
pub const STORY_LETTERS: usize = 110;

/// What a player has been shown of the camp.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Guide {
    /// The opening story was read, or skipped. Saved as `guide.story=`.
    pub story: bool,
    /// Who has introduced themselves, saved as `guide.met=<slug>,...`.
    pub met: BTreeSet<NpcId>,
}

impl Guide {
    /// Someone who played before the guide was there: they know the camp.
    pub fn known() -> Self {
        Self { story: true, met: NpcId::ALL.iter().copied().collect() }
    }

    /// `npc` has introduced themselves; whether this was the first time.
    pub fn meet(&mut self, npc: NpcId) -> bool {
        self.met.insert(npc)
    }

    pub fn knows(&self, npc: NpcId) -> bool {
        self.met.contains(&npc)
    }

    pub fn knows_all(&self) -> bool {
        NpcId::ALL.iter().all(|&npc| self.knows(npc))
    }
}

/// A page of the guide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Topic {
    /// Blows, the special move, embers and levels.
    Fight,
    /// The powers picked at a level.
    Kut,
    /// The dragon friend.
    Dragon,
    /// Bosses, and how they grow with the hero.
    Bosses,
    /// Who does what in the camp.
    Camp,
    /// The lairs that feed the dragon.
    Lairs,
    /// Orders, chests, gear, scrolls and the merchant.
    Finds,
    /// Weather, herds, tides, wishing trees and balbals.
    Wilds,
    /// How realms open, and Ember Trials.
    Realms,
}

impl Topic {
    pub const ALL: [Topic; 9] = [
        Topic::Fight,
        Topic::Kut,
        Topic::Dragon,
        Topic::Bosses,
        Topic::Camp,
        Topic::Lairs,
        Topic::Finds,
        Topic::Wilds,
        Topic::Realms,
    ];

    /// Runs played before the page opens: what a first run needs is there at
    /// once, the rest once it can mean something.
    pub fn after_runs(self) -> u32 {
        match self {
            Topic::Fight | Topic::Kut | Topic::Dragon | Topic::Bosses | Topic::Camp => 0,
            Topic::Lairs | Topic::Finds => 1,
            Topic::Wilds | Topic::Realms => 2,
        }
    }

    pub fn open(self, runs: u32) -> bool {
        runs >= self.after_runs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_is_met_once() {
        let mut guide = Guide::default();
        assert!(!guide.knows(NpcId::Smith));
        assert!(guide.meet(NpcId::Smith));
        assert!(!guide.meet(NpcId::Smith), "the second talk is a greeting like any other");
        assert!(guide.knows(NpcId::Smith) && !guide.knows(NpcId::Tailor));
        assert!(Guide::known().knows_all() && !guide.knows_all());
    }

    #[test]
    fn the_story_is_told_in_short_lines() {
        use crate::lexicon::{Key, Lang, text};
        for (line, lang) in (0..STORY_PAGES).flat_map(|line| Lang::ALL.map(|lang| (line, lang))) {
            let letters = text(lang, Key::StoryText(line)).chars().count();
            assert!((1..=STORY_LETTERS).contains(&letters), "{lang:?} {line}: {letters}");
        }
    }

    #[test]
    fn a_first_run_has_its_pages_and_the_rest_follow() {
        assert!(Topic::Fight.open(0) && !Topic::Wilds.open(0));
        assert!(Topic::ALL.iter().all(|topic| topic.open(2)));
        assert!(Topic::ALL.is_sorted_by_key(|topic| topic.after_runs()), "those still shut come last");
    }
}
