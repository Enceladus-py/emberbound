//! The Hearth camp (#424): the walkable hub the game opens into. The hero
//! walks round the fire and talks to the people there; each opens one of
//! the screens (the Smith the Forge, the Quartermaster the equipment, ...),
//! and the realm gate starts a run through the hero screen.
//!
//! Who stands where, how they look, how many greetings each has and when
//! each shows are data: [`HubTable`] is read from `assets/data/hub.ron`.
//! What talking to each opens is the UI's (it knows the screens), and the
//! names and greetings are the lexicon's. Adding someone to the camp is a
//! [`NpcId`], a row in `hub.ron`, and their lines in the lexicon.
//!
//! The camp is menus only: nothing here runs in a run's gameplay step.

use serde::{Deserialize, Serialize};

use crate::profile::{HeroId, slug_id};
use crate::tuning::{TuningError, check_numbers};

slug_id! {
    /// Someone (or something) to talk to in the camp.
    NpcId {
        #[default]
        Smith => "smith",
        Quartermaster => "quartermaster",
        Alchemist => "alchemist",
        Tailor => "tailor",
        Chronicler => "chronicler",
        DragonKeeper => "dragon_keeper",
        RealmGate => "realm_gate",
    }
}

/// The most greeting lines an NPC may have (the lexicon has this many).
pub const MAX_GREETINGS: u8 = 3;

/// How an NPC is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NpcLook {
    /// A hero's figure, in their own colours.
    Hero(HeroId),
    /// The realm gate's stone arch.
    Gate,
}

/// One NPC's place and look.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NpcSpec {
    pub npc: NpcId,
    /// Camp units from the fire, x right, y up.
    pub at: (f32, f32),
    pub look: NpcLook,
    /// How many greeting lines it has, 1 to [`MAX_GREETINGS`].
    pub greetings: u8,
    /// Runs played before it shows (0: always).
    #[serde(default)]
    pub after_runs: u32,
}

/// The camp, as read from `assets/data/hub.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HubTable {
    pub npcs: Vec<NpcSpec>,
    /// How far the camp reaches from the fire each way.
    pub half_size: (f32, f32),
    /// Where the hero first stands.
    pub start: (f32, f32),
    /// How near the hero must stand to talk.
    pub reach: f32,
    /// The hero's walk, in camp units a second.
    pub speed: f32,
}

/// The shipped camp, embedded in every build.
pub const SHIPPED_HUB: &str = include_str!("../../../assets/data/hub.ron");

impl Default for HubTable {
    fn default() -> Self {
        Self::shipped()
    }
}

