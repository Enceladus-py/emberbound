//! The wandering goblin merchant (#558): once or twice a run a peaceful
//! goblin walks up near the hero with one thing to sell, for gold gathered in
//! this run ([`crate::economy::Payout::total`] is what is left of it).
//! Standing beside them a moment buys it: no menu, no button.
//!
//! [`MerchantRules::plan`] draws a run's visits when the run starts, from dice
//! of their own; [`Visit::step`] is what the goblin makes of each gameplay
//! step. The numbers are data: `assets/data/merchant.ron`.

use serde::{Deserialize, Serialize};

use crate::ports::RandomSource;
use crate::tuning::{TuningError, check_numbers};

/// Mixed into the run's seed for the merchant's own dice, so they never shift
/// the run's.
pub const MERCHANT_SALT: u64 = 0x60B1_1433_0333_0558;

/// The most visits a run may have (a rule: the merchant stays a rare sight).
pub const MOST_VISITS: usize = 2;

/// How many greetings the merchant has (`Key::MerchantGreeting`).
pub const GREETINGS: u8 = 8;

/// What the merchant may carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ware {
    /// Back to full health.
    Heal,
    /// One more reroll of a kut offer.
    Reroll,
    /// An item of gear, found like one from the field.
    Gear,
}

impl Ware {
    pub const ALL: [Ware; 3] = [Ware::Heal, Ware::Reroll, Ware::Gear];
}

/// When a visit may come.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisitRule {
    /// Seconds into the run, at the earliest and at the latest.
    pub from: f32,
    pub to: f32,
    /// Whether it comes at all.
    pub chance: f32,
}

/// One ware's price in gold, and how often it is the one carried.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stock {
    pub ware: Ware,
    pub price: u64,
    pub weight: f32,
}

/// The merchant's numbers, as read from `assets/data/merchant.ron`, which
/// explains each.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MerchantRules {
    pub visits: Vec<VisitRule>,
    pub wares: Vec<Stock>,
    pub speed: f32,
    pub radius: f32,
    pub beside: f32,
    pub reach: f32,
    pub trade_after: f32,
    pub refusal: f32,
    pub stay: f32,
    pub leave_within: f32,
}

/// The shipped merchant file, embedded in every build.
pub const SHIPPED_MERCHANT: &str = include_str!("../../../assets/data/merchant.ron");

impl Default for MerchantRules {
    fn default() -> Self {
        Self::shipped()
    }
}

/// One visit of a run, as drawn when it starts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Call {
    /// Seconds into the run it is due.
    pub at: f32,
    pub ware: Ware,
    pub price: u64,
    /// Which greeting they say, below [`GREETINGS`].
    pub greeting: u8,
}

impl MerchantRules {
    /// The rules every build ships with. Its tests make sure they load.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_MERCHANT).unwrap_or_else(|error| panic!("assets/data/merchant.ron: {error}"))
    }

    /// Reads and validates a merchant file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let rules: MerchantRules = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        rules.validate()?;
        Ok(rules)
    }

    /// Checks the visits come in order and the numbers make sense.
    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |what: String| Err(TuningError(format!("merchant: {what}")));
        if self.visits.len() > MOST_VISITS {
            return fail(format!("at most {MOST_VISITS} visits, found {}", self.visits.len()));
        }
        let mut last = 0.0;
        for visit in &self.visits {
            if !(visit.from.is_finite()
                && visit.to.is_finite()
                && last <= visit.from
                && visit.from <= visit.to)
            {
                return fail(format!("a visit from {} to {} is out of order", visit.from, visit.to));
            }
            if !(0.0..=1.0).contains(&visit.chance) {
                return fail(format!("chance must be from 0 to 1, got {}", visit.chance));
            }
            last = visit.to;
        }
        for stock in &self.wares {
            if stock.price == 0 {
                return fail(format!("{:?}: price must be above 0", stock.ware));
            }
            check_numbers(&format!("merchant {:?}", stock.ware), &[("weight", stock.weight, false)])?;
        }
        if !self.wares.iter().any(|stock| stock.weight > 0.0) {
            return fail("some ware needs a weight above 0".to_owned());
        }
        check_numbers(
            "merchant",
            &[
                ("speed", self.speed, true),
                ("radius", self.radius, true),
                ("beside", self.beside, true),
                ("reach", self.reach, true),
                ("trade_after", self.trade_after, true),
                ("refusal", self.refusal, true),
                ("stay", self.stay, true),
                ("leave_within", self.leave_within, true),
            ],
        )?;
        // Else a hero who stands still would buy without meaning to.
        if self.reach >= self.beside {
            return fail(format!("reach {} must be below beside {}", self.reach, self.beside));
        }
        Ok(())
    }

    /// Draws a run's visits, none with the ware or the greeting of the one
    /// before (#708). Every visit draws as many dice whether it comes
    /// or not, so one's chance never changes the next.
    pub fn plan(&self, rng: &mut dyn RandomSource) -> Vec<Call> {
        let mut calls: Vec<Call> = Vec::new();
        for visit in &self.visits {
            let comes = rng.next_f32() < visit.chance;
            let at = visit.from + (visit.to - visit.from) * rng.next_f32();
            let stock = self.draw(rng.next_f32(), calls.last().map(|call| call.ware));
            let mut greeting = ((rng.next_f32() * f32::from(GREETINGS)) as u8).min(GREETINGS - 1);
            if calls.last().is_some_and(|call| call.greeting == greeting) {
                greeting = (greeting + 1) % GREETINGS;
            }
            if comes {
                calls.push(Call { at, ware: stock.ware, price: stock.price, greeting });
            }
        }
        calls
    }

    /// The ware at `roll` (`0..1`) of all the weights laid end to end, but for
    /// `had`, unless it is the only one.
    fn draw(&self, roll: f32, had: Option<Ware>) -> Stock {
        let weighed = || self.wares.iter().filter(|stock| stock.weight > 0.0);
        let had = had.filter(|&had| weighed().any(|stock| stock.ware != had));
        let carried = || weighed().filter(|stock| Some(stock.ware) != had);
        let mut left = roll * carried().map(|stock| stock.weight).sum::<f32>();
        for stock in carried() {
            if left < stock.weight {
                return *stock;
            }
            left -= stock.weight;
        }
        *carried().next_back().expect("validated: some ware has a weight")
    }
}

