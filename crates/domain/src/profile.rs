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
use crate::forge::{ForgeError, ForgeRanks, ForgeUpgrade};
use crate::gear::{Drops, Equipped, Found, GearId, GearTable, Slot};
use crate::lexicon::Lang;
use crate::records::BestRun;
use crate::roster::WeaponId;

/// While testing, every hero, weapon and dragon counts as unlocked whatever
/// the profile says. Realms still unlock through their progress.
pub const TESTING_UNLOCK_ALL: bool = true;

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

/// Size of the touch movement stick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum StickSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl StickSize {
    pub const ALL: [StickSize; 3] = [StickSize::Small, StickSize::Medium, StickSize::Large];

    fn slug(self) -> &'static str {
        match self {
            StickSize::Small => "s",
            StickSize::Medium => "m",
            StickSize::Large => "l",
        }
    }

    fn from_slug(slug: &str) -> Option<StickSize> {
        StickSize::ALL.into_iter().find(|size| size.slug() == slug)
    }
}

/// How large the in-run HUD is drawn (#66): its vitals, the dragon badge,
/// the run facts, the objectives, the minimap and the boons beneath the
/// vitals. Menus keep their size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum HudSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl HudSize {
    pub const ALL: [HudSize; 3] = [HudSize::Small, HudSize::Medium, HudSize::Large];

    /// How much bigger than its designed size the HUD is drawn. The UI may
    /// draw a Large HUD smaller where it would not fit the screen.
    pub fn scale(self) -> f32 {
        match self {
            HudSize::Small => 0.8,
            HudSize::Medium => 1.0,
            HudSize::Large => 1.25,
        }
    }

    fn slug(self) -> &'static str {
        match self {
            HudSize::Small => "s",
            HudSize::Medium => "m",
            HudSize::Large => "l",
        }
    }

    fn from_slug(slug: &str) -> Option<HudSize> {
        HudSize::ALL.into_iter().find(|size| size.slug() == slug)
    }
}

/// How much the game draws around the fight (#70). Low is for slow phones:
/// fewer particles and damage numbers, a gentler screen shake and calmer HUD
/// touches. It only changes what is drawn, never how a run plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GraphicsQuality {
    Low,
    #[default]
    High,
}

impl GraphicsQuality {
    pub const ALL: [GraphicsQuality; 2] = [GraphicsQuality::Low, GraphicsQuality::High];

    pub fn is_low(self) -> bool {
        self == GraphicsQuality::Low
    }

    fn slug(self) -> &'static str {
        match self {
            GraphicsQuality::Low => "low",
            GraphicsQuality::High => "high",
        }
    }

    fn from_slug(slug: &str) -> Option<GraphicsQuality> {
        GraphicsQuality::ALL.into_iter().find(|quality| quality.slug() == slug)
    }
}

/// Who set the graphics quality. The game picks Low by itself at most once,
/// and only while nobody has set it (`Default`); once the game or the player
/// has, it never changes it again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum QualitySetBy {
    /// Nobody: still the default, High.
    #[default]
    Default,
    /// The game, because the first seconds of a run played too slowly.
    Auto,
    /// The player, on the Settings screen.
    Player,
}

impl QualitySetBy {
    pub const ALL: [QualitySetBy; 3] = [QualitySetBy::Default, QualitySetBy::Auto, QualitySetBy::Player];

    fn slug(self) -> &'static str {
        match self {
            QualitySetBy::Default => "default",
            QualitySetBy::Auto => "auto",
            QualitySetBy::Player => "player",
        }
    }

    fn from_slug(slug: &str) -> Option<QualitySetBy> {
        QualitySetBy::ALL.into_iter().find(|by| by.slug() == slug)
    }
}

/// A sound bus, mixed on top of the master volume.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bus {
    Music,
    Effects,
    Interface,
}

impl Bus {
    pub const ALL: [Bus; 3] = [Bus::Music, Bus::Effects, Bus::Interface];

    fn slug(self) -> &'static str {
        match self {
            Bus::Music => "music",
            Bus::Effects => "sfx",
            Bus::Interface => "ui",
        }
    }
}

/// Volume steps: `0` is silent, [`Volumes::MAX`] is full.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Volumes {
    pub master: u8,
    pub music: u8,
    pub effects: u8,
    pub interface: u8,
    pub muted: bool,
}

impl Default for Volumes {
    fn default() -> Self {
        Volumes { master: 8, music: 6, effects: 8, interface: 7, muted: false }
    }
}

impl Volumes {
    pub const MAX: u8 = 10;

    pub fn bus(&self, bus: Bus) -> u8 {
        match bus {
            Bus::Music => self.music,
            Bus::Effects => self.effects,
            Bus::Interface => self.interface,
        }
    }

    pub fn bus_mut(&mut self, bus: Bus) -> &mut u8 {
        match bus {
            Bus::Music => &mut self.music,
            Bus::Effects => &mut self.effects,
            Bus::Interface => &mut self.interface,
        }
    }

    /// The loudness `0..=1` a sound on `bus` plays at: master times bus,
    /// nothing when muted.
    pub fn gain(&self, bus: Bus) -> f32 {
        if self.muted {
            return 0.0;
        }
        let step = |value: u8| f32::from(value.min(Volumes::MAX)) / f32::from(Volumes::MAX);
        step(self.master) * step(self.bus(bus))
    }
}

/// The player's preferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// Never detected: English until the player picks another.
    pub language: Lang,
    pub screen_shake: bool,
    pub haptics: bool,
    pub stick_size: StickSize,
    /// Swap the touch stick and buttons to the other sides.
    pub left_handed: bool,
    pub show_fps: bool,
    /// Share anonymous play stats (#71). Off until the player turns it on.
    pub analytics: bool,
    pub volumes: Volumes,
    /// High unless the player or the game's one look at the frame rate
    /// lowered it (#70). A save from before it loads as High, unset.
    pub graphics: GraphicsQuality,
    pub graphics_set_by: QualitySetBy,
    /// How large the in-run HUD is (#66). A save from before it loads as
    /// Medium.
    pub hud_size: HudSize,
}

impl Settings {
    /// The player picks `quality` on the Settings screen: the game never
    /// changes it by itself after that.
    pub fn choose_graphics(&mut self, quality: GraphicsQuality) {
        self.graphics = quality;
        self.graphics_set_by = QualitySetBy::Player;
    }

    /// Whether the game may still lower the quality by itself: only while
    /// nobody has set it.
    pub fn graphics_unset(&self) -> bool {
        self.graphics_set_by == QualitySetBy::Default
    }

    /// The game found the device too slow: Low, once and for good.
    pub fn auto_lower_graphics(&mut self) {
        if self.graphics_unset() {
            self.graphics = GraphicsQuality::Low;
            self.graphics_set_by = QualitySetBy::Auto;
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            language: Lang::En,
            screen_shake: true,
            haptics: true,
            stick_size: StickSize::Medium,
            left_handed: false,
            show_fps: false,
            analytics: false,
            volumes: Volumes::default(),
            graphics: GraphicsQuality::High,
            graphics_set_by: QualitySetBy::Default,
            hud_size: HudSize::Medium,
        }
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
    /// convenience, never gameplay power: earned by the daily challenge,
    /// spent on looks ([`crate::looks`], #64, #76).
    pub scales: u64,
    pub unlocked_heroes: BTreeSet<HeroId>,
    /// Weapons bought on top of each hero's starting weapon, which comes
    /// with the hero.
    pub unlocked_weapons: BTreeSet<WeaponId>,
    pub unlocked_dragons: BTreeSet<DragonId>,
    pub realm_progress: BTreeMap<RealmId, RealmProgress>,
    /// The Forge ranks bought so far.
    pub forge: ForgeRanks,
    pub selected: Loadout,
    pub settings: Settings,
    pub stats: LifetimeStats,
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
    /// The gear owned (`crate::gear`), shared by every hero, saved as
    /// `gear=<slug>,...`.
    pub owned_gear: BTreeSet<GearId>,
    /// The gear worn into every run, one item a slot, each owned and in its
    /// own slot; saved as `equipped.<slot>=<slug>`.
    pub equipped: Equipped,
    /// Runs in a row that found no Epic or Legendary item (see
    /// [`crate::gear::DropRules::pity_runs`]), saved as `gear_pity=`.
    pub gear_pity: u32,
    /// The Ember Trial picked for the next run (0: a plain run), saved as
    /// `selected.trial=`; run setup plays at most the realm's open one.
    pub trial: u32,
    /// The daily challenges played: the last day's best and the streak.
    pub daily: crate::daily::DailyRecord,
    /// The looks bought with Scales and the one each hero wears.
    pub wardrobe: crate::looks::Wardrobe,
    /// What this build couldn't read, written back unchanged so an older
    /// build never wipes a newer build's data.
    pub unknown: Unknown,
}

/// Saved data from a newer build: lines whose key this build doesn't know,
/// and unlocks whose slug it doesn't know, in the order they were read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Unknown {
    /// Whole `key=value` lines.
    pub lines: Vec<(String, String)>,
    pub heroes: Vec<String>,
    pub weapons: Vec<String>,
    pub dragons: Vec<String>,
    pub gear: Vec<String>,
}

