//! Analytics context: the gameplay events worth counting to tune difficulty
//! and the economy and to see where new players quit, and the [`Analytics`]
//! port they are sent through.
//!
//! Events carry no personal data: only what happened in the game. They are
//! collected only while the player shares them ([`Collector`]), in batches
//! with their totals ([`Batch`], [`Summary`]). Where
//! they go (nowhere, by default) is up to the platform adapter, so gameplay
//! code never depends on a vendor SDK.

use std::fmt::Write as _;

use crate::achievements::AchievementId;
use crate::bestiary::{BossKind, MonsterKind};
use crate::boons::Boon;
use crate::gear::{GearId, Rarity};
use crate::profile::{DragonId, HeroId, RealmId};
use crate::roster::WeaponId;
use crate::synergy::Synergy;
use crate::tutorial::{Lesson, TutorialOutcome};

mod batch;
mod shared;
mod spending;

pub use batch::{Batch, BatchUploader, Collector, NoUpload, Summary};
pub use shared::SharedStats;
pub use spending::{CAUSE_BOSS_REACH, CAUSE_MONSTER_REACH, Foe, Holdings, Spending, likely_cause};

/// Port: where gameplay events are sent. Implemented by outer layers.
pub trait Analytics {
    fn record(&mut self, event: &GameEvent);
}

/// The default backend: drops every event.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoAnalytics;

impl Analytics for NoAnalytics {
    fn record(&mut self, _event: &GameEvent) {}
}

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunOutcome {
    /// Every elder dragon slain.
    Victory,
    /// The hero fell.
    Fallen,
}

impl RunOutcome {
    pub fn slug(self) -> &'static str {
        match self {
            RunOutcome::Victory => "victory",
            RunOutcome::Fallen => "fallen",
        }
    }
}

/// What most likely felled the hero: the foe nearest at the fatal blow (a
/// boss further off than a monster, since bosses strike from afar), or the
/// poison when no foe was close. Blows don't say who struck them, so this
/// is a good guess, not a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathCause {
    Monster(MonsterKind),
    Boss(BossKind),
    Poison,
    Unknown,
}

impl DeathCause {
    /// The kind of cause: `monster`, `boss`, `poison` or `unknown`.
    pub fn kind(self) -> &'static str {
        match self {
            DeathCause::Monster(_) => "monster",
            DeathCause::Boss(_) => "boss",
            DeathCause::Poison => "poison",
            DeathCause::Unknown => "unknown",
        }
    }

    /// Which monster or boss (`none` for the others).
    pub fn by(self) -> String {
        match self {
            DeathCause::Monster(kind) => snake_slug(&kind),
            DeathCause::Boss(kind) => snake_slug(&kind),
            DeathCause::Poison | DeathCause::Unknown => "none".to_owned(),
        }
    }
}

/// Something bought with gold between runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purchase {
    Hero(HeroId),
    Weapon(WeaponId),
    Dragon(DragonId),
    /// A Forge point (#435), for `price` gold.
    ForgePoint {
        price: u64,
    },
}

impl Purchase {
    /// What kind of thing was bought: `hero`, `weapon`, `dragon` or `forge`.
    pub fn kind(self) -> &'static str {
        match self {
            Purchase::Hero(_) => "hero",
            Purchase::Weapon(_) => "weapon",
            Purchase::Dragon(_) => "dragon",
            Purchase::ForgePoint { .. } => "forge",
        }
    }

    /// The thing itself, by its slug.
    pub fn item(self) -> &'static str {
        match self {
            Purchase::Hero(hero) => hero.slug(),
            Purchase::Weapon(weapon) => weapon.slug(),
            Purchase::Dragon(dragon) => dragon.slug(),
            Purchase::ForgePoint { .. } => "point",
        }
    }

    /// The gold it cost.
    pub fn price(self) -> u64 {
        match self {
            Purchase::Hero(hero) => hero.price(),
            Purchase::Weapon(weapon) => weapon.price(),
            Purchase::Dragon(dragon) => dragon.price(),
            Purchase::ForgePoint { price } => price,
        }
    }
}

/// What a run made of the mechanics a player can pass by, so that play
/// stats tell which are used (#574).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RunUses {
    /// How often the dragon friend was fed (#567).
    pub meals: u32,
    /// The gold spent at the goblin merchant (#558).
    pub merchant_gold: u64,
    pub perfect_dodges: u32,
    pub grudge: GrudgeEnd,
}

/// What came of a run's grudge elite (#559).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum GrudgeEnd {
    /// None was held, or the run ended before it came.
    #[default]
    Unmet,
    /// It came, and still stood at the end.
    Met,
    Settled,
}

