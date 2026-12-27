//! The undercity (#549): a hall for each realm under the camp, where every
//! foe beaten there stands in stone. Which foes a hall holds comes from the
//! realm's own data; how many were beaten from the profile.
//!
//! The hero walks through it ([`Undercity`]): the halls lie one behind the
//! other, the first realm's at the foot of the stairs, a gate in the back wall
//! of each. A hall's gate stands open once its realm does, and what is behind
//! a shut one is not there at all. Units are the screen's, as in the camp
//! ([`crate::hub`]), from the middle of the first hall.

use crate::bestiary::{Foe, Slain};
use crate::profile::{Profile, RealmId};
use crate::realm::Realms;
use crate::route::{self, Floor, GRID};
use crate::world::slide;

/// The foes of `realm`'s hall: its monsters, its bosses in the order they
/// are fought, then the encore's own. A foe met in several realms stands
/// only in the first of them.
pub fn hall(realms: &Realms, realm: RealmId) -> Vec<Foe> {
    let mut met = Vec::new();
    for &each in RealmId::ALL {
        let before = met.len();
        let spec = realms.spec(each);
        let monsters = spec.monsters(false).into_iter().map(Foe::Monster);
        let bosses = spec.bosses.iter().flat_map(|step| step.bosses());
        for foe in monsters.chain(bosses.chain(spec.encore.iter().copied()).map(Foe::Boss)) {
            if !met.contains(&foe) {
                met.push(foe);
            }
        }
        if each == realm {
            return met.split_off(before);
        }
    }
    Vec::new()
}

/// How many of `foes` were beaten at least once.
pub fn beaten(foes: &[Foe], slain: &Slain) -> usize {
    foes.iter().filter(|&&foe| slain.count(foe) > 0).count()
}

/// A hall's floor: how far it reaches down the screen from its middle, and up
/// it to the back wall; and how far one hall is from the next. What lies
/// between is a passage as long as the wall is high, so no hall hides the
/// front of the next.
pub const FRONT: f32 = -62.0;
pub const WALL: f32 = 46.0;
pub const APART: f32 = 164.0;
/// How wide a piece of the back wall, or its gate, is.
pub const PIECE: f32 = 48.0;
/// The pieces either side of the gate, in a hall of two bosses a side and in
/// a wider one.
const PIECES: (u32, u32) = (3, 4);
/// Half a passage's floor, and how far from it, from a hall's edge and from
/// its wall the hero stops.
const PASSAGE: f32 = 23.0;
const KEEP: f32 = 9.0;
/// How far a passage's floor runs on into the halls it joins, so no edge is
/// near where they meet.
const SEAM: f32 = 26.0;
/// Where the lesser foes and the bosses stand: the first one's place from the
/// aisle, how far on the next is, and how far up the hall.
const LESSER: (f32, f32, f32) = (36.0, 44.0, -30.0);
const BOSSES: (f32, f32, f32) = (62.0, 58.0, 30.0);
/// The stairs, against the first hall's back wall, how near they are taken,
/// and where the hero comes down.
pub const STAIRS: (f32, f32) = (-190.0, 42.0);
const STAIRS_REACH: (f32, f32) = (14.0, 26.0);
pub const START: (f32, f32) = (-190.0, 6.0);
/// How near the hero must come to read a plaque or a shut gate.
const READ: f32 = 21.0;
/// How far a push along something may ease the hero round it.
const ASSIST: f32 = 4.0;

/// A foe's place in its hall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Statue {
    pub foe: Foe,
    /// The middle of its plinth's front.
    pub at: (f32, f32),
}

impl Statue {
    /// How far across its plinth blocks the way.
    fn blocks(&self) -> f32 {
        if matches!(self.foe, Foe::Boss(_)) { 26.0 } else { 17.0 }
    }

    /// Where the hero stands to read its plaque.
    pub fn before(&self) -> (f32, f32) {
        (self.at.0, self.at.1 - self.blocks() * 0.5 - 4.0)
    }
}

