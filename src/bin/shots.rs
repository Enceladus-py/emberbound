//! `shots`: plays the real game in a window and saves screenshots of every
//! menu screen and of a fight in each realm, then quits.
//!
//! ```bash
//! cargo run --release --bin shots -- [OUT_DIR] [WIDTHxHEIGHT] [camp|vale|forge|resize|pause|map|goals|hunt|foes|weather|turkish|tutorial|store|store-tr]
//! ```
//!
//! For looking at the game where nobody can play it, such as on CI (the
//! Screenshots workflow runs it under a virtual display with a software
//! renderer). Each run is seeded, so the same build takes the same shots.
//! It makes no sound and neither reads nor writes the player's own save.
//! With `camp`, only the Hearth camp's; with `forge`, only the skill tree's;
//! with `looks`, heroes in dyed skins;
//! with `resize`, the world as the window changes size; with `pause`, the
//! pause card and the settings over a run, as a phone shows them; with
//! `map`, the minimap, the edge pointers and the large map; with `goals`, the
//! objectives to find on the ground, near enough to see; with `hunt`, the lairs'
//! challenges, a morsel and the dragon fed; with `feast`, a lair of every other realm
//! and the dragon eating and growing, step by step; with `clash`, foes thrown
//! into each other and dragon duets; with `vale`, every dragon's own area to fly over; with `deeds`, every hero hurt, on their
//! signature move, in a crowd and falling; with `ride`, the hero carried by three
//! dragons; with `weather`, each realm's; with `foes`, a horde of every realm and the undercity's halls; with `turkish`, the
//! menus, a level-up and the ends of a run in Turkish; with `tutorial`, a new
//! player's first run, taught by the dragon friend; with `store`, the eight
//! scenes of the store page (`docs/store/`), and with `store-tr` those in
//! Turkish.
//!
//! Without a GPU the game soon finds itself slow and goes on in Low graphics
//! quality, as on a slow phone; `SHOTS_GRAPHICS=high` keeps it on High.
//!
//! `frames` measures instead: what a frame of the camp, of its cliff and of a
//! fight in the woods costs, on High and Low graphics, pass by pass ([`Measure`]). Two
//! runs differ by what else the computer does, so compare runs made close
//! together. The counts of vertices do not: they are the same on a phone.
//!
//! The menus are shown as a new player finds them; then the profile is one
//! that has been played ([`Step::Played`]), so the runs carry a full belt,
//! gear and a Forge build: what only a used profile spawns is seen too.

use std::time::{SystemTime, UNIX_EPOCH};

use bevy::diagnostic::DiagnosticsStore;
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PresentMode, WindowResolution};
use emberbound::game_account::GameServicePort;
use emberbound::ranking::{Line, RankingLine};
use emberbound::{GameplayPlugins, KeyValueStore, PresentationPlugins, ProfileStore};
use emberbound_core::{
    CommandQueue, GameState, HeroState, InputMode, PauseScreen, PlayerProfile, RunGear, RunPhase, RunStats,
    Tuning,
};
use emberbound_domain::bestiary::{BossKind, Foe, MonsterKind};
use emberbound_domain::boons::Boon;
use emberbound_domain::command::{Command, Intent};
use emberbound_domain::daily::day_of;
use emberbound_domain::forge::{ForgeBuild, ForgeBuilds, ForgeNode};
use emberbound_domain::game_account::{Mark, Service};
use emberbound_domain::gear::{Found, GearId, Rarity};
use emberbound_domain::guide::{STORY_PAGES, Topic};
use emberbound_domain::hub::{NpcId, PlaceId};
use emberbound_domain::hunt::Meal;
use emberbound_domain::lexicon::Lang;
use emberbound_domain::objective::ObjectiveKind;
use emberbound_domain::ports::{GameService, SignIn};
use emberbound_domain::potions::PotionId;
use emberbound_domain::profile::{DragonId, GraphicsQuality, HeroId, Profile, RealmId, TextSize};
use emberbound_domain::ranking::{Finish, RankName, Score};
use emberbound_domain::realm::Realms;
use emberbound_domain::roster::WeaponId;
use emberbound_ui::{CampGuide, CampHero, Flyer, GuidePage, SettingsTab, Visitor};

/// One step of the tour.
#[derive(Debug, Clone)]
enum Step {
    /// Go to a screen.
    Go(GameState),
    /// Let `n` frames pass.
    Wait(u32),
    /// Wait until the game is on a screen (at most a few seconds).
    Reach(GameState),
    /// Queue commands, as a player would send them.
    Send(Vec<Command>),
    /// Save a screenshot under a name.
    Shot(String),
    /// Hand the hero a slain boss's chest.
    Chest,
    /// Let the player trade an objective, as a boss's fall does.
    Trade,
    /// Forget every command still waiting: a leg whose hero fell leaves
    /// its grants and picks behind, which would play out in the next run.
    Clear,
    /// Put a long run's finds on the end screen: gear found new and owned.
    Finds,
    /// Give the player a played profile: every hero and dragon, a belt of
    /// potions, gear worn, a Forge build, a dye.
    Played,
    /// The day's missions part done, as after a run or two.
    Progress,
    /// Change the window's size, as a phone does when it turns or goes
    /// fullscreen.
    Resize(u32, u32),
    /// Turn the mouse wheel by a notch: up (1) or down (-1).
    Wheel(f32),
    /// Play as with fingers: the touch controls and rows show.
    Touch,
    /// Pick a language, as in the settings.
    Speak(Lang),
    /// Pick the size of the smallest text, as in the settings.
    SmallText(TextSize),
    /// The next run is a new player's first: it opens with the tutorial.
    Newcomer,
    /// Everyone in camp was met before.
    Known,
    /// Have the player have come in at this rank of the day before's ranking,
    /// its prize not taken yet; or have it taken (`None`).
    Finished(Option<u32>),
    /// Opens a page of the camp's guide, or puts it away.
    Guide(Option<GuidePage>),
    /// Runs from here on draw the finds (mirror shards, a caged eagle, a
    /// sealed hoard and, in the marsh, its light), all close by.
    FindsNear,
    /// Let the lairs of the hunt wake from the run's start.
    LairsAwake,
    /// Have the run be this many seconds old (its light goes by that, #619).
    Aged(f32),
    /// Moves the hero this far over the ground.
    Aside(Vec2),
    /// A blow lands on the hero, for this much.
    Hurt(f32),
    /// Put the hero so many units below the wishing tree's right ribbon.
    ToTree { off: f32 },
    /// Have a hero with this weapon have fallen last (#627).
    Fallen(WeaponId),
    /// Wait until the wild herd's track has shown for this many seconds (#633).
    HerdAt(f32),
    /// Stand this far below the balbal.
    ToStone { off: f32 },
    /// From here on a boss comes as soon as its kills are in, however early.
    BossesSoon,
    /// Have the dragon friend hold the powers of these meals.
    Fed(Vec<Meal>),
    /// Open a tab of the settings.
    Tab(SettingsTab),
    /// Show this over the paused run.
    Pause(PauseScreen),
    /// Give the player a skin in a dye, or its own colours, and wear it.
    Dress(emberbound_domain::looks::Skin, Option<emberbound_domain::looks::Dye>),
    /// Walk the hero over to someone of the camp, who greets them.
    Visit(NpcId),
    /// Walks the camp's hero to a place, as a tap on its sign does.
    Head(PlaceId),
    /// Wait until the camp's hero is where a visit or a sign sent them.
    Arrive,
    /// Walks the hero over to a foe's statue in the undercity, or to its shut
    /// gate, and waits until they are there.
    Statue(Option<Foe>),
    /// Has the dragon over the ember vale fly by itself, or not.
    FlyItself(bool),
    /// Walk the hero to a place in the camp or on its path.
    Stroll(f32, f32),
    /// Draw in this graphics quality.
    Quality(GraphicsQuality),
    /// Time the next frames and log what they cost, under a name.
    Measure(String),
}

/// How many frames [`Step::Measure`] times.
const MEASURED: u32 = 300;

/// The camp, its places, its cliff and a fight in the woods, on High and Low.
fn frames() -> Vec<Step> {
    let mut steps = vec![Step::Wait(60), Step::Played];
    for quality in [GraphicsQuality::High, GraphicsQuality::Low] {
        steps.extend([
            Step::Quality(quality),
            Step::Go(GameState::Shop),
            Step::Wait(10),
            Step::Go(GameState::Hearth),
            Step::Wait(200),
            Step::Measure(format!("camp, {quality:?}")),
        ]);
        for place in [PlaceId::Meadow, PlaceId::Bazaar, PlaceId::Hearth] {
            steps.extend([Step::Head(place), Step::Arrive]);
            if place != PlaceId::Hearth {
                let name = format!("{}, {quality:?}", place.slug());
                steps.extend([Step::Wait(120), Step::Measure(name)]);
            }
        }
        steps.push(Step::Stroll(100.0, -6.0));
        let hub = emberbound_domain::hub::HubTable::shipped();
        let walk = |&(x, y): &(f32, f32)| Step::Stroll(x, y);
        steps.extend(hub.trail.path.iter().skip(1).map(walk));
        steps.extend([Step::Wait(200), Step::Measure(format!("cliff, {quality:?}"))]);
        // Back to the fire, where the next one starts.
        steps.extend(hub.trail.path.iter().skip(1).rev().map(walk));
        steps.extend([Step::Stroll(100.0, -6.0), walk(&hub.start)]);
    }
    for quality in [GraphicsQuality::High, GraphicsQuality::Low] {
        steps.extend([
            Step::Quality(quality),
            Step::Go(GameState::MainMenu),
            Step::Wait(20),
            Step::Clear,
            Step::Send(vec![
                Command::SetLoadout {
                    hero: HeroId::Warrior,
                    weapon: None,
                    dragon: DragonId::Cinder,
                    realm: RealmId::Emberwood,
                },
                Command::StartRun { seed: Some(7) },
            ]),
            Step::Reach(GameState::InRun),
            Step::Send(vec![Command::SpawnHorde { count: 24 }]),
            Step::Wait(60),
            Step::Measure(format!("woods fight, {quality:?}")),
        ]);
    }
    steps
}

