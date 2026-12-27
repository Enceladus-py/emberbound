//! Lore scrolls (#548): rare finds in runs that tell the history of Alaz,
//! read at the storyteller in camp. Each realm has its own set, found in
//! the story's order, so a tale never starts in the middle. They give no
//! power. The texts are in the lexicon (`lexicon/scrolls`).

use std::collections::BTreeMap;

use crate::profile::RealmId;

/// How many scrolls each realm holds.
pub const PER_REALM: u8 = 24;

/// Mixed into the run's seed for the scrolls' own dice, so they never shift
/// the run's or the gear's.
pub const SCROLL_DROP_SALT: u64 = 0x5C20_1150_0A1A_0548;

/// One scroll: the `number`th of `realm`'s, from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct ScrollId {
    pub realm: RealmId,
    pub number: u8,
}

impl ScrollId {
    /// Every scroll of `realm`, in the story's order.
    pub fn of(realm: RealmId) -> impl Iterator<Item = ScrollId> {
        (0..PER_REALM).map(move |number| ScrollId { realm, number })
    }

    pub fn all() -> impl Iterator<Item = ScrollId> {
        RealmId::ALL.iter().flat_map(|&realm| ScrollId::of(realm))
    }
}

/// The scrolls found: how many of each realm's, saved as
/// `scrolls.<realm>=<count>`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scrolls(BTreeMap<RealmId, u8>);

impl Scrolls {
    pub fn found(&self, realm: RealmId) -> u8 {
        self.0.get(&realm).copied().unwrap_or(0).min(PER_REALM)
    }

    pub fn has(&self, scroll: ScrollId) -> bool {
        scroll.number < self.found(scroll.realm)
    }

    /// Finds `realm`'s next scroll; `None` once all of them are found.
    pub fn find(&mut self, realm: RealmId) -> Option<ScrollId> {
        let number = self.found(realm);
        (number < PER_REALM).then(|| {
            self.0.insert(realm, number + 1);
            ScrollId { realm, number }
        })
    }

    /// Sets how many of `realm`'s are found, as a save says it.
    pub(crate) fn set(&mut self, realm: RealmId, found: u8) {
        self.0.insert(realm, found);
    }

    /// What the save keeps: every realm with a scroll found.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (RealmId, u8)> {
        self.0.iter().filter(|(_, found)| **found > 0).map(|(&realm, &found)| (realm, found))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_realms_scrolls_are_found_in_order_until_none_is_left() {
        let mut scrolls = Scrolls::default();
        for scroll in ScrollId::of(RealmId::Marsh) {
            assert!(!scrolls.has(scroll));
            assert_eq!(scrolls.find(RealmId::Marsh), Some(scroll));
            assert!(scrolls.has(scroll));
        }
        assert_eq!(scrolls.find(RealmId::Marsh), None);
        assert_eq!((scrolls.found(RealmId::Marsh), scrolls.found(RealmId::Caldera)), (PER_REALM, 0));
    }
}
