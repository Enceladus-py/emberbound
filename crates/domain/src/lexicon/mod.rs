//! Player-facing language: every name and line of text the game shows, in
//! each language it speaks, plus the language-aware casing the UI needs to
//! draw it.
//!
//! Text is looked up by a typed [`Key`], so a name is changed in one place
//! ([`table`]) and a missing translation does not compile. Entries are
//! written in natural case; the UI capitalises them with [`upper`] because
//! the pixel font only has capitals.
//!
//! Proper nouns (the game, the hero's order, the companion, the elder
//! dragons) read the same in every language; everything else is translated.
//! Lines with blanks use numbered placeholders (`{0}`, `{1}`), so a
//! language can put them in its own order; fill them with [`fill`].
//!
//! Gold is never named in words: a line shows an amount of it with the
//! coin, [`COIN`] (`¤`), right before the number (`¤{0}`, `+¤{0}`). The
//! pixel font draws it as a coin and the UI paints it gold.

mod calendar;
mod guide;
mod hunt;
mod ranking;
mod scrolls;
mod table;
mod undercity;
mod weather;
mod wishes;

pub use ranking::{RANK_ANIMALS, RANK_TRAITS, rank_name};

/// The gold coin, written before an amount of gold. The pixel font draws it
/// as a coin (`emberbound_pixelart::COIN` is the same character).
pub const COIN: char = '¤';

use std::fmt::Display;

use crate::achievements::{Achievement, AchievementId, Figure};
use crate::bestiary::{BossKind, Foe, MonsterKind};
use crate::boons::{Aspect, Boon, Change, Effect, Rarity, Stat};
use crate::calendar::Year;
use crate::companion::{BondPerk, Breath, GrowthStage as Stage};
use crate::forge::{ForgeNode, ForgeUpgrade};
use crate::game_account::Service;
use crate::gear::{self, GearId, Slot};
use crate::grudge::GrudgeName;
use crate::guide::{STORY_PAGES, Topic};
use crate::hub::NpcId;
use crate::hunt::{Challenge, Meal, Mix};
use crate::missions::Deed;
use crate::objective::{EliteTrait, ObjectiveKind};
use crate::potions::PotionId;
use crate::profile::{Bus, DragonId, GraphicsQuality, HeroId, HudSize, RealmId, StickSize, TextSize};
use crate::roster::{Signature, WeaponId};
use crate::scrolls::ScrollId;
use crate::synergy::Synergy;
use crate::tutorial::TutorialLine;
use crate::weather::WeatherKind;
use crate::wishes::Wish;

/// A language the game's text can be shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lang {
    #[default]
    En,
    Tr,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Tr];

    /// The short tag this language is saved under, read back by
    /// [`Lang::from_tag`].
    pub fn tag(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Tr => "tr",
        }
    }

    /// The language a locale tag names, such as `tr`, `tr-TR` (browsers) or
    /// `tr_TR.UTF-8` (POSIX). `None` for languages the game doesn't speak.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        let primary = tag.trim().split(['-', '_', '.', '@']).next()?;
        match primary.to_ascii_lowercase().as_str() {
            "en" => Some(Lang::En),
            "tr" => Some(Lang::Tr),
            _ => None,
        }
    }
}

