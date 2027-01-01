//! Tuning data: the tables of numbers that live in `assets/data/` rather
//! than in code. Every build embeds the shipped files; tools can swap in
//! edited copies (`sim --data <dir>`) to try values without a rebuild.

use std::fmt;

use crate::achievements::AchievementTable;
use crate::bestiary::Bestiary;
use crate::bestiary::MonsterKind;
use crate::bond::BondRules;
use crate::boons::BoonTable;
use crate::calendar::Calendar;
use crate::companion::Companions;
use crate::encounter::Pacing;
use crate::forge::ForgeTable;
use crate::gear::GearTable;
use crate::hub::HubTable;
use crate::hunt::HuntRules;
use crate::merchant::MerchantRules;
use crate::missions::MissionTable;
use crate::objective::ObjectiveRules;
use crate::potions::PotionTable;
use crate::profile::{HeroId, RealmId};
use crate::progression::{HeroStats, KutPicks, Progression};
use crate::ranking::RankingRules;
use crate::realm::Realms;
use crate::roster::{Roster, WeaponId};
use crate::synergy::SynergyTable;
use crate::weather::WeatherRules;
use crate::wishes::WishRules;

/// Every tuning table the game reads.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tables {
    pub bestiary: Bestiary,
    /// How the encounter director paces a run.
    pub director: Pacing,
    /// How the hero starts a run and grows.
    pub progression: Progression,
    /// What each boon does, how rare it is and how often it can be taken.
    pub boons: BoonTable,
    /// Each playable hero's body and each weapon's blow.
    pub roster: Roster,
    /// How each playable dragon friend's breath flies.
    pub companions: Companions,
    /// How each playable realm's ground is laid out.
    pub realms: Realms,
    /// How a run's side objectives are drawn.
    pub objectives: ObjectiveRules,
    /// The achievements offered and what unlocks each.
    pub achievements: AchievementTable,
    /// What each item of gear does and how rare it is.
    pub gear: GearTable,
    // Run variety: synergies
    /// Which sets of kuts awaken a synergy, and what each grants.
    pub synergies: SynergyTable,
    /// What each potion does and costs (#421).
    pub potions: PotionTable,
    /// The Forge tree: its nodes, links, effects and prices (#423).
    pub forge: ForgeTable,
    /// The Hearth camp's people and places (#424).
    pub hub: HubTable,
    /// Which realms have lairs, and what the dragon friend becomes by what it
    /// eats there (#567).
    pub hunt: HuntRules,
    /// When the goblin merchant comes, and what they sell (#558).
    pub merchant: MerchantRules,
    /// What rolls in over each realm between bosses (#608).
    pub weather: WeatherRules,
    /// Where the wishing tree stands, and what its bargains do (#615).
    pub wishes: WishRules,
    /// What the year a run passes in does to it (#624).
    pub calendar: Calendar,
    /// How the bond with a dragon grows, and what it gives (#650).
    pub bond: BondRules,
    /// The daily missions a player can be given.
    pub missions: MissionTable,
    /// What a run is worth in the day's ranking.
    pub ranking: RankingRules,
}

/// The bestiary's file name in a data directory.
pub const BESTIARY_FILE: &str = "bestiary.ron";
/// The director's file name in a data directory.
pub const DIRECTOR_FILE: &str = "director.ron";
/// The progression's file name in a data directory.
pub const PROGRESSION_FILE: &str = "progression.ron";
/// The boons' file name in a data directory.
pub const BOONS_FILE: &str = "boons.ron";

