//! Command context: every state change a player, a debug tool, a replay or a
//! test can ask of the game, as plain serialisable data.
//!
//! Commands are written as RON ([`to_ron`] / [`from_ron`]), the format the
//! harness uses for replays, scenarios and tuning data alike:
//!
//! ```ron
//! [
//!     StartRun(seed: Some(42)),
//!     Hold(intent: (movement: (1.0, 0.0), attack: true), ticks: 120),
//!     ChooseBoon(index: 0),
//!     SpawnHorde(count: 50),
//! ]
//! ```

use serde::{Deserialize, Serialize};
use simharness::{TimedCommand, Timing};

use crate::boons::Boon;
use crate::forge::ForgeNode;
use crate::gear::{GearId, Slot};
use crate::potions::PotionId;
use crate::profile::{DragonId, HeroId, RealmId};
use crate::roster::WeaponId;

/// A point or direction in world units, `(x, y)`.
pub type Point = (f32, f32);

/// What the player asks of the hero for one gameplay tick. Every field is
/// optional in RON and defaults to "nothing".
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Intent {
    /// Desired movement, length `0..=1`.
    pub movement: Point,
    /// Attack is held down.
    pub attack: bool,
    /// Dash is pressed.
    pub dash: bool,
    /// Where the sword is deliberately aimed (unit vector); `None` leaves
    /// the aim to aim assist and facing.
    pub aim: Option<Point>,
}

/// One thing to do to the game.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Command {
    /// The player's input for one tick.
    Intent(Intent),
    /// The same input held for `ticks` ticks (run-length encoded [`Command::Intent`]).
    Hold {
        intent: Intent,
        ticks: u32,
    },
    /// No input for `ticks` ticks.
    Wait {
        ticks: u32,
    },
    /// Take the boon at `index` (0-based) of the current offer.
    ChooseBoon {
        index: usize,
    },
    /// Trade the current offer for a fresh one, if the run has a reroll
    /// left (`Progression::rerolls` a run).
    RerollBoons,
    /// Strike the boon at `index` (0-based) of the current offer from the
    /// rest of the run, and deal a fresh card in its place, if the run has
    /// a banish left (`Progression::banishes` a run).
    BanishBoon {
        index: usize,
    },
    Pause,
    Resume,
    /// On the pause screen: trade the run's open objective at `index` (0-based)
    /// for another in the next gameplay step, if a boss's fall has left a swap
    /// (`ObjectiveRules::swaps`).
    SwapObjective {
        index: usize,
    },
    /// Pick the hero, weapon, dragon and realm for the next run. Without a
    /// weapon (or with one from another hero's armory) the hero takes their
    /// starting weapon.
    SetLoadout {
        hero: HeroId,
        #[serde(default)]
        weapon: Option<WeaponId>,
        dragon: DragonId,
        realm: RealmId,
    },
    /// Pick the Ember Trial for the next run (0: a plain run). A run plays
    /// at most the hardest trial open in its realm.
    SetTrial {
        trial: u32,
    },
    /// Wear an owned `item` in `slot` from the next run on, or empty the
    /// slot with `None`. Ignored for an item not owned or worn elsewhere.
    Equip {
        slot: Slot,
        item: Option<GearId>,
    },
    /// Put `potion` in belt `slot` (0-based) for the next runs, or empty the
    /// slot with `None` (#421). A run's belt only holds potions the satchel
    /// has.
    SetBelt {
        slot: usize,
        potion: Option<PotionId>,
    },
    /// Make Forge build `slot` (0-based) the one runs start with (#423);
    /// free, and only between runs.
    SetForge {
        slot: usize,
    },
    /// Buy the next Forge point with gold (#435), for every build.
    BuyForgePoint,
    /// Take `node` into the active Forge build, if it is linked to an owned
    /// node and enough points are free.
    TakeForgeNode {
        node: ForgeNode,
    },
    /// Give `node` of the active Forge build back for its points.
    GiveBackForgeNode {
        node: ForgeNode,
    },
    /// Empty the active Forge build: all its points are free again.
    ResetForge,
    /// Sell a copy of `item` for its sell gold (#422), between runs. Never
    /// the last copy of an item worn.
    SellGear {
        item: GearId,
    },
    /// Sell every Common copy but one of each item, between runs.
    SellCommons,
    /// Start a run; `None` seeds it from the clock.
    StartRun {
        seed: Option<u64>,
    },
    /// On the death screen: pay the run's revive price in gold and get back up.
    Revive,
    /// On the death screen: take the fall, and the run ends.
    GiveUp,
    /// On the pause screen: leave the run. It ends as a fall would (a win,
    /// once the realm is cleared), with its gold paid and no revive offered,
    /// on the end screen.
    LeaveRun,

    // Debug commands: play-testing shortcuts, scenarios and tests.
    /// Put `amount` gold in the profile's wallet (to try the revive).
    GrantGold {
        amount: u64,
    },
    /// Hand the hero `amount` embers (experience).
    GrantEmbers {
        amount: u32,
    },
    /// Strike down every lesser monster.
    SmiteMonsters,
    /// Strike down every elder dragon (and every Hydra head or stump).
    SmiteDragon,
    /// Fill the hero's health.
    Heal,
    /// Put `item` in the profile's gear, to wear with [`Command::Equip`].
    GrantGear {
        item: GearId,
    },
    /// Put one `potion` in the profile's satchel, free.
    GrantPotion {
        potion: PotionId,
    },
    /// Give the hero `boon` without an offer.
    GrantBoon {
        boon: Boon,
    },
    /// Add `count` monsters around the hero, the kinds of the run's realm in turn.
    SpawnHorde {
        count: u32,
    },
    /// Bring the realm's weather in now (#608), unless a boss is out.
    BringWeather,
    /// Have the next wishing tree stand now, if no boss is out (#615).
    PlantTree,
    /// Have the balbal of the hero who fell last stand now (#627).
    SetBalbal,
    /// Have a wild herd come now (#633), unless the hero is badly hurt or a
    /// tide runs.
    CallHerd,
    /// Move the hero to `pos`.
    Teleport {
        pos: Point,
    },
    /// Set the hero's health to `value` (at least 1, at most their maximum).
    SetHealth {
        value: f32,
    },
    /// Deal `amount` damage to the hero as a blow, so armour and the
    /// defensive boons apply as they do to a monster's hit (an untouchable
    /// hero takes nothing). Like any blow it takes at least 1 health.
    Hurt {
        amount: f32,
    },
}