/// One piece of player-facing text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    // Proper nouns: the same in every language.
    GameName,
    /// The hero.
    HeroName,
    /// The hero's order, "those of the flame".
    HeroOrder,
    CompanionName,
    DragonName(BossKind),
    /// A hero of the roster ([`Key::HeroName`] for the Warrior).
    Hero(HeroId),

    // Names with a meaning, translated.
    DragonEpithet(BossKind),
    /// What the hero is, e.g. "the sword knight".
    HeroEpithet(HeroId),
    Weapon(WeaponId),
    Signature(Signature),
    /// What the signature move does.
    SignatureBlurb(Signature),
    Monster(MonsterKind),
    GrowthStage(Stage),
    Rarity(Rarity),
    Aspect(Aspect),
    BoonTitle(Boon),
    BoonDescription(Boon),
    /// The price of a cursed boon; only valid when [`Boon::is_cursed`].
    BoonCurse(Boon),
    /// An item of gear's name.
    GearName(GearId),
    /// What an item of gear does.
    GearBlurb(GearId),
    /// Where an item of gear is worn.
    GearSlot(Slot),
    /// A potion's name (#421).
    PotionName(PotionId),
    /// What a potion does.
    PotionBlurb(PotionId),
    /// The Potions screen's title, and the buttons to it.
    MenuPotions,
    /// How many of a potion the satchel holds: `{0}`.
    PotionsHeld,
    /// A potion's button: buy one for `{0}` gold.
    PotionBuyFor,
    /// A potion's button: the satchel holds the most of it.
    PotionsFull,
    /// Over the belt's slots.
    PotionBelt,
    /// How to fill the belt.
    PotionBeltHint,
    /// An empty belt slot.
    PotionSlotEmpty,
    /// The hero screen's button to the Potions screen: `{0}` of `{1}` belt slots filled.
    PotionBeltCount,
    /// How rare an item of gear is.
    GearRarity(gear::Rarity),
    /// A stat an effect changes, as a noun ("attack damage").
    StatName(Stat),
    /// A change by a share: `{0}` the sign, `{1}` the percent, `{2}` the
    /// stat ([`effect_line`]).
    EffectPercent,
    /// A change by an amount: `{0}` the sign, `{1}` the amount, `{2}` the stat.
    EffectAmount,
    /// A stat set outright: `{0}` the stat, `{1}` the value.
    EffectSet,
    /// What wearing or taking off an item does to a stat: `{0}` the stat,
    /// `{1}` now, `{2}` after.
    StatChange,

    // The equipment screen (#140).
    /// The equipment screen, on the main menu and over its screen.
    MenuEquipment,
    /// `{0}` items found, `{1}` items in all.
    GearFoundOf,
    /// A slot with nothing worn in it.
    SlotEmpty,
    /// An item not found yet, in place of its name.
    GearUnknown,
    /// What a tile of an item not found yet says.
    GearNotFound,
    /// On an item that is worn.
    GearWorn,
    /// The button that wears the item on show.
    GearEquip,
    /// The button that takes it off.
    GearUnequip,
    /// `{0}` the rarity, `{1}` the slot.
    GearKind,

    // Main menu.
    /// `{0}` the hero, `{1}` her order, `{2}` the companion.
    Tagline,
    MenuPlay,
    MenuSettings,
    MenuHeroes,
    /// `{0}`: gold in the wallet.
    GoldAmount,
    /// How to work a menu with keys (touch players just tap).
    MenuKeys,
    ActionMove,
    ActionSword,
    ActionDash,
    ActionBoons,
    KeysMove,
    KeysSword,
    KeysDash,
    KeysBoons,
    TouchMove,
    TouchMoveLeftHanded,
    TouchSword,
    TouchSwordLeftHanded,
    TouchDash,
    TouchBoons,

    // Hero selection.
    /// Starts the run with the loadout picked.
    BeginRun,
    StatHealth,
    StatSpeed,
    StatAttack,
    SignatureMove,
    ComingSoon,
    Selected,
    /// `{0}`: the price in gold.
    UnlockFor,
    /// The hint under a carousel for touch players.
    SwipeHint,

    // Dragon selection.
    MenuDragons,
    /// Goes on to the next step of picking a loadout.
    NextStep,
    /// Leaves a screen opened in the camp, its choice made (#424).
    ReadyStep,
    BreathLabel,
    BondLabel,
    /// A dragon friend's name.
    Companion(DragonId),
    CompanionEpithet(DragonId),
    BreathBlurb(Breath),
    BondBlurb(BondPerk),

    // Realm selection.
    MenuRealms,
    /// Over the name of the elder dragon that rules a realm.
    ElderLabel,
    /// A realm's name.
    Realm(RealmId),
    /// What a realm looks like.
    RealmBlurb(RealmId),
    /// The elder dragon that rules a realm.
    RealmElder(RealmId),
    /// A locked realm's card: `{0}` of `{1}` objectives done in the realm
    /// `{2}` that opens it.
    RealmLocked,

    // Ember Trials, on the realm screen.
    /// No trial picked: a plain run.
    TrialOff,
    /// Ember Trial `{0}` picked.
    TrialLevel,
    /// What it changes: bosses' health up `{0}` percent, the pay `{1}`.
    TrialHint,
    /// The trial under the run's clock.
    HudTrial,
    /// The end screens' row for it.
    StatTrial,
    /// The realm on show has no trial open yet: clear it first.
    TrialLocked,

    // The daily missions.
    /// The daily missions: on the camp's board and the main menu.
    MenuDaily,
    /// Once all are done: the next come in `{0}` hours and `{1}` minutes.
    DailyNextIn,
    /// When one was done yesterday and none yet today: `{0}` days in a row
    /// so far.
    DailyKeepStreak,
    /// `{0}` of the day's `{1}` missions done.
    DailyTally,
    /// Under the missions on the camp's board: how they are done.
    DailyHint,
    /// What a daily mission asks for: `{0}` how much, `{1}` its realm, hero,
    /// weapon, dragon or foe.
    Mission(Deed),
    /// To bring down the boss `{1}` once.
    MissionBoss,
    /// How far a mission has got: `{0}` of `{1}`.
    MissionProgress,
    /// On the end screen: the run finished a daily mission, or `{0}` of them.
    MissionDone,
    MissionsDone,
    /// On the end screen, under the missions done: `{0}` Dragon Scales earned.
    ScalesEarned,
    /// The end screen's button that shares the run's result.
    ShareButton,
    /// The share button once the result is on the clipboard, to paste.
    ShareCopied,
    /// The share button when the device could take the result nowhere.
    ShareFailed,
    /// The shared result's first line: `{0}` its realm.
    ShareRun,
    /// `{0}` the time the realm was cleared in.
    ShareCleared,
    /// `{0}` the time the hero fell at.
    ShareFell,
    /// `{0}` monsters slain, `{1}` of `{2}` bosses.
    ShareTally,

    // The day's ranking.
    /// The screen's title, and the button that leads there.
    Ranking,
    /// On the camp's board, under the missions: another press opens it.
    RankingBoard,
    /// How a run gets into it.
    RankingHint,
    /// Over the player's best run of the day, and in its place before one.
    RankingBest,
    RankingNone,
    /// How its points came about: foes, bosses and objectives, and what Forge
    /// and gear
    /// took off.
    RankingKills,
    RankingBosses,
    RankingObjectives,
    RankingLight,
    /// A run's points, `{0}`: on the end screen and under the reckoning.
    RankingPoints,
    /// On the end screen: the run is the player's best of the day.
    RankingNewBest,
    /// There too, for who joined: their place `{0}` of `{1}`, and one that
    /// would be paid `{2}` gold the day after.
    RankingPlace,
    RankingPlacePays,
    /// Between the first ten and a player behind them: `{0}` more points would
    /// bring them in.
    RankingToTen,
    /// Before the name of who was first the day before.
    RankingChampion,
    /// The place `{0}` of `{1}` the player came in the day before.
    RankingYesterday,
    /// A prize of `{0}` gold waits: on the simple main menu's card.
    PrizeWaits,
    /// The card of a prize: its title, the place `{0}` of `{1}` it is for, the
    /// first place among `{0}` players and a player alone; what the crown is;
    /// and the button that takes `{0}` gold.
    PrizeTitle,
    PrizePlace,
    PrizeFirst,
    PrizeAlone,
    PrizeCrown,
    PrizeTake,
    /// Who is in it: players with `{0}` realms open; and how many are.
    RankingLeague,
    RankingPlayers,
    /// While the server is asked, when it can't be reached, and when nobody
    /// is in yet.
    RankingAsking,
    RankingUnreachable,
    RankingEmpty,
    /// The button to join, and what joining does, under the name `{0}`.
    RankingJoin,
    RankingJoinHint,
    /// What joining sends and what becomes of it; the player's name.
    RankingJoinText,
    RankingConsent,
    RankingConsentYes,
    RankingConsentNo,
    /// For who joined: their name `{0}`, the button for another, the one to
    /// leave.
    RankingJoined,
    RankingRename,
    RankingLeave,

    // The Shop: looks bought with Scales.
    /// The main menu's button for the Shop, and the Shop's title.
    MenuShop,
    /// `{0}` Dragon Scales held.
    ScalesAmount,
    /// A dye's name.
    DyeName(crate::looks::Dye),
    /// The look of a hero who wears no dye.
    ShopOwnColours,
    /// A skin's name.
    SkinName(crate::looks::Skin),
    /// The outfit of a hero who wears no skin.
    ShopOwnLook,
    /// Under the hero in the Shop: dye `{0}` is tried on.
    ShopTryingOn,
    /// The Skins screen's title, and the Shop's button to it.
    MenuSkins,
    /// How many skins a hero has: `{0}` owned of `{1}`.
    SkinsOwned,
    /// How rare a skin is.
    SkinTierName(crate::looks::SkinTier),
    /// Under the preview of a skin not owned yet: press its card again to
    /// buy it.
    SkinsPressAgain,
    /// A look worn by a hero who isn't picked: pressing picks them.
    SkinsPlayAs,
    /// A look worn by a hero not unlocked yet.
    SkinsHeroLocked,
    /// Over the dyes: the looks of hero `{0}`.
    ShopLooksFor,
    /// A dye's button: buy it for `{0}` Scales.
    ShopBuyFor,
    /// A dye's button: `{0}` Scales short of it.
    ShopNeedScales,
    /// A dye's button: wear it.
    ShopWear,
    /// A dye's button: it is worn.
    ShopWorn,
    /// How Scales are earned.
    ShopEarnHint,
    /// How many copies of an item are owned: `{0}` (#422).
    GearCount,
    /// The Sell button: a copy sells for `{0}` gold.
    GearSell,
    /// The Sell button after one press on an Epic or Legendary item.
    GearSellConfirm,
    /// Sells every Common copy but one of each item.
    GearSellCommons,

    // Records.
    /// Records, on the main menu and over its screen.
    MenuRecords,
    StatRuns,
    StatVictories,
    StatGoldEarned,
    StatTimePlayed,
    /// The longest run of days in a row with a daily mission done.
    StatDailyStreak,
    /// Where the best run goes, before the first run ends.
    NoRunsYet,
    /// The Records screen's tab of lifetime totals.
    TabStats,

    // The storyteller's scrolls (#548).
    /// Over the scroll screen.
    MenuScrolls,
    ScrollTitle(ScrollId),
    ScrollText(ScrollId),
    /// A scroll not found yet, in the list.
    ScrollMissing,
    /// Under a realm with no scroll found yet: how to find some.
    ScrollsNone,
    /// `{0}` scrolls found of `{1}`.
    ScrollsFound,
    /// Over the hero when a scroll is gathered: `{0}` its title.
    ScrollPicked,
    /// The word over the hero for a perfect dodge (#555).
    PerfectDodge,
    /// Rises where a dragon duet bursts.
    DuetStruck,
    /// Over the hero when every scroll of the realm is found already: the
    /// copy sells for `{0}`.
    ScrollSpare,
    /// The end screens' line: `{0}` scrolls found this run.
    ScrollsThisRun,

    // The undercity (#549).
    /// Over the undercity's halls.
    MenuUndercity,
    /// What a foe's plaque says.
    FoeLore(Foe),
    /// `{0}` foes of the hall's `{1}` beaten.
    HallBeaten,
    /// How many of a foe were slain: `{0}`.
    FoeSlain,
    /// A foe not beaten yet: its name, and its plaque.
    FoeUnknown,
    FoeUnknownBlurb,
    /// On the shut gate of a realm's hall: `{0}` is the realm.
    HallShut,
    /// How to get about down there.
    HallHintKeys,
    HallHintTouch,

    // Achievements.
    /// Achievements, as the Records screen's tab and over its list.
    MenuAchievements,
    /// An achievement's name.
    AchievementName(AchievementId),
    /// What unlocks an achievement: `{0}` the number, minutes or realm its
    /// condition names, where it says one.
    AchievementBlurb(AchievementId),
    /// `{0}` unlocked of `{1}`.
    AchievementsUnlocked,
    /// Over a toast's name, when one unlocks.
    AchievementUnlocked,
    /// A hidden achievement's name until it unlocks.
    AchievementSecret,
    /// A hidden achievement's description until it unlocks.
    AchievementSecretBlurb,
    /// `{0}`: the gold it pays.
    AchievementReward,
    /// A counter's progress: `{0}` of `{1}`.
    AchievementProgress,
    /// On the end screens, over the achievements unlocked in the run.
    AchievementsThisRun,
    /// An achievement's item of gear: `{0}` the item.
    AchievementGearReward,
    /// The phone's game service (#143), by its own name.
    ServiceName(Service),
    /// On the achievements screen: link the game to the player's account there,
    /// and once linked, see them there.
    LinkTo(Service),
    ShowIn(Service),
    /// How that account stands, in Settings and on the button meanwhile.
    AccountLinked,
    AccountNotLinked,
    AccountLinking,
    AccountFailed,
    /// On the end screens, over the items of gear the run found.
    GearFound,
    /// An item found again: `{0}` the item, `{1}` the gold it became.
    GearDuplicate,

    // The Forge.
    /// The Forge, on the main menu and over its screen.
    MenuForge,
    /// Someone in the Hearth camp (#424): their name.
    NpcName(NpcId),
    /// A part of the camp (#649), on its signpost and as the hero walks in.
    PlaceName(crate::hub::PlaceId),
    /// The flight over the ember vale (#650): the name of the place a dragon
    /// flies over, and what is its own there.
    AreaName(DragonId),
    AreaTwist(DragonId),
    /// `{0}` points so far, `{1}` seconds left.
    FlightScore,
    /// `{0}` embers caught in a row.
    FlightChain,
    /// `{0}`: the points the dragon's next heart needs.
    FlightNext,
    /// Every heart a flight gives is won.
    FlightAll,
    /// What a flight came to: `{0}` points, `{1}` the most so far.
    FlightResult,
    /// Hearts won: `{0}` the dragon, `{1}` how many, `{2}` how many percent
    /// stronger its breath is for them.
    FlightWon,
    /// `{0}`: the gold a flight pays.
    FlightPaid,
    /// `{0}` flights in a row, `{1}` the percent more gold for it.
    FlightStreak,
    /// `{0}` hours and `{1}` minutes until the next flight.
    FlightRests,
    /// Under the Talk button at the bowl: off to the vale.
    FlightGo,
    /// How to fly.
    FlightHintKeys,
    FlightHintTouch,
    /// One of their greetings, `0` to `MAX_GREETINGS - 1`.
    NpcGreeting(NpcId, u8),
    /// The camp's Talk button.
    HubTalk,
    /// The Talk button once greeted: open their screen.
    HubOpen,
    /// How to walk and talk in the camp, on a keyboard and by touch.
    HubHintKeys,
    HubHintTouch,
    /// The camp's button that starts a run with the last loadout (#710), and
    /// the same with its key.
    SetOutAgain,
    SetOutAgainKey,
    /// The end screens' way to the camp.
    ToCamp,
    /// The credits, written in the stars at the camp's cliff (#447): who made
    /// the game, then the thanks under it. Whom they go to is drawn beside them
    /// (`emberbound_pixelart::thanks_name`).
    CreditsAuthor,
    CreditsThanks,
    /// The setting that brings back the old grid menu.
    SettingSimpleMenu,
    /// The old Forge's upgrades' names (#64).
    ForgeUpgrade(ForgeUpgrade),
    /// A Forge tree node's name (#423).
    ForgeNodeName(ForgeNode),
    /// A build's tab: build `{0}`.
    ForgeBuildTab,
    /// Takes the picked node: `{0}` the points it takes.
    ForgeTake,
    /// Gives an owned node back for its points: `{0}` of them.
    ForgeGiveBack,
    /// An owned node other nodes hang on: it stays.
    ForgeHeld,
    /// The free start node, always owned.
    ForgeOwned,
    /// A node that takes more points than are free: `{0}`.
    ForgeNeeds,
    /// The points left to the build: `{0}` of `{1}`.
    ForgePoints,
    /// Buys the next point, for `{0}` gold.
    ForgeBuyPoint,
    /// Every one of the `{0}` points is bought.
    ForgeAllPoints,
    /// A node not linked to an owned one yet.
    ForgeNotLinked,
    /// A node's gold share: `{0}` percent more gold from runs.
    ForgeGoldShare,
    /// The button that empties the build.
    ForgeReset,
    /// The reset button after one tap: tap again to empty the build.
    ForgeResetConfirm,
    /// Once, after an old save's Forge was settled: `{0}` gold came back.
    ForgeRefunded,
    /// A branch's name, with how many of its nodes are owned (`{0}` of `{1}`).
    ForgeBranch(crate::forge::Branch),
    /// How to move the tree.
    ForgeHint,
    /// The free centre node's line.
    ForgeStartLine,

    // The end screens' gold.
    /// Over the run's payout: `{0}` the gold in all.
    GoldEarned,
    /// The parts of a run's payout.
    PayKills,
    PayMinutes,
    PayDragons,
    PayObjectives,
    PayClear,
    PayGrudge,
    /// The shares the Forge and an Ember Trial pay on top.
    PayShare,
    /// What the run spent at the goblin merchant.
    PaySpent,

    // The wandering goblin merchant (#558).
    /// What they say as they come, `0` to `GREETINGS - 1`.
    MerchantGreeting(u8),
    /// To a hero short of gold, and once their ware is sold.
    MerchantRefusal,
    MerchantThanks,
    /// Over the hero: what was bought.
    WareHeal,
    WareReroll,

    // The death screen's revive offer.
    ReviveHeadline,
    /// `{0}`: the price in gold.
    ReviveOffer,
    /// The revive button: `{0}` the price in gold.
    ReviveFor,
    GiveUp,
    /// `{0}`: the gold in the wallet.
    WalletHolds,

    // In-run HUD.
    /// `{0}` current, `{1}` max health.
    HudHealth,
    /// `{0}`: level.
    HudLevel,
    /// `{0}`: kills.
    HudKills,
    /// `{0}` slain, `{1}` total.
    HudDragons,
    /// `{0}` slain, once the realm is cleared and the encore goes on.
    HudDragonsCleared,
    HintKeyboard,
    HintTouch,
    HintTouchLeftHanded,
    /// `{0}`: the next dragon's epithet.
    LureStirs,
    /// `{0}`: the dragon's epithet.
    BossEnraged,
    /// Under a hydra's boss bar: `{0}` heads standing, `{1}` necks.
    HudHeads,
    /// Under a hydra's boss bar once no head stands: its body is open.
    HudBodyOpen,
    /// Over the run's objectives.
    ObjectivesTitle,
    // --- Run objectives (side quests): sixteen kinds, each drawn under one
    // of a few titles. ---
    /// One of a kind's titles (`0..kind.titles()`), with its numbers. Every
    /// title of a kind fills the same blanks: Relic none; Elite `{0}` the
    /// elite's name ([`Key::EliteName`]); Hunter `{0}` the monster, `{1}`
    /// slain so far, `{2}` asked for; Shrine, Untouched `{0}` seconds so
    /// far, `{1}` asked for; Beacons, Keen, Embers `{0}` so far, `{1}` asked
    /// for; Homecoming `{0}` the stage ([`Key::HomecomingFind`] or
    /// [`Key::HomecomingCarry`]); Frenzy `{0}` the chain so far, `{1}` asked
    /// for, `{2}` the longest gap in seconds; Reckoning `{0}` minutes;
    /// Ascent `{0}` the level, `{1}` minutes; Cull `{0}` slain in the ring
    /// so far, `{1}` asked for; Sprint `{0}` minutes; Purge `{0}` the
    /// monster, `{1}` slain so far, `{2}` asked for, `{3}` minutes; Wander
    /// `{0}` tiles covered so far, `{1}` asked for.
    ObjectiveTitle(ObjectiveKind, u8),
    /// A Homecoming's stage while the ember still lies where it was placed.
    HomecomingFind,
    /// A Homecoming's stage once the ember is carried.
    HomecomingCarry,
    /// An elite's trait, as a word before its kind.
    EliteTrait(EliteTrait),
    /// `{0}` its trait, `{1}` its kind.
    EliteName,
    /// The name a grudge elite bears (#559).
    GrudgeName(GrudgeName),
    /// `{0}` its name, `{1}` its kind.
    GrudgeTitle,

    // Boon choice.
    LevelUp,
    /// The boon screen's headline for a boss chest's offer.
    ChestOffer,
    /// The ribbon on a weapon evolution's card, in place of its rarity.
    Evolution,
    /// `{0}`: level.
    ChooseBoon,
    /// A later, bigger pick: `{0}` the level, `{1}` how often it counts.
    ChooseBoonDoses,
    /// The boon screen's button that trades the offer for a fresh one:
    /// `{0}` rerolls left this run.
    RerollBoons,
    /// The boon screen's button that arms a banish: `{0}` banishes left
    /// this run.
    BanishBoons,
    /// The banish button once armed: the next card tapped is struck.
    BanishPick,
    OncePerRun,
    New,
    /// `{0}`: the most stacks.
    NewUpTo,
    /// `{0}`: stacks owned.
    Owned,
    /// `{0}` owned, `{1}` most.
    OwnedOf,
    /// `{0}`: the curse's price.
    Curse,
    /// The keyboard key that picks card `0..3`.
    CardHotkey(u8),

    // Pause.
    Paused,
    ResumeKeys,
    ResumeTouch,
    /// The pause screen's button back into the fight.
    Resume,
    /// The pause screen's button to trade one objective for another (#708),
    /// also the banner once a boss's fall allows it, and that banner's line.
    SwapObjective,
    SwapObjectiveHint,
    /// The heading over the objectives to choose from.
    SwapPick,
    /// The banner over the one that came instead.
    ObjectiveSwapped,
    /// The pause screen's button out of the run, to its end screen.
    LeaveRun,
    /// The large map: its title, and how to close it.
    MapTitle,
    MapCloseKeys,
    MapCloseTouch,
    /// How far something is: `{0}` metres (one a tile).
    Paces,
    /// The same button once pressed: a second press leaves.
    LeaveConfirm,

    // End screens.
    GameOverHeadline,
    /// `{0}`: the hero's name.
    GameOverVerdict,
    VictoryVerdict,
    PlayAgain,
    MainMenu,
    NewBest,
    /// `{0}`/`{1}` dragons, `{2}` level, `{3}` kills, `{4}` time.
    BestRun,
    StatTime,
    StatLevel,
    StatMonsters,
    StatDragons,
    /// `{0}`: the run's seed, for bug reports and replays.
    RunSeed,

    // Announcements.
    /// `{0}`: the dragon's epithet.
    DragonDescends,
    /// `{0}`: a brute boss's epithet, as it arrives on foot.
    BruteStomps,
    /// `{0}`: a summoner boss's (or the Hydra's) epithet, as it rises
    /// from the bog.
    SummonerRises,
    /// `{0}`: Buzkar's Frost shaman's epithet, as it arrives.
    ShamanAppears,
    /// `{0}`: the epithet of an elder met in Yarpak Woods, as it arrives in
    /// its true form in its home realm (Buzhan in Buzkar).
    TrueFormReturns,
    /// A dragon's blizzard begins.
    BlizzardCloses,
    /// `{0}`: the dragon's name, as its blizzard begins.
    BlizzardSweeps,
    /// `{0}`: the dragon's name.
    DragonEnrages,
    /// `{0}`: the boss that calls the weather down (#617).
    BossCallsWeather,
    /// `{0}`: the dragon's epithet.
    DragonDefiant,
    /// `{0}`: the companion's name.
    CompanionGrows,
    /// `{0}` growth stage, `{1}` bolts per volley: what the dragon with this
    /// breath breathes from now on.
    CompanionVolley(Breath),
    Rekindled,
    /// `{0}`: the boon's title.
    BoonBurnsAway,
    /// `{0}`: the dragon friend's name.
    CompanionRevives,
    /// Over the elite's name when it comes.
    EliteArrives,
    /// Over the grudge elite's name when it comes (#559).
    GrudgeArrives,
    /// When it is beaten, over [`Key::GrudgeFalls`].
    GrudgeSettled,
    /// `{0}` its name, `{1}` the gold it pays.
    GrudgeFalls,
    /// Over the line of the objective just done.
    ObjectiveDone,
    /// Over the line of an objective whose time ran out.
    ObjectiveFailed,
    /// When that one finished them all.
    AllObjectivesDone,
    /// Banner subtitle: finishing every objective grants a boon pick.
    ChestFound,
    /// On the end screens: `{0}` objectives done of `{1}`.
    ObjectivesTally,
    /// On the end screens, beside an objective done in the run.
    ObjectiveMet,
    /// On the end screens, beside an objective left open.
    ObjectiveMissed,

    // Settings.
    SettingsTitle,
    SettingLanguage,
    /// A language, by its own name.
    LanguageName(Lang),
    SettingScreenShake,
    SettingHaptics,
    SettingStickSize,
    StickSize(StickSize),
    SettingLeftHanded,
    SettingShowFps,
    /// The graphics quality row (#70).
    SettingGraphics,
    /// A graphics quality: Low or High.
    GraphicsQuality(GraphicsQuality),
    /// A setting the game picked by itself, `{0}` the value.
    AutoPicked,
    /// Sharing play stats (#71), off until turned on.
    SettingAnalytics,
    /// What sharing play stats sends, under the settings rows.
    AnalyticsNote,
    AnalyticsConsent,
    /// Over the screen while a run cut short is made ready to go on with.
    BackToRun,
    /// The question about play stats, asked once in the camp, and its answers.
    ShareStatsTitle,
    ShareStatsText,
    ShareStatsConsent,
    ShareStatsYes,
    ShareStatsNo,
    SettingMasterVolume,
    SettingVolume(Bus),
    SettingMute,
    /// `{0}`: a share in percent.
    Percent,
    On,
    Off,
    PrivacyPolicy,
    /// Has the server delete what the player sent (`Profile::take_back_data`).
    DeleteData,
    DeleteDataConfirm,
    DeleteDataAsking,
    DeleteDataWaits,
    DeleteDataDone,
    /// The settings' way to write to who made the game.
    Contact,
    /// The notices of the open-source software in the game.
    Licences,
    /// The settings' tabs.
    TabGame,
    TabDisplay,
    TabSound,
    TabControls,
    TabAbout,
    ResetProgress,
    ResetConfirm,
    ProgressErased,
    HowToPlay,
    /// Plays the first-run tutorial in the next run.
    SettingTutorial,

    // The newcomers' guide to the camp (`crate::guide`).
    /// The camp's button that opens the guide.
    GuideOpen,
    /// The guide's page that tells the opening story again.
    GuideStory,
    GuideNext,
    GuideSkip,
    /// Closes the story's last line and an introduction.
    GuideDone,
    /// `{0}`: the story's line, `{1}`: how many there are.
    GuidePage,
    /// A page not open yet; `{0}`: runs still to play.
    GuideLater,
    /// A line of the opening story, spoken by `crate::guide::STORY`.
    StoryText(u8),
    /// What someone in camp says the first time they are talked to.
    NpcIntroduction(NpcId),
    GuideTitle(Topic),
    GuideText(Topic),

    Back,
    /// `{0}`: frames per second.
    FpsCounter,

    // First-run tutorial.
    /// `{0}`: the dragon friend's name.
    TutorialHatched,
    /// `{0}`: the dragon friend's name.
    TutorialOffer,
    TutorialShowMe,
    TutorialSkip,
    /// How keyboard players skip it mid-fight.
    TutorialSkipKeys,
    /// What the dragon friend says in the fight (see [`TutorialLine`]).
    Tutorial(TutorialLine),

    // Kumsar's bosses (#193).
    /// `{0}`: the Tomb guardian's epithet, as it arrives.
    GuardianWakes,
    /// `{0}`: the Sand serpent's epithet, as it arrives.
    SerpentSurfaces,

    // Kulzar's bosses (#195).
    /// `{0}`: the Imp lord's epithet, as it arrives.
    PortalsTear,
    /// `{0}`: the Ash wraith queen's epithet, as it arrives.
    WraithDrifts,
    /// `{0}`: Kulhan's epithet in his true form, as he arrives in Kulzar.
    AshLordReturns,
    /// The elders' rematch begins: several of them at once.
    EldersReturn,
    /// The realm's whole boss chain has fallen (#358).
    RealmCleared,
    /// The run goes on after the clear: the bosses come back in pairs.
    EncoreBegins,
    /// A boss comes through the broken gate: `{0}` its epithet, `{1}` its
    /// home realm.
    GuestArrives,
    /// Over the names of two that come together.
    GuestsArrive,
    // The hunt (#567).
    /// What the dragon's breath becomes by a meal, and what that does.
    MealName(Meal),
    MealPower(Meal),
    /// What two meals held together make, and what that does.
    MixName(Mix),
    MixPower(Mix),
    /// The next pair of lairs opens after a boss (#610).
    LairsOpen,
    LairsOpenHint,
    /// The dragon ate at one lair, and the other shuts.
    LairShuts,
    LairShutsHint,
    /// What a lair asks of the hero, in a word or two.
    LairAsks(Challenge),
    /// The banner as a lair wakes, and how to win it: `{0}` the seconds its
    /// ground is held for.
    LairCalls(Challenge),
    LairHow(Challenge),
    /// Over a lair whose ground the hero holds: `{0}` the seconds left.
    LairHoldLeft,
    /// New objectives after a boss (#603).
    NewObjectives,
    NewObjectivesHint,
    /// Weather rolls in (#608), and what to do about it.
    WeatherName(WeatherKind),
    WeatherHint(WeatherKind),
    /// The wishing tree (#615): what the banner says as it is found, what each
    /// of its bargains is called, gives and takes, and that one is over.
    WishTree,
    WishTreeHint,
    /// Under a loose ribbon's words: how to tie it.
    WishStand,
    WishOver,
    WishName(Wish),
    WishGift(Wish),
    WishPrice(Wish),
    /// The wild herd (#633) is coming.
    Herd,
    HerdHint,
    /// The balbal (#627): found, the shade as it rises (`{0}` the kut it
    /// holds) and as it falls.
    Balbal,
    BalbalHint,
    ShadeRises,
    ShadeHolds,
    ShadeBeaten,
    /// The animal's year a run passes in (#624), and what it brings.
    YearName(Year),
    YearOmen(Year),
    /// A tide of one kind rises (#602).
    TideRises,
    /// `{0}` the kind.
    TideOf,
    /// The first pair opens, early in a run, and what they are for.
    LairsWake,
    LairsWakeHint,
    /// The first ride of a run (#591), and how it goes: `{0}` the dragon.
    RideBegins,
    RideHint,
    /// The dragon has eaten: `{0}` its name, `{1}` what its breath does now.
    DragonAte,
    /// A lair on the large map: `{0}` whose it is, `{1}` what it asks, `{2}`
    /// what its morsel makes of the breath.
    LairLine,
    /// Over a morsel the hero stands near: `{0}` the power it puts out.
    MorselReplaces,
    /// A dragon's lava floor begins.
    LavaFloorRises,
    /// `{0}`: the dragon's name, as its lava floor begins.
    LavaFloorFlows,
    /// The boss bar while several bosses stand: `{0}` the name of the one it
    /// shows, `{1}` how many more stand.
    HudMoreBosses,

    // HUD size (#66).
    /// The HUD size row on the Settings screen.
    SettingHudSize,
    SettingTextSize,
    TextSize(TextSize),
    /// A HUD size: Small, Medium or Large.
    HudSize(HudSize),
    // Run variety: synergies.
    /// A synergy's name.
    SynergyName(Synergy),
    /// What a synergy does, in one line.
    SynergyBlurb(Synergy),
    /// The banner's title when a synergy awakens: `{0}` its name.
    SynergyAwakens,
    /// On a kut's card: `{0}` the synergy taking it would awaken.
    SynergyCompletes,
    /// On a kut's card: `{0}` a synergy it brings closer, `{1}` how many
    /// kuts it would then still lack.
    SynergyCloser,
    /// On the pause screen: `{0}` the synergies awake, listed.
    SynergiesAwake,
}

