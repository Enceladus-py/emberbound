//! Encounter context: the director that paces a run.
//!
//! The director decides *what* should enter the valley and *when*. Where a
//! monster appears on screen is a presentation concern left to the adapter.

use serde::{Deserialize, Serialize};

use crate::bestiary::{Bestiary, BossKind, MonsterKind};
use crate::math;
use crate::ports::RandomSource;
use crate::realm::{RealmSpec, Realms};
use crate::tuning::{TuningError, check_numbers};

/// Mixed into the run's seed for the dice that put the bosses in order (#605).
pub const BOSS_ORDER_SALT: u64 = 0xB055_0E5A_1170_0605;
/// The same for how much sooner or later each step comes (#708).
pub const LURE_SALT: u64 = 0xB055_10AE_5EC0_0708;

/// Something the director wants spawned.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpawnOrder {
    Monster {
        kind: MonsterKind,
        difficulty: f32,
    },
    /// `count` monsters of a pack hunter's kind (or a swarm's), to arrive
    /// together.
    Pack {
        kind: MonsterKind,
        count: u32,
        difficulty: f32,
    },
    Dragon(BossKind),
}

/// How the director paces a run, as read from `assets/data/director.ron`.
/// "Seconds" are seconds of the run; `per_dragon` is per dragon slain.
/// Which monsters come and which bosses are fought, in which order, belong
/// to the run's realm ([`RealmSpec::stages`] and [`RealmSpec::bosses`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pacing {
    /// Seconds before the first wave.
    pub first_wave_after: f32,
    /// Most spawn waves a single tick may fire. A long frame hitch or a
    /// resume after a pause fires the waves that were due, up to this many;
    /// any backlog beyond it is dropped so the valley isn't flooded.
    pub max_waves_per_tick: u32,
    pub difficulty: DifficultyCurve,
    /// How foes keep up with a hero grown very strong (left out: they do not).
    #[serde(default)]
    pub rivals: Rivals,
    pub monster_cap: MonsterCap,
    pub spawn_interval: SpawnInterval,
    pub packs: Packs,
    /// Where monsters enter play round the hero (left out, the shipped
    /// numbers).
    #[serde(default)]
    pub spawning: Spawning,
    /// How the horde eases off while the hero is badly hurt (left out: it
    /// never does).
    #[serde(default)]
    pub breather: Breather,
    /// What each Ember Trial adds to a run (left out: the shipped numbers).
    #[serde(default)]
    pub trials: Trials,
    /// The elite that remembers the hero (#559; left out: the shipped
    /// numbers).
    #[serde(default)]
    pub grudge: crate::grudge::GrudgeRules,
    /// The stone of the hero who fell last, and their shade (#627; left out:
    /// the shipped numbers).
    #[serde(default)]
    pub shade: crate::shade::ShadeRules,
    /// The wild herd (#633; left out: the shipped numbers).
    #[serde(default)]
    pub herd: crate::herd::HerdRules,
    /// Who comes once a realm is cleared (left out: the shipped numbers).
    #[serde(default)]
    pub gate: GateRules,
    /// When one kind floods in on its own between bosses (#602; left out:
    /// never).
    #[serde(default)]
    pub tides: Option<TideRules>,
    /// How bosses grow as the run goes on (left out: they never do).
    #[serde(default)]
    pub bosses: BossGrowth,
    /// The most seconds a step of the chain comes sooner or later than its
    /// realm says, drawn for each run (#708; left out: none).
    #[serde(default)]
    pub lure_spread: f32,
}

/// How much tougher bosses are the later they come (#596): `health`
/// times their listed health, for each minute of the run
/// `health_per_minute` of it more, and
/// `damage_per_minute` of their listed damage. After the clear each point the
/// gate adds to the difficulty counts as a minute too.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossGrowth {
    pub health: f32,
    pub health_per_minute: f32,
    pub damage_per_minute: f32,
}

impl Default for BossGrowth {
    fn default() -> Self {
        Self { health: 1.0, health_per_minute: 0.0, damage_per_minute: 0.0 }
    }
}

/// Foes keep up with a hero who has grown beyond what a run usually has by
/// then. The hero's strength ([`crate::strength`]) is measured against what
/// they began the run with; `per_minute` is how much of that a run usually
/// adds each minute. How many times stronger than usual they are (at least 1,
/// at most `most`), raised to `boss_health`, `boss_damage` and `foes`,
/// multiplies a boss's health and damage as it comes, and the lesser
/// monsters' difficulty. Powers below 1 leave a strong hero ahead, only not
/// by so much; a hero at or below the usual meets the plain numbers.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rivals {
    pub per_minute: f32,
    pub boss_health: f32,
    pub boss_damage: f32,
    pub foes: f32,
    pub most: f32,
}

impl Default for Rivals {
    /// Foes take no notice of how strong the hero is.
    fn default() -> Self {
        Self { per_minute: 0.0, boss_health: 0.0, boss_damage: 0.0, foes: 0.0, most: 1.0 }
    }
}

/// A tide (#602): `after` seconds into a lure, and every `every` seconds of
/// it from then on, one kind the realm sends at that time floods in on its
/// own for `seconds`. Waves come `interval` times as far apart meanwhile, and
/// `extra` more lesser monsters may stand at once. None rises while the hero
/// is badly hurt ([`Breather`]), and a boss ends the one that runs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TideRules {
    pub after: f32,
    pub every: f32,
    pub seconds: f32,
    pub interval: f32,
    pub extra: u32,
}

/// The tide that runs now.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tide {
    kind: MonsterKind,
    left: f32,
}

/// The broken gate of a cleared realm (#553): every `kills_to_lure` kills
/// it lets bosses of any realm in, `alone` times one and from then on two
/// together, each drawn from the `choose_from` weakest not met yet, and
/// not before `seconds` have passed. Out here it gets ever harder (#596): `m`
/// minutes after the clear the difficulty has grown by `per_minute * m +
/// per_minute_squared * m * m` on top of the run's own.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GateRules {
    pub kills_to_lure: u32,
    pub alone: u32,
    pub choose_from: u32,
    pub seconds: f32,
    pub per_minute: f32,
    pub per_minute_squared: f32,
}

impl Default for GateRules {
    fn default() -> Self {
        Self {
            kills_to_lure: 60,
            alone: 4,
            choose_from: 4,
            seconds: 60.0,
            per_minute: 0.5,
            per_minute_squared: 0.1,
        }
    }
}

/// Ember Trials: harder runs of a realm already cleared, one step at a
/// time, for players who want more. Each trial adds `difficulty` to the
/// bestiary's difficulty and `monster_cap` lesser monsters to the cap,
/// gives every boss `boss_health` more of its health, and pays
/// `gold_percent` more gold. There are `most` trials.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Trials {
    pub most: u32,
    pub difficulty: f32,
    pub monster_cap: f32,
    pub boss_health: f32,
    pub gold_percent: u64,
}

impl Default for Trials {
    fn default() -> Self {
        Self { most: 10, difficulty: 0.3, monster_cap: 2.0, boss_health: 0.2, gold_percent: 20 }
    }
}

impl Trials {
    /// How much more health every boss has at `trial`: 1.0 at none.
    pub fn boss_health_at(&self, trial: u32) -> f32 {
        1.0 + self.boss_health * trial as f32
    }

    /// The same in percent on top, for the screens.
    pub fn boss_health_percent_at(&self, trial: u32) -> u32 {
        ((self.boss_health_at(trial) - 1.0) * 100.0).round() as u32
    }

    /// How much more gold `trial` pays, in percent.
    pub fn gold_percent_at(&self, trial: u32) -> u64 {
        self.gold_percent.saturating_mul(u64::from(trial))
    }
}

/// A breather for a hero in trouble, to keep a run in flow rather than
/// snowballing to a loss: while the hero's health is below `below` (a share
/// of their most), fewer lesser monsters are let in (the cap times `cap`)
/// and waves come further apart (the interval times `interval`). Those
/// already in play stay. Bosses are untouched.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Breather {
    pub below: f32,
    pub cap: f32,
    pub interval: f32,
}

impl Default for Breather {
    /// No breather: the horde never eases off.
    fn default() -> Self {
        Self { below: 0.0, cap: 1.0, interval: 1.0 }
    }
}

/// The difficulty fed into the bestiary: `1.0 + per_dragon * slain +
/// seconds / plus_one_every`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyCurve {
    pub per_dragon: f32,
    /// Seconds for difficulty to grow by 1.0.
    pub plus_one_every: f32,
}

/// Most lesser monsters alive at once.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonsterCap {
    pub base: f32,
    pub per_dragon: f32,
    /// Seconds for the cap to grow by one.
    pub plus_one_every: f32,
    pub max: u32,
    /// The cap while a dragon is out: `base + per_dragon * slain`.
    pub during_dragon: DragonCap,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DragonCap {
    pub base: u32,
    pub per_dragon: u32,
}

/// Seconds between waves: `base - per_dragon * slain - seconds /
/// minus_one_every`, at least `min`, times `during_dragon` while a dragon
/// is out.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpawnInterval {
    pub base: f32,
    pub per_dragon: f32,
    /// Seconds for the interval to shrink by one second.
    pub minus_one_every: f32,
    pub min: f32,
    pub during_dragon: f32,
}

/// Occasionally a small pack arrives together instead of one monster.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Packs {
    pub chance: f32,
    pub size: u32,
}

