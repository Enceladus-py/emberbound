use crate::ViewAngle;
use bevy::prelude::*;
use emberbound_domain::analytics::{Analytics, GameEvent, NoAnalytics};
use emberbound_domain::analytics::{GrudgeEnd, RunUses};
use emberbound_domain::bestiary::BossKind;
use emberbound_domain::boons::{Boon, BoonSet};
use emberbound_domain::chunk::{ChunkedWorld, chunk_coords};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::command::{Command, Intent};
use emberbound_domain::economy::{Payout, RunTally, payout};
use emberbound_domain::gear::Equipped;
use emberbound_domain::grudge::RunGrudge;
use emberbound_domain::hunt::Hunt;
use emberbound_domain::lexicon::Lang;
use emberbound_domain::objective::RunObjectives;
use emberbound_domain::ports::RandomSource;
use emberbound_domain::profile::{DragonId, HeroId, Profile, RealmId};
use emberbound_domain::progression::{HeroStats, Progress};
use emberbound_domain::ranking::Score;
use emberbound_domain::realm::TerrainMix;
use emberbound_domain::roster::WeaponId;
use emberbound_domain::tuning::Tables;
use emberbound_domain::undercity::Undercity;
use emberbound_domain::world::{self, TileSource, WorldMap};

/// What the player asks of the hero in this gameplay step. Gameplay reads
/// this, never a device. Only the app's command handler writes it, at the
/// start of every step, from the [`CommandQueue`]: a scripted
/// [`Command::Intent`] / `Hold` / `Wait`, or else the devices' live intent.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct PlayerIntent {
    /// Desired movement, length `0..=1`.
    pub movement: Vec2,
    /// Attack is held down.
    pub attack: bool,
    /// Dash was pressed. Seen by exactly one step per press.
    pub dash: bool,
    /// Where the player is deliberately aiming the sword (unit vector), from
    /// the mouse while it is in use or a dragging sword finger. `None` leaves
    /// the aim to aim assist and facing.
    pub aim: Option<Vec2>,
}

impl From<Intent> for PlayerIntent {
    fn from(intent: Intent) -> Self {
        let vec = |(x, y): (f32, f32)| Vec2::new(x, y);
        Self {
            movement: vec(intent.movement),
            attack: intent.attack,
            dash: intent.dash,
            aim: intent.aim.map(vec),
        }
    }
}

/// Menu presses this frame, device-independent: the app's input adapter
/// fills it in `PreUpdate` and menus read it. Nothing here changes a run by
/// itself; what does (pause, resume, a boon pick) is sent as a [`Command`].
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct MenuInput {
    /// Confirm / start was pressed this frame.
    pub confirm: bool,
    /// Pause / resume was pressed this frame.
    pub pause: bool,
    /// Show / hide the minimap was pressed this frame.
    pub minimap: bool,
    /// Open / close the large map was pressed this frame.
    pub map: bool,
    /// Menu navigation pressed this frame: `x` -1 left / +1 right, `y` +1 up /
    /// -1 down.
    pub navigate: IVec2,
    /// Back / cancel was pressed this frame (leaves a menu screen).
    pub back: bool,
    /// A numbered choice (0-based) was pressed this frame.
    pub choice: Option<usize>,
    /// Skip was pressed this frame (Tab): leaves the first-run tutorial.
    pub skip: bool,
    /// A finger tapped here this frame, in logical window pixels from the
    /// top-left: a short touch that began and ended on the same menu
    /// (title, pause, boon choice or end screen). Never set while fighting.
    pub tap: Option<Vec2>,
    /// A finger flicked sideways across a menu this frame: +1 to see the
    /// next item (the finger moved left), -1 the previous, 0 none.
    pub swipe: i32,
    /// The window lost focus or was hidden this frame (another tab, app or
    /// notification): nobody is watching the game.
    pub unwatched: bool,
}

/// Commands waiting to be carried out, oldest first, plus the input devices'
/// live intent. Anyone may push a command; the app's command handler carries
/// them out at the start of each gameplay step and, for pause, boon picks and
/// starting a run, while gameplay is frozen.
#[derive(Resource, Debug, Clone, Default, Deref, DerefMut)]
pub struct CommandQueue {
    #[deref]
    commands: std::collections::VecDeque<Command>,
    /// What the devices ask for right now; used by steps that no queued
    /// `Intent`, `Hold` or `Wait` speaks for.
    live: Option<Intent>,
}

