//! The bosses: their kinds, specs and fighting patterns.

use serde::{Deserialize, Serialize};

#[cfg(doc)]
use super::Bestiary;
use super::{MonsterKind, Venom};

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
    /// Who this is, whatever form they come in: an elder's true form is the
    /// same elder.
    pub fn elder(self) -> BossKind {
        match self {
            BossKind::FrostDrakeTrue => BossKind::FrostDrake,
            BossKind::AshenTyrantTrue => BossKind::AshenTyrant,
            other => other,
        }
    }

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
    /// This boss with `health` times its health (a hydra's heads and stumps
    /// too) and every blow of it `damage` times as hard.
    #[must_use]
    pub fn grown(mut self, health: f32, damage: f32) -> Self {
        self.max_health *= health;
        self.contact_damage *= damage;
        match &mut self.pattern {
            BossPattern::Dragon(pattern) => {
                pattern.breath_damage *= damage;
                pattern.meteors.iter_mut().for_each(|meteors| meteors.damage *= damage);
                pattern.lava_floor.iter_mut().for_each(|floor| floor.damage *= damage);
            }
            BossPattern::Brute(pattern) => {
                pattern.shard_damage *= damage;
                pattern.lava_cracks.iter_mut().for_each(|cracks| cracks.damage *= damage);
            }
            BossPattern::Summoner(pattern) => pattern.bolt_damage *= damage,
            BossPattern::Hydra(pattern) => {
                pattern.head_health *= health;
                pattern.stump_health *= health;
                pattern.bite_damage *= damage;
                pattern.spit_damage *= damage;
            }
            BossPattern::Sentinel(pattern) => pattern.beam_damage *= damage,
            BossPattern::Burrower(pattern) => pattern.spit_damage *= damage,
        }
        self
    }

    pub fn phase(&self, health_fraction: f32) -> DragonPhase {
        if health_fraction < self.enrage_below { DragonPhase::Enraged } else { DragonPhase::Stalking }
    }
}
