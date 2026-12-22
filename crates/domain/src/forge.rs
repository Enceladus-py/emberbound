//! The Forge (#423): a small skill tree bought with gold between runs,
//! kept in the profile ([`crate::profile::Profile::forge`]).
//!
//! About thirty nodes in three branches round a free start node: Blade
//! (the blow), Hearth (health and armour) and Ember (the dragon friend,
//! experience and gold), each with small nodes, two named notables and a
//! keystone at its end that trades something for its power, and two bridge
//! nodes between neighbouring branches. A node can be bought once a node it
//! is linked to is owned; each costs more the more the build owns
//! ([`ForgeTable::next_cost`]). The layout, links, effects and prices are
//! data: [`ForgeTable`] is read from `assets/data/forge.ron`. A node's
//! identity (its name, which the lexicon holds) stays in code.
//!
//! The player keeps three builds ([`ForgeBuilds`]), each its own set of
//! nodes and gold spent, and picks the active one for free between runs. A
//! run starts with the active build's effects ([`ForgeBuild::strengthen`],
//! after gear and before boons); its gold share adds to the run's pay
//! ([`crate::economy::payout`]). A build can be reset for a refund of what
//! it spent, less a fee ([`ForgeTable::reset_fee`]).
//!
//! The Forge was three linear upgrades before (#64): an old save's ranks are
//! refunded as gold once, when it is read ([`legacy_refund`]).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::boons::Effect;
use crate::profile::slug_id;
use crate::progression::HeroStats;
use crate::tuning::TuningError;

/// The old upgrades' highest rank.
pub const LEGACY_MAX_RANK: u8 = 5;

/// How many builds the player keeps.
pub const BUILD_SLOTS: usize = 3;

/// The most effects a node may have.
pub const MAX_EFFECTS: usize = 2;

slug_id! {
    /// A node of the Forge tree. The slug is its save key (`forge.build.<n>=`).
    ForgeNode {
        #[default]
        Start => "start",
        BladeEdge => "blade_edge",
        BladeHaste => "blade_haste",
        BladePoint => "blade_point",
        Whetstone => "whetstone",
        BladeKeen => "blade_keen",
        BladeReach => "blade_reach",
        DuelistsEye => "duelists_eye",
        BladeBite => "blade_bite",
        GlassEmber => "glass_ember",
        HearthVigor => "hearth_vigor",
        HearthHide => "hearth_hide",
        HearthRoot => "hearth_root",
        StoutHeart => "stout_heart",
        HearthWarmth => "hearth_warmth",
        HearthPlate => "hearth_plate",
        KindledBlood => "kindled_blood",
        HearthMarrow => "hearth_marrow",
        IronHearth => "iron_hearth",
        EmberSpark => "ember_spark",
        EmberPull => "ember_pull",
        EmberCoin => "ember_coin",
        WyrmBond => "wyrm_bond",
        EmberLore => "ember_lore",
        EmberPurse => "ember_purse",
        GoldenHoard => "golden_hoard",
        EmberWing => "ember_wing",
        DragonsPact => "dragons_pact",
        BridgeSteel => "bridge_steel",
        BridgeAsh => "bridge_ash",
    }
}

/// What kind of node it is, which sets its price and its look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum NodeKind {
    /// The free centre every build starts from.
    Start,
    Small,
    /// Bigger, named.
    Notable,
    /// A branch's end, with a trade-off.
    Keystone,
}

/// The branch a node grows from (for colour).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Branch {
    Start,
    Blade,
    Hearth,
    Ember,
    Bridge,
}

impl ForgeNode {
    /// The branch the node belongs to.
    pub fn branch(self) -> Branch {
        use ForgeNode::*;
        match self {
            Start => Branch::Start,
            BladeEdge | BladeHaste | BladePoint | Whetstone | BladeKeen | BladeReach | DuelistsEye
            | BladeBite | GlassEmber => Branch::Blade,
            HearthVigor | HearthHide | HearthRoot | StoutHeart | HearthWarmth | HearthPlate
            | KindledBlood | HearthMarrow | IronHearth => Branch::Hearth,
            EmberSpark | EmberPull | EmberCoin | WyrmBond | EmberLore | EmberPurse | GoldenHoard
            | EmberWing | DragonsPact => Branch::Ember,
            BridgeSteel | BridgeAsh => Branch::Bridge,
        }
    }
}

