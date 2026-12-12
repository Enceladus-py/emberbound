//! Profile context: everything that outlives a run. The wallet, what the
//! player has unlocked, how far they got in each realm, what they picked
//! last, their settings, lifetime totals and the best run.
//!
//! Saved as plain `key=value` lines ([`Profile::to_text`]) so a save stays
//! readable and survives the game changing around it: unknown keys and
//! malformed values are skipped, and anything missing keeps its default
//! ([`Profile::from_text`] never fails).

use std::collections::{BTreeMap, BTreeSet};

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

/// How far the player has got in one realm.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RealmProgress {
    /// Run objectives completed here, over all runs.
    pub objectives_done: u32,
    /// Quickest clear of the realm, in seconds.
    pub best_time: Option<f32>,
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
    pub volumes: Volumes,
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
            volumes: Volumes::default(),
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

/// Everything kept between runs.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    /// The format this profile was read from; [`Profile::VERSION`] once saved.
    pub version: u32,
    pub gold: u64,
    pub unlocked_heroes: BTreeSet<HeroId>,
    /// Weapons bought on top of each hero's starting weapon, which comes
    /// with the hero.
    pub unlocked_weapons: BTreeSet<WeaponId>,
    pub unlocked_dragons: BTreeSet<DragonId>,
    pub realm_progress: BTreeMap<RealmId, RealmProgress>,
    pub selected: Loadout,
    pub settings: Settings,
    pub stats: LifetimeStats,
    pub best_run: Option<BestRun>,
}

