//! Scenario context: a fixed gameplay situation with expected results, run
//! headless and checked in CI. A scenario is RON:
//!
//! ```ron
//! (
//!     seed: 42,
//!     ticks: 3600,
//!     commands: [Hold(intent: (attack: true), ticks: 3600)],
//!     expect: [
//!         At(tick: 600, monsters_at_least: 5, only_monsters: ["Slime"]),
//!         At(tick: 300, until: 900, monsters_near: (kind: "Slime", within: 20.0, at_least: 2)),
//!         At(tick: 3600, hero_alive: true),
//!         Event(name: "run_end", outcome: "victory"),
//!         NoEvent(name: "run_end"),
//!     ],
//! )
//! ```
//!
//! A tick is one gameplay step (1/60 s of game time). The runner turns the
//! game at each tick into a [`Snapshot`]; this module decides whether an
//! expectation holds, without an engine.

use serde::{Deserialize, Serialize};

use crate::bestiary::MonsterKind;
use crate::command::Command;
use crate::forge::ForgeNode;
use crate::gear::GearId;
use crate::objective::Objective;
use crate::profile::{DragonId, HeroId, RealmId};
use crate::realm::Realms;
use crate::roster::WeaponId;

/// A situation to play and what must come of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scenario {
    /// The run's seed.
    pub seed: u64,
    /// Hero, dragon and realm for the run; the profile's default if absent.
    #[serde(default)]
    pub loadout: Option<(HeroId, DragonId, RealmId)>,
    /// The hero's weapon; their starting weapon if absent.
    #[serde(default)]
    pub weapon: Option<WeaponId>,
    /// The gear the hero wears into the run, one item a slot (given to the
    /// profile as a fixture); none if absent.
    #[serde(default)]
    pub gear: Vec<GearId>,
    /// The Forge nodes of the build the run starts with, e.g.
    /// `[HearthVigor, HearthRoot]` (given to the profile as its active build,
    /// a fixture, #423); none if absent.
    #[serde(default)]
    pub forge: Vec<ForgeNode>,
    /// The potions in the run's belt, slot by slot (given to the profile's
    /// satchel as a fixture, #421); none if absent.
    #[serde(default)]
    pub belt: Vec<crate::potions::PotionId>,
    /// The grudge the run starts with, e.g. `(kind: Bat, name: Kindar)`
    /// (given to the profile as a fixture, #559); none if absent.
    #[serde(default)]
    pub grudge: Option<crate::grudge::Grudge>,
    /// The shade whose stone stands in the run, e.g. `(weapon: Longsword,
    /// boon: WhettedEdge)` (#627); none if absent.
    #[serde(default)]
    pub shade: Option<crate::shade::Shade>,
    /// The animal's year the run passes in, e.g. `Leopard` (#624); none if
    /// absent.
    #[serde(default)]
    pub year: Option<crate::calendar::Year>,
    /// The run's objectives, in place of the ones its seed draws (so a
    /// scenario can test one kind whatever the draw); the draw if absent.
    #[serde(default)]
    pub objectives: Option<Vec<Objective>>,
    /// Bosses come after their kills alone, with their listed health and
    /// damage, however early it is: for scenarios about a boss, so they need
    /// not play the minutes before one (#596).
    #[serde(default)]
    pub boss_rush: bool,
    /// The only kinds of monster the realm sends, so a scenario that counts
    /// blows and kills keeps its foes as realms gain new ones (#598); all
    /// the realm's if absent.
    #[serde(default)]
    pub foes: Option<Vec<MonsterKind>>,
    /// How many ticks to play.
    pub ticks: u64,
    /// Played from the start of the run (see `command`).
    #[serde(default)]
    pub commands: Vec<Command>,
    #[serde(default)]
    pub expect: Vec<Expect>,
}

impl Scenario {
    /// Reads a scenario. Optional fields take a bare value (`hero_alive:
    /// true`, not `Some(true)`), and `At(tick: 600, ...)` needs no extra
    /// parentheses.
    ///
    /// The run it sets up is checked too (see [`Scenario::check`]), against
    /// the shipped realms, which scenarios play.
    pub fn from_ron(text: &str) -> Result<Self, ScenarioError> {
        use ron::extensions::Extensions;
        let scenario: Scenario = ron::Options::default()
            .with_default_extension(Extensions::IMPLICIT_SOME | Extensions::UNWRAP_VARIANT_NEWTYPES)
            .from_str(text)
            .map_err(ScenarioError::Parse)?;
        scenario.check(&Realms::shipped()).map_err(ScenarioError::Invalid)?;
        Ok(scenario)
    }

    /// The realm the run plays in.
    pub fn realm(&self) -> RealmId {
        self.loadout.map(|(_, _, realm)| realm).unwrap_or_default()
    }

