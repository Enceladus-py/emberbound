//! Realm context: the lands a run can be played in, each with its own
//! ground, monster mix and chain of bosses.
//!
//! How a realm's ground is generated, which monsters roam it and which
//! bosses rule it are data: [`Realms`] is read from
//! `assets/data/realms.ron`, which every build embeds. A realm is playable
//! once the file lists it; [`Realms::resolve`] turns any pick into a
//! playable one (Emberwood in place of a realm still to come).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::encounter::{BossStep, Stage, validate_stages};
use crate::profile::RealmId;
use crate::tuning::{TuningError, check_numbers};

/// How a realm's ground is laid out by the chunk generator
/// ([`crate::chunk::generate_chunk`]). Three smooth noise layers,
/// elevation, forest and meadow, each in `0..1`, and a few random chances
/// pick each tile, checked in this order:
/// water below `water`, sand below `sand`, a tree where forest is above
/// `forest` (with chance `tree_chance`), a rock where elevation is above
/// `rock_above` (with chance `rock_chance`), a ruin with chance
/// `ruin_chance`, flowers where meadow is above `flowers`, tall grass where
/// it is below `tall_grass`, dirt where elevation is above `dirt`, and
/// grass everywhere else.
///
/// `layout` sets the shape the land takes beyond those patches (see
/// [`Layout`]); left out, the small patches alone.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerrainMix {
    pub water: f32,
    pub sand: f32,
    pub forest: f32,
    pub tree_chance: f32,
    pub rock_above: f32,
    pub rock_chance: f32,
    pub ruin_chance: f32,
    pub flowers: f32,
    pub tall_grass: f32,
    pub dirt: f32,
    #[serde(default, skip_serializing_if = "Layout::is_patches")]
    pub layout: Layout,
}

/// The shape a realm's land takes, so that each realm reads as its own
/// place and not as the woods in other colours.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Layout {
    /// Round patches of water, groves, meadows and paths, small and close.
    #[default]
    Patches,
    /// Yarpak Woods (#437): the same patches, but its obstacles gather in
    /// fewer, larger ones, with open glades to run through between them:
    /// ponds and rocky knolls about `pond` tiles across and thickets about
    /// `thicket`.
    Glades { pond: i32, thicket: i32 },
    /// Kumsar's dunes: long rows of sand lying across the wind, with flat
    /// hardpan lanes between them. The wind blows towards `wind` degrees
    /// (0 is east, 90 north); one row and its lane span `spacing` tiles,
    /// the lane taking `lane` of that (more or less, as the rows wander).
    /// Rock stands in clusters in the lanes (`rock_above` and
    /// `rock_chance`), bones lie there (`ruin_chance`), scrub lines the
    /// foot of each dune (`tall_grass` of it), cacti stand on the lower
    /// slopes (`forest`, `tree_chance`), and the rare oasis (`water`,
    /// `sand`) is ringed by blooms (`flowers`, here the chance a bloom
    /// is left out). `dirt` is not read: the lanes are the bare ground.
    Dunes { wind: f32, spacing: f32, lane: f32 },
    /// Sazkara's marsh: winding channels of dark water between low
    /// hummocks, about `spacing` tiles apart, the water filling `width` of
    /// the way from one channel's middle to the next. Muddy banks edge
    /// each channel, reeds grow on `tall_grass` of them and drowned ruins
    /// stand there (`ruin_chance`). Boardwalks cross the water every
    /// `crossing` tiles, so no hummock is cut off. On the hummocks: the
    /// odd black pool (`water`, ringed by mud to `sand`), stands of dead
    /// trees (`forest`, `tree_chance`), mossy stones on the highest ground
    /// (`rock_above`, `rock_chance`), mist blooms (`flowers`) and bare
    /// mud on the tops (`dirt`, from the channel's middle).
    Channels { spacing: f32, width: f32, crossing: i32 },
    /// Kulzar's lava rivers: long braided flows running towards
    /// `downhill` degrees (0 is east, 90 north), about `spacing` tiles
    /// apart, the lava filling `width` of the way from one river's middle
    /// to the next. A narrow molten bank (the realm's burning ground) edges
    /// each river, and crusts of cooled basalt cross it here and there
    /// (and every 18 tiles downhill for sure, so no land is cut off).
    /// Between the rivers lie terraces of basalt, scorched near the banks,
    /// with cinder cones of boulders in clusters (`rock_above`,
    /// `rock_chance`), the odd charred tree (`forest`, `tree_chance`),
    /// burnt shrines (`ruin_chance`), drifts of ash (`flowers`) and cinder
    /// scrub (`tall_grass`). `water`, `sand` and `dirt` are not read.
    Flows { downhill: f32, spacing: f32, width: f32 },
    /// Buzkar's snowfields: wind-carved drifts lying across the wind
    /// (towards `wind` degrees, 0 east and 90 north), a ridge every
    /// `spacing` tiles with wind-scoured frozen earth between them, and
    /// broad frozen lakes (`water`, their snowy shores to `sand`), each
    /// ringed by dark pines (`tree_chance` of the ring). Rows of pines
    /// stand along the drifts' crests (`forest` of them in a row), ice
    /// spires rise in clusters on the scoured ground (`rock_above`,
    /// `rock_chance`), and there are rare snow blooms (`flowers`), frozen
    /// scrub (`tall_grass`), scoured earth (`dirt` of the troughs) and
    /// buried ruins (`ruin_chance`).
    Drifts { wind: f32, spacing: f32 },
}

impl Layout {
    fn is_patches(&self) -> bool {
        *self == Self::Patches
    }
}

impl Default for TerrainMix {
    /// Emberwood's ground: thickets, ponds and knolls with glades between.
    fn default() -> Self {
        Self {
            water: 0.16,
            sand: 0.21,
            forest: 0.74,
            tree_chance: 0.8,
            rock_above: 0.85,
            rock_chance: 0.5,
            ruin_chance: 0.0015,
            flowers: 0.71,
            tall_grass: 0.34,
            dirt: 0.62,
            layout: Layout::Glades { pond: 14, thicket: 10 },
        }
    }
}

/// Molten ground: in a realm with lava, the banks of its rivers (the
/// tiles laid as sand, round the deep lava laid as water, which nothing on
/// foot crosses) burn the hero standing on them, a blow of `damage` (armour,
/// mercy frames and the defensive boons apply, so it lands again only once
/// the hero's mercy window after a blow is over).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lava {
    pub damage: f32,
}

/// What a realm is made of, as read from `assets/data/realms.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealmSpec {
    pub terrain: TerrainMix,
    /// Which monsters a wave may bring, and how often, as the run goes on.
    /// The last stage reached (by bosses slain, then by seconds) applies.
    pub stages: Vec<Stage>,
    /// The realm's bosses in the order they are fought, each with the kills
    /// that lure it out. The last one's fall clears the realm, and bosses
    /// of every realm come through its broken gate (#553). A chain is as
    /// long as the realm needs.
    pub bosses: Vec<BossStep>,
    /// The encore's own bosses (#359): once the realm is cleared they are
    /// the first through its broken gate.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub encore: Vec<crate::bestiary::BossKind>,
    /// Whether the banks of its rivers are lava that burns (Kulzar's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lava: Option<Lava>,
}