/// Logs the frame time since the last call, and what each render pass took
/// on the GPU and how many vertices it had. `casters` counts the ground's
/// trees and rocks that throw shadows.
fn log_cost(name: &str, frames: u32, seconds: f32, casters: usize, diagnostics: &DiagnosticsStore) {
    let mut passes: Vec<String> = Vec::new();
    for diagnostic in diagnostics.iter() {
        let path = diagnostic.path().as_str();
        let Some(pass) = path.strip_prefix("render/") else { continue };
        let Some(value) = diagnostic.average() else { continue };
        if let Some(pass) = pass.strip_suffix("/elapsed_gpu").filter(|_| value >= 0.02) {
            passes.push(format!("{pass} {value:.2} ms"));
        } else if let Some(pass) = pass.strip_suffix("/vertex_shader_invocations") {
            passes.push(format!("{pass} {:.0}k vertices", value / 1000.0));
        }
    }
    passes.sort();
    info!(
        "{name}: {:.2} ms a frame, {casters} props cast; {}",
        seconds * 1000.0 / frames as f32,
        passes.join(", ")
    );
}

/// Frames for the camera to catch up with the camp's hero, and the bubble to
/// show.
const SETTLE: u32 = 45;

/// The Hearth camp (#424): as a new player finds it, talking to everyone, and
/// back from the Dragon keeper's screen with other picks made.
fn camp() -> Vec<Step> {
    let shot = |name: &str| Step::Shot(format!("camp-{name}"));
    let mut steps = vec![Step::Wait(60)];
    steps.extend(settings(""));
    steps.extend([
        // As a new player finds it: the story, a few people, an introduction.
        Step::Newcomer,
        Step::Go(GameState::Hearth),
        Step::Wait(60),
        shot("story"),
    ]);
    for line in 0..STORY_PAGES {
        steps.extend([Step::Guide(Some(GuidePage::Story(line))), Step::Wait(10)]);
        steps.push(shot(&format!("story-{}", line + 1)));
    }
    steps.extend([
        Step::Guide(None),
        Step::Wait(10),
        shot("new"),
        Step::Guide(Some(GuidePage::Meet(NpcId::RealmGate))),
        Step::Wait(10),
        shot("introduction"),
        Step::Guide(Some(GuidePage::Topic(Topic::Dragon))),
        Step::Wait(10),
        shot("guide"),
        Step::Guide(Some(GuidePage::Topic(Topic::Wilds))),
        Step::Wait(10),
        shot("guide-later"),
        Step::Guide(Some(GuidePage::Share)),
        Step::Wait(10),
        shot("share-stats"),
        Step::Guide(None),
        Step::Known,
        Step::Visit(NpcId::DragonKeeper),
        Step::Wait(20),
        shot("walk"),
        Step::Arrive,
        Step::Wait(SETTLE),
        shot("keeper"),
        Step::Go(GameState::Dragons),
        Step::Wait(20),
        Step::Played,
        Step::Send(vec![Command::SetLoadout {
            hero: HeroId::Emberseer,
            weapon: None,
            dragon: DragonId::Volta,
            realm: RealmId::Caldera,
        }]),
        Step::Wait(20),
        Step::Go(GameState::Hearth),
        Step::Wait(60),
        shot("keeper-after-picking-another-dragon"),
    ]);
    // Everyone else, a place at a time: the walks take most of the tour.
    use NpcId::*;
    for npc in [SparkBowl, Quartermaster, Smith, RealmGate, NoticeBoard, Storyteller] {
        steps.extend([Step::Visit(npc), Step::Arrive, Step::Wait(SETTLE), shot(npc.slug())]);
    }
    for npc in [Alchemist, Tailor, Chronicler, Undercity] {
        steps.extend([Step::Visit(npc), Step::Arrive, Step::Wait(SETTLE), shot(npc.slug())]);
    }
    // The bowl's own places, the player a dragon there.
    steps.extend(areas());
    // Down there, where most of the first hall was beaten by now.
    steps.extend([Step::Go(GameState::Undercity), Step::Wait(SETTLE), shot("undercity-hall")]);
    // Past a lesser foe, through the gates, to the last hall's tyrant.
    let statues = [
        (Foe::Monster(MonsterKind::Slime), "undercity-statue"),
        (Foe::Boss(BossKind::MossWyrm), "undercity-boss"),
        (Foe::Boss(BossKind::FrostDrakeTrue), "undercity-second-hall"),
        (Foe::Boss(BossKind::AshenTyrantTrue), "undercity-last-hall"),
    ];
    for (foe, name) in statues {
        steps.extend([Step::Statue(Some(foe)), Step::Wait(SETTLE), shot(name)]);
    }
    steps.extend(cliff());
    // The last shot is saved a frame or two after it is taken.
    steps.push(Step::Wait(10));
    steps
}

/// Every dragon's own area of the ember vale: as it opens, and in flight.
fn areas() -> Vec<Step> {
    let mut steps = Vec::new();
    for &dragon in DragonId::ALL {
        let shot = |name: &str| Step::Shot(format!("vale-{}{name}", dragon.slug()));
        steps.extend([
            Step::Go(GameState::MainMenu),
            Step::Wait(10),
            Step::Send(vec![Command::SetLoadout {
                hero: HeroId::Emberseer,
                weapon: None,
                dragon,
                realm: RealmId::Caldera,
            }]),
            Step::Wait(10),
            Step::Go(GameState::EmberVale),
            Step::Wait(SETTLE),
            shot("-opens"),
            Step::FlyItself(true),
            Step::Wait(150),
            shot(""),
            Step::FlyItself(false),
        ]);
    }
    steps
}

/// The dragon meadow, the flight over the ember vale (#650), and the hearts on the dragons' cards.
fn meadow() -> Vec<Step> {
    let shot = |name: &str| Step::Shot(format!("meadow-{name}"));
    let mut steps = vec![Step::Wait(60), Step::Go(GameState::Hearth), Step::Wait(60)];
    steps.extend([
        Step::Visit(NpcId::SparkBowl),
        Step::Arrive,
        Step::Wait(SETTLE),
        shot("bowl"),
        Step::Go(GameState::EmberVale),
        Step::Wait(SETTLE),
        shot("vale"),
        Step::FlyItself(true),
    ]);
    for lap in 0..3 {
        steps.extend([Step::Wait(150), shot(&format!("flight-{lap}"))]);
    }
    steps.extend([
        Step::Wait(2_100),
        shot("landed"),
        Step::FlyItself(false),
        Step::Go(GameState::Hearth),
        Step::Wait(SETTLE),
        Step::Visit(NpcId::SparkBowl),
        Step::Arrive,
        Step::Wait(SETTLE),
        shot("bowl-rests"),
        Step::Played,
        Step::Go(GameState::Settings),
        Step::Wait(20),
        Step::Go(GameState::Hearth),
        Step::Wait(240),
        shot("at-home"),
        Step::Go(GameState::Dragons),
        Step::Wait(40),
    ]);
    steps.extend([shot("dragons"), Step::Wait(10)]);
    steps
}

/// Out of the camp along the torch-lit path to the cliff (#447).
fn cliff() -> Vec<Step> {
    let shot = |name: &str| Step::Shot(format!("cliff-{name}"));
    let mut steps = vec![Step::Go(GameState::Hearth), Step::Wait(60)];
    // Back to the fire, for one who comes from the undercity.
    steps.extend([Step::Head(PlaceId::Hearth), Step::Arrive]);
    steps.extend([Step::Stroll(36.0, -22.0), Step::Stroll(100.0, -6.0)]);
    let trail = emberbound_domain::hub::HubTable::shipped().trail;
    for (index, &(x, y)) in trail.path.iter().enumerate().skip(1) {
        steps.extend([Step::Stroll(x, y), shot(&format!("path-{index}"))]);
    }
    steps.extend([Step::Wait(25), shot("coming-out"), Step::Wait(200), shot("credits"), Step::Wait(10)]);
    steps
}

/// The Forge's skill tree (#423): untouched, then with a build half grown,
/// as it opens and seen whole.
fn forge() -> Vec<Step> {
    use ForgeNode::*;
    let shot = |name: &str| Step::Shot(format!("forge-{name}"));
    let buy = [
        BladeEdge,
        BladeHaste,
        Whetstone,
        HearthVigor,
        EmberSpark,
        EmberPull,
        EmberCoin,
        WyrmBond,
        EmberLore,
        EmberPurse,
        GoldenHoard,
        EmberWing,
        DragonsPact,
    ];
    let mut steps =
        vec![Step::Wait(60), Step::Go(GameState::Forge), Step::Wait(40), shot("new"), Step::Played];
    steps.push(Step::Send(buy.into_iter().map(|node| Command::TakeForgeNode { node }).collect()));
    steps.extend([Step::Wait(60), shot("grown"), Step::Wheel(-1.0), Step::Wait(5), Step::Wheel(-1.0)]);
    steps.extend([Step::Wait(20), shot("whole"), Step::Wait(10)]);
    steps
}

/// Heroes in skins of other colours: in the Shop, on the skins' own screen,
/// in the camp on the way back and in a run.
fn looks() -> Vec<Step> {
    use emberbound_domain::looks::{Dye, Skin};
    let mut steps = vec![Step::Wait(60), Step::Played];
    for (skin, dye) in [
        (Skin::SkyWolf, Some(Dye::Rose)),
        (Skin::StormKam, Some(Dye::Jade)),
        (Skin::CaveBear, Some(Dye::Frost)),
        (Skin::MoonWyrm, None),
    ] {
        let shot = |screen: &str| Step::Shot(format!("looks-{}-{screen}", skin.slug()));
        steps.extend([Step::Dress(skin, dye), Step::Go(GameState::Shop), Step::Wait(40), shot("shop")]);
        steps.extend([Step::Go(GameState::Skins), Step::Wait(40), shot("skins")]);
        steps.extend([Step::Go(GameState::Hearth), Step::Wait(60), shot("camp"), Step::Wait(3)]);
    }
    steps.extend([
        Step::Send(vec![Command::StartRun { seed: Some(7) }]),
        Step::Reach(GameState::InRun),
        Step::Wait(60),
        Step::Shot("looks-run".into()),
        Step::Wait(10),
    ]);
    steps
}

/// The world while the window changes size (#433): the camp a phone opens
/// into as it turns and goes fullscreen, then a run.
fn resize() -> Vec<Step> {
    let shot = |name: &str| Step::Shot(format!("resize-{name}"));
    vec![
        Step::Reach(GameState::Hearth),
        Step::Wait(3),
        Step::Resize(800, 400),
        Step::Wait(60),
        shot("camp-at-once"),
        Step::Wait(5),
        Step::Resize(720, 380),
        Step::Wait(60),
        shot("camp-later"),
        Step::Wait(5),
        Step::Send(vec![Command::StartRun { seed: Some(7) }]),
        Step::Reach(GameState::InRun),
        Step::Wait(20),
        Step::Resize(700, 360),
        Step::Wait(40),
        shot("run"),
        Step::Wait(10),
    ]
}