/// One node's place, links and what it does.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeSpec {
    pub node: ForgeNode,
    pub kind: NodeKind,
    /// Where it sits, in node spacings (x right, y up).
    pub at: (f32, f32),
    /// The nodes it joins; links go both ways.
    #[serde(default)]
    pub links: Vec<ForgeNode>,
    /// Changes to the run's starting stats, in order.
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// Extra gold every run pays, in percent.
    #[serde(default)]
    pub gold_percent: u64,
}

/// What nodes cost.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CostRule {
    pub small: u64,
    pub notable: u64,
    pub keystone: u64,
    /// Added for each node the build already owns.
    pub per_owned: u64,
}

/// What resetting a build keeps back.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResetFee {
    pub percent: u64,
    pub min: u64,
}

/// The tree, as read from `assets/data/forge.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForgeTable {
    pub nodes: Vec<NodeSpec>,
    pub cost: CostRule,
    pub reset: ResetFee,
}

/// The shipped tree, embedded in every build.
pub const SHIPPED_FORGE: &str = include_str!("../../../assets/data/forge.ron");

impl Default for ForgeTable {
    fn default() -> Self {
        Self::shipped()
    }
}

impl ForgeTable {
    /// The tree every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_FORGE).unwrap_or_else(|error| panic!("assets/data/forge.ron: {error}"))
    }

    /// Reads and validates a tree file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let table: ForgeTable = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        table.validate()?;
        Ok(table)
    }

    /// Checks every node is listed once, the start is the only start node,
    /// every node can be reached from the start and the effects make sense.
    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(format!("forge: {message}")));
        for &node in ForgeNode::ALL {
            let count = self.nodes.iter().filter(|spec| spec.node == node).count();
            if count != 1 {
                return fail(format!("{node:?} must appear once, found {count}"));
            }
        }
        for spec in &self.nodes {
            let name = format!("{:?}", spec.node);
            if (spec.kind == NodeKind::Start) != (spec.node == ForgeNode::Start) {
                return fail(format!("{name}: only Start is a Start node"));
            }
            if !(spec.at.0.is_finite() && spec.at.1.is_finite()) {
                return fail(format!("{name}: at must be finite"));
            }
            if spec.links.contains(&spec.node) {
                return fail(format!("{name}: links to itself"));
            }
            if spec.effects.len() > MAX_EFFECTS {
                return fail(format!("{name}: at most {MAX_EFFECTS} effects"));
            }
            for effect in &spec.effects {
                effect.validate(&name)?;
            }
        }
        let mut reached = BTreeSet::from([ForgeNode::Start]);
        let mut frontier = vec![ForgeNode::Start];
        while let Some(node) = frontier.pop() {
            for next in self.neighbours(node) {
                if reached.insert(next) {
                    frontier.push(next);
                }
            }
        }
        if let Some(lost) = ForgeNode::ALL.iter().find(|node| !reached.contains(node)) {
            return fail(format!("{lost:?} cannot be reached from Start"));
        }
        if self.cost.small == 0 || self.cost.notable == 0 || self.cost.keystone == 0 {
            return fail("cost: every kind must cost something".to_owned());
        }
        if self.reset.percent > 100 {
            return fail(format!("reset: percent must be 0 to 100, got {}", self.reset.percent));
        }
        Ok(())
    }

    /// `node`'s place, links and effects.
    pub fn spec(&self, node: ForgeNode) -> &NodeSpec {
        self.nodes.iter().find(|spec| spec.node == node).expect("validated: every node")
    }

    /// The nodes linked to `node`, either way, in the table's order.
    pub fn neighbours(&self, node: ForgeNode) -> impl Iterator<Item = ForgeNode> + '_ {
        let own = self.nodes.iter().find(|spec| spec.node == node).map(|spec| spec.links.clone());
        self.nodes
            .iter()
            .filter(move |spec| {
                spec.node != node
                    && (own.as_ref().is_some_and(|own| own.contains(&spec.node))
                        || spec.links.contains(&node))
            })
            .map(|spec| spec.node)
    }

    /// What `node` costs a build that owns `owned` nodes (the start not
    /// counted). The start is free.
    pub fn next_cost(&self, node: ForgeNode, owned: usize) -> u64 {
        let base = match self.spec(node).kind {
            NodeKind::Start => return 0,
            NodeKind::Small => self.cost.small,
            NodeKind::Notable => self.cost.notable,
            NodeKind::Keystone => self.cost.keystone,
        };
        base.saturating_add(self.cost.per_owned.saturating_mul(owned as u64))
    }

    /// What resetting a build that spent `spent` keeps back.
    pub fn reset_fee(&self, spent: u64) -> u64 {
        (spent.saturating_mul(self.reset.percent) / 100).max(self.reset.min).min(spent)
    }
}