/// Where monsters enter play: on a `ring` (nearest, farthest) round the
/// hero, just outside the view; a horde (`SpawnHorde`) from `horde_from`
/// out to the ring's far edge, at difficulty `horde_difficulty` (a late-run
/// spec). A pack's others arrive `pack_spread` (nearest, farthest) from
/// its first, a split's pieces `split_spread` from where it fell, and a
/// Splitting elite's (the Elite objective) `elite_split_spread`. A
/// creature farther than `leash` from the hero is moved back to the ring.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Spawning {
    pub ring: (f32, f32),
    pub horde_from: f32,
    pub horde_difficulty: f32,
    pub pack_spread: (f32, f32),
    pub split_spread: (f32, f32),
    pub elite_split_spread: (f32, f32),
    pub leash: f32,
}

impl Default for Spawning {
    fn default() -> Self {
        Self {
            ring: (235.0, 280.0),
            horde_from: 60.0,
            horde_difficulty: 3.0,
            pack_spread: (8.0, 22.0),
            split_spread: (3.0, 10.0),
            elite_split_spread: (6.0, 24.0),
            leash: 420.0,
        }
    }
}

impl Spawning {
    fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        for (field, (near, far), positive) in [
            ("ring", self.ring, true),
            ("pack_spread", self.pack_spread, false),
            ("split_spread", self.split_spread, false),
            ("elite_split_spread", self.elite_split_spread, false),
        ] {
            check_numbers("spawning", &[(field, near, positive), (field, far, positive)])?;
            if near > far {
                return fail(format!("spawning: {field} must be (nearest, farthest), got ({near}, {far})"));
            }
        }
        check_numbers(
            "spawning",
            &[
                ("horde_from", self.horde_from, false),
                ("horde_difficulty", self.horde_difficulty, true),
                ("leash", self.leash, true),
            ],
        )?;
        let far = self.ring.1;
        if self.horde_from > far {
            return fail(format!(
                "spawning: horde_from must be at most the ring's farthest, got {} and {far}",
                self.horde_from
            ));
        }
        if self.leash <= far {
            return fail(format!(
                "spawning: leash must be beyond the ring's farthest, got {} and {far}",
                self.leash
            ));
        }
        Ok(())
    }
}

/// One step of a realm's chain: a boss, any others that come with it (Kulzar's
/// rematch of the elders brings three at once), and the kills (since the
/// previous step's bosses fell) that lure them out, though never before
/// `seconds` have passed since then (#596). The step is over when every boss
/// of it has fallen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossStep {
    pub boss: BossKind,
    /// The bosses that come with it, fought at the same time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub with: Vec<BossKind>,
    pub kills_to_lure: u32,
    #[serde(default)]
    pub seconds: f32,
}

impl BossStep {
    /// A step of one boss.
    pub fn alone(boss: BossKind, kills_to_lure: u32) -> Self {
        Self { boss, with: Vec::new(), kills_to_lure, seconds: 0.0 }
    }

    /// Every boss of the step: the one that leads it, then the ones with it.
    pub fn bosses(&self) -> impl Iterator<Item = BossKind> + '_ {
        std::iter::once(self.boss).chain(self.with.iter().copied())
    }

    /// How many bosses the step brings.
    pub fn len(&self) -> u32 {
        1 + self.with.len() as u32
    }

    /// Always false: a step brings at least the boss that leads it.
    pub fn is_empty(&self) -> bool {
        false
    }
}

/// The monster mix from `dragons_slain` dragons and `after_seconds` on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub dragons_slain: u32,
    pub after_seconds: f32,
    /// (kind, relative weight) pairs.
    pub monsters: Vec<(MonsterKind, f32)>,
}

/// The shipped director file, embedded in every build.
pub const SHIPPED_PACING: &str = include_str!("../../../assets/data/director.ron");

impl Default for Pacing {
    fn default() -> Self {
        Self::shipped()
    }
}

impl Pacing {
    /// The pacing every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_PACING).unwrap_or_else(|error| panic!("assets/data/director.ron: {error}"))
    }

    /// Reads and validates a director file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let pacing: Pacing = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        pacing.validate()?;
        Ok(pacing)
    }

    /// Checks no number is out of range and the stages cover the whole run.
    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        check_numbers(
            "director",
            &[("first_wave_after", self.first_wave_after, false), ("lure_spread", self.lure_spread, false)],
        )?;
        if self.gate.kills_to_lure == 0 || self.gate.choose_from == 0 {
            return fail("gate: kills_to_lure and choose_from must be at least 1".into());
        }
        check_numbers(
            "gate",
            &[
                ("seconds", self.gate.seconds, false),
                ("per_minute", self.gate.per_minute, false),
                ("per_minute_squared", self.gate.per_minute_squared, false),
            ],
        )?;
        check_numbers(
            "bosses",
            &[
                ("health", self.bosses.health, true),
                ("health_per_minute", self.bosses.health_per_minute, false),
                ("damage_per_minute", self.bosses.damage_per_minute, false),
            ],
        )?;
        let Rivals { per_minute, boss_health, boss_damage, foes, most } = self.rivals;
        check_numbers(
            "rivals",
            &[
                ("per_minute", per_minute, false),
                ("boss_health", boss_health, false),
                ("boss_damage", boss_damage, false),
                ("foes", foes, false),
                ("most", most, true),
            ],
        )?;
        if most < 1.0 {
            return fail(format!("rivals: most must be at least 1, got {most}"));
        }
        if let Some(tides) = self.tides {
            check_numbers(
                "tides",
                &[
                    ("after", tides.after, false),
                    ("every", tides.every, true),
                    ("seconds", tides.seconds, true),
                    ("interval", tides.interval, true),
                ],
            )?;
            if tides.seconds >= tides.every {
                return fail(format!(
                    "tides: seconds must be less than every, got {} and {}",
                    tides.seconds, tides.every
                ));
            }
        }
        if self.max_waves_per_tick == 0 {
            return fail("max_waves_per_tick must be at least 1".into());
        }
        let DifficultyCurve { per_dragon, plus_one_every } = self.difficulty;
        check_numbers(
            "difficulty",
            &[("per_dragon", per_dragon, false), ("plus_one_every", plus_one_every, true)],
        )?;
        let MonsterCap { base, per_dragon, plus_one_every, max, during_dragon } = self.monster_cap;
        check_numbers(
            "monster_cap",
            &[
                ("base", base, true),
                ("per_dragon", per_dragon, false),
                ("plus_one_every", plus_one_every, true),
            ],
        )?;
        if max == 0 || during_dragon.base == 0 {
            return fail("monster_cap: max and during_dragon.base must be at least 1".into());
        }
        let SpawnInterval { base, per_dragon, minus_one_every, min, during_dragon } = self.spawn_interval;
        check_numbers(
            "spawn_interval",
            &[
                ("base", base, true),
                ("per_dragon", per_dragon, false),
                ("minus_one_every", minus_one_every, true),
                ("min", min, true),
                ("during_dragon", during_dragon, true),
            ],
        )?;
        if !(0.0..=1.0).contains(&self.packs.chance) || self.packs.size == 0 {
            return fail("packs: chance must be between 0.0 and 1.0 and size at least 1".into());
        }
        self.spawning.validate()?;
        self.grudge.validate()?;
        self.shade.validate()?;
        self.herd.validate()?;
        let Trials { most, difficulty, monster_cap, boss_health, gold_percent: _ } = self.trials;
        check_numbers(
            "trials",
            &[
                ("difficulty", difficulty, false),
                ("monster_cap", monster_cap, false),
                ("boss_health", boss_health, false),
            ],
        )?;
        if most == 0 {
            return fail("trials: most must be at least 1".into());
        }
        let Breather { below, cap, interval } = self.breather;
        if !(0.0..=1.0).contains(&below)
            || !(0.0..=1.0).contains(&cap)
            || !(interval.is_finite() && interval >= 1.0)
        {
            return fail(format!(
                "breather: below and cap must be between 0.0 and 1.0 and interval at least 1.0, got {below}, {cap}, {interval}"
            ));
        }
        Ok(())
    }
}

/// A cap of `most` eased by `ease` (1.0: as it is), never below one.
fn eased(most: usize, ease: f32) -> usize {
    if ease >= 1.0 { most } else { ((most as f32 * ease) as usize).max(1) }
}

/// Checks a realm's monster mix: it starts at the start of the run, stages
/// come in order of dragons slain, then seconds, and every stage lists each
/// monster once, with a positive weight. Errors start with `name`.
pub fn validate_stages(name: &str, stages: &[Stage]) -> Result<(), TuningError> {
    let fail = |message: String| Err(TuningError(message));
    match stages.first() {
        Some(first) if first.dragons_slain == 0 && first.after_seconds == 0.0 => {}
        _ => {
            return fail(format!(
                "{name}: the first stage must start at dragons_slain: 0, after_seconds: 0.0"
            ));
        }
    }
    for (index, stage) in stages.iter().enumerate() {
        let name = format!("{name}[{index}]");
        check_numbers(&name, &[("after_seconds", stage.after_seconds, false)])?;
        if let Some(previous) = index.checked_sub(1).map(|i| &stages[i])
            && (stage.dragons_slain, stage.after_seconds) <= (previous.dragons_slain, previous.after_seconds)
        {
            return fail(format!("{name}: stages must be in order of dragons_slain, then after_seconds"));
        }
        if stage.monsters.is_empty() {
            return fail(format!("{name}: needs at least one monster"));
        }
        for (position, (kind, _)) in stage.monsters.iter().enumerate() {
            if stage.monsters[..position].iter().any(|(earlier, _)| earlier == kind) {
                return fail(format!("{name}: {kind:?} is listed twice"));
            }
        }
        for (kind, weight) in &stage.monsters {
            check_numbers(&name, &[(&format!("{kind:?} weight"), *weight, true)])?;
        }
    }
    Ok(())
}

