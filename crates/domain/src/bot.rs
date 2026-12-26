//! Bot context: simple players for balance runs. A [`Policy`] turns what
//! the hero can see into the [`Intent`] for one tick; a [`BoonPolicy`]
//! picks from a level-up offer. Both are deterministic, so a bot run is
//! reproducible from its seed.

use crate::analytics::boon_slug;
use crate::boons::Boon;
use crate::command::{Intent, Point};
use crate::math;

/// How a bot moves and fights.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Policy {
    /// Stands still and never attacks: the floor any change is measured
    /// against.
    Idle,
    /// Keeps its distance: backs away from what comes close, circles what
    /// is in range, and slashes at the nearest threat.
    Kite,
    /// Closes in on the nearest threat, slashing, and dashes through it.
    Aggressive,
    /// Fights as the kiting bot, and goes from lair to lair feeding its
    /// dragon (#567).
    Hunt,
    /// Knows the reach of the weapon in hand: steps in as far as its blows
    /// land, circles there, and kites while badly hurt (#642).
    Duel,
    /// Leaves the fight to its dragon: feeds it at the lairs, keeps away from
    /// everything and never strikes a blow. No such run should go well.
    Trust,
}

/// Closer than this, a kiting bot backs away.
const KITE_TOO_CLOSE: f32 = 40.0;
/// Within this, a kiting bot circles; beyond it, it closes in.
const KITE_RANGE: f32 = 90.0;
/// The share of its weapon's reach a duelling bot stands off at, and the least
/// and most it does: past a sword's tip it hits nothing, and no bow is worth
/// more than the view.
const DUEL_STANDS: f32 = 0.9;
const DUEL_FROM: f32 = 20.0;
const DUEL_TO: f32 = KITE_RANGE;
/// Closer than this share of where it stands, a duelling bot backs away.
const DUEL_BACKS: f32 = 0.6;
/// Nearer than this to a lair's middle, a hunting bot is there.
const LAIR_BESIDE: f32 = 10.0;
/// An aggressive bot dashes when its target is between these distances.
const DASH_FROM: f32 = 30.0;
const DASH_TO: f32 = 80.0;

impl Policy {
    pub const ALL: [Policy; 6] =
        [Policy::Idle, Policy::Kite, Policy::Aggressive, Policy::Hunt, Policy::Duel, Policy::Trust];

    pub fn slug(self) -> &'static str {
        match self {
            Policy::Idle => "idle",
            Policy::Kite => "kite",
            Policy::Aggressive => "aggressive",
            Policy::Hunt => "hunt",
            Policy::Duel => "duel",
            Policy::Trust => "trust",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Policy> {
        Policy::ALL.into_iter().find(|policy| policy.slug() == slug)
    }

    /// What to do this tick.
    pub fn intent(self, sight: &Sight) -> Intent {
        if self == Policy::Hunt {
            return hunt(sight);
        }
        if self == Policy::Duel {
            return duel(sight);
        }
        if self == Policy::Trust {
            return Intent { attack: false, ..hunt(sight) };
        }
        let Some((target, distance)) = sight.nearest() else {
            return Intent::default();
        };
        let toward = unit((target.0 - sight.hero.0, target.1 - sight.hero.1));
        match self {
            Policy::Idle => Intent::default(),
            Policy::Kite | Policy::Hunt | Policy::Duel | Policy::Trust => {
                // Away from everything close, weighted by how close; around
                // the nearest threat when nothing is; towards it when it is
                // out of reach.
                let mut away = (0.0, 0.0);
                for &(x, y) in &sight.threats {
                    let (dx, dy) = (sight.hero.0 - x, sight.hero.1 - y);
                    let d = math::hypot(dx, dy).max(1.0);
                    if d < KITE_RANGE {
                        let weight = (KITE_RANGE - d) / (KITE_RANGE * d);
                        away = (away.0 + dx * weight, away.1 + dy * weight);
                    }
                }
                let around = (toward.1, -toward.0);
                let movement = if distance > KITE_RANGE {
                    toward
                } else if math::hypot(away.0, away.1) > 1e-3 {
                    let away = unit(away);
                    unit((away.0 * 2.0 + around.0, away.1 * 2.0 + around.1))
                } else {
                    around
                };
                Intent { movement, attack: true, dash: distance < KITE_TOO_CLOSE / 2.0, aim: Some(toward) }
            }
            Policy::Aggressive => Intent {
                movement: toward,
                attack: true,
                dash: (DASH_FROM..DASH_TO).contains(&distance),
                aim: Some(toward),
            },
        }
    }
}

/// Stands where its blows just land: steps in while the nearest foe is
/// farther, circles it there, and backs away from whatever comes nearer.
fn duel(sight: &Sight) -> Intent {
    let fight = Policy::Kite.intent(sight);
    let Some((target, distance)) = sight.nearest().filter(|_| !sight.hurt) else { return fight };
    let stands = (sight.reach * DUEL_STANDS).clamp(DUEL_FROM, DUEL_TO);
    let toward = unit((target.0 - sight.hero.0, target.1 - sight.hero.1));
    let movement = if distance > stands {
        toward
    } else if distance < stands * DUEL_BACKS {
        fight.movement
    } else {
        (toward.1, -toward.0)
    };
    Intent { movement, ..fight }
}

/// Kites, on the way to the nearest lair and round it: straight on while
/// nothing is near, drifting there in a fight, and through it all to a
/// morsel that lies waiting.
fn hunt(sight: &Sight) -> Intent {
    let fight = Policy::Kite.intent(sight);
    let Some((x, y)) = sight.lair else { return fight };
    let way = (x - sight.hero.0, y - sight.hero.1);
    let away = math::hypot(way.0, way.1);
    let near = sight.nearest().is_some_and(|(_, distance)| distance < KITE_RANGE);
    let movement = if away < LAIR_BESIDE {
        if near && !sight.morsel { fight.movement } else { (0.0, 0.0) }
    } else if near && !sight.morsel {
        let way = unit(way);
        unit((fight.movement.0 + way.0 * 0.7, fight.movement.1 + way.1 * 0.7))
    } else {
        unit(way)
    };
    Intent { movement, ..fight }
}

/// Steps without progress before a pilot tries a way around.
const STUCK_AFTER: u32 = 8;
/// Steps a detour lasts.
const DETOUR_STEPS: u32 = 40;

/// A [`Policy`] with a little memory, so a bot walking into a tree or a
/// wall turns aside instead of pressing against it for the rest of the run.
#[derive(Debug, Clone, PartialEq)]
pub struct Pilot {
    pub policy: Policy,
    last: Option<Point>,
    stuck: u32,
    /// The way around, and the steps it has left.
    detour: Option<(Point, u32)>,
    /// Which side the next detour turns to, alternating.
    left: bool,
}

impl Pilot {
    pub fn new(policy: Policy) -> Self {
        Self { policy, last: None, stuck: 0, detour: None, left: true }
    }