impl RealmSpec {
    /// Every kind of monster the director's waves bring here, in the order
    /// the data lists them; with `before_first_boss`, only the kinds of the
    /// stages before a boss has fallen. Run objectives name kinds from it.
    pub fn monsters(&self, before_first_boss: bool) -> Vec<crate::bestiary::MonsterKind> {
        let mut kinds = Vec::new();
        for stage in self.stages.iter().filter(|stage| !before_first_boss || stage.dragons_slain == 0) {
            for (kind, _) in &stage.monsters {
                if !kinds.contains(kind) {
                    kinds.push(*kind);
                }
            }
        }
        kinds
    }

    /// The kinds the waves bring after `dragons_slain` bosses and `seconds`
    /// of a run.
    pub fn monsters_at(&self, dragons_slain: u32, seconds: f32) -> Vec<crate::bestiary::MonsterKind> {
        let stage = crate::encounter::stage_of(&self.stages, dragons_slain, seconds);
        stage.monsters.iter().map(|(kind, _)| *kind).collect()
    }

    /// The boss that leads the last step of the chain: in a realm whose
    /// last step is one boss, the one whose fall wins a run.
    pub fn final_boss(&self) -> Option<crate::bestiary::BossKind> {
        self.bosses.last().map(|step| step.boss)
    }

    /// How many bosses the realm's chain holds, counting every boss of a
    /// step that brings several: slay them all to win.
    pub fn chain_length(&self) -> u32 {
        self.bosses.iter().map(BossStep::len).sum()
    }

    /// Whether the fall of `boss`, with `slain` bosses slain in the run so
    /// far (that one included), wins the run: it is a boss of the chain's
    /// last step, and that step is over. A last step of one boss is over
    /// when it falls; one of several, only once every boss of the chain
    /// has fallen.
    pub fn wins_on(&self, boss: crate::bestiary::BossKind, slain: u32) -> bool {
        self.bosses.last().is_some_and(|step| {
            step.bosses().any(|last| last == boss) && (step.len() == 1 || slain >= self.chain_length())
        })
    }
}

/// Every playable realm, as read from `assets/data/realms.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Realms {
    /// Objectives to finish in a realm before the next one opens (see
    /// [`crate::profile::Profile::has_realm`]).
    #[serde(default = "Realms::default_objectives_to_unlock")]
    pub objectives_to_unlock: u32,
    pub realms: BTreeMap<RealmId, RealmSpec>,
}

/// The shipped realms file, embedded in every build.
pub const SHIPPED_REALMS: &str = include_str!("../../../assets/data/realms.ron");

impl Default for Realms {
    fn default() -> Self {
        Self::shipped()
    }
}

impl Realms {
    fn default_objectives_to_unlock() -> u32 {
        5
    }

    /// The realms every build ships with. Its tests make sure they load.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_REALMS).unwrap_or_else(|error| panic!("assets/data/realms.ron: {error}"))
    }

    /// Reads and validates a realms file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let realms: Realms = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        realms.validate()?;
        Ok(realms)
    }

    /// Checks Emberwood is listed, every share and chance is in `0..=1`,
    /// the monster mix is well formed and every realm has a boss chain.
    pub fn validate(&self) -> Result<(), TuningError> {
        if !self.realms.contains_key(&RealmId::Emberwood) {
            return Err(TuningError("realms: Emberwood must be listed".into()));
        }
        for (realm, spec) in &self.realms {
            let mix = &spec.terrain;
            let numbers = [
                ("water", mix.water),
                ("sand", mix.sand),
                ("forest", mix.forest),
                ("tree_chance", mix.tree_chance),
                ("rock_above", mix.rock_above),
                ("rock_chance", mix.rock_chance),
                ("ruin_chance", mix.ruin_chance),
                ("flowers", mix.flowers),
                ("tall_grass", mix.tall_grass),
                ("dirt", mix.dirt),
            ];
            let name = format!("realms.{realm:?}.terrain");
            check_numbers(&name, &numbers.map(|(field, value)| (field, value, false)))?;
            if let Some((field, _)) = numbers.iter().find(|(_, value)| *value > 1.0) {
                return Err(TuningError(format!("{name}: {field} must be at most 1")));
            }
            if mix.sand < mix.water {
                return Err(TuningError(format!("{name}: sand must be at least water")));
            }
            if let Layout::Dunes { wind, spacing, lane } = mix.layout {
                let dunes = format!("{name}.layout");
                if !wind.is_finite() {
                    return Err(TuningError(format!(
                        "{dunes}: wind must be a number of degrees, got {wind}"
                    )));
                }
                check_numbers(&dunes, &[("spacing", spacing, true), ("lane", lane, false)])?;
                if spacing < 4.0 || lane > 0.95 {
                    return Err(TuningError(format!(
                        "{dunes}: spacing must be at least 4 and lane at most 0.95"
                    )));
                }
            }
            if let Layout::Glades { pond, thicket } = mix.layout
                && (pond < 4 || thicket < 4)
            {
                return Err(TuningError(format!("{name}.layout: pond and thicket must be at least 4")));
            }
            if let Layout::Channels { spacing, width, crossing } = mix.layout {
                let channels = format!("{name}.layout");
                check_numbers(&channels, &[("spacing", spacing, true), ("width", width, true)])?;
                if spacing < 6.0 || width > 0.6 || crossing < 6 {
                    return Err(TuningError(format!(
                        "{channels}: spacing must be at least 6, width at most 0.6 and crossing at least 6"
                    )));
                }
            }
            if let Layout::Flows { downhill, spacing, width } = mix.layout {
                let flows = format!("{name}.layout");
                if !downhill.is_finite() {
                    return Err(TuningError(format!(
                        "{flows}: downhill must be a number of degrees, got {downhill}"
                    )));
                }
                check_numbers(&flows, &[("spacing", spacing, true), ("width", width, true)])?;
                if spacing < 6.0 || width > 0.6 {
                    return Err(TuningError(format!(
                        "{flows}: spacing must be at least 6 and width at most 0.6"
                    )));
                }
            }
            if let Layout::Drifts { wind, spacing } = mix.layout {
                let drifts = format!("{name}.layout");
                if !wind.is_finite() {
                    return Err(TuningError(format!(
                        "{drifts}: wind must be a number of degrees, got {wind}"
                    )));
                }
                check_numbers(&drifts, &[("spacing", spacing, true)])?;
                if spacing < 4.0 {
                    return Err(TuningError(format!("{drifts}: spacing must be at least 4")));
                }
            }
            if let Some(lava) = spec.lava {
                check_numbers(&format!("realms.{realm:?}.lava"), &[("damage", lava.damage, true)])?;
            }
            validate_stages(&format!("realms.{realm:?}.stages"), &spec.stages)?;
            let bosses = format!("realms.{realm:?}.bosses");
            if spec.bosses.is_empty() {
                return Err(TuningError(format!("{bosses}: needs at least one boss")));
            }
            for (index, step) in spec.bosses.iter().enumerate() {
                if step.kills_to_lure == 0 {
                    return Err(TuningError(format!("{bosses}[{index}]: kills_to_lure must be at least 1")));
                }
                let earlier: Vec<_> = spec.bosses[..index].iter().flat_map(BossStep::bosses).collect();
                for (at, boss) in step.bosses().enumerate() {
                    if step.bosses().take(at).any(|other| other == boss) || earlier.contains(&boss) {
                        return Err(TuningError(format!("{bosses}[{index}]: {boss:?} is listed twice")));
                    }
                }
            }
        }
        Ok(())
    }

    /// Whether `realm` can be played: the file lists it.
    pub fn is_playable(&self, realm: RealmId) -> bool {
        self.realms.contains_key(&realm)
    }

    /// The realm a run with this pick plays: Emberwood in place of a realm
    /// the file does not list.
    pub fn resolve(&self, realm: RealmId) -> RealmId {
        if self.is_playable(realm) { realm } else { RealmId::Emberwood }
    }

    /// The realm `boss` is at home in: the first whose chain or encore
    /// brings it.
    pub fn home_of(&self, boss: crate::bestiary::BossKind) -> Option<RealmId> {
        RealmId::ALL.iter().copied().find(|realm| {
            self.realms.get(realm).is_some_and(|spec| {
                spec.encore.contains(&boss) || spec.bosses.iter().any(|step| step.bosses().any(|b| b == boss))
            })
        })
    }

    /// The spec of a pick, after [`Realms::resolve`].
    pub fn spec(&self, realm: RealmId) -> &RealmSpec {
        &self.realms[&self.resolve(realm)]
    }
}