/// One realm's hall.
#[derive(Debug, Clone, PartialEq)]
pub struct Hall {
    pub realm: RealmId,
    /// How far up the screen its middle is, and how many pieces of wall stand
    /// either side of its gate.
    pub up: f32,
    pub pieces: u32,
    pub statues: Vec<Statue>,
}

impl Hall {
    fn new(realms: &Realms, realm: RealmId, place: usize) -> Self {
        let up = place as f32 * APART;
        let (bosses, lesser): (Vec<Foe>, Vec<Foe>) =
            hall(realms, realm).into_iter().partition(|foe| matches!(foe, Foe::Boss(_)));
        // The first hall has the stairs as well.
        let pieces = if bosses.len() > 4 || place == 0 { PIECES.1 } else { PIECES.0 };
        let row = |foes: Vec<Foe>, (first, on, high): (f32, f32, f32)| {
            // Left and right of the aisle in turn, from the aisle out.
            foes.into_iter().enumerate().map(move |(index, foe)| {
                let side = if index % 2 == 0 { -1.0 } else { 1.0 };
                Statue { foe, at: (side * (first + (index / 2) as f32 * on), up + high) }
            })
        };
        let statues = row(lesser, LESSER).chain(row(bosses, BOSSES)).collect();
        Self { realm, up, pieces, statues }
    }

    /// Half how wide its floor is.
    pub fn half(&self) -> f32 {
        (self.pieces as f32 + 0.5) * PIECE
    }
}

/// What the hero is near enough to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Near {
    Statue(Foe),
    /// The shut gate of this realm's hall.
    Gate(RealmId),
}

/// The halls a player can walk through, and the one whose gate is still shut.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Undercity {
    pub halls: Vec<Hall>,
    pub shut: Option<RealmId>,
}

impl Undercity {
    /// How many tiles its square map is a side: room for every hall and the
    /// view round them, the middle hall in its middle.
    pub const MAP_TILES: u32 = 128;
    /// How far up the screen from the first hall the map's middle is.
    pub const MIDDLE: f32 = APART * 2.0;
    /// The undercity as `profile` has opened it.
    pub fn of(realms: &Realms, profile: &Profile) -> Self {
        let open = |realm: &&RealmId| profile.has_realm(**realm, realms.objectives_to_unlock);
        let halls: Vec<Hall> = RealmId::ALL
            .iter()
            .take_while(open)
            .enumerate()
            .map(|(place, &realm)| Hall::new(realms, realm, place))
            .collect();
        let shut = RealmId::ALL.get(halls.len()).copied();
        Self { halls, shut }
    }

    /// The hall `at` is in, or came from if in a passage.
    pub fn hall_at(&self, at: (f32, f32)) -> Option<&Hall> {
        self.halls.iter().rev().find(|hall| at.1 >= hall.up + FRONT).or(self.halls.first())
    }

    pub fn statue(&self, foe: Foe) -> Option<&Statue> {
        self.halls.iter().flat_map(|hall| &hall.statues).find(|statue| statue.foe == foe)
    }

    /// Where the shut gate is read, if one is left.
    pub fn before_gate(&self) -> Option<(f32, f32)> {
        self.shut.and(self.halls.last()).map(|hall| (0.0, hall.up + WALL - KEEP - 2.0))
    }