impl GrudgeEnd {
    pub fn slug(self) -> &'static str {
        match self {
            GrudgeEnd::Unmet => "unmet",
            GrudgeEnd::Met => "met",
            GrudgeEnd::Settled => "settled",
        }
    }
}

/// Something that happened in the game, worth counting.
#[derive(Debug, Clone, PartialEq)]
pub enum GameEvent {
    /// The game was opened.
    SessionStart,
    /// A run began with this loadout.
    RunStart { hero: HeroId, dragon: DragonId, realm: RealmId },
    /// A boon was picked on reaching `level`.
    BoonPicked { boon: Boon, level: u32 },
    /// A run ended in `realm`, paying `gold` into the wallet.
    RunEnd {
        outcome: RunOutcome,
        realm: RealmId,
        seconds: f32,
        level: u32,
        kills: u32,
        dragons_slain: u32,
        objectives_done: u32,
        gold: u64,
        used: RunUses,
    },
    /// The hero fell in `realm`, `seconds` into the run, at `level` (a
    /// revive may follow, so a run can have more than one).
    Death { cause: DeathCause, realm: RealmId, seconds: f32, level: u32 },
    /// Something was bought with gold.
    Purchased { item: Purchase },
    /// The death screen's revive was bought for `price` gold.
    ReviveUsed { price: u64 },
    /// An achievement was unlocked.
    AchievementUnlocked { id: AchievementId },
    /// A first-run tutorial lesson is behind the player: learned, or let go
    /// unlearned, `seconds` of fighting into the tutorial.
    TutorialStep { lesson: Lesson, learned: bool, seconds: f32 },
    /// The first-run tutorial ended; `at` is the lesson it was on (none
    /// once every lesson was behind the player), where a player who skipped
    /// or left dropped off.
    TutorialEnd { outcome: TutorialOutcome, at: Option<Lesson>, seconds: f32 },
    /// An item of gear was found (#139); `duplicate` when it was already
    /// owned, and so became gold.
    GearFound { item: GearId, rarity: Rarity, duplicate: bool },
    // Run variety: synergies
    /// A synergy awakened, the hero at `level`.
    SynergyAwakened { synergy: Synergy, level: u32 },
}

/// A property value of an event.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Int(i64),
    Num(f64),
}

impl GameEvent {
    /// The event's name, as backends know it.
    pub fn name(&self) -> &'static str {
        match self {
            GameEvent::SessionStart => "session_start",
            GameEvent::RunStart { .. } => "run_start",
            GameEvent::BoonPicked { .. } => "boon_picked",
            GameEvent::RunEnd { .. } => "run_end",
            GameEvent::AchievementUnlocked { .. } => "achievement_unlocked",
            GameEvent::TutorialStep { .. } => "tutorial_step",
            GameEvent::TutorialEnd { .. } => "tutorial_end",
            GameEvent::GearFound { .. } => "gear_found",
            GameEvent::Death { .. } => "death",
            GameEvent::Purchased { .. } => "purchase",
            GameEvent::ReviveUsed { .. } => "revive_used",
            GameEvent::SynergyAwakened { .. } => "synergy_awakened",
        }
    }

    /// The event's properties, in a fixed order.
    pub fn props(&self) -> Vec<(&'static str, Value)> {
        let text = |s: &str| Value::Text(s.to_owned());
        // Whole seconds are plenty, and keep payloads tidy.
        let whole = |seconds: f32| Value::Int(seconds.max(0.0).round() as i64);
        match *self {
            GameEvent::SessionStart => Vec::new(),
            GameEvent::RunStart { hero, dragon, realm } => {
                vec![
                    ("hero", text(hero.slug())),
                    ("dragon", text(dragon.slug())),
                    ("realm", text(realm.slug())),
                ]
            }
            GameEvent::BoonPicked { boon, level } => {
                vec![("boon", Value::Text(boon_slug(boon))), ("level", Value::Int(level.into()))]
            }
            GameEvent::RunEnd {
                outcome,
                realm,
                seconds,
                level,
                kills,
                dragons_slain,
                objectives_done,
                gold,
                used,
            } => vec![
                ("outcome", text(outcome.slug())),
                ("realm", text(realm.slug())),
                ("seconds", whole(seconds)),
                ("level", Value::Int(level.into())),
                ("kills", Value::Int(kills.into())),
                ("dragons_slain", Value::Int(dragons_slain.into())),
                ("objectives_done", Value::Int(objectives_done.into())),
                ("gold", gold_value(gold)),
                ("meals", Value::Int(used.meals.into())),
                ("merchant_gold", gold_value(used.merchant_gold)),
                ("perfect_dodges", Value::Int(used.perfect_dodges.into())),
                ("grudge", text(used.grudge.slug())),
            ],
            GameEvent::Death { cause, realm, seconds, level } => vec![
                ("cause", text(cause.kind())),
                ("by", Value::Text(cause.by())),
                ("realm", text(realm.slug())),
                ("seconds", whole(seconds)),
                ("level", Value::Int(level.into())),
            ],
            GameEvent::Purchased { item } => {
                let mut props = vec![("kind", text(item.kind())), ("item", text(item.item()))];
                props.push(("price", gold_value(item.price())));
                props
            }
            GameEvent::ReviveUsed { price } => vec![("price", gold_value(price))],
            GameEvent::AchievementUnlocked { id } => vec![("id", text(id.slug()))],
            GameEvent::TutorialStep { lesson, learned, seconds } => vec![
                ("lesson", text(lesson.slug())),
                ("learned", Value::Int(learned.into())),
                ("seconds", whole(seconds)),
            ],
            GameEvent::TutorialEnd { outcome, at, seconds } => vec![
                ("outcome", text(outcome.slug())),
                ("at", text(at.map_or("none", Lesson::slug))),
                ("seconds", whole(seconds)),
            ],
            GameEvent::GearFound { item, rarity, duplicate } => vec![
                ("item", text(item.slug())),
                ("rarity", text(rarity.slug())),
                ("duplicate", Value::Int(duplicate.into())),
            ],
            GameEvent::SynergyAwakened { synergy, level } => {
                vec![("synergy", Value::Text(synergy.slug())), ("level", Value::Int(level.into()))]
            }
        }
    }

    /// The event as one JSON object: `{"event":"<name>",<props>}`.
    pub fn to_json(&self) -> String {
        let mut out = String::from("{\"event\":");
        push_json_string(&mut out, self.name());
        for (key, value) in self.props() {
            out.push(',');
            push_json_string(&mut out, key);
            out.push(':');
            match value {
                Value::Text(text) => push_json_string(&mut out, &text),
                Value::Int(int) => {
                    let _ = write!(out, "{int}");
                }
                Value::Num(num) if num.is_finite() => {
                    let _ = write!(out, "{num}");
                }
                Value::Num(_) => out.push_str("null"),
            }
        }
        out.push('}');
        out
    }
}