#[cfg(test)]
mod tests {
    use crate::math;

    use super::*;

    use crate::bestiary::{BossKind, MonsterKind};

    #[test]
    fn a_realms_monsters_are_listed_once_each_in_order() {
        let woods = Realms::shipped();
        let woods = woods.spec(RealmId::Emberwood);
        use MonsterKind::{Bat, Boar, Drummer, Goblin, Slime, Wyrmling};
        assert_eq!(woods.monsters(true), [Slime, Bat, Goblin, Boar, Drummer]);
        assert_eq!(woods.monsters(false), [Slime, Bat, Goblin, Boar, Drummer, Wyrmling]);
    }

    /// Regression: Emberwood's ground is the valley's, number for number.
    #[test]
    fn emberwood_keeps_todays_ground() {
        let realms = Realms::shipped();
        assert_eq!(realms.spec(RealmId::Emberwood).terrain, TerrainMix::default());
    }

    /// Emberwood's chain is the three elders, each lured later than it was
    /// before #72 (18, 30 and 42 kills), so a hero meets the first at about
    /// level five with a few boons, not level three.
    #[test]
    fn emberwood_keeps_todays_bosses_and_stages() {
        let realms = Realms::shipped();
        let woods = realms.spec(RealmId::Emberwood);
        let chain: Vec<_> = woods.bosses.iter().map(|step| (step.boss, step.kills_to_lure)).collect();
        assert_eq!(
            chain,
            [(BossKind::MossWyrm, 50), (BossKind::FrostDrake, 60), (BossKind::AshenTyrant, 75)]
        );
        assert_eq!(woods.final_boss(), Some(BossKind::AshenTyrant));
        assert_eq!(woods.stages.len(), 6);
        assert_eq!(woods.stages[0].monsters, [(MonsterKind::Slime, 1.0)]);
        let text = ron::ser::to_string_pretty(&realms, Default::default()).unwrap();
        assert_eq!(Realms::from_ron(&text), Ok(realms));
    }

    /// Share of each kind of tile in a wide stretch of a realm's ground,
    /// away from the starting clearing, over a few seeds.
    fn ground_shares(mix: &TerrainMix) -> BTreeMap<String, f32> {
        use crate::chunk::{CHUNK_SIZE, generate_realm_chunk};
        let mut counts = BTreeMap::new();
        let mut total = 0.0;
        for seed in 1..=4 {
            for cy in -4..4 {
                for cx in -4..4 {
                    let chunk = generate_realm_chunk(seed, mix, cx, cy);
                    for (lx, ly) in (0..CHUNK_SIZE).flat_map(|y| (0..CHUNK_SIZE).map(move |x| (x, y))) {
                        let tile = chunk.tile(lx, ly);
                        *counts.entry(format!("{tile:?}")).or_insert(0.0) += 1.0;
                        total += 1.0;
                    }
                }
            }
        }
        counts.values_mut().for_each(|count| *count /= total);
        counts
    }

    /// Buzkar (#190): snowfields, frozen ponds and dark pines, with fewer
    /// flowers and ruins than the woods. Its open ground (drawn as snow)
    /// covers most of the land.
    #[test]
    fn buzkar_lays_out_snowfields_frozen_ponds_and_pines() {
        let realms = Realms::shipped();
        assert!(realms.is_playable(RealmId::Frostfang));
        assert_eq!(realms.resolve(RealmId::Frostfang), RealmId::Frostfang);
        let (snow, woods) = (realms.spec(RealmId::Frostfang), realms.spec(RealmId::Emberwood));

        let (snow, woods) = (ground_shares(&snow.terrain), ground_shares(&woods.terrain));
        let share = |shares: &BTreeMap<String, f32>, tiles: &[&str]| -> f32 {
            tiles.iter().map(|tile| shares.get(*tile).copied().unwrap_or(0.0)).sum()
        };
        let open = ["Grass", "TallGrass", "Flowers", "Dirt"];
        assert!(share(&snow, &open) > 0.5, "mostly snowfields: {snow:?}");
        assert!(share(&snow, &["Grass"]) > share(&woods, &["Grass"]), "more plain snow: {snow:?}");
        for (more, tile) in [(true, "Water"), (true, "Tree"), (false, "Flowers"), (false, "Ruin")] {
            let (in_snow, in_woods) = (share(&snow, &[tile]), share(&woods, &[tile]));
            let verdict = if more { in_snow > in_woods * 1.1 } else { in_snow < in_woods * 0.75 };
            assert!(verdict, "{tile}: {in_snow} in Buzkar against {in_woods} in the woods");
        }
    }

    /// Buzkar's waves (#191) are its own monsters only, brought in over the
    /// run: frost slimes from the start, ice bats and snow wolves after a
    /// while, yetis once a boss has fallen.
    #[test]
    fn buzkar_sends_its_own_monsters_in_over_the_run() {
        use MonsterKind::*;
        let realms = Realms::shipped();
        let (snow, woods) = (realms.spec(RealmId::Frostfang), realms.spec(RealmId::Emberwood));
        let kinds = |spec: &RealmSpec, upto: usize| -> Vec<MonsterKind> {
            let mut kinds: Vec<_> =
                spec.stages[..=upto].iter().flat_map(|s| s.monsters.iter().map(|(k, _)| *k)).collect();
            kinds.sort_by_key(|kind| format!("{kind:?}"));
            kinds.dedup();
            kinds
        };
        assert_eq!(snow.stages[0].monsters, [(FrostSlime, 1.0)]);
        let all = kinds(snow, snow.stages.len() - 1);
        assert_eq!(all, [FrostSlime, FrostSprite, IceBat, IceThrower, SnowWolf, Yeti]);
        assert!(all.iter().all(|kind| !kinds(woods, woods.stages.len() - 1).contains(kind)));
        let first_elder = snow.stages.iter().position(|stage| stage.dragons_slain > 0).unwrap();
        assert!(!kinds(snow, first_elder - 1).contains(&Yeti), "no yetis before a boss falls");
    }