/// Why the Forge would not sell a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForgeError {
    /// The build owns it already (or it is the start).
    Owned,
    /// No node it is linked to is owned yet.
    NotLinked,
    /// The wallet holds less than it costs.
    Short { cost: u64 },
}

/// One build: the nodes bought (the start is always owned and never
/// listed) and the gold they cost.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ForgeBuild {
    pub nodes: BTreeSet<ForgeNode>,
    pub spent: u64,
}

impl ForgeBuild {
    /// A build of exactly `nodes`, with nothing spent: a test's, a
    /// scenario's or a replay's fixture.
    pub fn of(nodes: impl IntoIterator<Item = ForgeNode>) -> ForgeBuild {
        let nodes = nodes.into_iter().filter(|&node| node != ForgeNode::Start).collect();
        ForgeBuild { nodes, spent: 0 }
    }

    pub fn owns(&self, node: ForgeNode) -> bool {
        node == ForgeNode::Start || self.nodes.contains(&node)
    }

    /// Whether `node` is linked to an owned node and not owned itself.
    pub fn can_reach(&self, node: ForgeNode, table: &ForgeTable) -> bool {
        !self.owns(node) && table.neighbours(node).any(|next| self.owns(next))
    }

    /// What `node` costs this build next.
    pub fn next_cost(&self, node: ForgeNode, table: &ForgeTable) -> u64 {
        table.next_cost(node, self.nodes.len())
    }

    /// Buys `node` out of `gold`, and gives what it cost.
    pub fn buy(&mut self, node: ForgeNode, table: &ForgeTable, gold: &mut u64) -> Result<u64, ForgeError> {
        if self.owns(node) {
            return Err(ForgeError::Owned);
        }
        if !self.can_reach(node, table) {
            return Err(ForgeError::NotLinked);
        }
        let cost = self.next_cost(node, table);
        if *gold < cost {
            return Err(ForgeError::Short { cost });
        }
        *gold -= cost;
        self.spent = self.spent.saturating_add(cost);
        self.nodes.insert(node);
        Ok(cost)
    }

    /// Empties the build, and gives the gold it refunds (what it spent less
    /// the fee).
    pub fn reset(&mut self, table: &ForgeTable) -> u64 {
        let refund = self.spent - table.reset_fee(self.spent);
        *self = ForgeBuild::default();
        refund
    }

    /// A run's starting stats with this build: every owned node's effects,
    /// in the table's order. An empty build changes nothing.
    pub fn strengthen(&self, table: &ForgeTable, stats: &mut HeroStats) {
        for spec in table.nodes.iter().filter(|spec| self.nodes.contains(&spec.node)) {
            for effect in &spec.effects {
                effect.apply(stats);
            }
        }
    }

    /// The build's share of a run's gold on top, in percent.
    pub fn gold_percent(&self, table: &ForgeTable) -> u64 {
        table.nodes.iter().filter(|spec| self.nodes.contains(&spec.node)).map(|spec| spec.gold_percent).sum()
    }

    /// The owned nodes, in [`ForgeNode::ALL`] order (what a replay records).
    pub fn bought(&self) -> Vec<ForgeNode> {
        self.nodes.iter().copied().collect()
    }
}