impl CommandQueue {
    /// The devices' intent from now on, replacing the last. A dash press is
    /// kept until a step takes it, so a frame without a step never loses it.
    pub fn set_live(&mut self, intent: Intent) {
        let dash = intent.dash || self.live.is_some_and(|live| live.dash);
        self.live = Some(Intent { dash, ..intent });
    }

    /// What the devices ask for right now (nothing if they were never
    /// read), without taking a dash press: for menus that walk the hero
    /// outside a run (the Hearth camp, #424).
    pub fn live(&self) -> Intent {
        self.live.unwrap_or_default()
    }

    /// The devices' intent for one step. A dash press is handed out once.
    pub fn take_live(&mut self) -> Intent {
        let Some(live) = self.live.as_mut() else { return Intent::default() };
        let intent = *live;
        live.dash = false;
        intent
    }

    /// Forgets the devices' intent (a new run starts from standing still).
    pub fn clear_live(&mut self) {
        self.live = None;
    }

    /// Whether a command like `command` (same variant) is already waiting.
    pub fn has_waiting(&self, command: &Command) -> bool {
        self.commands.iter().any(|waiting| std::mem::discriminant(waiting) == std::mem::discriminant(command))
    }
}

/// How far the phone's camera cut-out and round corners reach in from the
/// left and right edges of the screen, in window pixels. Only the UI has it:
/// the headless game goes without.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Notch(pub f32);

/// There from the start where this build can send play stats somewhere (the
/// web game with a stats receiver): only there is the player asked to share
/// them.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct CanSendStats;

/// There while a run cut short is played over, at full speed and out of
/// sight, up to where it was (the app's `resume`): `ui` covers the screen,
/// and what answers a run's events with sounds, sparks and words keeps still
/// ([`catching_up`]). Never in a headless app.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct CatchingUp {
    /// How much of the way is behind it, 0 to 1.
    pub done: f32,
}

/// Whether a run cut short is being played over (see [`CatchingUp`]).
pub fn catching_up(run: Option<Res<CatchingUp>>) -> bool {
    run.is_some()
}

/// Who the hero is, and their stats and progression, for the current run.
/// Reset by the app on [`crate::RunSetup::Reset`]; boons are applied by the app.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct HeroState {
    /// The hero being played (a playable one, see `Roster::resolve`).
    pub hero: HeroId,
    /// The weapon they fight with, from their armory.
    pub weapon: WeaponId,
    /// The dragon friend at their side (a playable one, see
    /// `Companions::resolve`). Set by the app when the run starts.
    pub dragon: DragonId,
    /// The realm the run is played in (a playable one, see
    /// `Realms::resolve`). Set by the app when the run starts.
    pub realm: RealmId,
    /// The run's Ember Trial (0: a plain run; see
    /// `emberbound_domain::encounter::Trials`). Set by the app when the run
    /// starts.
    pub trial: u32,
    /// The realm was cleared before: its bosses come in another order (#605).
    /// Set by the app when the run starts.
    pub returning: bool,
    /// The gear worn into the run (none for a fresh hero). Set by the app
    /// when the run starts, with [`HeroState::equip`].
    pub gear: Equipped,
    /// The hearts of the bond with the dragon, set with [`HeroState::befriend`].
    pub hearts: u32,
    pub stats: HeroStats,
    pub progress: Progress,
    /// Boon offers the run may still trade for fresh ones
    /// ([`emberbound_domain::command::Command::RerollBoons`]).
    pub rerolls: u32,
    /// Boons the run may still strike from its offers for good
    /// ([`emberbound_domain::command::Command::BanishBoon`]).
    pub banishes: u32,
    /// The boons struck so far; no offer deals them again this run.
    pub banished: BoonSet,
    /// Boss chests gathered whose offer is still to come: each deals rare
    /// and legendary kut only. The loot gathers them; the session queues
    /// their offers (`chests_queued` of them so far).
    pub chests: u32,
    pub chests_queued: u32,
}

impl HeroState {
    /// How many times the kut picked now counts (#554): a boss chest's once.
    pub fn kut_doses(&self, tuning: &Tuning) -> u32 {
        if self.chests > 0 { 1 } else { tuning.kut_picks(self.realm).doses_at(self.progress.level()) }
    }