impl Key {
    /// The key that says this for the player's hand: a line that names a
    /// thumb or a side of the screen has a twin for left-handed controls,
    /// which mirror the pad. Every other line is the same for both.
    pub fn for_hand(self, left_handed: bool) -> Key {
        if !left_handed {
            return self;
        }
        match self {
            Key::TouchMove => Key::TouchMoveLeftHanded,
            Key::TouchSword => Key::TouchSwordLeftHanded,
            Key::HintTouch => Key::HintTouchLeftHanded,
            Key::Tutorial(TutorialLine::MoveTouch) => Key::Tutorial(TutorialLine::MoveTouchLeftHanded),
            Key::Tutorial(TutorialLine::StrikeTouch) => Key::Tutorial(TutorialLine::StrikeTouchLeftHanded),
            other => other,
        }
    }

    /// Every key the game uses, for checks over the whole lexicon.
    pub fn all() -> Vec<Key> {
        use Key::{
            ActionBoons, ActionDash, ActionMove, ActionSword, Back, BestRun, BoonBurnsAway, BoonCurse,
            BoonDescription, BoonTitle, BossCallsWeather, BossEnraged, ChooseBoon, CompanionGrows,
            CompanionName, Curse, DragonDefiant, DragonDescends, DragonEnrages, DragonEpithet, DragonName,
            FpsCounter, GameName, GameOverHeadline, GameOverVerdict, GoldAmount, HeroName, HeroOrder,
            HintKeyboard, HintTouch, HowToPlay, HudDragons, HudHealth, HudKills, HudLevel, KeysBoons,
            KeysDash, KeysMove, KeysSword, LevelUp, LureStirs, MainMenu, MenuKeys, MenuPlay, MenuSettings,
            Monster, New, NewBest, NewUpTo, Off, On, OncePerRun, Owned, OwnedOf, Paused, Percent, PlayAgain,
            PrivacyPolicy, ProgressErased, Rekindled, ResetConfirm, ResetProgress, ResumeKeys, ResumeTouch,
            RunSeed, SettingHaptics, SettingLanguage, SettingLeftHanded, SettingMasterVolume, SettingMute,
            SettingScreenShake, SettingShowFps, SettingStickSize, SettingsTitle, StatDragons, StatLevel,
            StatMonsters, StatTime, Tagline, TouchBoons, TouchDash, TouchMove, TouchSword, VictoryVerdict,
        };
        use Key::{
            BeginRun, BondLabel, BreathLabel, ComingSoon, ElderLabel, Hero, HeroEpithet, MenuDragons,
            MenuHeroes, MenuRealms, NextStep, ReadyStep, Selected, SignatureBlurb, SignatureMove, StatAttack,
            StatHealth, StatSpeed, SwipeHint, UnlockFor, Weapon,
        };
        let mut keys = vec![
            GameName,
            HeroName,
            HeroOrder,
            CompanionName,
            Tagline,
            MenuPlay,
            MenuSettings,
            MenuHeroes,
            GoldAmount,
            MenuKeys,
            ActionMove,
            ActionSword,
            ActionDash,
            ActionBoons,
            KeysMove,
            KeysSword,
            KeysDash,
            KeysBoons,
            TouchMove,
            Key::TouchMoveLeftHanded,
            TouchSword,
            Key::TouchSwordLeftHanded,
            TouchDash,
            TouchBoons,
            BeginRun,
            StatHealth,
            StatSpeed,
            StatAttack,
            SignatureMove,
            ComingSoon,
            Selected,
            UnlockFor,
            SwipeHint,
            MenuDragons,
            NextStep,
            ReadyStep,
            BreathLabel,
            BondLabel,
            MenuRealms,
            ElderLabel,
            HudHealth,
            HudLevel,
            HudKills,
            HudDragons,
            Key::HudDragonsCleared,
            HintKeyboard,
            HintTouch,
            Key::HintTouchLeftHanded,
            LureStirs,
            BossEnraged,
            Key::HudHeads,
            Key::HudBodyOpen,
            Key::ObjectivesTitle,
            Key::HomecomingFind,
            Key::HomecomingCarry,
            Key::EliteName,
            Key::GrudgeTitle,
            LevelUp,
            Key::ChestOffer,
            Key::Evolution,
            ChooseBoon,
            Key::ChooseBoonDoses,
            Key::RerollBoons,
            Key::BanishBoons,
            Key::BanishPick,
            OncePerRun,
            New,
            NewUpTo,
            Owned,
            OwnedOf,
            Curse,
            Paused,
            ResumeKeys,
            ResumeTouch,
            Key::Resume,
            Key::SwapObjective,
            Key::SwapObjectiveHint,
            Key::SwapPick,
            Key::ObjectiveSwapped,
            Key::LeaveRun,
            Key::MapTitle,
            Key::MapCloseKeys,
            Key::MapCloseTouch,
            Key::Paces,
            Key::LeaveConfirm,
            GameOverHeadline,
            GameOverVerdict,
            VictoryVerdict,
            PlayAgain,
            MainMenu,
            NewBest,
            BestRun,
            StatTime,
            StatLevel,
            StatMonsters,
            StatDragons,
            RunSeed,
            DragonDescends,
            Key::BruteStomps,
            Key::SummonerRises,
            Key::ShamanAppears,
            Key::TrueFormReturns,
            Key::BlizzardCloses,
            Key::BlizzardSweeps,
            DragonEnrages,
            BossCallsWeather,
            DragonDefiant,
            CompanionGrows,
            Rekindled,
            BoonBurnsAway,
            Key::CompanionRevives,
            Key::EliteArrives,
            Key::GrudgeArrives,
            Key::GrudgeSettled,
            Key::GrudgeFalls,
            Key::ObjectiveDone,
            Key::ObjectiveFailed,
            Key::AllObjectivesDone,
            Key::ChestFound,
            Key::ObjectivesTally,
            Key::ObjectiveMet,
            Key::ObjectiveMissed,
            SettingsTitle,
            SettingLanguage,
            SettingScreenShake,
            SettingHaptics,
            SettingStickSize,
            SettingLeftHanded,
            SettingShowFps,
            Key::SettingGraphics,
            Key::AutoPicked,
            Key::SettingAnalytics,
            Key::AnalyticsNote,
            Key::AnalyticsConsent,
            Key::BackToRun,
            Key::ShareStatsTitle,
            Key::ShareStatsText,
            Key::ShareStatsConsent,
            Key::ShareStatsYes,
            Key::ShareStatsNo,
            SettingMasterVolume,
            SettingMute,
            Percent,
            On,
            Off,
            ResetProgress,
            ResetConfirm,
            ProgressErased,
            PrivacyPolicy,
            Key::DeleteData,
            Key::DeleteDataConfirm,
            Key::DeleteDataAsking,
            Key::DeleteDataWaits,
            Key::DeleteDataDone,
            Key::Contact,
            Key::TabGame,
            Key::TabDisplay,
            Key::TabSound,
            Key::TabControls,
            Key::TabAbout,
            Key::Licences,
            HowToPlay,
            Back,
            FpsCounter,
            Key::RealmLocked,
            Key::MenuForge,
            Key::MenuRecords,
            Key::MenuDaily,
            Key::TrialOff,
            Key::TrialLevel,
            Key::TrialHint,
            Key::HudTrial,
            Key::StatTrial,
            Key::TrialLocked,
            Key::DailyNextIn,
            Key::DailyKeepStreak,
            Key::DailyTally,
            Key::DailyHint,
            Key::Ranking,
            Key::RankingBoard,
            Key::RankingHint,
            Key::RankingBest,
            Key::RankingNone,
            Key::RankingKills,
            Key::RankingBosses,
            Key::RankingObjectives,
            Key::RankingLight,
            Key::RankingPoints,
            Key::RankingNewBest,
            Key::RankingPlace,
            Key::RankingPlacePays,
            Key::RankingToTen,
            Key::RankingChampion,
            Key::RankingYesterday,
            Key::PrizeWaits,
            Key::PrizeTitle,
            Key::PrizePlace,
            Key::PrizeFirst,
            Key::PrizeAlone,
            Key::PrizeCrown,
            Key::PrizeTake,
            Key::RankingLeague,
            Key::RankingPlayers,
            Key::RankingAsking,
            Key::RankingUnreachable,
            Key::RankingEmpty,
            Key::RankingJoin,
            Key::RankingJoinHint,
            Key::RankingJoinText,
            Key::RankingConsent,
            Key::RankingConsentYes,
            Key::RankingConsentNo,
            Key::RankingJoined,
            Key::RankingRename,
            Key::RankingLeave,
            Key::MissionBoss,
            Key::MissionProgress,
            Key::MissionDone,
            Key::MissionsDone,
            Key::ScalesEarned,
            Key::ShareButton,
            Key::ShareCopied,
            Key::ShareFailed,
            Key::ShareRun,
            Key::ShareCleared,
            Key::ShareFell,
            Key::ShareTally,
            Key::MenuShop,
            Key::ScalesAmount,
            Key::ShopOwnColours,
            Key::ShopOwnLook,
            Key::ShopTryingOn,
            Key::MenuSkins,
            Key::SkinsOwned,
            Key::SkinsPressAgain,
            Key::SkinsPlayAs,
            Key::SkinsHeroLocked,
            Key::ShopLooksFor,
            Key::ShopBuyFor,
            Key::ShopNeedScales,
            Key::ShopWear,
            Key::ShopWorn,
            Key::ShopEarnHint,
            Key::StatRuns,
            Key::StatVictories,
            Key::StatGoldEarned,
            Key::StatTimePlayed,
            Key::StatDailyStreak,
            Key::NoRunsYet,
            Key::TabStats,
            Key::MenuAchievements,
            Key::AchievementsUnlocked,
            Key::AchievementUnlocked,
            Key::AchievementSecret,
            Key::AchievementSecretBlurb,
            Key::AchievementReward,
            Key::AchievementProgress,
            Key::AchievementsThisRun,
            Key::AchievementGearReward,
            Key::AccountLinked,
            Key::AccountNotLinked,
            Key::AccountLinking,
            Key::AccountFailed,
            Key::GearFound,
            Key::GearDuplicate,
            Key::HubTalk,
            Key::FlightScore,
            Key::FlightChain,
            Key::FlightNext,
            Key::FlightAll,
            Key::FlightResult,
            Key::FlightWon,
            Key::FlightPaid,
            Key::FlightStreak,
            Key::FlightRests,
            Key::FlightGo,
            Key::FlightHintKeys,
            Key::FlightHintTouch,
            Key::HubOpen,
            Key::HubHintKeys,
            Key::HubHintTouch,
            Key::SetOutAgain,
            Key::SetOutAgainKey,
            Key::ToCamp,
            Key::CreditsAuthor,
            Key::CreditsThanks,
            Key::SettingSimpleMenu,
            Key::ForgeBuildTab,
            Key::ForgeTake,
            Key::ForgeGiveBack,
            Key::ForgeHeld,
            Key::ForgeNeeds,
            Key::ForgePoints,
            Key::ForgeBuyPoint,
            Key::ForgeAllPoints,
            Key::ForgeOwned,
            Key::ForgeNotLinked,
            Key::ForgeGoldShare,
            Key::ForgeReset,
            Key::ForgeResetConfirm,
            Key::ForgeRefunded,
            Key::ForgeHint,
            Key::ForgeStartLine,
            Key::GoldEarned,
            Key::PayKills,
            Key::PayMinutes,
            Key::PayDragons,
            Key::PayObjectives,
            Key::PayClear,
            Key::PayGrudge,
            Key::PayShare,
            Key::ReviveHeadline,
            Key::ReviveOffer,
            Key::ReviveFor,
            Key::GiveUp,
            Key::WalletHolds,
            Key::SettingTutorial,
            Key::GuideOpen,
            Key::GuideStory,
            Key::GuideNext,
            Key::GuideSkip,
            Key::GuideDone,
            Key::GuidePage,
            Key::GuideLater,
            Key::TutorialHatched,
            Key::TutorialOffer,
            Key::TutorialShowMe,
            Key::TutorialSkip,
            Key::TutorialSkipKeys,
            Key::GuardianWakes,
            Key::SerpentSurfaces,
            Key::PortalsTear,
            Key::WraithDrifts,
            Key::AshLordReturns,
            Key::EldersReturn,
            Key::GuestArrives,
            Key::GuestsArrive,
            Key::LairsOpen,
            Key::LairsOpenHint,
            Key::LairShuts,
            Key::LairShutsHint,
            Key::LairHoldLeft,
            Key::NewObjectives,
            Key::NewObjectivesHint,
            Key::TideRises,
            Key::TideOf,
            Key::LairsWake,
            Key::LairsWakeHint,
            Key::RideBegins,
            Key::RideHint,
            Key::DragonAte,
            Key::LairLine,
            Key::MorselReplaces,
            Key::RealmCleared,
            Key::EncoreBegins,
            Key::LavaFloorRises,
            Key::LavaFloorFlows,
            Key::HudMoreBosses,
            Key::SettingHudSize,
            Key::SettingTextSize,
            // Run variety: synergies.
            Key::SynergyAwakens,
            Key::SynergyCompletes,
            Key::SynergyCloser,
            Key::SynergiesAwake,
        ];
        keys.extend(Synergy::ALL.into_iter().flat_map(|s| [Key::SynergyName(s), Key::SynergyBlurb(s)]));
        keys.extend(TutorialLine::ALL.map(Key::Tutorial));
        keys.extend((0..STORY_PAGES).map(Key::StoryText));
        keys.extend(NpcId::ALL.iter().map(|&npc| Key::NpcIntroduction(npc)));
        keys.extend(Topic::ALL.into_iter().flat_map(|topic| [Key::GuideTitle(topic), Key::GuideText(topic)]));
        keys.extend(Lang::ALL.map(Key::LanguageName));
        keys.extend(
            AchievementId::ALL.iter().flat_map(|&id| [Key::AchievementName(id), Key::AchievementBlurb(id)]),
        );
        keys.extend(
            Service::ALL.into_iter().flat_map(|s| [Key::ServiceName(s), Key::LinkTo(s), Key::ShowIn(s)]),
        );
        keys.extend(StickSize::ALL.map(Key::StickSize));
        keys.extend(GraphicsQuality::ALL.map(Key::GraphicsQuality));
        keys.extend(HudSize::ALL.map(Key::HudSize));
        keys.extend(TextSize::ALL.map(Key::TextSize));
        keys.extend(Bus::ALL.map(Key::SettingVolume));
        keys.extend(BossKind::ALL.into_iter().flat_map(|k| [DragonName(k), DragonEpithet(k)]));
        keys.extend(MonsterKind::ALL.map(Monster));
        keys.extend(WeatherKind::ALL.into_iter().flat_map(|k| [Key::WeatherName(k), Key::WeatherHint(k)]));
        keys.extend([Key::Herd, Key::HerdHint]);
        keys.extend([Key::Balbal, Key::BalbalHint, Key::ShadeRises, Key::ShadeHolds, Key::ShadeBeaten]);
        keys.extend([Key::WishTree, Key::WishTreeHint, Key::WishStand, Key::WishOver]);
        for wish in Wish::ALL {
            keys.extend([Key::WishName(wish), Key::WishGift(wish), Key::WishPrice(wish)]);
        }
        keys.extend(Year::ALL.into_iter().flat_map(|year| [Key::YearName(year), Key::YearOmen(year)]));
        keys.extend(EliteTrait::ALL.map(Key::EliteTrait));
        keys.extend(GrudgeName::ALL.map(Key::GrudgeName));
        keys.extend(
            ObjectiveKind::ALL
                .iter()
                .flat_map(|&kind| (0..kind.titles()).map(move |title| Key::ObjectiveTitle(kind, title))),
        );
        use crate::forge::Branch;
        keys.extend(
            [Branch::Start, Branch::Blade, Branch::Hearth, Branch::Ember, Branch::Bridge]
                .map(Key::ForgeBranch),
        );
        keys.extend(Deed::ALL.map(Key::Mission));
        keys.extend(HeroId::ALL.iter().flat_map(|&hero| [Hero(hero), HeroEpithet(hero)]));
        keys.extend(WeaponId::ALL.iter().map(|&weapon| Weapon(weapon)));
        keys.extend(DragonId::ALL.iter().flat_map(|&dragon| {
            [
                Key::Companion(dragon),
                Key::AreaName(dragon),
                Key::AreaTwist(dragon),
                Key::CompanionEpithet(dragon),
                Key::BreathBlurb(dragon.breath()),
                Key::CompanionVolley(dragon.breath()),
                Key::BondBlurb(dragon.bond_perk()),
            ]
        }));
        keys.extend(
            RealmId::ALL
                .iter()
                .flat_map(|&realm| [Key::Realm(realm), Key::RealmBlurb(realm), Key::RealmElder(realm)]),
        );
        keys.extend(
            HeroId::ALL
                .iter()
                .flat_map(|hero| [Key::Signature(hero.signature()), SignatureBlurb(hero.signature())]),
        );
        keys.extend([Stage::Hatchling, Stage::Fledgling, Stage::Drake].map(Key::GrowthStage));
        keys.extend([Rarity::Common, Rarity::Rare, Rarity::Legendary].map(Key::Rarity));
        keys.extend(
            [Aspect::Blade, Aspect::Vigor, Aspect::Flight, Aspect::Cinder, Aspect::Embers].map(Key::Aspect),
        );
        keys.extend(Boon::ALL.into_iter().flat_map(|b| [BoonTitle(b), BoonDescription(b)]));
        keys.extend(Boon::ALL.into_iter().filter(|b| b.is_cursed()).map(BoonCurse));
        keys.extend(GearId::ALL.iter().flat_map(|&item| [Key::GearName(item), Key::GearBlurb(item)]));
        keys.extend(Slot::ALL.iter().map(|&slot| Key::GearSlot(slot)));
        keys.extend(PotionId::ALL.iter().flat_map(|&p| [Key::PotionName(p), Key::PotionBlurb(p)]));
        keys.extend([
            Key::MenuPotions,
            Key::PotionsHeld,
            Key::PotionBuyFor,
            Key::PotionsFull,
            Key::PotionBelt,
            Key::PotionBeltHint,
            Key::PotionSlotEmpty,
            Key::PotionBeltCount,
        ]);
        keys.extend(crate::looks::Dye::ALL.iter().map(|&dye| Key::DyeName(dye)));
        keys.extend(crate::looks::Skin::ALL.iter().map(|&skin| Key::SkinName(skin)));
        keys.extend(crate::looks::SkinTier::ALL.map(Key::SkinTierName));
        keys.extend(gear::Rarity::ALL.map(Key::GearRarity));
        keys.extend(Stat::ALL.map(Key::StatName));
        keys.extend([
            Key::EffectPercent,
            Key::EffectAmount,
            Key::EffectSet,
            Key::StatChange,
            Key::MenuEquipment,
            Key::GearFoundOf,
            Key::SlotEmpty,
            Key::GearUnknown,
            Key::GearNotFound,
            Key::GearWorn,
            Key::GearEquip,
            Key::GearUnequip,
            Key::GearKind,
            Key::GearCount,
            Key::GearSell,
            Key::GearSellConfirm,
            Key::GearSellCommons,
        ]);
        keys.extend((0..3).map(Key::CardHotkey));
        keys.extend(ForgeUpgrade::ALL.into_iter().map(Key::ForgeUpgrade));
        keys.extend(ForgeNode::ALL.iter().map(|&node| Key::ForgeNodeName(node)));
        keys.extend([
            Key::MenuUndercity,
            Key::HallBeaten,
            Key::FoeSlain,
            Key::FoeUnknown,
            Key::FoeUnknownBlurb,
            Key::HallShut,
            Key::HallHintKeys,
            Key::HallHintTouch,
            Key::MenuScrolls,
            Key::ScrollMissing,
            Key::ScrollsNone,
            Key::ScrollsFound,
            Key::ScrollPicked,
            Key::PerfectDodge,
            Key::DuetStruck,
            Key::ScrollSpare,
            Key::ScrollsThisRun,
            Key::PaySpent,
            Key::MerchantRefusal,
            Key::MerchantThanks,
            Key::WareHeal,
            Key::WareReroll,
        ]);
        keys.extend((0..crate::merchant::GREETINGS).map(Key::MerchantGreeting));
        keys.extend(Foe::all().map(Key::FoeLore));
        keys.extend(ScrollId::all().flat_map(|scroll| [Key::ScrollTitle(scroll), Key::ScrollText(scroll)]));
        keys.extend(NpcId::ALL.iter().map(|&npc| Key::NpcName(npc)));
        keys.extend(crate::hub::PlaceId::ALL.iter().map(|&place| Key::PlaceName(place)));
        keys.extend(
            NpcId::ALL
                .iter()
                .flat_map(|&npc| (0..crate::hub::MAX_GREETINGS).map(move |line| Key::NpcGreeting(npc, line))),
        );
        keys
    }