/// The monster mix after `dragons_slain` dragons and `seconds` of the run:
/// the last stage reached.
pub(crate) fn stage_of(stages: &[Stage], dragons_slain: u32, seconds: f32) -> &Stage {
    stages
        .iter()
        .rfind(|stage| stage.dragons_slain <= dragons_slain && stage.after_seconds <= seconds)
        .expect("validated: the first stage starts at 0")
}

/// One kind of `table` (never empty), as likely as its weight.
fn pick(table: &[(MonsterKind, f32)], rng: &mut dyn RandomSource) -> MonsterKind {
    let total: f32 = table.iter().map(|(_, w)| w).sum();
    let mut roll = rng.range(0.0, total);
    for (kind, weight) in table {
        if roll < *weight {
            return *kind;
        }
        roll -= weight;
    }
    table[table.len() - 1].0
}

/// Every kind of `bestiary` that arrives in a group (a pack hunter, a
/// swarm) and the size of its groups.
fn pack_sizes(bestiary: &Bestiary) -> Vec<(MonsterKind, (u32, u32))> {
    bestiary.monsters.iter().filter_map(|spec| Some((spec.kind, spec.group_size()?))).collect()
}

/// The realm's gate, broken once its chain has fallen (#553): who may still
/// come through, who comes next and who is here.
#[derive(Debug, Clone, PartialEq)]
struct Gate {
    /// The realm's own encore bosses (#359): they come first, in turn.
    hosts: Vec<BossKind>,
    /// Those not met yet this time round, the weakest first.
    waiting: Vec<BossKind>,
    /// Every boss, the weakest first: who waits once all were met.
    all: Vec<BossKind>,
    next: Vec<BossKind>,
    here: Vec<BossKind>,
    /// Times bosses were drawn, and the pairs that came.
    draws: u32,
    pairs: Vec<[BossKind; 2]>,
}

impl Gate {
    fn new(realm: &RealmSpec, bestiary: &Bestiary) -> Self {
        let mut all = BossKind::ALL.to_vec();
        let health = |kind: &BossKind| bestiary.dragon(*kind).max_health;
        all.sort_by(|a, b| health(a).total_cmp(&health(b)));
        // The chain was only just fought, and the hosts come on their own.
        let known: Vec<BossKind> =
            realm.bosses.iter().flat_map(BossStep::bosses).chain(realm.encore.iter().copied()).collect();
        let waiting = all.iter().copied().filter(|kind| !known.contains(kind)).collect();
        Self {
            hosts: realm.encore.clone(),
            waiting,
            all,
            next: Vec::new(),
            here: Vec::new(),
            draws: 0,
            pairs: Vec::new(),
        }
    }

    /// Settles who comes next: one, and after `rules.alone` of those two
    /// together.
    fn draw(&mut self, rules: &GateRules, rng: &mut dyn RandomSource) {
        let first = if self.hosts.is_empty() { self.take(rules, None, rng) } else { self.hosts.remove(0) };
        self.next = vec![first];
        if self.draws >= rules.alone {
            let second = self.take(rules, Some(first), rng);
            self.next.push(second);
            self.pairs.push([first, second]);
        }
        self.draws += 1;
    }

    /// Takes one of the weakest `rules.choose_from` waiting; one to come
    /// `beside` another must suit it. If none waiting does, all wait again.
    fn take(&mut self, rules: &GateRules, beside: Option<BossKind>, rng: &mut dyn RandomSource) -> BossKind {
        let mut fit = self.fitting(beside);
        if fit.is_empty() {
            let here = |kind: &BossKind| self.here.contains(kind) || self.next.contains(kind);
            self.waiting = self.all.iter().copied().filter(|kind| !here(kind)).collect();
            fit = self.fitting(beside);
        }
        let among = fit.len().min(rules.choose_from as usize);
        // Only once every pair there is has come does one come again.
        let place = if among == 0 { 0 } else { fit[rng.index(among)] };
        self.waiting.remove(place)
    }

    /// The places among those waiting of the ones who may come `beside`
    /// another: not the same elder, nor one they came with before.
    fn fitting(&self, beside: Option<BossKind>) -> Vec<usize> {
        let suits = |kind: BossKind| {
            beside.is_none_or(|other| {
                kind.elder() != other.elder()
                    && !self.pairs.iter().any(|pair| pair.contains(&kind) && pair.contains(&other))
            })
        };
        (0..self.waiting.len()).filter(|&place| suits(self.waiting[place])).collect()
    }