    /// Buzkar's chain (#192) is its own: the Yeti chieftain, the Frost
    /// shaman, then Buzhan's true form, lured by the woods' counts. The
    /// woods keep their elders, and fight none of Buzkar's.
    #[test]
    fn buzkar_fights_its_own_chain_ending_with_buzhans_true_form() {
        let realms = Realms::shipped();
        let (snow, woods) = (realms.spec(RealmId::Frostfang), realms.spec(RealmId::Emberwood));
        let chain: Vec<_> = snow.bosses.iter().map(|step| (step.boss, step.kills_to_lure)).collect();
        assert_eq!(
            chain,
            [(BossKind::YetiChieftain, 50), (BossKind::FrostShaman, 60), (BossKind::FrostDrakeTrue, 75)]
        );
        assert_eq!(snow.final_boss(), Some(BossKind::FrostDrakeTrue));
        assert!(!woods.bosses.iter().any(|step| chain.iter().any(|(boss, _)| *boss == step.boss)));
    }

    /// Kumsar (#193): dunes, scarce oases, scattered cacti, sandstone and
    /// bleached bones. Its open ground (drawn as dunes) covers most of the
    /// land; it has less water and fewer trees than the woods, and more
    /// rock, bare hardpan and bones.
    #[test]
    fn kumsar_lays_out_dunes_oases_cacti_and_bones() {
        let realms = Realms::shipped();
        assert!(realms.is_playable(RealmId::Sunscar));
        assert_eq!(realms.resolve(RealmId::Sunscar), RealmId::Sunscar);
        let (dunes, woods) = (realms.spec(RealmId::Sunscar), realms.spec(RealmId::Emberwood));

        let (dunes, woods) = (ground_shares(&dunes.terrain), ground_shares(&woods.terrain));
        let share = |shares: &BTreeMap<String, f32>, tiles: &[&str]| -> f32 {
            tiles.iter().map(|tile| shares.get(*tile).copied().unwrap_or(0.0)).sum()
        };
        let open = ["Grass", "TallGrass", "Flowers", "Dirt"];
        assert!(share(&dunes, &open) > 0.6, "mostly dunes: {dunes:?}");
        assert!(share(&dunes, &["Water"]) > 0.0, "an oasis here and there: {dunes:?}");
        let verdicts = [
            (false, "Water"),
            (false, "Tree"),
            (false, "Flowers"),
            (true, "Rock"),
            (true, "Dirt"),
            (true, "Ruin"),
        ];
        for (more, tile) in verdicts {
            let (in_dunes, in_woods) = (share(&dunes, &[tile]), share(&woods, &[tile]));
            let verdict = if more { in_dunes > in_woods * 1.1 } else { in_dunes < in_woods * 0.75 };
            assert!(verdict, "{tile}: {in_dunes} in Kumsar against {in_woods} in the woods");
        }
    }

    /// A slip in Kumsar's dunes is refused like any other: an unknown
    /// field, too narrow a row, or lanes with no dune left between them.
    #[test]
    fn dunes_refuse_a_slip() {
        let shipped = "Dunes(wind: 35.0, spacing: 11.0, lane: 0.28)";
        assert!(SHIPPED_REALMS.contains(shipped));
        let with = |dunes: &str| Realms::from_ron(&SHIPPED_REALMS.replace(shipped, dunes));
        assert!(with("Dunes(wind: 35.0, spacing: 11.0, lane: 0.28, spaceing: 2.0)").is_err());
        assert!(
            with("Dunes(wind: 35.0, spacing: 3.0, lane: 0.28)")
                .unwrap_err()
                .0
                .contains("Sunscar.terrain.layout: spacing")
        );
        assert!(with("Dunes(wind: 35.0, spacing: 11.0, lane: 0.96)").unwrap_err().0.contains("at most 0.95"));
        assert!(with("Dunes(wind: 35.0, spacing: 11.0, lane: -0.1)").is_err());
        // The wind may blow any way round.
        assert!(with("Dunes(wind: -145.0, spacing: 11.0, lane: 0.28)").is_ok());
    }

    /// Kumsar's land is shaped, not only coloured: its hardpan lies in
    /// long lanes between rows of dunes, across the wind, so a step along
    /// a lane stays on hardpan far more often than a step across it. The
    /// woods' paths are patches, the same every way.
    #[test]
    fn kumsar_lies_in_rows_of_dunes_across_the_wind() {
        use crate::chunk::generate_realm_chunk;
        use crate::world::Tile;
        let realms = Realms::shipped();
        let keeps_to_lanes = |mix: &TerrainMix| -> (f32, f32) {
            let Layout::Dunes { wind, .. } = mix.layout else { return (0.0, 0.0) };
            let (along, across) = {
                let a = wind.to_radians();
                // One tile along a row (across the wind) and one with it.
                ((-math::sin(a), math::cos(a)), (math::cos(a), math::sin(a)))
            };
            let (mut on_along, mut on_across, mut lanes) = (0.0, 0.0, 0.0);
            for seed in 1..=3 {
                let tile = |x: i32, y: i32| {
                    let ((cx, cy), (lx, ly)) = crate::chunk::chunk_coords(x, y);
                    generate_realm_chunk(seed, mix, cx, cy).tile(lx, ly)
                };
                for y in (-60..60).step_by(3) {
                    for x in (-60..60).step_by(3) {
                        if tile(x, y) != Tile::Dirt {
                            continue;
                        }
                        lanes += 1.0;
                        let step = |(dx, dy): (f32, f32)| {
                            tile(x + (dx * 2.0).round() as i32, y + (dy * 2.0).round() as i32) == Tile::Dirt
                        };
                        on_along += f32::from(u8::from(step(along)));
                        on_across += f32::from(u8::from(step(across)));
                    }
                }
            }
            (on_along / lanes, on_across / lanes)
        };
        let (along, across) = keeps_to_lanes(&realms.spec(RealmId::Sunscar).terrain);
        assert!(along > 0.5 && across < along * 0.6, "along a lane {along}, across it {across}");
        assert_eq!(realms.spec(RealmId::Emberwood).terrain.layout, Layout::Glades { pond: 14, thicket: 10 });
    }