    /// A fresh level 1 hero, as the tuning data starts one. A pick the
    /// roster cannot play yet plays what `Roster::resolve` makes of it.
    pub fn new(tuning: &Tuning, hero: HeroId, weapon: WeaponId) -> Self {
        let (hero, weapon) = tuning.roster.resolve(hero, weapon);
        Self {
            hero,
            weapon,
            dragon: DragonId::default(),
            realm: RealmId::default(),
            trial: 0,
            returning: false,
            gear: Equipped::default(),
            hearts: 0,
            stats: tuning.hero_stats(hero, weapon),
            progress: tuning.progression.progress(),
            rerolls: tuning.progression.rerolls,
            banishes: tuning.progression.banishes,
            banished: BoonSet::EMPTY,
            chests: 0,
            chests_queued: 0,
        }
    }

    /// Brings the `hearts` of the bond with the dragon into the run (#650).
    /// Call it once, on a fresh hero.
    pub fn befriend(&mut self, tuning: &Tuning, hearts: u32) {
        self.hearts = hearts;
        tuning.bond.strengthen(hearts, &mut self.stats);
    }

    /// Wears `gear` into the run: its items' effects change the starting
    /// stats, after the hero's base stats and before any boon. Call it once,
    /// on a fresh hero. Nothing worn changes nothing.
    pub fn equip(&mut self, tuning: &Tuning, gear: Equipped) {
        self.gear = gear;
        tuning.gear.equip(&gear, &mut self.stats);
    }
}

/// Whether the hero's next hit is a sure critical hit, after the Duelist's
/// Shadowstep. Maintained by `combat` (which primes, applies and spends
/// it); `world` shows a glint on the blade while it lasts.
#[derive(Resource, Default, Debug, PartialEq)]
pub struct Primed(bool);

impl Primed {
    /// Primes the next hit.
    pub fn prime(&mut self) {
        self.0 = true;
    }

    pub fn is_primed(&self) -> bool {
        self.0
    }

    /// The blow's `attack`, made a sure critical hit if the next hit is
    /// primed. Leaves the priming in place: see [`Primed::spend`].
    pub fn apply(&self, attack: AttackProfile) -> AttackProfile {
        if self.0 { AttackProfile { crit_chance: 1.0, ..attack } } else { attack }
    }

    /// Spends the priming, once a primed blow has struck.
    pub fn spend(&mut self) {
        self.0 = false;
    }
}

/// Facts about the current run, for the HUD and end screens.
#[derive(Resource, Debug, Clone, Default)]
pub struct RunStats {
    /// Seconds spent fighting. Maintained by the app.
    pub elapsed: f32,
    /// Lesser monsters slain. Maintained by the app.
    pub kills: u32,
    /// Elder dragons slain. Maintained by the app.
    pub dragons_slain: u32,
    /// Perfect dodges made (#555). Maintained by the app.
    pub perfect_dodges: u32,
    /// Foes crashed into something (#556) and dragon duets struck (#557).
    /// Maintained by the app.
    pub crashes: u32,
    pub duets: u32,
    /// How often the dragon friend picked the hero up (#591). Maintained by
    /// the app.
    pub rides: u32,
    /// How many of each foe were slain (#549). Maintained by the app.
    pub slain: emberbound_domain::bestiary::Slain,
    /// `0..=1` progress towards luring the next dragon. Maintained by `monsters`.
    pub lure_progress: f32,
    /// Next dragon to appear (or the one being fought). Maintained by `monsters`.
    pub next_dragon: Option<BossKind>,
    /// The run's side objectives and how far each has got. Drawn by the app
    /// when the run starts (after [`crate::RunSetup::Reset`]) and moved on
    /// by it as monsters die and the hero finds things.
    pub objectives: RunObjectives,
    /// Objectives done that made way for new ones when a boss fell (#603).
    pub objectives_past: u32,
    /// How many open objectives the player may still trade for others, and the
    /// one the next step is to trade ([`Command::SwapObjective`], #708).
    ///
    /// [`Command::SwapObjective`]: emberbound_domain::command::Command::SwapObjective
    pub objective_swaps: u32,
    pub objective_swap: Option<usize>,
    /// The run's lairs and what the dragon friend has eaten (#567). Laid out
    /// by the app when the run starts, moved on by `monsters`; `combat` and
    /// `ui` read what it holds. Here for the same reason as the objectives:
    /// a resource of its own would renumber every entity.
    pub hunt: Hunt,
    /// The weather over the realm (#608). Moved on by `monsters`; `world` slows
    /// and pushes by it, `ui` and `view3d` show it. Here for the same reason.
    pub weather: emberbound_domain::weather::Weather,
    /// The wishing tree and the bargain in force (#615). Moved on by
    /// `monsters`; whoever a bargain touches reads it. Here for the same reason.
    pub wishes: emberbound_domain::wishes::Wishes,
    /// The wild herds (#633). Moved on by `monsters`.
    pub herd: emberbound_domain::herd::RunHerd,
    /// The balbal of the hero who fell last, and their shade (#627). Set at
    /// run setup, moved on by `monsters`; the app marks it beaten.
    pub shade: emberbound_domain::shade::RunShade,
    /// The death screen offered its revive this run, taken or not: it comes
    /// at most once a run. Maintained by the app.
    pub revive_offered: bool,
    /// The realm's whole boss chain has fallen: the run goes on as an
    /// encore, and ends as a win when the hero falls (#358). Maintained by
    /// `monsters`.
    pub cleared: bool,
    /// The grudge the run started with (#559) and what came of it. Set and
    /// settled by the app; `monsters` marks it arrived.
    pub grudge: RunGrudge,
    /// The run's gold spent at the goblin merchant (#558), never more than
    /// it had earned by then ([`RunStats::purse`]). Maintained by `monsters`.
    pub gold_spent: u64,
}

