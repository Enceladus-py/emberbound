//! Bestiary context: what lives in the valley and how dangerous it is.
//!
//! The numbers are data: [`Bestiary`] is read from
//! `assets/data/bestiary.ron`, which every build embeds, and tools such as
//! `sim --data` can load another copy without a rebuild.

use serde::{Deserialize, Serialize};

pub mod ai;

pub use self::ai::MonsterAi;
pub use crate::tuning::TuningError;
use crate::tuning::check_numbers;

mod boss_rules;
pub use boss_rules::{
    BossRules, BruteRules, BurrowerRules, DragonRules, HydraRules, SentinelRules, SummonerRules,
};

/// How a lesser monster moves and fights.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Behavior {
    /// Walks straight at the hero.
    Chase,
    /// Flies over terrain, weaving erratically towards the hero.
    Swoop,
    /// Keeps its distance and throws projectiles.
    Skirmish { preferred_distance: f32, shot_cooldown: f32, shot_damage: f32, shot_speed: f32 },
    /// Pauses to wind up, then lunges in a straight line. A touch while
    /// lunging shoves the hero `knockback` far (world units per second of
    /// impulse) instead of the usual contact shove, if given.
    Lunge {
        windup: f32,
        lunge_speed: f32,
        lunge_time: f32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        knockback: Option<f32>,
    },
    /// Hunts in a pack of `size.0` to `size.1` that arrives together,
    /// circles the hero `circle_distance` away for `circle_time` seconds,
    /// then rushes in all at once at `rush_speed` for `rush_time` seconds,
    /// and falls back to circle again.
    Pack { size: (u32, u32), circle_distance: f32, circle_time: f32, rush_speed: f32, rush_time: f32 },
    /// Dives under the ground and tracks the hero as a moving mound at
    /// `burrow_speed`, out of reach of every blow; once beneath them it
    /// stops for `windup` seconds (the mound trembles), bursts up there,
    /// and fights above ground for `surface_time` seconds before it dives
    /// again.
    Burrow { burrow_speed: f32, windup: f32, surface_time: f32 },
    /// Drifts at the hero for `rest` seconds, then fades out over `fade`
    /// seconds (out of reach of every blow, and harmless), reappears
    /// `distance` from the hero, fades back in over `fade` seconds and
    /// strikes: it darts at where the hero is then at `strike_speed` for
    /// `strike_time` seconds.
    Blink { rest: f32, fade: f32, distance: f32, strike_speed: f32, strike_time: f32 },
}

impl Behavior {
    /// How many of this kind arrive together, at least and at most: only a
    /// pack hunter comes in a group of its own.
    pub fn pack_size(&self) -> Option<(u32, u32)> {
        match *self {
            Behavior::Pack { size, .. } => Some(size),
            _ => None,
        }
    }
}

/// A trail of ice a monster leaves where it goes: a patch `radius` wide
/// every `every` seconds, lasting `seconds`, that chills the hero standing
/// on it (they walk `slow` slower, a share of their speed).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IceTrail {
    pub every: f32,
    pub radius: f32,
    pub seconds: f32,
    pub slow: f32,
}

/// A venomous touch: a monster with one poisons the hero it touches, who
/// then loses `per_second` health a second for `seconds` (a new sting
/// starts the time afresh). Venom wears the hero down but never kills: it
/// stops at 1 health, since its slow drain gives no mercy window.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Venom {
    pub per_second: f32,
    pub seconds: f32,
}

/// A shield borne in front: blows that come from within `arc` degrees of
/// where its bearer faces (either side) are blocked. The bearer turns to
/// face the hero at only `turn` degrees a second, so a quick hero can get
/// round it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shield {
    pub arc: f32,
    pub turn: f32,
}

/// What a monster that splits when it dies breaks into: `into` smaller
/// ones of its kind where it fell, each `size` its size (body and sprite)
/// and with `health` its health (both shares). The splits drop nothing,
/// count as no kill (the one that split was the kill) and never split
/// again.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Split {
    pub into: u32,
    pub size: f32,
    pub health: f32,
}

/// The most a monster may split into when it dies.
pub const MAX_SPLIT: u32 = 4;

/// A monster that blinks away when struck: a blow that lands sets it
/// fading out over `fade` seconds (out of reach of every blow, and
/// harmless), it reappears `distance` further from the hero, fades back
/// in over `fade` seconds, and cannot blink again for `rest` seconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evade {
    pub distance: f32,
    pub fade: f32,
    pub rest: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MonsterKind {
    Slime,
    Bat,
    Goblin,
    Wyrmling,
    // Buzkar's (#191).
    FrostSlime,
    IceBat,
    Yeti,
    SnowWolf,
    // Kumsar's (#193).
    Scarab,
    MummyArcher,
    DuneScorpion,
    SandWurm,
    // Sazkara's (#194).
    BogToad,
    Leech,
    DrownedKnight,
    Wisp,
    // Kulzar's (#195).
    MagmaSlime,
    Imp,
    ObsidianGolem,
    AshWraith,
}

/// The largest pack a pack hunter (or swarm) may come in.
pub const MAX_PACK: u32 = 12;

/// The most heads a hydra may rise with.
pub const MAX_HEADS: u32 = 7;

/// The most beams a sentinel may sweep at once.
pub const MAX_BEAMS: u32 = 6;
/// Most cracks of lava a brute's slam splits.
pub const MAX_CRACKS: u32 = 8;
/// Most portals a summoner steps between.
pub const MAX_PORTALS: u32 = 6;
/// Most meteors a dragon calls down at once, and most rings of cool stone
/// in its lava floor.
pub const MAX_METEORS: u32 = 8;
pub const MAX_ISLANDS: u32 = 6;

/// Concrete numbers for one monster at a given difficulty.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonsterSpec {
    pub kind: MonsterKind,
    pub max_health: f32,
    /// World units per second.
    pub speed: f32,
    pub contact_damage: f32,
    pub armor: f32,
    pub xp_reward: u32,
    /// Collision radius in world units.
    pub radius: f32,
    pub flies: bool,
    pub behavior: Behavior,
    /// The ice this monster leaves behind, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ice_trail: Option<IceTrail>,
    /// The venom of its touch, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venom: Option<Venom>,
    /// A swarm of this kind arrives together, at least `.0` and at most
    /// `.1` of them, each hunting on its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swarm: Option<(u32, u32)>,
    /// Whether its touch latches on: it clings to the hero, its bite put
    /// away, and drains them by its `venom` until a dash or a blow shakes
    /// it off.
    #[serde(default, skip_serializing_if = "is_false")]
    pub latches: bool,
    /// The shield it bears in front, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shield: Option<Shield>,
    /// What it splits into when it dies, if it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub splits: Option<Split>,
    /// How it blinks away when struck, if it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evades: Option<Evade>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl MonsterKind {
    pub const ALL: [MonsterKind; 20] = [
        MonsterKind::Slime,
        MonsterKind::Bat,
        MonsterKind::Goblin,
        MonsterKind::Wyrmling,
        MonsterKind::FrostSlime,
        MonsterKind::IceBat,
        MonsterKind::Yeti,
        MonsterKind::SnowWolf,
        MonsterKind::Scarab,
        MonsterKind::MummyArcher,
        MonsterKind::DuneScorpion,
        MonsterKind::SandWurm,
        MonsterKind::BogToad,
        MonsterKind::Leech,
        MonsterKind::DrownedKnight,
        MonsterKind::Wisp,
        MonsterKind::MagmaSlime,
        MonsterKind::Imp,
        MonsterKind::ObsidianGolem,
        MonsterKind::AshWraith,
    ];
}

impl MonsterSpec {
    /// What one of the monsters it splits into is, if it splits: its kind,
    /// smaller and weaker by the split's shares, with no reward of its own
    /// and no split of its own.
    pub fn split_child(&self) -> Option<MonsterSpec> {
        let split = self.splits?;
        Some(MonsterSpec {
            max_health: (self.max_health * split.health).round().max(1.0),
            radius: self.radius * split.size,
            xp_reward: 0,
            splits: None,
            ..*self
        })
    }

    /// How many of this kind arrive together, at least and at most: a pack
    /// hunter's pack or a swarm. Every other kind comes alone (or in the
    /// director's ordinary packs).
    pub fn group_size(&self) -> Option<(u32, u32)> {
        self.behavior.pack_size().or(self.swarm)
    }

    /// These stats (the ones at difficulty 1.0, the start of a run) at
    /// `difficulty`. Health and damage scale with difficulty; speed only
    /// creeps up so fights stay readable.
    pub fn at(&self, difficulty: f32, scaling: &DifficultyScaling) -> MonsterSpec {
        let d = difficulty.max(1.0);
        let speed_scale = 1.0 + (d - 1.0) * scaling.speed;
        let behavior = match self.behavior {
            Behavior::Skirmish { preferred_distance, shot_cooldown, shot_damage, shot_speed } => {
                Behavior::Skirmish {
                    preferred_distance,
                    shot_cooldown,
                    shot_damage: shot_damage * d,
                    shot_speed,
                }
            }
            other => other,
        };
        MonsterSpec {
            max_health: (self.max_health * d).round(),
            speed: self.speed * speed_scale,
            contact_damage: (self.contact_damage * (1.0 + (d - 1.0) * scaling.contact_damage)).round(),
            behavior,
            ..*self
        }
    }
}

/// The bosses of the realms: the three elder dragons, Buzkar's own (#192),
/// Sazkara's (#194), Kumsar's (#193) and Kulzar's (#195). Which a realm
/// fights, and in which order, is its boss chain (`realms.ron`); a step of a
/// chain may bring several at once (Kulzar's rematch of the elders).
///
/// A boss that comes back stronger in its home realm (a "true form", such
/// as Buzhan in Buzkar) is a variant of its own here, with its own spec in
/// `bestiary.ron` and its own place in that realm's chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BossKind {
    MossWyrm,
    FrostDrake,
    AshenTyrant,
    // Buzkar's (#192).
    YetiChieftain,
    FrostShaman,
    /// Buzhan, the Frost Drake, in his true form: the elder met in Yarpak
    /// Woods, fought in his home.
    FrostDrakeTrue,
    // Sazkara's (#194).
    DrownedCaptain,
    BogWitch,
    LeechMother,
    // Sazkara's last (#194).
    Hydra,
    // Kumsar's (#193).
    ScorpionQueen,
    TombGuardian,
    /// Sahrak, the Sand Serpent: Kumsar's last.
    SandSerpent,
    // Kulzar's (#195).
    ObsidianColossus,
    ImpLord,
    WraithQueen,
    /// Kulhan, the Ashen Tyrant, in his true form, the Ash Lord: the elder
    /// met in Yarpak Woods, fought in his home, Kulzar's last and the end of
    /// the game.
    AshenTyrantTrue,
    // The encore's own bosses (#359), one a realm, met once it is cleared.
    GoblinKing,
    IceSentinel,
    DuneBreaker,
    ReedWatcher,
    CinderCaller,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragonPhase {
    /// A dragon circles the hero and breathes cones of projectiles; a
    /// brute stalks, charges and slams.
    Stalking,
    /// Below the enrage threshold: faster, and a dragon adds radial novas,
    /// a brute more rings to each slam.
    Enraged,
}