/// The roster's file name in a data directory.
pub const HEROES_FILE: &str = "heroes.ron";
/// The dragon friends' file name in a data directory.
pub const DRAGONS_FILE: &str = "dragons.ron";
/// The realms' file name in a data directory.
pub const REALMS_FILE: &str = "realms.ron";
/// The objectives' file name in a data directory.
pub const OBJECTIVES_FILE: &str = "objectives.ron";
/// The achievements' file name in a data directory.
pub const ACHIEVEMENTS_FILE: &str = "achievements.ron";
/// The gear's file name in a data directory.
pub const GEAR_FILE: &str = "gear.ron";
/// The synergies' file name in a data directory.
pub const SYNERGIES_FILE: &str = "synergies.ron";
/// The potions' file name in a data directory.
pub const POTIONS_FILE: &str = "potions.ron";
/// The Forge tree's file name in a data directory.
pub const FORGE_FILE: &str = "forge.ron";
/// The Hearth camp's file name in a data directory.
pub const HUB_FILE: &str = "hub.ron";
/// The hunt's file name in a data directory.
pub const HUNT_FILE: &str = "hunt.ron";
/// The goblin merchant's file name in a data directory.
pub const MERCHANT_FILE: &str = "merchant.ron";
/// The weather's file name in a data directory.
pub const WEATHER_FILE: &str = "weather.ron";
/// The wishing tree's file name in a data directory.
pub const WISHES_FILE: &str = "wishes.ron";
/// The calendar's file name in a data directory.
pub const CALENDAR_FILE: &str = "calendar.ron";
/// The dragon bond's file name in a data directory.
pub const BOND_FILE: &str = "bond.ron";
/// The daily missions' file name in a data directory.
pub const MISSIONS_FILE: &str = "missions.ron";
/// The ranking's file name in a data directory.
pub const RANKING_FILE: &str = "ranking.ron";

/// The file names in a data directory, one per table.
pub const FILES: [&str; 22] = [
    BESTIARY_FILE,
    DIRECTOR_FILE,
    PROGRESSION_FILE,
    BOONS_FILE,
    HEROES_FILE,
    DRAGONS_FILE,
    REALMS_FILE,
    OBJECTIVES_FILE,
    ACHIEVEMENTS_FILE,
    GEAR_FILE,
    SYNERGIES_FILE,
    POTIONS_FILE,
    FORGE_FILE,
    HUB_FILE,
    HUNT_FILE,
    MERCHANT_FILE,
    WEATHER_FILE,
    WISHES_FILE,
    CALENDAR_FILE,
    BOND_FILE,
    MISSIONS_FILE,
    RANKING_FILE,
];

impl Tables {
    /// The tables every build ships with.
    pub fn shipped() -> Self {
        Self::default()
    }

    /// The shipped tables, with each file that `read` finds (by a name in
    /// [`FILES`]) read in its place. Fails on the first file that does not
    /// parse or validate, naming it.
    pub fn with_files(mut read: impl FnMut(&str) -> Option<String>) -> Result<Self, TuningError> {
        let mut tables = Self::shipped();
        if let Some(text) = read(BESTIARY_FILE) {
            tables.bestiary = Bestiary::from_ron(&text).map_err(|error| named(BESTIARY_FILE, error))?;
        }
        if let Some(text) = read(DIRECTOR_FILE) {
            tables.director = Pacing::from_ron(&text).map_err(|error| named(DIRECTOR_FILE, error))?;
        }
        if let Some(text) = read(PROGRESSION_FILE) {
            tables.progression =
                Progression::from_ron(&text).map_err(|error| named(PROGRESSION_FILE, error))?;
        }
        if let Some(text) = read(BOONS_FILE) {
            tables.boons = BoonTable::from_ron(&text).map_err(|error| named(BOONS_FILE, error))?;
        }
        if let Some(text) = read(HEROES_FILE) {
            tables.roster = Roster::from_ron(&text).map_err(|error| named(HEROES_FILE, error))?;
        }
        if let Some(text) = read(DRAGONS_FILE) {
            tables.companions = Companions::from_ron(&text).map_err(|error| named(DRAGONS_FILE, error))?;
        }
        if let Some(text) = read(REALMS_FILE) {
            tables.realms = Realms::from_ron(&text).map_err(|error| named(REALMS_FILE, error))?;
        }
        if let Some(text) = read(OBJECTIVES_FILE) {
            tables.objectives =
                ObjectiveRules::from_ron(&text).map_err(|error| named(OBJECTIVES_FILE, error))?;
        }
        if let Some(text) = read(ACHIEVEMENTS_FILE) {
            tables.achievements =
                AchievementTable::from_ron(&text).map_err(|error| named(ACHIEVEMENTS_FILE, error))?;
        }
        if let Some(text) = read(GEAR_FILE) {
            tables.gear = GearTable::from_ron(&text).map_err(|error| named(GEAR_FILE, error))?;
        }
        if let Some(text) = read(SYNERGIES_FILE) {
            tables.synergies = SynergyTable::from_ron(&text).map_err(|error| named(SYNERGIES_FILE, error))?;
        }
        if let Some(text) = read(POTIONS_FILE) {
            tables.potions = PotionTable::from_ron(&text).map_err(|error| named(POTIONS_FILE, error))?;
        }
        if let Some(text) = read(FORGE_FILE) {
            tables.forge = ForgeTable::from_ron(&text).map_err(|error| named(FORGE_FILE, error))?;
        }
        if let Some(text) = read(HUB_FILE) {
            tables.hub = HubTable::from_ron(&text).map_err(|error| named(HUB_FILE, error))?;
        }
        if let Some(text) = read(HUNT_FILE) {
            tables.hunt = HuntRules::from_ron(&text).map_err(|error| named(HUNT_FILE, error))?;
        }
        if let Some(text) = read(MERCHANT_FILE) {
            tables.merchant = MerchantRules::from_ron(&text).map_err(|error| named(MERCHANT_FILE, error))?;
        }
        if let Some(text) = read(WEATHER_FILE) {
            tables.weather = WeatherRules::from_ron(&text).map_err(|error| named(WEATHER_FILE, error))?;
        }
        if let Some(text) = read(WISHES_FILE) {
            tables.wishes = WishRules::from_ron(&text).map_err(|error| named(WISHES_FILE, error))?;
        }
        if let Some(text) = read(CALENDAR_FILE) {
            tables.calendar = Calendar::from_ron(&text).map_err(|error| named(CALENDAR_FILE, error))?;
        }
        if let Some(text) = read(BOND_FILE) {
            tables.bond = BondRules::from_ron(&text).map_err(|error| named(BOND_FILE, error))?;
        }
        if let Some(text) = read(MISSIONS_FILE) {
            tables.missions = MissionTable::from_ron(&text).map_err(|error| named(MISSIONS_FILE, error))?;
        }
        if let Some(text) = read(RANKING_FILE) {
            tables.ranking = RankingRules::from_ron(&text).map_err(|error| named(RANKING_FILE, error))?;
        }
        Ok(tables)
    }