    /// What to do this tick.
    pub fn intent(&mut self, sight: &Sight) -> Intent {
        let mut intent = self.policy.intent(sight);
        let moved = self.last.map_or(f32::MAX, |(x, y)| math::hypot(sight.hero.0 - x, sight.hero.1 - y));
        self.last = Some(sight.hero);
        let wants = math::hypot(intent.movement.0, intent.movement.1) > 0.5;
        self.stuck = if wants && moved < 0.2 { self.stuck + 1 } else { 0 };
        if self.stuck >= STUCK_AFTER && self.detour.is_none() {
            let (x, y) = intent.movement;
            let side = if self.left { (-y, x) } else { (y, -x) };
            self.left = !self.left;
            self.detour = Some(((side.0 - x * 0.5, side.1 - y * 0.5), DETOUR_STEPS));
            self.stuck = 0;
        }
        if let Some((way, steps)) = self.detour {
            intent.movement = unit(way);
            self.detour = (steps > 1).then_some((way, steps - 1));
        }
        intent
    }
}

/// How a bot picks a boon from an offer.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BoonPolicy {
    /// Always the first card.
    First,
    /// The first boon of this list that is on offer; the first card if none.
    Priority(Vec<Boon>),
}

impl BoonPolicy {
    /// The index of the card to take from `offer` (never past its end).
    pub fn choose(&self, offer: &[Boon]) -> usize {
        match self {
            BoonPolicy::First => 0,
            BoonPolicy::Priority(order) => {
                order.iter().find_map(|wanted| offer.iter().position(|boon| boon == wanted)).unwrap_or(0)
            }
        }
    }