impl Default for Profile {
    fn default() -> Self {
        Profile {
            version: Profile::VERSION,
            gold: 0,
            unlocked_heroes: BTreeSet::from([HeroId::Warrior]),
            unlocked_weapons: BTreeSet::new(),
            unlocked_dragons: BTreeSet::from([DragonId::Cinder]),
            realm_progress: BTreeMap::new(),
            selected: Loadout::default(),
            settings: Settings::default(),
            stats: LifetimeStats::default(),
            best_run: None,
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
            None => Profile { best_run: legacy_best_run.and_then(BestRun::from_text), ..Profile::default() },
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

    /// Whether the dragon can be picked.
    pub fn has_dragon(&self, dragon: DragonId) -> bool {
        TESTING_UNLOCK_ALL || self.unlocked_dragons.contains(&dragon)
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
        new_best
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
        let mut lines = vec![format!("version={}", Profile::VERSION), format!("gold={}", self.gold)];
        let list = |slugs: Vec<&str>| slugs.join(",");
        lines.push(format!("heroes={}", list(self.unlocked_heroes.iter().map(|id| id.slug()).collect())));
        lines.push(format!("weapons={}", list(self.unlocked_weapons.iter().map(|id| id.slug()).collect())));
        lines.push(format!("dragons={}", list(self.unlocked_dragons.iter().map(|id| id.slug()).collect())));
        for (realm, progress) in &self.realm_progress {
            lines.push(format!("realm.{}.objectives={}", realm.slug(), progress.objectives_done));
            if let Some(time) = progress.best_time {
                lines.push(format!("realm.{}.best_time={time}", realm.slug()));
            }
        }
        let Loadout { hero, weapon, dragon, realm } = self.selected;
        lines.push(format!("selected.hero={}", hero.slug()));
        lines.push(format!("selected.weapon={}", weapon.slug()));
        lines.push(format!("selected.dragon={}", dragon.slug()));
        lines.push(format!("selected.realm={}", realm.slug()));

        let s = &self.settings;
        let flag = |on: bool| if on { "1" } else { "0" };
        lines.push(format!("settings.language={}", s.language.tag()));
        lines.push(format!("settings.screen_shake={}", flag(s.screen_shake)));
        lines.push(format!("settings.haptics={}", flag(s.haptics)));
        lines.push(format!("settings.stick_size={}", s.stick_size.slug()));
        lines.push(format!("settings.left_handed={}", flag(s.left_handed)));
        lines.push(format!("settings.show_fps={}", flag(s.show_fps)));
        lines.push(format!("settings.volume.master={}", s.volumes.master));
        for bus in Bus::ALL {
            lines.push(format!("settings.volume.{}={}", bus.slug(), s.volumes.bus(bus)));
        }
        lines.push(format!("settings.muted={}", flag(s.volumes.muted)));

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
        lines.push(String::new());
        lines.join("\n")
    }

    /// Reads what [`Profile::to_text`] wrote. Never fails: unknown keys and
    /// malformed values are skipped, so a damaged or newer save loses only
    /// what can't be read. The starting hero, dragon and realm are always
    /// unlocked, and a selected weapon outside the selected hero's armory
    /// (or saved before weapons were picked) becomes their starting weapon.
    pub fn from_text(text: &str) -> Profile {
        let mut profile = Profile::default();
        let mut best_run = String::new();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let (key, value) = (key.trim(), value.trim());
            if let Some(field) = key.strip_prefix("best_run.") {
                best_run.push_str(&format!("{field}={value}\n"));
            } else {
                profile.read(key, value);
            }
        }
        if !best_run.is_empty() {
            profile.best_run = BestRun::from_text(&best_run);
        }
        let Loadout { hero, weapon, dragon, realm } = profile.selected;
        profile.selected = Loadout::new(hero, Some(weapon), dragon, realm);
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

        match key {
            "version" => set(&mut self.version, value),
            "gold" => set(&mut self.gold, value),
            "heroes" => self.unlocked_heroes.extend(ids(value).filter_map(HeroId::from_slug)),
            "weapons" => self.unlocked_weapons.extend(ids(value).filter_map(WeaponId::from_slug)),
            "dragons" => self.unlocked_dragons.extend(ids(value).filter_map(DragonId::from_slug)),
            "selected.hero" => set_some(&mut self.selected.hero, HeroId::from_slug(value)),
            "selected.weapon" => set_some(&mut self.selected.weapon, WeaponId::from_slug(value)),
            "selected.dragon" => set_some(&mut self.selected.dragon, DragonId::from_slug(value)),
            "selected.realm" => set_some(&mut self.selected.realm, RealmId::from_slug(value)),
            "settings.language" => set_some(&mut self.settings.language, Lang::from_tag(value)),
            "settings.screen_shake" => set_flag(&mut self.settings.screen_shake, value),
            "settings.haptics" => set_flag(&mut self.settings.haptics, value),
            "settings.stick_size" => set_some(&mut self.settings.stick_size, StickSize::from_slug(value)),
            "settings.left_handed" => set_flag(&mut self.settings.left_handed, value),
            "settings.show_fps" => set_flag(&mut self.settings.show_fps, value),
            "settings.volume.master" => set_volume(&mut self.settings.volumes.master, value),
            "settings.muted" => set_flag(&mut self.settings.volumes.muted, value),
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
            _ if key.starts_with("settings.volume.") => {
                let slug = &key["settings.volume.".len()..];
                if let Some(bus) = Bus::ALL.into_iter().find(|bus| bus.slug() == slug) {
                    set_volume(self.settings.volumes.bus_mut(bus), value);
                }
            }
            _ => {
                let Some((realm, field)) = key.strip_prefix("realm.").and_then(|rest| rest.split_once('.'))
                else {
                    return;
                };
                let Some(realm) = RealmId::from_slug(realm) else { return };
                match field {
                    "objectives" => {
                        if let Ok(done) = value.parse() {
                            self.realm_progress.entry(realm).or_default().objectives_done = done;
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
                    _ => {}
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
                volumes: Volumes { master: 10, music: 0, effects: 3, interface: 9, muted: true },
            },
            stats: LifetimeStats {
                runs: 42,
                victories: 3,
                kills: 9_001,
                dragons_slain: 17,
                gold_earned: 50_000,
                seconds_played: 12_345.5,
            },
            best_run: Some(BestRun { dragons_slain: 3, level: 17, kills: 1234, elapsed: 905.25 }),
            ..Profile::default()
        };
        profile.unlocked_heroes.extend([HeroId::Ranger, HeroId::Bastion]);
        profile.unlocked_weapons.extend([WeaponId::Crossbow, WeaponId::Spear]);
        profile.unlocked_dragons.insert(DragonId::Rime);
        profile
            .realm_progress
            .insert(RealmId::Emberwood, RealmProgress { objectives_done: 5, best_time: Some(640.5) });
        profile
            .realm_progress
            .insert(RealmId::Frostfang, RealmProgress { objectives_done: 2, best_time: None });
        profile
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
        let old = BestRun { dragons_slain: 1, level: 9, kills: 77, elapsed: 61.5 };
        let profile = Profile::load(None, Some(&old.to_text()));
        assert_eq!(profile.best_run, Some(old));
        assert_eq!(Profile { best_run: None, ..profile }, Profile::default());
    }

    #[test]
    fn a_saved_profile_wins_over_the_old_record() {
        let old = BestRun { dragons_slain: 1, level: 9, kills: 77, elapsed: 61.5 };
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
                    selected.dragon=rime\nselected.weapon=lightsaber\nweapons=spear,lightsaber\nsettings.screen_shake=maybe\nsettings.language=xx\n\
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
            BTreeMap::from([(RealmId::Emberwood, RealmProgress { objectives_done: 4, best_time: None })])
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
        let old_save = Profile::from_text("selected.hero=ranger\n");
        assert_eq!((old_save.selected.hero, old_save.selected.weapon), (HeroId::Ranger, WeaponId::Longbow));
        let mismatched = Profile::from_text("selected.weapon=spear\nselected.hero=bastion\n");
        assert_eq!(mismatched.selected.weapon, WeaponId::ShieldMace);
        let kept = Profile::from_text("selected.weapon=spear\n");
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
    fn a_weapon_comes_with_its_hero_or_is_bought() {
        let mut profile = Profile::default();
        assert!(profile.has_weapon(WeaponId::Longsword));
        if !TESTING_UNLOCK_ALL {
            assert!(!profile.has_weapon(WeaponId::Spear));
            assert!(!profile.has_weapon(WeaponId::Longbow), "the Ranger is locked");
            profile.unlocked_weapons.insert(WeaponId::Spear);
            assert!(profile.has_weapon(WeaponId::Spear));
        }
        assert!(!profile.owns_weapon(WeaponId::Longbow) && !profile.owns_weapon(WeaponId::Spear));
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
    fn a_newer_format_still_loads() {
        let text =
            format!("version=99\nwallet.scales=5\n{}", rich_profile().to_text().replace("version=1\n", ""));
        let profile = Profile::from_text(&text);
        assert_eq!(profile.version, 99);
        assert_eq!(Profile { version: Profile::VERSION, ..profile }, rich_profile());
    }

    #[test]
    fn a_finished_run_adds_to_the_totals_and_the_record() {
        let mut profile = Profile::default();
        let first = BestRun { dragons_slain: 1, level: 5, kills: 40, elapsed: 100.0 };
        assert!(profile.record_run(first));
        let worse = BestRun { dragons_slain: 0, level: 3, kills: 10, elapsed: 50.0 };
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
    fn objectives_add_up_per_realm_and_only_a_victory_sets_the_best_time() {
        let mut profile = Profile::default();
        profile.record_realm_run(RealmId::Emberwood, 2, 300.0, false);
        assert_eq!(profile.realm(RealmId::Emberwood), RealmProgress { objectives_done: 2, best_time: None });
        profile.record_realm_run(RealmId::Emberwood, 3, 900.0, true);
        profile.record_realm_run(RealmId::Emberwood, 1, 1_200.0, true);
        assert_eq!(
            profile.realm(RealmId::Emberwood),
            RealmProgress { objectives_done: 6, best_time: Some(900.0) },
            "a slower victory keeps the faster time"
        );
        profile.record_realm_run(RealmId::Emberwood, 0, 100.0, false);
        assert_eq!(profile.realm(RealmId::Emberwood).best_time, Some(900.0), "a defeat never sets it");
        profile.record_realm_run(RealmId::Emberwood, 0, 800.0, true);
        assert_eq!(profile.realm(RealmId::Emberwood).best_time, Some(800.0), "a faster victory does");

        profile.record_realm_run(RealmId::Frostfang, 1, 50.0, false);
        assert_eq!(profile.realm(RealmId::Frostfang), RealmProgress { objectives_done: 1, best_time: None });
        assert_eq!(profile.realm(RealmId::Sunscar), RealmProgress::default(), "realms are kept apart");

        profile.realm_progress.get_mut(&RealmId::Frostfang).unwrap().objectives_done = u32::MAX;
        profile.record_realm_run(RealmId::Frostfang, 5, 50.0, false);
        assert_eq!(profile.realm(RealmId::Frostfang).objectives_done, u32::MAX, "saturating");

        let read = Profile::from_text(&profile.to_text());
        assert_eq!(read.realm_progress, profile.realm_progress, "round-trips through the text form");
    }
}