    /// Bosses come after their kills alone, with their listed health and
    /// damage (`Scenario::boss_rush`, #596).
    pub fn rush_bosses(&mut self) {
        self.director.bosses = Default::default();
        // A hero levelled up in the first second is ahead of any clock.
        self.director.rivals = Default::default();
        self.director.gate.seconds = 0.0;
        for step in self.realms.realms.values_mut().flat_map(|realm| &mut realm.bosses) {
            step.seconds = 0.0;
        }
    }

    /// Every realm sends only `foes`, of those it does (`Scenario::foes`).
    pub fn only_foes(&mut self, foes: &[MonsterKind]) {
        // Nor any tide of one of them (#602), nor weather (#608), nor a herd
        // (#633).
        self.director.tides = None;
        self.director.herd.horses = 0;
        self.weather.realms.clear();
        for realm in self.realms.realms.values_mut() {
            let mut stages = realm.stages.clone();
            stages.iter_mut().for_each(|stage| stage.monsters.retain(|(kind, _)| foes.contains(kind)));
            stages.retain(|stage| !stage.monsters.is_empty());
            // Foes who join a realm later come from the start then.
            if let Some(first) = stages.first_mut() {
                (first.dragons_slain, first.after_seconds) = (0, 0.0);
            }
            // A realm with none of them keeps its own.
            if !stages.is_empty() {
                realm.stages = stages;
            }
        }
    }

    /// Which levels offer a kut in `realm`: fewer where the dragon's meals are
    /// the other big choices (#567).
    pub fn kut_picks(&self, realm: RealmId) -> KutPicks {
        let picks = self.progression.kut_picks;
        if !self.hunt.realms.contains_key(&realm) {
            return picks;
        }
        KutPicks { every_until: picks.every_until.min(self.hunt.kuts_every_until), ..picks }
    }

    /// The stats a run with this hero and weapon starts with, before any
    /// boon. An unplayable pick plays what [`Roster::resolve`] makes of it.
    pub fn hero_stats(&self, hero: HeroId, weapon: WeaponId) -> HeroStats {
        let (hero, weapon) = self.roster.specs(hero, weapon);
        self.progression.hero_stats(hero, weapon)
    }
}

fn named(file: &str, error: TuningError) -> TuningError {
    TuningError(format!("{file}: {error}"))
}

/// Why a tuning file was refused.
#[derive(Debug, Clone, PartialEq)]
pub struct TuningError(pub String);

impl fmt::Display for TuningError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for TuningError {}