/// A boss's body, as read from `bestiary.ron`, and how it fights
/// (`pattern`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossSpec {
    pub kind: BossKind,
    pub max_health: f32,
    pub speed: f32,
    pub contact_damage: f32,
    pub armor: f32,
    pub xp_reward: u32,
    pub radius: f32,
    /// Health fraction below which the boss enrages.
    pub enrage_below: f32,
    /// Minions a dragon calls in while enraged, if any.
    pub summons: Option<MonsterKind>,
    pub pattern: BossPattern,
}

/// How a boss fights. The boss AI (`monsters/src/dragon/` for `Dragon`,
/// `monsters/src/brute.rs` for `Brute`, `monsters/src/summoner.rs` for
/// `Summoner`, `monsters/src/hydra.rs` for `Hydra`,
/// `monsters/src/sentinel.rs` for `Sentinel`, `monsters/src/burrower.rs`
/// for `Burrower`) dispatches on it when the boss is spawned.
///
/// To add a pattern:
/// 1. add a variant here carrying its own numbers, and check them in
///    [`Bestiary::validate`];
/// 2. add its AI module next to `monsters/src/dragon/`, and a match arm in
///    `dragon::spawn::spawn_dragon` that builds its brain;
/// 3. give a boss `pattern: Brute((...))` in `bestiary.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum BossPattern {
    /// Stalks the hero at a distance, breathes cones of projectiles and,
    /// enraged, adds radial novas: the elder dragons. Some fight a last
    /// phase in a blizzard (Buzhan's true form); Kulhan's true form calls
    /// down ash meteors and fights his last phase on a floor of lava.
    Dragon(DragonPattern),
    /// Walks at the hero, charges along a line it shows first and slams the
    /// ground in rings of ice shards; enraged, it is quicker and each slam
    /// sends more rings: Buzkar's Yeti chieftain, Sazkara's Drowned
    /// captain, who charges behind a shield, Kumsar's Scorpion queen,
    /// who leaves pools of venom and calls in scorpions, and Kulzar's
    /// Obsidian colossus, whose slams split cracks of lava in the ground.
    Brute(BrutePattern),
    /// Keeps away from the hero, throws bolts and raises lesser monsters
    /// round itself; it may veil the valley in fog, feed on the leeches
    /// that cling to the hero or raise ice walls in the hero's way, or step
    /// between portals instead of walking: Sazkara's Bog witch and Leech
    /// mother, Buzkar's Frost shaman, Kulzar's Imp lord.
    Summoner(SummonerPattern),
    /// Wades at the hero behind a fan of heads on long necks, each a
    /// target of its own that bites and spits; the body can't be hurt
    /// while a head stands. A cut head leaves a stump that grows a new
    /// head unless it is burned shut in time: Sazkara's Hydra.
    Hydra(HydraPattern),
    /// Plods at the hero, too slow to catch one who keeps moving, and now
    /// and then stands still, its eyes kindling, then sweeps beams of light
    /// (or gales of burning ash) across the ground round it: Kumsar's Tomb
    /// guardian, Kulzar's Ash wraith queen.
    Sentinel(SentinelPattern),
    /// Hunts under the sand as a moving mound no blow can reach, trembles
    /// beneath the hero, bursts up in an arc and lies above the sand a
    /// while spitting sand before it dives again: Kumsar's Sand serpent.
    Burrower(BurrowerPattern),
}

/// The numbers of the [`BossPattern::Dragon`] pattern.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DragonPattern {
    /// Distance the dragon tries to keep from the hero while stalking.
    pub orbit_distance: f32,
    pub breath_damage: f32,
    /// Projectiles per breath, fanned across `breath_spread_degrees`.
    pub breath_projectiles: u32,
    pub breath_spread_degrees: f32,
    pub breath_cooldown: f32,
    pub projectile_speed: f32,
    /// Projectiles in the radial burst used while enraged.
    pub nova_projectiles: u32,
    pub nova_cooldown: f32,
    /// A last phase some dragons fight in, if any (Buzhan's true form).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blizzard: Option<Blizzard>,
    /// Ash meteors it calls down on the hero all through the fight, if any
    /// (Kulhan's true form).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meteors: Option<Meteors>,
    /// A last phase in which the ground turns to lava, if any (Kulhan's
    /// true form).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lava_floor: Option<LavaFloor>,
}

/// The ash meteors a dragon calls down (Kulhan's true form): every `every`
/// seconds (that much faster when enraged, by `enraged_haste`), `count`
/// meteors fall round the hero, the first where the hero stands, the rest
/// up to `spread` away. Each spot is marked on the ground for `warn`
/// seconds before its meteor lands, and the hero within `radius` of it then
/// takes a blow of `damage`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Meteors {
    pub every: f32,
    pub count: u32,
    pub spread: f32,
    pub warn: f32,
    pub radius: f32,
    pub damage: f32,
    pub enraged_haste: f32,
}

/// A dragon's lava floor (Kulhan's true form): below `below` of its health,
/// for the rest of the fight, every `every` seconds the ground round the
/// hero turns to lava. First `islands` rings of cool stone, `island_radius`
/// wide, show round the hero (within `reach`) for `warn` seconds while the
/// ground glows; then for `seconds` the floor burns, and the hero standing
/// outside every ring takes a blow of `damage` each time their mercy window
/// is over, as on Kulzar's banks.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LavaFloor {
    pub below: f32,
    pub every: f32,
    pub warn: f32,
    pub seconds: f32,
    pub islands: u32,
    pub island_radius: f32,
    pub reach: f32,
    pub damage: f32,
}

impl DragonPattern {
    /// Where its last phase begins, as a share of its health: its blizzard
    /// or its lava floor, if it has one.
    pub fn last_phase_below(&self) -> Option<f32> {
        self.blizzard.map(|blizzard| blizzard.below).or(self.lava_floor.map(|floor| floor.below))
    }
}

/// A dragon's blizzard: below `below` of its health a blizzard closes in
/// for the rest of the fight. Only `view` world units round the hero can
/// be seen, and every `sweep_every` seconds the dragon sweeps its frost
/// breath across `sweep_degrees` centred on the hero: `sweep_shots` shots,
/// one after another over `sweep_seconds`, each with the breath's damage
/// and speed.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blizzard {
    pub below: f32,
    pub view: f32,
    pub sweep_every: f32,
    pub sweep_degrees: f32,
    pub sweep_shots: u32,
    pub sweep_seconds: f32,
}

/// The short-lived ice walls a summoner raises between itself and the hero
/// (Buzkar's Frost shaman): every `every` seconds (faster when enraged), a
/// wall of `pillars` ice pillars, `gap` apart and `radius` wide, rises
/// across the hero's way halfway to the summoner, and melts after
/// `seconds`. Nothing on foot passes through a pillar; flyers and shots do.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IceWalls {
    pub every: f32,
    pub pillars: u32,
    pub gap: f32,
    pub radius: f32,
    pub seconds: f32,
}

/// The numbers of the [`BossPattern::Brute`] pattern. Distances are in
/// world units, speeds in world units per second, times in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrutePattern {
    /// Rest between the end of one attack and the start of the next.
    pub attack_cooldown: f32,
    /// A hero this close is slammed; farther, up to `charge_reach`, charged.
    pub slam_reach: f32,
    pub charge_reach: f32,
    /// How long the brute stands showing its charge's line before it goes.
    pub charge_windup: f32,
    pub charge_speed: f32,
    /// How far a charge carries: the length of the line it shows.
    pub charge_distance: f32,
    /// How hard a touch while charging shoves the hero.
    pub charge_knockback: f32,
    /// How long it rears up before a slam.
    pub slam_windup: f32,
    /// Shards in each ring, and rings in each slam (calm and enraged), one
    /// every `ring_every` seconds, each turned half a gap from the last.
    pub ring_shards: u32,
    pub rings: u32,
    pub enraged_rings: u32,
    pub ring_every: f32,
    pub shard_damage: f32,
    pub shard_speed: f32,
    /// Enraged, the brute walks, winds up and rests this many times as fast.
    pub enraged_haste: f32,
    /// A shield it charges behind, if any: while it winds up and charges,
    /// blows from within this many degrees (either side) of its charge's
    /// line are turned aside. Down the rest of the time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shield_arc: Option<f32>,
    /// Pools of venom it leaves on the ground as it goes, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venom_pools: Option<VenomPools>,
    /// Lesser monsters it calls in round itself, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calls: Option<Calls>,
    /// Cracks of lava its slams split in the ground, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lava_cracks: Option<LavaCracks>,
}

/// The cracks of lava a brute's slam splits in the ground (Kulzar's
/// Obsidian colossus): with each slam's first ring, `count` cracks
/// (`enraged_count` when enraged) run out from its feet, `length` long and
/// `width` wide, the first towards the hero and the rest spread evenly round
/// it. Each glows for `seconds`; the hero standing on one takes a blow of
/// `damage` each time their mercy window is over, as on Kulzar's banks.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LavaCracks {
    pub count: u32,
    pub enraged_count: u32,
    pub length: f32,
    pub width: f32,
    pub seconds: f32,
    pub damage: f32,
}

/// The pools of venom a brute leaves where it goes (Kumsar's Scorpion
/// queen): while it walks or charges, a pool `radius` wide every `every`
/// seconds, lasting `seconds`; the hero standing in one is poisoned by its
/// `venom`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VenomPools {
    pub every: f32,
    pub radius: f32,
    pub seconds: f32,
    pub venom: Venom,
}

/// The lesser monsters a brute calls in (Kumsar's Scorpion queen): every
/// `every` seconds (faster when enraged), `count` of `kind` come up round
/// it, so long as fewer than `cap` of the ones it called are alive. Like a
/// summoner's, they give no rewards.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calls {
    pub kind: MonsterKind,
    pub every: f32,
    pub count: u32,
    pub cap: u32,
}