    /// Sazkara's land is shaped, not only coloured (#270): its water runs
    /// in narrow winding channels, so nearly every water tile has dry
    /// ground within two tiles, where the woods' water lies in round
    /// pools. And the channels never wall the hero in: from the clearing,
    /// over the boardwalks and fords, most of the marsh is reachable.
    #[test]
    fn sazkara_runs_in_narrow_channels_the_hero_can_cross() {
        use crate::chunk::ChunkedWorld;
        use crate::world::Tile;
        let realms = Realms::shipped();
        let marsh = realms.spec(RealmId::Marsh).terrain;
        assert!(matches!(marsh.layout, Layout::Channels { .. }));
        let near_land = |mix: TerrainMix| -> f32 {
            let (mut water, mut by_land) = (0.0, 0.0);
            for seed in 1..=3 {
                let mut world = ChunkedWorld::with_terrain(seed, 64, mix);
                for y in (-80..80).step_by(2) {
                    for x in (-80..80).step_by(2) {
                        if world.tile_at(x, y) != Tile::Water {
                            continue;
                        }
                        water += 1.0;
                        let dry = (-2..=2)
                            .flat_map(|dy| (-2..=2).map(move |dx| (dx, dy)))
                            .any(|(dx, dy)| world.tile_at(x + dx, y + dy) != Tile::Water);
                        by_land += f32::from(u8::from(dry));
                    }
                }
            }
            by_land / water
        };
        let (channels, pools) = (near_land(marsh), near_land(TerrainMix::default()));
        assert!(channels > 0.95 && channels > pools + 0.1, "channels {channels}, pools {pools}");

        for seed in 0..12 {
            let mut world = ChunkedWorld::with_terrain(seed * 7919, 64, marsh);
            let radius: i32 = 48;
            let mut seen = std::collections::HashSet::new();
            let mut stack = vec![(0i32, 0i32)];
            while let Some((x, y)) = stack.pop() {
                if x.abs() > radius
                    || y.abs() > radius
                    || !world.tile_at(x, y).is_walkable()
                    || !seen.insert((x, y))
                {
                    continue;
                }
                stack.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            }
            let walkable = (-radius..=radius)
                .flat_map(|y| (-radius..=radius).map(move |x| (x, y)))
                .filter(|&(x, y)| world.tile_at(x, y).is_walkable())
                .count();
            assert!(seen.len() * 10 > walkable * 9, "seed {seed}: {} of {walkable} reachable", seen.len());
        }
    }

    /// Kulzar's land is shaped, not only coloured (#268): its lava runs in
    /// long rivers downhill, so a step downhill from lava stays in lava
    /// far more often than a step across the flow, and crusts of cooled
    /// basalt cross the rivers often enough that most of the land is
    /// reachable on foot from the clearing.
    #[test]
    fn kulzar_lava_runs_downhill_in_rivers_the_hero_can_cross() {
        use crate::chunk::ChunkedWorld;
        use crate::world::Tile;
        let realms = Realms::shipped();
        let caldera = realms.spec(RealmId::Caldera).terrain;
        let Layout::Flows { downhill, .. } = caldera.layout else { panic!("Kulzar's rivers flow") };
        let a = downhill.to_radians();
        let (along, across) = ((math::cos(a), math::sin(a)), (-math::sin(a), math::cos(a)));
        let (mut lava, mut on_along, mut on_across) = (0.0, 0.0, 0.0);
        for seed in 1..=3 {
            let mut world = ChunkedWorld::with_terrain(seed, 64, caldera);
            for y in (-80..80).step_by(3) {
                for x in (-80..80).step_by(3) {
                    if world.tile_at(x, y) != Tile::Water {
                        continue;
                    }
                    lava += 1.0;
                    let mut step = |(dx, dy): (f32, f32)| {
                        let to = (x + (dx * 8.0).round() as i32, y + (dy * 8.0).round() as i32);
                        f32::from(u8::from(world.tile_at(to.0, to.1) == Tile::Water))
                    };
                    on_along += step(along);
                    on_across += step(across);
                }
            }
        }
        let (along, across) = (on_along / lava, on_across / lava);
        assert!(along > 0.35 && across < along * 0.4, "downhill {along}, across {across}");

        for seed in 0..12 {
            let mut world = ChunkedWorld::with_terrain(seed * 7919, 64, caldera);
            let radius: i32 = 48;
            let mut seen = std::collections::HashSet::new();
            let mut stack = vec![(0i32, 0i32)];
            while let Some((x, y)) = stack.pop() {
                if x.abs() > radius
                    || y.abs() > radius
                    || !world.tile_at(x, y).is_walkable()
                    || !seen.insert((x, y))
                {
                    continue;
                }
                stack.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            }
            let walkable = (-radius..=radius)
                .flat_map(|y| (-radius..=radius).map(move |x| (x, y)))
                .filter(|&(x, y)| world.tile_at(x, y).is_walkable())
                .count();
            assert!(seen.len() * 10 > walkable * 8, "seed {seed}: {} of {walkable} reachable", seen.len());
        }
    }

    /// Buzkar's land is shaped, not only coloured (#267): its frozen lakes
    /// are broad and few, so much more of the ice lies far from any shore
    /// than in the woods' small ponds; and neither the lakes nor the
    /// drifts cut the hero off (snowy pressure ridges cross the ice).
    #[test]
    fn buzkar_lays_out_broad_lakes_ringed_by_pines_between_drifts() {
        use crate::chunk::ChunkedWorld;
        use crate::world::Tile;
        let realms = Realms::shipped();
        let snow = realms.spec(RealmId::Frostfang).terrain;
        assert!(matches!(snow.layout, Layout::Drifts { .. }));
        // How much of the ground is water three tiles or more from any shore.
        let deep = |mix: TerrainMix| -> f32 {
            let (mut ground, mut deep) = (0.0, 0.0);
            for seed in 1..=3 {
                let mut world = ChunkedWorld::with_terrain(seed, 64, mix);
                for y in (-80..80).step_by(2) {
                    for x in (-80..80).step_by(2) {
                        ground += 1.0;
                        let open = (-3..=3)
                            .flat_map(|dy| (-3..=3).map(move |dx| (dx, dy)))
                            .all(|(dx, dy)| world.tile_at(x + dx, y + dy) == Tile::Water);
                        deep += f32::from(u8::from(open));
                    }
                }
            }
            deep / ground
        };
        let (lakes, ponds) = (deep(snow), deep(TerrainMix::default()));
        assert!(lakes > ponds * 2.0, "deep ice {lakes} against the woods' {ponds}");

        for seed in 0..12 {
            let mut world = ChunkedWorld::with_terrain(seed * 7919, 64, snow);
            let radius: i32 = 48;
            let mut seen = std::collections::HashSet::new();
            let mut stack = vec![(0i32, 0i32)];
            while let Some((x, y)) = stack.pop() {
                if x.abs() > radius
                    || y.abs() > radius
                    || !world.tile_at(x, y).is_walkable()
                    || !seen.insert((x, y))
                {
                    continue;
                }
                stack.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            }
            let walkable = (-radius..=radius)
                .flat_map(|y| (-radius..=radius).map(move |x| (x, y)))
                .filter(|&(x, y)| world.tile_at(x, y).is_walkable())
                .count();
            assert!(seen.len() * 10 > walkable * 8, "seed {seed}: {} of {walkable} reachable", seen.len());
        }
    }

