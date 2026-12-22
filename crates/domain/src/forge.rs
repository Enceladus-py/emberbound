//! The Forge (#423): a small skill tree grown between runs, kept in the
//! profile ([`crate::profile::Profile::forge`]).
//!
//! About thirty nodes in three branches round a free start node: Blade
//! (the blow), Hearth (health and armour) and Ember (the dragon friend,
//! experience and gold), each with small nodes, two named notables and a
//! keystone at its end that trades something for its power, and two bridge
//! nodes between neighbouring branches. The layout, links, effects and
//! prices are data: [`ForgeTable`] is read from `assets/data/forge.ron`. A node's
//! identity (its name, which the lexicon holds) stays in code.
//!
//! Gold buys Forge points, each dearer than the last and only so many
//! ([`ForgeTable::point_price`]): far fewer than the whole tree takes, so a
//! build is a choice (#435). The player keeps three builds
//! ([`ForgeBuilds`]), and every point counts for all of them: each spends
//! the same points its own way. Taking a node (once one it is linked to is
//! owned), giving one back and emptying a build are free, and so is picking
//! the active build, all between runs. A
//! run starts with the active build's effects ([`ForgeBuild::strengthen`],
//! after gear and before boons); its gold share adds to the run's pay
//! ([`crate::economy::payout`]).
//!
//! Before points, each node was bought with gold for one build. Such a save
//! is settled as it is read ([`ForgeBuilds::settle`]): its gold becomes
//! points, and what is left goes back to the wallet.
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

/// How many points nodes take.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CostRule {
    pub small: u64,
    pub notable: u64,
    pub keystone: u64,
}

/// What points cost in gold: the first costs `first`, each next one `step`
/// more, up to `most` points.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PointRule {
    pub most: u64,
    pub first: u64,
    pub step: u64,
}

/// The tree, as read from `assets/data/forge.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForgeTable {
    pub nodes: Vec<NodeSpec>,
    pub cost: CostRule,
    pub points: PointRule,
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
        if self.points.first == 0 || self.points.most == 0 {
            return fail("points: there must be some, and the first must cost gold".to_owned());
        }
        let whole = self.points_of(ForgeNode::ALL);
        if self.points.most >= whole {
            return fail(format!("points: {} pay for the whole tree ({whole})", self.points.most));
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

    /// The points `node` takes. The start is free.
    pub fn cost(&self, node: ForgeNode) -> u64 {
        match self.spec(node).kind {
            NodeKind::Start => 0,
            NodeKind::Small => self.cost.small,
            NodeKind::Notable => self.cost.notable,
            NodeKind::Keystone => self.cost.keystone,
        }
    }

    /// The points `nodes` take together.
    pub fn points_of<'a>(&self, nodes: impl IntoIterator<Item = &'a ForgeNode>) -> u64 {
        nodes.into_iter().map(|&node| self.cost(node)).sum()
    }

    /// The gold the next point costs a player who has `points`; `None` once
    /// they have the most there are.
    pub fn point_price(&self, points: u64) -> Option<u64> {
        let rule = self.points;
        (points < rule.most).then(|| rule.first.saturating_add(rule.step.saturating_mul(points)))
    }
}

/// Why the Forge would not give a node or sell a point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForgeError {
    /// The build owns it already (or it is the start).
    Owned,
    /// No node it is linked to is owned yet.
    NotLinked,
    /// The node takes `cost` points, and fewer are free.
    FewPoints { cost: u64 },
    /// The wallet holds less than the point's `price`.
    Short { price: u64 },
    /// The player has every point there is.
    NoMorePoints,
}

/// One build: the nodes it owns (the start is always owned and never
/// listed).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ForgeBuild {
    pub nodes: BTreeSet<ForgeNode>,
}

impl ForgeBuild {
    /// A build of exactly `nodes`, whatever they cost: a test's, a
    /// scenario's or a replay's fixture.
    pub fn of(nodes: impl IntoIterator<Item = ForgeNode>) -> ForgeBuild {
        ForgeBuild { nodes: nodes.into_iter().filter(|&node| node != ForgeNode::Start).collect() }
    }

    pub fn owns(&self, node: ForgeNode) -> bool {
        node == ForgeNode::Start || self.nodes.contains(&node)
    }