/// The player's builds and which one runs use. Saved as `forge.active=`,
/// `forge.build.<n>=<slug>,...` and `forge.spent.<n>=`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ForgeBuilds {
    pub builds: [ForgeBuild; BUILD_SLOTS],
    active: usize,
    /// Gold refunded for an old save's Forge ranks, still to be told on the
    /// Forge screen (0: nothing to tell). Saved as `forge.refunded=`.
    pub refunded: u64,
}

impl ForgeBuilds {
    /// The builds with `build` the active one: a fixture.
    pub fn with_active(build: ForgeBuild) -> ForgeBuilds {
        let mut builds = ForgeBuilds::default();
        builds.builds[0] = build;
        builds
    }

    pub fn active_slot(&self) -> usize {
        self.active
    }

    /// The build runs start with.
    pub fn active(&self) -> &ForgeBuild {
        &self.builds[self.active]
    }

    pub fn active_mut(&mut self) -> &mut ForgeBuild {
        &mut self.builds[self.active]
    }

    /// Makes `slot` the active build (free). False for a slot past the last.
    pub fn select(&mut self, slot: usize) -> bool {
        if slot < BUILD_SLOTS {
            self.active = slot;
            true
        } else {
            false
        }
    }

    /// The most nodes any build owns.
    pub fn most_nodes(&self) -> usize {
        self.builds.iter().map(|build| build.nodes.len()).max().unwrap_or(0)
    }

    /// The save lines.
    pub fn to_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if self.active > 0 {
            lines.push(format!("forge.active={}", self.active));
        }
        for (slot, build) in self.builds.iter().enumerate() {
            if !build.nodes.is_empty() {
                let nodes: Vec<&str> = build.nodes.iter().map(|node| node.slug()).collect();
                lines.push(format!("forge.build.{slot}={}", nodes.join(",")));
            }
            if build.spent > 0 {
                lines.push(format!("forge.spent.{slot}={}", build.spent));
            }
        }
        if self.refunded > 0 {
            lines.push(format!("forge.refunded={}", self.refunded));
        }
        lines
    }

    /// Reads one saved `forge.<field>` line (`field` without the prefix);
    /// false if it is not the tree's.
    pub fn read(&mut self, field: &str, value: &str) -> bool {
        let slot = |text: &str| text.trim().parse::<usize>().ok().filter(|&slot| slot < BUILD_SLOTS);
        match field {
            "active" => {
                if let Some(active) = slot(value) {
                    self.active = active;
                }
                true
            }
            "refunded" => {
                if let Ok(gold) = value.trim().parse() {
                    self.refunded = gold;
                }
                true
            }
            _ => {
                if let Some(index) = field.strip_prefix("build.").and_then(slot) {
                    let nodes = value.split(',').filter_map(ForgeNode::from_slug);
                    self.builds[index].nodes.extend(nodes.filter(|&node| node != ForgeNode::Start));
                    true
                } else if let Some(index) = field.strip_prefix("spent.").and_then(slot) {
                    if let Ok(gold) = value.trim().parse() {
                        self.builds[index].spent = gold;
                    }
                    true
                } else {
                    false
                }
            }
        }
    }
}

/// The gold an old save's Forge rank of `upgrade` cost, refunded once when
/// it is read: every rank up to `rank` (at most [`LEGACY_MAX_RANK`]).
pub fn legacy_refund(upgrade: ForgeUpgrade, rank: u32) -> u64 {
    let rank = rank.min(u32::from(LEGACY_MAX_RANK)) as u8;
    (1..=rank).filter_map(|rank| upgrade.cost(rank)).sum()
}

/// One of the old Forge's three upgrades (#64), before the tree: read from
/// an old save only to refund it ([`legacy_refund`]), and Greed still names
/// the gold share on the end screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ForgeUpgrade {
    /// More maximum health.
    Vitality,
    /// More sword damage.
    Might,
    /// More gold from every run.
    Greed,
}

impl ForgeUpgrade {
    pub const ALL: [ForgeUpgrade; 3] = [ForgeUpgrade::Vitality, ForgeUpgrade::Might, ForgeUpgrade::Greed];