    /// Checks the objectives it sets can be played: each one on its own
    /// ([`Objective::check`]), and an elite, a hunt or a purge names a kind
    /// of monster its realm's waves bring.
    pub fn check(&self, realms: &Realms) -> Result<(), String> {
        if self.belt.len() > crate::potions::BELT_SLOTS {
            return Err(format!(
                "belt: at most {} potions, found {}",
                crate::potions::BELT_SLOTS,
                self.belt.len()
            ));
        }
        let realm = realms.resolve(self.realm());
        let monsters = realms.spec(realm).monsters(false);
        for objective in self.objectives.iter().flatten() {
            objective.check().map_err(|error| format!("objectives: {error}"))?;
            if let Objective::Elite { kind, .. }
            | Objective::Hunter { kind, .. }
            | Objective::Purge { kind, .. }
            | Objective::Cache { kind, .. } = *objective
                && !monsters.contains(&kind)
            {
                return Err(format!(
                    "objectives: {objective:?} names {kind:?}, which {realm:?} never sends (it sends {monsters:?})"
                ));
            }
        }
        Ok(())
    }
}

/// Why a scenario was refused.
#[derive(Debug)]
pub enum ScenarioError {
    /// It is not a scenario's RON.
    Parse(ron::error::SpannedError),
    /// It reads, but sets up a run that can't be played as written.
    Invalid(String),
}

impl std::fmt::Display for ScenarioError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScenarioError::Parse(error) => write!(f, "{error}"),
            ScenarioError::Invalid(error) => f.write_str(error),
        }
    }
}

impl std::error::Error for ScenarioError {}

/// Something that must be true.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expect {
    /// The game at `tick` matches every field given.
    At(Box<Conditions>),
    /// An analytics event `name` (with this `outcome`, if given) happens,
    /// by `by_tick` if given, else by the end.
    Event {
        name: String,
        #[serde(default)]
        outcome: Option<String>,
        #[serde(default)]
        by_tick: Option<u64>,
    },
    /// No analytics event `name` happens in the whole scenario.
    NoEvent { name: String },
}

/// Conditions on the game at one tick; absent fields are not checked.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Conditions {
    pub tick: u64,
    /// If given, the conditions need only hold at one tick from `tick` to
    /// `until` (both included), not at `tick` itself.
    pub until: Option<u64>,
    /// `"MainMenu"`, `"InRun"`, `"GameOver"`, `"Victory"`, ...
    pub screen: Option<String>,
    /// `"Fighting"`, `"ChoosingBoon"`, `"Paused"`.
    pub phase: Option<String>,
    pub hero_alive: Option<bool>,
    pub hero_health_at_least: Option<f32>,
    pub hero_health_at_most: Option<f32>,
    pub level_at_least: Option<u32>,
    pub kills_at_least: Option<u32>,
    pub kills_at_most: Option<u32>,
    pub dragons_slain_at_least: Option<u32>,
    /// Whether the realm's whole boss chain has fallen (#358).
    pub cleared: Option<bool>,
    pub monsters_at_least: Option<usize>,
    pub monsters_at_most: Option<usize>,
    /// Every lesser monster alive is one of these kinds (`"Slime"`, ...).
    pub only_monsters: Option<Vec<String>>,
    /// How many bosses (elder dragons and the like) are in the valley.
    pub dragons: Option<usize>,
    /// Every boss in the valley is one of these kinds (`"YetiChieftain"`,
    /// ...).
    pub only_dragons: Option<Vec<String>>,
    /// Some boss in the valley is down to this share of its health or
    /// less (`0.3`: at most 30%), e.g. into a last phase.
    pub dragon_health_at_most: Option<f32>,
    /// How many pillars of ice walls stand (Buzkar's Frost shaman).
    pub ice_walls_at_least: Option<usize>,
    /// How many of the run's objectives are done.
    pub objectives_done_at_least: Option<u32>,
    pub objectives_done_at_most: Option<u32>,
    /// The share of their speed the hero walks at: 1.0, or less while
    /// chilled (a frost slime's ice, a frost breath) or in a blizzard.
    pub hero_pace_at_least: Option<f32>,
    pub hero_pace_at_most: Option<f32>,
    /// Whether the hero is poisoned (a dune scorpion's venom).
    pub hero_poisoned: Option<bool>,
    /// How many lesser monsters (of `kind`, if given) stand within
    /// `within` world units of the hero.
    pub monsters_near: Option<Near>,
    // Run variety: synergies
    /// Every synergy listed is awake (`"CometTrail"`, ...).
    pub synergies: Option<Vec<String>>,
    /// At most this many synergies are awake (0: none yet).
    pub synergies_at_most: Option<usize>,
    /// At least this many items of gear gathered in the field (#422).
    pub field_gear_at_least: Option<usize>,
    /// The dragon friend holds the power of just these meals, the oldest
    /// first (`"Slime"`, ...; #567).
    pub meals: Option<Vec<String>>,
    /// At least this much of the run's gold spent at the goblin merchant (#558).
    pub gold_spent_at_least: Option<u64>,
    /// At most this many pickups lie in water, among trees or on rock (#436).
    pub stranded_loot_at_most: Option<usize>,
    /// At least this many do: a check that a scenario strands some.
    pub stranded_loot_at_least: Option<usize>,
    /// Whether the grudge elite has come (#559).
    pub grudge_arrived: Option<bool>,
    /// Whether it has been beaten in this run.
    pub grudge_settled: Option<bool>,
    /// Whether the hero's own shade has risen (#627), and was beaten.
    pub shade_risen: Option<bool>,
    pub shade_beaten: Option<bool>,
    /// How many perfect dodges the hero has made (#555).
    pub perfect_dodges_at_least: Option<u32>,
    pub perfect_dodges_at_most: Option<u32>,
    /// How many foes were knocked into something (#556).
    pub crashes_at_least: Option<u32>,
    pub crashes_at_most: Option<u32>,
    /// How many dragon duets were struck (#557).
    pub duets_at_least: Option<u32>,
    /// How often the dragon friend picked the hero up (#591).
    pub rides_at_least: Option<u32>,
    /// How many pairs of lairs have opened since the run's first, at least
    /// (#610).
    pub lairs_opened_at_least: Option<u32>,
    /// How many lairs stand open.
    pub lairs_open: Option<usize>,
    pub rides_at_most: Option<u32>,
    /// The weather over the hero (`"Blizzard"`, ...; `""`: none; #608).
    pub weather: Option<String>,
    /// How often weather rolled in, at least.
    pub weather_risen_at_least: Option<u32>,
    /// The wild herds that came, and the foes they ran over (#633).
    pub herds_at_least: Option<u32>,
    pub trampled_at_least: Option<u32>,
    pub trampled_at_most: Option<u32>,
    /// The wishing tree's bargain in force (`"Gale"`, ...; `""`: none; #615).
    pub wish: Option<String>,
    /// How many ribbons were tied, at least.
    pub ribbons_tied_at_least: Option<u32>,
}