impl RunStats {
    /// What the run made of the mechanics a player can pass by, for the
    /// play stats.
    pub fn uses(&self) -> RunUses {
        RunUses {
            meals: self.hunt.fed,
            merchant_gold: self.gold_spent,
            perfect_dodges: self.perfect_dodges,
            grudge: match self.grudge {
                RunGrudge { settled: true, .. } => GrudgeEnd::Settled,
                RunGrudge { arrived: true, .. } => GrudgeEnd::Met,
                _ => GrudgeEnd::Unmet,
            },
        }
    }

    /// The gold gathered so far and not spent: what the run would pay if it
    /// ended now, without the shares paid on top at its end (a clear, Greed,
    /// a trial). Every part of it only grows, so what is spent of it never
    /// takes the payout below zero.
    pub fn purse(&self) -> u64 {
        self.payout(false, 0).total()
    }

    /// Spends `price` of the run's gold. False, and nothing spent, if the
    /// purse is short.
    pub fn spend(&mut self, price: u64) -> bool {
        let enough = self.purse() >= price;
        if enough {
            self.gold_spent += price;
        }
        enough
    }

    /// Every objective done this run, those replaced since included.
    pub fn objectives_done(&self) -> u32 {
        self.objectives_past + self.objectives.completed()
    }

    /// Whether as many objectives were done as the run's list holds: the
    /// chest opens then, once a run.
    pub fn chest_open(&self) -> bool {
        let listed = self.objectives.0.len() as u32;
        listed > 0 && self.objectives_done() >= listed
    }

    /// Objectives done past that: they pay more gold instead (#609).
    pub fn objectives_late(&self) -> u32 {
        if self.chest_open() { self.objectives_done() - self.objectives.0.len() as u32 } else { 0 }
    }

    /// The gold this run pays when it ends, part by part: `cleared` if the
    /// realm's last boss fell, with the Forge's Greed share in percent. The
    /// app pays it into the wallet when the run ends; the end screens show
    /// the same breakdown.
    pub fn payout(&self, cleared: bool, greed_percent: u64) -> Payout {
        payout(&RunTally {
            kills: self.kills,
            seconds: self.elapsed,
            dragons_slain: self.dragons_slain,
            objectives_done: self.objectives_done(),
            objectives_late: self.objectives_late(),
            cleared,
            greed_percent,
            grudge: self.grudge.gold,
            spent: self.gold_spent,
        })
    }
}

/// Everything kept between runs (and page reloads): wallet, unlocks,
/// settings, lifetime stats and the best run. Loaded at start-up and saved
/// whenever it changes by the app's storage adapter.
#[derive(Resource, Debug, Clone, Default, Deref, DerefMut)]
pub struct PlayerProfile(pub Profile);

/// The achievements unlocked in the run under way or the one just ended,
/// in the order unlocked, for the end screens. Kept by the app's
/// achievements plugin (and initialised by `ui`), never by gameplay.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct RunAchievements(pub Vec<emberbound_domain::achievements::AchievementId>);