/// What the merchant is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Errand {
    /// Walking up to the hero.
    Arriving,
    /// Standing with their ware over their head.
    Waiting,
    /// Wandering off, the ware sold or not.
    Leaving { sold: bool },
}

/// How things stand round the merchant in one gameplay step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scene {
    /// World units between them and the hero.
    pub distance: f32,
    /// What is left of the gold gathered in this run.
    pub purse: u64,
    /// Whether the ware would do the hero any good right now (no draught is
    /// sold to a hero in full health).
    pub wanted: bool,
    /// A boss is about: no place for a trader.
    pub boss: bool,
}

/// What came of a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deal {
    Nothing,
    /// The ware is the hero's, for its price. At most once a visit.
    Sold,
    /// They shake their head: the hero is short of gold.
    Refused,
}

/// One visit under way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Visit {
    pub call: Call,
    pub errand: Errand,
    /// Seconds on this errand.
    pub clock: f32,
    /// Seconds they will go on shaking their head.
    pub refusing: f32,
    /// Seconds the hero has stood beside them.
    beside: f32,
}

impl Visit {
    pub fn new(call: Call) -> Self {
        Self { call, errand: Errand::Arriving, clock: 0.0, refusing: 0.0, beside: 0.0 }
    }

    fn turn_to(&mut self, errand: Errand) {
        *self = Self { errand, ..Self::new(self.call) };
    }