impl Unknown {
    /// Whether `text` could be a key or slug some build wrote: plain ASCII
    /// letters, digits, `.`, `_` and `-`. Anything else is damage, not data.
    fn plausible(text: &str) -> bool {
        !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    }

    /// Keeps a line with a key this build doesn't know; a later line with
    /// the same key wins, as it does for known keys.
    fn remember(&mut self, key: &str, value: &str) {
        if !Unknown::plausible(key) || value.chars().any(char::is_control) {
            return;
        }
        match self.lines.iter_mut().find(|(kept, _)| kept == key) {
            Some((_, kept)) => value.clone_into(kept),
            None => self.lines.push((key.to_owned(), value.to_owned())),
        }
    }

    fn keep(list: &mut Vec<String>, slug: &str) {
        if Unknown::plausible(slug) && !list.iter().any(|kept| kept == slug) {
            list.push(slug.to_owned());
        }
    }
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
            forge: ForgeRanks::default(),
            selected: Loadout::default(),
            settings: Settings::default(),
            stats: LifetimeStats::default(),
            best_run: None,
            achievements: BTreeMap::new(),
            achievement_gold: 0,
            tutorial_done: false,
            daily: crate::daily::DailyRecord::default(),
            wardrobe: crate::looks::Wardrobe::default(),
            owned_gear: BTreeSet::new(),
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