    /// `first`, or `priority:` and boon slugs separated by commas
    /// (`priority:fervor,keen_eye`).
    pub fn parse(text: &str) -> Result<BoonPolicy, String> {
        if text == "first" {
            return Ok(BoonPolicy::First);
        }
        let list = text
            .strip_prefix("priority:")
            .ok_or_else(|| format!("unknown boon policy {text:?}: use first or priority:<boon>,..."))?;
        let boons = list
            .split(',')
            .map(|slug| {
                Boon::ALL
                    .into_iter()
                    .find(|boon| boon_slug(*boon) == slug.trim())
                    .ok_or_else(|| format!("unknown boon {slug:?}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(BoonPolicy::Priority(boons))
    }

    pub fn label(&self) -> String {
        match self {
            BoonPolicy::First => "first".into(),
            BoonPolicy::Priority(order) => {
                format!(
                    "priority:{}",
                    order.iter().map(|boon| boon_slug(*boon)).collect::<Vec<_>>().join(",")
                )
            }
        }
    }
}

/// What a bot sees on one tick.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sight {
    pub hero: Point,
    /// Every monster and dragon, by position.
    pub threats: Vec<Point>,
    /// The middle of the nearest lair worth going to (#567), and whether its
    /// morsel lies there.
    pub lair: Option<Point>,
    pub morsel: bool,
    /// How far the hero's blows reach, and whether they are badly hurt.
    pub reach: f32,
    pub hurt: bool,
}

impl Sight {
    /// The closest threat and its distance.
    fn nearest(&self) -> Option<(Point, f32)> {
        self.threats
            .iter()
            .map(|&threat| (threat, math::hypot(threat.0 - self.hero.0, threat.1 - self.hero.1)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

/// `v` scaled to length 1 (or zero if it has none).
fn unit(v: Point) -> Point {
    let length = math::hypot(v.0, v.1);
    if length > 1e-6 { (v.0 / length, v.1 / length) } else { (0.0, 0.0) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sight(threat: Point) -> Sight {
        Sight { hero: (0.0, 0.0), threats: vec![(500.0, 500.0), threat], ..Sight::default() }
    }

    #[test]
    fn idle_does_nothing_and_no_threat_means_no_input() {
        assert_eq!(Policy::Idle.intent(&sight((10.0, 0.0))), Intent::default());
        assert_eq!(Policy::Kite.intent(&Sight::default()), Intent::default());
    }

    #[test]
    fn kiting_backs_away_circles_and_closes_in() {
        let close = Policy::Kite.intent(&sight((30.0, 0.0)));
        assert!(close.movement.0 < 0.0, "backs away: {close:?}");
        assert!(close.attack);
        let ring = Policy::Kite.intent(&sight((60.0, 0.0)));
        assert!(ring.movement.0 < 0.0 && ring.movement.1 != 0.0, "edges away around it: {ring:?}");
        let far = Policy::Kite.intent(&sight((200.0, 0.0)));
        assert!(far.movement.0 > 0.0, "closes in: {far:?}");
        assert_eq!(far.aim, Some((1.0, 0.0)));
    }

    #[test]
    fn a_duelling_bot_stands_where_its_blows_land() {
        let step = |away: f32, reach: f32, hurt: bool| {
            Policy::Duel.intent(&Sight { reach, hurt, ..sight((away, 0.0)) }).movement
        };
        assert_eq!(step(60.0, 31.0, false), (1.0, 0.0), "steps in with a sword");
        assert_eq!(step(26.0, 31.0, false).0, 0.0, "circles in reach");
        assert!(step(10.0, 31.0, false).0 < 0.0, "backs away from what comes nearer");
        assert_eq!(step(80.0, 200.0, false).0, 0.0, "a bow needs no step");
        assert!(step(60.0, 31.0, true).0 < 0.0, "kites while hurt");
    }

    #[test]
    fn aggressive_charges_and_dashes_in_range() {
        let near = Policy::Aggressive.intent(&sight((0.0, 50.0)));
        assert_eq!((near.movement, near.attack, near.dash), ((0.0, 1.0), true, true));
        assert!(!Policy::Aggressive.intent(&sight((0.0, 200.0))).dash);
    }

    #[test]
    fn a_stuck_pilot_turns_aside_for_a_while() {
        let mut pilot = Pilot::new(Policy::Aggressive);
        let blocked = sight((200.0, 0.0));
        let first = pilot.intent(&blocked);
        assert_eq!(first.movement, (1.0, 0.0));
        let turns: Vec<Intent> = (0..STUCK_AFTER + 5).map(|_| pilot.intent(&blocked)).collect();
        let detour = turns.last().unwrap().movement;
        assert!(detour.0 < 0.0 && detour.1.abs() > 0.5, "turns aside and back a little: {detour:?}");
        assert!(turns.iter().all(|intent| intent.attack));
        // Moving again: the detour runs out and the chase resumes.
        let mut sight = blocked.clone();
        for step in 0..DETOUR_STEPS {
            sight.hero.1 += 1.0;
            let _ = (step, pilot.intent(&sight));
        }
        assert!(pilot.intent(&sight).movement.0 > 0.9);
    }

    #[test]
    fn boon_policies_pick_from_the_offer() {
        let offer = [Boon::Thornhide, Boon::Fervor, Boon::KeenEye];
        assert_eq!(BoonPolicy::First.choose(&offer), 0);
        let priority = BoonPolicy::parse("priority:keen_eye,fervor").unwrap();
        assert_eq!(priority.choose(&offer), 2);
        assert_eq!(priority.choose(&[Boon::Scalemail]), 0);
        assert_eq!(priority.label(), "priority:keen_eye,fervor");
        assert!(BoonPolicy::parse("priority:nope").unwrap_err().contains("nope"));
        assert!(BoonPolicy::parse("best").is_err());
        assert_eq!(Policy::from_slug("kite"), Some(Policy::Kite));
    }

    #[test]
    fn a_hunting_bot_goes_to_the_lair_and_stands_by_its_morsel() {
        let going =
            |lair, morsel, threat| Policy::Hunt.intent(&Sight { lair, morsel, ..sight(threat) }).movement;
        assert_eq!(
            going(Some((0.0, 300.0)), false, (400.0, 0.0)),
            (0.0, 1.0),
            "nothing near: straight there"
        );
        assert_eq!(going(Some((0.0, 300.0)), true, (30.0, 0.0)), (0.0, 1.0), "to a morsel through a fight");
        assert_eq!(going(Some((3.0, 0.0)), true, (30.0, 0.0)), (0.0, 0.0), "and stays by it");
        assert_eq!(going(None, false, (30.0, 0.0)), Policy::Kite.intent(&sight((30.0, 0.0))).movement);
    }
}