/// A count of the lesser monsters near the hero (see
/// [`Conditions::monsters_near`]).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Near {
    pub within: f32,
    pub kind: Option<String>,
    pub at_least: Option<usize>,
    pub at_most: Option<usize>,
}

/// The game at one tick, as expectations see it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Snapshot {
    pub tick: u64,
    pub screen: String,
    pub phase: Option<String>,
    /// The hero's health and maximum, if there is a hero.
    pub hero_health: Option<(f32, f32)>,
    pub level: u32,
    pub kills: u32,
    pub dragons_slain: u32,
    /// The realm's whole boss chain has fallen (#358).
    pub cleared: bool,
    /// The kind of every lesser monster alive.
    pub monsters: Vec<String>,
    /// How far from the hero each of `monsters` stands, in the same order
    /// (infinitely far without a hero).
    pub monster_distances: Vec<f32>,
    /// The share of their speed the hero walks at (1.0 unless chilled).
    pub hero_pace: f32,
    /// Whether the hero is poisoned.
    pub hero_poisoned: bool,
    /// The kind of every elder dragon in the valley.
    pub dragons: Vec<String>,
    /// The share of its health each of `dragons` has left, in the same
    /// order.
    pub dragon_health: Vec<f32>,
    /// How many pillars of ice walls stand.
    pub ice_walls: usize,
    /// How many of the run's objectives are done.
    pub objectives_done: u32,
    // Run variety: synergies
    /// The synergies awake (`"CometTrail"`, ...).
    pub synergies: Vec<String>,
    /// The items of gear gathered in the field this run (#422).
    pub field_gear: Vec<String>,
    /// The meals whose power the dragon friend holds (#567).
    pub meals: Vec<String>,
    /// The run's gold spent at the goblin merchant (#558).
    pub gold_spent: u64,
    /// How many pickups lie on tiles nobody can walk on (#436).
    pub stranded_loot: usize,
    /// Whether the grudge elite has come, and whether it was beaten (#559).
    pub grudge_arrived: bool,
    pub grudge_settled: bool,
    /// Whether the hero's own shade has risen, and was beaten (#627).
    pub shade_risen: bool,
    pub shade_beaten: bool,
    /// Perfect dodges made this run (#555).
    pub perfect_dodges: u32,
    /// Foes knocked into something (#556), and dragon duets (#557).
    pub crashes: u32,
    pub duets: u32,
    /// Rides on the dragon friend (#591).
    pub rides: u32,
    /// Pairs of lairs opened since the first, and the lairs open now (#610).
    pub lairs_opened: u32,
    pub lairs_open: usize,
    /// The weather over the hero, empty without any, and how often some
    /// rolled in (#608).
    pub weather: String,
    pub weather_risen: u32,
    pub herds: u32,
    pub trampled: u32,
    /// The bargain in force, empty without one, and the ribbons tied so far.
    pub wish: String,
    pub ribbons_tied: u32,
}