    /// The name the save file used.
    pub fn slug(self) -> &'static str {
        match self {
            ForgeUpgrade::Vitality => "vitality",
            ForgeUpgrade::Might => "might",
            ForgeUpgrade::Greed => "greed",
        }
    }

    pub fn from_slug(slug: &str) -> Option<ForgeUpgrade> {
        ForgeUpgrade::ALL.into_iter().find(|upgrade| upgrade.slug() == slug)
    }

    /// The gold rank 1 cost; rank `r` cost this × 1 + 2 + … + r.
    fn base_cost(self) -> u64 {
        match self {
            ForgeUpgrade::Vitality => 100,
            ForgeUpgrade::Might => 150,
            ForgeUpgrade::Greed => 120,
        }
    }

    /// The gold that bought `rank` (1 to [`LEGACY_MAX_RANK`]); `None` past the cap.
    pub fn cost(self, rank: u8) -> Option<u64> {
        (1..=LEGACY_MAX_RANK)
            .contains(&rank)
            .then(|| self.base_cost() * u64::from(rank) * u64::from(rank + 1) / 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> ForgeTable {
        ForgeTable::shipped()
    }

    #[test]
    fn the_shipped_tree_has_three_branches_with_notables_and_keystones() {
        let table = table();
        assert!((28..=32).contains(&table.nodes.len()));
        for branch in [Branch::Blade, Branch::Hearth, Branch::Ember] {
            let of = |kind| {
                table.nodes.iter().filter(|spec| spec.node.branch() == branch && spec.kind == kind).count()
            };
            assert!(of(NodeKind::Notable) >= 2, "{branch:?}");
            assert_eq!(of(NodeKind::Keystone), 1, "{branch:?}");
        }
        for spec in table.nodes.iter().filter(|spec| spec.kind == NodeKind::Keystone) {
            assert_eq!(spec.effects.len(), 2, "{:?} trades something for its power", spec.node);
        }
        assert!(table.nodes.iter().filter(|spec| spec.node.branch() == Branch::Bridge).count() >= 2);
    }

    #[test]
    fn a_bad_tree_is_refused() {
        let island = SHIPPED_FORGE.replacen("links: [BladeBite]", "links: []", 1);
        assert!(ForgeTable::from_ron(&island).unwrap_err().0.contains("GlassEmber"));
        let twice = SHIPPED_FORGE.replacen("node: BridgeAsh", "node: BridgeSteel", 1);
        assert!(ForgeTable::from_ron(&twice).is_err());
    }

    #[test]
    fn only_linked_nodes_can_be_bought() {
        let table = table();
        let mut build = ForgeBuild::default();
        let mut gold = 100_000;
        assert_eq!(build.buy(ForgeNode::Whetstone, &table, &mut gold), Err(ForgeError::NotLinked));
        assert_eq!(build.buy(ForgeNode::Start, &table, &mut gold), Err(ForgeError::Owned));
        assert!(build.buy(ForgeNode::BladeEdge, &table, &mut gold).is_ok());
        assert!(build.buy(ForgeNode::BladeHaste, &table, &mut gold).is_ok());
        assert!(build.buy(ForgeNode::Whetstone, &table, &mut gold).is_ok(), "linked through the haste");
        assert_eq!(build.buy(ForgeNode::BladeEdge, &table, &mut gold), Err(ForgeError::Owned));
        assert!(build.can_reach(ForgeNode::BladePoint, &table), "a link goes both ways");
        assert!(!build.can_reach(ForgeNode::GlassEmber, &table));
    }

    #[test]
    fn each_node_costs_more_and_a_build_costs_the_same_in_any_order() {
        let table = table();
        let path =
            [ForgeNode::HearthVigor, ForgeNode::HearthHide, ForgeNode::HearthRoot, ForgeNode::StoutHeart];
        let cost = |order: &[ForgeNode]| {
            let mut build = ForgeBuild::default();
            let mut gold = 100_000;
            for &node in order {
                build.buy(node, &table, &mut gold).unwrap();
            }
            (100_000 - gold, build.spent)
        };
        let (paid, spent) = cost(&path);
        assert_eq!(paid, spent);
        assert_eq!(cost(&[path[0], path[2], path[1], path[3]]).0, paid);
        assert_eq!(table.next_cost(ForgeNode::BladeEdge, 0), table.cost.small);
        assert_eq!(table.next_cost(ForgeNode::BladeEdge, 4), table.cost.small + 4 * table.cost.per_owned);
        assert!(table.next_cost(ForgeNode::GlassEmber, 0) > table.next_cost(ForgeNode::Whetstone, 0));

        let mut build = ForgeBuild::default();
        let mut short = table.cost.small - 1;
        assert_eq!(
            build.buy(ForgeNode::EmberSpark, &table, &mut short),
            Err(ForgeError::Short { cost: table.cost.small })
        );
        assert!(build.nodes.is_empty());
    }

    #[test]
    fn a_reset_refunds_what_was_spent_less_the_fee() {
        let table = table();
        assert_eq!(table.reset_fee(0), 0);
        assert_eq!(table.reset_fee(100), 50, "at least the minimum");
        assert_eq!(table.reset_fee(40), 40, "never more than was spent");
        assert_eq!(table.reset_fee(10_000), 1_000, "a tenth");
        let mut build = ForgeBuild::default();
        let mut gold = 10_000;
        build.buy(ForgeNode::EmberSpark, &table, &mut gold).unwrap();
        build.buy(ForgeNode::EmberCoin, &table, &mut gold).unwrap();
        let spent = build.spent;
        assert_eq!(build.reset(&table), spent - table.reset_fee(spent));
        assert_eq!(build, ForgeBuild::default());
    }

    #[test]
    fn a_build_strengthens_the_run_and_pays_its_gold_share() {
        let table = table();
        let start = HeroStats::default();
        let mut stats = start;
        ForgeBuild::default().strengthen(&table, &mut stats);
        assert_eq!(stats, start, "an empty build changes nothing");

        let build = ForgeBuild::of([ForgeNode::HearthVigor, ForgeNode::HearthRoot, ForgeNode::EmberCoin]);
        let mut stats = start;
        build.strengthen(&table, &mut stats);
        assert_eq!(stats.max_health, start.max_health + 12.0);
        assert_eq!(build.gold_percent(&table), 5);

        let glass = ForgeBuild::of([ForgeNode::GlassEmber]);
        let mut stats = start;
        glass.strengthen(&table, &mut stats);
        assert!(stats.attack.damage > start.attack.damage && stats.max_health < start.max_health);
    }

    #[test]
    fn builds_round_trip_through_their_lines() {
        let table = table();
        let mut builds = ForgeBuilds::default();
        let mut gold = 10_000;
        builds.builds[1].buy(ForgeNode::BladeEdge, &table, &mut gold).unwrap();
        builds.builds[2] = ForgeBuild::of([ForgeNode::EmberSpark]);
        assert!(builds.select(1));
        assert!(!builds.select(BUILD_SLOTS));
        builds.refunded = 42;
        let mut read = ForgeBuilds::default();
        for line in builds.to_lines() {
            let (key, value) = line.split_once('=').unwrap();
            assert!(read.read(key.strip_prefix("forge.").unwrap(), value), "{line}");
        }
        assert_eq!(read, builds);
        assert_eq!(read.active().nodes, BTreeSet::from([ForgeNode::BladeEdge]));
        assert!(!read.read("vitality", "3"), "the old ranks are not the tree's");
        assert_eq!(builds.most_nodes(), 1);
    }

    #[test]
    fn old_ranks_refund_what_they_cost() {
        assert_eq!(legacy_refund(ForgeUpgrade::Vitality, 0), 0);
        assert_eq!(legacy_refund(ForgeUpgrade::Vitality, 2), 100 + 300);
        assert_eq!(legacy_refund(ForgeUpgrade::Greed, 99), legacy_refund(ForgeUpgrade::Greed, 5), "capped");
        for upgrade in ForgeUpgrade::ALL {
            assert_eq!(ForgeUpgrade::from_slug(upgrade.slug()), Some(upgrade));
        }
    }
}