    /// What there is to read at `at`: the nearest within reach.
    pub fn near(&self, at: (f32, f32)) -> Option<Near> {
        let statues = self.halls.iter().flat_map(|hall| &hall.statues);
        let spots = statues.map(|statue| (Near::Statue(statue.foe), statue.before()));
        let gate = self.shut.zip(self.before_gate()).map(|(realm, spot)| (Near::Gate(realm), spot));
        let far = |spot: (f32, f32)| ((spot.0 - at.0).powi(2) + (spot.1 - at.1).powi(2)).sqrt();
        spots
            .chain(gate)
            .map(|(what, spot)| (what, far(spot)))
            .filter(|&(_, far)| far <= READ)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(what, _)| what)
    }

    /// Whether the hero at `at` is on their way up the stairs.
    pub fn on_stairs(&self, at: (f32, f32)) -> bool {
        (at.0 - STAIRS.0).abs() <= STAIRS_REACH.0 && (STAIRS_REACH.1..=WALL).contains(&at.1)
    }

    /// The floor's rectangles, a hall and the passage on from it in turn:
    /// their middles and halves.
    fn floors(&self) -> impl Iterator<Item = ((f32, f32), (f32, f32))> + '_ {
        let last = self.halls.len().saturating_sub(1);
        self.halls.iter().enumerate().flat_map(move |(index, hall)| {
            let room = ((0.0, hall.up + (FRONT + WALL) * 0.5), (hall.half(), (WALL - FRONT) * 0.5));
            let next = APART + FRONT;
            let on = ((0.0, hall.up + (WALL + next) * 0.5), (PASSAGE, (next - WALL) * 0.5 + SEAM));
            [Some(room), (index < last).then_some(on)].into_iter().flatten()
        })
    }

    /// How far off the floor `at` is; below zero on it.
    pub fn off(&self, at: (f32, f32)) -> f32 {
        self.floors()
            .map(|((x, y), (w, h))| ((at.0 - x).abs() - w).max((at.1 - y).abs() - h))
            .fold(f32::INFINITY, f32::min)
    }

    /// Whether `at` is where the hero may walk: a little in from every edge.
    fn inside(&self, (x, y): (f32, f32)) -> bool {
        let last = self.halls.len().saturating_sub(1);
        self.halls.iter().enumerate().any(|(index, hall)| {
            let up = y - hall.up;
            let room = x.abs() <= hall.half() - KEEP && (FRONT + KEEP..=WALL - KEEP).contains(&up);
            let on = index < last
                && x.abs() <= PASSAGE - KEEP
                && (WALL - KEEP..=APART + FRONT + KEEP).contains(&up);
            room || on
        })
    }

    /// One step of at most `stride` from `at` to `goal`, round whatever is in the
    /// way; `None` once there ([`route::step_to`]).
    pub fn step_to(
        &self,
        at: (f32, f32),
        goal: (f32, f32),
        stride: f32,
        way: &mut Option<(f32, f32)>,
    ) -> Option<(f32, f32)> {
        route::step_to(self, at, goal, stride, way)
    }
}

impl Floor for Undercity {
    fn roomy(&self, at: (f32, f32), berth: f32) -> bool {
        // As in the camp, a foot blocks half as far up the screen as across it.
        let clear = |statue: &Statue| {
            let (dx, dy) = (at.0 - statue.at.0, (at.1 - statue.at.1) * 2.0);
            let blocks = statue.blocks() + berth;
            dx * dx + dy * dy >= blocks * blocks
        };
        self.inside(at) && self.halls.iter().flat_map(|hall| &hall.statues).all(clear)
    }

    fn walk(&self, at: (f32, f32), step: (f32, f32)) -> (f32, f32) {
        slide(|x, y| self.roomy((x, y), 0.0), at, step, ASSIST)
    }

