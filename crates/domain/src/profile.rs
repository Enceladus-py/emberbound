//! Profile context: everything that outlives a run. The wallet, what the
//! player has unlocked, how far they got in each realm, what they picked
//! last, their settings, lifetime totals and the best run.
//!
//! Saved as plain `key=value` lines ([`Profile::to_text`]) so a save stays
//! readable and survives the game changing around it: unknown keys and
//! malformed values are skipped, and anything missing keeps its default
//! ([`Profile::from_text`] never fails).

use std::collections::{BTreeMap, BTreeSet};

use crate::achievements::AchievementId;
use crate::forge::{ForgeBuilds, ForgeError, ForgeTable};
use crate::gear::{Drops, Equipped, Found, GearId, GearTable, Slot};
use crate::guide::Guide;
use crate::lexicon::Lang;
use crate::looks::{Dye, Skin};
use crate::potions::PotionId;
use crate::records::BestRun;
use crate::roster::WeaponId;

mod save;
mod settings;
#[cfg(test)]
mod tests;

pub use self::save::Unknown;
pub use self::settings::{
    Bus, GraphicsQuality, HudSize, QualitySetBy, Settings, StickSize, TextSize, Volumes,
};

/// While testing (the `unlocked` feature), every hero, weapon, dragon and
/// realm counts as unlocked whatever the profile says.
pub const TESTING_UNLOCK_ALL: bool = cfg!(feature = "unlocked");

/// The gold and Scales a test edition's wallet is filled to
/// ([`Profile::open_everything`]).
pub const TEST_GOLD: u64 = 1_000_000;
pub const TEST_SCALES: u64 = 100_000;

