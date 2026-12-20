//! Looks: cosmetics bought with Dragon Scales (#64, #76).
//!
//! A [`Dye`] recolours the cloth a hero wears: Tamrin's cloak, Tozgun's
//! hood, Odhan's robe. A dye bought once can be worn by every hero, and each
//! hero wears their own pick ([`Wardrobe`]). Looks never change how a run
//! plays.
//!
//! Scales come from the daily challenge (the first run of each day, and
//! more on every seventh day in a row, see [`daily_scales`]), and later from
//! the platform's store, so every player can earn a look by playing.

use std::collections::{BTreeMap, BTreeSet};

use crate::profile::{HeroId, slug_id};

slug_id! {
    /// A colour for a hero's cloth.
    Dye {
        /// A deep ember red.
        #[default]
        Ember => "ember",
        /// Glacier blue.
        Frost => "frost",
        /// Royal violet.
        Royal => "royal",
        /// Burnished gold.
        Gilded => "gilded",
        /// Midnight black with a blue sheen.
        Night => "night",
        /// Dragon jade.
        Jade => "jade",
        /// Rose pink.
        Rose => "rose",
    }
}

impl Dye {
    /// What the dye costs in Dragon Scales.
    pub fn price(self) -> u64 {
        match self {
            Dye::Ember | Dye::Frost | Dye::Jade => 20,
            Dye::Royal | Dye::Rose => 30,
            Dye::Gilded | Dye::Night => 45,
        }
    }
}

/// Scales for the first daily run of a day.
pub const DAILY_SCALES: u64 = 5;
/// More Scales on every seventh day in a row.
pub const WEEKLY_STREAK_SCALES: u64 = 15;

/// The Scales a daily run earns: [`DAILY_SCALES`] for the day's first run
/// (`first_today`), and [`WEEKLY_STREAK_SCALES`] more when that run makes a
/// streak of a whole number of weeks.
pub fn daily_scales(first_today: bool, streak: u32) -> u64 {
    if !first_today {
        return 0;
    }
    let weekly = if streak > 0 && streak.is_multiple_of(7) { WEEKLY_STREAK_SCALES } else { 0 };
    DAILY_SCALES + weekly
}

/// Why a dye couldn't be bought or worn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookError {
    AlreadyOwned,
    NotEnoughScales,
    NotOwned,
}

/// The dyes owned and the one each hero wears.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Wardrobe {
    pub owned: BTreeSet<Dye>,
    /// A hero missing here wears their own colours.
    pub worn: BTreeMap<HeroId, Dye>,
}

impl Wardrobe {
    pub fn owns(&self, dye: Dye) -> bool {
        self.owned.contains(&dye)
    }

    /// The dye `hero` wears, or `None` for their own colours.
    pub fn worn_by(&self, hero: HeroId) -> Option<Dye> {
        self.worn.get(&hero).copied()
    }

    /// Buys `dye` out of `scales`.
    pub fn buy(&mut self, dye: Dye, scales: &mut u64) -> Result<(), LookError> {
        if self.owns(dye) {
            return Err(LookError::AlreadyOwned);
        }
        let price = dye.price();
        if *scales < price {
            return Err(LookError::NotEnoughScales);
        }
        *scales -= price;
        self.owned.insert(dye);
        Ok(())
    }

    /// Dresses `hero` in `dye`, or in their own colours for `None`.
    pub fn wear(&mut self, hero: HeroId, dye: Option<Dye>) -> Result<(), LookError> {
        match dye {
            Some(dye) if !self.owns(dye) => Err(LookError::NotOwned),
            Some(dye) => {
                self.worn.insert(hero, dye);
                Ok(())
            }
            None => {
                self.worn.remove(&hero);
                Ok(())
            }
        }
    }

    /// `key=value` lines for the profile, read back by [`Wardrobe::read`].
    pub fn to_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if !self.owned.is_empty() {
            let owned: Vec<&str> = self.owned.iter().map(|dye| dye.slug()).collect();
            lines.push(format!("looks.dyes={}", owned.join(",")));
        }
        for (hero, dye) in &self.worn {
            lines.push(format!("looks.{}={}", hero.slug(), dye.slug()));
        }
        lines
    }

    /// Reads one line [`Wardrobe::to_lines`] wrote (`field` is the key after
    /// `looks.`). Returns whether the field is one of its own. A worn dye
    /// that isn't owned is dropped.
    pub fn read(&mut self, field: &str, value: &str) -> bool {
        if field == "dyes" {
            self.owned.extend(value.split(',').filter_map(Dye::from_slug));
            self.worn.retain(|_, dye| self.owned.contains(dye));
            return true;
        }
        let Some(hero) = HeroId::from_slug(field) else { return false };
        if let Some(dye) = Dye::from_slug(value)
            && self.owns(dye)
        {
            self.worn.insert(hero, dye);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dye_is_bought_once_with_scales() {
        let mut wardrobe = Wardrobe::default();
        let mut scales = 25;
        assert_eq!(wardrobe.buy(Dye::Royal, &mut scales), Err(LookError::NotEnoughScales));
        assert_eq!(wardrobe.buy(Dye::Frost, &mut scales), Ok(()));
        assert_eq!(scales, 5);
        assert_eq!(wardrobe.buy(Dye::Frost, &mut scales), Err(LookError::AlreadyOwned));
    }

    #[test]
    fn every_hero_wears_their_own_pick_of_the_dyes_owned() {
        let mut wardrobe = Wardrobe::default();
        assert_eq!(wardrobe.wear(HeroId::Ranger, Some(Dye::Jade)), Err(LookError::NotOwned));
        let mut scales = 100;
        wardrobe.buy(Dye::Jade, &mut scales).unwrap();
        wardrobe.wear(HeroId::Ranger, Some(Dye::Jade)).unwrap();
        wardrobe.wear(HeroId::Warrior, Some(Dye::Jade)).unwrap();
        wardrobe.wear(HeroId::Warrior, None).unwrap();
        assert_eq!(wardrobe.worn_by(HeroId::Ranger), Some(Dye::Jade));
        assert_eq!(wardrobe.worn_by(HeroId::Warrior), None);
    }

    #[test]
    fn the_wardrobe_survives_a_save() {
        let mut wardrobe = Wardrobe::default();
        let mut scales = 100;
        wardrobe.buy(Dye::Night, &mut scales).unwrap();
        wardrobe.buy(Dye::Rose, &mut scales).unwrap();
        wardrobe.wear(HeroId::Duelist, Some(Dye::Night)).unwrap();
        let mut read = Wardrobe::default();
        for line in wardrobe.to_lines() {
            let (key, value) = line.split_once('=').unwrap();
            assert!(read.read(key.strip_prefix("looks.").unwrap(), value));
        }
        assert_eq!(read, wardrobe);
        assert!(!read.read("colour", "x"), "not a field of its own");
    }

    #[test]
    fn the_daily_pays_scales_once_a_day_and_more_each_week() {
        assert_eq!(daily_scales(false, 7), 0);
        assert_eq!(daily_scales(true, 1), DAILY_SCALES);
        assert_eq!(daily_scales(true, 7), DAILY_SCALES + WEEKLY_STREAK_SCALES);
        assert_eq!(daily_scales(true, 14), DAILY_SCALES + WEEKLY_STREAK_SCALES);
        // A week of dailies buys the cheapest dye.
        let week: u64 = (1..=7).map(|day| daily_scales(true, day)).sum();
        assert!(week >= Dye::Ember.price(), "{week}");
    }
}