/// The numbers of the [`BossPattern::Summoner`] pattern. Distances are in
/// world units, speeds in world units per second, times in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SummonerPattern {
    /// The distance it keeps from the hero: it backs off from a hero who
    /// comes closer and drifts in towards one farther off.
    pub keep_away: f32,
    /// Rest between raisings, and how long it stands chanting before one.
    pub raise_cooldown: f32,
    pub raise_windup: f32,
    /// What it raises, in turn: the first, the second, the first again...
    pub raises: [MonsterKind; 2],
    /// Monsters raised at a time, calm and enraged.
    pub raise_count: u32,
    pub enraged_raise_count: u32,
    /// No more are raised while this many of the ones it raised are alive.
    pub minion_cap: u32,
    /// Bolts thrown at the hero in a fan of `bolt_spread_degrees`, every
    /// `bolt_cooldown` seconds.
    pub bolts: u32,
    pub bolt_spread_degrees: f32,
    pub bolt_cooldown: f32,
    pub bolt_damage: f32,
    pub bolt_speed: f32,
    /// Enraged, it raises, throws and moves this many times as fast.
    pub enraged_haste: f32,
    /// While it lives, fog veils the valley: only this far round the hero
    /// can be seen. None for a summoner that brings no fog.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fog_view: Option<f32>,
    /// Health it regains a second for each leech clinging to the hero...
    #[serde(default)]
    pub heal_per_latched: f32,
    /// Ice walls it raises across the hero's way, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ice_walls: Option<IceWalls>,
    /// ...counting at most this many leeches, however many cling, so a hero
    /// who can't shake them all off can still bring it down. At least 1
    /// when it heals at all. Data written before the cap existed reads as 3.
    #[serde(default = "default_feed_cap")]
    pub feed_cap: u32,
    /// Portals it steps between instead of walking, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portals: Option<Portals>,
}

/// The portals a summoner steps between (Kulzar's Imp lord): as it arrives
/// it tears open `count` portals round the hero, `ring` away; it stands in
/// one, and every `every` seconds (faster when enraged) it sinks into it and
/// comes out of another: the one nearest `keep_away` from the hero. What it
/// raises comes out of the portal it stands in. A hero who leaves the
/// portals more than `ring * 2` behind finds them torn open again round
/// them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Portals {
    pub count: u32,
    pub ring: f32,
    pub every: f32,
}

fn default_feed_cap() -> u32 {
    3
}

/// The numbers of the [`BossPattern::Hydra`] pattern. Distances are in
/// world units, speeds in world units per second, times in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HydraPattern {
    /// The heads it rises with, each fought as a target of its own.
    pub heads: u32,
    /// A head's health, its size and how hard its bite (touch) hurts.
    pub head_health: f32,
    pub head_radius: f32,
    pub bite_damage: f32,
    /// How far from the body its heads sway, fanned towards the hero
    /// across `neck_spread_degrees`.
    pub neck: f32,
    pub neck_spread_degrees: f32,
    /// Each standing head spits a bolt at the hero every `spit_cooldown`
    /// seconds, in turn with the others.
    pub spit_cooldown: f32,
    pub spit_damage: f32,
    pub spit_speed: f32,
    /// A cut head leaves a stump that grows a new head (at full health)
    /// after this long...
    pub regrow_seconds: f32,
    /// ...unless blows dealing this much land on the stump first, which
    /// burns it shut for good.
    pub stump_health: f32,
    /// Enraged, its heads spit and regrow this many times as fast.
    pub enraged_haste: f32,
}

/// The numbers of the [`BossPattern::Sentinel`] pattern. Distances are in
/// world units, angles in degrees, times in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentinelPattern {
    /// Rest between the end of one sweep and the start of the next.
    pub sweep_cooldown: f32,
    /// How long it stands still, its beams shown faintly where they will
    /// start, before a sweep.
    pub sweep_windup: f32,
    /// Beams it sweeps at once, calm and enraged, spread evenly round it;
    /// the first starts `sweep_degrees / 2` to one side of the hero.
    pub beams: u32,
    pub enraged_beams: u32,
    /// How far each beam reaches, how wide it is, and what it does to the
    /// hero it crosses.
    pub beam_reach: f32,
    pub beam_width: f32,
    pub beam_damage: f32,
    /// How far the beams turn in one sweep, and how long it takes.
    pub sweep_degrees: f32,
    pub sweep_seconds: f32,
    /// Enraged, it walks, winds up, sweeps and rests this many times as
    /// fast.
    pub enraged_haste: f32,
    /// What its beams are: the Tomb guardian's light, or the Ash wraith
    /// queen's gales of burning ash. Data written before there was a choice
    /// reads as light.
    #[serde(default)]
    pub beam: Beam,
}

/// What a sentinel sweeps: the look of its beams (they hurt the same).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Beam {
    /// Beams of light from its eyes (Kumsar's Tomb guardian).
    #[default]
    Light,
    /// Gales of burning ash (Kulzar's Ash wraith queen).
    Ash,
}

/// The numbers of the [`BossPattern::Burrower`] pattern. Distances are in
/// world units, speeds in world units per second, angles in degrees, times
/// in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BurrowerPattern {
    /// Under the sand: how fast its mound goes after the hero, and the
    /// longest it stays under before it comes up wherever it is.
    pub burrow_speed: f32,
    pub max_under: f32,
    /// How long the mound trembles beneath the hero before it bursts up.
    pub windup: f32,
    /// It bursts up in an arc this long, over this many seconds, and spits
    /// a fan of sand at the hero at the top of it.
    pub arc_distance: f32,
    pub arc_seconds: f32,
    /// Then it lies above the sand for `surface_seconds`, open to blows,
    /// spitting a fan every `spit_every` seconds, before it dives again.
    pub surface_seconds: f32,
    pub spit_every: f32,
    /// Each fan: `spit_shots` clots of sand across `spit_spread_degrees`.
    pub spit_shots: u32,
    pub spit_spread_degrees: f32,
    pub spit_damage: f32,
    pub spit_speed: f32,
    /// Enraged, it tunnels, trembles and spits this many times as fast, and
    /// stays up for that much less.
    pub enraged_haste: f32,
}

impl BossKind {
    /// Every boss. The ones a realm fights, and the order they are fought
    /// in, are its boss chain (`realms.ron`).
    pub const ALL: [BossKind; 22] = [
        BossKind::MossWyrm,
        BossKind::FrostDrake,
        BossKind::AshenTyrant,
        BossKind::YetiChieftain,
        BossKind::FrostShaman,
        BossKind::FrostDrakeTrue,
        BossKind::DrownedCaptain,
        BossKind::BogWitch,
        BossKind::LeechMother,
        BossKind::Hydra,
        BossKind::ScorpionQueen,
        BossKind::TombGuardian,
        BossKind::SandSerpent,
        BossKind::ObsidianColossus,
        BossKind::ImpLord,
        BossKind::WraithQueen,
        BossKind::AshenTyrantTrue,
        BossKind::GoblinKing,
        BossKind::IceSentinel,
        BossKind::DuneBreaker,
        BossKind::ReedWatcher,
        BossKind::CinderCaller,
    ];

    /// The elder dragons of Yarpak Woods' chain. Buzhan's true form is a
    /// `Dragon` too, but a boss of its own (Buzkar's last).
    pub const ELDERS: [BossKind; 3] = [BossKind::MossWyrm, BossKind::FrostDrake, BossKind::AshenTyrant];

    /// How many bosses a realm's chain usually holds. A realm's own chain
    /// (`realms.ron`) may be longer, as Sazkara's four are; the HUD and the
    /// end screens count against the run's realm's chain, and a record
    /// saved before chains could differ counts against this.
    pub const CHAIN_LENGTH: usize = 3;
}

impl BossSpec {
    pub fn phase(&self, health_fraction: f32) -> DragonPhase {
        if health_fraction < self.enrage_below { DragonPhase::Enraged } else { DragonPhase::Stalking }
    }
}

/// How monster stats grow with difficulty, per point above 1.0.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyScaling {
    /// Extra speed, as a fraction of the base speed.
    pub speed: f32,
    /// Extra contact damage, as a fraction of the base damage.
    pub contact_damage: f32,
}

/// Every monster and dragon, as read from `assets/data/bestiary.ron`.
/// Monster stats are the ones at difficulty 1.0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bestiary {
    pub difficulty: DifficultyScaling,
    /// The numbers every lesser monster's behaviour shares (left out, the
    /// shipped numbers).
    #[serde(default)]
    pub ai: MonsterAi,
    pub monsters: Vec<MonsterSpec>,
    pub dragons: Vec<BossSpec>,
    /// What every boss of a pattern shares (left out, the shipped numbers).
    #[serde(default)]
    pub boss_rules: BossRules,
}

/// The shipped bestiary file, embedded in every build.
pub const SHIPPED_BESTIARY: &str = include_str!("../../../assets/data/bestiary.ron");

impl Default for Bestiary {
    fn default() -> Self {
        Self::shipped()
    }
}