impl Command {
    /// Debug commands change the game in ways a player cannot.
    pub fn is_debug(&self) -> bool {
        matches!(
            self,
            Command::GrantEmbers { .. }
                | Command::GrantGold { .. }
                | Command::SmiteMonsters
                | Command::SmiteDragon
                | Command::Heal
                | Command::GrantBoon { .. }
                | Command::GrantGear { .. }
                | Command::GrantPotion { .. }
                | Command::SpawnHorde { .. }
                | Command::BringWeather
                | Command::PlantTree
                | Command::SetBalbal
                | Command::CallHerd
                | Command::Teleport { .. }
                | Command::SetHealth { .. }
                | Command::Hurt { .. }
        )
    }
}

impl TimedCommand for Command {
    type Input = Intent;

    fn timing(&self) -> Option<Timing<Intent>> {
        match *self {
            Command::Intent(intent) => Some(Timing::Tick(intent)),
            Command::Hold { intent, ticks } => Some(Timing::Hold { input: intent, ticks }),
            Command::Wait { ticks } => Some(Timing::Wait { ticks }),
            _ => None,
        }
    }

    fn timed(timing: Timing<Intent>) -> Self {
        match timing {
            Timing::Tick(intent) => Command::Intent(intent),
            Timing::Hold { input, ticks } => Command::Hold { intent: input, ticks },
            Timing::Wait { ticks } => Command::Wait { ticks },
        }
    }
}

/// Writes `commands` as pretty RON, one command per line.
pub fn to_ron(commands: &[Command]) -> String {
    let config = ron::ser::PrettyConfig::new().depth_limit(1);
    ron::ser::to_string_pretty(commands, config).expect("commands always serialise")
}