    /// A slip in Sazkara's channels is refused like any other.
    #[test]
    fn channels_refuse_a_slip() {
        let shipped = "Channels(spacing: 20.0, width: 0.2, crossing: 28)";
        assert!(SHIPPED_REALMS.contains(shipped));
        let with = |channels: &str| Realms::from_ron(&SHIPPED_REALMS.replace(shipped, channels));
        assert!(with("Channels(spacing: 20.0, width: 0.2, crossing: 28, wdith: 1.0)").is_err());
        assert!(with("Channels(spacing: 4.0, width: 0.2, crossing: 28)").unwrap_err().0.contains("Marsh"));
        assert!(with("Channels(spacing: 20.0, width: 0.7, crossing: 28)").is_err());
        assert!(with("Channels(spacing: 20.0, width: 0.2, crossing: 3)").is_err());
        assert!(with("Channels(spacing: 20.0, width: 0.0, crossing: 28)").is_err());
    }

    /// Kumsar's waves (#193) are its own monsters only: dune scorpions and
    /// scarab swarms from the start, mummy archers after a while, sand
    /// wurms once a boss has fallen.
    #[test]
    fn kumsar_sends_its_own_monsters_in_over_the_run() {
        use MonsterKind::*;
        let realms = Realms::shipped();
        let kinds = |spec: &RealmSpec, upto: usize| -> Vec<MonsterKind> {
            let mut kinds: Vec<_> =
                spec.stages[..=upto].iter().flat_map(|s| s.monsters.iter().map(|(k, _)| *k)).collect();
            kinds.sort_by_key(|kind| format!("{kind:?}"));
            kinds.dedup();
            kinds
        };
        let dunes = realms.spec(RealmId::Sunscar);
        assert_eq!((kinds(dunes, 0), kinds(dunes, 1)), (vec![Scarab], vec![DuneScorpion, Scarab]));
        let all = kinds(dunes, dunes.stages.len() - 1);
        assert_eq!(all, [BurstBeetle, DuneScorpion, MummyArcher, SandWurm, Scarab, Vulture]);
        for other in [RealmId::Emberwood, RealmId::Frostfang] {
            let spec = realms.spec(other);
            assert!(all.iter().all(|kind| !kinds(spec, spec.stages.len() - 1).contains(kind)), "{other:?}");
        }
        let first_boss = dunes.stages.iter().position(|stage| stage.dragons_slain > 0).unwrap();
        assert!(!kinds(dunes, first_boss - 1).contains(&SandWurm), "no wurms before a boss falls");
    }

    /// Sazkara (#194): dark water, reed beds, drowned trees and sunken
    /// ruins. More of its land is water and reeds than the woods', and
    /// less of it is plain open ground or rock.
    #[test]
    fn sazkara_lays_out_dark_water_reeds_and_drowned_trees() {
        let realms = Realms::shipped();
        assert!(realms.is_playable(RealmId::Marsh));
        assert_eq!(realms.resolve(RealmId::Marsh), RealmId::Marsh);
        let (marsh, woods) = (realms.spec(RealmId::Marsh), realms.spec(RealmId::Emberwood));

        let (marsh, woods) = (ground_shares(&marsh.terrain), ground_shares(&woods.terrain));
        let share = |shares: &BTreeMap<String, f32>, tiles: &[&str]| -> f32 {
            tiles.iter().map(|tile| shares.get(*tile).copied().unwrap_or(0.0)).sum()
        };
        let open = ["Grass", "TallGrass", "Flowers", "Dirt", "Sand"];
        assert!(share(&marsh, &open) > 0.5, "still mostly walkable: {marsh:?}");
        let verdicts =
            [(true, "Water"), (true, "Sand"), (true, "TallGrass"), (true, "Ruin"), (false, "Grass")];
        for (more, tile) in verdicts {
            let (in_marsh, in_woods) = (share(&marsh, &[tile]), share(&woods, &[tile]));
            let verdict = if more { in_marsh > in_woods * 1.1 } else { in_marsh < in_woods * 0.75 };
            assert!(verdict, "{tile}: {in_marsh} in Sazkara against {in_woods} in the woods");
        }
    }

    /// Sazkara's waves (#194) are its own monsters only: leeches and bog
    /// toads from the start, wisps after a while, drowned knights once a
    /// boss has fallen.
    #[test]
    fn sazkara_sends_its_own_monsters_in_over_the_run() {
        use MonsterKind::*;
        let realms = Realms::shipped();
        let kinds = |spec: &RealmSpec, upto: usize| -> Vec<MonsterKind> {
            let mut kinds: Vec<_> =
                spec.stages[..=upto].iter().flat_map(|s| s.monsters.iter().map(|(k, _)| *k)).collect();
            kinds.sort_by_key(|kind| format!("{kind:?}"));
            kinds.dedup();
            kinds
        };
        let marsh = realms.spec(RealmId::Marsh);
        // Leeches alone for the first moments (#72), then the toads too.
        assert_eq!(kinds(marsh, 0), [Leech]);
        assert_eq!(kinds(marsh, 1), [BogToad, Leech]);
        let all = kinds(marsh, marsh.stages.len() - 1);
        assert_eq!(all, [BogToad, Crocodile, DrownedKnight, Leech, Mosquito, Wisp]);
        for other in [RealmId::Emberwood, RealmId::Frostfang, RealmId::Sunscar] {
            let spec = realms.spec(other);
            assert!(all.iter().all(|kind| !kinds(spec, spec.stages.len() - 1).contains(kind)), "{other:?}");
        }
        let first_boss = marsh.stages.iter().position(|stage| stage.dragons_slain > 0).unwrap();
        assert!(!kinds(marsh, first_boss - 1).contains(&DrownedKnight), "no knights before a boss falls");
    }

    /// Kulzar (#195): basalt, lava rivers edged with molten banks, many
    /// boulders and falling ash. More of its land is lava (river and bank)
    /// and rock than the woods', fewer trees stand on it, and its banks
    /// burn; no other realm's do.
    #[test]
    fn kulzar_lays_out_basalt_lava_rivers_and_ash() {
        let realms = Realms::shipped();
        assert!(realms.is_playable(RealmId::Caldera));
        assert_eq!(realms.resolve(RealmId::Caldera), RealmId::Caldera);
        let (caldera, woods) = (realms.spec(RealmId::Caldera), realms.spec(RealmId::Emberwood));
        assert!(caldera.lava.is_some_and(|lava| lava.damage > 0.0), "its banks burn");
        for (realm, spec) in realms.realms.iter().filter(|(realm, _)| **realm != RealmId::Caldera) {
            assert_eq!(spec.lava, None, "{realm:?}");
        }

        let (caldera, woods) = (ground_shares(&caldera.terrain), ground_shares(&woods.terrain));
        let share = |shares: &BTreeMap<String, f32>, tiles: &[&str]| -> f32 {
            tiles.iter().map(|tile| shares.get(*tile).copied().unwrap_or(0.0)).sum()
        };
        let open = ["Grass", "TallGrass", "Flowers", "Dirt"];
        assert!(share(&caldera, &open) > 0.5, "still mostly walkable, and safe: {caldera:?}");
        assert!(share(&caldera, &["Sand"]) < 0.12, "the burning banks are narrow: {caldera:?}");
        let verdicts = [(true, "Water"), (true, "Rock"), (true, "Flowers"), (false, "Tree")];
        for (more, tile) in verdicts {
            let (in_caldera, in_woods) = (share(&caldera, &[tile]), share(&woods, &[tile]));
            let verdict = if more { in_caldera > in_woods * 1.1 } else { in_caldera < in_woods * 0.75 };
            assert!(verdict, "{tile}: {in_caldera} in Kulzar against {in_woods} in the woods");
        }
    }