/// The items of gear found in the run under way or the one just ended
/// (#139), in the order found: its achievements' items, then what it found
/// when it ended. For the end screens; kept by the app's gear drops plugin
/// (and initialised by `ui`), never by gameplay.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct RunGear(pub Vec<emberbound_domain::gear::Found>);

/// The lore scrolls found in the run under way or the one just ended (#548),
/// and the gold its spares pay when it ends. Kept by the app's scrolls
/// plugin (and initialised by `ui`), never by gameplay.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct RunScrolls {
    pub found: Vec<emberbound_domain::scrolls::ScrollId>,
    pub spare_gold: u64,
}

/// The potions the run under way wears, one a belt slot (#421): the
/// profile's belt as far as its satchel holds them, used up by the app as the
/// run starts.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq, Deref, DerefMut)]
pub struct RunBelt(pub emberbound_domain::potions::Belt);

/// What the potions in the run's belt do (#421), all run long. Set by the app
/// as the run starts, which also drinks the healing draught; `combat` spends
/// the shield. Read by `world` (speed), `combat` (fury, magnet) and `ui`.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Deref, DerefMut)]
pub struct PotionEffects(pub emberbound_domain::potions::BeltEffects);

/// The items of gear gathered from the field in the run under way or the one
/// just ended (#422), in the order gathered: `combat` keeps it, and `monsters`
/// adds what the goblin merchant sells (empty at
/// [`crate::RunSetup::Spawn`]); the app banks them in the profile when the
/// run ends.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct RunFinds(pub Vec<emberbound_domain::gear::GearId>);

/// The frame of `SpriteId::GearIcons` that pictures `item`: the icons are
/// drawn in the items' order.
pub fn gear_icon_frame(item: emberbound_domain::gear::GearId) -> usize {
    emberbound_domain::gear::GearId::ALL.iter().position(|&each| each == item).unwrap_or(0)
}

/// Where gameplay events go: the [`Analytics`] backend the app plugs in,
/// [`NoAnalytics`] unless one is. Anyone may record an event.
#[derive(Resource)]
pub struct AnalyticsSink(pub Box<dyn Analytics + Send + Sync>);

impl Default for AnalyticsSink {
    fn default() -> Self {
        AnalyticsSink(Box::new(NoAnalytics))
    }
}

impl AnalyticsSink {
    pub fn record(&mut self, event: GameEvent) {
        self.0.record(&event);
    }
}

/// Whether the run that just ended set a new best run. Set by the app when
/// a run ends; read by `ui` for the end screens.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct NewBest(pub bool);

/// The day by the device's clock, kept fresh by the app outside runs, and what
/// the run that just ended did for its missions; `ui` reads it for the camp,
/// the menus and the end screens.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Today {
    /// The day's number (see `emberbound_domain::daily::day_of`).
    pub day: u32,
    /// Seconds until the next day's missions.
    pub seconds_left: u32,
    /// Seconds since 1970, kept fresh in the camp and the ember vale, whose
    /// flights rest by it.
    pub now: u64,
    /// The daily missions the run that just ended finished, and the Dragon
    /// Scales they paid.
    pub run: emberbound_domain::daily::Tally,
    /// What that run was worth in the day's ranking, and whether it is the
    /// player's best of the day.
    pub score: Option<(Score, bool)>,
}

/// The boons currently on offer while in [`crate::RunPhase::ChoosingBoon`].
#[derive(Resource, Debug, Clone, Default)]
pub struct BoonOffer(pub Vec<Boon>);

/// The ground of the current run: an endless world generated chunk by chunk
/// around the hero, or a finite valley (still used by tests). Regenerated by
/// the app on [`crate::RunSetup::Reset`].
///
/// Read it through [`Terrain::tiles`]; on the endless world only chunks near
/// the hero are loaded, and `world` keeps them loaded as the hero walks
/// (see [`Terrain::load_around`]). Everything else reads as solid forest.
#[derive(Resource, Debug, Clone)]
pub enum Terrain {
    /// A fixed valley walled in by forest.
    Valley(WorldMap),
    /// Endless ground streamed in chunks.
    Endless(ChunkedWorld),
}

impl Terrain {
    /// Chunks loaded on each side of the hero's chunk. One chunk is 32
    /// tiles, so everything within 32 tiles (512 units) of the hero, more
    /// than the creature leash, is always loaded.
    pub const LOADED_RADIUS: i32 = 1;
    /// Chunks kept before the least recently used are dropped: the 3x3
    /// around the hero plus room to walk back without regenerating.
    const CHUNK_CAPACITY: usize = 25;