    /// Whether `node` is linked to an owned node and not owned itself.
    pub fn can_reach(&self, node: ForgeNode, table: &ForgeTable) -> bool {
        !self.owns(node) && table.neighbours(node).any(|next| self.owns(next))
    }

    /// Whether `node` can be given back: the build owns it, and every other
    /// node it owns stays joined to the start without it.
    pub fn can_give_back(&self, node: ForgeNode, table: &ForgeTable) -> bool {
        if !self.nodes.contains(&node) {
            return false;
        }
        let mut joined = BTreeSet::from([ForgeNode::Start]);
        let mut frontier = vec![ForgeNode::Start];
        while let Some(at) = frontier.pop() {
            for next in table.neighbours(at) {
                if next != node && self.nodes.contains(&next) && joined.insert(next) {
                    frontier.push(next);
                }
            }
        }
        // The start is joined and not listed; `node` is listed and not joined.
        joined.len() == self.nodes.len()
    }

    /// Gives back nodes, the last first, until the rest take no more than
    /// `points`.
    fn trim(&mut self, points: u64, table: &ForgeTable) {
        while table.points_of(&self.nodes) > points {
            let end = self.nodes.iter().rev().find(|&&node| self.can_give_back(node, table));
            let Some(node) = end.or(self.nodes.last()).copied() else { return };
            self.nodes.remove(&node);
        }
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

/// The player's points, their builds and which one runs use. Saved as
/// `forge.points=`, `forge.active=` and `forge.build.<n>=<slug>,...`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ForgeBuilds {
    pub builds: [ForgeBuild; BUILD_SLOTS],
    /// The points bought: each build has all of them to spend.
    pub points: u64,
    active: usize,
    /// Gold an old save's builds had cost (`forge.spent.<n>=`), until
    /// [`Self::settle`] turns it into points.
    old_spent: u64,
    /// Gold given back for an old save's Forge, still to be told on the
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

    /// The points the active build has left to spend.
    pub fn free_points(&self, table: &ForgeTable) -> u64 {
        self.points.saturating_sub(table.points_of(&self.active().nodes))
    }

    /// Adds `node` to the active build for its points.
    pub fn take(&mut self, node: ForgeNode, table: &ForgeTable) -> Result<(), ForgeError> {
        let build = self.active();
        if build.owns(node) {
            return Err(ForgeError::Owned);
        }
        if !build.can_reach(node, table) {
            return Err(ForgeError::NotLinked);
        }
        let cost = table.cost(node);
        if self.free_points(table) < cost {
            return Err(ForgeError::FewPoints { cost });
        }
        self.builds[self.active].nodes.insert(node);
        Ok(())
    }

    /// Gives `node` of the active build back for its points. False if the
    /// build does not own it, or other nodes hang on it.
    pub fn give_back(&mut self, node: ForgeNode, table: &ForgeTable) -> bool {
        self.active().can_give_back(node, table) && self.builds[self.active].nodes.remove(&node)
    }

    /// Empties the active build: every point is free again.
    pub fn reset(&mut self) {
        self.builds[self.active] = ForgeBuild::default();
    }

    /// Turns a save from before points (#435) into points, and gives the
    /// gold that goes back to the wallet. The gold its builds cost buys as
    /// many points as it can; if its biggest build takes more, the player
    /// gets enough for that one, up to the most there are. A build that still takes too many
    /// loses its last nodes. A save with points keeps them, and any gold of
    /// the old kind goes back whole.
    pub fn settle(&mut self, table: &ForgeTable) -> u64 {
        let mut gold = std::mem::take(&mut self.old_spent);
        self.points = self.points.min(table.points.most);
        if self.points == 0 {
            while let Some(price) = table.point_price(self.points).filter(|&price| price <= gold) {
                gold -= price;
                self.points += 1;
            }
            let biggest = self.builds.iter().map(|build| table.points_of(&build.nodes)).max().unwrap_or(0);
            self.points = self.points.max(biggest.min(table.points.most));
        }
        for build in &mut self.builds {
            build.trim(self.points, table);
        }
        self.refunded = self.refunded.saturating_add(gold);
        gold
    }

    /// The most nodes any build owns.
    pub fn most_nodes(&self) -> usize {
        self.builds.iter().map(|build| build.nodes.len()).max().unwrap_or(0)
    }

    /// The save lines.
    pub fn to_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if self.points > 0 {
            lines.push(format!("forge.points={}", self.points));
        }
        if self.active > 0 {
            lines.push(format!("forge.active={}", self.active));
        }
        for (slot, build) in self.builds.iter().enumerate() {
            if !build.nodes.is_empty() {
                let nodes: Vec<&str> = build.nodes.iter().map(|node| node.slug()).collect();
                lines.push(format!("forge.build.{slot}={}", nodes.join(",")));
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
            "points" => {
                if let Ok(points) = value.trim().parse() {
                    self.points = points;
                }
                true
            }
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
                } else if field.strip_prefix("spent.").and_then(slot).is_some() {
                    if let Ok(gold) = value.trim().parse::<u64>() {
                        self.old_spent = self.old_spent.saturating_add(gold);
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

    /// Builds with `points` to spend.
    fn with_points(points: u64) -> ForgeBuilds {
        ForgeBuilds { points, ..ForgeBuilds::default() }
    }

    #[test]
    fn only_linked_nodes_can_be_taken() {
        let table = table();
        let mut builds = with_points(20);
        assert_eq!(builds.take(ForgeNode::Whetstone, &table), Err(ForgeError::NotLinked));
        assert_eq!(builds.take(ForgeNode::Start, &table), Err(ForgeError::Owned));
        for node in [ForgeNode::BladeEdge, ForgeNode::BladeHaste, ForgeNode::Whetstone] {
            assert_eq!(builds.take(node, &table), Ok(()));
        }
        assert_eq!(builds.take(ForgeNode::BladeEdge, &table), Err(ForgeError::Owned));
        assert!(builds.active().can_reach(ForgeNode::BladePoint, &table), "a link goes both ways");
        assert!(!builds.active().can_reach(ForgeNode::GlassEmber, &table));
    }

    #[test]
    fn every_build_spends_the_same_points() {
        let table = table();
        let mut builds = with_points(2);
        assert_eq!(builds.take(ForgeNode::BladeEdge, &table), Ok(()));
        assert_eq!(builds.take(ForgeNode::BladeHaste, &table), Ok(()));
        assert_eq!(builds.free_points(&table), 0);
        assert_eq!(builds.take(ForgeNode::BladePoint, &table), Err(ForgeError::FewPoints { cost: 1 }));
        builds.select(1);
        assert_eq!(builds.free_points(&table), 2, "the second build has them all too");
        assert_eq!(builds.take(ForgeNode::EmberSpark, &table), Ok(()));
        builds.select(0);
        assert_eq!(builds.active().nodes.len(), 2, "and the first keeps its own");
    }

    #[test]
    fn a_node_is_given_back_unless_others_hang_on_it() {
        let table = table();
        let mut builds = with_points(5);
        builds.builds[0] = ForgeBuild::of([
            ForgeNode::BladeEdge,
            ForgeNode::BladeHaste,
            ForgeNode::BladePoint,
            ForgeNode::Whetstone,
        ]);
        assert!(!builds.give_back(ForgeNode::BladeEdge, &table), "the rest hang on it");
        assert!(builds.give_back(ForgeNode::BladeHaste, &table), "the Whetstone keeps its other link");
        assert!(!builds.give_back(ForgeNode::BladePoint, &table), "now the only link");
        assert!(!builds.give_back(ForgeNode::BladeHaste, &table), "gone already");
        assert!(!builds.give_back(ForgeNode::Start, &table));
        assert_eq!(builds.free_points(&table), 1);
        builds.reset();
        assert_eq!(builds.free_points(&table), 5);
    }

    /// The fewest points a way from `from` to each node takes, both ends
    /// counted.
    fn points_from(from: ForgeNode, table: &ForgeTable) -> std::collections::BTreeMap<ForgeNode, u64> {
        let mut points = std::collections::BTreeMap::from([(from, table.cost(from))]);
        let mut frontier = vec![from];
        while let Some(at) = frontier.pop() {
            for next in table.neighbours(at) {
                let way = points[&at] + table.cost(next);
                if points.get(&next).is_none_or(|&known| way < known) {
                    points.insert(next, way);
                    frontier.push(next);
                }
            }
        }
        points
    }

    #[test]
    fn points_grow_dearer_and_run_out_well_before_the_tree() {
        let table = table();
        let prices: Vec<u64> = (0..).map_while(|points| table.point_price(points)).collect();
        assert_eq!(prices.len() as u64, table.points.most);
        assert!(prices.is_sorted_by(|a, b| a < b));
        let whole = table.points_of(ForgeNode::ALL);
        assert!(table.points.most * 10 <= whole * 6, "{} of {whole}", table.points.most);
        // Any one keystone and more, but never two, bridges included.
        let keystones = [ForgeNode::GlassEmber, ForgeNode::IronHearth, ForgeNode::DragonsPact];
        let from_start = points_from(ForgeNode::Start, &table);
        for (index, one) in keystones.iter().enumerate() {
            assert!(from_start[one] < table.points.most, "{one:?} takes {}", from_start[one]);
            for two in &keystones[index + 1..] {
                // The way splits at some node, whose points the three legs share.
                let (from_one, from_two) = (points_from(*one, &table), points_from(*two, &table));
                let both = ForgeNode::ALL
                    .iter()
                    .map(|at| from_start[at] + from_one[at] + from_two[at] - 2 * table.cost(*at))
                    .min()
                    .unwrap();
                assert!(both > table.points.most, "{one:?} and {two:?} take only {both}");
            }
        }
        let enough = SHIPPED_FORGE.replacen("most: 18", "most: 41", 1);
        assert!(ForgeTable::from_ron(&enough).unwrap_err().0.contains("whole tree"));
    }

    /// Reads `lines` as a save's and settles them; the gold given back too.
    fn settled(lines: &str) -> (ForgeBuilds, u64) {
        let mut builds = ForgeBuilds::default();
        for line in lines.lines() {
            let (key, value) = line.split_once('=').unwrap();
            assert!(builds.read(key.strip_prefix("forge.").unwrap(), value), "{line}");
        }
        let gold = builds.settle(&table());
        (builds, gold)
    }

    #[test]
    fn an_old_save_keeps_its_builds_and_loses_no_gold() {
        // Three nodes for 225 gold: two points' worth (60 + 100), but the
        // build is kept whole.
        let (builds, gold) = settled("forge.build.0=blade_edge,blade_haste,blade_point\nforge.spent.0=225");
        assert_eq!((builds.points, gold), (3, 65));
        assert_eq!(builds.active().nodes.len(), 3);
        assert_eq!(builds.refunded, 65, "told on the Forge screen");

        // Every node in every build: all the points, the rest back as gold,
        // and builds that fit and hang together.
        let all: Vec<&str> = ForgeNode::ALL.iter().map(|node| node.slug()).collect();
        let lines: Vec<String> =
            (0..3).map(|n| format!("forge.build.{n}={}\nforge.spent.{n}=9090", all.join(","))).collect();
        let (builds, gold) = settled(&lines.join("\n"));
        let table = table();
        let price: u64 = (0..table.points.most).filter_map(|points| table.point_price(points)).sum();
        assert_eq!((builds.points, gold), (table.points.most, 3 * 9090 - price));
        for build in &builds.builds {
            let taken = table.points_of(&build.nodes);
            assert!(taken <= builds.points && taken + table.cost.keystone > builds.points, "{taken}");
            let mut grown = with_points(builds.points);
            while let Some(&next) = build.nodes.iter().find(|&&node| grown.active().can_reach(node, &table)) {
                grown.take(next, &table).unwrap();
            }
            assert_eq!(&grown.builds[0], build, "every node still hangs on the start");
        }

        // An old build of the game wrote over a save with points.
        let (builds, gold) = settled("forge.points=2\nforge.build.0=ember_spark\nforge.spent.0=60");
        assert_eq!((builds.points, gold), (2, 60));
        assert_eq!(settled("forge.points=999").0.points, table.points.most, "never more than there are");

        // A save with points is settled already.
        let (builds, gold) = settled("forge.points=2\nforge.build.0=ember_spark");
        assert_eq!((builds.points, gold), (2, 0));
        assert_eq!(settled(""), (ForgeBuilds::default(), 0));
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
        let mut builds = with_points(4);
        builds.builds[2] = ForgeBuild::of([ForgeNode::EmberSpark]);
        assert!(builds.select(1));
        builds.take(ForgeNode::BladeEdge, &table).unwrap();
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