    /// Whether this key names someone or something, and so reads the same
    /// in every language.
    pub fn is_proper_noun(self) -> bool {
        matches!(
            self,
            Key::GameName
                | Key::HeroName
                | Key::HeroOrder
                | Key::CompanionName
                | Key::DragonName(_)
                | Key::Hero(_)
                | Key::Companion(_)
                | Key::RealmElder(_)
                | Key::GrudgeName(_)
        )
    }
}

/// The text for `key` in `lang`, in natural case.
pub fn text(lang: Lang, key: Key) -> &'static str {
    let [en, tr] = table::entry(key);
    match lang {
        Lang::En => en,
        Lang::Tr => tr,
    }
}

/// The text for `key` in `lang` with its `{0}`, `{1}`... placeholders
/// replaced by `args`.
pub fn fill(lang: Lang, key: Key, args: &[&dyn Display]) -> String {
    let template = text(lang, key);
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let index =
            after.find('}').and_then(|close| after[..close].parse::<usize>().ok().map(|i| (i, close)));
        match index {
            Some((i, close)) => {
                if let Some(arg) = args.get(i) {
                    out.push_str(&arg.to_string());
                }
                rest = &after[close + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// `value` as `lang` writes a number: at most two decimals, none when it
/// is whole, and a decimal comma in Turkish (`0,5`).
pub fn number(lang: Lang, value: f32) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    // `-0` reads 0.
    let rounded = if rounded == 0.0 { 0.0 } else { rounded };
    let mut shown = format!("{rounded:.2}");
    while shown.ends_with('0') {
        shown.pop();
    }
    if shown.ends_with('.') {
        shown.pop();
    }
    match lang {
        Lang::En => shown,
        Lang::Tr => shown.replace('.', ","),
    }
}

/// A stat's value as the player reads it: a share as a percentage
/// ([`Stat::is_share`]), anything else as a [`number`].
pub fn stat_value(lang: Lang, stat: Stat, value: f32) -> String {
    if stat == Stat::WardSeconds && value == 0.0 {
        // No ward at all, not one that is back at once.
        "-".to_owned()
    } else if stat.is_share() {
        fill(lang, Key::Percent, &[&number(lang, value * 100.0)])
    } else {
        number(lang, value)
    }
}

/// What unlocks `achievement`, in natural case, with the number, minutes, realm
/// or rarity its condition names filled in.
pub fn achievement_blurb(lang: Lang, achievement: &Achievement) -> String {
    let figure = match achievement.condition.figure() {
        Some(Figure::Number(n) | Figure::Minutes(n)) => n.to_string(),
        Some(Figure::Realm(realm)) => text(lang, Key::Realm(realm)).to_owned(),
        Some(Figure::Rarity(rarity)) => text(lang, Key::GearRarity(rarity)).to_owned(),
        None => String::new(),
    };
    fill(lang, Key::AchievementBlurb(achievement.id), &[&figure])
}

/// What `effect` does, in natural case, built from its numbers: "+5% attack
/// damage", "-8 max health". A clamp is left out: it is a guard rail, not
/// part of what the effect does.
pub fn effect_line(lang: Lang, effect: &Effect) -> String {
    let stat = text(lang, Key::StatName(effect.stat));
    let signed = |value: f32| (if value < 0.0 { "-" } else { "+" }, number(lang, value.abs()));
    let (key, change) = match effect.change {
        Change::Set(value) => {
            return fill(lang, Key::EffectSet, &[&stat, &stat_value(lang, effect.stat, value)]);
        }
        Change::Times(factor) => (Key::EffectPercent, (factor - 1.0) * 100.0),
        Change::Plus(share) if effect.stat.is_share() => (Key::EffectPercent, share * 100.0),
        Change::Plus(amount) => (Key::EffectAmount, amount),
    };
    let (sign, amount) = signed(change);
    fill(lang, key, &[&sign, &amount, &stat])
}

/// `text` in capitals, by the rules of `lang`.
///
/// Turkish has two letters i: dotted `i` capitalises to `İ` and dotless `ı`
/// to `I`, where `str::to_uppercase` would turn both into `I`.
pub fn upper(lang: Lang, text: &str) -> String {
    match lang {
        Lang::En => text.to_uppercase(),
        Lang::Tr => {
            let mut out = String::with_capacity(text.len());
            for c in text.chars() {
                match c {
                    'i' => out.push('İ'),
                    c => out.extend(c.to_uppercase()),
                }
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholder numbers a template uses, sorted.
    fn placeholders(template: &str) -> Vec<usize> {
        let mut found: Vec<usize> =
            template.split('{').skip(1).filter_map(|part| part.split('}').next()?.parse().ok()).collect();
        found.sort_unstable();
        found
    }

    #[test]
    fn numbers_read_as_each_language_writes_them() {
        assert_eq!(number(Lang::En, 107.000_01), "107");
        assert_eq!(number(Lang::En, 0.5), "0.5");
        assert_eq!(number(Lang::Tr, 0.5), "0,5");
        assert_eq!(number(Lang::En, 0.414), "0.41");
        assert_eq!(number(Lang::En, -0.001), "0");
        assert_eq!(stat_value(Lang::Tr, Stat::CritChance, 0.05), "%5");
        assert_eq!(stat_value(Lang::En, Stat::MaxHealth, 108.0), "108");
        assert_eq!(stat_value(Lang::En, Stat::WardSeconds, 0.0), "-");
        assert_eq!(stat_value(Lang::En, Stat::WardSeconds, 25.0), "25");
    }

    #[test]
    fn effect_lines_are_built_from_the_numbers() {
        let effect = |stat, change| Effect { stat, change, at_least: None, at_most: None };
        let line = |lang, stat, change| effect_line(lang, &effect(stat, change));
        assert_eq!(line(Lang::En, Stat::Damage, Change::Times(1.05)), "+5% attack damage");
        assert_eq!(line(Lang::Tr, Stat::Damage, Change::Times(1.05)), "+%5 saldırı hasarı");
        assert_eq!(line(Lang::En, Stat::MoveSpeed, Change::Times(0.95)), "-5% movement speed");
        assert_eq!(line(Lang::En, Stat::MaxHealth, Change::Plus(-8.0)), "-8 max health");
        assert_eq!(line(Lang::Tr, Stat::Armor, Change::Plus(0.5)), "+0,5 zırh");
        assert_eq!(line(Lang::En, Stat::CritChance, Change::Plus(0.05)), "+5% critical chance");
        assert_eq!(line(Lang::En, Stat::Rebirths, Change::Set(1.0)), "Rebirths: 1");
        let clamped = Effect { at_least: Some(0.3), ..effect(Stat::DashCooldown, Change::Times(0.88)) };
        assert_eq!(effect_line(Lang::En, &clamped), "-12% special move cooldown");
        // Run variety: the new kut's stats read the same way.
        assert_eq!(line(Lang::En, Stat::Knockback, Change::Times(1.5)), "+50% knockback");
        assert_eq!(line(Lang::Tr, Stat::BossDamage, Change::Plus(0.25)), "+%25 bosslara hasar");
        assert_eq!(line(Lang::En, Stat::HaloEmbers, Change::Plus(2.0)), "+2 embers circling you");
    }

    #[test]
    fn gold_is_shown_as_the_coin_never_named_in_words() {
        let words = |line: &str| {
            line.split(|c: char| !c.is_alphanumeric()).map(str::to_lowercase).collect::<Vec<_>>()
        };
        // A story may say "altına" and mean "under it".
        for key in Key::all().into_iter().filter(|key| !matches!(key, Key::ScrollText(_))) {
            for lang in Lang::ALL {
                let line = text(lang, key);
                let named = words(line)
                    .into_iter()
                    .any(|word| ["gold", "altın", "altına", "altını", "altının"].contains(&word.as_str()));
                assert!(!named, "{lang:?} {key:?} names gold in words: {line:?}");
            }
        }
        for lang in Lang::ALL {
            assert_eq!(fill(lang, Key::GoldAmount, &[&250]), "¤250");
            assert!(fill(lang, Key::ReviveFor, &[&200]).contains("¤200"), "{lang:?}");
        }
        assert_eq!(fill(Lang::En, Key::GoldEarned, &[&107]), "Earned +¤107");
    }

    #[test]
    fn every_key_has_both_languages() {
        for key in Key::all() {
            for lang in Lang::ALL {
                assert!(!text(lang, key).trim().is_empty(), "{key:?} has no {lang:?} text");
            }
        }
    }

    #[test]
    fn translations_fill_the_same_blanks() {
        for key in Key::all() {
            assert_eq!(placeholders(text(Lang::En, key)), placeholders(text(Lang::Tr, key)), "{key:?}");
        }
    }

    #[test]
    fn proper_nouns_are_plain_letters_and_the_same_everywhere() {
        for key in Key::all().into_iter().filter(|key| key.is_proper_noun()) {
            let name = text(Lang::En, key);
            assert!(!name.chars().any(|c| "çğıöşüÇĞİÖŞÜ".contains(c)), "{key:?}: {name}");
            assert_eq!(name, text(Lang::Tr, key), "{key:?} must not be translated");
        }
    }

    /// A line that names a side for right-handed players has a twin for
    /// left-handed ones that swaps the sides and changes nothing else.
    #[test]
    fn left_handed_lines_swap_the_sides() {
        let swap = |line: &str, (left, right): (&str, &str)| {
            line.replace(left, "\0").replace(right, left).replace('\0', right)
        };
        let sides = |line: &str, words: &[&str]| words.iter().any(|word| line.contains(word));
        for key in Key::all().into_iter().filter(|key| key.for_hand(true) != *key) {
            let twin = key.for_hand(true);
            assert_eq!(twin.for_hand(true), twin);
            assert_eq!(key.for_hand(false), key);
            assert_eq!(
                text(Lang::En, twin),
                swap(text(Lang::En, key), ("left", "right")).replace("Left", "Right")
            );
            assert_eq!(
                text(Lang::Tr, twin),
                swap(text(Lang::Tr, key), ("sol", "sağ")).replace("Sağda", "Solda").replace("Sol ", "Sağ ")
            );
        }
        // A story's thumbs are no controls.
        let lines = Key::all().into_iter().filter(|key| !matches!(key, Key::ScrollText(_)));
        for key in lines.filter(|key| key.for_hand(true) == *key) {
            let twin = Key::all().into_iter().any(|other| other != key && other.for_hand(true) == key);
            let names_a_side = sides(text(Lang::En, key), &["thumb", "right side", "left side"]);
            assert!(twin || !names_a_side, "{key:?} names a side but has no left-handed twin");
        }
    }

    #[test]
    fn keys_are_listed_once() {
        let keys = Key::all();
        for (i, key) in keys.iter().enumerate() {
            assert!(!keys[i + 1..].contains(key), "{key:?} listed twice");
        }
    }

    /// Most bosses are no dragons (a captain, a hydra, a serpent): a line that
    /// speaks of any boss, or of several, must not call them so. Names (the
    /// Dragonbane kut, the Dragonslayer feat) are left out, and so are the
    /// lines about a dragon who is one (Buzhan and Kulhan come home).
    #[test]
    fn no_line_about_bosses_in_general_says_dragon() {
        use crate::boons::Boon;
        use crate::objective::ObjectiveKind;

        let mut keys = vec![
            Key::PayDragons,
            Key::HudDragons,
            Key::HudDragonsCleared,
            Key::HudMoreBosses,
            Key::ChestOffer,
            Key::GameOverVerdict,
            Key::VictoryVerdict,
            Key::BestRun,
            Key::StatDragons,
            Key::BossEnraged,
            Key::DragonDescends,
            Key::DragonEnrages,
            Key::BossCallsWeather,
            Key::DragonDefiant,
            Key::EldersReturn,
            Key::RealmCleared,
            Key::EncoreBegins,
            // The lessons can be played again in any realm.
            Key::Tutorial(TutorialLine::Ready),
            Key::StatName(Stat::BossDamage),
            Key::BoonDescription(Boon::Dragonbane),
            Key::AchievementBlurb(AchievementId::Dragonslayer),
            Key::AchievementBlurb(AchievementId::SwiftHunter),
            Key::Mission(Deed::Bosses),
            Key::Mission(Deed::RunBosses),
        ];
        let titles = ObjectiveKind::Reckoning.titles();
        keys.extend((0..titles).map(|title| Key::ObjectiveTitle(ObjectiveKind::Reckoning, title)));
        for key in keys {
            for lang in Lang::ALL {
                let line = text(lang, key).to_lowercase();
                for word in ["dragon", "elder", "wyrm", "ejder", "kadim"] {
                    assert!(!line.contains(word), "{key:?} speaks of any boss but says {word:?}: {line}");
                }
            }
        }
    }

    #[test]
    fn fill_replaces_numbered_blanks_in_any_order() {
        assert_eq!(fill(Lang::En, Key::HudDragons, &[&1, &3]), "Bosses 1/3");
        assert_eq!(fill(Lang::En, Key::ChooseBoon, &[&4]), "Level 4  -  choose a kut");
        assert_eq!(fill(Lang::En, Key::MenuPlay, &[]), "Play");
    }

    #[test]
    fn locale_tags_pick_a_language() {
        assert_eq!(Lang::from_tag("tr"), Some(Lang::Tr));
        assert_eq!(Lang::from_tag("tr-TR"), Some(Lang::Tr));
        assert_eq!(Lang::from_tag("tr_TR.UTF-8"), Some(Lang::Tr));
        assert_eq!(Lang::from_tag("en-GB"), Some(Lang::En));
        assert_eq!(Lang::from_tag("de-DE"), None);
        assert_eq!(Lang::from_tag(""), None);
    }

    #[test]
    fn turkish_keeps_the_dot_on_its_capitals() {
        assert_eq!(upper(Lang::Tr, "ışık"), "IŞIK");
        assert_eq!(upper(Lang::Tr, "evren"), "EVREN");
        assert_eq!(upper(Lang::Tr, "ilik"), "İLİK");
        assert_eq!(upper(Lang::Tr, "çğöşü"), "ÇĞÖŞÜ");
    }

    #[test]
    fn capitals_and_other_characters_pass_through() {
        assert_eq!(upper(Lang::Tr, "İstanbul, Iğdır 72/100!"), "İSTANBUL, IĞDIR 72/100!");
    }

    #[test]
    fn english_uses_the_usual_rules() {
        assert_eq!(upper(Lang::En, "dragon fire"), "DRAGON FIRE");
        assert_eq!(upper(Lang::En, "ilik"), "ILIK");
    }
    /// One word for one thing: a run is a "tur" and gear is "ekipman". Only
    /// runners ("koşucu") run.
    #[test]
    fn turkish_has_one_word_for_a_run_and_for_gear() {
        for key in Key::all() {
            let line = text(Lang::Tr, key).to_lowercase();
            assert!(!line.replace("koşucu", "").contains("koşu"), "{key:?}: {line}");
            assert!(!line.contains("teçhizat"), "{key:?}: {line}");
        }
    }

    /// A line may break after the "+" of "+%10", so on the potions' narrow
    /// cards a bonus comes first, where it can't be parted (#523).
    #[test]
    fn a_potions_bonus_leads_its_line() {
        for &potion in PotionId::ALL {
            for lang in Lang::ALL {
                let line = text(lang, Key::PotionBlurb(potion));
                assert!(!line.contains(" +"), "{potion:?}: {line}");
            }
        }
    }

    /// What a player collects or picks has a name of its own: two things
    /// that do not do the same are never called the same.
    #[test]
    fn no_two_things_share_a_name() {
        let is_name = |key: &Key| {
            matches!(
                key,
                Key::PotionName(_)
                    | Key::BoonTitle(_)
                    | Key::GearName(_)
                    | Key::SynergyName(_)
                    | Key::SkinName(_)
                    | Key::Weapon(_)
                    | Key::Signature(_)
                    | Key::ForgeNodeName(_)
            )
        };
        let mut shared = Vec::new();
        for lang in Lang::ALL {
            let mut named = std::collections::BTreeMap::<String, Vec<Key>>::new();
            for key in Key::all().into_iter().filter(is_name) {
                named.entry(text(lang, key).to_lowercase()).or_default().push(key);
            }
            shared.extend(named.into_iter().filter(|(_, keys)| keys.len() > 1));
        }
        assert!(shared.is_empty(), "{shared:#?}");
    }

    /// The growth banner names what the dragon breathes: only Kivo's is
    /// fire (#496).
    #[test]
    fn only_the_fire_breath_is_announced_as_fire() {
        for dragon in DragonId::ALL {
            let line = Key::CompanionVolley(dragon.breath());
            let fiery = dragon.breath() == Breath::FireBolts;
            assert_eq!(text(Lang::En, line).contains("fire"), fiery, "{dragon:?}");
            assert_eq!(text(Lang::Tr, line).contains("ateş topu"), fiery, "{dragon:?}");
        }
    }
}