    /// The profile to start with, from what storage holds: the saved profile
    /// if there is one, otherwise a fresh one that keeps the best run saved
    /// by older builds (`legacy_best_run`, in [`BestRun::to_text`] form).
    pub fn load(saved: Option<&str>, legacy_best_run: Option<&str>) -> Profile {
        match saved {
            Some(text) => Profile::from_text(text),
            None => {
                let best_run = legacy_best_run.and_then(BestRun::from_text);
                // An older build's record means the game was played before.
                Profile { best_run, tutorial_done: best_run.is_some(), ..Profile::default() }
            }
        }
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

    /// Buys the next rank of `upgrade` with gold, and gives the new rank.
    /// Nothing is spent if it is maxed or the wallet is short.
    pub fn upgrade_forge(&mut self, upgrade: ForgeUpgrade) -> Result<u8, ForgeError> {
        let cost = self.forge.next_cost(upgrade).ok_or(ForgeError::Maxed)?;
        if self.gold < cost {
            return Err(ForgeError::Short { cost });
        }
        self.gold -= cost;
        let rank = self.forge.rank(upgrade) + 1;
        self.forge.set(upgrade, rank);
        Ok(rank)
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

    /// Gives the profile `item`. False if it was already owned.
    pub fn grant_gear(&mut self, item: GearId) -> bool {
        self.owned_gear.insert(item)
    }

    /// Keeps an item found (a run's drop or an achievement's reward). One
    /// already owned isn't added twice: it is worth `table`'s duplicate gold
    /// instead, which the caller pays (see [`Profile::receive_drops`]).
    pub fn find_gear(&mut self, item: GearId, table: &GearTable) -> Found {
        let duplicate_gold = (!self.grant_gear(item)).then(|| table.duplicate_gold(item));
        Found { item, rarity: table.rarity(item), duplicate_gold }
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

    /// Records a finished daily run of `day` that did `orders` of the day's
    /// orders and pays its Scales ([`crate::looks::daily_scales`], and
    /// [`crate::looks::ORDER_SCALES`] for each order done beyond the day's
    /// most so far). Returns whether it is the day's new best and the Scales
    /// earned.
    pub fn record_daily(&mut self, day: u32, run: crate::records::BestRun, orders: u32) -> (bool, u64) {
        let first_today = self.daily.day != Some(day);
        let new_best = self.daily.record(day, run);
        let scales = crate::looks::daily_scales(first_today, self.daily.streak)
            + u64::from(self.daily.record_orders(day, orders)) * crate::looks::ORDER_SCALES;
        self.scales = self.scales.saturating_add(scales);
        (new_best, scales)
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

    /// Plain `key=value` lines, read back by [`Profile::from_text`].
    pub fn to_text(&self) -> String {
        let version = self.version.max(Profile::VERSION);
        let mut lines = vec![format!("version={version}"), format!("gold={}", self.gold)];
        if self.scales > 0 {
            lines.push(format!("scales={}", self.scales));
        }
        let list = |known: Vec<&str>, unknown: &[String]| {
            known.into_iter().chain(unknown.iter().map(String::as_str)).collect::<Vec<_>>().join(",")
        };
        let unknown = &self.unknown;
        let heroes = list(self.unlocked_heroes.iter().map(|id| id.slug()).collect(), &unknown.heroes);
        let weapons = list(self.unlocked_weapons.iter().map(|id| id.slug()).collect(), &unknown.weapons);
        let dragons = list(self.unlocked_dragons.iter().map(|id| id.slug()).collect(), &unknown.dragons);
        lines.push(format!("heroes={heroes}"));
        lines.push(format!("weapons={weapons}"));
        lines.push(format!("dragons={dragons}"));
        for (realm, progress) in &self.realm_progress {
            lines.push(format!("realm.{}.objectives={}", realm.slug(), progress.objectives_done));
            if let Some(time) = progress.best_time {
                lines.push(format!("realm.{}.best_time={time}", realm.slug()));
            }
            if progress.trials > 0 {
                lines.push(format!("realm.{}.trials={}", realm.slug(), progress.trials));
            }
        }
        let Loadout { hero, weapon, dragon, realm } = self.selected;
        lines.push(format!("selected.hero={}", hero.slug()));
        lines.push(format!("selected.weapon={}", weapon.slug()));
        lines.push(format!("selected.dragon={}", dragon.slug()));
        lines.push(format!("selected.realm={}", realm.slug()));
        if self.trial > 0 {
            lines.push(format!("selected.trial={}", self.trial));
        }

        let s = &self.settings;
        let flag = |on: bool| if on { "1" } else { "0" };
        lines.push(format!("settings.language={}", s.language.tag()));
        lines.push(format!("settings.screen_shake={}", flag(s.screen_shake)));
        lines.push(format!("settings.haptics={}", flag(s.haptics)));
        lines.push(format!("settings.stick_size={}", s.stick_size.slug()));
        lines.push(format!("settings.left_handed={}", flag(s.left_handed)));
        lines.push(format!("settings.show_fps={}", flag(s.show_fps)));
        lines.push(format!("settings.analytics={}", flag(s.analytics)));
        lines.push(format!("settings.volume.master={}", s.volumes.master));
        for bus in Bus::ALL {
            lines.push(format!("settings.volume.{}={}", bus.slug(), s.volumes.bus(bus)));
        }
        lines.push(format!("settings.muted={}", flag(s.volumes.muted)));
        lines.push(format!("settings.graphics={}", s.graphics.slug()));
        lines.push(format!("settings.graphics_by={}", s.graphics_set_by.slug()));
        lines.push(format!("settings.hud_size={}", s.hud_size.slug()));

        for upgrade in ForgeUpgrade::ALL {
            let rank = self.forge.saved_rank(upgrade);
            if rank > 0 {
                lines.push(format!("forge.{}={rank}", upgrade.slug()));
            }
        }

        let t = &self.stats;
        lines.push(format!("stats.runs={}", t.runs));
        lines.push(format!("stats.victories={}", t.victories));
        lines.push(format!("stats.kills={}", t.kills));
        lines.push(format!("stats.dragons_slain={}", t.dragons_slain));
        lines.push(format!("stats.gold_earned={}", t.gold_earned));
        lines.push(format!("stats.seconds_played={}", t.seconds_played));

        if let Some(best) = self.best_run {
            lines.extend(best.to_text().lines().map(|line| format!("best_run.{line}")));
        }
        for (id, unlocked) in &self.achievements {
            lines.push(format!("achievement.{}={}", id.slug(), unlocked.at_run));
        }
        if self.achievement_gold > 0 {
            lines.push(format!("achievement_gold={}", self.achievement_gold));
        }
        lines.push(format!("tutorial_done={}", flag(self.tutorial_done)));
        if !self.owned_gear.is_empty() || !unknown.gear.is_empty() {
            let gear = list(self.owned_gear.iter().map(|id| id.slug()).collect(), &unknown.gear);
            lines.push(format!("gear={gear}"));
        }
        for &slot in Slot::ALL {
            if let Some(item) = self.equipped.get(slot) {
                lines.push(format!("equipped.{}={}", slot.slug(), item.slug()));
            }
        }
        if self.gear_pity > 0 {
            lines.push(format!("gear_pity={}", self.gear_pity));
        }
        lines.extend(self.daily.to_lines());
        lines.extend(self.wardrobe.to_lines());
        lines.extend(unknown.lines.iter().map(|(key, value)| format!("{key}={value}")));
        lines.push(String::new());
        lines.join("\n")
    }

    /// Reads what [`Profile::to_text`] wrote. Never fails: malformed values
    /// and garbage lines are skipped, and keys and unlocks this build doesn't
    /// know are kept in [`Profile::unknown`], so a damaged save loses only
    /// what can't be read and a newer save loses nothing. The starting hero,
    /// dragon and realm are always unlocked. A selected hero, weapon or
    /// dragon the profile can't pick falls back to the default (see
    /// [`Profile::playable`]), and a selected weapon outside the selected
    /// hero's armory (or saved before weapons were picked) becomes their
    /// starting weapon.
    pub fn from_text(text: &str) -> Profile {
        let mut profile = Profile::default();
        let mut best_run = String::new();
        let mut best_run_extra = Vec::new();
        let mut tutorial_saved = false;
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let (key, value) = (key.trim(), value.trim());
            tutorial_saved |= key == "tutorial_done";
            match key.strip_prefix("best_run.") {
                Some(field) if BestRun::FIELDS.contains(&field) => {
                    best_run.push_str(&format!("{field}={value}\n"))
                }
                // A newer build's extra detail about the record: kept with it.
                Some(_) => best_run_extra.push((key, value)),
                None => profile.read(key, value),
            }
        }
        if !best_run.is_empty() {
            profile.best_run = BestRun::from_text(&best_run);
        }
        if profile.best_run.is_some() {
            for (key, value) in best_run_extra {
                profile.unknown.remember(key, value);
            }
        }
        if !tutorial_saved {
            // Saved before the tutorial: a player with runs behind them
            // already knows how to play.
            profile.tutorial_done = profile.stats.runs > 0;
        }
        // The realm needs the tuning's threshold: run setup checks it.
        profile.selected = profile.playable_with(profile.selected, None, TESTING_UNLOCK_ALL);
        // Only gear the profile owns is worn (wrong slots are dropped as read).
        let owned = profile.owned_gear.clone();
        profile.equipped.retain(|item| owned.contains(&item));
        profile
    }

    /// Applies one saved `key=value`; ignores it if it can't be read.
    fn read(&mut self, key: &str, value: &str) {
        fn set<T: std::str::FromStr>(slot: &mut T, value: &str) {
            if let Ok(parsed) = value.parse() {
                *slot = parsed;
            }
        }
        fn set_flag(slot: &mut bool, value: &str) {
            match value {
                "1" | "true" => *slot = true,
                "0" | "false" => *slot = false,
                _ => {}
            }
        }
        fn set_volume(slot: &mut u8, value: &str) {
            if let Ok(volume) = value.parse::<u8>()
                && volume <= Volumes::MAX
            {
                *slot = volume;
            }
        }
        fn set_some<T>(slot: &mut T, value: Option<T>) {
            if let Some(value) = value {
                *slot = value;
            }
        }
        fn ids(value: &str) -> impl Iterator<Item = &str> {
            value.split(',').map(str::trim).filter(|slug| !slug.is_empty())
        }

        if let Some(field) = key.strip_prefix("daily.")
            && self.daily.read(field, value)
        {
            return;
        }
        if let Some(field) = key.strip_prefix("looks.")
            && self.wardrobe.read(field, value)
        {
            return;
        }
        match key {
            "version" => set(&mut self.version, value),
            "gold" => set(&mut self.gold, value),
            "achievement_gold" => set(&mut self.achievement_gold, value),
            "gear_pity" => set(&mut self.gear_pity, value),
            "tutorial_done" => set_flag(&mut self.tutorial_done, value),
            "scales" => set(&mut self.scales, value),
            "heroes" => {
                for slug in ids(value) {
                    match HeroId::from_slug(slug) {
                        Some(id) => _ = self.unlocked_heroes.insert(id),
                        None => Unknown::keep(&mut self.unknown.heroes, slug),
                    }
                }
            }
            "weapons" => {
                for slug in ids(value) {
                    match WeaponId::from_slug(slug) {
                        Some(id) => _ = self.unlocked_weapons.insert(id),
                        None => Unknown::keep(&mut self.unknown.weapons, slug),
                    }
                }
            }
            "gear" => {
                for slug in ids(value) {
                    match GearId::from_slug(slug) {
                        Some(id) => _ = self.owned_gear.insert(id),
                        None => Unknown::keep(&mut self.unknown.gear, slug),
                    }
                }
            }
            "dragons" => {
                for slug in ids(value) {
                    match DragonId::from_slug(slug) {
                        Some(id) => _ = self.unlocked_dragons.insert(id),
                        None => Unknown::keep(&mut self.unknown.dragons, slug),
                    }
                }
            }
            "selected.hero" => set_some(&mut self.selected.hero, HeroId::from_slug(value)),
            "selected.weapon" => set_some(&mut self.selected.weapon, WeaponId::from_slug(value)),
            "selected.dragon" => set_some(&mut self.selected.dragon, DragonId::from_slug(value)),
            "selected.realm" => set_some(&mut self.selected.realm, RealmId::from_slug(value)),
            "selected.trial" => set(&mut self.trial, value),
            "settings.language" => set_some(&mut self.settings.language, Lang::from_tag(value)),
            "settings.screen_shake" => set_flag(&mut self.settings.screen_shake, value),
            "settings.haptics" => set_flag(&mut self.settings.haptics, value),
            "settings.stick_size" => set_some(&mut self.settings.stick_size, StickSize::from_slug(value)),
            "settings.left_handed" => set_flag(&mut self.settings.left_handed, value),
            "settings.show_fps" => set_flag(&mut self.settings.show_fps, value),
            "settings.analytics" => set_flag(&mut self.settings.analytics, value),
            "settings.volume.master" => set_volume(&mut self.settings.volumes.master, value),
            "settings.muted" => set_flag(&mut self.settings.volumes.muted, value),
            "settings.graphics" => set_some(&mut self.settings.graphics, GraphicsQuality::from_slug(value)),
            "settings.graphics_by" => {
                set_some(&mut self.settings.graphics_set_by, QualitySetBy::from_slug(value))
            }
            "settings.hud_size" => set_some(&mut self.settings.hud_size, HudSize::from_slug(value)),
            "stats.runs" => set(&mut self.stats.runs, value),
            "stats.victories" => set(&mut self.stats.victories, value),
            "stats.kills" => set(&mut self.stats.kills, value),
            "stats.dragons_slain" => set(&mut self.stats.dragons_slain, value),
            "stats.gold_earned" => set(&mut self.stats.gold_earned, value),
            "stats.seconds_played" => {
                if let Ok(seconds) = value.parse::<f64>()
                    && seconds.is_finite()
                    && seconds >= 0.0
                {
                    self.stats.seconds_played = seconds;
                }
            }
            _ if key.starts_with("achievement.") => {
                match AchievementId::from_slug(&key["achievement.".len()..]) {
                    Some(id) => {
                        if let Ok(at_run) = value.parse() {
                            self.achievements.insert(id, Unlocked { at_run });
                        }
                    }
                    None => self.unknown.remember(key, value),
                }
            }
            _ if key.starts_with("equipped.") => {
                let slot = Slot::from_slug(&key["equipped.".len()..]);
                match (slot, GearId::from_slug(value)) {
                    // An item worn in another item's slot is damage: dropped.
                    (Some(slot), Some(item)) if item.slot() == slot => self.equipped.wear(item),
                    (Some(_), Some(_)) => {}
                    // A newer build's slot or item: kept for it.
                    _ => self.unknown.remember(key, value),
                }
            }
            _ if key.starts_with("forge.") => match ForgeUpgrade::from_slug(&key["forge.".len()..]) {
                Some(upgrade) => {
                    if let Ok(rank) = value.parse::<u32>() {
                        self.forge.set(upgrade, u8::try_from(rank).unwrap_or(u8::MAX));
                    }
                }
                None => self.unknown.remember(key, value),
            },
            _ if key.starts_with("settings.volume.") => {
                let slug = &key["settings.volume.".len()..];
                match Bus::ALL.into_iter().find(|bus| bus.slug() == slug) {
                    Some(bus) => set_volume(self.settings.volumes.bus_mut(bus), value),
                    None => self.unknown.remember(key, value),
                }
            }
            _ => {
                let Some((realm, field)) = key.strip_prefix("realm.").and_then(|rest| rest.split_once('.'))
                else {
                    return self.unknown.remember(key, value);
                };
                let Some(realm) = RealmId::from_slug(realm) else { return self.unknown.remember(key, value) };
                match field {
                    "objectives" => {
                        if let Ok(done) = value.parse() {
                            self.realm_progress.entry(realm).or_default().objectives_done = done;
                        }
                    }
                    "trials" => {
                        if let Ok(trials) = value.parse() {
                            self.realm_progress.entry(realm).or_default().trials = trials;
                        }
                    }
                    "best_time" => {
                        if let Ok(time) = value.parse::<f32>()
                            && time.is_finite()
                            && time >= 0.0
                        {
                            self.realm_progress.entry(realm).or_default().best_time = Some(time);
                        }
                    }
                    _ => self.unknown.remember(key, value),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rich_profile() -> Profile {
        let mut profile = Profile {
            gold: 12_345,
            scales: 40,
            selected: Loadout {
                hero: HeroId::Ranger,
                weapon: WeaponId::Crossbow,
                dragon: DragonId::Rime,
                realm: RealmId::Frostfang,
            },
            settings: Settings {
                language: Lang::Tr,
                screen_shake: false,
                haptics: false,
                stick_size: StickSize::Large,
                left_handed: true,
                show_fps: true,
                analytics: true,
                volumes: Volumes { master: 10, music: 0, effects: 3, interface: 9, muted: true },
                graphics: GraphicsQuality::Low,
                graphics_set_by: QualitySetBy::Player,
                hud_size: HudSize::Large,
            },
            stats: LifetimeStats {
                runs: 42,
                victories: 3,
                kills: 9_001,
                dragons_slain: 17,
                gold_earned: 50_000,
                seconds_played: 12_345.5,
            },
            best_run: Some(BestRun {
                dragons_slain: 3,
                level: 17,
                kills: 1234,
                elapsed: 905.25,
                chain: BestRun::USUAL_CHAIN,
            }),
            ..Profile::default()
        };
        profile.unlocked_heroes.extend([HeroId::Ranger, HeroId::Bastion]);
        profile.unlocked_weapons.extend([WeaponId::Crossbow, WeaponId::Spear]);
        profile.unlocked_dragons.insert(DragonId::Rime);
        profile.forge.set(ForgeUpgrade::Vitality, 2);
        profile.forge.set(ForgeUpgrade::Greed, 5);
        profile.realm_progress.insert(
            RealmId::Emberwood,
            RealmProgress { objectives_done: 5, best_time: Some(640.5), trials: 0 },
        );
        profile
            .realm_progress
            .insert(RealmId::Frostfang, RealmProgress { objectives_done: 2, best_time: None, trials: 0 });
        profile.unlock_achievement(AchievementId::FirstSteps, 1);
        profile.unlock_achievement(AchievementId::Untouchable, 40);
        profile.owned_gear.extend([GearId::BoneCharm, GearId::SwiftBoots, GearId::FuryBracers]);
        assert!(profile.equip(Slot::Boots, Some(GearId::SwiftBoots)));
        assert!(profile.equip(Slot::Bracers, Some(GearId::FuryBracers)));
        profile
    }

    #[test]
    fn gear_is_saved_by_slug_and_read_back() {
        let profile = rich_profile();
        let text = profile.to_text();
        assert!(text.contains("gear=bone_charm,swift_boots,fury_bracers\n"), "{text}");
        assert!(text.contains("equipped.boots=swift_boots\n"), "{text}");
        assert!(text.contains("equipped.bracers=fury_bracers\n"), "{text}");
        assert!(!text.contains("equipped.ring"), "an empty slot isn't saved: {text}");
        let loaded = Profile::from_text(&text);
        assert_eq!(loaded.owned_gear, profile.owned_gear);
        assert_eq!(loaded.equipped, profile.equipped);
    }

    #[test]
    fn only_owned_gear_is_worn_and_each_in_its_own_slot() {
        let mut profile = Profile::default();
        assert!(!profile.equip(Slot::Ring, Some(GearId::CopperRing)), "not owned");
        assert!(profile.grant_gear(GearId::CopperRing));
        assert!(!profile.grant_gear(GearId::CopperRing), "already owned");
        assert!(!profile.equip(Slot::Boots, Some(GearId::CopperRing)), "a ring isn't boots");
        assert!(profile.equipped.is_empty());
        assert!(profile.equip(Slot::Ring, Some(GearId::CopperRing)));
        assert_eq!(profile.equipped.get(Slot::Ring), Some(GearId::CopperRing));
        assert!(profile.equip(Slot::Ring, None));
        assert!(profile.equipped.is_empty());
    }

    #[test]
    fn unowned_or_misplaced_gear_is_not_worn_on_load() {
        let text = "gear=copper_ring,swift_boots\nequipped.ring=copper_ring\nequipped.amulet=bone_charm\n\
                    equipped.bracers=swift_boots\nequipped.boots=swift_boots\n";
        let profile = Profile::from_text(text);
        assert_eq!(profile.owned_gear, BTreeSet::from([GearId::CopperRing, GearId::SwiftBoots]));
        assert_eq!(profile.equipped, Equipped::of([GearId::CopperRing, GearId::SwiftBoots]));
        let saved = profile.to_text();
        assert!(!saved.contains("bone_charm") && !saved.contains("equipped.bracers"), "{saved}");
    }

    #[test]
    fn found_gear_is_kept_once_and_a_duplicate_becomes_gold() {
        use crate::gear::{Drops, GearTable, Rarity};

        let table = GearTable::shipped();
        let mut profile = Profile { gold: 5, ..Profile::default() };
        profile.grant_gear(GearId::SwiftBoots);
        let drops = Drops { items: vec![GearId::BoneCharm, GearId::SwiftBoots, GearId::BoneCharm], pity: 3 };
        let found = profile.receive_drops(&drops, &table);
        let (rare, common) = (table.drops.duplicate_gold.rare, table.drops.duplicate_gold.common);
        assert_eq!(
            found,
            [
                Found { item: GearId::BoneCharm, rarity: Rarity::Common, duplicate_gold: None },
                Found { item: GearId::SwiftBoots, rarity: Rarity::Rare, duplicate_gold: Some(rare) },
                Found { item: GearId::BoneCharm, rarity: Rarity::Common, duplicate_gold: Some(common) },
            ]
        );
        assert_eq!(profile.owned_gear, BTreeSet::from([GearId::BoneCharm, GearId::SwiftBoots]));
        assert_eq!(profile.gold, 5 + rare + common);
        assert_eq!(profile.stats.gold_earned, 0, "not a run's earnings");
        assert_eq!(profile.gear_pity, 3);
    }

    #[test]
    fn ember_trials_open_one_by_one_after_a_clear_and_are_saved() {
        let mut profile = Profile::default();
        assert_eq!(profile.trials_open(RealmId::Emberwood, 10), 0, "none before a clear");
        profile.record_realm_run(RealmId::Emberwood, 0, 500.0, true);
        assert_eq!(profile.trials_open(RealmId::Emberwood, 10), 1);
        profile.record_trial(RealmId::Emberwood, 1);
        profile.record_trial(RealmId::Emberwood, 0);
        assert_eq!(profile.trials_open(RealmId::Emberwood, 10), 2, "a lower win never takes one back");
        assert_eq!(profile.trials_open(RealmId::Emberwood, 1), 1, "at most the tuning's most");
        profile.trial = 2;
        let read = Profile::from_text(&profile.to_text());
        assert_eq!((read.trial, read.realm(RealmId::Emberwood).trials), (2, 1));
        let mut fixture = Profile::default();
        fixture.open_trials(RealmId::Marsh, 3);
        assert_eq!(fixture.trials_open(RealmId::Marsh, 10), 3);
    }

    #[test]
    fn the_gear_pity_is_saved_and_read_back() {
        let profile = Profile { gear_pity: 6, ..Profile::default() };
        let text = profile.to_text();
        assert!(text.contains("gear_pity=6\n"), "{text}");
        assert_eq!(Profile::from_text(&text).gear_pity, 6);
        assert!(!Profile::default().to_text().contains("gear_pity"), "nothing counted, nothing saved");
        assert_eq!(Profile::from_text("gear_pity=lots\n").gear_pity, 0, "garbage is skipped");
    }

    #[test]
    fn an_old_save_loads_with_no_gear() {
        let old = "version=1\ngold=120\nheroes=warrior\nstats.runs=4\nselected.hero=warrior\n";
        let profile = Profile::from_text(old);
        assert_eq!(profile.gold, 120);
        assert!(profile.owned_gear.is_empty());
        assert!(profile.equipped.is_empty());
        assert_eq!(profile.gear_pity, 0);
        let saved = profile.to_text();
        assert!(!saved.contains("gear=") && !saved.contains("equipped."), "nothing to save yet: {saved}");
    }

    #[test]
    fn a_newer_builds_gear_is_kept_until_replaced() {
        let text = "gear=copper_ring,mithril_ring\nequipped.ring=mithril_ring\nequipped.belt=rope\n";
        let mut profile = Profile::from_text(text);
        assert_eq!(profile.owned_gear, BTreeSet::from([GearId::CopperRing]));
        assert!(profile.equipped.is_empty());
        let saved = profile.to_text();
        assert!(saved.contains("gear=copper_ring,mithril_ring\n"), "{saved}");
        assert!(saved.contains("equipped.ring=mithril_ring\n") && saved.contains("equipped.belt=rope\n"));
        assert!(profile.equip(Slot::Ring, Some(GearId::CopperRing)));
        let saved = profile.to_text();
        assert!(saved.contains("equipped.ring=copper_ring\n") && !saved.contains("=mithril_ring\n"));
        assert!(saved.contains("equipped.belt=rope\n"), "another slot is kept");
    }

    #[test]
    fn achievements_are_saved_by_slug_and_the_first_unlock_stays() {
        let mut profile = Profile::default();
        assert!(profile.unlock_achievement(AchievementId::MonsterBane, 3));
        assert!(!profile.unlock_achievement(AchievementId::MonsterBane, 9), "nothing unlocks twice");
        assert_eq!(profile.achievements[&AchievementId::MonsterBane], Unlocked { at_run: 3 });
        let text = profile.to_text();
        assert!(text.contains("achievement.monster_bane=3\n"), "{text}");
        assert_eq!(Profile::from_text(&text), profile);
    }

    #[test]
    fn held_achievement_gold_is_saved_and_released_once() {
        let mut profile = Profile { gold: 10, achievement_gold: 150, ..Profile::default() };
        let text = profile.to_text();
        assert!(text.contains("achievement_gold=150\n"), "{text}");
        let mut loaded = Profile::from_text(&text);
        assert_eq!(loaded.achievement_gold, 150);
        assert_eq!(loaded.release_achievement_gold(), 150);
        assert_eq!((loaded.gold, loaded.achievement_gold), (160, 0));
        assert_eq!(loaded.release_achievement_gold(), 0, "paid once");
        assert!(!loaded.to_text().contains("achievement_gold"), "nothing held, nothing saved");
        profile.achievement_gold = 0;
        assert!(!profile.to_text().contains("achievement_gold"));
    }

    #[test]
    fn sharing_play_stats_is_off_until_turned_on_and_saved() {
        let fresh = Profile::default();
        assert!(!fresh.settings.analytics, "nobody shares stats without saying so");
        assert!(fresh.to_text().contains("settings.analytics=0\n"));
        // A save from before the setting shares nothing either.
        assert!(!Profile::from_text("version=1\ngold=5\n").settings.analytics);
        let sharing =
            Profile { settings: Settings { analytics: true, ..Settings::default() }, ..Profile::default() };
        assert!(sharing.to_text().contains("settings.analytics=1\n"));
        assert!(Profile::from_text(&sharing.to_text()).settings.analytics);
    }

    #[test]
    fn the_tutorial_is_for_new_players_and_its_flag_is_saved() {
        let fresh = Profile::default();
        assert!(!fresh.tutorial_done, "a new player gets the tutorial");
        assert!(fresh.to_text().contains("tutorial_done=0\n"));
        assert!(!Profile::from_text(&fresh.to_text()).tutorial_done);

        let done = Profile { tutorial_done: true, ..Profile::default() };
        assert!(done.to_text().contains("tutorial_done=1\n"));
        assert_eq!(Profile::from_text(&done.to_text()), done);

        // Turned back on from Settings by a player with runs behind them.
        let again = Profile {
            tutorial_done: false,
            stats: LifetimeStats { runs: 9, ..LifetimeStats::default() },
            ..Profile::default()
        };
        assert!(!Profile::from_text(&again.to_text()).tutorial_done, "a saved flag wins over the runs");
    }

    #[test]
    fn a_save_from_before_the_tutorial_skips_it_once_a_run_was_played() {
        let returning = Profile::from_text("version=1\ngold=120\nheroes=warrior\nstats.runs=4\n");
        assert!(returning.tutorial_done, "returning players go straight into the fight");
        let never_played = Profile::from_text("version=1\ngold=0\nheroes=warrior\nstats.runs=0\n");
        assert!(!never_played.tutorial_done);
        assert!(
            !Profile::from_text("tutorial_done=maybe\n").tutorial_done,
            "a damaged flag keeps the default"
        );
        let old =
            BestRun { dragons_slain: 0, level: 4, kills: 30, elapsed: 90.0, chain: BestRun::USUAL_CHAIN };
        assert!(
            Profile::load(None, Some(&old.to_text())).tutorial_done,
            "the oldest builds kept only a record"
        );
        assert!(!Profile::load(None, None).tutorial_done);
    }

    #[test]
    fn the_hud_size_survives_a_save_and_an_old_save_loads_as_medium() {
        for size in HudSize::ALL {
            let mut profile = Profile::default();
            profile.settings.hud_size = size;
            let text = profile.to_text();
            assert!(text.contains(&format!("settings.hud_size={}\n", size.slug())));
            assert_eq!(Profile::from_text(&text).settings.hud_size, size);
        }
        let old = Profile::from_text("version=1\ngold=120\nsettings.stick_size=l\n");
        assert_eq!(old.settings.hud_size, HudSize::Medium);
        let damaged = Profile::from_text("settings.hud_size=huge\n");
        assert_eq!(damaged.settings.hud_size, HudSize::Medium, "a damaged value keeps the default");
        let scales = HudSize::ALL.map(HudSize::scale);
        assert!(scales[0] < 1.0 && scales[1] == 1.0 && scales[2] > 1.0, "small, as designed, large");
    }

    #[test]
    fn a_save_from_before_the_quality_setting_loads_as_high_and_unset() {
        let profile = Profile::from_text("version=1\ngold=120\nsettings.screen_shake=0\n");
        assert_eq!(profile.settings.graphics, GraphicsQuality::High);
        assert!(profile.settings.graphics_unset(), "the game may still pick Low once");
        let text = profile.to_text();
        assert!(text.contains("settings.graphics=high\n") && text.contains("settings.graphics_by=default\n"));
        let damaged = Profile::from_text("settings.graphics=ultra\nsettings.graphics_by=nobody\n");
        assert_eq!(damaged.settings, Settings::default(), "a damaged value keeps the default");
    }

    #[test]
    fn the_game_lowers_the_quality_once_and_never_over_the_players_choice() {
        let mut settings = Settings::default();
        settings.auto_lower_graphics();
        assert_eq!((settings.graphics, settings.graphics_set_by), (GraphicsQuality::Low, QualitySetBy::Auto));
        assert!(!settings.graphics_unset(), "no second look");
        let saved = Profile { settings, ..Profile::default() }.to_text();
        assert_eq!(Profile::from_text(&saved).settings, settings, "the pick survives a restart");

        let mut chosen = Settings::default();
        chosen.choose_graphics(GraphicsQuality::High);
        chosen.auto_lower_graphics();
        assert_eq!(chosen.graphics, GraphicsQuality::High, "the player's High stays High");
        settings.choose_graphics(GraphicsQuality::High);
        assert_eq!(settings.graphics_set_by, QualitySetBy::Player, "back to High by hand, for good");
    }

    #[test]
    fn an_old_save_loads_with_no_achievements() {
        let old = "version=1\ngold=120\nheroes=warrior\nstats.runs=4\n";
        let profile = Profile::from_text(old);
        assert_eq!(profile.gold, 120);
        assert!(profile.achievements.is_empty());
        assert!(!profile.to_text().contains("achievement."), "nothing to save yet");
    }

    #[test]
    fn a_newer_builds_achievement_is_kept_and_a_damaged_one_skipped() {
        let text = "achievement.first_steps=2\nachievement.dragon_tamer=7\nachievement.cleaver=lots\n";
        let profile = Profile::from_text(text);
        assert_eq!(profile.achievements.len(), 1);
        assert_eq!(profile.achievements[&AchievementId::FirstSteps].at_run, 2);
        assert!(profile.to_text().contains("achievement.dragon_tamer=7"), "kept for the newer build");
        assert!(!profile.has_achievement(AchievementId::Cleaver));
    }

    #[test]
    fn a_profile_survives_a_round_trip_through_text() {
        for profile in [Profile::default(), rich_profile()] {
            assert_eq!(Profile::from_text(&profile.to_text()), profile);
        }
    }

    #[test]
    fn ids_keep_their_slugs() {
        for &id in HeroId::ALL {
            assert_eq!(HeroId::from_slug(id.slug()), Some(id));
        }
        for &id in DragonId::ALL {
            assert_eq!(DragonId::from_slug(id.slug()), Some(id));
        }
        for &id in RealmId::ALL {
            assert_eq!(RealmId::from_slug(id.slug()), Some(id));
        }
        // Saves depend on these exact strings.
        assert_eq!(
            (HeroId::Warrior.slug(), DragonId::Cinder.slug(), RealmId::Emberwood.slug()),
            ("warrior", "cinder", "emberwood")
        );
    }

    #[test]
    fn the_old_best_run_is_migrated_into_a_new_profile() {
        let old =
            BestRun { dragons_slain: 1, level: 9, kills: 77, elapsed: 61.5, chain: BestRun::USUAL_CHAIN };
        let profile = Profile::load(None, Some(&old.to_text()));
        assert_eq!(profile.best_run, Some(old));
        assert!(profile.tutorial_done, "someone played before");
        assert_eq!(Profile { best_run: None, tutorial_done: false, ..profile }, Profile::default());
    }

    #[test]
    fn a_saved_profile_wins_over_the_old_record() {
        let old =
            BestRun { dragons_slain: 1, level: 9, kills: 77, elapsed: 61.5, chain: BestRun::USUAL_CHAIN };
        let saved = rich_profile();
        assert_eq!(Profile::load(Some(&saved.to_text()), Some(&old.to_text())), saved);
    }

    #[test]
    fn nothing_saved_is_a_fresh_profile() {
        assert_eq!(Profile::load(None, None), Profile::default());
        assert_eq!(Profile::load(None, Some("garbage")), Profile::default());
    }

    #[test]
    fn corrupt_input_keeps_what_can_be_read() {
        let text = "version=1\ngold=lots\nnonsense\nheroes=ranger,wizard,,\nselected.hero=wizard\n\
                    dragons=rime\nselected.dragon=rime\nselected.weapon=lightsaber\nweapons=spear,lightsaber\nsettings.screen_shake=maybe\nsettings.language=xx\n\
                    settings.volume.master=11\nsettings.volume.sfx=x\nsettings.volume.drums=4\n\
                    stats.runs=-4\nstats.kills=12\nstats.seconds_played=NaN\nrealm.atlantis.objectives=3\n\
                    realm.emberwood.objectives=4\nrealm.emberwood.best_time=-1\nbest_run.level=3\n\u{0}=\u{0}";
        let profile = Profile::from_text(text);
        assert_eq!(profile.gold, 0);
        assert_eq!(profile.unlocked_heroes, BTreeSet::from([HeroId::Warrior, HeroId::Ranger]));
        assert_eq!(profile.unlocked_weapons, BTreeSet::from([WeaponId::Spear]));
        assert_eq!(profile.selected, Loadout { dragon: DragonId::Rime, ..Loadout::default() });
        assert_eq!(profile.settings, Settings::default());
        assert_eq!(profile.stats, LifetimeStats { kills: 12, ..LifetimeStats::default() });
        assert_eq!(
            profile.realm_progress,
            BTreeMap::from([(
                RealmId::Emberwood,
                RealmProgress { objectives_done: 4, best_time: None, trials: 0 }
            )])
        );
        assert_eq!(profile.best_run, None, "a partial best run is no best run");
    }

    #[test]
    fn volumes_mix_master_and_bus_and_mute_silences() {
        let volumes = Volumes { master: 5, music: 10, effects: 4, interface: 0, muted: false };
        assert!((volumes.gain(Bus::Music) - 0.5).abs() < 1e-6);
        assert!((volumes.gain(Bus::Effects) - 0.2).abs() < 1e-6);
        assert_eq!(volumes.gain(Bus::Interface), 0.0);
        assert_eq!(Volumes { muted: true, ..volumes }.gain(Bus::Music), 0.0);
    }

    #[test]
    fn garbage_is_a_fresh_profile() {
        for garbage in ["", "garbage", "=\n==\n\n", "\u{feff}☃=☃"] {
            assert_eq!(Profile::from_text(garbage), Profile::default());
        }
    }

    #[test]
    fn starting_picks_are_always_unlocked() {
        let profile = Profile::from_text("heroes=\ndragons=rime\n");
        assert!(profile.unlocked_heroes.contains(&HeroId::Warrior));
        assert!(profile.unlocked_dragons.contains(&DragonId::Cinder));
        assert!(profile.has_hero(HeroId::Warrior) && profile.has_dragon(DragonId::Cinder));
    }

    #[test]
    fn the_selected_weapon_always_belongs_to_the_selected_hero() {
        let old_save = Profile::from_text("heroes=ranger\nselected.hero=ranger\n");
        assert_eq!((old_save.selected.hero, old_save.selected.weapon), (HeroId::Ranger, WeaponId::Longbow));
        let mismatched = Profile::from_text("heroes=bastion\nselected.weapon=spear\nselected.hero=bastion\n");
        assert_eq!(mismatched.selected.weapon, WeaponId::ShieldMace);
        let kept = Profile::from_text("weapons=spear\nselected.weapon=spear\n");
        assert_eq!(kept.selected, Loadout { weapon: WeaponId::Spear, ..Loadout::default() });

        let loadout = Loadout::new(HeroId::Duelist, None, DragonId::Cinder, RealmId::Emberwood);
        assert_eq!(loadout.weapon, WeaponId::TwinDaggers);
        assert_eq!(
            Loadout::new(HeroId::Duelist, Some(WeaponId::Katana), DragonId::Cinder, RealmId::Emberwood)
                .weapon,
            WeaponId::Katana
        );
        assert_eq!(
            Loadout::new(HeroId::Duelist, Some(WeaponId::Spear), DragonId::Cinder, RealmId::Emberwood).weapon,
            WeaponId::TwinDaggers
        );
    }

    #[test]
    fn a_loadout_falls_back_to_what_the_player_owns() {
        let profile =
            Profile::from_text("gold=90\nheroes=warrior,ranger\nweapons=crossbow\ndragons=cinder\n");
        let pick = |hero, weapon, dragon, realm| Loadout { hero, weapon, dragon, realm };
        let owned = pick(HeroId::Ranger, WeaponId::Crossbow, DragonId::Cinder, RealmId::Emberwood);
        assert_eq!(profile.playable_with(owned, Some(5), false), owned);

        let cases = [
            // An unowned hero: back to the Warrior with their starting weapon.
            (
                pick(HeroId::Bastion, WeaponId::Warhammer, DragonId::Cinder, RealmId::Emberwood),
                Loadout::default(),
            ),
            // An unowned bought weapon: the hero's starting weapon.
            (
                pick(HeroId::Ranger, WeaponId::Glaive, DragonId::Cinder, RealmId::Emberwood),
                pick(HeroId::Ranger, WeaponId::Longbow, DragonId::Cinder, RealmId::Emberwood),
            ),
            // An unowned dragon: Cinder.
            (pick(HeroId::Ranger, WeaponId::Crossbow, DragonId::Rime, RealmId::Emberwood), owned),
            // A locked realm: the first one.
            (pick(HeroId::Ranger, WeaponId::Crossbow, DragonId::Cinder, RealmId::ALL[1]), owned),
        ];
        for (asked, expected) in cases {
            assert_eq!(profile.playable_with(asked, Some(5), false), expected, "{asked:?}");
            assert_eq!(
                profile.playable_with(asked, Some(5), true),
                Loadout::new(asked.hero, Some(asked.weapon), asked.dragon, asked.realm)
            );
        }

        // Without a threshold the realm is left to run setup.
        let later = pick(HeroId::Warrior, WeaponId::Longsword, DragonId::Cinder, RealmId::ALL[1]);
        assert_eq!(profile.playable_with(later, None, false), later);
        // Once the realm before it has enough objectives, it is kept.
        let mut further = profile.clone();
        further
            .realm_progress
            .insert(RealmId::ALL[0], RealmProgress { objectives_done: 5, best_time: None, trials: 0 });
        assert_eq!(further.playable_with(later, Some(5), false), later);
    }

    #[test]
    fn a_fixture_owns_what_it_selects() {
        let mut profile = Profile::default();
        let loadout = Loadout::new(HeroId::Ranger, Some(WeaponId::Glaive), DragonId::Rime, RealmId::ALL[1]);
        profile.own_and_select(loadout, 5);
        assert_eq!(profile.selected, loadout);
        assert_eq!(profile.playable_with(loadout, Some(5), false), loadout);
    }

    #[test]
    fn earned_gold_goes_in_the_wallet_and_the_lifetime_stats() {
        let mut profile = Profile { gold: 10, ..Profile::default() };
        profile.earn(76);
        profile.earn(u64::MAX);
        assert_eq!((profile.gold, profile.stats.gold_earned), (u64::MAX, u64::MAX));
        let mut fresh = Profile::default();
        fresh.earn(76);
        assert_eq!((fresh.gold, fresh.stats.gold_earned), (76, 76));
        fresh.gold += 2_000;
        assert!(fresh.unlock_hero(HeroId::Duelist));
        assert_eq!(fresh.stats.gold_earned, 76, "spending leaves the stat alone");
    }

    #[test]
    fn spending_takes_gold_only_from_a_wallet_that_holds_it() {
        let mut profile = Profile { gold: 150, ..Profile::default() };
        assert!(profile.spend(100));
        assert_eq!(profile.gold, 50);
        assert!(!profile.spend(51), "short");
        assert_eq!(profile.gold, 50, "nothing spent");
        assert!(profile.spend(50));
        assert_eq!(profile.gold, 0);
    }

    #[test]
    fn forge_ranks_are_bought_with_gold_and_saved() {
        let mut profile = Profile { gold: 450, ..Profile::default() };
        assert_eq!(profile.upgrade_forge(ForgeUpgrade::Vitality), Ok(1));
        assert_eq!(profile.upgrade_forge(ForgeUpgrade::Vitality), Ok(2));
        assert_eq!(profile.gold, 50);
        assert_eq!(profile.upgrade_forge(ForgeUpgrade::Vitality), Err(ForgeError::Short { cost: 600 }));
        assert_eq!((profile.gold, profile.forge.rank(ForgeUpgrade::Vitality)), (50, 2), "nothing spent");
        profile.gold = 1_000_000;
        while profile.upgrade_forge(ForgeUpgrade::Might).is_ok() {}
        assert_eq!(profile.upgrade_forge(ForgeUpgrade::Might), Err(ForgeError::Maxed));
        assert_eq!(profile.forge.rank(ForgeUpgrade::Might), crate::forge::MAX_RANK);

        let back = Profile::from_text(&profile.to_text());
        assert_eq!(back.forge, profile.forge);
        let odd = Profile::from_text("forge.vitality=7\nforge.might=lots\nforge.greed=300\nforge.luck=3\n");
        assert_eq!(odd.forge.rank(ForgeUpgrade::Vitality), crate::forge::MAX_RANK, "counts as the cap");
        assert!(odd.to_text().contains("forge.vitality=7"), "a newer build's higher rank is kept");
        assert_eq!(odd.forge.rank(ForgeUpgrade::Greed), crate::forge::MAX_RANK);
        assert_eq!(odd.forge.rank(ForgeUpgrade::Might), 0);
        assert!(odd.to_text().contains("forge.luck=3"), "a newer build's upgrade is kept");
    }

    #[test]
    fn a_weapon_comes_with_its_hero_or_is_bought() {
        let mut profile = Profile::default();
        assert!(profile.has_weapon(WeaponId::Longsword));
        assert!(!profile.owns_weapon(WeaponId::Longbow) && !profile.owns_weapon(WeaponId::Spear));
        if !TESTING_UNLOCK_ALL {
            assert!(!profile.has_weapon(WeaponId::Spear));
            assert!(!profile.has_weapon(WeaponId::Longbow), "the Ranger is locked");
            profile.unlocked_weapons.insert(WeaponId::Spear);
            assert!(profile.has_weapon(WeaponId::Spear));
        }
        profile.unlocked_heroes.insert(HeroId::Ranger);
        assert!(profile.has_weapon(WeaponId::Longbow) && profile.owns_weapon(WeaponId::Longbow));
    }

    #[test]
    fn heroes_and_weapons_are_bought_with_gold() {
        let mut profile = Profile { gold: 2_000, ..Profile::default() };
        assert!(!profile.unlock_hero(HeroId::Warrior), "already owned");
        assert!(!profile.unlock_weapon(WeaponId::Longbow), "the Ranger is not owned");
        assert!(!profile.unlock_hero(HeroId::Ranger), "2,500 is more than 2,000");
        assert_eq!(profile.gold, 2_000);
        assert!(profile.unlock_hero(HeroId::Duelist));
        assert_eq!(profile.gold, 500);
        assert!(profile.unlocked_heroes.contains(&HeroId::Duelist));
        assert!(!profile.unlock_weapon(WeaponId::TwinDaggers), "comes with the hero");
        assert!(!profile.unlock_weapon(WeaponId::Katana), "800 is more than 500");
        profile.gold = 1_000;
        assert!(profile.unlock_weapon(WeaponId::Katana));
        assert_eq!(profile.gold, 200);
        assert!(!profile.unlock_weapon(WeaponId::Katana), "bought once");
        assert_eq!(Profile::from_text(&profile.to_text()), profile);
    }

    #[test]
    fn dragons_are_bought_with_gold() {
        let mut profile = Profile { gold: 2_000, ..Profile::default() };
        assert!(!profile.unlock_dragon(DragonId::Cinder), "comes free");
        assert!(!profile.unlock_dragon(DragonId::Volta), "2,500 is more than 2,000");
        assert_eq!(profile.gold, 2_000);
        assert!(profile.unlock_dragon(DragonId::Rime));
        assert_eq!(profile.gold, 500);
        assert!(profile.owns_dragon(DragonId::Rime));
        assert!(!profile.unlock_dragon(DragonId::Rime), "bought once");
        assert_eq!(profile.gold, 500);
        assert_eq!(Profile::from_text(&profile.to_text()), profile);
    }

    #[test]
    fn the_daily_pays_scales_and_a_look_survives_a_save() {
        let run = crate::records::BestRun { dragons_slain: 1, level: 4, kills: 30, elapsed: 90.0, chain: 2 };
        let mut profile = Profile::default();
        assert_eq!(profile.record_daily(9, run, 0), (true, crate::looks::DAILY_SCALES));
        assert_eq!(profile.record_daily(9, run, 0).1, 0, "once a day");
        // Orders done earn once a day too, each beyond the day's most.
        assert_eq!(profile.record_daily(9, run, 2).1, 2 * crate::looks::ORDER_SCALES);
        assert_eq!(profile.record_daily(9, run, 2).1, 0);
        profile.scales = 50;
        let mut scales = profile.scales;
        profile.wardrobe.buy(crate::looks::Dye::Frost, &mut scales).unwrap();
        profile.scales = scales;
        profile.wardrobe.wear(HeroId::Ranger, Some(crate::looks::Dye::Frost)).unwrap();
        let read = Profile::from_text(&profile.to_text());
        assert_eq!(read.wardrobe, profile.wardrobe);
        assert_eq!(read.scales, 30);
    }

    #[test]
    fn a_save_without_scales_writes_no_scales_line() {
        assert!(!Profile::default().to_text().contains("scales"));
    }

    #[test]
    fn a_newer_format_still_loads() {
        let text =
            format!("version=99\nwallet.shards=5\n{}", rich_profile().to_text().replace("version=1\n", ""));
        let profile = Profile::from_text(&text);
        assert_eq!(profile.version, 99);
        let kept = Unknown { lines: vec![("wallet.shards".into(), "5".into())], ..Unknown::default() };
        assert_eq!(
            Profile { version: Profile::VERSION, unknown: Unknown::default(), ..profile.clone() },
            rich_profile()
        );
        assert_eq!(profile.unknown, kept);
        let saved = profile.to_text();
        assert!(saved.starts_with("version=99\n"), "a newer build's number is kept: {saved}");
        assert!(saved.contains("\nwallet.shards=5\n"));
        assert_eq!(Profile::from_text(&saved), profile);
    }

    #[test]
    fn an_older_build_keeps_what_a_newer_one_saved() {
        let text = "version=1\nheroes=warrior,someone_new\nweapons=spear,ember_whip\ndragons=cinder,gale\n\
                    gear.ring=ember_band\nrealm.atlantis.objectives=3\nrealm.emberwood.stars=2\n\
                    settings.volume.voice=7\nachievements=first_blood,no_hit\ngear.ring=ash_band\n";
        let profile = Profile::from_text(text);
        assert_eq!(profile.unlocked_heroes, BTreeSet::from([HeroId::Warrior]));
        assert_eq!(
            profile.unknown,
            Unknown {
                lines: vec![
                    ("gear.ring".into(), "ash_band".into()),
                    ("realm.atlantis.objectives".into(), "3".into()),
                    ("realm.emberwood.stars".into(), "2".into()),
                    ("settings.volume.voice".into(), "7".into()),
                    ("achievements".into(), "first_blood,no_hit".into()),
                ],
                heroes: vec!["someone_new".into()],
                weapons: vec!["ember_whip".into()],
                dragons: vec!["gale".into()],
                gear: vec![],
            }
        );
        let saved = profile.to_text();
        for line in [
            "heroes=warrior,someone_new",
            "weapons=spear,ember_whip",
            "dragons=cinder,gale",
            "gear.ring=ash_band",
            "realm.atlantis.objectives=3",
            "achievements=first_blood,no_hit",
        ] {
            assert!(saved.lines().any(|saved| saved == line), "{line} is written back:\n{saved}");
        }
        assert_eq!(Profile::from_text(&saved), profile, "and survives another round");
    }

    #[test]
    fn a_newer_builds_detail_on_the_best_run_stays_with_it() {
        let best =
            BestRun { dragons_slain: 1, level: 9, kills: 77, elapsed: 61.5, chain: BestRun::USUAL_CHAIN };
        let text = format!(
            "best_run.hero=ranger\n{}",
            Profile { best_run: Some(best), ..Profile::default() }.to_text()
        );
        let mut profile = Profile::from_text(&text);
        assert_eq!(profile.best_run, Some(best), "an unknown field doesn't cost the record");
        assert!(profile.to_text().lines().any(|line| line == "best_run.hero=ranger"));
        assert!(!profile.record_run(BestRun { kills: 1, ..best }), "not a new best");
        assert!(profile.to_text().contains("best_run.hero=ranger"));
        assert!(profile.record_run(BestRun { dragons_slain: 2, ..best }));
        assert!(!profile.to_text().contains("best_run.hero"), "a new record drops the old one's detail");

        let broken = Profile::from_text("best_run.level=x\nbest_run.hero=ranger\n");
        assert_eq!(broken, Profile::default(), "no record, so nothing to keep with it");
    }

    #[test]
    fn damage_is_not_kept_as_unknown_data() {
        let profile =
            Profile::from_text("nonsense\n=5\n\u{0}=\u{0}\n☃=☃\nheroes=wiz ard,,\u{7}\nnew.key=a\u{1b}b\n");
        assert_eq!(profile, Profile::default());
    }

    #[test]
    fn a_finished_run_adds_to_the_totals_and_the_record() {
        let mut profile = Profile::default();
        let first =
            BestRun { dragons_slain: 1, level: 5, kills: 40, elapsed: 100.0, chain: BestRun::USUAL_CHAIN };
        assert!(profile.record_run(first));
        let worse =
            BestRun { dragons_slain: 0, level: 3, kills: 10, elapsed: 50.0, chain: BestRun::USUAL_CHAIN };
        assert!(!profile.record_run(worse));
        assert_eq!(profile.best_run, Some(first));
        assert_eq!(
            profile.stats,
            LifetimeStats {
                runs: 2,
                victories: 0,
                kills: 50,
                dragons_slain: 1,
                gold_earned: 0,
                seconds_played: 150.0,
            }
        );
    }

    #[test]
    fn each_realm_opens_after_objectives_in_the_one_before() {
        assert_eq!(RealmId::ALL[0], RealmId::Emberwood);
        assert_eq!(RealmId::Emberwood.previous(), None);
        assert_eq!(RealmId::ALL[1].previous(), Some(RealmId::Emberwood));
        let mut profile = Profile::default();
        assert!(profile.owns_realm(RealmId::Emberwood, 5), "Yarpak Woods is always open");
        assert!(!profile.owns_realm(RealmId::ALL[1], 5));
        profile.record_realm_run(RealmId::Emberwood, 4, 100.0, false);
        assert!(!profile.owns_realm(RealmId::ALL[1], 5), "4 of 5");
        profile.record_realm_run(RealmId::Emberwood, 1, 100.0, false);
        assert!(profile.owns_realm(RealmId::ALL[1], 5));
        assert!(!profile.owns_realm(RealmId::ALL[2], 5), "only the realm before counts");
        assert!(profile.owns_realm(RealmId::ALL[2], 0), "nothing to do when none are asked");
        assert!(profile.has_realm(RealmId::Emberwood, 5));
        assert_eq!(profile.has_realm(RealmId::ALL[2], 5), TESTING_UNLOCK_ALL);
    }

    #[test]
    fn objectives_add_up_per_realm_and_only_a_victory_sets_the_best_time() {
        let mut profile = Profile::default();
        profile.record_realm_run(RealmId::Emberwood, 2, 300.0, false);
        assert_eq!(
            profile.realm(RealmId::Emberwood),
            RealmProgress { objectives_done: 2, best_time: None, trials: 0 }
        );
        profile.record_realm_run(RealmId::Emberwood, 3, 900.0, true);
        profile.record_realm_run(RealmId::Emberwood, 1, 1_200.0, true);
        assert_eq!(
            profile.realm(RealmId::Emberwood),
            RealmProgress { objectives_done: 6, best_time: Some(900.0), trials: 0 },
            "a slower victory keeps the faster time"
        );
        profile.record_realm_run(RealmId::Emberwood, 0, 100.0, false);
        assert_eq!(profile.realm(RealmId::Emberwood).best_time, Some(900.0), "a defeat never sets it");
        profile.record_realm_run(RealmId::Emberwood, 0, 800.0, true);
        assert_eq!(profile.realm(RealmId::Emberwood).best_time, Some(800.0), "a faster victory does");

        profile.record_realm_run(RealmId::Frostfang, 1, 50.0, false);
        assert_eq!(
            profile.realm(RealmId::Frostfang),
            RealmProgress { objectives_done: 1, best_time: None, trials: 0 }
        );
        assert_eq!(profile.realm(RealmId::Sunscar), RealmProgress::default(), "realms are kept apart");

        profile.realm_progress.get_mut(&RealmId::Frostfang).unwrap().objectives_done = u32::MAX;
        profile.record_realm_run(RealmId::Frostfang, 5, 50.0, false);
        assert_eq!(profile.realm(RealmId::Frostfang).objectives_done, u32::MAX, "saturating");

        let read = Profile::from_text(&profile.to_text());
        assert_eq!(read.realm_progress, profile.realm_progress, "round-trips through the text form");
    }
}
