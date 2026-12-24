//! Looks: cosmetics bought with Dragon Scales (#64, #76).
//!
//! A [`Dye`] recolours the cloth a hero wears: Tamrin's cloak, Tozgun's
//! hood, Odhan's robe. A dye bought once can be worn by every hero, and each
//! hero wears their own pick ([`Wardrobe`]). A [`Skin`] dresses one hero
//! in a whole other outfit, drawn from every side like their own look and
//! holding the same weapons; it takes dyes too, and each skin remembers its
//! own colour, so changing outfits never loses one. Looks never change how a run plays.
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

slug_id! {
    /// An outfit one hero can wear instead of their own look.
    Skin {
        /// Tamrin as a rider of the ash steppe: a pointed bronze helm with
        /// an ember tassel, a fur-trimmed teal coat over bronze lamellar.
        #[default]
        Ashsteppe => "ashsteppe",
        /// Tamrin in heavy plate: a great helm with a glowing slit, broad
        /// gold-rimmed pauldrons, ember seams.
        AshenBastion => "ashen_bastion",
        /// Tamrin under a grey wolf's head and pelt, the tail swinging.
        SkyWolf => "sky_wolf",
        /// Tozgun in white furs and a pale veil, for the snows.
        Snowveil => "snowveil",
        /// Tozgun in a sand turban and a rust-striped mantle, a falcon's
        /// feather in the wrap.
        DuneFalconer => "dune_falconer",
        /// Odhan as a storm shaman: antlers and feathers, a fringed
        /// deer-hide robe hung with bells.
        StormKam => "storm_kam",
        /// Odhan in a night-blue robe of stars under a crescent-crowned hat.
        Starweaver => "starweaver",
        /// Yildra in a red fox hood with tall ears and a fox-tipped white
        /// scarf.
        CrimsonFox => "crimson_fox",
        /// Yildra with silver hair, a violet mask scarf and a crescent clasp.
        Moonblade => "moonblade",
        /// Taskurt under a bear's head and a heavy fur cloak.
        CaveBear => "cave_bear",
        /// Taskurt in rimed ice-blue armour with icicle horns.
        FrostWarden => "frost_warden",
        /// Evrenya in a crimson hood crowned with embers, black horns and
        /// robe.
        EmberPriestess => "ember_priestess",
        /// Evrenya in a pale silver hood with pearl horns and a night-blue
        /// mantle of scales.
        MoonWyrm => "moon_wyrm",
    }
}

impl Skin {
    /// The hero who wears it.
    pub fn hero(self) -> HeroId {
        match self {
            Skin::Ashsteppe | Skin::AshenBastion | Skin::SkyWolf => HeroId::Warrior,
            Skin::Snowveil | Skin::DuneFalconer => HeroId::Ranger,
            Skin::StormKam | Skin::Starweaver => HeroId::Emberseer,
            Skin::CrimsonFox | Skin::Moonblade => HeroId::Duelist,
            Skin::CaveBear | Skin::FrostWarden => HeroId::Bastion,
            Skin::EmberPriestess | Skin::MoonWyrm => HeroId::Wyrmcaller,
        }
    }

    /// How rare it is, which sets its price.
    pub fn tier(self) -> SkinTier {
        match self {
            Skin::Ashsteppe
            | Skin::Snowveil
            | Skin::Starweaver
            | Skin::CrimsonFox
            | Skin::CaveBear
            | Skin::EmberPriestess => SkinTier::Rare,
            Skin::AshenBastion
            | Skin::DuneFalconer
            | Skin::Moonblade
            | Skin::FrostWarden
            | Skin::MoonWyrm => SkinTier::Epic,
            Skin::SkyWolf | Skin::StormKam => SkinTier::Legendary,
        }
    }

    /// What it costs in Dragon Scales: a few weeks of daily runs.
    pub fn price(self) -> u64 {
        match self.tier() {
            SkinTier::Rare => 60,
            SkinTier::Epic => 90,
            SkinTier::Legendary => 120,
        }
    }