impl Conditions {
    /// What does not hold in `snapshot`, one line each; empty if all holds.
    pub fn failures(&self, snapshot: &Snapshot) -> Vec<String> {
        let mut failures = Vec::new();
        let mut check = |holds: bool, what: String| {
            if !holds {
                failures.push(what);
            }
        };
        let health = snapshot.hero_health.map(|(health, _)| health);
        if let Some(screen) = &self.screen {
            check(&snapshot.screen == screen, format!("screen is {}, expected {screen}", snapshot.screen));
        }
        if let Some(phase) = &self.phase {
            let actual = snapshot.phase.as_deref().unwrap_or("none");
            check(actual == phase, format!("phase is {actual}, expected {phase}"));
        }
        if let Some(alive) = self.hero_alive {
            let actual = health.is_some_and(|health| health > 0.0);
            check(actual == alive, format!("hero alive is {actual}, expected {alive}"));
        }
        if let Some(least) = self.hero_health_at_least {
            check(
                health.is_some_and(|h| h >= least),
                format!("hero health is {health:?}, expected >= {least}"),
            );
        }
        if let Some(most) = self.hero_health_at_most {
            check(
                health.is_some_and(|h| h <= most),
                format!("hero health is {health:?}, expected <= {most}"),
            );
        }
        let at_least = |actual: u32, least: Option<u32>, what: &str| {
            least
                .filter(|least| actual < *least)
                .map(|least| format!("{what} is {actual}, expected >= {least}"))
        };
        failures.extend(at_least(snapshot.level, self.level_at_least, "level"));
        failures.extend(at_least(snapshot.kills, self.kills_at_least, "kills"));
        failures.extend(at_least(snapshot.dragons_slain, self.dragons_slain_at_least, "dragons slain"));
        if let Some(cleared) = self.cleared.filter(|cleared| snapshot.cleared != *cleared) {
            failures.push(format!("cleared is {}, expected {cleared}", snapshot.cleared));
        }
        if let Some(most) = self.kills_at_most.filter(|most| snapshot.kills > *most) {
            failures.push(format!("kills is {}, expected <= {most}", snapshot.kills));
        }
        failures.extend(at_least(snapshot.objectives_done, self.objectives_done_at_least, "objectives done"));
        if let Some(most) = self.objectives_done_at_most.filter(|most| snapshot.objectives_done > *most) {
            failures.push(format!("objectives done is {}, expected <= {most}", snapshot.objectives_done));
        }
        let monsters = snapshot.monsters.len();
        if let Some(least) = self.monsters_at_least.filter(|least| monsters < *least) {
            failures.push(format!("monsters is {monsters}, expected >= {least}"));
        }
        if let Some(most) = self.monsters_at_most.filter(|most| monsters > *most) {
            failures.push(format!("monsters is {monsters}, expected <= {most}"));
        }
        if let Some(kinds) = &self.only_monsters {
            let mut others: Vec<&String> =
                snapshot.monsters.iter().filter(|kind| !kinds.contains(kind)).collect();
            others.sort();
            others.dedup();
            if !others.is_empty() {
                failures.push(format!("monsters include {others:?}, expected only {kinds:?}"));
            }
        }
        if let Some(dragons) = self.dragons.filter(|dragons| snapshot.dragons.len() != *dragons) {
            failures.push(format!("dragons are {:?}, expected {dragons}", snapshot.dragons));
        }
        if let Some(kinds) = &self.only_dragons
            && snapshot.dragons.iter().any(|kind| !kinds.contains(kind))
        {
            failures.push(format!("dragons are {:?}, expected only {kinds:?}", snapshot.dragons));
        }
        if let Some(most) = self.dragon_health_at_most
            && !snapshot.dragon_health.iter().any(|share| *share <= most)
        {
            failures.push(format!("boss health is {:?}, expected one <= {most}", snapshot.dragon_health));
        }
        if let Some(least) = self.ice_walls_at_least.filter(|least| snapshot.ice_walls < *least) {
            failures.push(format!("ice walls are {}, expected >= {least}", snapshot.ice_walls));
        }
        let pace = snapshot.hero_pace;
        if let Some(least) = self.hero_pace_at_least.filter(|least| pace < *least) {
            failures.push(format!("hero pace is {pace}, expected >= {least}"));
        }
        if let Some(most) = self.hero_pace_at_most.filter(|most| pace > *most) {
            failures.push(format!("hero pace is {pace}, expected <= {most}"));
        }
        if let Some(poisoned) = self.hero_poisoned.filter(|poisoned| *poisoned != snapshot.hero_poisoned) {
            failures.push(format!("hero poisoned is {}, expected {poisoned}", snapshot.hero_poisoned));
        }
        // Run variety: synergies
        if let Some(wanted) = &self.synergies {
            let asleep: Vec<&String> =
                wanted.iter().filter(|name| !snapshot.synergies.contains(name)).collect();
            if !asleep.is_empty() {
                failures.push(format!("synergies are {:?}, expected {asleep:?} awake", snapshot.synergies));
            }
        }
        if let Some(most) = self.synergies_at_most.filter(|most| snapshot.synergies.len() > *most) {
            failures.push(format!("synergies are {:?}, expected at most {most}", snapshot.synergies));
        }
        if let Some(meals) = self.meals.as_ref().filter(|meals| **meals != snapshot.meals) {
            failures.push(format!("the dragon holds {:?}, expected {meals:?}", snapshot.meals));
        }
        if let Some(least) = self.field_gear_at_least.filter(|least| snapshot.field_gear.len() < *least) {
            failures.push(format!("gear gathered is {:?}, expected at least {least}", snapshot.field_gear));
        }
        for (what, wanted, is) in [
            ("grudge_arrived", self.grudge_arrived, snapshot.grudge_arrived),
            ("grudge_settled", self.grudge_settled, snapshot.grudge_settled),
            ("shade_risen", self.shade_risen, snapshot.shade_risen),
            ("shade_beaten", self.shade_beaten, snapshot.shade_beaten),
        ] {
            if wanted.is_some_and(|wanted| wanted != is) {
                failures.push(format!("{what} is {is}, expected {}", !is));
            }
        }
        if let Some(least) = self.gold_spent_at_least.filter(|least| snapshot.gold_spent < *least) {
            failures.push(format!("gold spent is {}, expected at least {least}", snapshot.gold_spent));
        }
        let stranded = snapshot.stranded_loot;
        if let Some(most) = self.stranded_loot_at_most.filter(|most| stranded > *most) {
            failures.push(format!("{stranded} pickups lie out of reach, expected at most {most}"));
        }
        if let Some(least) = self.stranded_loot_at_least.filter(|least| stranded < *least) {
            failures.push(format!("{stranded} pickups lie out of reach, expected at least {least}"));
        }
        failures.extend(at_least(snapshot.crashes, self.crashes_at_least, "crashes"));
        failures.extend(at_least(snapshot.duets, self.duets_at_least, "duets"));
        failures.extend(at_least(snapshot.lairs_opened, self.lairs_opened_at_least, "pairs of lairs opened"));
        if let Some(open) = self.lairs_open.filter(|open| snapshot.lairs_open != *open) {
            failures.push(format!("{} lairs are open, expected {open}", snapshot.lairs_open));
        }
        failures.extend(at_least(snapshot.weather_risen, self.weather_risen_at_least, "times weather rose"));
        failures.extend(at_least(snapshot.herds, self.herds_at_least, "herds"));
        failures.extend(at_least(snapshot.trampled, self.trampled_at_least, "foes trampled"));
        if let Some(most) = self.trampled_at_most.filter(|&most| snapshot.trampled > most) {
            failures.push(format!("foes trampled is {}, expected <= {most}", snapshot.trampled));
        }
        if let Some(weather) = self.weather.as_ref().filter(|weather| **weather != snapshot.weather) {
            failures.push(format!("weather is {:?}, expected {weather:?}", snapshot.weather));
        }
        failures.extend(at_least(snapshot.ribbons_tied, self.ribbons_tied_at_least, "ribbons tied"));
        if let Some(wish) = self.wish.as_ref().filter(|wish| **wish != snapshot.wish) {
            failures.push(format!("wish is {:?}, expected {wish:?}", snapshot.wish));
        }
        failures.extend(at_least(snapshot.rides, self.rides_at_least, "rides"));
        if let Some(most) = self.rides_at_most.filter(|most| snapshot.rides > *most) {
            failures.push(format!("rides is {}, expected <= {most}", snapshot.rides));
        }
        if let Some(most) = self.crashes_at_most.filter(|most| snapshot.crashes > *most) {
            failures.push(format!("crashes is {}, expected <= {most}", snapshot.crashes));
        }
        failures.extend(at_least(snapshot.perfect_dodges, self.perfect_dodges_at_least, "perfect dodges"));
        if let Some(most) = self.perfect_dodges_at_most.filter(|most| snapshot.perfect_dodges > *most) {
            failures.push(format!("perfect dodges is {}, expected <= {most}", snapshot.perfect_dodges));
        }
        if let Some(near) = &self.monsters_near {
            let count = snapshot
                .monsters
                .iter()
                .zip(&snapshot.monster_distances)
                .filter(|(kind, distance)| {
                    near.kind.as_ref().is_none_or(|wanted| wanted == *kind) && **distance <= near.within
                })
                .count();
            let what = near.kind.as_deref().unwrap_or("monsters");
            if let Some(least) = near.at_least.filter(|least| count < *least) {
                failures.push(format!("{count} {what} within {}, expected >= {least}", near.within));
            }
            if let Some(most) = near.at_most.filter(|most| count > *most) {
                failures.push(format!("{count} {what} within {}, expected <= {most}", near.within));
            }
        }
        failures
    }
}