    fn bounds(&self) -> ((f32, f32), (f32, f32)) {
        let wide = self.halls.iter().map(Hall::half).fold(0.0, f32::max);
        let high = self.halls.last().map_or(0.0, |hall| hall.up) + WALL;
        // The aisle is on the grid, so every passage is found.
        ((-(wide / GRID).ceil() * GRID, FRONT), (wide, high))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(realms: usize) -> Undercity {
        let table = Realms::default();
        let mut profile = Profile::default();
        for &realm in &RealmId::ALL[..realms - 1] {
            profile.record_realm_run(realm, table.objectives_to_unlock, 60.0, false);
        }
        let mut undercity = Undercity::of(&table, &profile);
        // Builds for testing open everything.
        undercity.halls.truncate(realms);
        undercity.shut = RealmId::ALL.get(realms).copied();
        undercity
    }

    /// Walks as a tap does; whether the hero got there.
    fn walks(undercity: &Undercity, from: (f32, f32), to: (f32, f32)) -> bool {
        let (mut at, mut way) = (from, None);
        for _ in 0..4_000 {
            match undercity.step_to(at, to, 3.0, &mut way) {
                Some(next) => at = next,
                None => return true,
            }
            assert!(undercity.roomy(at, -0.2), "walked into something at {at:?} on the way to {to:?}");
        }
        false
    }

    #[test]
    fn a_new_player_finds_one_hall_and_a_shut_gate() {
        let undercity = opened(1);
        assert_eq!(undercity.shut, Some(RealmId::Frostfang));
        let gate = undercity.before_gate().unwrap();
        assert_eq!(undercity.near(gate), Some(Near::Gate(RealmId::Frostfang)));
        assert!(walks(&undercity, START, gate));
        let through = (0..400).fold(gate, |at, _| undercity.walk(at, (0.0, 1.0)));
        assert!(through.1 < WALL, "the gate holds: {through:?}");
        assert!(undercity.off((0.0, APART)) > 0.0, "nothing shows behind it");
    }

    #[test]
    fn each_realm_opened_opens_the_way_to_its_hall() {
        for realms in 2..=RealmId::ALL.len() {
            let undercity = opened(realms);
            let last = undercity.halls.last().unwrap();
            assert_eq!(last.realm, RealmId::ALL[realms - 1]);
            assert!(walks(&undercity, START, (0.0, last.up)), "{realms} halls");
            // And up the aisle with the stick alone.
            let up = (0..2_000).fold((0.0, 0.0), |at, _| undercity.walk(at, (0.0, 1.0)));
            assert_eq!(undercity.hall_at(up).map(|hall| hall.realm), Some(last.realm));
        }
        assert_eq!(opened(RealmId::ALL.len()).shut, None);
        assert_eq!(opened(RealmId::ALL.len()).before_gate(), None);
    }

    /// The view lays bare stone along the floor's edge, up to 11.2 units in.
    #[test]
    fn no_edge_shows_across_the_way_through_a_gate() {
        let undercity = opened(RealmId::ALL.len());
        let far = undercity.halls.last().unwrap().up as i32;
        for y in 0..=far {
            let off = undercity.off((0.0, y as f32));
            assert!(off < -12.0, "{off} from an edge at {y}");
        }
    }

    #[test]
    fn every_statue_can_be_walked_up_to_and_read() {
        let undercity = opened(RealmId::ALL.len());
        let statues: Vec<Statue> =
            undercity.halls.iter().flat_map(|hall| hall.statues.iter().copied()).collect();
        assert_eq!(statues.len(), Foe::all().count());
        for (index, statue) in statues.iter().enumerate() {
            let spot = statue.before();
            assert!(undercity.roomy(spot, 0.0), "{:?} has room before it", statue.foe);
            assert_eq!(undercity.near(spot), Some(Near::Statue(statue.foe)));
            let from = if index == 0 { START } else { statues[index - 1].before() };
            assert!(walks(&undercity, from, spot), "no way to {:?}", statue.foe);
            assert!(undercity.off(statue.at) < -15.0, "{:?} stands on the floor", statue.foe);
        }
    }

    #[test]
    fn the_stairs_are_reached_but_not_stood_on_at_first() {
        let undercity = opened(1);
        assert!(undercity.roomy(START, 1.0) && !undercity.on_stairs(START));
        assert_eq!(undercity.near(START), None);
        let up = (0..40).fold(START, |at, _| undercity.walk(at, (0.0, 1.0)));
        assert!(undercity.on_stairs(up), "{up:?}");
    }

    #[test]
    fn every_foe_stands_in_one_hall() {
        let realms = Realms::default();
        let mut foes: Vec<Foe> = RealmId::ALL.iter().flat_map(|&realm| hall(&realms, realm)).collect();
        foes.sort();
        let mut all: Vec<Foe> = Foe::all().collect();
        all.sort();
        assert_eq!(foes, all);
        for &realm in RealmId::ALL {
            assert!((6..=12).contains(&hall(&realms, realm).len()), "{realm:?} fits its hall");
        }
    }
}