impl Bestiary {
    /// The bestiary every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_BESTIARY).unwrap_or_else(|error| panic!("assets/data/bestiary.ron: {error}"))
    }

    /// Reads and validates a bestiary file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let bestiary: Bestiary = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        bestiary.validate()?;
        Ok(bestiary)
    }

    /// Checks every kind is present once and no number is out of range.
    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        let DifficultyScaling { speed, contact_damage } = self.difficulty;
        check_numbers("difficulty", &[("speed", speed, false), ("contact_damage", contact_damage, false)])?;
        self.ai.validate()?;
        self.boss_rules.validate()?;
        for kind in MonsterKind::ALL {
            let count = self.monsters.iter().filter(|spec| spec.kind == kind).count();
            if count != 1 {
                return fail(format!("monsters: {kind:?} must appear once, found {count}"));
            }
        }
        for spec in &self.monsters {
            let mut numbers = vec![
                ("max_health", spec.max_health, true),
                ("speed", spec.speed, false),
                ("contact_damage", spec.contact_damage, false),
                ("armor", spec.armor, false),
                ("radius", spec.radius, true),
            ];
            if let Some(trail) = spec.ice_trail {
                numbers.extend([
                    ("ice_trail every", trail.every, true),
                    ("ice_trail radius", trail.radius, true),
                    ("ice_trail seconds", trail.seconds, true),
                ]);
                if !(0.0..1.0).contains(&trail.slow) {
                    return fail(format!(
                        "{:?}: ice_trail slow must be at least 0.0 and below 1.0, got {}",
                        spec.kind, trail.slow
                    ));
                }
            }
            if let Some(venom) = spec.venom {
                numbers.extend([
                    ("venom per_second", venom.per_second, true),
                    ("venom seconds", venom.seconds, true),
                ]);
            }
            if spec.latches && spec.venom.is_none() {
                return fail(format!("{:?}: a latcher drains by its venom, and has none", spec.kind));
            }
            if let Some(shield) = spec.shield {
                numbers.push(("shield turn", shield.turn, true));
                if !(shield.arc > 0.0 && shield.arc < 180.0) {
                    return fail(format!(
                        "{:?}: a shield's arc must be above 0 and below 180 degrees, got {}",
                        spec.kind, shield.arc
                    ));
                }
            }
            if let Some(split) = spec.splits {
                if split.into == 0 || split.into > MAX_SPLIT {
                    return fail(format!(
                        "{:?}: a split must break into 1 to {MAX_SPLIT}, got {}",
                        spec.kind, split.into
                    ));
                }
                for (field, share) in [("size", split.size), ("health", split.health)] {
                    if !(share > 0.0 && share <= 1.0) {
                        return fail(format!(
                            "{:?}: a split's {field} must be above 0 and at most 1, got {share}",
                            spec.kind
                        ));
                    }
                }
            }
            if let Some(evade) = spec.evades {
                numbers.extend([
                    ("evades distance", evade.distance, true),
                    ("evades fade", evade.fade, true),
                    ("evades rest", evade.rest, false),
                ]);
            }
            if let Some((least, most)) = spec.swarm {
                if spec.behavior.pack_size().is_some() {
                    return fail(format!("{:?}: a pack hunter cannot also come in a swarm", spec.kind));
                }
                if least == 0 || least > most || most > MAX_PACK {
                    return fail(format!(
                        "{:?}: a swarm's size must be 1 to {MAX_PACK}, the least first, got ({least}, {most})",
                        spec.kind
                    ));
                }
            }
            match spec.behavior {
                Behavior::Chase | Behavior::Swoop => {}
                Behavior::Burrow { burrow_speed, windup, surface_time } => numbers.extend([
                    ("burrow_speed", burrow_speed, true),
                    ("windup", windup, false),
                    ("surface_time", surface_time, false),
                ]),
                Behavior::Blink { rest, fade, distance, strike_speed, strike_time } => numbers.extend([
                    ("rest", rest, false),
                    ("fade", fade, true),
                    ("distance", distance, true),
                    ("strike_speed", strike_speed, true),
                    ("strike_time", strike_time, true),
                ]),
                Behavior::Skirmish { preferred_distance, shot_cooldown, shot_damage, shot_speed } => {
                    numbers.extend([
                        ("preferred_distance", preferred_distance, false),
                        ("shot_cooldown", shot_cooldown, true),
                        ("shot_damage", shot_damage, false),
                        ("shot_speed", shot_speed, true),
                    ]);
                }
                Behavior::Lunge { windup, lunge_speed, lunge_time, knockback } => {
                    numbers.extend([
                        ("windup", windup, false),
                        ("lunge_speed", lunge_speed, true),
                        ("lunge_time", lunge_time, true),
                    ]);
                    if let Some(knockback) = knockback {
                        numbers.push(("knockback", knockback, false));
                    }
                }
                Behavior::Pack {
                    size: (least, most),
                    circle_distance,
                    circle_time,
                    rush_speed,
                    rush_time,
                } => {
                    numbers.extend([
                        ("circle_distance", circle_distance, true),
                        ("circle_time", circle_time, false),
                        ("rush_speed", rush_speed, true),
                        ("rush_time", rush_time, true),
                    ]);
                    if least == 0 || least > most || most > MAX_PACK {
                        return fail(format!(
                            "{:?}: a pack's size must be 1 to {MAX_PACK}, the least first, got ({least}, {most})",
                            spec.kind
                        ));
                    }
                }
            }
            check_numbers(&format!("{:?}", spec.kind), &numbers)?;
        }
        for kind in BossKind::ALL {
            let count = self.dragons.iter().filter(|spec| spec.kind == kind).count();
            if count != 1 {
                return fail(format!("dragons: {kind:?} must appear once, found {count}"));
            }
        }
        for spec in &self.dragons {
            let name = format!("{:?}", spec.kind);
            check_numbers(
                &name,
                &[
                    ("max_health", spec.max_health, true),
                    ("speed", spec.speed, false),
                    ("contact_damage", spec.contact_damage, false),
                    ("armor", spec.armor, false),
                    ("radius", spec.radius, true),
                ],
            )?;
            match spec.pattern {
                BossPattern::Dragon(pattern) => {
                    check_numbers(
                        &name,
                        &[
                            ("orbit_distance", pattern.orbit_distance, false),
                            ("breath_damage", pattern.breath_damage, false),
                            ("breath_spread_degrees", pattern.breath_spread_degrees, false),
                            ("breath_cooldown", pattern.breath_cooldown, true),
                            ("projectile_speed", pattern.projectile_speed, true),
                            ("nova_cooldown", pattern.nova_cooldown, true),
                        ],
                    )?;
                    if pattern.breath_projectiles == 0 {
                        return fail(format!("{name}: breath_projectiles must be at least 1"));
                    }
                    if pattern.nova_projectiles == 0 {
                        return fail(format!("{name}: nova_projectiles must be at least 1"));
                    }
                    if let Some(blizzard) = pattern.blizzard {
                        check_numbers(
                            &name,
                            &[
                                ("blizzard view", blizzard.view, true),
                                ("blizzard sweep_every", blizzard.sweep_every, true),
                                ("blizzard sweep_degrees", blizzard.sweep_degrees, false),
                                ("blizzard sweep_seconds", blizzard.sweep_seconds, true),
                            ],
                        )?;
                        if !(blizzard.below > 0.0 && blizzard.below < 1.0) {
                            return fail(format!(
                                "{name}: blizzard below must be above 0.0 and below 1.0, got {}",
                                blizzard.below
                            ));
                        }
                        if blizzard.sweep_shots == 0 {
                            return fail(format!("{name}: blizzard sweep_shots must be at least 1"));
                        }
                    }
                    if let Some(meteors) = pattern.meteors {
                        check_numbers(
                            &name,
                            &[
                                ("meteors every", meteors.every, true),
                                ("meteors spread", meteors.spread, false),
                                ("meteors warn", meteors.warn, true),
                                ("meteors radius", meteors.radius, true),
                                ("meteors damage", meteors.damage, false),
                                ("meteors enraged_haste", meteors.enraged_haste, true),
                            ],
                        )?;
                        if meteors.count == 0 || meteors.count > MAX_METEORS {
                            return fail(format!("{name}: meteors count must be 1 to {MAX_METEORS}"));
                        }
                    }
                    if let Some(floor) = pattern.lava_floor {
                        check_numbers(
                            &name,
                            &[
                                ("lava_floor every", floor.every, true),
                                ("lava_floor warn", floor.warn, true),
                                ("lava_floor seconds", floor.seconds, true),
                                ("lava_floor island_radius", floor.island_radius, true),
                                ("lava_floor reach", floor.reach, true),
                                ("lava_floor damage", floor.damage, false),
                            ],
                        )?;
                        if !(floor.below > 0.0 && floor.below < 1.0) {
                            return fail(format!(
                                "{name}: lava_floor below must be above 0.0 and below 1.0, got {}",
                                floor.below
                            ));
                        }
                        if floor.islands == 0 || floor.islands > MAX_ISLANDS {
                            return fail(format!("{name}: lava_floor islands must be 1 to {MAX_ISLANDS}"));
                        }
                        if floor.seconds > floor.every {
                            return fail(format!("{name}: lava_floor seconds must be at most every"));
                        }
                        if pattern.blizzard.is_some() {
                            return fail(format!(
                                "{name}: a dragon has one last phase, a blizzard or a lava floor"
                            ));
                        }
                    }
                }
                BossPattern::Brute(pattern) => {
                    check_numbers(
                        &name,
                        &[
                            ("attack_cooldown", pattern.attack_cooldown, true),
                            ("slam_reach", pattern.slam_reach, false),
                            ("charge_reach", pattern.charge_reach, false),
                            ("charge_windup", pattern.charge_windup, false),
                            ("charge_speed", pattern.charge_speed, true),
                            ("charge_distance", pattern.charge_distance, true),
                            ("charge_knockback", pattern.charge_knockback, false),
                            ("slam_windup", pattern.slam_windup, false),
                            ("ring_every", pattern.ring_every, false),
                            ("shard_damage", pattern.shard_damage, false),
                            ("shard_speed", pattern.shard_speed, true),
                            ("enraged_haste", pattern.enraged_haste, true),
                        ],
                    )?;
                    if pattern.ring_shards == 0 || pattern.rings == 0 {
                        return fail(format!("{name}: ring_shards and rings must be at least 1"));
                    }
                    if pattern.enraged_rings < pattern.rings {
                        return fail(format!("{name}: enraged_rings must be at least rings"));
                    }
                    if pattern.charge_reach < pattern.slam_reach {
                        return fail(format!("{name}: charge_reach must be at least slam_reach"));
                    }
                    if let Some(arc) = pattern.shield_arc
                        && !(arc > 0.0 && arc < 180.0)
                    {
                        return fail(format!(
                            "{name}: shield_arc must be above 0 and below 180 degrees, got {arc}"
                        ));
                    }
                    if let Some(pools) = pattern.venom_pools {
                        check_numbers(
                            &name,
                            &[
                                ("venom_pools every", pools.every, true),
                                ("venom_pools radius", pools.radius, true),
                                ("venom_pools seconds", pools.seconds, true),
                                ("venom_pools per_second", pools.venom.per_second, true),
                                ("venom_pools venom seconds", pools.venom.seconds, true),
                            ],
                        )?;
                    }
                    if let Some(calls) = pattern.calls {
                        check_numbers(&name, &[("calls every", calls.every, true)])?;
                        if calls.count == 0 || calls.cap < calls.count {
                            return fail(format!(
                                "{name}: calls count must be at least 1 and cap at least count"
                            ));
                        }
                    }
                    if let Some(cracks) = pattern.lava_cracks {
                        check_numbers(
                            &name,
                            &[
                                ("lava_cracks length", cracks.length, true),
                                ("lava_cracks width", cracks.width, true),
                                ("lava_cracks seconds", cracks.seconds, true),
                                ("lava_cracks damage", cracks.damage, false),
                            ],
                        )?;
                        if cracks.count == 0
                            || cracks.enraged_count < cracks.count
                            || cracks.enraged_count > MAX_CRACKS
                        {
                            return fail(format!(
                                "{name}: lava_cracks count must be at least 1, enraged_count count to {MAX_CRACKS}"
                            ));
                        }
                    }
                }
                BossPattern::Summoner(pattern) => {
                    check_numbers(
                        &name,
                        &[
                            ("keep_away", pattern.keep_away, false),
                            ("raise_cooldown", pattern.raise_cooldown, true),
                            ("raise_windup", pattern.raise_windup, false),
                            ("bolt_spread_degrees", pattern.bolt_spread_degrees, false),
                            ("bolt_cooldown", pattern.bolt_cooldown, true),
                            ("bolt_damage", pattern.bolt_damage, false),
                            ("bolt_speed", pattern.bolt_speed, true),
                            ("enraged_haste", pattern.enraged_haste, true),
                            ("heal_per_latched", pattern.heal_per_latched, false),
                        ],
                    )?;
                    if pattern.raise_count == 0 || pattern.bolts == 0 {
                        return fail(format!("{name}: raise_count and bolts must be at least 1"));
                    }
                    if pattern.enraged_raise_count < pattern.raise_count {
                        return fail(format!("{name}: enraged_raise_count must be at least raise_count"));
                    }
                    if pattern.minion_cap < pattern.enraged_raise_count {
                        return fail(format!("{name}: minion_cap must be at least enraged_raise_count"));
                    }
                    if pattern.heal_per_latched > 0.0 && pattern.feed_cap == 0 {
                        return fail(format!("{name}: feed_cap must be at least 1 when it heals"));
                    }
                    if let Some(view) = pattern.fog_view {
                        check_numbers(&name, &[("fog_view", view, true)])?;
                    }
                    if let Some(portals) = pattern.portals {
                        check_numbers(
                            &name,
                            &[("portals ring", portals.ring, true), ("portals every", portals.every, true)],
                        )?;
                        if portals.count < 2 || portals.count > MAX_PORTALS {
                            return fail(format!("{name}: portals count must be 2 to {MAX_PORTALS}"));
                        }
                    }
                    if let Some(walls) = pattern.ice_walls {
                        check_numbers(
                            &name,
                            &[
                                ("ice_walls every", walls.every, true),
                                ("ice_walls gap", walls.gap, true),
                                ("ice_walls radius", walls.radius, true),
                                ("ice_walls seconds", walls.seconds, true),
                            ],
                        )?;
                        if walls.pillars == 0 {
                            return fail(format!("{name}: ice_walls pillars must be at least 1"));
                        }
                    }
                }
                BossPattern::Hydra(pattern) => {
                    check_numbers(
                        &name,
                        &[
                            ("head_health", pattern.head_health, true),
                            ("head_radius", pattern.head_radius, true),
                            ("bite_damage", pattern.bite_damage, false),
                            ("neck", pattern.neck, false),
                            ("neck_spread_degrees", pattern.neck_spread_degrees, false),
                            ("spit_cooldown", pattern.spit_cooldown, true),
                            ("spit_damage", pattern.spit_damage, false),
                            ("spit_speed", pattern.spit_speed, true),
                            ("regrow_seconds", pattern.regrow_seconds, true),
                            ("stump_health", pattern.stump_health, true),
                            ("enraged_haste", pattern.enraged_haste, true),
                        ],
                    )?;
                    if pattern.heads == 0 || pattern.heads > MAX_HEADS {
                        return fail(format!(
                            "{name}: heads must be 1 to {MAX_HEADS}, got {}",
                            pattern.heads
                        ));
                    }
                    if pattern.neck_spread_degrees >= 360.0 {
                        return fail(format!("{name}: neck_spread_degrees must be below 360"));
                    }
                }
                BossPattern::Sentinel(pattern) => {
                    check_numbers(
                        &name,
                        &[
                            ("sweep_cooldown", pattern.sweep_cooldown, true),
                            ("sweep_windup", pattern.sweep_windup, false),
                            ("beam_reach", pattern.beam_reach, true),
                            ("beam_width", pattern.beam_width, true),
                            ("beam_damage", pattern.beam_damage, false),
                            ("sweep_degrees", pattern.sweep_degrees, false),
                            ("sweep_seconds", pattern.sweep_seconds, true),
                            ("enraged_haste", pattern.enraged_haste, true),
                        ],
                    )?;
                    if pattern.beams == 0 || pattern.beams > MAX_BEAMS {
                        return fail(format!(
                            "{name}: beams must be 1 to {MAX_BEAMS}, got {}",
                            pattern.beams
                        ));
                    }
                    if pattern.enraged_beams < pattern.beams || pattern.enraged_beams > MAX_BEAMS {
                        return fail(format!("{name}: enraged_beams must be beams to {MAX_BEAMS}"));
                    }
                    if pattern.sweep_degrees > 360.0 {
                        return fail(format!("{name}: sweep_degrees must be at most 360"));
                    }
                }
                BossPattern::Burrower(pattern) => {
                    check_numbers(
                        &name,
                        &[
                            ("burrow_speed", pattern.burrow_speed, true),
                            ("max_under", pattern.max_under, true),
                            ("windup", pattern.windup, false),
                            ("arc_distance", pattern.arc_distance, false),
                            ("arc_seconds", pattern.arc_seconds, true),
                            ("surface_seconds", pattern.surface_seconds, false),
                            ("spit_every", pattern.spit_every, true),
                            ("spit_spread_degrees", pattern.spit_spread_degrees, false),
                            ("spit_damage", pattern.spit_damage, false),
                            ("spit_speed", pattern.spit_speed, true),
                            ("enraged_haste", pattern.enraged_haste, true),
                        ],
                    )?;
                    if pattern.spit_shots == 0 {
                        return fail(format!("{name}: spit_shots must be at least 1"));
                    }
                }
            }
            if !(0.0..=1.0).contains(&spec.enrage_below) {
                return fail(format!(
                    "{name}: enrage_below must be between 0.0 and 1.0, got {}",
                    spec.enrage_below
                ));
            }
        }
        Ok(())
    }

    /// `kind`'s stats at `difficulty` (1.0 is the start of a run).
    pub fn monster(&self, kind: MonsterKind, difficulty: f32) -> MonsterSpec {
        let base =
            self.monsters.iter().find(|spec| spec.kind == kind).expect("validated: every monster kind");
        base.at(difficulty, &self.difficulty)
    }

    pub fn dragon(&self, kind: BossKind) -> BossSpec {
        *self.dragons.iter().find(|spec| spec.kind == kind).expect("validated: every dragon kind")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_bestiary_loads() {
        let bestiary = Bestiary::shipped();
        assert_eq!(bestiary.monsters.len(), MonsterKind::ALL.len());
        assert_eq!(bestiary.dragons.len(), BossKind::ALL.len());
    }

    #[test]
    fn difficulty_makes_monsters_tougher() {
        let bestiary = Bestiary::shipped();
        for kind in MonsterKind::ALL {
            let (easy, hard) = (bestiary.monster(kind, 1.0), bestiary.monster(kind, 3.0));
            assert_eq!(easy, *bestiary.monsters.iter().find(|spec| spec.kind == kind).unwrap());
            assert!(hard.max_health > easy.max_health);
            assert!(hard.contact_damage > easy.contact_damage);
            assert!(hard.speed < easy.speed * 1.5, "speed must not explode");
        }
        let Behavior::Skirmish { shot_damage, .. } = bestiary.monster(MonsterKind::Goblin, 2.0).behavior
        else {
            panic!("goblins skirmish");
        };
        assert_eq!(shot_damage, 14.0);
    }

    #[test]
    fn scaled_stats_match_the_formula() {
        // A wyrmling at difficulty 2.0 in the shipped file: health doubles,
        // speed grows by 12 % per point and contact damage by 60 %.
        let wyrmling = Bestiary::shipped().monster(MonsterKind::Wyrmling, 2.0);
        assert_eq!(wyrmling.max_health, 84.0);
        assert_eq!(wyrmling.speed, 30.0 * 1.12);
        assert_eq!(wyrmling.contact_damage, 19.0);
        // Below 1.0 nothing gets weaker than at the start of a run.
        let slime = Bestiary::shipped().monster(MonsterKind::Slime, 0.5);
        assert_eq!((slime.max_health, slime.speed, slime.contact_damage), (18.0, 34.0, 6.0));
    }

    #[test]
    fn dragons_escalate_and_end_with_the_tyrant() {
        let bestiary = Bestiary::shipped();
        let specs: Vec<_> = BossKind::ELDERS.iter().map(|&k| bestiary.dragon(k)).collect();
        assert!(specs.windows(2).all(|w| w[1].max_health > w[0].max_health));
    }

    #[test]
    fn dragons_enrage_when_wounded() {
        let spec = Bestiary::shipped().dragon(BossKind::MossWyrm);
        assert_eq!(spec.phase(1.0), DragonPhase::Stalking);
        assert_eq!(spec.phase(0.1), DragonPhase::Enraged);
    }

    #[test]
    fn a_written_bestiary_reads_back() {
        let bestiary = Bestiary::shipped();
        let text = ron::ser::to_string_pretty(&bestiary, Default::default()).unwrap();
        assert_eq!(Bestiary::from_ron(&text), Ok(bestiary));
    }

    /// Kumsar's monsters (#193): scarabs chase in swarms, mummy archers
    /// skirmish, dune scorpions lunge with a venomous touch, and sand wurms
    /// burrow. Only scarabs swarm, and only scorpions are venomous.
    #[test]
    fn kumsar_monsters_hunt_in_their_own_ways() {
        let bestiary = Bestiary::shipped();
        let spec = |kind| bestiary.monster(kind, 1.0);
        let scarab = spec(MonsterKind::Scarab);
        assert_eq!((scarab.behavior, scarab.group_size()), (Behavior::Chase, Some((8, 12))));
        assert!(
            scarab.radius < spec(MonsterKind::Slime).radius && scarab.speed > spec(MonsterKind::Slime).speed
        );
        assert!(matches!(spec(MonsterKind::MummyArcher).behavior, Behavior::Skirmish { .. }));
        let scorpion = spec(MonsterKind::DuneScorpion);
        assert!(matches!(scorpion.behavior, Behavior::Lunge { knockback: None, .. }));
        assert!(scorpion.venom.is_some_and(|venom| venom.per_second > 0.0 && venom.seconds > 0.0));
        assert!(matches!(spec(MonsterKind::SandWurm).behavior, Behavior::Burrow { .. }));
        for kind in MonsterKind::ALL {
            assert_eq!(spec(kind).swarm.is_some(), kind == MonsterKind::Scarab, "{kind:?}");
            // Sazkara's bog toads and leeches (#194) are venomous too.
            let venomous =
                matches!(kind, MonsterKind::DuneScorpion | MonsterKind::BogToad | MonsterKind::Leech);
            assert_eq!(spec(kind).venom.is_some(), venomous, "{kind:?}");
        }
        // A pack hunter's group is its pack.
        assert_eq!(spec(MonsterKind::SnowWolf).group_size(), Some((3, 5)));
        assert_eq!(spec(MonsterKind::Slime).group_size(), None);
    }

    /// Sazkara's monsters (#194): bog toads skirmish and spit venom,
    /// leeches chase and latch on, drowned knights chase slowly behind a
    /// shield, and wisps blink. Only leeches latch, and only knights bear
    /// shields.
    #[test]
    fn sazkara_monsters_hunt_in_their_own_ways() {
        let bestiary = Bestiary::shipped();
        let spec = |kind| bestiary.monster(kind, 1.0);
        let toad = spec(MonsterKind::BogToad);
        assert!(matches!(toad.behavior, Behavior::Skirmish { .. }) && toad.venom.is_some());
        let leech = spec(MonsterKind::Leech);
        assert_eq!(leech.behavior, Behavior::Chase);
        assert!(leech.latches && leech.venom.is_some_and(|venom| venom.per_second > 0.0));
        let knight = spec(MonsterKind::DrownedKnight);
        assert_eq!(knight.behavior, Behavior::Chase);
        assert!(knight.shield.is_some_and(|shield| shield.arc > 0.0 && shield.turn > 0.0));
        // Only Kulzar's obsidian golem (#195) is slower and better armoured.
        let others = MonsterKind::ALL
            .into_iter()
            .filter(|kind| !matches!(kind, MonsterKind::DrownedKnight | MonsterKind::ObsidianGolem));
        for other in others {
            let other = spec(other);
            assert!(knight.speed < other.speed, "the knight is slower than the {:?}", other.kind);
            assert!(knight.armor >= other.armor, "and armoured like none: {:?}", other.kind);
        }
        let wisp = spec(MonsterKind::Wisp);
        assert!(wisp.flies && matches!(wisp.behavior, Behavior::Blink { .. }));
        for kind in MonsterKind::ALL {
            assert_eq!(spec(kind).latches, kind == MonsterKind::Leech, "{kind:?}");
            assert_eq!(spec(kind).shield.is_some(), kind == MonsterKind::DrownedKnight, "{kind:?}");
        }
    }

    /// Kulzar's monsters (#195): magma slimes chase and split in two when
    /// they die, imps skirmish on the wing and blink away when struck,
    /// obsidian golems lunge, slower and better armoured than any other,
    /// and ash wraiths swoop through anything (they fly). Only the slime
    /// splits and only the imp blinks away.
    #[test]
    fn kulzar_monsters_hunt_in_their_own_ways() {
        let bestiary = Bestiary::shipped();
        let spec = |kind| bestiary.monster(kind, 1.0);
        let slime = spec(MonsterKind::MagmaSlime);
        assert_eq!(slime.behavior, Behavior::Chase);
        let child = slime.split_child().expect("a magma slime splits");
        assert_eq!(slime.splits.map(|split| split.into), Some(2));
        assert!(child.max_health < slime.max_health && child.radius < slime.radius);
        assert_eq!((child.kind, child.xp_reward, child.splits), (MonsterKind::MagmaSlime, 0, None));
        assert_eq!(child.split_child(), None, "a split never splits again");
        let imp = spec(MonsterKind::Imp);
        assert!(imp.flies && matches!(imp.behavior, Behavior::Skirmish { .. }));
        assert!(imp.evades.is_some_and(|evade| evade.distance > 0.0 && evade.fade > 0.0));
        let golem = spec(MonsterKind::ObsidianGolem);
        assert!(matches!(golem.behavior, Behavior::Lunge { .. }));
        for other in MonsterKind::ALL.into_iter().filter(|kind| *kind != MonsterKind::ObsidianGolem) {
            let other = spec(other);
            assert!(golem.speed < other.speed, "the golem is slower than the {:?}", other.kind);
            assert!(golem.armor > other.armor, "and armoured like none: {:?}", other.kind);
        }
        let wraith = spec(MonsterKind::AshWraith);
        assert!(wraith.flies && wraith.behavior == Behavior::Swoop);
        for kind in MonsterKind::ALL {
            assert_eq!(spec(kind).splits.is_some(), kind == MonsterKind::MagmaSlime, "{kind:?}");
            assert_eq!(spec(kind).evades.is_some(), kind == MonsterKind::Imp, "{kind:?}");
        }
    }

    #[test]
    fn malformed_splits_and_evasions_are_refused() {
        let slime = b_index(MonsterKind::MagmaSlime);
        let none = Split { into: 0, size: 0.5, health: 0.5 };
        assert!(refused(|b| b.monsters[slime].splits = Some(none)).contains("break into"));
        let many = Split { into: MAX_SPLIT + 1, size: 0.5, health: 0.5 };
        assert!(refused(|b| b.monsters[slime].splits = Some(many)).contains("break into"));
        let huge = Split { into: 2, size: 1.5, health: 0.5 };
        assert!(refused(|b| b.monsters[slime].splits = Some(huge)).contains("split's size"));
        let dead = Split { into: 2, size: 0.5, health: 0.0 };
        assert!(refused(|b| b.monsters[slime].splits = Some(dead)).contains("split's health"));
        let imp = b_index(MonsterKind::Imp);
        let nowhere = Evade { distance: 0.0, fade: 0.3, rest: 1.0 };
        assert!(refused(|b| b.monsters[imp].evades = Some(nowhere)).contains("evades distance"));
    }

    #[test]
    fn malformed_latches_shields_and_blinks_are_refused() {
        let leech = b_index(MonsterKind::Leech);
        assert!(refused(|b| b.monsters[leech].venom = None).contains("drains by its venom"));
        let knight = b_index(MonsterKind::DrownedKnight);
        let wide = Shield { arc: 180.0, turn: 60.0 };
        assert!(refused(|b| b.monsters[knight].shield = Some(wide)).contains("shield's arc"));
        let stuck = Shield { arc: 70.0, turn: 0.0 };
        assert!(refused(|b| b.monsters[knight].shield = Some(stuck)).contains("shield turn"));
        let wisp = b_index(MonsterKind::Wisp);
        let nowhere =
            Behavior::Blink { rest: 1.0, fade: 0.3, distance: 0.0, strike_speed: 100.0, strike_time: 0.4 };
        assert!(refused(|b| b.monsters[wisp].behavior = nowhere).contains("distance"));
    }

    #[test]
    fn malformed_swarms_venom_and_burrows_are_refused() {
        let scarab = b_index(MonsterKind::Scarab);
        assert!(refused(|b| b.monsters[scarab].swarm = Some((0, 3))).contains("swarm's size"));
        assert!(refused(|b| b.monsters[scarab].swarm = Some((5, 3))).contains("swarm's size"));
        assert!(refused(|b| b.monsters[scarab].swarm = Some((3, MAX_PACK + 1))).contains("swarm's size"));
        let wolf = b_index(MonsterKind::SnowWolf);
        assert!(refused(|b| b.monsters[wolf].swarm = Some((3, 4))).contains("cannot also come in a swarm"));
        let scorpion = b_index(MonsterKind::DuneScorpion);
        let no_venom = Venom { per_second: 0.0, seconds: 4.0 };
        assert!(refused(|b| b.monsters[scorpion].venom = Some(no_venom)).contains("venom per_second"));
        let wurm = b_index(MonsterKind::SandWurm);
        let stalled = Behavior::Burrow { burrow_speed: 0.0, windup: 0.5, surface_time: 2.0 };
        assert!(refused(|b| b.monsters[wurm].behavior = stalled).contains("burrow_speed"));
    }

    /// The dragon pattern of a boss, to edit in a test.
    fn dragon_pattern(spec: &mut BossSpec) -> &mut DragonPattern {
        let BossPattern::Dragon(pattern) = &mut spec.pattern else { panic!("{:?} is no dragon", spec.kind) };
        pattern
    }

    /// The brute pattern of a boss, to edit in a test.
    fn brute_pattern(spec: &mut BossSpec) -> &mut BrutePattern {
        let BossPattern::Brute(pattern) = &mut spec.pattern else { panic!("{:?} is no brute", spec.kind) };
        pattern
    }

    fn b_boss(kind: BossKind) -> usize {
        Bestiary::shipped().dragons.iter().position(|spec| spec.kind == kind).unwrap()
    }

    /// Buzkar's Yeti chieftain (#192) is a brute: tougher than the woods'
    /// first elder, slower on foot, and more rings to a slam once enraged.
    #[test]
    fn the_yeti_chieftain_is_a_brute() {
        let bestiary = Bestiary::shipped();
        let (chieftain, wyrm) =
            (bestiary.dragon(BossKind::YetiChieftain), bestiary.dragon(BossKind::MossWyrm));
        let BossPattern::Brute(brute) = chieftain.pattern else { panic!("the chieftain is a brute") };
        assert!(chieftain.max_health > wyrm.max_health);
        assert!(chieftain.speed < wyrm.speed);
        assert!(brute.enraged_rings > brute.rings);
        assert!(brute.enraged_haste > 1.0);
        assert!(brute.charge_reach > brute.slam_reach);
        assert!(
            BossKind::ELDERS
                .iter()
                .all(|&kind| matches!(bestiary.dragon(kind).pattern, BossPattern::Dragon(_)))
        );
    }

    #[test]
    fn malformed_brutes_are_refused() {
        let yeti = b_boss(BossKind::YetiChieftain);
        assert!(
            refused(|b| brute_pattern(&mut b.dragons[yeti]).ring_shards = 0)
                .starts_with("YetiChieftain: ring_shards")
        );
        assert!(
            refused(|b| brute_pattern(&mut b.dragons[yeti]).enraged_rings = 1)
                .starts_with("YetiChieftain: enraged_rings")
        );
        assert!(
            refused(|b| brute_pattern(&mut b.dragons[yeti]).charge_reach = 10.0)
                .starts_with("YetiChieftain: charge_reach")
        );
        assert_eq!(
            refused(|b| brute_pattern(&mut b.dragons[yeti]).charge_speed = 0.0),
            "YetiChieftain: charge_speed must be above 0, got 0"
        );
        assert!(
            refused(|b| b.dragons.retain(|d| d.kind != BossKind::YetiChieftain))
                .starts_with("dragons: YetiChieftain must appear once")
        );
    }

    /// The summoner pattern of a boss, to edit in a test.
    fn summoner_pattern(spec: &mut BossSpec) -> &mut SummonerPattern {
        let BossPattern::Summoner(pattern) = &mut spec.pattern else {
            panic!("{:?} is no summoner", spec.kind)
        };
        pattern
    }

    /// Sazkara's bosses (#194): the Drowned captain is a brute who charges
    /// behind a shield (the Yeti chieftain has none); the Bog witch and the
    /// Leech mother are summoners, the witch bringing fog and raising toads
    /// and leeches, the mother raising leeches and feeding on them. Each is
    /// tougher than the one before, and the captain tougher than Buzkar's
    /// chieftain.
    #[test]
    fn sazkara_bosses_fight_in_their_own_ways() {
        let bestiary = Bestiary::shipped();
        let [captain, witch, mother] =
            [BossKind::DrownedCaptain, BossKind::BogWitch, BossKind::LeechMother].map(|k| bestiary.dragon(k));
        let BossPattern::Brute(brute) = captain.pattern else { panic!("the captain is a brute") };
        assert!(brute.shield_arc.is_some_and(|arc| arc > 0.0 && arc < 90.0));
        let BossPattern::Brute(yeti) = bestiary.dragon(BossKind::YetiChieftain).pattern else { panic!() };
        assert_eq!(yeti.shield_arc, None);
        let BossPattern::Summoner(hag) = witch.pattern else { panic!("the witch is a summoner") };
        let BossPattern::Summoner(brood) = mother.pattern else { panic!("the mother is a summoner") };
        assert_eq!(hag.raises, [MonsterKind::BogToad, MonsterKind::Leech]);
        assert!(hag.fog_view.is_some() && hag.heal_per_latched == 0.0);
        assert_eq!(brood.raises, [MonsterKind::Leech; 2]);
        assert!(brood.fog_view.is_none() && brood.heal_per_latched > 0.0);
        // She feeds on a few leeches at most, fewer than she may raise.
        assert!(brood.feed_cap >= 1 && brood.feed_cap < brood.raise_count);
        for summoner in [hag, brood] {
            assert!(summoner.enraged_raise_count > summoner.raise_count && summoner.enraged_haste > 1.0);
        }
        // Each boss of the chain is tougher than the one before; the first
        // is kept soft enough to be beaten early (#72).
        assert!(witch.max_health > captain.max_health && mother.max_health > witch.max_health);
    }

    /// Buzkar's later bosses (#192): the Frost shaman is a summoner who
    /// calls in snow wolves and raises ice walls, and is frail once reached;
    /// Buzhan's true form is a dragon stronger than the woods' Frost Drake,
    /// with a blizzard for a last phase, below its enrage.
    #[test]
    fn buzkar_bosses_fight_in_their_own_ways() {
        let bestiary = Bestiary::shipped();
        let [chieftain, shaman, drake, buzhan] =
            [BossKind::YetiChieftain, BossKind::FrostShaman, BossKind::FrostDrake, BossKind::FrostDrakeTrue]
                .map(|k| bestiary.dragon(k));
        let BossPattern::Summoner(summoner) = shaman.pattern else { panic!("the shaman is a summoner") };
        assert_eq!(summoner.raises, [MonsterKind::SnowWolf; 2]);
        assert!(summoner.ice_walls.is_some_and(|walls| walls.pillars > 1 && walls.seconds > 0.0));
        assert!(summoner.fog_view.is_none() && summoner.heal_per_latched == 0.0);
        assert!(shaman.max_health < chieftain.max_health && shaman.armor == 0.0, "frail once reached");
        for kind in [BossKind::BogWitch, BossKind::LeechMother] {
            let BossPattern::Summoner(other) = bestiary.dragon(kind).pattern else { panic!() };
            assert_eq!(other.ice_walls, None, "{kind:?}");
        }
        let (BossPattern::Dragon(home), BossPattern::Dragon(woods)) = (buzhan.pattern, drake.pattern) else {
            panic!("both are dragons")
        };
        assert!(buzhan.max_health > drake.max_health && buzhan.contact_damage > drake.contact_damage);
        assert!(
            home.breath_damage > woods.breath_damage && home.breath_projectiles > woods.breath_projectiles
        );
        let blizzard = home.blizzard.expect("a blizzard phase");
        assert!(blizzard.below < buzhan.enrage_below, "after the enrage");
        assert!(BossKind::ELDERS.iter().all(|&kind| match bestiary.dragon(kind).pattern {
            BossPattern::Dragon(pattern) => pattern.blizzard.is_none(),
            _ => false,
        }));
    }

    #[test]
    fn malformed_blizzards_and_ice_walls_are_refused() {
        fn blizzard(b: &mut Bestiary) -> &mut Blizzard {
            let buzhan = b_boss(BossKind::FrostDrakeTrue);
            dragon_pattern(&mut b.dragons[buzhan]).blizzard.as_mut().unwrap()
        }
        assert!(refused(|b| blizzard(b).below = 1.0).starts_with("FrostDrakeTrue: blizzard below"));
        assert!(refused(|b| blizzard(b).sweep_shots = 0).starts_with("FrostDrakeTrue: blizzard sweep_shots"));
        assert_eq!(
            refused(|b| blizzard(b).view = 0.0),
            "FrostDrakeTrue: blizzard view must be above 0, got 0"
        );
        fn walls(b: &mut Bestiary) -> &mut IceWalls {
            let shaman = b_boss(BossKind::FrostShaman);
            summoner_pattern(&mut b.dragons[shaman]).ice_walls.as_mut().unwrap()
        }
        assert!(refused(|b| walls(b).pillars = 0).starts_with("FrostShaman: ice_walls pillars"));
        assert_eq!(
            refused(|b| walls(b).seconds = -1.0),
            "FrostShaman: ice_walls seconds must be above 0, got -1"
        );
    }

    #[test]
    fn malformed_shields_and_summoners_are_refused() {
        let captain = b_boss(BossKind::DrownedCaptain);
        assert!(
            refused(|b| brute_pattern(&mut b.dragons[captain]).shield_arc = Some(180.0))
                .starts_with("DrownedCaptain: shield_arc")
        );
        let witch = b_boss(BossKind::BogWitch);
        assert!(
            refused(|b| summoner_pattern(&mut b.dragons[witch]).raise_count = 0)
                .starts_with("BogWitch: raise_count and bolts")
        );
        assert!(
            refused(|b| summoner_pattern(&mut b.dragons[witch]).enraged_raise_count = 1)
                .starts_with("BogWitch: enraged_raise_count")
        );
        assert!(
            refused(|b| summoner_pattern(&mut b.dragons[witch]).minion_cap = 2)
                .starts_with("BogWitch: minion_cap")
        );
        assert_eq!(
            refused(|b| summoner_pattern(&mut b.dragons[witch]).fog_view = Some(0.0)),
            "BogWitch: fog_view must be above 0, got 0"
        );
        assert_eq!(
            refused(|b| summoner_pattern(&mut b.dragons[witch]).heal_per_latched = -1.0),
            "BogWitch: heal_per_latched must be 0 or more, got -1"
        );
        let mother = b_boss(BossKind::LeechMother);
        assert_eq!(
            refused(|b| summoner_pattern(&mut b.dragons[mother]).feed_cap = 0),
            "LeechMother: feed_cap must be at least 1 when it heals"
        );
    }

    /// The hydra pattern of a boss, to edit in a test.
    fn hydra_pattern(spec: &mut BossSpec) -> &mut HydraPattern {
        let BossPattern::Hydra(pattern) = &mut spec.pattern else { panic!("{:?} is no hydra", spec.kind) };
        pattern
    }

    /// Sazkara's last boss (#194): Yedra, the Hydra, rises with several
    /// heads, each easier to fell than the whole Leech mother but sturdier
    /// than a drowned knight; a cut head grows back after a few seconds
    /// unless its stump is burned shut, which takes less than a head. Its
    /// heads, stumps and body together are the toughest of Sazkara's
    /// bosses.
    #[test]
    fn the_hydra_rises_with_heads_that_regrow() {
        let bestiary = Bestiary::shipped();
        let hydra = bestiary.dragon(BossKind::Hydra);
        let BossPattern::Hydra(pattern) = hydra.pattern else { panic!("Yedra is a hydra") };
        assert!(pattern.heads >= 3, "{} heads", pattern.heads);
        let knight = bestiary.monster(MonsterKind::DrownedKnight, 1.0);
        assert!(pattern.head_health > knight.max_health);
        assert!(pattern.stump_health < pattern.head_health);
        assert!((2.0..=8.0).contains(&pattern.regrow_seconds), "a few seconds: {}", pattern.regrow_seconds);
        assert!(pattern.enraged_haste > 1.0);
        let mother = bestiary.dragon(BossKind::LeechMother);
        let heads = pattern.heads as f32 * (pattern.head_health + pattern.stump_health);
        assert!(hydra.max_health + heads > mother.max_health);
    }

    #[test]
    fn malformed_hydras_are_refused() {
        let hydra = b_boss(BossKind::Hydra);
        assert_eq!(
            refused(|b| hydra_pattern(&mut b.dragons[hydra]).heads = 0),
            format!("Hydra: heads must be 1 to {MAX_HEADS}, got 0")
        );
        assert_eq!(
            refused(|b| hydra_pattern(&mut b.dragons[hydra]).regrow_seconds = 0.0),
            "Hydra: regrow_seconds must be above 0, got 0"
        );
        assert_eq!(
            refused(|b| hydra_pattern(&mut b.dragons[hydra]).neck_spread_degrees = 360.0),
            "Hydra: neck_spread_degrees must be below 360"
        );
    }

    /// Kumsar's chain (#193): Akratun, the Scorpion queen, is a brute that
    /// leaves pools of venom and calls in dune scorpions; Sinbek, the Tomb
    /// guardian, a slow sentinel that sweeps beams, tougher than she is;
    /// and Sahrak, the Sand serpent, a burrower, the toughest of the three.
    /// No other boss leaves pools or calls anything in.
    #[test]
    fn kumsars_bosses_fight_in_their_own_ways() {
        let bestiary = Bestiary::shipped();
        let [queen, guardian, serpent] =
            [BossKind::ScorpionQueen, BossKind::TombGuardian, BossKind::SandSerpent]
                .map(|k| bestiary.dragon(k));
        let BossPattern::Brute(brute) = queen.pattern else { panic!("the queen is a brute") };
        let pools = brute.venom_pools.expect("the queen leaves venom");
        assert!(pools.venom.per_second > 0.0 && pools.seconds > pools.every);
        let calls = brute.calls.expect("the queen calls scorpions");
        assert_eq!(calls.kind, MonsterKind::DuneScorpion);
        let BossPattern::Sentinel(sentinel) = guardian.pattern else { panic!("the guardian is a sentinel") };
        assert!(guardian.speed < queen.speed, "the guardian plods");
        assert!(sentinel.enraged_beams > sentinel.beams && sentinel.beam_reach > 100.0);
        let BossPattern::Burrower(burrower) = serpent.pattern else { panic!("Sahrak is a burrower") };
        assert!(burrower.surface_seconds > 0.0 && burrower.enraged_haste > 1.0);
        assert!(queen.max_health < guardian.max_health && guardian.max_health < serpent.max_health);
        for kind in BossKind::ALL.into_iter().filter(|&kind| kind != BossKind::ScorpionQueen) {
            if let BossPattern::Brute(other) = bestiary.dragon(kind).pattern {
                assert!(other.venom_pools.is_none() && other.calls.is_none(), "{kind:?}");
            }
        }
    }

    /// A brute written before pools and calls existed reads as one without.
    #[test]
    fn a_brute_without_pools_or_calls_still_reads() {
        let bestiary = Bestiary::shipped();
        let BossPattern::Brute(yeti) = bestiary.dragon(BossKind::YetiChieftain).pattern else { panic!() };
        let text = ron::ser::to_string(&yeti).unwrap();
        assert!(!text.contains("venom_pools") && !text.contains("calls"), "{text}");
        assert_eq!(ron::from_str::<BrutePattern>(&text), Ok(yeti));
    }

    fn sentinel_pattern(spec: &mut BossSpec) -> &mut SentinelPattern {
        let BossPattern::Sentinel(pattern) = &mut spec.pattern else {
            panic!("{:?} is no sentinel", spec.kind)
        };
        pattern
    }

    fn burrower_pattern(spec: &mut BossSpec) -> &mut BurrowerPattern {
        let BossPattern::Burrower(pattern) = &mut spec.pattern else {
            panic!("{:?} is no burrower", spec.kind)
        };
        pattern
    }

    #[test]
    fn malformed_kumsar_bosses_are_refused() {
        let queen = b_boss(BossKind::ScorpionQueen);
        assert!(
            refused(|b| brute_pattern(&mut b.dragons[queen]).calls.as_mut().unwrap().count = 0)
                .starts_with("ScorpionQueen: calls count")
        );
        assert_eq!(
            refused(|b| brute_pattern(&mut b.dragons[queen]).venom_pools.as_mut().unwrap().radius = 0.0),
            "ScorpionQueen: venom_pools radius must be above 0, got 0"
        );
        let guardian = b_boss(BossKind::TombGuardian);
        assert_eq!(
            refused(|b| sentinel_pattern(&mut b.dragons[guardian]).beams = 0),
            format!("TombGuardian: beams must be 1 to {MAX_BEAMS}, got 0")
        );
        assert!(
            refused(|b| sentinel_pattern(&mut b.dragons[guardian]).enraged_beams = 1)
                .starts_with("TombGuardian: enraged_beams")
        );
        assert_eq!(
            refused(|b| sentinel_pattern(&mut b.dragons[guardian]).sweep_seconds = 0.0),
            "TombGuardian: sweep_seconds must be above 0, got 0"
        );
        let serpent = b_boss(BossKind::SandSerpent);
        assert_eq!(
            refused(|b| burrower_pattern(&mut b.dragons[serpent]).spit_shots = 0),
            "SandSerpent: spit_shots must be at least 1"
        );
        assert_eq!(
            refused(|b| burrower_pattern(&mut b.dragons[serpent]).max_under = 0.0),
            "SandSerpent: max_under must be above 0, got 0"
        );
    }

    /// Kulzar's bosses (#195): the colossus' slams crack the ground, the
    /// Imp lord steps between portals and raises imps, the wraith queen
    /// sweeps gales of ash, and Kulhan's true form calls down meteors and
    /// fights his last phase on a floor of lava. No other boss does any of
    /// it.
    #[test]
    fn kulzars_bosses_fight_in_their_own_ways() {
        let bestiary = Bestiary::shipped();
        let [colossus, lord, queen, ash] =
            [BossKind::ObsidianColossus, BossKind::ImpLord, BossKind::WraithQueen, BossKind::AshenTyrantTrue]
                .map(|k| bestiary.dragon(k));
        let BossPattern::Brute(brute) = colossus.pattern else { panic!("the colossus is a brute") };
        let cracks = brute.lava_cracks.expect("its slams crack the ground");
        assert!(cracks.enraged_count > cracks.count && cracks.length > brute.slam_reach);
        let BossPattern::Summoner(summoner) = lord.pattern else { panic!("the Imp lord is a summoner") };
        assert_eq!(summoner.raises, [MonsterKind::Imp, MonsterKind::Imp]);
        let portals = summoner.portals.expect("he steps between portals");
        assert!(portals.count >= 3 && portals.ring > 0.0);
        let BossPattern::Sentinel(sentinel) = queen.pattern else { panic!("the queen is a sentinel") };
        assert_eq!(sentinel.beam, Beam::Ash);
        let BossPattern::Dragon(dragon) = ash.pattern else { panic!("the Ash Lord is a dragon") };
        let meteors = dragon.meteors.expect("he calls down meteors");
        assert!(meteors.warn > 0.5, "a meteor is marked well before it lands");
        let floor = dragon.lava_floor.expect("his last phase is a floor of lava");
        assert!(floor.below < ash.enrage_below && floor.warn > 1.0 && floor.island_radius > 10.0);
        assert_eq!(dragon.last_phase_below(), Some(floor.below));
        let elder = bestiary.dragon(BossKind::AshenTyrant);
        assert!(ash.max_health > elder.max_health, "stronger at home");
        for kind in BossKind::ALL {
            let others = match bestiary.dragon(kind).pattern {
                BossPattern::Brute(other) => {
                    other.lava_cracks.is_some() && kind != BossKind::ObsidianColossus
                }
                BossPattern::Summoner(other) => other.portals.is_some() && kind != BossKind::ImpLord,
                BossPattern::Sentinel(other) => (other.beam == Beam::Ash) != (kind == BossKind::WraithQueen),
                BossPattern::Dragon(other) => {
                    (other.meteors.is_some() || other.lava_floor.is_some())
                        && kind != BossKind::AshenTyrantTrue
                }
                _ => false,
            };
            assert!(!others, "{kind:?}");
        }
    }

    #[test]
    fn malformed_kulzar_bosses_are_refused() {
        let colossus = b_boss(BossKind::ObsidianColossus);
        assert!(
            refused(|b| brute_pattern(&mut b.dragons[colossus])
                .lava_cracks
                .as_mut()
                .unwrap()
                .enraged_count = 1)
            .starts_with("ObsidianColossus: lava_cracks count")
        );
        let lord = b_boss(BossKind::ImpLord);
        assert_eq!(
            refused(|b| summoner_pattern(&mut b.dragons[lord]).portals.as_mut().unwrap().count = 1),
            format!("ImpLord: portals count must be 2 to {MAX_PORTALS}")
        );
        let ash = b_boss(BossKind::AshenTyrantTrue);
        assert_eq!(
            refused(|b| dragon_pattern(&mut b.dragons[ash]).meteors.as_mut().unwrap().warn = 0.0),
            "AshenTyrantTrue: meteors warn must be above 0, got 0"
        );
        assert!(
            refused(|b| dragon_pattern(&mut b.dragons[ash]).lava_floor.as_mut().unwrap().below = 1.0)
                .starts_with("AshenTyrantTrue: lava_floor below")
        );
        assert_eq!(
            refused(|b| dragon_pattern(&mut b.dragons[ash]).lava_floor.as_mut().unwrap().seconds = 99.0),
            "AshenTyrantTrue: lava_floor seconds must be at most every"
        );
        // A sentinel written before beams had a look reads as light.
        let BossPattern::Sentinel(guardian) = Bestiary::shipped().dragon(BossKind::TombGuardian).pattern
        else {
            panic!()
        };
        let text = ron::ser::to_string(&guardian).unwrap().replace(",beam:Light", "");
        assert!(!text.contains("beam:"), "{text}");
        assert_eq!(ron::from_str::<SentinelPattern>(&text), Ok(guardian));
    }

    fn refused(edit: impl FnOnce(&mut Bestiary)) -> String {
        let mut bestiary = Bestiary::shipped();
        edit(&mut bestiary);
        let text = ron::ser::to_string(&bestiary).unwrap();
        Bestiary::from_ron(&text).expect_err("should be refused").0
    }

    #[test]
    fn malformed_files_are_refused_with_a_clear_error() {
        let error = Bestiary::from_ron("(difficulty: (speed: 0.1), monsters: [], dragons: [])").unwrap_err();
        assert!(error.0.contains("contact_damage"), "{error}");
        assert!(Bestiary::from_ron("not ron at all").is_err());

        assert_eq!(refused(|b| b.monsters[0].max_health = -5.0), "Slime: max_health must be above 0, got -5");
        assert_eq!(
            refused(|b| b.monsters.retain(|m| m.kind != MonsterKind::Bat)),
            "monsters: Bat must appear once, found 0"
        );
        assert_eq!(
            refused(|b| {
                let copy = b.dragons[0];
                b.dragons.push(copy);
            }),
            "dragons: MossWyrm must appear once, found 2"
        );
        assert!(refused(|b| b.dragons[1].enrage_below = 1.5).starts_with("FrostDrake: enrage_below"));
        assert!(
            refused(|b| dragon_pattern(&mut b.dragons[2]).breath_projectiles = 0)
                .starts_with("AshenTyrant: breath_projectiles")
        );
        assert!(
            refused(|b| dragon_pattern(&mut b.dragons[0]).nova_projectiles = 0)
                .starts_with("MossWyrm: nova_projectiles")
        );
        assert!(refused(|b| b.difficulty.speed = -0.1).starts_with("difficulty: speed"));
        assert_eq!(
            refused(|b| b.difficulty.contact_damage = f32::INFINITY),
            "difficulty: contact_damage must be 0 or more, got inf"
        );
        let typo = SHIPPED_BESTIARY.replacen("max_health: 18.0", "max_heath: 18.0", 1);
        assert!(Bestiary::from_ron(&typo).unwrap_err().0.contains("max_heath"));
        let goblin = b_index(MonsterKind::Goblin);
        assert_eq!(
            refused(|b| b.monsters[goblin].behavior = Behavior::Skirmish {
                preferred_distance: 72.0,
                shot_cooldown: 0.0,
                shot_damage: 7.0,
                shot_speed: 95.0
            }),
            "Goblin: shot_cooldown must be above 0, got 0"
        );
    }

    fn b_index(kind: MonsterKind) -> usize {
        Bestiary::shipped().monsters.iter().position(|spec| spec.kind == kind).unwrap()
    }
}