    /// A fresh endless Emberwood for `seed`, already loaded around the start.
    pub fn endless(seed: u64) -> Self {
        Self::endless_in(seed, TerrainMix::default())
    }

    /// A fresh endless world for `seed` with the ground laid out by `mix`
    /// (the run's realm's), already loaded around the start.
    pub fn endless_in(seed: u64, mix: TerrainMix) -> Self {
        let mut terrain = Self::Endless(ChunkedWorld::with_terrain(seed, Self::CHUNK_CAPACITY, mix));
        let (x, y) = terrain.tiles().spawn_point();
        terrain.load_around(Vec2::new(x, y));
        terrain
    }

    /// The ground as collision, spawning, routing and drawing read it.
    pub fn tiles(&self) -> &dyn TileSource {
        match self {
            Self::Valley(map) => map,
            Self::Endless(world) => world,
        }
    }

    /// Whether the chunks around a world position are all loaded already.
    /// Always `true` for a valley.
    pub fn is_loaded_around(&self, position: Vec2) -> bool {
        let Self::Endless(world) = self else { return true };
        let (tx, ty) = WorldMap::tile_coords(position.x, position.y);
        let ((cx, cy), _) = chunk_coords(tx, ty);
        let r = Self::LOADED_RADIUS;
        (-r..=r).all(|dy| (-r..=r).all(|dx| world.is_loaded(cx + dx, cy + dy)))
    }

    /// Whether every tile in the rectangle from `min` to `max` (inclusive,
    /// in tile coordinates) is loaded, so it reads as its real ground
    /// rather than as forest. Always `true` for a valley.
    pub fn is_area_loaded(&self, min: IVec2, max: IVec2) -> bool {
        let Self::Endless(world) = self else { return true };
        let ((x0, y0), _) = chunk_coords(min.x, min.y);
        let ((x1, y1), _) = chunk_coords(max.x, max.y);
        (y0..=y1).all(|cy| (x0..=x1).all(|cx| world.is_loaded(cx, cy)))
    }

    /// Loads the chunks around a world position, dropping far ones once
    /// past capacity. Does nothing for a valley.
    pub fn load_around(&mut self, position: Vec2) {
        if let Self::Endless(world) = self {
            let (tx, ty) = WorldMap::tile_coords(position.x, position.y);
            world.load_around(tx, ty, Self::LOADED_RADIUS);
        }
    }
}

impl Default for Terrain {
    fn default() -> Self {
        Self::Valley(world::generate(16, 16, &mut GameRng::new(1)))
    }
}

/// The language player-facing text is shown in. English until the player
/// picks another in Settings.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Language(pub Lang);

/// Add trauma (`0..=1`) to shake the camera; `world` applies and decays it.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct ScreenShake {
    pub trauma: f32,
}

impl ScreenShake {
    pub fn add(&mut self, trauma: f32) {
        self.trauma = (self.trauma + trauma).clamp(0.0, 1.0);
    }
}

/// The game's random number generator: the adapter behind the domain's
/// [`RandomSource`] port (xorshift64*).
#[derive(Resource, Debug, Clone)]
pub struct GameRng(u64);

impl GameRng {
    pub fn new(seed: u64) -> Self {
        // Scramble the seed (splitmix64) so nearby seeds diverge; never zero.
        let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Self((z ^ (z >> 31)).max(1))
    }

    /// Next raw 64-bit value, e.g. to seed a world.
    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Random unit vector.
    pub fn direction(&mut self) -> Vec2 {
        Vec2::from_angle(self.range(0.0, std::f32::consts::TAU))
    }
}

impl Default for GameRng {
    fn default() -> Self {
        Self::new(0xE4BE_7B07)
    }
}

impl RandomSource for GameRng {
    fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Randomness for presentation only (particles, damage-number jitter).
/// Kept apart from [`GameRng`] so a cosmetic change never shifts spawns or
/// loot: gameplay draws from `GameRng` alone.
#[derive(Resource, Debug, Clone, Deref, DerefMut)]
pub struct FxRng(pub GameRng);

impl Default for FxRng {
    fn default() -> Self {
        Self(GameRng::new(0xF0F0_F0F0))
    }
}

/// Whether this run is drawn in 3D (`view3d`): set when a run starts (every
/// run is, when the 3D view is in the app). While it is on, `world` leaves
/// the flat ground, its water and obstacles, and its step puffs to the 3D
/// view. Presentation only: gameplay never reads it, and only the
/// presentation plugins register it, so the headless gameplay app keeps its
/// resources (and its replays) exactly as they were.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct View3d(pub bool);

/// The undercity (#549) as the player has opened it, laid out as its screen
/// opens. Never in a headless app.
#[derive(Resource, Debug, Clone, Default)]
pub struct Halls(pub Undercity);

impl Halls {
    /// The middle of its map in the world.
    fn middle() -> Vec2 {
        let middle = Undercity::MAP_TILES as i32 / 2;
        WorldMap::tile_center(middle, middle).into()
    }

