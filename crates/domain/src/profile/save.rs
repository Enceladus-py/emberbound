//! Saving a profile as plain `key=value` lines and reading it back.

use super::*;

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
        !text.is_empty()
            && text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b':'))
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

impl Profile {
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
        // The loading screens read both lines too (`index.html`).
        lines.push(format!("settings.language_by={}", if s.language_picked { "player" } else { "device" }));
        lines.push(format!("settings.screen_shake={}", flag(s.screen_shake)));
        lines.push(format!("settings.haptics={}", flag(s.haptics)));
        lines.push(format!("settings.stick_size={}", s.stick_size.slug()));
        lines.push(format!("settings.left_handed={}", flag(s.left_handed)));
        lines.push(format!("settings.show_fps={}", flag(s.show_fps)));
        if s.simple_menu {
            lines.push("settings.simple_menu=1".to_owned());
        }
        if self.sends_data() {
            lines.push(format!("consent.notice={}", Profile::NOTICE));
        }
        lines.push(format!("settings.analytics={}", flag(s.analytics)));
        if s.analytics_asked {
            lines.push("settings.analytics_asked=1".to_owned());
        }
        if s.game_account {
            // The Android app reads this line too (`MainActivity`).
            lines.push("settings.game_account=1".to_owned());
        }
        lines.push(format!("settings.volume.master={}", s.volumes.master));
        for bus in Bus::ALL {
            lines.push(format!("settings.volume.{}={}", bus.slug(), s.volumes.bus(bus)));
        }
        lines.push(format!("settings.muted={}", flag(s.volumes.muted)));
        lines.push(format!("settings.graphics={}", s.graphics.slug()));
        lines.push(format!("settings.graphics_by={}", s.graphics_set_by.slug()));
        lines.push(format!("settings.hud_size={}", s.hud_size.slug()));
        lines.push(format!("settings.text_size={}", s.text_size.slug()));

        lines.extend(self.forge.to_lines());

        let t = &self.stats;
        lines.push(format!("stats.runs={}", t.runs));
        lines.push(format!("stats.victories={}", t.victories));
        lines.push(format!("stats.kills={}", t.kills));
        lines.push(format!("stats.dragons_slain={}", t.dragons_slain));
        lines.push(format!("stats.gold_earned={}", t.gold_earned));
        lines.push(format!("stats.seconds_played={}", t.seconds_played));

        for (foe, count) in self.slain.iter() {
            lines.push(format!("slain.{}={count}", foe.slug()));
        }

        for (realm, found) in self.scrolls.iter() {
            lines.push(format!("scrolls.{}={found}", realm.slug()));
        }

        for (dragon, bond) in &self.bonds {
            lines.push(format!("bond.{}={}", dragon.slug(), bond.to_text()));
        }