/// The pause (its card, then the settings over the run), on a touch screen.
fn pause() -> Vec<Step> {
    let shot = |name: &str| Step::Shot(format!("pause-{name}"));
    vec![
        Step::Wait(60),
        Step::Touch,
        Step::Send(vec![Command::StartRun { seed: Some(11) }, Command::SpawnHorde { count: 24 }]),
        Step::Reach(GameState::InRun),
        // Not long: on a slow machine the horde slays a hero who only stands.
        Step::Wait(50),
        Step::Send(vec![Command::Pause]),
        Step::Wait(30),
        shot("card"),
        Step::Pause(PauseScreen::Settings),
        Step::Wait(30),
        shot("settings"),
        Step::Pause(PauseScreen::Card),
        Step::Wait(30),
        // The same in Turkish, picked right there over the run.
        Step::Pause(PauseScreen::Settings),
        Step::Speak(Lang::Tr),
        Step::Wait(30),
        shot("settings-tr"),
        Step::Pause(PauseScreen::Card),
        Step::Wait(30),
        shot("card-tr"),
        Step::Speak(Lang::En),
        // A boss's fall has left an objective to trade (#708).
        Step::Send(vec![Command::Resume]),
        Step::Wait(5),
        Step::Trade,
        Step::Send(vec![Command::Pause]),
        Step::Wait(30),
        shot("trade"),
        Step::Pause(PauseScreen::Swap),
        Step::Wait(30),
        shot("trade-pick"),
        Step::Pause(PauseScreen::Card),
        Step::Wait(10),
    ]
}

/// The map: the minimap and the edge pointers in a fight, then the
/// large map over it, on a touch screen: in the woods, on snow (in Turkish)
/// and in the marsh.
fn map() -> Vec<Step> {
    let shot = |name: String| Step::Shot(format!("map-{name}"));
    let walk = Intent { movement: (0.8, 0.3), attack: true, ..default() };
    let mut steps = vec![Step::Wait(60), Step::Touch];
    for (realm, lang) in
        [(RealmId::Emberwood, Lang::En), (RealmId::Frostfang, Lang::Tr), (RealmId::Marsh, Lang::En)]
    {
        steps.extend([
            Step::Go(GameState::MainMenu),
            Step::Speak(lang),
            Step::Wait(20),
            Step::Clear,
            Step::Send(vec![
                Command::SetLoadout { hero: HeroId::Warrior, weapon: None, dragon: DragonId::Cinder, realm },
                Command::StartRun { seed: Some(11) },
            ]),
            Step::Reach(GameState::InRun),
            Step::Send(vec![Command::Hold { intent: walk, ticks: 200 }, Command::SpawnHorde { count: 24 }]),
            Step::Wait(150),
            shot(format!("{}-hud", realm.slug())),
            Step::Pause(PauseScreen::Map),
            Step::Send(vec![Command::Pause]),
            // All of its ground is worked out a few chunks a frame.
            Step::Wait(90),
            shot(format!("{}-large", realm.slug())),
            Step::Send(vec![Command::Resume]),
            Step::Wait(20),
        ]);
    }
    steps.push(Step::Speak(Lang::En));
    steps
}

/// The objectives to find on the ground, as a phone shows them: in the woods,
/// and in the marsh in Turkish.
fn goals() -> Vec<Step> {
    let shot = |name: String| Step::Shot(format!("goals-{name}"));
    let mut steps = vec![Step::Wait(60), Step::Touch, Step::FindsNear];
    for (realm, lang) in [(RealmId::Emberwood, Lang::En), (RealmId::Marsh, Lang::Tr)] {
        steps.extend([
            Step::Go(GameState::MainMenu),
            Step::Speak(lang),
            Step::Wait(20),
            Step::Clear,
            Step::Send(vec![
                Command::SetLoadout { hero: HeroId::Warrior, weapon: None, dragon: DragonId::Cinder, realm },
                Command::StartRun { seed: Some(11) },
            ]),
            Step::Reach(GameState::InRun),
            Step::Wait(80),
            shot(format!("{}-hud", realm.slug())),
            Step::Pause(PauseScreen::Map),
            Step::Send(vec![Command::Pause]),
            Step::Wait(90),
            shot(format!("{}-large", realm.slug())),
            Step::Send(vec![Command::Resume]),
            Step::Wait(20),
        ]);
    }
    steps.push(Step::Speak(Lang::En));
    steps
}

/// The hunt (#567, #610): each of a lair's three challenges, the morsel, the
/// dragon fed, a meal that would put out the oldest power, and the lairs on
/// the map. They lie as `scenarios/lair_*.ron` say.
fn hunt() -> Vec<Step> {
    let shot = |name: &str| Step::Shot(format!("hunt-{name}"));
    let go = |x: f32, y: f32| Step::Send(vec![Command::Teleport { pos: (x, y) }, Command::Heal]);
    let win = || Step::Send(vec![Command::SmiteMonsters, Command::Heal]);
    // A level-up's offer freezes the fight until it is answered.
    let pick = || Step::Send(vec![Command::ChooseBoon { index: 0 }; 2]);
    let start = |seed: u64| {
        let loadout = Command::SetLoadout {
            hero: HeroId::Warrior,
            weapon: None,
            dragon: DragonId::Cinder,
            realm: RealmId::Emberwood,
        };
        [
            Step::Go(GameState::MainMenu),
            Step::Wait(20),
            Step::Clear,
            Step::Send(vec![loadout, Command::StartRun { seed: Some(seed) }]),
            Step::Reach(GameState::InRun),
            Step::Wait(60),
        ]
    };
    let mut steps = vec![Step::Wait(60), Step::LairsAwake];
    // A giant goblin's.
    steps.extend(start(3));
    steps.extend([
        shot("start"),
        go(-482.0, -648.0),
        Step::Wait(50),
        shot("lair"),
        go(-440.0, -648.0),
        Step::Wait(35),
        shot("giant"),
        win(),
        Step::Wait(30),
        shot("morsel"),
        go(-392.0, -648.0),
        Step::Wait(30),
        pick(),
        Step::Wait(75),
        shot("fed"),
    ]);
    // Bats' ground to hold, and a slime that runs.
    steps.extend(start(1));
    steps.extend([
        go(-936.0, -152.0),
        Step::Wait(240),
        go(-936.0, -152.0),
        Step::Wait(20),
        shot("hold"),
        Step::Pause(PauseScreen::Map),
        Step::Send(vec![Command::Pause]),
        Step::Wait(90),
        shot("map"),
        Step::Send(vec![Command::Resume]),
        Step::Wait(20),
        Step::Speak(Lang::Tr),
        Step::Fed(vec![Meal::Goblin, Meal::Wyrmling]),
        go(808.0, -488.0),
        Step::Wait(50),
        shot("runaway-tr"),
        win(),
        pick(),
        Step::Wait(150),
        shot("replaces-tr"),
        Step::Speak(Lang::En),
    ]);
    steps
}

/// A lair of every other realm (#580) and the dragon friend eating there and
/// growing (#581), a few pictures of each: the giants' of the scenarios
/// `hunt_*.ron`.
fn feast() -> Vec<Step> {
    let go = |x: f32, y: f32| Step::Send(vec![Command::Teleport { pos: (x, y) }, Command::Heal]);
    // An offer of kut freezes the fight; an answer can come too early.
    let picked = || {
        let answer = || [Step::Send(vec![Command::ChooseBoon { index: 0 }; 8]), Step::Wait(2)];
        (0..3).flat_map(move |_| answer())
    };
    let mut steps = vec![Step::Wait(60), Step::LairsAwake];
    for (name, realm, dragon, (x, y)) in [
        ("buzkar", RealmId::Frostfang, DragonId::Cinder, (-712.0, -936.0)),
        ("kumsar", RealmId::Sunscar, DragonId::Rime, (-392.0, -648.0)),
        ("sazkara", RealmId::Marsh, DragonId::Volta, (-616.0, -568.0)),
        ("kulzar", RealmId::Caldera, DragonId::Mossback, (-728.0, -952.0)),
    ] {
        let shot = |part: &str| Step::Shot(format!("feast-{name}-{part}"));
        steps.extend([
            Step::Go(GameState::MainMenu),
            Step::Wait(20),
            Step::Clear,
            Step::Send(vec![
                Command::SetLoadout { hero: HeroId::Warrior, weapon: None, dragon, realm },
                Command::StartRun { seed: Some(3) },
            ]),
            Step::Reach(GameState::InRun),
            Step::Wait(60),
            go(x - 40.0, y),
            Step::Wait(30),
            shot("giant"),
            Step::Send(vec![Command::SmiteMonsters, Command::Heal]),
            Step::Wait(30),
        ]);
        steps.extend(picked());
        // Beside the morsel, so that it shows.
        steps.push(go(x - 9.0, y - 9.0));
        for part in ["swoop", "bite", "bites", "gulp", "swell", "fed"] {
            // The guards' embers may bring another offer.
            steps.extend([Step::Wait(8), Step::Send(vec![Command::ChooseBoon { index: 0 }; 2])]);
            steps.extend([Step::Wait(4), shot(part)]);
        }
    }
    // Grown up at once; it shows when the kut are picked.
    steps.extend([Step::Wait(60), Step::Send(vec![Command::GrantEmbers { amount: 400 }, Command::Heal])]);
    steps.push(Step::Wait(5));
    steps.extend(picked());
    for frame in 1..=7 {
        steps.extend([Step::Wait(9), Step::Shot(format!("feast-grows-{frame}"))]);
    }
    steps
}