    /// Kulzar's waves (#195) are its own monsters only: magma slimes and ash
    /// wraiths from the start, imps after a while, obsidian golems once a
    /// boss has fallen.
    #[test]
    fn kulzar_sends_its_own_monsters_in_over_the_run() {
        use MonsterKind::*;
        let realms = Realms::shipped();
        let kinds = |spec: &RealmSpec, upto: usize| -> Vec<MonsterKind> {
            let mut kinds: Vec<_> =
                spec.stages[..=upto].iter().flat_map(|s| s.monsters.iter().map(|(k, _)| *k)).collect();
            kinds.sort_by_key(|kind| format!("{kind:?}"));
            kinds.dedup();
            kinds
        };
        let caldera = realms.spec(RealmId::Caldera);
        assert_eq!((kinds(caldera, 0), kinds(caldera, 1)), (vec![AshWraith], vec![AshWraith, MagmaSlime]));
        let all = kinds(caldera, caldera.stages.len() - 1);
        assert_eq!(all, [AshWraith, CinderBomb, EmberHound, Imp, MagmaSlime, ObsidianGolem]);
        for other in [RealmId::Emberwood, RealmId::Frostfang, RealmId::Sunscar, RealmId::Marsh] {
            let spec = realms.spec(other);
            assert!(all.iter().all(|kind| !kinds(spec, spec.stages.len() - 1).contains(kind)), "{other:?}");
        }
        let first_boss = caldera.stages.iter().position(|stage| stage.dragons_slain > 0).unwrap();
        assert!(!kinds(caldera, first_boss - 1).contains(&ObsidianGolem), "no golems before a boss falls");
    }

    #[test]
    fn malformed_lava_is_refused() {
        let cold = SHIPPED_REALMS.replace("lava: Some((damage: 1.0))", "lava: Some((damage: 0.0))");
        assert!(Realms::from_ron(&cold).unwrap_err().0.contains("realms.Caldera.lava: damage"));
        let unknown =
            SHIPPED_REALMS.replace("lava: Some((damage: 1.0))", "lava: Some((damage: 1.0, heat: 1.0))");
        assert!(Realms::from_ron(&unknown).is_err());
    }

    /// Sazkara's chain (#194) is its own and four bosses long: the Drowned
    /// captain, the Bog witch and the Leech mother, lured as in the woods
    /// (the first sooner), then Yedra, the Hydra, lured by twelve more; none of them is
    /// fought anywhere else, and the Hydra's fall wins the run.
    #[test]
    fn sazkara_fights_its_own_bosses() {
        use BossKind::*;
        let realms = Realms::shipped();
        let (marsh, woods) = (realms.spec(RealmId::Marsh), realms.spec(RealmId::Emberwood));
        let chain: Vec<_> = marsh.bosses.iter().map(|step| step.boss).collect();
        assert_eq!(chain, [DrownedCaptain, BogWitch, LeechMother, Hydra]);
        assert!(marsh.bosses.iter().all(|step| step.with.is_empty()));
        assert_eq!(marsh.final_boss(), Some(Hydra));
        let lures = |spec: &RealmSpec| spec.bosses.iter().map(|step| step.kills_to_lure).collect::<Vec<_>>();
        // Its first boss comes sooner than the woods' (#72), the rest alike.
        assert_eq!(lures(marsh)[..3], [40, 60, 75]);
        assert_eq!(lures(marsh)[1..3], lures(woods)[1..]);
        assert_eq!(marsh.bosses[3].kills_to_lure, 90);
        for (realm, spec) in realms.realms.iter().filter(|(realm, _)| **realm != RealmId::Marsh) {
            assert!(
                spec.bosses.iter().flat_map(BossStep::bosses).all(|boss| !chain.contains(&boss)),
                "{realm:?}"
            );
        }
    }

    /// Kumsar's chain (#193) is its own: the Scorpion queen, the Tomb
    /// guardian, then Sahrak, the Sand serpent, lured by the woods' counts;
    /// none of them is fought anywhere else (but Sahrak in Kulzar's rematch
    /// of the elders), and Sahrak's fall wins the run.
    #[test]
    fn kumsar_fights_its_own_chain_ending_with_sahrak() {
        use BossKind::*;
        let realms = Realms::shipped();
        let (dunes, woods) = (realms.spec(RealmId::Sunscar), realms.spec(RealmId::Emberwood));
        let chain: Vec<_> = dunes.bosses.iter().map(|step| step.boss).collect();
        assert_eq!(chain, [ScorpionQueen, TombGuardian, SandSerpent]);
        assert_eq!(dunes.final_boss(), Some(SandSerpent));
        let lures = |spec: &RealmSpec| spec.bosses.iter().map(|step| step.kills_to_lure).collect::<Vec<_>>();
        // Its first boss comes sooner than the woods' (#72), the rest alike.
        assert_eq!(lures(dunes), [40, 60, 75]);
        assert_eq!(lures(dunes)[1..], lures(woods)[1..]);
        for (realm, spec) in realms.realms.iter().filter(|(realm, _)| **realm != RealmId::Sunscar) {
            let fought = spec.bosses.iter().flat_map(BossStep::bosses).filter(|boss| chain.contains(boss));
            let rematch = if *realm == RealmId::Caldera { vec![SandSerpent] } else { vec![] };
            assert_eq!(fought.collect::<Vec<_>>(), rematch, "{realm:?}");
        }
        assert!(dunes.wins_on(SandSerpent, 3) && !dunes.wins_on(TombGuardian, 3));
    }

