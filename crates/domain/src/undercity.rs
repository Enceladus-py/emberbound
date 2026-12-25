//! The undercity (#549): a hall for each realm under the camp, where every
//! foe beaten there stands in stone. Which foes a hall holds comes from the
//! realm's own data; how many were beaten from the profile.

use crate::bestiary::{Foe, Slain};
use crate::profile::RealmId;
use crate::realm::Realms;

/// The foes of `realm`'s hall: its monsters, its bosses in the order they
/// are fought, then the encore's own. A foe met in several realms stands
/// only in the first of them.
pub fn hall(realms: &Realms, realm: RealmId) -> Vec<Foe> {
    let mut met = Vec::new();
    for &each in RealmId::ALL {
        let before = met.len();
        let spec = realms.spec(each);
        let monsters = spec.monsters(false).into_iter().map(Foe::Monster);
        let bosses = spec.bosses.iter().flat_map(|step| step.bosses());
        for foe in monsters.chain(bosses.chain(spec.encore.iter().copied()).map(Foe::Boss)) {
            if !met.contains(&foe) {
                met.push(foe);
            }
        }
        if each == realm {
            return met.split_off(before);
        }
    }
    Vec::new()
}

/// How many of `foes` were beaten at least once.
pub fn beaten(foes: &[Foe], slain: &Slain) -> usize {
    foes.iter().filter(|&&foe| slain.count(foe) > 0).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_foe_stands_in_one_hall() {
        let realms = Realms::default();
        let mut foes: Vec<Foe> = RealmId::ALL.iter().flat_map(|&realm| hall(&realms, realm)).collect();
        foes.sort();
        let mut all: Vec<Foe> = Foe::all().collect();
        all.sort();
        assert_eq!(foes, all);
        for &realm in RealmId::ALL {
            assert!((6..=12).contains(&hall(&realms, realm).len()), "{realm:?} fits its hall");
        }
    }
}