/// Gold as a payload value (wallets never come near `i64::MAX`).
fn gold_value(gold: u64) -> Value {
    Value::Int(i64::try_from(gold).unwrap_or(i64::MAX))
}

/// A boon's stable name: its variant in snake case (`WhettedEdge` is
/// `whetted_edge`).
pub fn boon_slug(boon: Boon) -> String {
    snake_slug(&boon)
}

/// A unit-variant enum's stable name: its variant in snake case
/// (`SnowWolf` is `snow_wolf`).
pub fn snake_slug(value: &impl std::fmt::Debug) -> String {
    let mut slug = String::new();
    for (i, c) in format!("{value:?}").chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            slug.push('_');
        }
        slug.push(c.to_ascii_lowercase());
    }
    slug
}

fn push_json_string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_carry_their_payloads() {
        let start = GameEvent::RunStart {
            hero: HeroId::Warrior,
            dragon: DragonId::default(),
            realm: RealmId::default(),
        };
        assert_eq!(
            start.to_json(),
            format!(
                r#"{{"event":"run_start","hero":"warrior","dragon":"{}","realm":"{}"}}"#,
                DragonId::default().slug(),
                RealmId::default().slug()
            )
        );
        let end = GameEvent::RunEnd {
            outcome: RunOutcome::Fallen,
            realm: RealmId::Frostfang,
            seconds: 401.6,
            level: 12,
            kills: 340,
            dragons_slain: 2,
            objectives_done: 1,
            gold: 717,
            used: RunUses { meals: 3, merchant_gold: 45, perfect_dodges: 2, grudge: GrudgeEnd::Settled },
        };
        assert_eq!(
            end.to_json(),
            r#"{"event":"run_end","outcome":"fallen","realm":"frostfang","seconds":402,"level":12,"kills":340,"dragons_slain":2,"objectives_done":1,"gold":717,"meals":3,"merchant_gold":45,"perfect_dodges":2,"grudge":"settled"}"#
        );
        let boon = GameEvent::BoonPicked { boon: Boon::WhettedEdge, level: 3 };
        assert_eq!(boon.to_json(), r#"{"event":"boon_picked","boon":"whetted_edge","level":3}"#);
        let woke = GameEvent::SynergyAwakened { synergy: Synergy::CometTrail, level: 7 };
        assert_eq!(woke.to_json(), r#"{"event":"synergy_awakened","synergy":"comet_trail","level":7}"#);
        assert_eq!(GameEvent::SessionStart.to_json(), r#"{"event":"session_start"}"#);
        let unlocked = GameEvent::AchievementUnlocked { id: AchievementId::MonsterBane };
        assert_eq!(unlocked.to_json(), r#"{"event":"achievement_unlocked","id":"monster_bane"}"#);
        let step = GameEvent::TutorialStep { lesson: Lesson::Strike, learned: true, seconds: 7.6 };
        assert_eq!(step.to_json(), r#"{"event":"tutorial_step","lesson":"strike","learned":1,"seconds":8}"#);
        let skipped = GameEvent::TutorialEnd { outcome: TutorialOutcome::Skipped, at: None, seconds: 0.0 };
        assert_eq!(
            skipped.to_json(),
            r#"{"event":"tutorial_end","outcome":"skipped","at":"none","seconds":0}"#
        );
        let left = GameEvent::TutorialEnd {
            outcome: TutorialOutcome::Left,
            at: Some(Lesson::Special),
            seconds: 20.2,
        };
        assert_eq!(
            left.to_json(),
            r#"{"event":"tutorial_end","outcome":"left","at":"special","seconds":20}"#
        );
        let found = GameEvent::GearFound { item: GearId::SwiftBoots, rarity: Rarity::Rare, duplicate: false };
        assert_eq!(
            found.to_json(),
            r#"{"event":"gear_found","item":"swift_boots","rarity":"rare","duplicate":0}"#
        );
    }

    #[test]
    fn deaths_and_the_economy_carry_their_payloads() {
        let death = GameEvent::Death {
            cause: DeathCause::Monster(MonsterKind::SnowWolf),
            realm: RealmId::Frostfang,
            seconds: 95.5,
            level: 7,
        };
        assert_eq!(
            death.to_json(),
            r#"{"event":"death","cause":"monster","by":"snow_wolf","realm":"frostfang","seconds":96,"level":7}"#
        );
        let poisoned =
            GameEvent::Death { cause: DeathCause::Poison, realm: RealmId::Sunscar, seconds: 3.0, level: 1 };
        assert_eq!(
            poisoned.to_json(),
            r#"{"event":"death","cause":"poison","by":"none","realm":"sunscar","seconds":3,"level":1}"#
        );
        let hero = GameEvent::Purchased { item: Purchase::Hero(HeroId::Duelist) };
        assert_eq!(hero.to_json(), r#"{"event":"purchase","kind":"hero","item":"duelist","price":1500}"#);
        let point = GameEvent::Purchased { item: Purchase::ForgePoint { price: 140 } };
        assert_eq!(point.to_json(), r#"{"event":"purchase","kind":"forge","item":"point","price":140}"#);
        let revive = GameEvent::ReviveUsed { price: 200 };
        assert_eq!(revive.to_json(), r#"{"event":"revive_used","price":200}"#);
    }

    #[test]
    fn every_monster_and_boss_has_a_snake_case_name() {
        let names: Vec<String> = MonsterKind::ALL
            .iter()
            .map(|kind| DeathCause::Monster(*kind).by())
            .chain(BossKind::ALL.iter().map(|kind| DeathCause::Boss(*kind).by()))
            .collect();
        for name in &names {
            assert!(name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), "{name}");
        }
        assert_eq!(DeathCause::Monster(MonsterKind::DuneScorpion).by(), "dune_scorpion");
    }

    #[test]
    fn boon_slugs_are_unique_snake_case() {
        let mut slugs: Vec<String> = Boon::ALL.into_iter().map(boon_slug).collect();
        for slug in &slugs {
            assert!(slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), "{slug}");
            assert!(!slug.starts_with('_') && !slug.ends_with('_'), "{slug}");
        }
        let total = slugs.len();
        slugs.sort();
        slugs.dedup();
        assert_eq!(slugs.len(), total);
    }

    #[test]
    fn json_strings_are_escaped() {
        let mut out = String::new();
        push_json_string(&mut out, "a\"b\\c\nd");
        assert_eq!(out, r#""a\"b\\c\u000ad""#);
    }

    #[test]
    fn a_negative_or_odd_duration_never_breaks_the_payload() {
        let end = GameEvent::RunEnd {
            outcome: RunOutcome::Victory,
            realm: RealmId::Emberwood,
            seconds: -3.0,
            level: 1,
            kills: 0,
            dragons_slain: 3,
            objectives_done: 0,
            gold: 0,
            used: RunUses::default(),
        };
        assert!(end.to_json().contains(r#""seconds":0"#));
        let end = GameEvent::RunEnd {
            outcome: RunOutcome::Victory,
            realm: RealmId::Emberwood,
            seconds: f32::NAN,
            level: 1,
            kills: 0,
            dragons_slain: 3,
            objectives_done: 0,
            gold: 0,
            used: RunUses::default(),
        };
        assert!(end.to_json().contains(r#""seconds":0"#));
    }
}