/// The dragon friend picks the hero up and carries them (#591), one after
/// another at each of its two larger sizes.
fn ride() -> Vec<Step> {
    let run = |x: f32, y: f32| {
        let intent = Intent { movement: (x, y), attack: true, ..default() };
        Step::Send(vec![Command::SmiteMonsters, Command::Heal, Command::Hold { intent, ticks: 600 }])
    };
    let mut steps = Vec::new();
    for (name, hero, dragon, embers) in [
        ("kivo", HeroId::Warrior, DragonId::Cinder, 120),
        ("buzhan", HeroId::Duelist, DragonId::Rime, 900),
        ("yosun", HeroId::Ranger, DragonId::Mossback, 900),
        ("karanu", HeroId::Wyrmcaller, DragonId::Umbra, 120),
    ] {
        steps.extend([
            Step::Go(GameState::MainMenu),
            Step::Wait(20),
            Step::Clear,
            Step::Send(vec![
                Command::SetLoadout { hero, weapon: None, dragon, realm: RealmId::Emberwood },
                Command::StartRun { seed: Some(1) },
            ]),
            Step::Reach(GameState::InRun),
            Step::Wait(30),
            Step::Send(vec![Command::GrantEmbers { amount: embers }]),
        ]);
        for _ in 0..12 {
            steps.extend([Step::Send(picks()), Step::Wait(3)]);
        }
        steps.extend([Step::Clear, run(1.0, 0.0)]);
        steps.push(Step::Wait(115));
        for shot in 1..=7 {
            steps.extend([Step::Wait(10), Step::Shot(format!("ride-{name}-{shot}"))]);
        }
        steps.extend([Step::Clear, run(-0.4, -1.0), Step::Wait(60), Step::Shot(format!("ride-{name}-back"))]);
        steps.push(Step::Clear);
    }
    steps
}

/// What the heroes do now and then: each flinches from a blow, makes their
/// signature move and falls, a picture every few frames.
fn deeds() -> Vec<Step> {
    let mut steps = vec![Step::Wait(60)];
    for (name, hero) in [
        ("tamrin", HeroId::Warrior),
        ("tozgun", HeroId::Ranger),
        ("odhan", HeroId::Emberseer),
        ("yildra", HeroId::Duelist),
        ("taskurt", HeroId::Bastion),
        ("evrenya", HeroId::Wyrmcaller),
    ] {
        let start = || {
            [
                Step::Go(GameState::MainMenu),
                Step::Wait(20),
                Step::Clear,
                Step::Send(vec![
                    Command::SetLoadout {
                        hero,
                        weapon: None,
                        dragon: DragonId::Cinder,
                        realm: RealmId::Emberwood,
                    },
                    Command::StartRun { seed: Some(1) },
                ]),
                Step::Reach(GameState::InRun),
            ]
        };
        steps.extend(start());
        steps.extend([Step::Wait(150), Step::Send(vec![Command::SmiteMonsters]), Step::Hurt(5.0)]);
        let shots = |deed: &'static str, count: usize, apart: u32| {
            (1..=count).flat_map(move |i| [Step::Wait(apart), Step::Shot(format!("{name}-{deed}-{i}"))])
        };
        steps.extend(shots("flinch", 3, 3));
        steps.push(Step::Wait(60));
        let dash = Intent { movement: (1.0, 0.0), dash: true, ..default() };
        steps.push(Step::Send(vec![Command::SmiteMonsters, Command::Hold { intent: dash, ticks: 14 }]));
        steps.extend(shots("dash", 6, 2));
        // Past the mercy of the blow before.
        steps.extend([Step::Wait(60), Step::Clear, Step::Hurt(100_000.0)]);
        steps.extend(shots("fall", 9, 5));
        // In the thick of a horde, seen through whoever covers them: in a run
        // of its own, whose boons could save them from the fall.
        steps.extend(start());
        steps.extend([Step::Wait(60), Step::Send(vec![Command::SpawnHorde { count: 60 }])]);
        for shot in 1..=6 {
            steps.extend([
                Step::Send(vec![Command::Heal]),
                Step::Wait(25),
                Step::Shot(format!("{name}-crowd-{shot}")),
            ]);
        }
        steps.push(Step::Wait(10));
    }
    steps
}

/// A horde of every realm closing in (#598), then the halls their statues
/// stand in.
fn foes() -> Vec<Step> {
    let mut steps = vec![Step::Wait(60), Step::Played];
    for &realm in RealmId::ALL {
        steps.extend([
            Step::Go(GameState::MainMenu),
            Step::Wait(20),
            Step::Clear,
            Step::Send(vec![
                Command::SetLoadout { hero: HeroId::Warrior, weapon: None, dragon: DragonId::Cinder, realm },
                Command::StartRun { seed: Some(5) },
            ]),
            Step::Reach(GameState::InRun),
            Step::Wait(30),
            Step::Send(vec![Command::SpawnHorde { count: 60 }]),
        ]);
        for shot in 1..=3 {
            steps.extend([
                Step::Wait(40),
                Step::Send(vec![Command::Heal]),
                Step::Shot(format!("foes-{realm:?}-{shot}").to_lowercase()),
            ]);
        }
        steps.push(Step::Clear);
    }
    steps.extend([
        Step::Go(GameState::Undercity),
        Step::Wait(40),
        Step::Shot("foes-hall".into()),
        Step::Wait(10),
    ]);
    steps
}

/// Foes knocked into each other and dragon duets (#556, #557): a horde under
/// heavy blows, a picture every few steps.
fn clash() -> Vec<Step> {
    let mut steps = vec![
        Step::Go(GameState::MainMenu),
        Step::Wait(20),
        Step::Clear,
        Step::Send(vec![
            Command::SetLoadout {
                hero: HeroId::Warrior,
                weapon: None,
                dragon: DragonId::Cinder,
                realm: RealmId::Emberwood,
            },
            Command::StartRun { seed: Some(1) },
        ]),
        Step::Reach(GameState::InRun),
        Step::Wait(30),
        Step::Send(vec![Command::SpawnHorde { count: 25 }]),
    ];
    for shot in 1..=16 {
        steps.extend([fighting(14), Step::Wait(12), Step::Send(picks()), Step::Wait(2)]);
        steps.push(Step::Shot(format!("clash-{shot:02}")));
    }
    steps.push(Step::Wait(10));
    steps
}

/// Sunset and night in every realm (#619), over a horde.
fn day() -> Vec<Step> {
    let mut steps = Vec::new();
    for &realm in RealmId::ALL {
        steps.extend([
            Step::Go(GameState::MainMenu),
            Step::Wait(20),
            Step::Clear,
            Step::Send(vec![
                Command::SetLoadout { hero: HeroId::Warrior, weapon: None, dragon: DragonId::Cinder, realm },
                Command::StartRun { seed: Some(1) },
            ]),
            Step::Reach(GameState::InRun),
            Step::Wait(30),
        ]);
        for (name, seconds) in [("sunset", 600.0), ("night", 1_000.0)] {
            steps.push(Step::Aged(seconds));
            // The hour takes some seconds to come round.
            for _ in 0..10 {
                steps.extend([fighting(30), Step::Wait(45), Step::Send(picks())]);
            }
            steps.extend([
                Step::Send(vec![Command::Heal, Command::SpawnHorde { count: 14 }]),
                Step::Wait(30),
                Step::Shot(format!("day-{}-{name}", format!("{realm:?}").to_lowercase())),
            ]);
        }
    }
    steps.push(Step::Wait(10));
    steps
}

/// The wishing tree (#615): from afar, by a ribbon as it is tied, and the
/// cloth the hero wears then.
fn wishes() -> Vec<Step> {
    vec![
        Step::Go(GameState::MainMenu),
        Step::Wait(20),
        Step::Clear,
        Step::Send(vec![
            Command::SetLoadout {
                hero: HeroId::Warrior,
                weapon: None,
                dragon: DragonId::Cinder,
                realm: RealmId::Emberwood,
            },
            Command::StartRun { seed: Some(3) },
        ]),
        Step::Reach(GameState::InRun),
        Step::Wait(30),
        Step::Send(vec![Command::PlantTree]),
        Step::Wait(20),
        Step::ToTree { off: 40.0 },
        Step::Wait(40),
        Step::Shot("wish-found".into()),
        // Until the banner is gone, which hides the ribbon's words.
        Step::Send(vec![Command::SmiteMonsters, Command::Heal]),
        Step::Wait(200),
        Step::Send(picks()),
        // Nobody by who would push the hero out of the ring.
        Step::Send(vec![Command::SmiteMonsters]),
        Step::ToTree { off: 14.0 },
        Step::Wait(60),
        Step::Shot("wish-ribbon".into()),
        Step::Wait(130),
        Step::Send(vec![Command::Heal]),
        Step::Shot("wish-tied".into()),
        // Out of the tall grass, until the banner is gone.
        Step::Aside(Vec2::new(-26.0, -26.0)),
        Step::Send(vec![Command::SmiteMonsters]),
        Step::Wait(150),
        Step::Shot("wish-worn".into()),
        // A run starts only from outside one.
        Step::Go(GameState::MainMenu),
        Step::Wait(20),
        Step::Clear,
        // The balbal (#627): the stone, and the shade beside it.
        Step::Fallen(WeaponId::Longbow),
        Step::Send(vec![Command::StartRun { seed: Some(3) }]),
        Step::Reach(GameState::InRun),
        Step::Wait(30),
        Step::Send(vec![Command::SetBalbal]),
        Step::Wait(20),
        Step::ToStone { off: 60.0 },
        Step::Wait(40),
        Step::Shot("balbal-found".into()),
        Step::ToStone { off: 24.0 },
        Step::Wait(30),
        Step::Shot("balbal-shade".into()),
        // The wild herd (#633): its track, and the horses.
        Step::Go(GameState::MainMenu),
        Step::Wait(20),
        Step::Clear,
        Step::Send(vec![Command::StartRun { seed: Some(3) }]),
        Step::Reach(GameState::InRun),
        Step::Wait(30),
        Step::Send(vec![Command::CallHerd, Command::SpawnHorde { count: 14 }]),
        Step::HerdAt(1.6),
        Step::Shot("herd-track".into()),
        Step::HerdAt(3.1),
        Step::Shot("herd-1".into()),
        Step::HerdAt(3.6),
        Step::Shot("herd-2".into()),
        Step::HerdAt(4.1),
        Step::Shot("herd-3".into()),
        Step::Wait(10),
    ]
}

/// The weather of every realm (#608), at its full strength over a horde.
fn weather() -> Vec<Step> {
    let mut steps = Vec::new();
    for &realm in RealmId::ALL {
        steps.extend([
            Step::Go(GameState::MainMenu),
            Step::Wait(20),
            Step::Clear,
            Step::Send(vec![
                Command::SetLoadout { hero: HeroId::Warrior, weapon: None, dragon: DragonId::Cinder, realm },
                Command::StartRun { seed: Some(1) },
            ]),
            Step::Reach(GameState::InRun),
            Step::Wait(30),
            Step::Send(vec![Command::BringWeather, Command::SpawnHorde { count: 14 }]),
        ]);
        for shot in 1..=5 {
            for _ in 0..3 {
                steps.extend([fighting(14), Step::Wait(16), Step::Send(picks())]);
            }
            steps.push(Step::Wait(2));
            steps.push(Step::Shot(format!("weather-{}-{shot}", format!("{realm:?}").to_lowercase())));
        }
    }
    steps.push(Step::Wait(10));
    steps
}