/// An analytics event as the runner saw it: its name and `outcome`, if any.
#[derive(Debug, Clone, PartialEq)]
pub struct SeenEvent {
    pub tick: u64,
    pub name: String,
    pub outcome: Option<String>,
}

impl Expect {
    /// For an event expectation: what is wrong with the events of a whole
    /// scenario, if anything. `None` for [`Expect::At`].
    pub fn event_failure(&self, events: &[SeenEvent]) -> Option<String> {
        match self {
            Expect::At(_) => None,
            Expect::Event { name, outcome, by_tick } => {
                let found = events.iter().any(|event| {
                    &event.name == name
                        && outcome.as_ref().is_none_or(|outcome| event.outcome.as_ref() == Some(outcome))
                        && by_tick.is_none_or(|by| event.tick <= by)
                });
                let seen: Vec<String> = events
                    .iter()
                    .filter(|event| &event.name == name)
                    .map(|event| format!("{} at tick {} ({:?})", event.name, event.tick, event.outcome))
                    .collect();
                (!found)
                    .then(|| format!("expected event {name} {outcome:?} by tick {by_tick:?}; saw {seen:?}"))
            }
            Expect::NoEvent { name } => events
                .iter()
                .find(|event| &event.name == name)
                .map(|event| format!("unexpected event {name} at tick {} ({:?})", event.tick, event.outcome)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> Snapshot {
        Snapshot {
            tick: 600,
            screen: "InRun".into(),
            phase: Some("Fighting".into()),
            hero_health: Some((40.0, 100.0)),
            level: 3,
            kills: 12,
            dragons_slain: 0,
            cleared: false,
            monsters: vec!["Slime".into(), "Slime".into(), "Bat".into()],
            monster_distances: vec![10.0, 30.0, 12.0],
            hero_pace: 1.0,
            hero_poisoned: false,
            dragons: vec![],
            dragon_health: vec![],
            ice_walls: 0,
            objectives_done: 1,
            synergies: vec![],
            field_gear: vec![],
            meals: vec![],
            gold_spent: 0,
            stranded_loot: 0,
            grudge_arrived: false,
            grudge_settled: false,
            shade_risen: false,
            shade_beaten: false,
            perfect_dodges: 0,
            crashes: 0,
            duets: 0,
            rides: 0,
            lairs_opened: 0,
            lairs_open: 2,
            weather: String::new(),
            weather_risen: 0,
            herds: 0,
            trampled: 0,
            wish: String::new(),
            ribbons_tied: 0,
        }
    }

    #[test]
    fn the_grudge_is_checked_both_ways() {
        let come = Snapshot { grudge_arrived: true, ..snapshot() };
        let wanted = |arrived, settled| Conditions {
            grudge_arrived: Some(arrived),
            grudge_settled: Some(settled),
            ..Default::default()
        };
        assert!(wanted(true, false).failures(&come).is_empty());
        assert_eq!(wanted(false, true).failures(&come).len(), 2);
    }

    // Run variety: synergies
    #[test]
    fn awake_synergies_are_checked_by_name() {
        let awake = Snapshot { synergies: vec!["CometTrail".into(), "Bloodmoon".into()], ..snapshot() };
        let wanted = |names: &[&str]| Conditions {
            synergies: Some(names.iter().map(|name| name.to_string()).collect()),
            ..Default::default()
        };
        assert!(wanted(&["Bloodmoon"]).failures(&awake).is_empty());
        assert_eq!(
            wanted(&["LastLight"]).failures(&awake),
            ["synergies are [\"CometTrail\", \"Bloodmoon\"], expected [\"LastLight\"] awake"]
        );
        let none = Conditions { synergies_at_most: Some(0), ..Default::default() };
        assert!(none.failures(&snapshot()).is_empty());
        assert_eq!(none.failures(&awake).len(), 1);
    }

    /// Buzkar's later bosses (#192): a boss's health share and the ice
    /// walls standing are checked.
    #[test]
    fn boss_health_and_ice_walls_are_checked() {
        let fight = Snapshot {
            dragons: vec!["FrostDrakeTrue".into()],
            dragon_health: vec![0.25],
            ice_walls: 5,
            ..snapshot()
        };
        let conditions = |most, least| Conditions {
            dragon_health_at_most: most,
            ice_walls_at_least: least,
            ..Default::default()
        };
        assert!(conditions(Some(0.3), Some(5)).failures(&fight).is_empty());
        assert_eq!(
            conditions(Some(0.2), Some(6)).failures(&fight),
            ["boss health is [0.25], expected one <= 0.2", "ice walls are 5, expected >= 6"]
        );
        assert_eq!(conditions(Some(1.0), None).failures(&snapshot()).len(), 1, "no boss, no share");
    }

    #[test]
    fn the_pace_and_the_monsters_near_the_hero_are_checked() {
        let near = |kind: Option<&str>, within, at_least, at_most| Conditions {
            monsters_near: Some(Near { within, kind: kind.map(Into::into), at_least, at_most }),
            ..Default::default()
        };
        assert!(near(None, 12.0, Some(2), Some(2)).failures(&snapshot()).is_empty());
        assert!(near(Some("Slime"), 12.0, Some(1), Some(1)).failures(&snapshot()).is_empty());
        assert_eq!(
            near(Some("Slime"), 40.0, None, Some(1)).failures(&snapshot()),
            ["2 Slime within 40, expected <= 1"]
        );
        assert_eq!(near(Some("Bat"), 5.0, Some(1), None).failures(&snapshot()).len(), 1);
        let chilled = Snapshot { hero_pace: 0.65, ..snapshot() };
        let slowed = Conditions { hero_pace_at_most: Some(0.7), ..Default::default() };
        assert!(slowed.failures(&chilled).is_empty());
        assert_eq!(slowed.failures(&snapshot()), ["hero pace is 1, expected <= 0.7"]);
        let poisoned = Conditions { hero_poisoned: Some(true), ..Default::default() };
        assert_eq!(poisoned.failures(&snapshot()), ["hero poisoned is false, expected true"]);
        assert!(poisoned.failures(&Snapshot { hero_poisoned: true, ..snapshot() }).is_empty());
        let brisk = Conditions { hero_pace_at_least: Some(1.0), ..Default::default() };
        assert_eq!(brisk.failures(&chilled).len(), 1);
        let scenario = Scenario::from_ron(
            r#"(seed: 1, ticks: 9, expect: [
                At(tick: 3, until: 9, hero_pace_at_most: 0.7, monsters_near: (kind: "SnowWolf", within: 25.0, at_least: 3)),
            ])"#,
        )
        .unwrap();
        let Expect::At(conditions) = &scenario.expect[0] else { panic!() };
        assert_eq!((conditions.tick, conditions.until), (3, Some(9)));
        assert_eq!(conditions.monsters_near.as_ref().unwrap().at_least, Some(3));
    }

    #[test]
    fn conditions_that_hold_report_nothing() {
        let conditions = Conditions {
            tick: 600,
            screen: Some("InRun".into()),
            phase: Some("Fighting".into()),
            hero_alive: Some(true),
            hero_health_at_least: Some(40.0),
            hero_health_at_most: Some(99.0),
            level_at_least: Some(3),
            kills_at_least: Some(12),
            kills_at_most: Some(12),
            monsters_at_least: Some(3),
            monsters_at_most: Some(3),
            only_monsters: Some(vec!["Slime".into(), "Bat".into()]),
            dragons: Some(0),
            objectives_done_at_least: Some(1),
            objectives_done_at_most: Some(1),
            ..Default::default()
        };
        assert_eq!(conditions.failures(&snapshot()), Vec::<String>::new());
    }

    #[test]
    fn each_broken_condition_is_reported() {
        let conditions = Conditions {
            screen: Some("Victory".into()),
            hero_alive: Some(false),
            level_at_least: Some(4),
            monsters_at_most: Some(2),
            only_monsters: Some(vec!["Slime".into()]),
            dragons: Some(1),
            objectives_done_at_least: Some(2),
            ..Default::default()
        };
        let failures = conditions.failures(&snapshot());
        assert_eq!(failures.len(), 7, "{failures:#?}");
        assert!(failures.iter().any(|f| f.contains("objectives done is 1, expected >= 2")), "{failures:#?}");
        let most = Conditions { objectives_done_at_most: Some(0), ..Default::default() };
        assert_eq!(most.failures(&snapshot()).len(), 1);
        assert!(failures.iter().any(|f| f.contains("[\"Bat\"]")), "{failures:#?}");
    }

    #[test]
    fn bosses_can_be_checked_by_kind() {
        let only = |kinds: &[&str]| Conditions {
            only_dragons: Some(kinds.iter().map(|kind| kind.to_string()).collect()),
            ..Default::default()
        };
        let fighting = Snapshot { dragons: vec!["YetiChieftain".into()], ..snapshot() };
        assert_eq!(only(&["YetiChieftain"]).failures(&fighting), Vec::<String>::new());
        assert_eq!(only(&["YetiChieftain"]).failures(&snapshot()), Vec::<String>::new(), "none is fine");
        let failures = only(&["MossWyrm"]).failures(&fighting);
        assert_eq!(failures, ["dragons are [\"YetiChieftain\"], expected only [\"MossWyrm\"]"]);
    }

    #[test]
    fn events_are_checked_by_name_outcome_and_tick() {
        let events = vec![
            SeenEvent { tick: 2, name: "run_start".into(), outcome: None },
            SeenEvent { tick: 900, name: "run_end".into(), outcome: Some("fallen".into()) },
        ];
        let event = |name: &str, outcome: Option<&str>, by_tick| Expect::Event {
            name: name.into(),
            outcome: outcome.map(Into::into),
            by_tick,
        };
        assert_eq!(event("run_end", Some("fallen"), None).event_failure(&events), None);
        assert!(event("run_end", Some("victory"), None).event_failure(&events).is_some());
        assert!(event("run_end", None, Some(600)).event_failure(&events).is_some(), "too late");
        assert!(
            Expect::NoEvent { name: "run_end".into() }.event_failure(&events).unwrap().contains("tick 900")
        );
        assert_eq!(Expect::NoEvent { name: "boon_picked".into() }.event_failure(&events), None);
    }

    #[test]
    fn scenarios_read_from_ron_with_defaults() {
        let scenario = Scenario::from_ron(
            r#"(
                seed: 42,
                loadout: (Warrior, Cinder, Emberwood),
                ticks: 3600,
                commands: [Hold(intent: (attack: true), ticks: 3600)],
                expect: [
                    At(tick: 600, monsters_at_least: 5, only_monsters: ["Slime"]),
                    Event(name: "run_end", outcome: "victory"),
                    NoEvent(name: "boon_picked"),
                ],
            )"#,
        )
        .unwrap();
        assert_eq!(scenario.seed, 42);
        assert_eq!(scenario.commands.len(), 1);
        let Expect::At(conditions) = &scenario.expect[0] else { panic!() };
        assert_eq!((conditions.tick, conditions.monsters_at_least), (600, Some(5)));
        assert_eq!(conditions.hero_alive, None);
        assert!(Scenario::from_ron("(seed: 1, ticks: 1, commands: [], expect: []) junk").is_err());
        assert_eq!(scenario.objectives, None, "the run's own draw");
    }