impl HubTable {
    /// The camp every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_HUB).unwrap_or_else(|error| panic!("assets/data/hub.ron: {error}"))
    }

    /// Reads and validates a camp file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let table: HubTable = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        table.validate()?;
        Ok(table)
    }

    /// Checks every NPC stands in the camp once, with 1 to 3 greetings.
    pub fn validate(&self) -> Result<(), TuningError> {
        let (w, h) = self.half_size;
        check_numbers(
            "hub",
            &[
                ("half_size.0", w, true),
                ("half_size.1", h, true),
                ("reach", self.reach, true),
                ("speed", self.speed, true),
            ],
        )?;
        for (index, spec) in self.npcs.iter().enumerate() {
            let name = format!("hub: {:?}", spec.npc);
            if self.npcs[..index].iter().any(|other| other.npc == spec.npc) {
                return Err(TuningError(format!("{name} is listed twice")));
            }
            if !(1..=MAX_GREETINGS).contains(&spec.greetings) {
                return Err(TuningError(format!("{name}: greetings must be 1 to {MAX_GREETINGS}")));
            }
            if !self.inside(spec.at) {
                return Err(TuningError(format!("{name}: stands outside the camp")));
            }
        }
        if !self.inside(self.start) {
            return Err(TuningError("hub: start is outside the camp".to_owned()));
        }
        Ok(())
    }

    fn inside(&self, (x, y): (f32, f32)) -> bool {
        x.is_finite() && y.is_finite() && x.abs() <= self.half_size.0 && y.abs() <= self.half_size.1
    }

    /// The NPCs shown to a player who has played `runs` runs.
    pub fn shown(&self, runs: u32) -> impl Iterator<Item = &NpcSpec> + '_ {
        self.npcs.iter().filter(move |spec| runs >= spec.after_runs)
    }

    /// `npc`'s place and look, if the camp has them.
    pub fn spec(&self, npc: NpcId) -> Option<&NpcSpec> {
        self.npcs.iter().find(|spec| spec.npc == npc)
    }

    /// The nearest NPC shown within reach of `at`, if any.
    pub fn in_reach(&self, at: (f32, f32), runs: u32) -> Option<NpcId> {
        let distance = |spec: &NpcSpec| ((spec.at.0 - at.0).powi(2) + (spec.at.1 - at.1).powi(2)).sqrt();
        self.shown(runs)
            .filter(|spec| distance(spec) <= self.reach)
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .map(|spec| spec.npc)
    }

    /// `at` moved by `step`, kept inside the camp.
    pub fn walk(&self, at: (f32, f32), step: (f32, f32)) -> (f32, f32) {
        let (w, h) = self.half_size;
        ((at.0 + step.0).clamp(-w, w), (at.1 + step.1).clamp(-h, h))
    }

    /// One step of `seconds` from `at` straight towards `npc` (tap to
    /// walk), stopping once in reach; `None` once there (or for an NPC the
    /// camp lacks).
    pub fn step_towards(&self, at: (f32, f32), npc: NpcId, seconds: f32) -> Option<(f32, f32)> {
        let spec = self.spec(npc)?;
        let (dx, dy) = (spec.at.0 - at.0, spec.at.1 - at.1);
        let distance = (dx * dx + dy * dy).sqrt();
        // Stop a little inside reach, not on top of them.
        let left = distance - self.reach * 0.6;
        if left <= 0.0 {
            return None;
        }
        let stride = (self.speed * seconds).min(left);
        Some(self.walk(at, (dx / distance * stride, dy / distance * stride)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_camp_loads_with_everyone() {
        let hub = HubTable::shipped();
        for &npc in NpcId::ALL {
            assert!(hub.spec(npc).is_some(), "{npc:?}");
        }
        assert_eq!(hub.in_reach(hub.start, 0), None, "the hero starts by the fire, talking to no one");
    }

    #[test]
    fn the_nearest_npc_in_reach_is_the_one_to_talk_to() {
        let hub = HubTable::shipped();
        let smith = hub.spec(NpcId::Smith).unwrap().at;
        assert_eq!(hub.in_reach((smith.0 + 10.0, smith.1), 0), Some(NpcId::Smith));
        assert_eq!(hub.in_reach((smith.0 + hub.reach + 1.0, smith.1), 0), None);
    }

    #[test]
    fn walking_stays_in_the_camp_and_tap_to_walk_arrives() {
        let hub = HubTable::shipped();
        assert_eq!(hub.walk((0.0, 0.0), (9_999.0, -9_999.0)), (hub.half_size.0, -hub.half_size.1));
        let mut at = hub.start;
        let mut steps = 0;
        while let Some(next) = hub.step_towards(at, NpcId::Chronicler, 1.0 / 60.0) {
            at = next;
            steps += 1;
            assert!(steps < 10_000, "never arrived");
        }
        assert_eq!(hub.in_reach(at, 0), Some(NpcId::Chronicler));
    }

    #[test]
    fn an_npc_is_a_row_of_data() {
        // A new keeper of the potions shop, placed by data alone, who shows
        // after the first run.
        let text = SHIPPED_HUB.replacen(
            "(npc: Alchemist, at: (-60.0, -95.0), look: Hero(Emberseer), greetings: 3),",
            "(npc: Alchemist, at: (200.0, 100.0), look: Gate, greetings: 1, after_runs: 1),",
            1,
        );
        let hub = HubTable::from_ron(&text).unwrap();
        let spec = hub.spec(NpcId::Alchemist).unwrap();
        assert_eq!((spec.at, spec.look, spec.greetings), ((200.0, 100.0), NpcLook::Gate, 1));
        assert_eq!(hub.in_reach((200.0, 100.0), 0), None, "not before the first run");
        assert_eq!(hub.in_reach((200.0, 100.0), 1), Some(NpcId::Alchemist));
    }

    #[test]
    fn a_bad_camp_is_refused() {
        let outside = SHIPPED_HUB.replacen("at: (-150.0, 50.0)", "at: (-999.0, 50.0)", 1);
        assert!(HubTable::from_ron(&outside).unwrap_err().0.contains("outside"));
        let mute = SHIPPED_HUB.replacen("greetings: 2),\n    ],", "greetings: 0),\n    ],", 1);
        assert!(HubTable::from_ron(&mute).is_err());
        let twice = SHIPPED_HUB.replacen("npc: Tailor", "npc: Smith", 1);
        assert!(HubTable::from_ron(&twice).unwrap_err().0.contains("twice"));
    }
}