    /// Where its point `at` is in the world, however the view turns it.
    pub fn to_world(at: Vec2) -> Vec2 {
        Self::middle() + ViewAngle::get().to_ground(at - Vec2::Y * Undercity::MIDDLE)
    }

    /// The point of it the world point `at` shows.
    pub fn from_world(at: Vec2) -> Vec2 {
        ViewAngle::get().to_screen(at - Self::middle()) + Vec2::Y * Undercity::MIDDLE
    }
}

/// The seed of the current (or last) run, so a bug report can name it and
/// the run can be played again.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RunSeed {
    /// Asked for up front (`?seed=` on the web, `EMBERBOUND_SEED`
    /// natively): every run uses it instead of a fresh one.
    pub fixed: Option<u64>,
    /// Asked for the next run only (`StartRun { seed: Some(_) }`); wins
    /// over [`RunSeed::fixed`].
    pub requested: Option<u64>,
    /// The seed the current run's [`GameRng`] started from.
    pub current: u64,
}

impl RunSeed {
    /// Every run starts from `seed`.
    pub fn fixed(seed: u64) -> Self {
        Self { fixed: Some(seed), requested: None, current: seed }
    }

    /// Picks the next run's seed: the requested one, the fixed one, or else
    /// `fresh`.
    pub fn next(&mut self, fresh: u64) -> u64 {
        self.current = self.requested.take().or(self.fixed).unwrap_or(fresh);
        self.current
    }
}

/// The tuning tables gameplay reads its numbers from (`assets/data/`).
/// The shipped ones by default; tools may insert edited ones before a run.
#[derive(Resource, Debug, Clone, Default, PartialEq, Deref, DerefMut)]
pub struct Tuning(pub Tables);