    /// Kulzar's chain (#195) is its own gauntlet of five steps: the
    /// Obsidian colossus, the Imp lord, the Ash wraith queen, then the
    /// elders' rematch (Yosgar, Buzhan and Sahrak at once), and last
    /// Kulhan's true form, whose fall wins the run. The chain holds seven
    /// bosses; the rematch counts all three.
    #[test]
    fn kulzar_fights_its_own_gauntlet_ending_with_the_ash_lord() {
        use BossKind::*;
        let realms = Realms::shipped();
        let caldera = realms.spec(RealmId::Caldera);
        let steps: Vec<Vec<BossKind>> = caldera.bosses.iter().map(|step| step.bosses().collect()).collect();
        assert_eq!(
            steps,
            [
                vec![ObsidianColossus],
                vec![ImpLord],
                vec![WraithQueen],
                vec![MossWyrm, FrostDrake, SandSerpent],
                vec![AshenTyrantTrue],
            ]
        );
        assert_eq!(caldera.chain_length(), 7);
        assert_eq!(caldera.final_boss(), Some(AshenTyrantTrue));
        assert!(caldera.wins_on(AshenTyrantTrue, 7));
        assert!(!caldera.wins_on(SandSerpent, 7), "the rematch is not the last step");
        // A last step of several bosses is won only once all have fallen.
        let mut rematch_last = caldera.clone();
        rematch_last.bosses.pop();
        assert!(!rematch_last.wins_on(SandSerpent, 5), "two of the elders still stand");
        assert!(rematch_last.wins_on(SandSerpent, 6));
        let lures: Vec<_> = caldera.bosses.iter().map(|step| step.kills_to_lure).collect();
        assert_eq!(lures, [30, 60, 75, 90, 105]);
        let own = [ObsidianColossus, ImpLord, WraithQueen, AshenTyrantTrue];
        for (realm, spec) in realms.realms.iter().filter(|(realm, _)| **realm != RealmId::Caldera) {
            assert!(
                spec.bosses.iter().flat_map(BossStep::bosses).all(|boss| !own.contains(&boss)),
                "{realm:?}"
            );
        }
    }

    /// A step's bosses are listed once, in the chain and in the step.
    #[test]
    fn a_boss_listed_twice_in_a_step_is_refused() {
        assert_eq!(
            refused(|spec| spec.bosses[0].with = vec![BossKind::FrostDrake]),
            "realms.Emberwood.bosses[1]: FrostDrake is listed twice"
        );
        assert_eq!(
            refused(|spec| spec.bosses[0].with = vec![BossKind::YetiChieftain, BossKind::YetiChieftain]),
            "realms.Emberwood.bosses[0]: YetiChieftain is listed twice"
        );
    }

    /// A chain is as long as its realm needs: Sazkara's holds four bosses,
    /// Kulzar's seven in five steps, every other realm's the usual three, as
    /// before.
    #[test]
    fn chains_differ_in_length_by_realm() {
        for (realm, spec) in &Realms::shipped().realms {
            let (steps, bosses) = match realm {
                RealmId::Marsh => (4, 4),
                RealmId::Caldera => (5, 7),
                _ => (BossKind::CHAIN_LENGTH, BossKind::CHAIN_LENGTH as u32),
            };
            assert_eq!((spec.bosses.len(), spec.chain_length()), (steps, bosses), "{realm:?}");
        }
    }

    #[test]
    fn a_realm_not_listed_yet_plays_emberwood() {
        let mut realms = Realms::shipped();
        realms.realms.retain(|&realm, _| realm == RealmId::Emberwood);
        for &realm in RealmId::ALL {
            assert_eq!(realms.is_playable(realm), realm == RealmId::Emberwood);
            assert_eq!(realms.resolve(realm), RealmId::Emberwood);
            assert_eq!(realms.spec(realm), realms.spec(RealmId::Emberwood));
        }
    }

    #[test]
    fn malformed_files_are_refused_with_a_clear_error() {
        let no_emberwood = SHIPPED_REALMS.replace("Emberwood:", "Frostfang:");
        assert!(Realms::from_ron(&no_emberwood).unwrap_err().0.contains("Emberwood must be listed"));
        let flooded = SHIPPED_REALMS.replace("water: 0.16", "water: 1.5");
        assert!(Realms::from_ron(&flooded).unwrap_err().0.contains("water"));
        let negative = SHIPPED_REALMS.replace("ruin_chance: 0.0015", "ruin_chance: -0.1");
        assert!(Realms::from_ron(&negative).unwrap_err().0.contains("ruin_chance"));
        let shoreless = SHIPPED_REALMS.replace("sand: 0.21", "sand: 0.1");
        assert!(Realms::from_ron(&shoreless).unwrap_err().0.contains("sand"));
        let unknown = SHIPPED_REALMS.replace("dirt: 0.62", "dirt: 0.62, lava: 0.1");
        assert!(Realms::from_ron(&unknown).is_err());
    }

    fn refused(edit: impl FnOnce(&mut RealmSpec)) -> String {
        let mut realms = Realms::shipped();
        edit(realms.realms.get_mut(&RealmId::Emberwood).unwrap());
        let text = ron::ser::to_string(&realms).unwrap();
        Realms::from_ron(&text).expect_err("should be refused").0
    }

    #[test]
    fn malformed_chains_and_stages_are_refused() {
        assert_eq!(refused(|spec| spec.bosses.clear()), "realms.Emberwood.bosses: needs at least one boss");
        assert_eq!(
            refused(|spec| spec.bosses[1].kills_to_lure = 0),
            "realms.Emberwood.bosses[1]: kills_to_lure must be at least 1"
        );
        assert_eq!(
            refused(|spec| spec.bosses[2].boss = BossKind::MossWyrm),
            "realms.Emberwood.bosses[2]: MossWyrm is listed twice"
        );
        let unknown_boss = SHIPPED_REALMS.replace("boss: AshenTyrant", "boss: Mammoth");
        assert!(Realms::from_ron(&unknown_boss).is_err());
        let unknown_monster = SHIPPED_REALMS.replacen("(Slime, 1.0)", "(Mammoth, 1.0)", 1);
        assert!(Realms::from_ron(&unknown_monster).is_err());

        assert!(
            refused(|spec| {
                spec.stages.remove(0);
            })
            .starts_with("realms.Emberwood.stages: the first stage")
        );
        assert!(
            refused(|spec| spec.stages.swap(2, 3))
                .starts_with("realms.Emberwood.stages[3]: stages must be in order")
        );
        assert!(
            refused(|spec| spec.stages[1].monsters.clear())
                .starts_with("realms.Emberwood.stages[1]: needs at least one")
        );
        assert_eq!(
            refused(|spec| spec.stages[1].monsters.push((MonsterKind::Bat, 1.0))),
            "realms.Emberwood.stages[1]: Bat is listed twice"
        );
        assert_eq!(
            refused(|spec| spec.stages[2].monsters[0].1 = -1.0),
            "realms.Emberwood.stages[2]: Slime weight must be above 0, got -1"
        );
    }

    /// Every realm has an encore boss of its own (#359), met only in the
    /// encore: no chain fights it, and no two realms share one.
    #[test]
    fn every_realm_has_an_encore_boss_of_its_own() {
        let realms = Realms::shipped();
        let mut seen = Vec::new();
        for (realm, spec) in &realms.realms {
            assert!(!spec.encore.is_empty(), "{realm:?}");
            for boss in &spec.encore {
                assert!(!seen.contains(boss), "{boss:?} twice");
                seen.push(*boss);
                for other in realms.realms.values() {
                    assert!(other.bosses.iter().flat_map(BossStep::bosses).all(|b| b != *boss), "{boss:?}");
                }
            }
        }
    }
}