/// A run staged for the store page: the hero walks and fights until the hint
/// at the foot of the screen is gone, then a horde comes.
fn staged(hero: HeroId, dragon: DragonId, realm: RealmId, boons: &[Boon]) -> Vec<Step> {
    let mut steps = vec![
        Step::Go(GameState::MainMenu),
        Step::Wait(20),
        Step::Clear,
        Step::Send(vec![
            Command::SetLoadout { hero, weapon: None, dragon, realm },
            Command::StartRun { seed: Some(7) },
        ]),
        Step::Reach(GameState::InRun),
        Step::Send(boons.iter().map(|&boon| Command::GrantBoon { boon }).collect()),
    ];
    for _ in 0..16 {
        steps.extend([fighting(55), Step::Wait(60), Step::Send(picks())]);
    }
    steps
}

/// The hero walks slowly and strikes, for so many ticks.
fn fighting(ticks: u32) -> Step {
    let intent = Intent { movement: (0.35, 0.1), attack: true, ..default() };
    Step::Send(vec![Command::Heal, Command::Hold { intent, ticks }])
}

/// Has a run that stopped for a boon or a fallen hero go on, so a step that
/// waits for something in it never waits for good.
fn keep_fighting(world: &mut World) {
    let answer = match world.get_resource::<State<RunPhase>>().map(|phase| *phase.get()) {
        Some(RunPhase::ChoosingBoon) => Command::ChooseBoon { index: 0 },
        Some(RunPhase::Fallen) => Command::Revive,
        _ => return,
    };
    world.resource_mut::<CommandQueue>().push_back(answer);
}

/// Answers the offers of a few level-ups.
fn picks() -> Vec<Command> {
    vec![Command::ChooseBoon { index: 0 }; 6]
}

/// A horde slain at once, which lures the next boss, and time for it to come.
fn lure() -> [Step; 8] {
    let slay = || Step::Send(vec![Command::SpawnHorde { count: 60 }, Command::SmiteMonsters, Command::Heal]);
    [
        slay(),
        Step::Wait(60),
        Step::Send(picks()),
        slay(),
        Step::Wait(60),
        Step::Send(picks()),
        Step::Wait(60),
        Step::Send(picks()),
    ]
}

/// The store page's scenes, in the order the page shows them.
fn store(lang: Lang) -> Vec<Step> {
    let shot = |name: &str| Step::Shot(format!("store-{name}"));
    // The offer of a level just won would hide the fight: answered first,
    // and once more, as an answer can be too early.
    let clear = |name: &str| {
        let answered = || [Step::Send(picks()), Step::Wait(3)];
        answered().into_iter().chain(answered()).chain([Step::Shot(format!("store-{name}"))])
    };
    let horde = |count| Step::Send(vec![Command::Heal, Command::SpawnHorde { count }]);
    let mut steps = vec![Step::Wait(120), Step::Touch, Step::Played, Step::Speak(lang), Step::BossesSoon];

    // The Scorpion Queen, in the open desert.
    let kivo = [Boon::KinshipOfWyrms, Boon::TwinFlame];
    steps.extend(staged(HeroId::Warrior, DragonId::Cinder, RealmId::Sunscar, &kivo));
    steps.extend(lure());
    // Healed often: the queen and the horde are more than she can stand.
    let stand = Intent { attack: true, ..default() };
    for _ in 0..12 {
        steps.push(Step::Send(vec![
            Command::Revive,
            Command::Heal,
            Command::Hold { intent: stand, ticks: 14 },
        ]));
        steps.push(Step::Wait(16));
    }
    steps.extend(clear("boss"));

    // A crowd in the snow, in the marsh and by the lava.
    for (name, hero, dragon, realm) in [
        ("snow", HeroId::Emberseer, DragonId::Cinder, RealmId::Frostfang),
        ("marsh", HeroId::Ranger, DragonId::Volta, RealmId::Marsh),
        ("lava", HeroId::Bastion, DragonId::Rime, RealmId::Caldera),
    ] {
        steps.extend(staged(hero, dragon, realm, &[Boon::Wildfire, Boon::EmberHalo]));
        steps.extend([horde(26), fighting(100), Step::Wait(85)]);
        steps.extend(clear(name));
    }

    // The hunt: the dragon fed twice, so that it mixes two powers.
    let go = |x: f32, y: f32| Step::Send(vec![Command::Teleport { pos: (x, y) }, Command::Heal]);
    steps.extend([
        Step::LairsAwake,
        Step::Go(GameState::MainMenu),
        Step::Wait(20),
        Step::Clear,
        Step::Send(vec![
            Command::SetLoadout {
                hero: HeroId::Duelist,
                weapon: None,
                dragon: DragonId::Cinder,
                realm: RealmId::Emberwood,
            },
            Command::StartRun { seed: Some(3) },
        ]),
        Step::Reach(GameState::InRun),
    ]);
    for _ in 0..14 {
        steps.extend([fighting(55), Step::Wait(60), Step::Send(picks())]);
    }
    steps.extend([Step::Fed(vec![Meal::Slime, Meal::Bat]), go(-440.0, -648.0), Step::Wait(45)]);
    steps.extend(clear("hunt"));

    // A level-up's offer, over the fight.
    steps.extend([
        Step::Send(vec![Command::GrantEmbers { amount: 400 }, Command::Heal]),
        Step::Wait(40),
        shot("kut"),
        Step::Clear,
        Step::Go(GameState::Hearth),
        Step::Wait(100),
        shot("camp"),
        Step::Go(GameState::Heroes),
        Step::Wait(40),
        shot("heroes"),
        Step::Wait(10),
    ]);
    steps
}

/// The language the store page's pictures are taken in.
fn store_lang() -> Lang {
    if std::env::var("SHOTS_LANG").is_ok_and(|lang| lang == "tr") { Lang::Tr } else { Lang::En }
}

/// Every boss of a realm, one after another, a picture every few frames of a
/// fight the hero is winning.
fn promo_bosses(hero: HeroId, dragon: DragonId, realm: RealmId, bosses: usize) -> Vec<Step> {
    let mut steps = vec![
        Step::Wait(120),
        Step::Touch,
        Step::Played,
        Step::Speak(store_lang()),
        Step::BossesSoon,
    ];
    let kut = [Boon::KinshipOfWyrms, Boon::TwinFlame, Boon::Wildfire, Boon::EmberHalo];
    steps.extend(staged(hero, dragon, realm, &kut));
    steps.push(Step::Send(vec![Command::GrantEmbers { amount: 500 }, Command::Heal]));
    for _ in 0..12 {
        steps.extend([Step::Send(picks()), Step::Wait(4)]);
    }
    for boss in 1..=bosses {
        steps.extend(lure());
        steps.extend(lure());
        // The words that announce it go first.
        for frame in 0..22 {
            let sway = if frame % 4 < 2 { 0.5 } else { -0.5 };
            let intent = Intent { movement: (sway, 0.2), attack: true, ..default() };
            steps.extend([
                Step::Send(vec![Command::Revive, Command::Heal, Command::Hold { intent, ticks: 12 }]),
                Step::Send(picks()),
                Step::Wait(12),
            ]);
            if frame >= 7 && frame % 2 == 1 {
                steps.extend([Step::Send(picks()), Step::Wait(2)]);
                steps.push(Step::Shot(format!("boss-{realm:?}-{boss}-{frame}").to_lowercase()));
            }
        }
        steps.extend([Step::Send(vec![Command::SmiteDragon, Command::Heal]), Step::Wait(150)]);
        steps.extend([Step::Send(picks()), Step::Wait(20), Step::Send(picks()), Step::Wait(20)]);
    }
    steps.push(Step::Wait(10));
    steps
}

/// The camp, its daily board and the dragon meadow.
fn promo_camp() -> Vec<Step> {
    let shot = |name: &str| Step::Shot(format!("camp-{name}"));
    let mut steps = vec![
        Step::Wait(120),
        Step::Touch,
        Step::Played,
        Step::Known,
        Step::Speak(store_lang()),
        Step::Go(GameState::MainMenu),
        Step::Wait(20),
        Step::Go(GameState::Hearth),
        Step::Wait(100),
        Step::Progress,
        // The badges just won go first.
        Step::Wait(900),
        shot("wide"),
        Step::Visit(NpcId::NoticeBoard),
        Step::Arrive,
        Step::Wait(700),
        shot("board"),
        Step::Visit(NpcId::DragonKeeper),
        Step::Arrive,
        Step::Wait(SETTLE),
        shot("keeper"),
        Step::Head(PlaceId::Meadow),
        Step::Arrive,
        Step::Wait(SETTLE),
    ];
    for frame in 1..=12 {
        steps.extend([shot(&format!("meadow-{frame}")), Step::Wait(70)]);
    }
    for (state, name) in [
        (GameState::Dragons, "dragons"),
        (GameState::Heroes, "heroes"),
        (GameState::Realms, "realms"),
        (GameState::Equipment, "equipment"),
        (GameState::Ranking, "ranking"),
        (GameState::Undercity, "undercity"),
    ] {
        steps.extend([Step::Go(state), Step::Wait(60), shot(name)]);
    }
    steps.push(Step::Wait(10));
    steps
}

/// The dragon friends: a flight with each, and the hero carried by them.
fn promo_dragons() -> Vec<Step> {
    let mut steps = vec![
        Step::Wait(120),
        Step::Touch,
        Step::Played,
        Step::Known,
        Step::Speak(store_lang()),
    ];
    steps.extend(areas());
    steps.extend(ride());
    steps.push(Step::Wait(10));
    steps
}

/// Each tab of the settings, its name followed by `suffix`.
fn settings(suffix: &str) -> Vec<Step> {
    let mut steps = vec![Step::Go(GameState::Settings), Step::Wait(40)];
    for tab in SettingsTab::ALL {
        let name = format!("menu-settings-{tab:?}{suffix}").to_lowercase();
        steps.extend([Step::Tab(tab), Step::Wait(20), Step::Shot(name)]);
    }
    steps
}

