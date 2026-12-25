//! The lore scrolls' texts (#548), a file per realm, each told by its own
//! voice. Original stories; their names follow `docs/naming.md`.

mod buzkar;
mod kulzar;
mod kumsar;
mod sazkara;
mod yarpak;

use crate::profile::RealmId;
use crate::scrolls::{PER_REALM, ScrollId};

/// A scroll in English and in Turkish.
struct Page {
    title: [&'static str; 2],
    text: [&'static str; 2],
}

fn page(scroll: ScrollId) -> &'static Page {
    static REALMS: [&[Page; PER_REALM as usize]; 5] =
        [&yarpak::PAGES, &buzkar::PAGES, &kumsar::PAGES, &sazkara::PAGES, &kulzar::PAGES];
    let realm = match scroll.realm {
        RealmId::Emberwood => 0,
        RealmId::Frostfang => 1,
        RealmId::Sunscar => 2,
        RealmId::Marsh => 3,
        RealmId::Caldera => 4,
    };
    &REALMS[realm][usize::from(scroll.number.min(PER_REALM - 1))]
}

pub(super) fn title(scroll: ScrollId) -> [&'static str; 2] {
    page(scroll).title
}

pub(super) fn story(scroll: ScrollId) -> [&'static str; 2] {
    page(scroll).text
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// The longest scroll the storyteller's page has room for.
    const LONGEST: usize = 340;

    #[test]
    fn every_scroll_has_its_own_title_and_fits_its_page() {
        for lang in 0..2 {
            let mut titles = BTreeSet::new();
            for scroll in ScrollId::all() {
                assert!(titles.insert((scroll.realm, title(scroll)[lang])), "{scroll:?}: title used twice");
                assert!(title(scroll)[lang].chars().count() <= 30, "{scroll:?}: {}", title(scroll)[lang]);
                let length = story(scroll)[lang].chars().count();
                assert!((80..=LONGEST).contains(&length), "{scroll:?}: {length} letters in language {lang}");
            }
        }
    }
}