    #[test]
    fn a_scenario_can_set_the_runs_objectives() {
        let scenario = Scenario::from_ron(
            "(seed: 1, ticks: 1, objectives: [Shrine(at: (3, -4), seconds: 10, radius: 40.0), Keen(count: 5)])",
        )
        .unwrap();
        assert_eq!(
            scenario.objectives,
            Some(vec![
                Objective::Shrine { at: (3, -4), seconds: 10, radius: 40.0 },
                Objective::Keen { count: 5 }
            ])
        );
    }

    /// Every committed scenario reads and sets up a run that can be played
    /// (`every_scenario_passes`, in the app, then plays them).
    #[test]
    fn every_committed_scenario_reads() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scenarios");
        let mut read = 0;
        for entry in std::fs::read_dir(&dir).expect("scenarios/") {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "ron") {
                let text = std::fs::read_to_string(&path).unwrap();
                Scenario::from_ron(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
                read += 1;
            }
        }
        assert!(read >= 3, "{read}");
    }

    #[test]
    fn objectives_a_run_cannot_play_are_refused_on_load() {
        let refused = |objectives: &str, loadout: &str| {
            let text = format!("(seed: 1, ticks: 1, {loadout} objectives: [{objectives}])");
            match Scenario::from_ron(&text) {
                Err(ScenarioError::Invalid(error)) => error,
                other => panic!("{objectives}: {other:?}"),
            }
        };
        assert!(refused("Keen(count: 0)", "").contains("goal is 0"), "done before it starts");
        assert!(refused("Hunter(kind: Slime, count: 0)", "").contains("goal is 0"));
        assert!(
            refused("Beacons(at: ((1, 1), (2, 2), (3, 3), (4, 4)), count: 5)", "")
                .contains("at most 4 beacons")
        );
        let wrong_realm = refused("Hunter(kind: Leech, count: 3)", "");
        assert!(wrong_realm.contains("Leech") && wrong_realm.contains("Emberwood"), "{wrong_realm}");
        assert!(
            refused("Elite(kind: Slime, quirk: Swift)", "loadout: (Warrior, Cinder, Marsh),")
                .contains("Marsh")
        );
        assert!(refused("Purge(kind: Leech, count: 3, minutes: 4)", "").contains("Leech"));
        assert!(refused("Purge(kind: Slime, count: 3, minutes: 0)", "").contains("minutes"));
        assert!(refused("Cull(at: (9, 0), radius: 0.0, count: 3)", "").contains("radius"));
        // The same kinds are fine where the realm sends them.
        let marsh = "(seed: 1, ticks: 1, loadout: (Warrior, Cinder, Marsh), objectives: [Hunter(kind: Leech, count: 3)])";
        assert!(Scenario::from_ron(marsh).is_ok());
        assert!(
            Scenario::from_ron("(seed: 1, ticks: 1, objectives: [Elite(kind: Wyrmling, quirk: Swift)])")
                .is_ok(),
            "a kind that comes only after a boss falls is still the realm's"
        );
        assert!(matches!(Scenario::from_ron("(seed: 1, ticks: 1) junk"), Err(ScenarioError::Parse(_))));
    }
}