fn today() -> u32 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| day_of(since.as_secs()))
}

/// A server with a day's ranking to show, the same every time.
struct FullRanking;

impl Line for FullRanking {
    fn post(&mut self, _: String) {}

    fn answer(&mut self) -> Option<Result<String, ()>> {
        let mut answer = format!(
            "day {}\nleague {}\nplayers 128\nyou 17 3.5.42 1240 frostfang 431\n",
            today(),
            RealmId::ALL.len()
        );
        for rank in 1..=10_u64 {
            let name = RankName::from_roll(rank * 977).to_text();
            let realm = RealmId::ALL[(rank % RealmId::ALL.len() as u64) as usize].slug();
            answer += &format!("row {rank} {name} {} {realm} 900\n", 9_800 - rank * 731);
            if rank == 3 {
                answer += &format!("champion 1 {name} 8450 {realm} 900\ncrown {name}\n");
            }
        }
        Some(Ok(answer))
    }
}

/// A phone's game service nobody has linked yet, so that the screens offer it.
struct UnlinkedGames;

impl GameService for UnlinkedGames {
    fn service(&self) -> Service {
        Service::PlayGames
    }

    fn sign_in(&mut self, _: bool) {}

    fn signed_in(&mut self) -> SignIn {
        SignIn::Out
    }

    fn report(&mut self, _: &[Mark]) {}

    fn show(&mut self) {}
}

/// Every menu screen, its name followed by `suffix`.
fn menus(suffix: &str) -> Vec<Step> {
    let screens = [
        (GameState::Heroes, "heroes"),
        (GameState::Dragons, "dragons"),
        (GameState::Realms, "realms"),
        (GameState::Equipment, "equipment"),
        (GameState::Forge, "forge"),
        (GameState::Records, "records"),
        (GameState::Achievements, "achievements"),
        (GameState::Ranking, "ranking"),
        (GameState::Scrolls, "scrolls"),
        (GameState::Undercity, "undercity"),
        (GameState::EmberVale, "vale"),
        (GameState::Shop, "shop"),
        (GameState::Skins, "skins"),
        (GameState::Potions, "potions"),
        (GameState::Licences, "licences"),
    ];
    let shot = |(state, name)| [Step::Go(state), Step::Wait(40), Step::Shot(format!("menu-{name}{suffix}"))];
    screens.into_iter().flat_map(shot).collect()
}

/// The screens with the most text in Turkish, whose words are often longer
/// (#519): the menus, the level-up cards and the ends of a run.
fn turkish() -> Vec<Step> {
    let mut steps = vec![Step::Speak(Lang::Tr), Step::Go(GameState::MainMenu), Step::Wait(40)];
    steps.push(Step::Shot("menu-main-tr".into()));
    for (page, name) in [
        (GuidePage::Story(3), "story"),
        (GuidePage::Meet(NpcId::DragonKeeper), "introduction"),
        (GuidePage::Topic(Topic::Fight), "guide"),
    ] {
        // The first scene's backdrop waits for its shader.
        steps.extend([Step::Guide(Some(page)), Step::Wait(40), Step::Shot(format!("camp-{name}-tr"))]);
    }
    steps.extend([Step::Guide(None), Step::Wait(5)]);
    for (rank, name) in [(1, "first"), (3, "third")] {
        steps.extend([
            Step::Finished(Some(rank)),
            Step::Wait(40),
            Step::Shot(format!("camp-prize-{name}-tr")),
        ]);
        // The ranking's screen with a prize still to take.
        if rank == 3 {
            let shot = Step::Shot("menu-ranking-prize-tr".into());
            steps.extend([Step::Go(GameState::Ranking), Step::Wait(40), shot]);
            steps.extend([Step::Finished(None), Step::Go(GameState::MainMenu), Step::Wait(40)]);
        }
        steps.extend([Step::Finished(None), Step::Guide(None), Step::Wait(5)]);
    }
    steps.extend(menus("-tr"));
    steps.extend(settings("-tr"));
    // The fullest ranking, with its text as large as it gets.
    steps.extend([Step::SmallText(TextSize::Large), Step::Go(GameState::Ranking), Step::Wait(40)]);
    steps.push(Step::Shot("menu-ranking-large-tr".into()));
    steps.extend([Step::Finished(Some(3)), Step::Wait(20)]);
    steps.push(Step::Shot("menu-ranking-prize-large-tr".into()));
    steps.extend([Step::Finished(None), Step::SmallText(TextSize::Normal)]);
    steps.extend([
        Step::Go(GameState::MainMenu),
        Step::Wait(20),
        Step::Clear,
        Step::Send(vec![Command::StartRun { seed: Some(7) }]),
        Step::Reach(GameState::InRun),
        Step::Wait(30),
        Step::Send(vec![Command::GrantEmbers { amount: 60 }, Command::Heal]),
        Step::Wait(40),
        Step::Shot("boons-tr".into()),
        Step::Send(vec![Command::ChooseBoon { index: 0 }; 6]),
        Step::Wait(30),
    ]);
    steps.extend(long_run_end("-tr"));
    steps.push(Step::Speak(Lang::En));
    steps
}

/// The menus and the end of a long run with the small text large (#713), in
/// Turkish, whose words are often longer.
fn large_text() -> Vec<Step> {
    let mut steps = vec![Step::Speak(Lang::Tr), Step::SmallText(TextSize::Large)];
    steps.extend(menus("-large"));
    steps.extend(long_run_end("-large"));
    steps.extend([Step::SmallText(TextSize::Normal), Step::Speak(Lang::En)]);
    steps
}

/// A new player's first run on a touch screen, in English and Turkish: the
/// dragon friend's offer, then its lessons, learned by walking, striking and
/// dashing.
fn tutorial() -> Vec<Step> {
    let mut steps = vec![Step::Wait(60), Step::Touch];
    for (lang, suffix) in [(Lang::En, ""), (Lang::Tr, "-tr")] {
        let shot = |name: &str| Step::Shot(format!("tutorial-{name}{suffix}"));
        let hold = |intent| Step::Send(vec![Command::Hold { intent, ticks: 150 }]);
        steps.extend([
            Step::Go(GameState::MainMenu),
            Step::Speak(lang),
            Step::Newcomer,
            Step::Wait(20),
            Step::Clear,
            Step::Send(vec![Command::StartRun { seed: Some(7) }]),
            Step::Reach(GameState::InRun),
            Step::Wait(40),
            shot("offer"),
            Step::Send(vec![Command::Resume]),
            Step::Wait(40),
            shot("move"),
            hold(Intent { movement: (0.8, 0.3), ..default() }),
            Step::Wait(150),
            shot("strike"),
            hold(Intent { attack: true, ..default() }),
            Step::Wait(150),
            hold(Intent { attack: true, ..default() }),
            Step::Wait(150),
            hold(Intent { movement: (0.8, 0.3), attack: true, dash: true, ..default() }),
            Step::Wait(150),
            shot("gather"),
            Step::Send(vec![Command::GrantEmbers { amount: 12 }]),
            Step::Wait(40),
            shot("kut"),
        ]);
    }
    steps.extend([Step::Speak(Lang::En), Step::Wait(10)]);
    steps
}

/// The tour: every menu screen, then a fight in each realm.
fn tour() -> Vec<Step> {
    let mut steps = vec![Step::Wait(120), Step::Shot("menu-main".into())];
    steps.extend(menus(""));
    steps.extend(camp());
    steps.extend(forge());
    let walk = Intent { movement: (0.8, 0.3), attack: true, ..default() };
    for &realm in RealmId::ALL {
        steps.extend([
            Step::Go(GameState::MainMenu),
            Step::Wait(20),
            Step::Clear,
            Step::Send(vec![
                Command::SetLoadout { hero: HeroId::Warrior, weapon: None, dragon: DragonId::Cinder, realm },
                Command::StartRun { seed: Some(7) },
            ]),
            Step::Reach(GameState::InRun),
            Step::Send(vec![Command::Hold { intent: walk, ticks: 200 }, Command::SpawnHorde { count: 24 }]),
            Step::Wait(150),
            Step::Shot(format!("run-{}", realm.slug())),
            // A few frames of the walk, a twentieth of a second apart.
            Step::Wait(3),
            Step::Shot(format!("walk-{}-1", realm.slug())),
            Step::Wait(3),
            Step::Shot(format!("walk-{}-2", realm.slug())),
            Step::Wait(3),
            Step::Shot(format!("walk-{}-3", realm.slug())),
            // A level-up's boon offer.
            Step::Send(vec![Command::GrantEmbers { amount: 60 }, Command::Heal]),
            Step::Wait(40),
            Step::Shot(format!("boons-{}", realm.slug())),
            Step::Send(vec![Command::ChooseBoon { index: 0 }; 6]),
            Step::Wait(30),
        ]);
        if realm == RealmId::ALL[0] {
            // A boss chest's offer, with the Longsword's evolution awake.
            steps.extend([
                Step::Send(vec![Command::GrantBoon { boon: Boon::SweepingArc }]),
                Step::Wait(5),
                Step::Chest,
                Step::Wait(40),
                Step::Shot("chest-evolution".into()),
                Step::Send(vec![Command::ChooseBoon { index: 0 }]),
                Step::Wait(30),
                // The lure towards the first elder dragon, then its boss bar:
                // enough kills to call it out. Picks are sent once the
                // kills' level-ups have frozen the fight, which they answer.
                Step::Send(vec![
                    // Back on her feet first, if the walk felled her.
                    Command::Revive,
                    Command::SpawnHorde { count: 30 },
                    Command::SmiteMonsters,
                    Command::Heal,
                ]),
                Step::Wait(90),
                Step::Send(vec![Command::ChooseBoon { index: 0 }; 6]),
                Step::Wait(20),
                Step::Shot("lure".into()),
                Step::BossesSoon,
                Step::Send(vec![Command::SpawnHorde { count: 40 }, Command::SmiteMonsters, Command::Heal]),
            ]);
            // Healed often: the horde is more than she can stand.
            let stand = Step::Send(vec![Command::Revive, Command::Heal]);
            for _ in 0..12 {
                steps.extend([stand.clone(), Step::Wait(20), Step::Send(picks())]);
            }
            steps.extend([
                Step::Wait(5),
                stand.clone(),
                Step::Wait(5),
                Step::Shot("boss".into()),
                Step::Send(vec![Command::SmiteDragon, Command::Heal]),
                Step::Wait(30),
                Step::Send(vec![Command::ChooseBoon { index: 0 }; 8]),
                Step::Wait(20),
                stand,
                // The fire a special move leaves on the ground (#552).
                Step::Send(vec![
                    Command::GrantBoon { boon: Boon::EmberWake },
                    Command::Hold {
                        intent: Intent { movement: (0.8, 0.3), dash: true, ..default() },
                        ticks: 20,
                    },
                ]),
                Step::Wait(30),
                Step::Shot("ground-fire".into()),
                Step::Wait(30),
            ]);
        }
    }
    steps.extend(long_run_end(""));
    steps.extend([Step::Go(GameState::MainMenu), Step::Wait(20), Step::Clear]);
    steps.extend(pause());
    steps.extend(map());
    steps.extend(turkish());
    steps.extend(large_text());
    // The last: it changes what the runs after it draw.
    steps.extend(goals());
    steps.extend(hunt());
    steps.extend(wishes());
    steps.extend(day());
    steps.extend(tutorial());
    steps
}