    /// The skins `hero` can wear.
    pub fn of(hero: HeroId) -> impl Iterator<Item = Skin> {
        Skin::ALL.iter().copied().filter(move |skin| skin.hero() == hero)
    }
}

/// How rare a skin is: the more work in it, the rarer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SkinTier {
    Rare,
    Epic,
    Legendary,
}

impl SkinTier {
    pub const ALL: [SkinTier; 3] = [SkinTier::Rare, SkinTier::Epic, SkinTier::Legendary];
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
/// Scales for each of a day's orders done, once a day.
pub const ORDER_SCALES: u64 = 2;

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
    /// A skin made for another hero.
    NotTheirs,
}

/// The dyes and skins owned, and the ones each hero wears.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Wardrobe {
    pub owned: BTreeSet<Dye>,
    /// The dye of each hero's own look: one missing here is in its own
    /// colours.
    pub worn: BTreeMap<HeroId, Dye>,
    pub skins: BTreeSet<Skin>,
    /// A hero missing here wears their own look.
    pub outfit: BTreeMap<HeroId, Skin>,
    /// The dye of each skin: one missing here is in its own colours.
    pub tints: BTreeMap<Skin, Dye>,
}

impl Wardrobe {
    pub fn owns(&self, dye: Dye) -> bool {
        self.owned.contains(&dye)
    }

    /// The dye of what `hero` wears now, their own look or a skin, or `None`
    /// for its own colours.
    pub fn worn_by(&self, hero: HeroId) -> Option<Dye> {
        self.colour_of(hero, self.skin_of(hero))
    }