/// Fails on the first number that is negative (or not finite), or zero
/// where `positive` asks for more.
pub(crate) fn check_numbers(name: &str, numbers: &[(&str, f32, bool)]) -> Result<(), TuningError> {
    for &(field, value, positive) in numbers {
        let ok = value.is_finite() && if positive { value > 0.0 } else { value >= 0.0 };
        if !ok {
            let rule = if positive { "above 0" } else { "0 or more" };
            return Err(TuningError(format!("{name}: {field} must be {rule}, got {value}")));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bestiary::SHIPPED_BESTIARY;
    use crate::boons::{Boon, SHIPPED_BOONS};
    use crate::companion::SHIPPED_COMPANIONS;
    use crate::encounter::SHIPPED_PACING;
    use crate::profile::{DragonId, RealmId};
    use crate::progression::SHIPPED_PROGRESSION;
    use crate::roster::SHIPPED_ROSTER;

    #[test]
    fn missing_files_keep_the_shipped_table() {
        assert_eq!(Tables::with_files(|_| None), Ok(Tables::shipped()));
    }

    #[test]
    fn a_file_replaces_its_table() {
        let edited = SHIPPED_BESTIARY.replacen("max_health: 18.0", "max_health: 99.0", 1);
        let tables = Tables::with_files(|file| (file == BESTIARY_FILE).then(|| edited.clone())).unwrap();
        assert_eq!(tables.bestiary.monster(MonsterKind::Slime, 1.0).max_health, 99.0);
        assert_eq!(tables.director, Pacing::shipped());

        let edited = SHIPPED_PACING.replacen("max_waves_per_tick: 3", "max_waves_per_tick: 5", 1);
        let tables = Tables::with_files(|file| (file == DIRECTOR_FILE).then(|| edited.clone())).unwrap();
        assert_eq!(tables.director.max_waves_per_tick, 5);
        assert_eq!(tables.bestiary, Bestiary::shipped());

        let edited = SHIPPED_PROGRESSION.replacen("pickup_radius: 34.0", "pickup_radius: 40.0", 1);
        let tables = Tables::with_files(|file| (file == PROGRESSION_FILE).then(|| edited.clone())).unwrap();
        assert_eq!(tables.progression.hero.pickup_radius, 40.0);

        let edited = SHIPPED_ROSTER.replacen("max_health: 100.0", "max_health: 140.0", 1);
        let mut tables = Tables::with_files(|file| (file == HEROES_FILE).then(|| edited.clone())).unwrap();
        assert_eq!(tables.hero_stats(HeroId::Warrior, WeaponId::Longsword).max_health, 140.0);
        // Every hero ships now: one the file does not list plays the Warrior.
        tables.roster.heroes.remove(&HeroId::Wyrmcaller);
        assert_eq!(
            tables.hero_stats(HeroId::Wyrmcaller, WeaponId::BoneStaff).max_health,
            140.0,
            "plays the Warrior"
        );

        let edited = SHIPPED_BOONS.replacen("Times(1.25)", "Times(2.0)", 1);
        let tables = Tables::with_files(|file| (file == BOONS_FILE).then(|| edited.clone())).unwrap();
        let mut stats = tables.hero_stats(HeroId::Warrior, WeaponId::Longsword);
        stats.apply(Boon::WhettedEdge, &tables.boons);
        assert_eq!(stats.attack.damage, 30.0);

        let edited = SHIPPED_COMPANIONS.replacen("slow: 0.35", "slow: 0.5", 1);
        let tables = Tables::with_files(|file| (file == DRAGONS_FILE).then(|| edited.clone())).unwrap();
        assert_eq!(tables.companions.spec(DragonId::Rime).chill.unwrap().slow, 0.5);

        let edited = crate::realm::SHIPPED_REALMS.replacen("water: 0.16", "water: 0.1", 1);
        let tables = Tables::with_files(|file| (file == REALMS_FILE).then(|| edited.clone())).unwrap();
        assert_eq!(tables.realms.spec(RealmId::Emberwood).terrain.water, 0.1);

        let edited = crate::objective::SHIPPED_OBJECTIVES.replacen("relic_tries: 32", "relic_tries: 8", 1);
        let tables = Tables::with_files(|file| (file == OBJECTIVES_FILE).then(|| edited.clone())).unwrap();
        assert_eq!(tables.objectives.relic_tries, 8);

        let edited =
            crate::achievements::SHIPPED_ACHIEVEMENTS.replacen("at_least: 1000)", "at_least: 50)", 1);
        let tables = Tables::with_files(|file| (file == ACHIEVEMENTS_FILE).then(|| edited.clone())).unwrap();
        let bane = tables.achievements.get(crate::achievements::AchievementId::MonsterBane).unwrap();
        assert_eq!(
            bane.condition,
            crate::achievements::Condition::Lifetime {
                stat: crate::achievements::LifetimeStat::Kills,
                at_least: 50
            }
        );
        assert_eq!(tables.bestiary, Bestiary::shipped());

        let edited = crate::gear::SHIPPED_GEAR.replacen("Plus(8.0)", "Plus(30.0)", 1);
        let tables = Tables::with_files(|file| (file == GEAR_FILE).then(|| edited.clone())).unwrap();
        let mut stats = tables.hero_stats(HeroId::Warrior, WeaponId::Longsword);
        tables.gear.equip(&crate::gear::Equipped::of([crate::gear::GearId::BoneCharm]), &mut stats);
        assert_eq!(stats.max_health, 130.0);

        let edited = crate::merchant::SHIPPED_MERCHANT.replacen("price: 45", "price: 5", 1);
        let tables = Tables::with_files(|file| (file == MERCHANT_FILE).then(|| edited.clone())).unwrap();
        assert_eq!(tables.merchant.wares[0].price, 5);

        let edited = crate::synergy::SHIPPED_SYNERGIES.replacen("Plus(30.0)", "Plus(55.0)", 1);
        let tables = Tables::with_files(|file| (file == SYNERGIES_FILE).then(|| edited.clone())).unwrap();
        let comet = tables.synergies.spec(crate::synergy::Synergy::CometTrail);
        assert_eq!(comet.effects[0].change, crate::boons::Change::Plus(55.0));
    }

    #[test]
    fn a_bad_file_is_named_in_the_error() {
        let error = Tables::with_files(|_| Some("(".into())).unwrap_err();
        assert!(error.0.starts_with("bestiary.ron: "), "{error}");
        let error = Tables::with_files(|file| (file == DIRECTOR_FILE).then(|| "(".into())).unwrap_err();
        assert!(error.0.starts_with("director.ron: "), "{error}");
        let error = Tables::with_files(|file| (file == PROGRESSION_FILE).then(|| "(".into())).unwrap_err();
        assert!(error.0.starts_with("progression.ron: "), "{error}");
        let error = Tables::with_files(|file| (file == BOONS_FILE).then(|| "(".into())).unwrap_err();
        assert!(error.0.starts_with("boons.ron: "), "{error}");
        let error = Tables::with_files(|file| (file == HEROES_FILE).then(|| "(".into())).unwrap_err();
        assert!(error.0.starts_with("heroes.ron: "), "{error}");
        let error = Tables::with_files(|file| (file == DRAGONS_FILE).then(|| "(".into())).unwrap_err();
        assert!(error.0.starts_with("dragons.ron: "), "{error}");
        let error = Tables::with_files(|file| (file == OBJECTIVES_FILE).then(|| "(".into())).unwrap_err();
        assert!(error.0.starts_with("objectives.ron: "), "{error}");
        let error = Tables::with_files(|file| (file == REALMS_FILE).then(|| "(".into())).unwrap_err();
        assert!(error.0.starts_with("realms.ron: "), "{error}");
        let error = Tables::with_files(|file| (file == ACHIEVEMENTS_FILE).then(|| "(".into())).unwrap_err();
        assert!(error.0.starts_with("achievements.ron: "), "{error}");
        let error = Tables::with_files(|file| (file == GEAR_FILE).then(|| "(".into())).unwrap_err();
        assert!(error.0.starts_with("gear.ron: "), "{error}");
        let error = Tables::with_files(|file| (file == SYNERGIES_FILE).then(|| "(".into())).unwrap_err();
        assert!(error.0.starts_with("synergies.ron: "), "{error}");
        let error = Tables::with_files(|file| (file == POTIONS_FILE).then(|| "(".into())).unwrap_err();
        assert!(error.0.starts_with("potions.ron: "), "{error}");
        let error = Tables::with_files(|file| (file == FORGE_FILE).then(|| "(".into())).unwrap_err();
        assert!(error.0.starts_with("forge.ron: "), "{error}");
        let error = Tables::with_files(|file| (file == HUB_FILE).then(|| "(".into())).unwrap_err();
        assert!(error.0.starts_with("hub.ron: "), "{error}");
    }
}