/// The end of a long run, where screens are fullest: the pause screen, the
/// revive offer, the death screen and the victory summary with two rows of
/// boons, objectives and gear found (#375). `suffix` ends the pictures' names.
fn long_run_end(suffix: &str) -> Vec<Step> {
    let shot = |name: &str| Step::Shot(format!("{name}{suffix}"));
    let boons = [
        Boon::WhettedEdge,
        Boon::WardensVigor,
        Boon::Fleetfoot,
        Boon::KeenEye,
        Boon::EmberHeart,
        Boon::Wingbeat,
        Boon::Lodestone,
        Boon::Scalemail,
        Boon::SweepingArc,
        Boon::Kindling,
        Boon::Fervor,
        Boon::Stokedflame,
        Boon::CrescentWave,
        Boon::TwinFlame,
        Boon::LastStand,
    ];
    let mut grants: Vec<Command> = boons.into_iter().map(|boon| Command::GrantBoon { boon }).collect();
    // No blows struck, so no level-up's offer stands in the way.
    grants.push(Command::GrantGold { amount: 1_000 });
    vec![
        Step::Go(GameState::MainMenu),
        Step::Wait(20),
        Step::Clear,
        Step::Send(vec![
            Command::SetLoadout {
                hero: HeroId::Warrior,
                weapon: None,
                dragon: DragonId::Cinder,
                realm: RealmId::ALL[0],
            },
            Command::StartRun { seed: Some(11) },
        ]),
        Step::Reach(GameState::InRun),
        Step::Send(grants),
        Step::Wait(150),
        Step::Send(vec![Command::Pause]),
        Step::Wait(30),
        shot("pause"),
        Step::Send(vec![Command::Resume]),
        Step::Wait(10),
        // Again: a hero may outlive a blow (a moment's mercy, a rebirth); once
        // they are down it does nothing (#632).
        Step::Send(vec![Command::Hurt { amount: 100_000.0 }]),
        Step::Wait(90),
        Step::Send(vec![Command::Hurt { amount: 100_000.0 }]),
        Step::Wait(90),
        Step::Send(vec![Command::Hurt { amount: 100_000.0 }]),
        // Until the offer is up: it takes no answer before.
        Step::Wait(150),
        shot("revive"),
        Step::Send(vec![Command::GiveUp]),
        Step::Reach(GameState::GameOver),
        Step::Wait(90),
        shot("game-over"),
        Step::Go(GameState::Victory),
        Step::Wait(10),
        Step::Finds,
        Step::Wait(100),
        shot("victory"),
        // The last shot is saved a frame or two after it is taken.
        Step::Wait(10),
    ]
}

/// Where the tour is.
#[derive(Resource, Debug)]
struct Tour {
    steps: Vec<Step>,
    at: usize,
    frames: u32,
    /// When the frames being measured began.
    since: f32,
    out: std::path::PathBuf,
}

/// Keeps nothing: the tour plays with a profile of its own, never with the
/// save of whoever runs it.
struct NoSave;

impl KeyValueStore for NoSave {
    fn read(&self, _key: &str) -> Option<String> {
        // A new player's game opens into their first run, not the camp.
        Some("tutorial_done=1\n".into())
    }

    fn write(&self, _key: &str, _text: &str) {}
}

/// The tour starts past the first-run tutorial, so the fights show the fight,
/// and in English wherever it runs (`EMBERBOUND_LANG` for another language).
fn skip_tutorial(mut profile: ResMut<PlayerProfile>) {
    let score = Score {
        points: 1_240,
        kills: 312,
        bosses: 2,
        objectives: 3,
        realm: RealmId::Frostfang,
        share: 105,
        light: 41,
        seconds: 431,
    };
    profile.ranking.record(today(), score);
    profile.tutorial_done = true;
    profile.guide = emberbound_domain::guide::Guide::known();
    profile.settings.follow_device(None);
    // Pictures need no sound.
    profile.settings.volumes.muted = true;
    if std::env::var("SHOTS_GRAPHICS").is_ok_and(|quality| quality == "high") {
        profile.settings.choose_graphics(GraphicsQuality::High);
    }
}

/// Makes `profile` one that has been played a while.
fn played(profile: &mut Profile) {
    profile.stats.runs = profile.stats.runs.max(5);
    profile.gold = 1_250;
    profile.unlocked_heroes.extend(HeroId::ALL);
    profile.unlocked_dragons.extend(DragonId::ALL);
    // Three of the five hearts, on every dragon (#650).
    let bond = emberbound_domain::bond::BondRules::shipped().with_hearts(3);
    profile.bonds.extend(DragonId::ALL.iter().map(|&dragon| (dragon, bond)));
    for item in [GearId::EmberRing, GearId::PhoenixAmulet, GearId::SwiftBoots, GearId::IronBracers] {
        profile.owned_gear.extend([item]);
        profile.equipped.wear(item);
    }
    for (slot, potion) in
        [PotionId::HealingDraught, PotionId::FuryFlask, PotionId::EmberShield].into_iter().enumerate()
    {
        profile.satchel.add(potion, 9);
        profile.satchel.set_belt(slot, Some(potion));
    }
    profile.forge = ForgeBuilds::with_active(ForgeBuild::of([ForgeNode::BladeEdge, ForgeNode::BladeHaste]));
    profile.forge.points = 14;
    for (realm, found) in [(RealmId::Emberwood, 7), (RealmId::Marsh, 2)] {
        (profile.scrolls.found(realm)..found).for_each(|_| _ = profile.scrolls.find(realm));
    }
    // All but the last two of the last hall's foes stand in the undercity.
    let hall = emberbound_domain::undercity::hall(&Realms::default(), RealmId::Caldera);
    for (place, &foe) in hall.iter().rev().skip(2).rev().enumerate() {
        profile.slain.add(foe, 1280 >> place);
    }
    // And some of the first's.
    for foe in [MonsterKind::Slime, MonsterKind::Bat].map(Foe::Monster) {
        profile.slain.add(foe, 420);
    }
}