/// Declares a small ID enum that is saved by a stable lowercase slug, so
/// saves stay readable and survive variants being reordered or added.
macro_rules! slug_id {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident => $slug:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
        #[derive(serde::Serialize, serde::Deserialize)]
        pub enum $name {
            $($(#[$vmeta])* $variant),+
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            /// The stable name this is saved under.
            pub fn slug(self) -> &'static str {
                match self {
                    $($name::$variant => $slug),+
                }
            }

            /// The ID saved as `slug`; `None` for one this build doesn't know.
            pub fn from_slug(slug: &str) -> Option<$name> {
                match slug.trim() {
                    $($slug => Some($name::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

pub(crate) use slug_id;

slug_id! {
    /// A playable hero (see the hero roster).
    HeroId {
        /// Tamrin, the sword knight. Always unlocked.
        #[default]
        Warrior => "warrior",
        Duelist => "duelist",
        Emberseer => "emberseer",
        Ranger => "ranger",
        Bastion => "bastion",
        Wyrmcaller => "wyrmcaller",
    }
}

slug_id! {
    /// A dragon friend (see the companion roster).
    DragonId {
        /// Kivo, the spark hatchling. Always unlocked.
        #[default]
        Cinder => "cinder",
        Rime => "rime",
        Volta => "volta",
        Mossback => "mossback",
        Umbra => "umbra",
        Aurelion => "aurelion",
    }
}

slug_id! {
    /// A realm to play a run in.
    RealmId {
        /// Yarpak Woods, today's forest valley. Always unlocked.
        #[default]
        Emberwood => "emberwood",
        Frostfang => "frostfang",
        Sunscar => "sunscar",
        Marsh => "marsh",
        Caldera => "caldera",
    }
}

impl RealmId {
    /// The realm whose objectives open this one; none for the first.
    pub fn previous(self) -> Option<RealmId> {
        let at = RealmId::ALL.iter().position(|&each| each == self)?;
        at.checked_sub(1).map(|before| RealmId::ALL[before])
    }
}

/// How far the player has got in one realm.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RealmProgress {
    /// Run objectives completed here, over all runs.
    pub objectives_done: u32,
    /// Quickest clear of the realm, in seconds.
    pub best_time: Option<f32>,
    /// The hardest Ember Trial won here (0: none above a plain clear).
    pub trials: u32,
}

/// The hero, weapon, dragon and realm picked last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Loadout {
    pub hero: HeroId,
    /// A weapon from the hero's armory.
    pub weapon: WeaponId,
    pub dragon: DragonId,
    pub realm: RealmId,
}

impl Loadout {
    /// A loadout with `hero` and `weapon`, or the hero's starting weapon when
    /// `weapon` is `None` or not in their armory.
    pub fn new(hero: HeroId, weapon: Option<WeaponId>, dragon: DragonId, realm: RealmId) -> Loadout {
        let weapon = weapon.filter(|weapon| hero.armory().contains(weapon)).unwrap_or(hero.starting_weapon());
        Loadout { hero, weapon, dragon, realm }
    }
}

/// Totals over every run.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LifetimeStats {
    pub runs: u32,
    pub victories: u32,
    /// Lesser monsters slain.
    pub kills: u64,
    pub dragons_slain: u64,
    pub gold_earned: u64,
    /// Seconds spent fighting.
    pub seconds_played: f64,
}

/// When an achievement was unlocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unlocked {
    /// The run it came with, counting from 1 (0: before the first run
    /// ended, from the menus).
    pub at_run: u32,
}

/// Everything kept between runs.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    /// The format this profile was read from. It is saved as at least
    /// [`Profile::VERSION`]; a newer build's number is kept, so that build
    /// doesn't take the file for an old one.
    pub version: u32,
    pub gold: u64,
    /// Dragon Scales, the premium balance: only ever for cosmetics and
    /// convenience, never gameplay power: earned by the daily missions,
    /// spent on looks ([`crate::looks`], #64, #76).
    pub scales: u64,
    pub unlocked_heroes: BTreeSet<HeroId>,
    /// Weapons bought on top of each hero's starting weapon, which comes
    /// with the hero.
    pub unlocked_weapons: BTreeSet<WeaponId>,
    pub unlocked_dragons: BTreeSet<DragonId>,
    pub realm_progress: BTreeMap<RealmId, RealmProgress>,
    /// The Forge tree's builds and the active one (#423).
    pub forge: ForgeBuilds,
    pub selected: Loadout,
    pub settings: Settings,
    pub stats: LifetimeStats,
    /// How many of each monster and boss were slain (#549), saved as
    /// `slain.<foe>=<count>`. Counted since they were first kept, so they
    /// may add up to less than `stats`.
    pub slain: crate::bestiary::Slain,
    /// The lore scrolls found (#548), saved as `scrolls.<realm>=<count>`.
    pub scrolls: crate::scrolls::Scrolls,
    /// The bond with each dragon (#650), saved as `bond.<dragon>=<best>:<runs>`.
    pub bonds: BTreeMap<DragonId, crate::bond::Bond>,
    /// The flights over the ember vale, saved as `flights=<last>:<streak>`.
    pub flights: crate::flight::Flights,
    /// The foe that remembers the hero (#559), saved as
    /// `grudge=<kind>:<name>`; it comes back in the next run.
    pub grudge: Option<crate::grudge::Grudge>,
    /// The hero who fell last and whose stone still stands (#627), saved as
    /// `shade=<weapon>:<kut>`.
    pub shade: Option<crate::shade::Shade>,
    pub best_run: Option<BestRun>,
    /// The achievements unlocked (`crate::achievements`), saved as
    /// `achievement.<slug>=<run>`.
    pub achievements: BTreeMap<AchievementId, Unlocked>,
    /// Gold from achievements unlocked during a run, held until the run
    /// ends (so it can't pay for that run's revive) and saved as
    /// `achievement_gold=`, so a run cut short by closing the game still
    /// pays it on the next launch. See [`Profile::release_achievement_gold`].
    pub achievement_gold: u64,
    /// The first-run tutorial (`crate::tutorial`) was played, skipped or
    /// turned off, so runs start straight into the fight. Saved as
    /// `tutorial_done=`; a save from before the tutorial counts it done once
    /// a run was played, so returning players never see it.
    pub tutorial_done: bool,
    /// What the camp's guide has shown (`crate::guide`). A save from before it
    /// counts everything as shown once a run was played.
    pub guide: Guide,
    /// The gear owned (`crate::gear`), shared by every hero, with how many
    /// copies of each (#422), saved as `gear=<slug>:<count>,...`.
    pub owned_gear: crate::gear::Inventory,
    /// The gear worn into every run, one item a slot, each owned and in its
    /// own slot; saved as `equipped.<slot>=<slug>`.
    pub equipped: Equipped,
    /// Runs in a row that found no Epic or Legendary item (see
    /// [`crate::gear::DropRules::pity_runs`]), saved as `gear_pity=`.
    pub gear_pity: u32,
    /// The Ember Trial picked for the next run (0: a plain run), saved as
    /// `selected.trial=`; run setup plays at most the realm's open one.
    pub trial: u32,
    /// The day's missions, and the streak of days with one done.
    pub daily: crate::daily::DailyRecord,
    /// The best run of the day and the player's place in the day's ranking.
    pub ranking: crate::ranking::RankRecord,
    /// The keys of the play stats shared, to have them deleted by.
    pub shared_stats: crate::analytics::SharedStats,
    /// The looks bought with Scales and the one each hero wears.
    pub wardrobe: crate::looks::Wardrobe,
    /// The potions bought and the belt picked for runs (#421).
    pub satchel: crate::potions::Satchel,
    /// What this build couldn't read, written back unchanged so an older
    /// build never wipes a newer build's data.
    pub unknown: Unknown,
}

impl Default for Profile {
    fn default() -> Self {
        Profile {
            version: Profile::VERSION,
            gold: 0,
            scales: 0,
            unlocked_heroes: BTreeSet::from([HeroId::Warrior]),
            unlocked_weapons: BTreeSet::new(),
            unlocked_dragons: BTreeSet::from([DragonId::Cinder]),
            realm_progress: BTreeMap::new(),
            forge: ForgeBuilds::default(),
            selected: Loadout::default(),
            settings: Settings::default(),
            stats: LifetimeStats::default(),
            slain: crate::bestiary::Slain::default(),
            scrolls: crate::scrolls::Scrolls::default(),
            bonds: BTreeMap::new(),
            flights: crate::flight::Flights::default(),
            grudge: None,
            shade: None,
            best_run: None,
            achievements: BTreeMap::new(),
            achievement_gold: 0,
            tutorial_done: false,
            guide: Guide::default(),
            daily: crate::daily::DailyRecord::default(),
            ranking: crate::ranking::RankRecord::default(),
            shared_stats: crate::analytics::SharedStats::default(),
            wardrobe: crate::looks::Wardrobe::default(),
            satchel: crate::potions::Satchel::default(),
            owned_gear: crate::gear::Inventory::default(),
            equipped: Equipped::default(),
            gear_pity: 0,
            trial: 0,
            unknown: Unknown::default(),
        }
    }
}

impl Profile {
    /// The format [`Profile::to_text`] writes.
    pub const VERSION: u32 = 1;

    /// Which notice the players' yeses to the play stats and the ranking are
    /// given to. Raise it when what the game sends, keeps or uses it for
    /// changes, so that they are asked again.
    pub const NOTICE: u32 = 1;

    /// The profile to start with, from what storage holds: the saved profile
    /// if there is one, otherwise a fresh one that keeps the best run saved
    /// by older builds (`legacy_best_run`, in [`BestRun::to_text`] form).
    pub fn load(saved: Option<&str>, legacy_best_run: Option<&str>) -> Profile {
        match saved {
            Some(text) => Profile::from_text(text),
            None => {
                let best_run = legacy_best_run.and_then(BestRun::from_text);
                // An older build's record means the game was played before.
                let played = best_run.is_some();
                let guide = if played { Guide::known() } else { Guide::default() };
                Profile { best_run, tutorial_done: played, guide, ..Profile::default() }
            }
        }
    }

    /// Whether nothing was played or seen yet: the game then opens into a
    /// first run, and the camp and its story wait for the end of it.
    pub fn is_newcomer(&self) -> bool {
        self.stats.runs == 0 && !self.tutorial_done && !self.guide.story
    }

    /// Whether to ask the player to share their play stats: once, after a
    /// run, if they have not chosen by themselves.
    pub fn asks_to_share(&self) -> bool {
        self.stats.runs > 0 && !self.settings.analytics && !self.settings.analytics_asked
    }

    /// The player wants what the server has of them deleted: no stats and no
    /// results are sent from now on, and the keys of those sent wait for the
    /// server to hear of them (`src/ranking.rs`). What is on the device stays,
    /// but for the name they showed under.
    pub fn take_back_data(&mut self) {
        self.settings.choose_analytics(false);
        self.shared_stats.erase();
        self.ranking.leave();
        self.ranking.name = None;
    }

    /// Whether the server is yet to hear that something is to be deleted.
    pub fn data_to_delete(&self) -> bool {
        self.shared_stats.erasing() || !self.ranking.leaving.is_empty()
    }

    /// Whether the player agreed to send anything: play stats, or results to
    /// the day's ranking.
    pub fn sends_data(&self) -> bool {
        self.settings.analytics || self.ranking.joined
    }

    /// The saved yeses were given to an older notice than this build's, so they
    /// don't count for what it does: no stats and no results are sent until the
    /// player is asked again. Who had said no to the play stats is not. A day
    /// that is over is still asked about, to pay what the player won.
    fn ask_for_consent_again(&mut self) {
        if std::mem::take(&mut self.settings.analytics) {
            self.settings.analytics_asked = false;
        }
        self.ranking.joined = false;
    }

    /// What is left when the player erases their progress. Everything earned
    /// is gone, but the player's preferences stay, and so does the save's
    /// version, so a newer build doesn't take it for an old one. Dragon Scales
    /// stay too: a store fills them, so they may have been paid for. What the
    /// day's ranking shows of the player is still to be taken off, and the keys
    /// of the play stats stay, so that those can still be deleted.
    pub fn erased(&self) -> Profile {
        Profile {
            version: self.version,
            settings: self.settings,
            scales: self.scales,
            ranking: self.ranking.erased(),
            shared_stats: self.shared_stats.clone(),
            ..Profile::default()
        }
    }

    /// The runs the camp goes by, for who has arrived and which pages of the
    /// guide are open: a player who knows everyone never sees them leave.
    pub fn camp_runs(&self) -> u32 {
        if self.guide.knows_all() { u32::MAX } else { self.stats.runs }
    }

    /// Whether the hero can be picked.
    pub fn has_hero(&self, hero: HeroId) -> bool {
        TESTING_UNLOCK_ALL || self.owns_hero(hero)
    }

    /// Whether the profile owns the hero, whatever [`TESTING_UNLOCK_ALL`] says.
    pub fn owns_hero(&self, hero: HeroId) -> bool {
        self.unlocked_heroes.contains(&hero)
    }

    /// Whether the weapon can be picked: its hero is unlocked, and it is
    /// their starting weapon or was bought.
    pub fn has_weapon(&self, weapon: WeaponId) -> bool {
        TESTING_UNLOCK_ALL || self.owns_weapon(weapon)
    }

    /// Whether the profile owns the weapon (its hero, and the weapon came
    /// with them or was bought), whatever [`TESTING_UNLOCK_ALL`] says.
    pub fn owns_weapon(&self, weapon: WeaponId) -> bool {
        let hero = weapon.hero();
        self.owns_hero(hero) && (weapon == hero.starting_weapon() || self.unlocked_weapons.contains(&weapon))
    }

    /// Pays `gold` into the wallet, and counts it in the lifetime stats.
    pub fn earn(&mut self, gold: u64) {
        self.gold = self.gold.saturating_add(gold);
        self.stats.gold_earned = self.stats.gold_earned.saturating_add(gold);
    }

    /// Pays the prize that waits for a place in a day's ranking, once.
    pub fn take_prize(&mut self) -> Option<crate::ranking::Finish> {
        let finish = self.ranking.take_prize()?;
        self.earn(finish.gold.into());
        Some(finish)
    }

    /// Takes `gold` from the wallet, for something bought in a run (the
    /// death-screen revive). False, and nothing spent, if the wallet is short.
    pub fn spend(&mut self, gold: u64) -> bool {
        if self.gold < gold {
            return false;
        }
        self.gold -= gold;
        true
    }

    /// Buys `hero` with gold. False, and nothing spent, if it is already
    /// owned or the wallet is short.
    pub fn unlock_hero(&mut self, hero: HeroId) -> bool {
        if self.owns_hero(hero) || self.gold < hero.price() {
            return false;
        }
        self.gold -= hero.price();
        self.unlocked_heroes.insert(hero);
        true
    }

    /// Buys `weapon` with gold. False, and nothing spent, if it is already
    /// owned (or comes with its hero), its hero is not owned, or the wallet
    /// is short.
    pub fn unlock_weapon(&mut self, weapon: WeaponId) -> bool {
        if self.owns_weapon(weapon) || !self.owns_hero(weapon.hero()) || self.gold < weapon.price() {
            return false;
        }
        self.gold -= weapon.price();
        self.unlocked_weapons.insert(weapon);
        true
    }

    /// Buys the next Forge point with gold, and gives what it cost. Nothing
    /// is spent if the wallet is short or there are no more.
    pub fn buy_forge_point(&mut self, table: &ForgeTable) -> Result<u64, ForgeError> {
        let price = table.point_price(self.forge.points).ok_or(ForgeError::NoMorePoints)?;
        if !self.spend(price) {
            return Err(ForgeError::Short { price });
        }
        self.forge.points += 1;
        Ok(price)
    }

    /// Buys `dragon` with gold. False, and nothing spent, if it is already
    /// owned (Cinder comes free) or the wallet is short.
    pub fn unlock_dragon(&mut self, dragon: DragonId) -> bool {
        if self.owns_dragon(dragon) || self.gold < dragon.price() {
            return false;
        }
        self.gold -= dragon.price();
        self.unlocked_dragons.insert(dragon);
        true
    }

    /// Whether the dragon can be picked.
    pub fn has_dragon(&self, dragon: DragonId) -> bool {
        TESTING_UNLOCK_ALL || self.owns_dragon(dragon)
    }

    /// Whether the profile owns the dragon, whatever [`TESTING_UNLOCK_ALL`] says.
    pub fn owns_dragon(&self, dragon: DragonId) -> bool {
        self.unlocked_dragons.contains(&dragon)
    }

    /// Whether a run can be begun in `realm` (as far as the profile goes;
    /// the tuning must list it too): see [`Profile::owns_realm`].
    pub fn has_realm(&self, realm: RealmId, objectives_to_unlock: u32) -> bool {
        TESTING_UNLOCK_ALL || self.owns_realm(realm, objectives_to_unlock)
    }

    /// Whether the player has opened `realm`, whatever [`TESTING_UNLOCK_ALL`]
    /// says: the first realm always, each later one once
    /// `objectives_to_unlock` objectives are done in the realm before it.
    pub fn owns_realm(&self, realm: RealmId, objectives_to_unlock: u32) -> bool {
        realm.previous().is_none_or(|before| self.realm(before).objectives_done >= objectives_to_unlock)
    }

    /// `loadout` with each part the profile can't pick (see the `has_*`
    /// checks) replaced by the default: the Warrior, their starting weapon,
    /// Cinder and the first realm. A weapon that doesn't belong to the hero
    /// kept becomes that hero's starting weapon.
    pub fn playable(&self, loadout: Loadout, objectives_to_unlock: u32) -> Loadout {
        self.playable_with(loadout, Some(objectives_to_unlock), TESTING_UNLOCK_ALL)
    }

    /// [`Profile::playable`] with `unlock_all` in place of
    /// [`TESTING_UNLOCK_ALL`]; with no `objectives_to_unlock` (the realm
    /// threshold lives in the tuning) the realm is kept as it is.
    fn playable_with(
        &self,
        loadout: Loadout,
        objectives_to_unlock: Option<u32>,
        unlock_all: bool,
    ) -> Loadout {
        let fallback = Loadout::default();
        let hero = if unlock_all || self.owns_hero(loadout.hero) { loadout.hero } else { fallback.hero };
        let weapon = Some(loadout.weapon).filter(|&weapon| unlock_all || self.owns_weapon(weapon));
        let dragon =
            if unlock_all || self.owns_dragon(loadout.dragon) { loadout.dragon } else { fallback.dragon };
        let realm = match objectives_to_unlock {
            Some(needed) if !unlock_all && !self.owns_realm(loadout.realm, needed) => fallback.realm,
            _ => loadout.realm,
        };
        Loadout::new(hero, weapon, dragon, realm)
    }

    /// Gives the profile everything `loadout` needs and selects it: a test
    /// fixture or a tool's pick, not a player's.
    pub fn own_and_select(&mut self, loadout: Loadout, objectives_to_unlock: u32) {
        let loadout = Loadout::new(loadout.hero, Some(loadout.weapon), loadout.dragon, loadout.realm);
        self.unlocked_heroes.insert(loadout.hero);
        if loadout.weapon != loadout.hero.starting_weapon() {
            self.unlocked_weapons.insert(loadout.weapon);
        }
        self.unlocked_dragons.insert(loadout.dragon);
        if let Some(before) = loadout.realm.previous() {
            let progress = self.realm_progress.entry(before).or_default();
            progress.objectives_done = progress.objectives_done.max(objectives_to_unlock);
        }
        self.selected = loadout;
    }

    /// Moves the held [`Profile::achievement_gold`] into the wallet, and
    /// gives how much that was.
    pub fn release_achievement_gold(&mut self) -> u64 {
        let gold = std::mem::take(&mut self.achievement_gold);
        self.gold = self.gold.saturating_add(gold);
        gold
    }

    /// Whether the achievement is unlocked.
    pub fn has_achievement(&self, id: AchievementId) -> bool {
        self.achievements.contains_key(&id)
    }

    /// Unlocks the achievement as of run `at_run`. False, and nothing
    /// changed, if it was already unlocked: the first unlock stays.
    pub fn unlock_achievement(&mut self, id: AchievementId, at_run: u32) -> bool {
        if self.has_achievement(id) {
            return false;
        }
        self.achievements.insert(id, Unlocked { at_run });
        true
    }

    /// Whether the profile owns `item`.
    pub fn owns_gear(&self, item: GearId) -> bool {
        self.owned_gear.contains(&item)
    }

    /// Gives the profile a copy of `item`. False if it was already owned.
    pub fn grant_gear(&mut self, item: GearId) -> bool {
        self.owned_gear.insert(item)
    }

    /// Keeps an item found (a run's drop or an achievement's reward), one
    /// more copy of it (#422). A copy past the stack cap is sold at once for
    /// `table`'s sell gold, which the caller pays (see
    /// [`Profile::receive_drops`]).
    pub fn find_gear(&mut self, item: GearId, table: &GearTable) -> Found {
        let sold = self.owned_gear.is_full(item).then(|| table.sell_gold(item));
        if sold.is_none() {
            self.owned_gear.insert(item);
        }
        Found { item, rarity: table.rarity(item), duplicate_gold: sold }
    }

    /// Whether a copy of `item` can be sold: one is owned, and it is not the
    /// last copy of an item worn.
    pub fn can_sell_gear(&self, item: GearId) -> bool {
        let worn = self.equipped.get(item.slot()) == Some(item);
        self.owned_gear.count(item) > u16::from(worn)
    }

    /// Sells a copy of `item` for `table`'s sell gold (#422), and gives the
    /// gold. `None`, and nothing changed, if it can't be sold
    /// ([`Profile::can_sell_gear`]).
    pub fn sell_gear(&mut self, item: GearId, table: &GearTable) -> Option<u64> {
        if !self.can_sell_gear(item) {
            return None;
        }
        self.owned_gear.remove_one(item);
        let gold = table.sell_gold(item);
        self.gold = self.gold.saturating_add(gold);
        Some(gold)
    }

    /// Sells every Common copy but one of each item, so none found is lost,
    /// and gives the gold.
    pub fn sell_spare_commons(&mut self, table: &GearTable) -> u64 {
        let commons: Vec<GearId> = self
            .owned_gear
            .iter()
            .copied()
            .filter(|&item| table.rarity(item) == crate::gear::Rarity::Common)
            .collect();
        let mut gold = 0u64;
        for item in commons {
            while self.owned_gear.count(item) > 1
                && let Some(paid) = self.sell_gear(item, table)
            {
                gold = gold.saturating_add(paid);
            }
        }
        gold
    }

    /// Keeps what a finished run found ([`GearTable::roll_drops`]): each
    /// item, the gold a duplicate is worth paid into the wallet (not counted
    /// as earned by runs, like an achievement's reward), and the new pity
    /// count. Gives what was found, in order.
    pub fn receive_drops(&mut self, drops: &Drops, table: &GearTable) -> Vec<Found> {
        self.gear_pity = drops.pity;
        let found: Vec<Found> = drops.items.iter().map(|&item| self.find_gear(item, table)).collect();
        let gold: u64 = found.iter().filter_map(|found| found.duplicate_gold).sum();
        self.gold = self.gold.saturating_add(gold);
        found
    }

    /// Wears `item` in `slot`, or empties `slot` with `None`. False, and
    /// nothing changed, if the item is not owned or is worn elsewhere.
    pub fn equip(&mut self, slot: Slot, item: Option<GearId>) -> bool {
        match item {
            None => self.equipped.take_off(slot),
            Some(item) if item.slot() == slot && self.owns_gear(item) => self.equipped.wear(item),
            Some(_) => return false,
        }
        // A newer build's item worn there is taken off too.
        let key = format!("equipped.{}", slot.slug());
        self.unknown.lines.retain(|(kept, _)| *kept != key);
        true
    }

    /// Progress in `realm`, zero if never played.
    pub fn realm(&self, realm: RealmId) -> RealmProgress {
        self.realm_progress.get(&realm).copied().unwrap_or_default()
    }

    /// The bond with `dragon`: none yet if they never played or ran together.
    pub fn bond(&self, dragon: DragonId) -> crate::bond::Bond {
        self.bonds.get(&dragon).copied().unwrap_or_default()
    }

    /// Brings `dragon` home from a flight of `points` at `now` (seconds since
    /// 1970): keeps its best, and pays the flight's gold and counts it, if the
    /// vale's embers had gathered and it caught any. The gold is not counted as
    /// earned by runs, like a duplicate item's. Counts for the day's missions,
    /// and pays the Scales of those it finishes.
    pub fn land(
        &mut self,
        rules: &crate::bond::BondRules,
        dragon: DragonId,
        points: u32,
        now: u64,
    ) -> crate::flight::Landing {
        let before = self.bond(dragon);
        let mut after = before;
        after.best = before.best.max(points);
        if after != before {
            self.bonds.insert(dragon, after);
        }
        let counts = points > 0 && self.flights.ready_in(now, &rules.flight) == 0;
        let streak = if counts { self.flights.land(now, &rules.flight) } else { 0 };
        let gold = if counts { rules.flight.pay(points, streak) } else { 0 };
        self.gold = self.gold.saturating_add(gold);
        let missions = self.daily.count_flight(points);
        self.scales = self.scales.saturating_add(missions.scales);
        let hearts = rules.hearts(after) - rules.hearts(before);
        crate::flight::Landing { points, best: after.best, hearts, gold, streak, missions }
    }

    /// Adds a finished run to the lifetime totals and weighs it against the
    /// best run. Returns whether it set a new best.
    pub fn record_run(&mut self, run: BestRun) -> bool {
        let stats = &mut self.stats;
        stats.runs += 1;
        stats.victories += u32::from(run.is_victory());
        stats.kills += u64::from(run.kills);
        stats.dragons_slain += u64::from(run.dragons_slain);
        stats.seconds_played += f64::from(run.elapsed);
        let (best, new_best) = BestRun::record(self.best_run, run);
        self.best_run = Some(best);
        if new_best {
            // A newer build's detail about the old record isn't about this one.
            self.unknown.lines.retain(|(key, _)| !key.starts_with("best_run."));
        }
        new_best
    }

    /// The hardest Ember Trial open in `realm`, up to `most`: none before
    /// the realm is cleared, then one past the hardest won.
    pub fn trials_open(&self, realm: RealmId, most: u32) -> u32 {
        let progress = self.realm(realm);
        if progress.best_time.is_some() { (progress.trials + 1).min(most) } else { 0 }
    }

    /// Counts a finished run for the day's missions and pays the Scales of
    /// those it finished.
    pub fn record_missions(&mut self, run: &crate::missions::Deeds) -> crate::daily::Tally {
        let tally = self.daily.count_run(run);
        self.scales = self.scales.saturating_add(tally.scales);
        tally
    }

    /// A won run in `realm` at Ember Trial `trial` opens the next one.
    pub fn record_trial(&mut self, realm: RealmId, trial: u32) {
        let progress = self.realm_progress.entry(realm).or_default();
        progress.trials = progress.trials.max(trial);
    }

    /// Opens Ember Trials up to `trial` in `realm`, as if won: a test
    /// fixture's and a replay's setup, not a player's progress.
    pub fn open_trials(&mut self, realm: RealmId, trial: u32) {
        if trial == 0 {
            return;
        }
        let progress = self.realm_progress.entry(realm).or_default();
        progress.best_time.get_or_insert(0.0);
        progress.trials = progress.trials.max(trial - 1);
    }

    /// Gives the profile everything there is to own or open, and a full
    /// wallet: the Android app's test edition does at every start. What the
    /// player picked, wears and set stays as it is.
    pub fn open_everything(&mut self, tables: &crate::tuning::Tables) {
        self.gold = self.gold.max(TEST_GOLD);
        self.scales = self.scales.max(TEST_SCALES);
        self.unlocked_heroes.extend(HeroId::ALL);
        self.unlocked_weapons.extend(WeaponId::ALL);
        self.unlocked_dragons.extend(DragonId::ALL);
        for &realm in RealmId::ALL {
            let done = &mut self.realm_progress.entry(realm).or_default().objectives_done;
            *done = (*done).max(tables.realms.objectives_to_unlock);
            self.open_trials(realm, tables.director.trials.most);
        }
        for &item in GearId::ALL {
            if !self.owns_gear(item) {
                self.grant_gear(item);
            }
        }
        for &potion in PotionId::ALL {
            while self.satchel.add(potion, tables.potions.stack_cap) {}
        }
        self.wardrobe.owned.extend(Dye::ALL);
        self.wardrobe.skins.extend(Skin::ALL);
        self.forge.points = tables.forge.points.most;
        // Everyone of the camp is there, and no lesson holds a tester up.
        let camp = tables.hub.npcs.iter().map(|npc| npc.after_runs).max().unwrap_or(0);
        self.stats.runs = self.stats.runs.max(camp);
        self.tutorial_done = true;
        self.guide = Guide::known();
    }

    /// Adds a finished run in `realm` to its progress: the objectives done
    /// count up (saturating), and a victory keeps the quicker of the stored
    /// best time and this one. A defeat never sets a best time.
    pub fn record_realm_run(&mut self, realm: RealmId, objectives_done: u32, elapsed: f32, victory: bool) {
        let progress = self.realm_progress.entry(realm).or_default();
        progress.objectives_done = progress.objectives_done.saturating_add(objectives_done);
        if victory && elapsed.is_finite() && elapsed >= 0.0 {
            progress.best_time = Some(progress.best_time.map_or(elapsed, |best| best.min(elapsed)));
        }
    }
}