        if let Some(flights) = self.flights.to_text() {
            lines.push(format!("flights={flights}"));
        }
        if let Some(grudge) = self.grudge {
            lines.push(format!("grudge={}", grudge.slug()));
        }
        if let Some(shade) = self.shade {
            lines.push(format!("shade={}", shade.slug()));
        }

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
        lines.push(format!("guide.story={}", flag(self.guide.story)));
        if !self.guide.met.is_empty() {
            let met: Vec<&str> = self.guide.met.iter().map(|npc| npc.slug()).collect();
            lines.push(format!("guide.met={}", met.join(",")));
        }
        if !self.owned_gear.is_empty() || !unknown.gear.is_empty() {
            let counts: Vec<String> =
                self.owned_gear.counts().map(|(id, count)| format!("{}:{count}", id.slug())).collect();
            let gear = list(counts.iter().map(String::as_str).collect(), &unknown.gear);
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
        lines.extend(self.ranking.to_lines());
        lines.extend(self.shared_stats.to_lines());
        lines.extend(self.wardrobe.to_lines());
        lines.extend(self.satchel.to_lines());
        // A newer build's grudge or shade is kept until this one holds its own.
        let kept = unknown.lines.iter().filter(|(key, _)| match key.as_str() {
            "grudge" => self.grudge.is_none(),
            "shade" => self.shade.is_none(),
            "flights" => self.flights.last.is_none(),
            _ => true,
        });
        lines.extend(kept.map(|(key, value)| format!("{key}={value}")));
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
        let (mut tutorial_saved, mut guide_saved) = (false, false);
        // Saves from before the notice had a number have none.
        let mut notice = 0;
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let (key, value) = (key.trim(), value.trim());
            tutorial_saved |= key == "tutorial_done";
            guide_saved |= key == "guide.story";
            if key == "consent.notice" {
                notice = value.parse().unwrap_or(0);
                continue;
            }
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
        let refund = profile.forge.settle(&crate::forge::ForgeTable::shipped());
        profile.gold = profile.gold.saturating_add(refund);
        if !tutorial_saved {
            // Saved before the tutorial: a player with runs behind them
            // already knows how to play.
            profile.tutorial_done = profile.stats.runs > 0;
        }
        if !guide_saved && profile.stats.runs > 0 {
            // Likewise the guide: they know everyone in camp.
            profile.guide = crate::guide::Guide::known();
        }
        if notice < Profile::NOTICE {
            profile.ask_for_consent_again();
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
        if let Some(field) = key.strip_prefix("ranking.")
            && self.ranking.read(field, value)
        {
            return;
        }
        if let Some(field) = key.strip_prefix("shared.")
            && self.shared_stats.read(field, value)
        {
            return;
        }
        if let Some(field) = key.strip_prefix("looks.")
            && self.wardrobe.read(field, value)
        {
            return;
        }
        if self.satchel.read(key, value) {
            return;
        }
        match key {
            "version" => set(&mut self.version, value),
            "gold" => set(&mut self.gold, value),
            "achievement_gold" => set(&mut self.achievement_gold, value),
            "gear_pity" => set(&mut self.gear_pity, value),
            "grudge" => match crate::grudge::Grudge::from_slug(value) {
                Some(grudge) => self.grudge = Some(grudge),
                None => self.unknown.remember(key, value),
            },
            "shade" => match crate::shade::Shade::from_slug(value) {
                Some(shade) => self.shade = Some(shade),
                None => self.unknown.remember(key, value),
            },
            "tutorial_done" => set_flag(&mut self.tutorial_done, value),
            "guide.story" => set_flag(&mut self.guide.story, value),
            "guide.met" => self.guide.met.extend(ids(value).filter_map(crate::hub::NpcId::from_slug)),
            "flights" => match crate::flight::Flights::from_text(value) {
                Some(flights) => self.flights = flights,
                None => self.unknown.remember(key, value),
            },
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
                // `slug:count` (#422); an old save's bare `slug` is one copy.
                for entry in ids(value) {
                    let (slug, count) = match entry.split_once(':') {
                        // A damaged count keeps one copy rather than losing it.
                        Some((slug, count)) => (slug, Some(count.trim().parse::<u16>().unwrap_or(1))),
                        None => (entry, Some(1)),
                    };
                    match (GearId::from_slug(slug), count) {
                        (Some(id), count) => {
                            let count = count.unwrap_or(1);
                            let total = self.owned_gear.count(id).saturating_add(count);
                            self.owned_gear.set(id, total);
                        }
                        (None, _) => Unknown::keep(&mut self.unknown.gear, entry),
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
            // A save that doesn't say who chose its language keeps it.
            "settings.language" => {
                if let Some(language) = Lang::from_tag(value) {
                    self.settings.choose_language(language);
                }
            }
            "settings.language_by" => self.settings.language_picked = value != "device",
            "settings.screen_shake" => set_flag(&mut self.settings.screen_shake, value),
            "settings.haptics" => set_flag(&mut self.settings.haptics, value),
            "settings.stick_size" => set_some(&mut self.settings.stick_size, StickSize::from_slug(value)),
            "settings.left_handed" => set_flag(&mut self.settings.left_handed, value),
            "settings.show_fps" => set_flag(&mut self.settings.show_fps, value),
            "settings.simple_menu" => set_flag(&mut self.settings.simple_menu, value),
            "settings.analytics" => set_flag(&mut self.settings.analytics, value),
            "settings.analytics_asked" => set_flag(&mut self.settings.analytics_asked, value),
            "settings.game_account" => set_flag(&mut self.settings.game_account, value),
            "settings.volume.master" => set_volume(&mut self.settings.volumes.master, value),
            "settings.muted" => set_flag(&mut self.settings.volumes.muted, value),
            "settings.graphics" => set_some(&mut self.settings.graphics, GraphicsQuality::from_slug(value)),
            "settings.graphics_by" => {
                set_some(&mut self.settings.graphics_set_by, QualitySetBy::from_slug(value))
            }
            "settings.hud_size" => set_some(&mut self.settings.hud_size, HudSize::from_slug(value)),
            "settings.text_size" => set_some(&mut self.settings.text_size, TextSize::from_slug(value)),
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
            _ if key.starts_with("slain.") => match crate::bestiary::Foe::from_slug(&key["slain.".len()..]) {
                Some(foe) => {
                    if let Ok(count) = value.parse() {
                        self.slain.set(foe, count);
                    }
                }
                None => self.unknown.remember(key, value),
            },
            _ if key.starts_with("scrolls.") => match RealmId::from_slug(&key["scrolls.".len()..]) {
                Some(realm) => {
                    if let Ok(found) = value.parse() {
                        self.scrolls.set(realm, found);
                    }
                }
                None => self.unknown.remember(key, value),
            },
            _ if key.starts_with("bond.") => match DragonId::from_slug(&key["bond.".len()..]) {
                Some(dragon) => {
                    if let Some(bond) = crate::bond::Bond::from_text(value) {
                        self.bonds.insert(dragon, bond);
                    }
                }
                None => self.unknown.remember(key, value),
            },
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
            _ if key.starts_with("forge.") => {
                let field = &key["forge.".len()..];
                if self.forge.read(field, value) {
                    return;
                }
                // An old save's rank (#64, before the tree): refunded once,
                // and not written back.
                match crate::forge::ForgeUpgrade::from_slug(field) {
                    Some(upgrade) => {
                        if let Ok(rank) = value.parse::<u32>() {
                            let refund = crate::forge::legacy_refund(upgrade, rank);
                            self.gold = self.gold.saturating_add(refund);
                            self.forge.refunded = self.forge.refunded.saturating_add(refund);
                        }
                    }
                    None => self.unknown.remember(key, value),
                }
            }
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