/// Reads a RON list of commands, as written by [`to_ron`] or by hand.
pub fn from_ron(text: &str) -> Result<Vec<Command>, ron::error::SpannedError> {
    ron::from_str(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_command() -> Vec<Command> {
        let intent = Intent { movement: (0.6, -0.8), attack: true, dash: true, aim: Some((0.0, 1.0)) };
        vec![
            Command::Intent(intent),
            Command::Intent(Intent::default()),
            Command::Hold { intent, ticks: 90 },
            Command::Wait { ticks: 30 },
            Command::ChooseBoon { index: 2 },
            Command::RerollBoons,
            Command::BanishBoon { index: 1 },
            Command::Pause,
            Command::Resume,
            Command::SwapObjective { index: 1 },
            Command::SetLoadout {
                hero: HeroId::Ranger,
                weapon: Some(WeaponId::Glaive),
                dragon: DragonId::Volta,
                realm: RealmId::Marsh,
            },
            Command::SetLoadout {
                hero: HeroId::Warrior,
                weapon: None,
                dragon: DragonId::Cinder,
                realm: RealmId::Emberwood,
            },
            Command::Equip { slot: Slot::Boots, item: Some(GearId::SwiftBoots) },
            Command::Equip { slot: Slot::Ring, item: None },
            Command::SetBelt { slot: 2, potion: Some(PotionId::FuryFlask) },
            Command::SetBelt { slot: 0, potion: None },
            Command::SetForge { slot: 2 },
            Command::BuyForgePoint,
            Command::TakeForgeNode { node: ForgeNode::GlassEmber },
            Command::GiveBackForgeNode { node: ForgeNode::GlassEmber },
            Command::ResetForge,
            Command::SellGear { item: GearId::IronBand },
            Command::SellCommons,
            Command::GrantPotion { potion: PotionId::LodestoneDust },
            Command::StartRun { seed: Some(u64::MAX) },
            Command::StartRun { seed: None },
            Command::Revive,
            Command::GiveUp,
            Command::LeaveRun,
            Command::GrantGold { amount: 500 },
            Command::GrantEmbers { amount: 40 },
            Command::SmiteMonsters,
            Command::SmiteDragon,
            Command::Heal,
            Command::GrantBoon { boon: Boon::PhoenixFeather },
            Command::GrantGear { item: GearId::FuryBracers },
            Command::SpawnHorde { count: 300 },
            Command::Teleport { pos: (-12.5, 300.25) },
            Command::SetHealth { value: 7.5 },
            Command::Hurt { amount: 12.25 },
        ]
    }

    #[test]
    fn every_command_round_trips_through_ron() {
        let commands = every_command();
        let text = to_ron(&commands);
        assert_eq!(from_ron(&text).unwrap(), commands, "{text}");
    }

    #[test]
    fn every_boon_and_id_round_trips() {
        let commands: Vec<Command> = Boon::ALL
            .iter()
            .map(|&boon| Command::GrantBoon { boon })
            .chain(GearId::ALL.iter().map(|&item| Command::GrantGear { item }))
            .chain(GearId::ALL.iter().map(|&item| Command::Equip { slot: item.slot(), item: Some(item) }))
            .chain(HeroId::ALL.iter().flat_map(|&hero| {
                DragonId::ALL.iter().flat_map(move |&dragon| {
                    RealmId::ALL.iter().map(move |&realm| Command::SetLoadout {
                        hero,
                        weapon: Some(hero.armory()[2]),
                        dragon,
                        realm,
                    })
                })
            }))
            .collect();
        assert_eq!(from_ron(&to_ron(&commands)).unwrap(), commands);
    }

    #[test]
    fn hand_written_ron_reads_with_defaults() {
        let text = "[
            StartRun(seed: Some(42)),
            Hold(intent: (movement: (1.0, 0.0), attack: true), ticks: 120),
            Intent(()),
            ChooseBoon(index: 0),
            SpawnHorde(count: 50),
        ]";
        let walk_and_swing = Intent { movement: (1.0, 0.0), attack: true, ..Default::default() };
        assert_eq!(
            from_ron(text).unwrap(),
            vec![
                Command::StartRun { seed: Some(42) },
                Command::Hold { intent: walk_and_swing, ticks: 120 },
                Command::Intent(Intent::default()),
                Command::ChooseBoon { index: 0 },
                Command::SpawnHorde { count: 50 },
            ]
        );
    }

    #[test]
    fn a_loadout_without_a_weapon_still_reads() {
        let commands = from_ron("[SetLoadout(hero: Warrior, dragon: Cinder, realm: Emberwood)]").unwrap();
        assert_eq!(
            commands,
            [Command::SetLoadout {
                hero: HeroId::Warrior,
                weapon: None,
                dragon: DragonId::Cinder,
                realm: RealmId::Emberwood
            }]
        );
        let spear =
            from_ron("[SetLoadout(hero: Warrior, weapon: Some(Spear), dragon: Cinder, realm: Emberwood)]");
        assert!(matches!(spear.unwrap()[0], Command::SetLoadout { weapon: Some(WeaponId::Spear), .. }));
    }

    #[test]
    fn unknown_commands_are_an_error() {
        assert!(from_ron("[Fly(height: 3)]").is_err());
    }

    #[test]
    fn debug_commands_are_marked() {
        assert!(Command::SmiteDragon.is_debug());
        assert!(Command::Teleport { pos: (0.0, 0.0) }.is_debug());
        assert!(Command::Hurt { amount: 1.0 }.is_debug(), "recorded in replays");
        assert!(!Command::Pause.is_debug());
        assert!(!Command::Intent(Intent::default()).is_debug());
    }
}