    /// Lets in the ones settled on.
    fn open(&mut self) {
        self.here = std::mem::take(&mut self.next);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Director {
    pacing: Pacing,
    /// The run's Ember Trial (0: a plain run).
    trial: u32,
    /// The hero's health as a share of their most, as last told.
    hero_health: f32,
    /// The hero's strength when the run began, and as last told.
    strength: Option<(f32, f32)>,
    /// How many foes stand at once, as a share of the usual (#615).
    crowd: f32,
    /// The run's realm's monster mix, as the run goes on.
    stages: Vec<Stage>,
    /// The run's realm's bosses, in the order they are fought.
    bosses: Vec<BossStep>,
    /// The leaders of the chain's steps in this run's own order (#605), with
    /// the share of its listed health each has in its place; empty as listed.
    order: Vec<(BossKind, f32)>,
    /// How many seconds later (or sooner) than listed each step comes in this
    /// run (#708); empty as listed.
    drift: Vec<f32>,
    /// Who comes through the broken gate once the chain has fallen.
    gate: Gate,
    /// The kinds that arrive in groups (packs, swarms), and how many come
    /// in one (at least, at most), from the bestiary.
    pack_sizes: Vec<(MonsterKind, (u32, u32))>,
    elapsed: f32,
    spawn_timer: f32,
    kills_since_dragon: u32,
    /// Seconds since the run began or the last step's bosses fell.
    luring_for: f32,
    /// Seconds since the chain fell.
    cleared_for: f32,
    dragon_active: bool,
    /// Every boss slain so far, of every step.
    dragons_slain: u32,
    /// The step of the chain being lured or fought; its last once cleared.
    step: usize,
    /// The bosses of the step being fought that still stand.
    standing: u32,
    /// The whole chain has fallen: the realm is cleared, and bosses of
    /// every realm come through its broken gate (#358, #553).
    cleared: bool,
    /// The chain fell since [`Self::take_cleared`] last asked.
    just_cleared: bool,
    tide: Option<Tide>,
    /// The kind of the last tide: the next is of another.
    last_tide: Option<MonsterKind>,
    /// Seconds of this lure at which the next tide rises.
    next_tide: f32,
    /// A tide rose since [`Self::take_tide`] last asked.
    tide_rose: bool,
}

impl Default for Director {
    /// A run in Emberwood with the shipped tables.
    fn default() -> Self {
        Self::new(
            Pacing::shipped(),
            Realms::shipped().spec(crate::profile::RealmId::Emberwood),
            &Bestiary::shipped(),
        )
    }
}

impl Director {
    /// A director at the start of a run in `realm`, paced by `pacing`,
    /// with the pack hunters of `bestiary` arriving in packs.
    pub fn new(pacing: Pacing, realm: &RealmSpec, bestiary: &Bestiary) -> Self {
        Self {
            pack_sizes: pack_sizes(bestiary),
            elapsed: 0.0,
            spawn_timer: pacing.first_wave_after,
            hero_health: 1.0,
            strength: None,
            crowd: 1.0,
            trial: 0,
            kills_since_dragon: 0,
            luring_for: 0.0,
            cleared_for: 0.0,
            dragon_active: false,
            dragons_slain: 0,
            step: 0,
            standing: 0,
            cleared: false,
            just_cleared: false,
            tide: None,
            last_tide: None,
            next_tide: pacing.tides.map_or(0.0, |tides| tides.after),
            tide_rose: false,
            stages: realm.stages.clone(),
            bosses: realm.bosses.clone(),
            order: Vec::new(),
            drift: Vec::new(),
            gate: Gate::new(realm, bestiary),
            pacing,
        }
    }

    /// Swaps in other pacing and the realm's reloaded tables mid-run. The
    /// run's clock, kills and bosses slain stay; the next wave keeps its
    /// timer. A chain cut shorter than the bosses already slain lures no
    /// further boss; the run is won only by slaying the realm's final boss.
    pub fn set_pacing(&mut self, pacing: Pacing, realm: &RealmSpec, bestiary: &Bestiary) {
        self.pacing = pacing;
        self.pack_sizes = pack_sizes(bestiary);
        self.stages = realm.stages.clone();
        self.bosses = realm.bosses.clone();
        self.put_in_order();
    }

    /// Lets the chain's bosses come in an order drawn from `rng` (#605): those
    /// that lead a step on their own, but for the last step's. The kills and
    /// seconds of a step stay with its place, and so does the health its
    /// listed boss has, so the run still builds up.
    pub fn shuffle_bosses(&mut self, bestiary: &Bestiary, rng: &mut dyn RandomSource) {
        let mut order: Vec<BossKind> = self.bosses.iter().map(|step| step.boss).collect();
        let mut places = self.free_places();
        while let Some(place) = places.pop() {
            // Itself among those still to be dealt.
            let other = rng.index(places.len() + 1);
            order.swap(place, *places.get(other).unwrap_or(&place));
        }
        let health = |boss| bestiary.dragon(boss).max_health;
        self.order = self
            .bosses
            .iter()
            .zip(order)
            .map(|(step, boss)| (boss, health(step.boss) / health(boss)))
            .collect();
        self.put_in_order();
    }

    /// Lets each step of the chain come up to `lure_spread` seconds sooner or
    /// later than listed, drawn from `rng`, so no two runs keep the same clock
    /// (#708). A step listed without a wait keeps none.
    pub fn vary_lures(&mut self, rng: &mut dyn RandomSource) {
        let spread = self.pacing.lure_spread;
        self.drift = self.bosses.iter().map(|_| rng.range(-spread, spread)).collect();
    }

    /// The steps whose bosses may change places: one boss each, not the last.
    fn free_places(&self) -> Vec<usize> {
        let last = self.bosses.len().saturating_sub(1);
        (0..last).filter(|&place| self.bosses[place].with.is_empty()).collect()
    }

    /// Puts the chain in this run's order; a reloaded chain of other bosses
    /// stays as listed.
    fn put_in_order(&mut self) {
        let sorted = |bosses: Vec<BossKind>| {
            let mut names: Vec<_> = bosses.iter().map(|boss| format!("{boss:?}")).collect();
            names.sort();
            names
        };
        let listed = sorted(self.bosses.iter().map(|step| step.boss).collect());
        if listed != sorted(self.order.iter().map(|(boss, _)| *boss).collect()) {
            self.order.clear();
        }
        for (step, (boss, _)) in self.bosses.iter_mut().zip(&self.order) {
            step.boss = *boss;
        }
    }

    /// Every kind of lesser monster the realm sends over the whole run, in
    /// the order the stages first list them.
    pub fn roster(&self) -> Vec<MonsterKind> {
        let mut kinds = Vec::new();
        for (kind, _) in self.stages.iter().flat_map(|stage| &stage.monsters) {
            if !kinds.contains(kind) {
                kinds.push(*kind);
            }
        }
        kinds
    }

    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    pub fn dragons_slain(&self) -> u32 {
        self.dragons_slain
    }

    pub fn dragon_active(&self) -> bool {
        self.dragon_active
    }

    /// The boss that will appear next (or is being fought right now): the
    /// one that leads the chain's current step.
    pub fn next_dragon(&self) -> Option<BossKind> {
        self.step_bosses().first().copied()
    }
    /// The bosses the current step brings: the chain's own, and once it has
    /// fallen the guests come through the broken gate.
    pub fn step_bosses(&self) -> Vec<BossKind> {
        if self.cleared {
            return self.gate.here.clone();
        }
        self.bosses.get(self.step).map(|step| step.bosses().collect()).unwrap_or_default()
    }

    /// Whether the realm is cleared: its whole chain has fallen this run.
    pub fn cleared(&self) -> bool {
        self.cleared
    }

    /// Whether the chain fell since the last time this was asked.
    pub fn take_cleared(&mut self) -> bool {
        std::mem::take(&mut self.just_cleared)
    }

    /// The kind that floods in now, if a tide runs.
    pub fn tide(&self) -> Option<MonsterKind> {
        self.tide.map(|tide| tide.kind)
    }

    /// The kind of a tide that rose since the last time this was asked.
    pub fn take_tide(&mut self) -> Option<MonsterKind> {
        std::mem::take(&mut self.tide_rose).then(|| self.tide()).flatten()
    }

    /// Runs the tides on by `dt` seconds of the lure.
    fn turn_tide(&mut self, dt: f32, rng: &mut dyn RandomSource) {
        let Some(rules) = self.pacing.tides else {
            self.tide = None;
            return;
        };
        if let Some(tide) = &mut self.tide {
            tide.left -= dt;
            if tide.left <= 0.0 {
                self.tide = None;
            }
        }
        if self.tide.is_some() || self.luring_for < self.next_tide || self.breathing() {
            return;
        }
        // Counted from here, so one a hurt hero held back is not made up for.
        self.next_tide = self.luring_for + rules.every;
        let sent = &stage_of(&self.stages, self.dragons_slain, self.elapsed).monsters;
        let others: Vec<(MonsterKind, f32)> =
            sent.iter().copied().filter(|&(kind, _)| Some(kind) != self.last_tide).collect();
        // A stage of a single kind is a tide already.
        if sent.len() < 2 || others.is_empty() {
            return;
        }
        let kind = pick(&others, rng);
        self.tide = Some(Tide { kind, left: rules.seconds });
        self.last_tide = Some(kind);
        self.tide_rose = true;
    }

    /// The bosses of the current step that still stand while it is fought
    /// (none between steps).
    pub fn bosses_standing(&self) -> u32 {
        if self.dragon_active { self.standing } else { 0 }
    }

    /// The chain lures no boss: it is empty (a realm without bosses, or a
    /// reload that cut it short).
    pub fn is_complete(&self) -> bool {
        self.step >= self.bosses.len()
    }

    /// How close the hero is to luring out the next dragon, `0.0..=1.0`.
    pub fn lure_progress(&self) -> f32 {
        if self.dragon_active || self.is_complete() {
            return 1.0;
        }
        let kills = self.kills_since_dragon as f32 / self.kills_needed() as f32;
        let seconds = self.seconds_needed();
        let time = if seconds > 0.0 { self.luring_for / seconds } else { 1.0 };
        kills.min(time).min(1.0)
    }

    /// Overall difficulty scalar fed into the bestiary.
    pub fn difficulty(&self) -> f32 {
        let curve = &self.pacing.difficulty;
        let usual = 1.0
            + self.dragons_slain as f32 * curve.per_dragon
            + self.elapsed / curve.plus_one_every
            + self.trial as f32 * self.pacing.trials.difficulty
            + self.beyond_the_gate();
        usual * self.rivalry(self.pacing.rivals.foes)
    }

    /// Tells the director how hard the hero and their dragon strike by now
    /// ([`crate::strength`]). The first it hears is what the run began with.
    pub fn set_hero_strength(&mut self, strength: f32) {
        let began = self.strength.map_or(strength, |(began, _)| began);
        self.strength = Some((began, strength));
    }

    /// How many times stronger the hero is than a run usually makes them by
    /// now, from 1 to the [`Rivals`]' `most`.
    pub fn hero_ahead(&self) -> f32 {
        let rivals = &self.pacing.rivals;
        let Some((began, now)) = self.strength.filter(|(began, _)| *began > 0.0) else { return 1.0 };
        let usual = 1.0 + rivals.per_minute * self.elapsed / 60.0;
        (now / began / usual).clamp(1.0, rivals.most)
    }

    /// What foes gain on a hero that far ahead, by one of the [`Rivals`]'
    /// powers.
    fn rivalry(&self, power: f32) -> f32 {
        let ahead = self.hero_ahead();
        if ahead > 1.0 { math::powf(ahead, power) } else { 1.0 }
    }

    /// What the time since the clear adds to the difficulty.
    fn beyond_the_gate(&self) -> f32 {
        let (minutes, gate) = (self.cleared_for / 60.0, &self.pacing.gate);
        minutes * (gate.per_minute + gate.per_minute_squared * minutes)
    }

    /// How many times its listed health and damage a boss has that comes now.
    pub fn boss_might(&self) -> (f32, f32) {
        let minutes = self.elapsed / 60.0 + self.beyond_the_gate();
        let growth = &self.pacing.bosses;
        let place = self.order.get(self.step).filter(|_| !self.cleared).map_or(1.0, |(_, share)| *share);
        (
            (growth.health + growth.health_per_minute * minutes)
                * place
                * self.rivalry(self.pacing.rivals.boss_health),
            (1.0 + growth.damage_per_minute * minutes) * self.rivalry(self.pacing.rivals.boss_damage),
        )
    }

    /// Plays the run at Ember Trial `trial` (0: a plain run).
    pub fn set_trial(&mut self, trial: u32) {
        self.trial = trial;
    }

    /// Has `share` times the usual number of lesser monsters stand at once
    /// while no boss is out (a bargain of the wishing tree, #615).
    pub fn set_crowd(&mut self, share: f32) {
        self.crowd = share;
    }

    /// Tells the director how hurt the hero is: their health as a share of
    /// their most. Below the [`Breather`]'s line, the horde eases off.
    pub fn set_hero_health(&mut self, fraction: f32) {
        self.hero_health = fraction;
    }

    /// Whether the hero is hurt enough for the [`Breather`].
    pub fn breathing(&self) -> bool {
        self.hero_health < self.pacing.breather.below
    }

    /// Most lesser monsters allowed alive at once.
    pub fn monster_cap(&self) -> usize {
        let cap = &self.pacing.monster_cap;
        let ease = if self.breathing() { self.pacing.breather.cap } else { 1.0 };
        if self.dragon_active {
            let extra = self.dragons_slain.saturating_mul(cap.during_dragon.per_dragon);
            let most = cap.during_dragon.base.saturating_add(extra) as usize;
            return eased(most, ease);
        }
        let most = (cap.base
            + self.dragons_slain as f32 * cap.per_dragon
            + self.elapsed / cap.plus_one_every
            + self.trial as f32 * self.pacing.trials.monster_cap)
            .min(cap.max as f32) as usize;
        let extra = self.tide_rules().map_or(0, |tides| tides.extra as usize);
        eased(((most + extra) as f32 * self.crowd) as usize, ease)
    }

    /// The rules of the tide that runs now.
    fn tide_rules(&self) -> Option<TideRules> {
        self.pacing.tides.filter(|_| self.tide.is_some())
    }

    fn kills_needed(&self) -> u32 {
        if self.cleared {
            return self.pacing.gate.kills_to_lure;
        }
        let last = self.bosses.len().saturating_sub(1);
        self.bosses.get(self.step.min(last)).map_or(1, |step| step.kills_to_lure)
    }

    /// The least seconds between the last step's end and the next's bosses.
    fn seconds_needed(&self) -> f32 {
        if self.cleared {
            return self.pacing.gate.seconds;
        }
        let listed = self.bosses.get(self.step).map_or(0.0, |step| step.seconds);
        let drift = self.drift.get(self.step).copied().unwrap_or(0.0);
        if listed > 0.0 { (listed + drift).max(0.0) } else { 0.0 }
    }

    fn spawn_interval(&self) -> f32 {
        let interval = &self.pacing.spawn_interval;
        let base = (interval.base
            - self.dragons_slain as f32 * interval.per_dragon
            - self.elapsed / interval.minus_one_every)
            .max(interval.min);
        let base = if self.dragon_active { base * interval.during_dragon } else { base };
        let base = self.tide_rules().map_or(base, |tides| base * tides.interval);
        if self.breathing() { base * self.pacing.breather.interval } else { base }
    }

    fn pick_monster(&self, rng: &mut dyn RandomSource) -> MonsterKind {
        if let Some(kind) = self.tide() {
            return kind;
        }
        pick(&stage_of(&self.stages, self.dragons_slain, self.elapsed).monsters, rng)
    }

    /// Advances the run by `dt` seconds and returns what should spawn now.
    /// `alive_monsters` is the number of lesser monsters currently alive.
    pub fn tick(&mut self, dt: f32, alive_monsters: usize, rng: &mut dyn RandomSource) -> Vec<SpawnOrder> {
        let mut orders = Vec::new();
        if self.is_complete() {
            return orders;
        }
        self.elapsed += dt;
        if self.cleared {
            self.cleared_for += dt;
        }
        if !self.dragon_active {
            self.luring_for += dt;
        }

        if !self.dragon_active
            && self.kills_since_dragon >= self.kills_needed()
            && self.luring_for >= self.seconds_needed()
            && self.step < self.bosses.len()
        {
            let bosses = self.step_bosses();
            // Who comes next is settled now, so the lure can name them the
            // moment these fall.
            if self.cleared || self.step + 1 == self.bosses.len() {
                self.gate.draw(&self.pacing.gate, rng);
            }
            self.dragon_active = true;
            self.tide = None;
            self.standing = bosses.len() as u32;
            orders.extend(bosses.into_iter().map(SpawnOrder::Dragon));
        }

        if !self.dragon_active {
            self.turn_tide(dt, rng);
        }

        // The timer carries its overshoot into the next interval, so the
        // spawn rate doesn't depend on the frame rate.
        self.spawn_timer -= dt;
        let mut spawned = 0;
        let mut waves = 0;
        while self.spawn_timer <= 0.0 {
            if waves == self.pacing.max_waves_per_tick {
                self.spawn_timer = self.spawn_interval();
                break;
            }
            waves += 1;
            self.spawn_timer += self.spawn_interval();
            let room = self.monster_cap().saturating_sub(alive_monsters + spawned);
            // Occasionally a small pack arrives together.
            let packs = self.pacing.packs;
            let pack = if rng.chance(packs.chance) { packs.size as usize } else { 1 };
            let kind = self.pick_monster(rng);
            // A pack hunter (or a swarm) comes in a group of its own size
            // instead, drawn only for its kind, so a realm without one draws
            // as before.
            if let Some(&(_, (least, most))) = self.pack_sizes.iter().find(|(hunter, _)| *hunter == kind) {
                let size = least + rng.index((most - least + 1) as usize) as u32;
                let count = size.min(room as u32);
                if count > 0 {
                    orders.push(SpawnOrder::Pack { kind, count, difficulty: self.difficulty() });
                    spawned += count as usize;
                }
                continue;
            }
            for _ in 0..pack.min(room) {
                orders.push(SpawnOrder::Monster { kind, difficulty: self.difficulty() });
                spawned += 1;
            }
        }
        orders
    }

    /// Call when a lesser monster dies.
    pub fn monster_killed(&mut self) {
        if !self.dragon_active {
            self.kills_since_dragon += 1;
        }
    }

    /// Call when a boss of the step being fought dies. The step is over once
    /// every boss of it has fallen: the next is lured from then on. After
    /// the chain's last step the realm is cleared and its gate breaks: the
    /// guests it lets in are fought from then on (#358, #553). Returns
    /// `true` if that fall ended the chain.
    pub fn dragon_slain(&mut self) -> bool {
        if !self.dragon_active {
            return false;
        }
        self.dragons_slain += 1;
        self.standing = self.standing.saturating_sub(1);
        if self.standing > 0 {
            return false;
        }
        self.dragon_active = false;
        self.kills_since_dragon = 0;
        self.luring_for = 0.0;
        self.next_tide = self.pacing.tides.map_or(0.0, |tides| tides.after);
        if self.cleared {
            self.gate.open();
            return false;
        }
        if self.step + 1 < self.bosses.len() {
            self.step += 1;
            return false;
        }
        self.cleared = true;
        self.gate.open();
        self.just_cleared = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::TestRng;
    use crate::profile::RealmId;

    /// Emberwood's shipped spec: today's stages and the three elders.
    fn woods() -> RealmSpec {
        Realms::shipped().spec(RealmId::Emberwood).clone()
    }

    /// Kills and time enough for any lure.
    fn ripen(director: &mut Director) {
        for _ in 0..400 {
            director.monster_killed();
        }
        director.luring_for = 1000.0;
    }

    fn lure(director: &mut Director, rng: &mut TestRng) -> BossKind {
        ripen(director);
        director
            .tick(0.1, 0, rng)
            .into_iter()
            .find_map(|o| if let SpawnOrder::Dragon(d) = o { Some(d) } else { None })
            .expect("dragon should be lured")
    }

    /// The bosses keep no fixed clock from run to run, a reload keeps the
    /// run's, and a step without a wait still has none (#708).
    #[test]
    fn bosses_come_a_little_sooner_or_later_in_each_run() {
        let (realms, bestiary, pacing) = (Realms::shipped(), Bestiary::shipped(), Pacing::shipped());
        let mut spec = realms.spec(crate::profile::RealmId::Emberwood).clone();
        let listed = spec.bosses[0].seconds;
        let mut rng = TestRng(0x9E37_79B9_7F4A_7C15);
        let mut waits = Vec::new();
        for _ in 0..40 {
            let mut director = Director::new(pacing.clone(), &spec, &bestiary);
            assert_eq!(director.seconds_needed(), listed);
            director.vary_lures(&mut rng);
            let wait = director.seconds_needed();
            assert!((wait - listed).abs() <= pacing.lure_spread, "{wait}");
            director.set_pacing(pacing.clone(), &spec, &bestiary);
            assert_eq!(director.seconds_needed(), wait, "a reload keeps it");
            waits.push(wait as u32);
        }
        waits.sort_unstable();
        waits.dedup();
        assert!(waits.len() > 10, "{waits:?}");
        spec.bosses[0].seconds = 0.0;
        let mut director = Director::new(pacing, &spec, &bestiary);
        director.vary_lures(&mut rng);
        assert_eq!(director.seconds_needed(), 0.0);
    }

    #[test]
    fn opens_with_slimes_only() {
        let (mut director, mut rng) = (Director::default(), TestRng(7));
        let mut seen = 0;
        for _ in 0..149 {
            for order in director.tick(0.1, 0, &mut rng) {
                assert!(matches!(order, SpawnOrder::Monster { kind: MonsterKind::Slime, .. }));
                seen += 1;
            }
        }
        assert!(seen > 5);
    }

    #[test]
    fn shuffled_bosses_keep_the_last_and_the_build_up() {
        let (realms, bestiary) = (Realms::shipped(), Bestiary::shipped());
        let health = |boss| bestiary.dragon(boss).max_health;
        for &realm in RealmId::ALL {
            let spec = realms.spec(realm);
            let listed: Vec<BossKind> = spec.bosses.iter().map(|step| step.boss).collect();
            let mut orders = Vec::new();
            for seed in 1..60 {
                let mut director = Director::new(Pacing::shipped(), spec, &bestiary);
                let plain = director.boss_might();
                director.shuffle_bosses(
                    &bestiary,
                    &mut TestRng(u64::wrapping_mul(seed, 0x9E37_79B9_7F4A_7C15) | 1),
                );
                let order: Vec<BossKind> = director.bosses.iter().map(|step| step.boss).collect();
                assert_eq!(order.last(), listed.last(), "{realm:?}");
                for (now, was) in director.bosses.iter().zip(&spec.bosses) {
                    assert_eq!((now.kills_to_lure, now.seconds), (was.kills_to_lure, was.seconds));
                    assert_eq!(now.with, was.with);
                    assert!(now.boss == was.boss || was.with.is_empty(), "{realm:?}: a rematch stays");
                }
                assert!(listed.iter().all(|boss| order.contains(boss)), "{order:?}");
                let first = director.boss_might().0 * health(order[0]);
                assert!((first - plain.0 * health(listed[0])).abs() < 0.1, "as tough as the listed first");
                // A reload keeps the run's order.
                director.set_pacing(Pacing::shipped(), spec, &bestiary);
                assert_eq!(director.bosses.iter().map(|step| step.boss).collect::<Vec<_>>(), order);
                if !orders.contains(&order) {
                    orders.push(order);
                }
            }
            assert!(orders.len() >= 2, "{realm:?}: {orders:?}");
        }
    }

    #[test]
    fn a_tide_brings_one_kind_and_the_next_another() {
        let mut pacing = Pacing::shipped();
        let rules = pacing.tides.expect("shipped");
        // Never a boss: the lure lasts as long as the test.
        let mut realm = woods();
        realm.bosses[0].seconds = 10_000.0;
        pacing.packs.chance = 0.0;
        let (mut director, mut rng) = (Director::new(pacing, &realm, &Bestiary::shipped()), TestRng(7));
        // Past the stages with a single kind.
        director.elapsed = 400.0;
        let calm = (director.monster_cap(), director.spawn_interval());
        let mut tides = Vec::new();
        while director.luring_for < rules.after + 3.0 * rules.every - 1.0 {
            let orders = director.tick(0.1, 0, &mut rng);
            tides.extend(director.take_tide());
            if let Some(tide) = director.tide() {
                assert!(director.monster_cap() > calm.0 && director.spawn_interval() < calm.1);
                for order in orders {
                    let (SpawnOrder::Monster { kind, .. } | SpawnOrder::Pack { kind, .. }) = order else {
                        panic!("{order:?}");
                    };
                    assert_eq!(kind, tide);
                }
            }
        }
        assert_eq!(tides.len(), 3, "{tides:?}");
        assert!(tides.windows(2).all(|pair| pair[0] != pair[1]), "{tides:?}");
        assert_eq!(director.tide(), None, "each is over in time");
    }

    #[test]
    fn a_tide_waits_for_a_hurt_hero_and_ends_with_a_boss() {
        let (mut director, mut rng) = (Director::default(), TestRng(7));
        let rules = Pacing::shipped().tides.expect("shipped");
        director.elapsed = 400.0;
        director.luring_for = rules.after;
        director.set_hero_health(0.1);
        director.tick(0.1, 0, &mut rng);
        assert_eq!(director.tide(), None, "badly hurt");
        director.set_hero_health(1.0);
        director.tick(0.1, 0, &mut rng);
        assert!(director.tide().is_some());
        lure(&mut director, &mut rng);
        assert_eq!(director.tide(), None, "a boss is out");
        director.tick(rules.after, 0, &mut rng);
        assert_eq!(director.tide(), None, "and none rises while it is");
    }

    #[test]
    fn an_ember_trial_is_harder_and_pays_more() {
        let realm = Realms::shipped().spec(RealmId::Emberwood).clone();
        let mut director = Director::new(Pacing::shipped(), &realm, &Bestiary::shipped());
        let (difficulty, cap) = (director.difficulty(), director.monster_cap());
        director.set_trial(3);
        let trials = Pacing::shipped().trials;
        assert!((director.difficulty() - difficulty - 3.0 * trials.difficulty).abs() < 1e-5);
        assert!(director.monster_cap() > cap);
        assert!(trials.boss_health_at(3) > 1.5 && trials.boss_health_at(0) == 1.0);
        assert_eq!(trials.gold_percent_at(0), 0);
        assert!(trials.gold_percent_at(3) > 0);
    }

    #[test]
    fn a_badly_hurt_hero_gets_a_breather() {
        let mut pacing = Pacing::shipped();
        pacing.breather = Breather { below: 0.3, cap: 0.5, interval: 2.0 };
        let mut director =
            Director::new(pacing, Realms::shipped().spec(RealmId::Emberwood), &Bestiary::shipped());
        let (cap, interval) = (director.monster_cap(), director.spawn_interval());
        director.set_hero_health(0.31);
        assert_eq!((director.monster_cap(), director.spawn_interval()), (cap, interval), "not yet");
        director.set_hero_health(0.2);
        assert_eq!(director.monster_cap(), cap / 2);
        assert_eq!(director.spawn_interval(), interval * 2.0);
        director.set_hero_health(0.9);
        assert_eq!(director.monster_cap(), cap, "back to the full horde once healed");
    }

    #[test]
    fn respects_the_monster_cap() {
        let (mut director, mut rng) = (Director::default(), TestRng(3));
        for _ in 0..100 {
            // The cap grows over time, so a full valley is checked against
            // the cap the director will use for this very tick.
            let cap = director.monster_cap() + 1;
            assert!(director.tick(0.5, cap, &mut rng).is_empty());
        }
    }

    /// Lures the next step and fells every boss of it; who came.
    fn meet(director: &mut Director, rng: &mut TestRng) -> Vec<BossKind> {
        let named = director.next_dragon();
        ripen(director);
        let bosses: Vec<_> = director
            .tick(0.1, 0, rng)
            .into_iter()
            .filter_map(|o| if let SpawnOrder::Dragon(d) = o { Some(d) } else { None })
            .collect();
        assert_eq!(named, bosses.first().copied(), "the lure names who comes");
        assert_eq!(director.bosses_standing() as usize, bosses.len());
        for _ in &bosses {
            director.dragon_slain();
        }
        assert!(!director.dragon_active());
        bosses
    }

    /// A one-boss chain is cleared when that boss falls, and the next to
    /// come is another (#358, #553).
    #[test]
    fn a_one_boss_chain_clears_on_that_boss_and_the_gate_breaks() {
        let mut realm = woods();
        realm.bosses = vec![BossStep::alone(BossKind::FrostDrake, 5)];
        realm.encore.clear();
        let (mut director, mut rng) =
            (Director::new(Pacing::shipped(), &realm, &Bestiary::shipped()), TestRng(11));
        assert_eq!(lure(&mut director, &mut rng), BossKind::FrostDrake);
        assert!(!director.cleared());
        assert!(director.dragon_slain(), "the only boss of the chain clears the realm");
        assert!(director.cleared() && director.take_cleared() && !director.take_cleared());
        assert_eq!(director.lure_progress(), 0.0);
        assert_ne!(meet(&mut director, &mut rng), [BossKind::FrostDrake]);
    }

    /// Through the broken gate of every realm (#553): its own encore boss
    /// first, then the others one by one and later in pairs. None comes
    /// again before all were met, no pair twice, and no elder beside
    /// themself.
    #[test]
    fn the_gate_brings_every_boss_before_one_comes_again() {
        for (seed, &realm) in RealmId::ALL.iter().enumerate() {
            let spec = Realms::shipped().spec(realm).clone();
            let (mut director, mut rng) =
                (Director::new(Pacing::shipped(), &spec, &Bestiary::shipped()), TestRng(seed as _));
            let mut met: Vec<BossKind> = Vec::new();
            for _ in &spec.bosses {
                met.extend(meet(&mut director, &mut rng));
            }
            assert!(director.cleared());
            let alone = Pacing::shipped().gate.alone as usize;
            let mut pairs: Vec<Vec<BossKind>> = Vec::new();
            for visit in 0..40 {
                let mut came = meet(&mut director, &mut rng);
                assert_eq!(came.len(), if visit < alone { 1 } else { 2 }, "{realm:?}: visit {visit}");
                if visit == 0 {
                    assert_eq!(came, spec.encore, "{realm:?}: the host comes first");
                }
                for kind in &came {
                    let round = BossKind::ALL.iter().all(|each| met.contains(each));
                    assert!(round || !met.contains(kind), "{realm:?}: {kind:?} comes again too soon");
                    met.push(*kind);
                }
                if let [one, other] = came[..] {
                    assert_ne!(one.elder(), other.elder());
                    came.sort();
                    assert!(!pairs.contains(&came), "{realm:?}: {came:?} came before");
                    pairs.push(came);
                }
            }
            assert!(BossKind::ALL.iter().all(|kind| met.contains(kind)), "{realm:?} meets them all");
        }
    }

    /// A step of several bosses (Kulzar's rematch, #195) brings them all at
    /// once, lures nothing more while any stands, and is over only when the
    /// last of them falls; every one counts as a boss slain.
    #[test]
    fn a_step_of_several_bosses_ends_when_all_of_them_fall() {
        use BossKind::*;
        let mut realm = woods();
        realm.bosses = vec![
            BossStep::alone(YetiChieftain, 2),
            BossStep { boss: MossWyrm, with: vec![FrostDrake, SandSerpent], kills_to_lure: 3, seconds: 0.0 },
            BossStep::alone(AshenTyrantTrue, 4),
        ];
        let (mut director, mut rng) =
            (Director::new(Pacing::shipped(), &realm, &Bestiary::shipped()), TestRng(5));
        assert_eq!(lure(&mut director, &mut rng), YetiChieftain);
        assert!(!director.dragon_slain());
        ripen(&mut director);
        let bosses: Vec<_> = director
            .tick(0.1, 0, &mut rng)
            .into_iter()
            .filter_map(|o| if let SpawnOrder::Dragon(d) = o { Some(d) } else { None })
            .collect();
        assert_eq!(bosses, [MossWyrm, FrostDrake, SandSerpent], "the whole step at once");
        assert_eq!(director.bosses_standing(), 3);
        assert!(!director.dragon_slain());
        assert!(!director.dragon_slain());
        assert!(director.dragon_active(), "one still stands");
        assert_eq!(director.bosses_standing(), 1);
        for _ in 0..200 {
            director.monster_killed();
            assert!(!director.tick(0.1, 0, &mut rng).iter().any(|o| matches!(o, SpawnOrder::Dragon(_))));
        }
        assert_eq!(director.next_dragon(), Some(MossWyrm));
        assert!(!director.dragon_slain(), "the last of the three falls");
        assert!(!director.dragon_active());
        assert_eq!(director.dragons_slain(), 4, "each of the three counts");
        assert_eq!(director.lure_progress(), 0.0);
        assert_eq!(director.next_dragon(), Some(AshenTyrantTrue));
        assert_eq!(lure(&mut director, &mut rng), AshenTyrantTrue);
        assert!(director.dragon_slain());
        assert!(director.cleared());
    }

    /// The three elders in order clear the woods; the Goblin King is the
    /// first through the gate (#358, #359, #553), and the horde never stops.
    #[test]
    fn three_dragons_in_order_then_the_goblin_king() {
        let (mut director, mut rng) = (Director::default(), TestRng(11));
        assert_eq!(lure(&mut director, &mut rng), BossKind::MossWyrm);
        assert!(director.dragon_active());
        // No second dragon while one is active, however many kills.
        for _ in 0..100 {
            director.monster_killed();
            assert!(!director.tick(0.1, 0, &mut rng).iter().any(|o| matches!(o, SpawnOrder::Dragon(_))));
        }
        assert!(!director.dragon_slain());
        assert_eq!(director.lure_progress(), 0.0);
        assert_eq!(lure(&mut director, &mut rng), BossKind::FrostDrake);
        assert!(!director.dragon_slain());
        assert_eq!(lure(&mut director, &mut rng), BossKind::AshenTyrant);
        assert!(director.dragon_slain());
        assert!(director.cleared());
        assert!(!director.tick(1.0, 0, &mut rng).is_empty(), "the horde keeps coming");
        assert_eq!(meet(&mut director, &mut rng), [BossKind::GoblinKing], "the woods' own first");
        assert!(director.cleared());
    }

    /// Ticks a fresh director for `seconds` at a fixed `dt` with an empty
    /// valley and returns how many ticks fired a wave (one wave per tick at
    /// most, as long as `dt` is shorter than the spawn interval).
    fn waves_over(seconds: f32, dt: f32) -> usize {
        let (mut director, mut rng) = (Director::default(), TestRng(9));
        let ticks = (seconds / dt).round() as usize;
        (0..ticks).filter(|_| !director.tick(dt, 0, &mut rng).is_empty()).count()
    }

    #[test]
    fn spawn_rate_does_not_depend_on_frame_rate() {
        let slow = waves_over(60.0, 1.0 / 30.0);
        let fast = waves_over(60.0, 1.0 / 144.0);
        assert!(slow > 40, "expected a steady stream of waves, got {slow}");
        assert!(slow.abs_diff(fast) <= 1, "30 fps: {slow} waves, 144 fps: {fast} waves");
        // A choppy 4 fps tick drops up to a quarter second per wave unless
        // the overshoot is carried, which makes the difference obvious.
        let choppy = waves_over(60.0, 0.25);
        assert!(choppy.abs_diff(fast) <= 1, "4 fps: {choppy} waves, 144 fps: {fast} waves");
    }

    #[test]
    fn a_long_hitch_fires_the_due_waves_up_to_a_cap() {
        let (mut director, mut rng) = (Director::default(), TestRng(4));
        // One wave is due at 0.5 s, then one every ~1.1 s: a 3 s hitch owes
        // three waves.
        // The same RNG draws happen per wave, so one 3 s tick must spawn
        // exactly what 3 s of small ticks spawn.
        let spawned = director.tick(3.0, 0, &mut rng).len();
        let (mut smooth, mut rng) = (Director::default(), TestRng(4));
        let expected: usize = (0..432).map(|_| smooth.tick(1.0 / 144.0, 0, &mut rng).len()).sum();
        assert_eq!(spawned, expected);
        // A huge hitch is capped and doesn't leave a backlog behind it.
        let (mut director, mut rng) = (Director::default(), TestRng(4));
        let spawned = director.tick(60.0, 0, &mut rng).len();
        let pacing = Pacing::shipped();
        assert!(spawned <= (pacing.max_waves_per_tick * pacing.packs.size) as usize);
        assert!(director.tick(0.01, 0, &mut rng).is_empty());
    }

    #[test]
    fn hitch_waves_share_the_monster_cap() {
        let (mut director, mut rng) = (Director::default(), TestRng(4));
        let cap = director.monster_cap();
        // Three waves are due; the cap barely moves over 3 s.
        let spawned = director.tick(3.0, cap - 2, &mut rng).len();
        assert!(spawned <= 2, "only two free slots, got {spawned}");
    }

    #[test]
    fn foes_keep_up_with_a_hero_far_ahead_and_leave_the_others_alone() {
        let rivals = Pacing::shipped().rivals;
        let plain = Director { elapsed: 300.0, ..Director::default() };
        let mut usual = plain.clone();
        usual.set_hero_strength(30.0);
        usual.set_hero_strength(30.0);
        assert_eq!((usual.difficulty(), usual.boss_might()), (plain.difficulty(), plain.boss_might()));
        // Weaker than a run usually makes them: no easier, no harder.
        usual.set_hero_strength(5.0);
        assert_eq!(usual.boss_might(), plain.boss_might());

        let by = |times: f32| {
            let mut strong = plain.clone();
            strong.set_hero_strength(30.0);
            strong.set_hero_strength(30.0 * times * (1.0 + rivals.per_minute * 5.0));
            strong
        };
        let (twice, four) = (by(2.0), by(4.0));
        assert!((twice.hero_ahead() - 2.0).abs() < 1e-3);
        for (more, less) in [(&twice, &plain), (&four, &twice)] {
            assert!(more.difficulty() > less.difficulty());
            assert!(more.boss_might().0 > less.boss_might().0 && more.boss_might().1 > less.boss_might().1);
        }
        assert!(four.boss_might().0 < 4.0 * plain.boss_might().0, "growing strong still pays");
        assert!((by(1e6).hero_ahead() - rivals.most).abs() < 1e-3);
    }

    #[test]
    fn difficulty_rises_with_dragons_slain() {
        let (mut director, mut rng) = (Director::default(), TestRng(5));
        let before = director.difficulty();
        lure(&mut director, &mut rng);
        director.dragon_slain();
        assert!(director.difficulty() > before);
    }

    /// #596: quick kills alone bring no boss, nor does time alone; the bar
    /// shows the slower of the two.
    #[test]
    fn a_boss_waits_for_both_the_kills_and_the_time() {
        let mut realm = woods();
        realm.bosses[0] = BossStep { seconds: 100.0, ..BossStep::alone(BossKind::MossWyrm, 10) };
        let (mut director, mut rng) =
            (Director::new(Pacing::shipped(), &realm, &Bestiary::shipped()), TestRng(7));
        let mut lured = |director: &mut Director, dt| {
            director.tick(dt, 99, &mut rng).contains(&SpawnOrder::Dragon(BossKind::MossWyrm))
        };
        (0..9).for_each(|_| director.monster_killed());
        assert!(!lured(&mut director, 50.0));
        assert!((director.lure_progress() - 0.5).abs() < 1e-5, "the time is behind");
        assert!(!lured(&mut director, 60.0));
        assert!((director.lure_progress() - 0.9).abs() < 1e-5, "the kills are");
        director.monster_killed();
        assert!(lured(&mut director, 0.1));
    }

    /// #596: after the clear every minute adds more than the one before.
    #[test]
    fn a_cleared_realm_gets_ever_harder() {
        let mut realm = woods();
        realm.bosses.truncate(1);
        let (mut director, mut rng) =
            (Director::new(Pacing::shipped(), &realm, &Bestiary::shipped()), TestRng(7));
        let first = director.boss_might();
        lure(&mut director, &mut rng);
        director.dragon_slain();
        let mut after = Vec::new();
        for _ in 0..4 {
            after.push((director.difficulty(), director.boss_might().0));
            (0..600).for_each(|_| drop(director.tick(0.1, 99, &mut rng)));
        }
        assert!(after[0].1 >= first.0);
        for minutes in after.windows(3) {
            assert!(minutes[2].0 - minutes[1].0 > minutes[1].0 - minutes[0].0, "{after:?}");
            assert!(minutes[2].1 > minutes[1].1, "bosses too");
        }
    }

    #[test]
    fn the_shipped_pacing_loads_and_reads_back() {
        let pacing = Pacing::shipped();
        let text = ron::ser::to_string_pretty(&pacing, Default::default()).unwrap();
        assert_eq!(Pacing::from_ron(&text), Ok(pacing));
    }

    #[test]
    fn the_last_stage_reached_sets_the_mix() {
        let stages = woods().stages;
        let kinds = |slain, seconds| -> Vec<MonsterKind> {
            stage_of(&stages, slain, seconds).monsters.iter().map(|(kind, _)| *kind).collect()
        };
        assert_eq!(kinds(0, 14.9), [MonsterKind::Slime]);
        assert_eq!(kinds(0, 15.0).len(), 3);
        assert!(kinds(1, 0.0).contains(&MonsterKind::Wyrmling));
        assert_eq!(stage_of(&stages, 5, 999.0), stages.last().unwrap());
    }

    #[test]
    fn an_edited_realm_changes_the_run() {
        let mut realm = woods();
        realm.bosses[0].kills_to_lure = 2;
        realm.bosses[0].seconds = 0.0;
        realm.stages[0].monsters = vec![(MonsterKind::Bat, 1.0)];
        let (mut director, mut rng) =
            (Director::new(Pacing::shipped(), &realm, &Bestiary::shipped()), TestRng(7));
        let orders = director.tick(1.0, 0, &mut rng);
        assert!(orders.iter().all(|o| matches!(o, SpawnOrder::Monster { kind: MonsterKind::Bat, .. })));
        director.monster_killed();
        director.monster_killed();
        assert_eq!(director.lure_progress(), 1.0);
        assert!(director.tick(0.01, 0, &mut rng).contains(&SpawnOrder::Dragon(BossKind::MossWyrm)));
    }

    /// Buzkar's shipped spec (#191): its own monsters, snow wolves in packs.
    fn snowfields() -> RealmSpec {
        Realms::shipped().spec(RealmId::Frostfang).clone()
    }

    /// Every order of `seconds` of a run in `realm` at 60 ticks a second,
    /// with an empty valley (`alive` monsters, always).
    fn orders_over(realm: &RealmSpec, seconds: f32, alive: usize, seed: u64) -> Vec<SpawnOrder> {
        let (mut director, mut rng) =
            (Director::new(Pacing::shipped(), realm, &Bestiary::shipped()), TestRng(seed));
        (0..(seconds * 60.0) as usize).flat_map(|_| director.tick(1.0 / 60.0, alive, &mut rng)).collect()
    }

    #[test]
    fn snow_wolves_arrive_in_packs_of_three_to_five() {
        let mut packs = Vec::new();
        for seed in 1..=10 {
            for order in orders_over(&snowfields(), 120.0, 0, seed) {
                match order {
                    SpawnOrder::Pack { kind, count, .. } => {
                        assert_eq!(kind, MonsterKind::SnowWolf);
                        packs.push(count);
                    }
                    SpawnOrder::Monster { kind, .. } => {
                        assert_ne!(kind, MonsterKind::SnowWolf, "a lone wolf")
                    }
                    SpawnOrder::Dragon(_) => {}
                }
            }
        }
        assert!(packs.len() > 10, "only {} packs", packs.len());
        assert!(packs.iter().all(|count| (3..=5).contains(count)), "{packs:?}");
        for size in 3..=5 {
            assert!(packs.contains(&size), "never a pack of {size}: {packs:?}");
        }
    }

    /// Kumsar's scarabs (#193) arrive in swarms of 8 to 12, never alone;
    /// its other kinds come as usual.
    #[test]
    fn scarabs_arrive_in_swarms() {
        let dunes = Realms::shipped().spec(RealmId::Sunscar).clone();
        let mut swarms = Vec::new();
        for seed in 1..=10 {
            for order in orders_over(&dunes, 60.0, 0, seed) {
                match order {
                    SpawnOrder::Pack { kind, count, .. } => {
                        assert_eq!(kind, MonsterKind::Scarab);
                        swarms.push(count);
                    }
                    SpawnOrder::Monster { kind, .. } => {
                        assert_ne!(kind, MonsterKind::Scarab, "a lone scarab")
                    }
                    SpawnOrder::Dragon(_) => {}
                }
            }
        }
        assert!(swarms.len() > 5, "only {} swarms", swarms.len());
        assert!(swarms.iter().all(|count| (8..=12).contains(count)), "{swarms:?}");
    }

    #[test]
    fn a_pack_fits_in_what_room_the_cap_leaves() {
        let mut realm = snowfields();
        realm.stages.truncate(1);
        realm.stages[0].monsters = vec![(MonsterKind::SnowWolf, 1.0)];
        let mut director = Director::new(Pacing::shipped(), &realm, &Bestiary::shipped());
        let mut rng = TestRng(5);
        let cap = director.monster_cap();
        let orders = director.tick(1.0, cap - 2, &mut rng);
        assert_eq!(orders.len(), 1, "{orders:?}");
        assert!(matches!(orders[0], SpawnOrder::Pack { count: 1..=2, .. }), "{orders:?}");
        assert!(director.tick(2.0, cap + 1, &mut rng).is_empty(), "no room, no pack");
    }

    #[test]
    fn the_roster_is_every_kind_of_the_realm_in_order() {
        use MonsterKind::*;
        assert_eq!(Director::default().roster(), [Slime, Bat, Goblin, Boar, Drummer, Wyrmling]);
        let snow = Director::new(Pacing::shipped(), &snowfields(), &Bestiary::shipped());
        assert_eq!(snow.roster(), [FrostSlime, IceBat, SnowWolf, IceThrower, FrostSprite, Yeti]);
    }

    /// Regression: the woods have no pack hunter, so their waves draw the
    /// same as before packs of their own arrived (#191).
    #[test]
    fn the_woods_send_no_packs_of_their_own() {
        for seed in 1..=5 {
            let orders = orders_over(&woods(), 300.0, 0, seed);
            assert!(orders.iter().all(|order| !matches!(order, SpawnOrder::Pack { .. })));
        }
    }

    fn refused(edit: impl FnOnce(&mut Pacing)) -> String {
        let mut pacing = Pacing::shipped();
        edit(&mut pacing);
        let text = ron::ser::to_string(&pacing).unwrap();
        Pacing::from_ron(&text).expect_err("should be refused").0
    }

    #[test]
    fn malformed_files_are_refused_with_a_clear_error() {
        assert!(Pacing::from_ron("not ron at all").is_err());
        let typo = SHIPPED_PACING.replacen("first_wave_after", "first_wave", 1);
        assert!(Pacing::from_ron(&typo).unwrap_err().0.contains("first_wave"));

        assert!(refused(|p| p.max_waves_per_tick = 0).starts_with("max_waves_per_tick"));
        assert_eq!(refused(|p| p.spawn_interval.min = 0.0), "spawn_interval: min must be above 0, got 0");
        assert!(
            refused(|p| p.difficulty.plus_one_every = f32::NAN).starts_with("difficulty: plus_one_every")
        );
        assert!(refused(|p| p.monster_cap.max = 0).starts_with("monster_cap"));
        assert!(refused(|p| p.packs.chance = 1.5).starts_with("packs"));
    }

    /// Where monsters enter play is data; a file without the block, or
    /// with fields left out, plays exactly as the shipped one.
    #[test]
    fn spawning_is_data_with_the_old_numbers_as_defaults() {
        let pacing = Pacing::shipped();
        assert_eq!(pacing.spawning, Spawning::default());
        assert_eq!(
            Spawning::default(),
            Spawning {
                ring: (235.0, 280.0),
                horde_from: 60.0,
                horde_difficulty: 3.0,
                pack_spread: (8.0, 22.0),
                split_spread: (3.0, 10.0),
                elite_split_spread: (6.0, 24.0),
                leash: 420.0,
            }
        );

        // The shipped file without it.
        let start = SHIPPED_PACING.find("    // Where monsters enter play").expect("a spawning block");
        let text = format!("{})\n", &SHIPPED_PACING[..start]);
        assert!(!text.contains("spawning:") && !text.contains("leash"));
        // (The breather after it goes too, and is off when left out.)
        assert_eq!(
            Pacing::from_ron(&text),
            Ok(Pacing {
                breather: Breather::default(),
                tides: None,
                lure_spread: 0.0,
                trials: Trials::default(),
                bosses: BossGrowth::default(),
                ..pacing.clone()
            })
        );

        // A partial block keeps the shipped numbers it leaves out.
        let partial = SHIPPED_PACING
            .replacen("leash: 420.0,", "", 1)
            .replacen("horde_from: 60.0,", "", 1)
            .replacen("elite_split_spread: (6.0, 24.0),", "", 1);
        assert!(!partial.contains("leash:") && !partial.contains("horde_from:"));
        assert!(!partial.contains("elite_split_spread:"));
        assert_eq!(Pacing::from_ron(&partial), Ok(pacing));
    }

    #[test]
    fn spawning_numbers_are_checked() {
        assert_eq!(
            refused(|p| p.spawning.ring = (280.0, 235.0)),
            "spawning: ring must be (nearest, farthest), got (280, 235)"
        );
        assert_eq!(refused(|p| p.spawning.ring = (0.0, 235.0)), "spawning: ring must be above 0, got 0");
        assert!(refused(|p| p.spawning.pack_spread = (-1.0, 5.0)).starts_with("spawning: pack_spread"));
        assert!(refused(|p| p.spawning.split_spread = (9.0, 5.0)).starts_with("spawning: split_spread"));
        assert_eq!(
            refused(|p| p.spawning.elite_split_spread = (24.0, 6.0)),
            "spawning: elite_split_spread must be (nearest, farthest), got (24, 6)"
        );
        assert!(refused(|p| p.spawning.horde_difficulty = 0.0).starts_with("spawning: horde_difficulty"));
        assert!(refused(|p| p.spawning.horde_from = 300.0).starts_with("spawning: horde_from"));
        assert!(refused(|p| p.spawning.leash = 250.0).starts_with("spawning: leash"));
        assert!(refused(|p| p.spawning.leash = f32::NAN).starts_with("spawning: leash"));
        let typo = SHIPPED_PACING.replacen("leash:", "lash:", 1);
        assert!(Pacing::from_ron(&typo).unwrap_err().0.contains("lash"));
    }

    #[test]
    fn new_pacing_applies_mid_run() {
        let (mut director, mut rng) = (Director::default(), TestRng(2));
        director.tick(30.0, 0, &mut rng);
        let before = director.monster_cap();
        let mut pacing = Pacing::shipped();
        pacing.monster_cap.base += 10.0;
        director.set_pacing(pacing, &woods(), &Bestiary::shipped());
        assert_eq!(director.elapsed(), 30.0);
        assert_eq!(director.monster_cap(), before + 10);
    }
}