    /// The dye `hero` wears on `look`: a skin, or their own look (`None`).
    pub fn colour_of(&self, hero: HeroId, look: Option<Skin>) -> Option<Dye> {
        match look {
            Some(skin) => self.tints.get(&skin).copied(),
            None => self.worn.get(&hero).copied(),
        }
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

    /// Colours what `hero` wears now, their own look or a skin, in `dye`, or
    /// gives it back its own colours for `None`.
    pub fn wear(&mut self, hero: HeroId, dye: Option<Dye>) -> Result<(), LookError> {
        if dye.is_some_and(|dye| !self.owns(dye)) {
            return Err(LookError::NotOwned);
        }
        match (self.skin_of(hero), dye) {
            (Some(skin), Some(dye)) => self.tints.insert(skin, dye),
            (Some(skin), None) => self.tints.remove(&skin),
            (None, Some(dye)) => self.worn.insert(hero, dye),
            (None, None) => self.worn.remove(&hero),
        };
        Ok(())
    }

    pub fn owns_skin(&self, skin: Skin) -> bool {
        self.skins.contains(&skin)
    }

    /// The skin `hero` wears, or `None` for their own look.
    pub fn skin_of(&self, hero: HeroId) -> Option<Skin> {
        self.outfit.get(&hero).copied()
    }

    /// Buys `skin` out of `scales`.
    pub fn buy_skin(&mut self, skin: Skin, scales: &mut u64) -> Result<(), LookError> {
        if self.owns_skin(skin) {
            return Err(LookError::AlreadyOwned);
        }
        let price = skin.price();
        if *scales < price {
            return Err(LookError::NotEnoughScales);
        }
        *scales -= price;
        self.skins.insert(skin);
        Ok(())
    }

    /// Dresses `hero` in `skin`, or in their own look for `None`.
    pub fn wear_skin(&mut self, hero: HeroId, skin: Option<Skin>) -> Result<(), LookError> {
        match skin {
            Some(skin) if skin.hero() != hero => Err(LookError::NotTheirs),
            Some(skin) if !self.owns_skin(skin) => Err(LookError::NotOwned),
            Some(skin) => {
                self.outfit.insert(hero, skin);
                Ok(())
            }
            None => {
                self.outfit.remove(&hero);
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
        if !self.skins.is_empty() {
            let owned: Vec<&str> = self.skins.iter().map(|skin| skin.slug()).collect();
            lines.push(format!("looks.skins={}", owned.join(",")));
        }
        for (hero, skin) in &self.outfit {
            lines.push(format!("looks.outfit.{}={}", hero.slug(), skin.slug()));
        }
        for (skin, dye) in &self.tints {
            lines.push(format!("looks.colour.{}={}", skin.slug(), dye.slug()));
        }
        lines
    }

    /// Reads one line [`Wardrobe::to_lines`] wrote (`field` is the key after
    /// `looks.`). Returns whether the field is one of its own. A worn dye
    /// or skin that isn't owned is dropped, and so is a skin worn by
    /// another hero than its own.
    pub fn read(&mut self, field: &str, value: &str) -> bool {
        if field == "skins" {
            self.skins.extend(value.split(',').filter_map(Skin::from_slug));
            self.outfit.retain(|_, skin| self.skins.contains(skin));
            return true;
        }
        if let Some(hero) = field.strip_prefix("outfit.") {
            if let (Some(hero), Some(skin)) = (HeroId::from_slug(hero), Skin::from_slug(value))
                && skin.hero() == hero
                && self.owns_skin(skin)
            {
                self.outfit.insert(hero, skin);
            }
            return true;
        }
        if let Some(skin) = field.strip_prefix("colour.") {
            if let (Some(skin), Some(dye)) = (Skin::from_slug(skin), Dye::from_slug(value))
                && self.owns(dye)
            {
                self.tints.insert(skin, dye);
            }
            return true;
        }
        if field == "dyes" {
            self.owned.extend(value.split(',').filter_map(Dye::from_slug));
            self.worn.retain(|_, dye| self.owned.contains(dye));
            self.tints.retain(|_, dye| self.owned.contains(dye));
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
    fn a_skin_is_bought_once_and_worn_only_by_its_hero() {
        let mut wardrobe = Wardrobe::default();
        let mut scales = 70;
        assert_eq!(wardrobe.wear_skin(HeroId::Warrior, Some(Skin::Ashsteppe)), Err(LookError::NotOwned));
        assert_eq!(wardrobe.buy_skin(Skin::AshenBastion, &mut scales), Err(LookError::NotEnoughScales));
        assert_eq!(wardrobe.buy_skin(Skin::Ashsteppe, &mut scales), Ok(()));
        assert_eq!(scales, 10);
        assert_eq!(wardrobe.buy_skin(Skin::Ashsteppe, &mut scales), Err(LookError::AlreadyOwned));
        assert_eq!(wardrobe.wear_skin(HeroId::Ranger, Some(Skin::Ashsteppe)), Err(LookError::NotTheirs));
        wardrobe.wear_skin(HeroId::Warrior, Some(Skin::Ashsteppe)).unwrap();
        assert_eq!(wardrobe.skin_of(HeroId::Warrior), Some(Skin::Ashsteppe));
        wardrobe.wear_skin(HeroId::Warrior, None).unwrap();
        assert_eq!(wardrobe.skin_of(HeroId::Warrior), None);
        assert!(Skin::of(HeroId::Warrior).count() >= 2);
    }

    #[test]
    fn every_hero_has_skins_to_earn() {
        for &hero in HeroId::ALL {
            let skins: Vec<Skin> = Skin::of(hero).collect();
            assert!(skins.len() >= 2, "{hero:?}");
            // The cheapest within reach of a couple of months of dailies.
            assert!(skins.iter().map(|skin| skin.price()).min().unwrap() <= 60, "{hero:?}");
        }
        for &skin in Skin::ALL {
            assert_eq!(Skin::from_slug(skin.slug()), Some(skin));
        }
    }

    #[test]
    fn a_colour_stays_with_the_look_it_was_picked_for() {
        let hero = HeroId::Warrior;
        let mut wardrobe = Wardrobe::default();
        let mut scales = 500;
        for skin in [Skin::Ashsteppe, Skin::SkyWolf] {
            wardrobe.buy_skin(skin, &mut scales).unwrap();
        }
        for dye in [Dye::Jade, Dye::Frost] {
            wardrobe.buy(dye, &mut scales).unwrap();
        }
        wardrobe.wear(hero, Some(Dye::Jade)).unwrap();
        // A skin starts in its own colours, and a colour keeps it on.
        wardrobe.wear_skin(hero, Some(Skin::Ashsteppe)).unwrap();
        assert_eq!(wardrobe.worn_by(hero), None);
        wardrobe.wear(hero, Some(Dye::Frost)).unwrap();
        assert_eq!(
            (wardrobe.skin_of(hero), wardrobe.worn_by(hero)),
            (Some(Skin::Ashsteppe), Some(Dye::Frost))
        );
        // Other looks keep theirs, and it is still there on coming back.
        wardrobe.wear_skin(hero, Some(Skin::SkyWolf)).unwrap();
        assert_eq!(wardrobe.worn_by(hero), None);
        wardrobe.wear_skin(hero, None).unwrap();
        assert_eq!(wardrobe.worn_by(hero), Some(Dye::Jade));
        wardrobe.wear_skin(hero, Some(Skin::Ashsteppe)).unwrap();
        assert_eq!(wardrobe.worn_by(hero), Some(Dye::Frost));
        // Its own colours again, still on.
        wardrobe.wear(hero, None).unwrap();
        assert_eq!((wardrobe.skin_of(hero), wardrobe.worn_by(hero)), (Some(Skin::Ashsteppe), None));
        assert_eq!(wardrobe.colour_of(hero, None), Some(Dye::Jade));
    }

    /// A save from before skins took colours: the skin shows in its own, as
    /// it did, and the dye waits on the hero's own look.
    #[test]
    fn an_older_save_looks_as_it_did() {
        let mut read = Wardrobe::default();
        for (field, value) in
            [("dyes", "jade"), ("warrior", "jade"), ("skins", "ashsteppe"), ("outfit.warrior", "ashsteppe")]
        {
            assert!(read.read(field, value));
        }
        assert_eq!(read.skin_of(HeroId::Warrior), Some(Skin::Ashsteppe));
        assert_eq!(read.worn_by(HeroId::Warrior), None);
        assert_eq!(read.colour_of(HeroId::Warrior, None), Some(Dye::Jade));
        // A colour that isn't owned is dropped.
        assert!(read.read("colour.ashsteppe", "night"));
        assert_eq!(read.worn_by(HeroId::Warrior), None);
    }

    #[test]
    fn skins_survive_a_save() {
        let mut wardrobe = Wardrobe::default();
        let mut scales = 500;
        wardrobe.buy_skin(Skin::AshenBastion, &mut scales).unwrap();
        wardrobe.buy(Dye::Jade, &mut scales).unwrap();
        wardrobe.wear_skin(HeroId::Warrior, Some(Skin::AshenBastion)).unwrap();
        wardrobe.wear(HeroId::Warrior, Some(Dye::Jade)).unwrap();
        assert_eq!(wardrobe.tints.len(), 1);
        let mut read = Wardrobe::default();
        for line in wardrobe.to_lines() {
            let (key, value) = line.split_once('=').unwrap();
            assert!(read.read(key.strip_prefix("looks.").unwrap(), value));
        }
        assert_eq!(read, wardrobe);
        // A skin worn by the wrong hero, or not owned, is dropped.
        let mut odd = Wardrobe::default();
        assert!(odd.read("outfit.ranger", "ashen_bastion"));
        assert!(odd.read("outfit.warrior", "ashsteppe"));
        assert_eq!(odd.outfit, BTreeMap::new());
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