    /// Moves the visit on by `dt` seconds.
    pub fn step(&mut self, dt: f32, scene: &Scene, rules: &MerchantRules) -> Deal {
        self.clock += dt;
        self.refusing = (self.refusing - dt).max(0.0);
        if matches!(self.errand, Errand::Leaving { .. }) {
            return Deal::Nothing;
        }
        if scene.boss || self.clock >= rules.stay {
            self.turn_to(Errand::Leaving { sold: false });
            return Deal::Nothing;
        }
        if self.errand == Errand::Arriving {
            if scene.distance <= rules.beside {
                self.turn_to(Errand::Waiting);
            }
            return Deal::Nothing;
        }
        if scene.distance > rules.reach || !scene.wanted || self.refusing > 0.0 {
            self.beside = 0.0;
            return Deal::Nothing;
        }
        self.beside += dt;
        if self.beside < rules.trade_after {
            return Deal::Nothing;
        }
        if scene.purse >= self.call.price {
            self.turn_to(Errand::Leaving { sold: true });
            return Deal::Sold;
        }
        self.beside = 0.0;
        self.refusing = rules.refusal;
        Deal::Refused
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::{Fixed, TestRng};

    const DT: f32 = 1.0 / 60.0;

    fn visit() -> Visit {
        Visit::new(Call { at: 100.0, ware: Ware::Heal, price: 45, greeting: 0 })
    }

    fn scene(distance: f32, purse: u64) -> Scene {
        Scene { distance, purse, wanted: true, boss: false }
    }

    /// Everything but `Nothing` that comes of `seconds` in `scene`.
    fn deals(visit: &mut Visit, seconds: f32, scene: &Scene) -> Vec<Deal> {
        let rules = MerchantRules::shipped();
        (0..(seconds / DT) as u32)
            .map(|_| visit.step(DT, scene, &rules))
            .filter(|deal| *deal != Deal::Nothing)
            .collect()
    }

    #[test]
    fn the_shipped_file_loads_and_offers_every_ware() {
        let rules = MerchantRules::shipped();
        for ware in Ware::ALL {
            assert!(rules.wares.iter().any(|stock| stock.ware == ware && stock.weight > 0.0), "{ware:?}");
        }
    }

    /// Nobody buys by accident: straight across the merchant's reach takes
    /// even the slowest hero less time than a trade does.
    #[test]
    fn running_past_buys_nothing() {
        let rules = MerchantRules::shipped();
        for (id, hero) in &crate::roster::Roster::shipped().heroes {
            let crossing = 2.0 * rules.reach / hero.move_speed;
            assert!(crossing < rules.trade_after, "{id:?} crosses in {crossing} s");
        }
    }

    #[test]
    fn broken_files_are_refused() {
        for (from, to) in [
            ("chance: 0.75", "chance: 1.5"),
            ("price: 45", "price: 0"),
            ("from: 400.0", "from: 100.0"),
            ("to: 250.0", "to: 90.0"),
            ("reach: 30.0", "reach: 80.0"),
            ("speed: 58.0", "speed: 0.0"),
            ("weight: 3.0", "weight: -1.0"),
            ("speed: 58.0", "sped: 58.0"),
            ("visits: [", "visits: [(from: 1.0, to: 2.0, chance: 1.0),"),
        ] {
            let broken = SHIPPED_MERCHANT.replacen(from, to, 1);
            assert_ne!(broken, SHIPPED_MERCHANT, "{from}");
            assert!(MerchantRules::from_ron(&broken).is_err(), "{to}");
        }
    }

    #[test]
    fn a_plan_keeps_to_the_rules_and_to_its_seed() {
        let rules = MerchantRules::shipped();
        let mut wares = std::collections::HashSet::new();
        let mut counts = [0; MOST_VISITS + 1];
        assert_eq!(rules.plan(&mut TestRng(558)), rules.plan(&mut TestRng(558)));
        // One long stream: this generator's first draws are poor for small seeds.
        let mut rng = TestRng(558);
        for _ in 0..400 {
            let plan = rules.plan(&mut rng);
            counts[plan.len()] += 1;
            if let [first, second] = plan[..] {
                assert!(first.ware != second.ware && first.greeting != second.greeting, "{plan:?}");
            }
            for call in &plan {
                assert!(rules.visits.iter().any(|visit| (visit.from..=visit.to).contains(&call.at)));
                assert!(rules.wares.iter().any(|s| s.ware == call.ware && s.price == call.price));
                assert!(call.greeting < GREETINGS);
                wares.insert(call.ware);
            }
        }
        assert_eq!(wares.len(), Ware::ALL.len());
        assert!(counts.iter().all(|&count| count > 20), "none, one and two visits: {counts:?}");
    }

    #[test]
    fn the_highest_and_lowest_rolls_still_draw_a_ware() {
        let rules = MerchantRules::shipped();
        for roll in [0.0, 0.999_999_9] {
            let plan = rules.plan(&mut Fixed(roll));
            assert!(plan.len() <= MOST_VISITS);
        }
        assert_eq!(rules.draw(0.0, None).ware, rules.wares[0].ware);
        assert_eq!(rules.draw(1.0, None).ware, rules.wares.last().unwrap().ware);
    }

    #[test]
    fn standing_beside_them_with_the_gold_buys_once() {
        let mut visit = visit();
        assert_eq!(deals(&mut visit, 1.0, &scene(200.0, 45)), []);
        assert_eq!(visit.errand, Errand::Arriving);
        assert_eq!(deals(&mut visit, 5.0, &scene(50.0, 45)), [], "near, but not beside them");
        assert_eq!(visit.errand, Errand::Waiting);
        assert_eq!(deals(&mut visit, 60.0, &scene(10.0, 45)), [Deal::Sold]);
        assert_eq!(visit.errand, Errand::Leaving { sold: true });
    }

    #[test]
    fn passing_by_buys_nothing() {
        let mut visit = visit();
        for _ in 0..5 {
            assert_eq!(deals(&mut visit, 0.5, &scene(10.0, 999)), []);
            assert_eq!(deals(&mut visit, 0.5, &scene(40.0, 999)), []);
        }
    }

    #[test]
    fn a_hero_short_of_gold_is_refused_and_may_come_back_with_more() {
        let mut visit = visit();
        let refused = deals(&mut visit, 5.0, &scene(10.0, 44));
        assert!((2..=3).contains(&refused.len()) && refused.iter().all(|d| *d == Deal::Refused));
        assert_eq!(deals(&mut visit, 5.0, &scene(10.0, 45)), [Deal::Sold]);
    }

    #[test]
    fn they_leave_when_ignored_or_when_a_boss_comes() {
        let mut ignored = visit();
        deals(&mut ignored, 60.0, &scene(50.0, 999));
        assert_eq!(ignored.errand, Errand::Leaving { sold: false });
        let mut chasing = visit();
        deals(&mut chasing, 60.0, &scene(200.0, 999));
        assert_eq!(chasing.errand, Errand::Leaving { sold: false });
        let mut scared = visit();
        assert_eq!(deals(&mut scared, 1.0, &Scene { boss: true, ..scene(10.0, 999) }), []);
        assert_eq!(scared.errand, Errand::Leaving { sold: false });
    }

    #[test]
    fn a_draught_is_not_sold_to_a_hero_in_full_health() {
        let mut visit = visit();
        assert_eq!(deals(&mut visit, 5.0, &Scene { wanted: false, ..scene(10.0, 999) }), []);
        assert_eq!(visit.errand, Errand::Waiting);
    }
}