fn run_tour(
    mut tour: ResMut<Tour>,
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
    mut queue: ResMut<CommandQueue>,
    mut commands: Commands,
    mut hero: ResMut<HeroState>,
    mut profile: ResMut<PlayerProfile>,
    (mut camp, mut visitor): (ResMut<CampHero>, ResMut<Visitor>),
    tuning: Res<Tuning>,
    (time, diagnostics, mut run): (Res<Time<Real>>, Res<DiagnosticsStore>, ResMut<RunStats>),
    casters: Query<(), (With<Mesh3d>, With<ChildOf>, Without<NotShadowCaster>)>,
    mut window: Single<&mut Window, With<bevy::window::PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(step) = tour.steps.get(tour.at).cloned() else {
        exit.write(AppExit::Success);
        return;
    };
    tour.frames += 1;
    let done = match step {
        Step::Go(screen) => {
            next.set(screen);
            true
        }
        Step::Wait(n) => tour.frames >= n,
        Step::Reach(screen) => *state.get() == screen || tour.frames > 600,
        Step::Send(list) => {
            queue.extend(list);
            true
        }
        Step::Chest => {
            hero.chests += 1;
            true
        }
        Step::Trade => {
            run.objective_swaps += 1;
            true
        }
        Step::Clear => {
            queue.clear();
            true
        }
        Step::Finds => {
            let found = |item, rarity, duplicate_gold| Found { item, rarity, duplicate_gold };
            commands.insert_resource(RunGear(vec![
                found(GearId::ThornguardBracers, Rarity::Epic, Some(80)),
                found(GearId::EmberRing, Rarity::Rare, Some(40)),
                found(GearId::SwiftBoots, Rarity::Common, None),
            ]));
            true
        }
        Step::Played => {
            played(&mut profile);
            true
        }
        Step::Progress => {
            for (index, mission) in profile.daily.missions.iter_mut().enumerate() {
                mission.done = [mission.goal, mission.goal * 6 / 10, mission.goal * 3 / 10][index.min(2)];
            }
            true
        }
        Step::Resize(width, height) => {
            window.resolution.set(width as f32, height as f32);
            true
        }
        Step::Wheel(y) => {
            commands.write_message(MouseWheel {
                unit: MouseScrollUnit::Line,
                x: 0.0,
                y,
                window: Entity::PLACEHOLDER,
                phase: bevy::input::touch::TouchPhase::Moved,
            });
            true
        }
        Step::Touch => {
            commands.insert_resource(InputMode::Touch);
            true
        }
        Step::Speak(lang) => {
            profile.settings.language = lang;
            true
        }
        Step::SmallText(size) => {
            profile.settings.text_size = size;
            true
        }
        Step::Newcomer => {
            profile.tutorial_done = false;
            profile.guide = default();
            true
        }
        Step::Known => {
            // The tutorial's offer would lie over every fight that follows.
            profile.tutorial_done = true;
            profile.guide = emberbound_domain::guide::Guide::known();
            true
        }
        Step::Finished(rank) => {
            commands.queue(move |world: &mut World| {
                let mut profile = world.resource_mut::<PlayerProfile>();
                match rank {
                    Some(rank) => {
                        let gold = emberbound_domain::ranking::RankingRules::shipped().prizes.of(rank, 24);
                        let day = today() - 1;
                        profile.ranking.finishes =
                            vec![Finish { day, rank, players: 24, gold, taken: false }];
                        profile.ranking.join();
                    }
                    None => _ = profile.take_prize(),
                }
            });
            true
        }
        Step::Guide(page) => {
            commands.queue(move |world: &mut World| {
                world.resource_mut::<PlayerProfile>().guide.story = true;
                let mut guide = world.resource_mut::<CampGuide>();
                guide.show(page);
                // Spoken to its end, whatever the machine's pace.
                guide.whole = true;
            });
            true
        }
        Step::LairsAwake => {
            commands.queue(|world: &mut World| world.resource_mut::<Tuning>().0.hunt.wakes_after = 0.0);
            true
        }
        Step::Aside(by) => {
            commands.queue(move |world: &mut World| {
                let mut hero = world.query_filtered::<&Transform, With<emberbound_core::Player>>();
                if let Ok(hero) = hero.single(world) {
                    let pos = (hero.translation.truncate() + by).into();
                    world.resource_mut::<CommandQueue>().push_back(Command::Teleport { pos });
                }
            });
            true
        }
        Step::ToTree { off } => {
            commands.queue(move |world: &mut World| {
                let rules = &world.resource::<Tuning>().wishes;
                if let Some((x, y)) =
                    world.resource::<RunStats>().wishes.tree.map(|tree| tree.ribbon(1, rules))
                {
                    let pos = (x, y - off);
                    world.resource_mut::<CommandQueue>().push_back(Command::Teleport { pos });
                }
            });
            true
        }
        Step::Fallen(weapon) => {
            profile.shade = Some(emberbound_domain::shade::Shade { weapon, boon: Boon::WhettedEdge });
            true
        }
        Step::Hurt(amount) => {
            commands.queue(move |world: &mut World| {
                let mut hero = world.query_filtered::<(Entity, &Transform), With<emberbound_core::Player>>();
                if let Ok((target, at)) = hero.single(world) {
                    let origin = at.translation.truncate() + Vec2::X;
                    let attack = emberbound_domain::combat::AttackProfile::flat(amount, 0.0);
                    world.write_message(emberbound_core::DamageRequest { target, attack, origin });
                }
            });
            true
        }
        // One that has gone by is not waited for.
        Step::HerdAt(age) => {
            let there = run.herd.now.map_or(run.herd.came > 0, |herd| herd.age >= age);
            if !there {
                commands.queue(keep_fighting);
            }
            there
        }
        Step::ToStone { off } => {
            commands.queue(move |world: &mut World| {
                if let Some((x, y)) = world.resource::<RunStats>().shade.stone {
                    let pos = (x, y - off);
                    world.resource_mut::<CommandQueue>().push_back(Command::Teleport { pos });
                }
            });
            true
        }
        Step::Aged(seconds) => {
            commands.queue(move |world: &mut World| world.resource_mut::<RunStats>().elapsed = seconds);
            true
        }
        Step::BossesSoon => {
            commands.queue(|world: &mut World| {
                world.resource_mut::<Tuning>().rush_bosses();
                // A run under way copied its pacing as it began.
                world.write_message(emberbound_core::TuningReloaded);
            });
            true
        }
        Step::Fed(meals) => {
            let held = meals.clone();
            commands.queue(|world: &mut World| world.resource_mut::<RunStats>().hunt.held = held);
            true
        }
        Step::FindsNear => {
            commands.queue(|world: &mut World| {
                let mut tuning = world.resource_mut::<Tuning>();
                let rules = &mut tuning.0.objectives;
                for kind in &mut rules.kinds {
                    kind.weight = match kind.kind {
                        ObjectiveKind::Shards | ObjectiveKind::Captive | ObjectiveKind::Cache => 1,
                        ObjectiveKind::Wisp => 10_000,
                        _ => 0,
                    };
                }
                rules.shards.distance = (6.0, 7.0);
                rules.shards.spread = (1.5, 4.0);
                rules.captive.distance = (4.0, 6.0);
                rules.cache.distance = (5.0, 7.0);
                rules.wisp.distance = (3.0, 5.0);
            });
            true
        }
        Step::Pause(screen) => {
            commands.insert_resource(screen);
            true
        }
        Step::Tab(tab) => {
            commands.queue(move |world: &mut World| *world.resource_mut::<SettingsTab>() = tab);
            true
        }
        Step::Dress(skin, dye) => {
            let hero = skin.hero();
            let looks = &mut profile.wardrobe;
            looks.skins.insert(skin);
            looks.owned.extend(dye);
            looks.wear_skin(hero, Some(skin)).expect("their own skin");
            looks.wear(hero, dye).expect("an owned dye");
            queue.push_back(Command::SetLoadout {
                hero,
                weapon: None,
                dragon: DragonId::Cinder,
                realm: RealmId::Emberwood,
            });
            true
        }
        Step::Visit(npc) => {
            camp.visit(npc);
            true
        }
        Step::Head(place) => {
            camp.go(place);
            true
        }
        Step::Arrive => camp.arrived() || tour.frames > 1_200,
        Step::Statue(foe) => {
            if tour.frames == 1 {
                match foe {
                    Some(foe) => visitor.visit(foe),
                    None => visitor.try_gate(),
                }
            }
            visitor.arrived() || tour.frames > 1_200
        }
        Step::FlyItself(alone) => {
            commands.queue(move |world: &mut World| world.resource_mut::<Flyer>().by_itself = alone);
            true
        }
        // As fast as the hero walks at 60 frames a second.
        Step::Stroll(x, y) => {
            camp.stroll(&tuning.hub, (x, y), tuning.hub.speed / 60.0) || tour.frames > 1_200
        }
        Step::Quality(quality) => {
            profile.settings.choose_graphics(quality);
            true
        }
        Step::Measure(name) => {
            if tour.frames == 1 {
                tour.since = time.elapsed_secs();
            }
            let done = tour.frames > MEASURED;
            if done {
                log_cost(
                    &name,
                    MEASURED,
                    time.elapsed_secs() - tour.since,
                    casters.iter().count(),
                    &diagnostics,
                );
            }
            done
        }
        Step::Shot(name) => {
            let path = tour.out.join(format!("{:02}-{name}.png", tour.at));
            info!("shot {}", path.display());
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            true
        }
    };
    if done {
        tour.at += 1;
        tour.frames = 0;
    }
}

/// The store page's fights are ones the hero wins (temporary branch).
fn stay_well(mut hero: Query<&mut emberbound_core::Health, With<emberbound_core::Player>>) {
    if std::env::var("SHOTS_CLOSE").is_ok_and(|v| !v.is_empty()) {
        for mut health in &mut hero {
            if !health.is_dead() {
                health.heal(99_999.0);
            }
        }
    }
}

/// Keeps the boss near enough to be in the picture (temporary branch).
fn near_boss(
    hero: Query<&Transform, (With<emberbound_core::Player>, Without<emberbound_core::Dragon>)>,
    mut bosses: Query<&mut Transform, With<emberbound_core::Dragon>>,
) {
    let Ok(hero) = hero.single() else { return };
    if !std::env::var("SHOTS_CLOSE").is_ok_and(|v| !v.is_empty()) {
        return;
    }
    let hero = hero.translation.truncate();
    for mut boss in &mut bosses {
        let off = boss.translation.truncate() - hero;
        if off.length() > 62.0 {
            let pos = hero + off.normalize_or(Vec2::X) * 60.0;
            boss.translation.x = pos.x;
            boss.translation.y = pos.y;
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = std::path::PathBuf::from(args.next().unwrap_or_else(|| "shots".into()));
    let (width, height) = args
        .next()
        .and_then(|size| {
            let (w, h) = size.split_once('x')?;
            Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?))
        })
        .unwrap_or((1280, 720));
    let what = args.next();
    let measure = what.as_deref() == Some("frames");
    let steps = match what.as_deref() {
        Some("frames") => frames(),
        Some("camp") => camp(),
        Some("cliff") => cliff(),
        Some("forge") => forge(),
        Some("turkish") => turkish(),
        Some("looks") => looks(),
        Some("resize") => resize(),
        Some("pause") => pause(),
        Some("map") => map(),
        Some("goals") => goals(),
        Some("hunt") => hunt(),
        Some("feast") => feast(),
        Some("clash") => clash(),
        Some("ride") => ride(),
        Some("deeds") => deeds(),
        Some("weather") => weather(),
        Some("wishes") => wishes(),
        Some("meadow") => meadow(),
        Some("vale") => {
            let mut steps = vec![Step::Wait(60), Step::Played, Step::Wait(20)];
            steps.extend(areas());
            steps.push(Step::Wait(10));
            steps
        }
        Some("day") => day(),
        Some("foes") => foes(),
        Some("tutorial") => tutorial(),
        Some("store") => store(Lang::En),
        Some("promo-woods") => promo_bosses(HeroId::Warrior, DragonId::Cinder, RealmId::Emberwood, 3),
        Some("promo-snow") => promo_bosses(HeroId::Emberseer, DragonId::Cinder, RealmId::Frostfang, 3),
        Some("promo-desert") => promo_bosses(HeroId::Warrior, DragonId::Rime, RealmId::Sunscar, 3),
        Some("promo-marsh") => promo_bosses(HeroId::Ranger, DragonId::Volta, RealmId::Marsh, 4),
        Some("promo-lava") => promo_bosses(HeroId::Bastion, DragonId::Rime, RealmId::Caldera, 4),
        Some("promo-camp") => promo_camp(),
        Some("promo-dragons") => promo_dragons(),
        Some("store-tr") => store(Lang::Tr),
        _ => tour(),
    };
    std::fs::create_dir_all(&out).expect("the shots folder");
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()).set(WindowPlugin {
            primary_window: Some(Window {
                title: "Alazar: Dragon of Embers (shots)".into(),
                resolution: WindowResolution::new(width, height).with_scale_factor_override(1.0),
                // Measured frames do not wait for the screen.
                present_mode: if measure { PresentMode::AutoNoVsync } else { PresentMode::default() },
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb_u8(0x12, 0x10, 0x1a)))
        .insert_resource(ProfileStore(Box::new(NoSave)))
        .insert_resource(RankingLine(Box::new(FullRanking)))
        .insert_resource(GameServicePort(Box::new(UnlinkedGames)))
        .add_plugins(GameplayPlugins)
        .add_plugins(PresentationPlugins)
        .add_plugins(RenderDiagnosticsPlugin)
        .insert_resource(Tour { steps, at: 0, frames: 0, since: 0.0, out })
        .add_systems(PostStartup, skip_tutorial)
        .add_systems(Update, run_tour)
        .add_systems(PreUpdate, (stay_well, near_boss))
        .run();
}