pub(crate) fn register(app: &mut App) {
    app.init_resource::<PlayerIntent>()
        .init_resource::<MenuInput>()
        .init_resource::<HeroState>()
        .init_resource::<RunStats>()
        .init_resource::<PlayerProfile>()
        .init_resource::<AnalyticsSink>()
        .init_resource::<NewBest>()
        .init_resource::<Today>()
        .init_resource::<BoonOffer>()
        .init_resource::<Terrain>()
        .init_resource::<ScreenShake>()
        .init_resource::<Language>()
        .init_resource::<GameRng>()
        .init_resource::<FxRng>()
        .init_resource::<RunSeed>()
        .init_resource::<Tuning>()
        .init_resource::<CommandQueue>()
        .init_resource::<Primed>()
        .init_resource::<RunBelt>()
        .init_resource::<PotionEffects>()
        .init_resource::<RunFinds>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_uniform_enough_and_in_range() {
        let mut rng = GameRng::new(123);
        let samples: Vec<f32> = (0..10_000).map(|_| rng.next_f32()).collect();
        assert!(samples.iter().all(|v| (0.0..1.0).contains(v)));
        let mean = samples.iter().sum::<f32>() / samples.len() as f32;
        assert!((mean - 0.5).abs() < 0.02, "mean was {mean}");
    }

    #[test]
    fn a_run_spends_only_the_gold_it_has_gathered() {
        let mut stats = RunStats { kills: 50, elapsed: 65.0, ..default() };
        assert_eq!(stats.purse(), 60);
        assert!(!stats.spend(61));
        assert!(stats.spend(45));
        assert!(!stats.spend(45), "it is gone");
        assert_eq!((stats.purse(), stats.gold_spent), (15, 45));
        assert_eq!(stats.payout(false, 0).total(), 15);
        stats.kills += 10;
        assert_eq!(stats.payout(true, 0).total(), 70 + 52 - 45, "the clear's share counts all it earned");
    }

    #[test]
    fn a_fixed_seed_starts_every_run() {
        let mut seed = RunSeed::default();
        assert_eq!(seed.next(42), 42);
        assert_eq!(seed.current, 42);
        let mut seed = RunSeed::fixed(7);
        assert_eq!((seed.next(42), seed.next(43)), (7, 7));
        assert_eq!(seed.current, 7);
    }

    #[test]
    fn an_endless_terrain_starts_loaded_and_follows_the_hero() {
        let mut terrain = Terrain::endless(5);
        let (x, y) = terrain.tiles().spawn_point();
        assert!(terrain.is_loaded_around(Vec2::new(x, y)));
        assert!(terrain.tiles().is_walkable_at(x, y, 6.0));
        let far = Vec2::new(40_000.0, -25_000.0);
        assert!(!terrain.is_loaded_around(far));
        terrain.load_around(far);
        assert!(terrain.is_loaded_around(far));
        // Everything within 32 tiles of the hero is loaded ground.
        for (dx, dy) in [(-511.0, 0.0), (511.0, 511.0), (0.0, -511.0)] {
            let Terrain::Endless(world) = &terrain else { unreachable!() };
            let (tx, ty) = WorldMap::tile_coords(far.x + dx, far.y + dy);
            assert!(world.loaded_tile(tx, ty).is_some(), "({dx}, {dy}) from the hero is not loaded");
        }
    }

    #[test]
    fn area_loading_checks_every_chunk_the_area_touches() {
        let terrain = Terrain::endless(5);
        let Terrain::Endless(world) = &terrain else { unreachable!() };
        let (sx, sy) = terrain.tiles().spawn_point();
        let (tx, ty) = WorldMap::tile_coords(sx, sy);
        let here = IVec2::new(tx, ty);
        assert!(terrain.is_area_loaded(here, here));
        // Walk right until the first tile that is not loaded.
        let edge =
            (0..).map(|dx| here + IVec2::new(dx, 0)).find(|t| world.loaded_tile(t.x, t.y).is_none()).unwrap();
        assert!(terrain.is_area_loaded(here, edge - IVec2::X));
        assert!(!terrain.is_area_loaded(here, edge));
        assert!(!terrain.is_area_loaded(edge, edge + IVec2::splat(3)));
        // A valley is always loaded.
        let valley = Terrain::default();
        assert!(valley.is_area_loaded(IVec2::splat(-1000), IVec2::splat(1000)));
    }

    #[test]
    fn a_requested_seed_starts_one_run() {
        let mut seed = RunSeed::fixed(7);
        seed.requested = Some(99);
        assert_eq!((seed.next(42), seed.next(43)), (99, 7));
        let mut seed = RunSeed { requested: Some(5), ..default() };
        assert_eq!((seed.next(42), seed.next(43)), (5, 43));
    }

    #[test]
    fn a_live_dash_is_kept_until_one_step_takes_it() {
        let mut queue = CommandQueue::default();
        assert_eq!(queue.take_live(), Intent::default(), "no device yet");
        queue.set_live(Intent { dash: true, ..default() });
        // A frame without a step: the next reading lacks the press but keeps it.
        queue.set_live(Intent { movement: (1.0, 0.0), ..default() });
        let first = queue.take_live();
        assert_eq!((first.movement, first.dash), ((1.0, 0.0), true));
        let second = queue.take_live();
        assert_eq!((second.movement, second.dash), ((1.0, 0.0), false), "the press is used up");
        queue.clear_live();
        assert_eq!(queue.take_live(), Intent::default());
    }

    #[test]
    fn waiting_commands_are_found_by_kind() {
        let mut queue = CommandQueue::default();
        queue.push_back(Command::ChooseBoon { index: 2 });
        assert!(queue.has_waiting(&Command::ChooseBoon { index: 0 }));
        assert!(!queue.has_waiting(&Command::Pause));
    }

    #[test]
    fn a_runs_uses_say_what_came_of_each_mechanic() {
        let mut stats = RunStats { gold_spent: 45, perfect_dodges: 2, ..Default::default() };
        assert_eq!(stats.uses().grudge, GrudgeEnd::Unmet);
        stats.hunt.fed = 3;
        stats.grudge.arrived = true;
        let met = RunUses { meals: 3, merchant_gold: 45, perfect_dodges: 2, grudge: GrudgeEnd::Met };
        assert_eq!(stats.uses(), met);
        stats.grudge.settled = true;
        assert_eq!(stats.uses().grudge, GrudgeEnd::Settled);
    }
}
