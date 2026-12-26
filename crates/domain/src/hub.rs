//! The Hearth camp (#424): the walkable hub the game opens into. The hero
//! walks round the fire and talks to the people there; each opens one of
//! the screens (the Smith the Forge, the Quartermaster the equipment, ...),
//! and the realm gate starts a run through the hero screen.
//!
//! Who and what stands where, how many greetings each NPC has and when each
//! shows are data: [`HubTable`] is read from `assets/data/hub.ron`. What
//! talking to each opens and how each is drawn are the UI's (it knows the
//! screens and the sprites), and the names and greetings are the lexicon's.
//! Adding someone to the camp is a [`NpcId`], a row in `hub.ron`, their
//! sprite and their lines in the lexicon.
//!
//! Camp units are the screen's, measured from the fire: x to the right, y up
//! the screen, a unit an art pixel, whichever way the view turns the ground.
//!
//! Out of the camp's right edge a path leads through the woods to a cliff
//! under the open sky (#447), where the credits are written in the stars: the
//! [`Trail`], data as well. Other paths lead to the camp's other places
//! (#649): the dragon meadow, the bazaar and the old stones, each a clearing
//! of its own ([`Place`]) with a signpost at both ends of its way.
//!
//! The camp is menus only: nothing here runs in a run's gameplay step.

use serde::{Deserialize, Serialize};

use crate::profile::slug_id;
use crate::tuning::{TuningError, check_numbers};
use crate::world::{Tile, WorldMap, slide};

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
        /// The board the daily challenge is posted on.
        NoticeBoard => "notice_board",
        /// Reads the lore scrolls found in runs (#548).
        Storyteller => "storyteller",
        /// The stairs down to the undercity (#549).
        Undercity => "undercity",
        /// The bowl of embers in the meadow: the dragon's game (#650).
        SparkBowl => "spark_bowl",
    }
}

slug_id! {
    /// A part of the camp (#649).
    PlaceId {
        /// Round the great fire, where the hero starts.
        #[default]
        Hearth => "hearth",
        /// Where the dragons play.
        Meadow => "meadow",
        /// Where potions and clothes are sold.
        Bazaar => "bazaar",
        /// Where the past is kept: the undercity's stairs and the records.
        Stones => "stones",
    }
}

/// A clearing of its own, and the way there from the hearth. In camp units.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub place: PlaceId,
    /// The middle of its oval, where a walk there ends, and how far it
    /// reaches each way.
    pub at: (f32, f32),
    pub half: (f32, f32),
    /// The path's middle, point by point, from the hearth into the oval, as
    /// wide as the trail to the cliff.
    pub way: Vec<(f32, f32)>,
}

impl Place {
    /// How far out of its oval `at` is, as a share of the way from its middle
    /// to its edge: 1 on the edge.
    pub fn out(&self, at: (f32, f32)) -> f32 {
        let (dx, dy) = ((at.0 - self.at.0) / self.half.0, (at.1 - self.at.1) / self.half.1);
        (dx * dx + dy * dy).sqrt()
    }

    fn off_way(&self, at: (f32, f32)) -> f32 {
        off_path(&self.way, at)
    }
}

/// A signpost: a tap on it walks the hero to the place it names.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sign {
    pub to: PlaceId,
    pub at: (f32, f32),
}

/// The most greeting lines an NPC may have (the lexicon has this many).
pub const MAX_GREETINGS: u8 = 3;

/// Something standing in the camp that cannot be talked to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CampProp {
    /// The great fire in the middle.
    Fire,
    Anvil,
    /// The table the gear worn lies on.
    Rack,
    Cauldron,
    Vats,
    Lectern,
    Roost,
    Yurt,
    /// A trader's stall under an awning.
    Stall,
    /// A bale of hay.
    Hay,
    /// An old stone with a face.
    Balbal,
}

/// One prop's place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropSpec {
    pub prop: CampProp,
    /// Camp units from the fire, x right, y up.
    pub at: (f32, f32),
    /// How far across its foot blocks the way, each side of its middle.
    pub blocks: f32,
}

/// One NPC's place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NpcSpec {
    pub npc: NpcId,
    /// Camp units from the fire, x right, y up.
    pub at: (f32, f32),
    /// How many greeting lines it has, 1 to [`MAX_GREETINGS`].
    pub greetings: u8,
    /// Runs played before it shows (0: always). Its place is kept free till
    /// then.
    #[serde(default)]
    pub after_runs: u32,
}

/// The way out of the camp (#447): a path through the woods, torches along
/// it, and the cliff it ends at. All in camp units.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trail {
    /// The path's middle, point by point, from inside the camp to the ledge.
    pub path: Vec<(f32, f32)>,
    /// How far either side of its middle the hero can walk, steps up the
    /// screen counted double.
    pub half_width: f32,
    /// The open ledge at its end, an oval: its middle, and how far it
    /// reaches each way.
    pub ledge: (f32, f32),
    pub ledge_half: (f32, f32),
    /// The cliff's edge, from left to right: up the screen from it there is
    /// only sky, and left of its first point only woods.
    pub rim: Vec<(f32, f32)>,
    /// How far from the edge the hero stops.
    pub rim_keep: f32,
    /// The torches' feet, in the order they are passed.
    pub torches: Vec<(f32, f32)>,
    /// How near the hero must come for a torch to catch fire.
    pub torch_reach: f32,
}

impl Trail {
    /// How far up the screen past the cliff's edge `at` is; below zero on
    /// solid ground.
    pub fn past_rim(&self, (x, y): (f32, f32)) -> f32 {
        let first = self.rim.first().map_or(f32::INFINITY, |point| point.0);
        if x < first {
            return f32::NEG_INFINITY;
        }
        let edge = self
            .rim
            .windows(2)
            .find(|pair| x <= pair[1].0)
            .map(|pair| pair[0].1 + (pair[1].1 - pair[0].1) * (x - pair[0].0) / (pair[1].0 - pair[0].0))
            .or(self.rim.last().map(|point| point.1));
        edge.map_or(f32::NEG_INFINITY, |edge| y - edge)
    }

    /// Whether `at` is on the ledge, where the sky opens.
    pub fn on_ledge(&self, at: (f32, f32)) -> bool {
        self.ledge_out(at) <= 1.0 && self.past_rim(at) <= -self.rim_keep
    }

    /// How far out of the ledge's oval `at` is: 1 on its edge.
    fn ledge_out(&self, at: (f32, f32)) -> f32 {
        let (dx, dy) = ((at.0 - self.ledge.0) / self.ledge_half.0, (at.1 - self.ledge.1) / self.ledge_half.1);
        dx * dx + dy * dy
    }

    /// How far `at` is from the path's middle, steps up the screen counted
    /// double.
    fn off_path(&self, at: (f32, f32)) -> f32 {
        off_path(&self.path, at)
    }

    /// Whether the hero can walk at `at`, on the path or the ledge.
    fn walkable(&self, at: (f32, f32)) -> bool {
        self.on_ledge(at) || (self.off_path(at) <= self.half_width && self.past_rim(at) <= -self.rim_keep)
    }

    /// Whether the woods keep clear of `at`: the path and the ledge, and
    /// room before them, so no tree stands between them and the player.
    fn cleared(&self, at: (f32, f32)) -> bool {
        [0.0, TRAIL_FRONT].iter().any(|&front| {
            let at = (at.0, at.1 + front);
            self.off_path(at) <= self.half_width + TRAIL_EDGE || self.ledge_out(at) <= LEDGE_EDGE
        })
    }
}

/// The camp, as read from `assets/data/hub.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HubTable {
    pub npcs: Vec<NpcSpec>,
    pub props: Vec<PropSpec>,
    /// How far across each NPC's feet block the way.
    pub npc_blocks: f32,
    /// How far the camp reaches from the fire each way.
    pub half_size: (f32, f32),
    /// The path out of the camp's right edge, and the cliff it leads to.
    pub trail: Trail,
    /// The camp's other places, and the signposts to and from them.
    #[serde(default)]
    pub places: Vec<Place>,
    #[serde(default)]
    pub signs: Vec<Sign>,
    /// How far across a signpost blocks the way.
    #[serde(default)]
    pub sign_blocks: f32,
    /// The feet of the torches that always burn there and along the ways.
    #[serde(default)]
    pub lamps: Vec<(f32, f32)>,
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
    /// The side of the camp's square map: wide enough that no view reaches
    /// past its woods.
    pub const MAP_TILES: u32 = 96;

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
                ("npc_blocks", self.npc_blocks, true),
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
            if !self.in_camp(spec.at) && !self.places.iter().any(|place| place.out(spec.at) <= 1.0) {
                return Err(TuningError(format!("{name}: stands outside the camp")));
            }
        }
        for prop in &self.props {
            let (x, y) = prop.at;
            if !(x.is_finite() && y.is_finite() && prop.blocks.is_finite() && prop.blocks >= 0.0) {
                return Err(TuningError(format!("hub: {:?}: a bad place or size", prop.prop)));
            }
        }
        self.validate_trail()?;
        self.validate_places()?;
        if !self.in_camp(self.start) || !self.open(self.start) {
            return Err(TuningError("hub: start is outside the camp, or on something".to_owned()));
        }
        Ok(())
    }

    /// Checks the hero can walk the path from the camp to the ledge, and
    /// that the cliff's edge runs from left to right.
    fn validate_trail(&self) -> Result<(), TuningError> {
        let trail = &self.trail;
        check_numbers(
            "hub: trail",
            &[
                ("half_width", trail.half_width, true),
                ("ledge_half.0", trail.ledge_half.0, true),
                ("ledge_half.1", trail.ledge_half.1, true),
                ("rim_keep", trail.rim_keep, true),
                ("torch_reach", trail.torch_reach, true),
            ],
        )?;
        let wrong = |what: &str| Err(TuningError(format!("hub: trail: {what}")));
        let points = trail.path.iter().chain(&trail.rim).chain(&trail.torches).chain([&trail.ledge]);
        if points.into_iter().any(|(x, y)| !(x.is_finite() && y.is_finite())) {
            return wrong("a bad place");
        }
        if trail.rim.len() < 2 || trail.rim.windows(2).any(|pair| pair[1].0 <= pair[0].0) {
            return wrong("the rim must run from left to right");
        }
        if trail.path.len() < 2 || !trail.path.first().is_some_and(|&at| self.in_camp(at)) {
            return wrong("the path must start in the camp");
        }
        if !trail.path.last().is_some_and(|&at| trail.on_ledge(at)) {
            return wrong("the path must end on the ledge");
        }
        if !trail.path.windows(2).all(|pair| self.clear(pair[0], pair[1])) {
            return wrong("something stands in the path");
        }
        Ok(())
    }

    /// Checks the hero can walk the way to each place and stand in its middle.
    fn validate_places(&self) -> Result<(), TuningError> {
        for (index, place) in self.places.iter().enumerate() {
            let wrong = |what: &str| Err(TuningError(format!("hub: {:?}: {what}", place.place)));
            check_numbers("hub: places", &[("half.0", place.half.0, true), ("half.1", place.half.1, true)])?;
            if place.place == PlaceId::Hearth
                || self.places[..index].iter().any(|other| other.place == place.place)
            {
                return wrong("is listed twice");
            }
            if place.way.len() < 2 || !place.way.first().is_some_and(|&at| self.in_camp(at)) {
                return wrong("the way must start in the camp");
            }
            if !place.way.last().is_some_and(|&at| place.out(at) <= 1.0) {
                return wrong("the way must end in the place");
            }
            if !place.way.windows(2).all(|pair| self.clear(pair[0], pair[1])) || !self.open(place.at) {
                return wrong("something stands in the way");
            }
        }
        for sign in &self.signs {
            if self.arrival(sign.to).is_none() || !(sign.at.0.is_finite() && sign.at.1.is_finite()) {
                return Err(TuningError(format!("hub: a sign to {:?}: leads nowhere", sign.to)));
            }
        }
        Ok(())
    }

    /// Whether `at` is where the hero may walk: the camp, the paths out of it
    /// and what they lead to.
    fn inside(&self, at: (f32, f32)) -> bool {
        self.in_camp(at) || self.trail.walkable(at) || self.elsewhere(at)
    }

    /// Whether `at` is in one of the camp's other places, or on the way there.
    fn elsewhere(&self, at: (f32, f32)) -> bool {
        self.places.iter().any(|place| {
            place.out(at) <= 1.0 || (!self.in_camp(at) && place.off_way(at) <= self.trail.half_width)
        })
    }

    /// `place`'s row, if it is one of the places away from the hearth.
    pub fn place(&self, place: PlaceId) -> Option<&Place> {
        self.places.iter().find(|spec| spec.place == place)
    }

    /// Which place `at` is in; `None` on the ways between them.
    pub fn place_at(&self, at: (f32, f32)) -> Option<PlaceId> {
        let there = self.places.iter().find(|place| place.out(at) <= 1.0).map(|place| place.place);
        there.or_else(|| self.in_camp(at).then_some(PlaceId::Hearth))
    }

    /// The middle of the place `at` is in or nearly in: the fire at the hearth.
    pub fn middle_of(&self, at: (f32, f32)) -> (f32, f32) {
        self.places.iter().find(|place| place.out(at) <= NEARLY).map_or((0.0, 0.0), |place| place.at)
    }

    /// Where a walk to `place` ends.
    pub fn arrival(&self, place: PlaceId) -> Option<(f32, f32)> {
        if place == PlaceId::Hearth { Some(self.start) } else { self.place(place).map(|spec| spec.at) }
    }

    /// Somewhere open in `place`, by dice that each give -1 to 1.
    pub fn spot_in(&self, place: PlaceId, mut dice: impl FnMut() -> f32) -> Option<(f32, f32)> {
        let spec = self.place(place)?;
        (0..SPOT_TRIES)
            .map(|_| (spec.at.0 + dice() * spec.half.0, spec.at.1 + dice() * spec.half.1))
            .find(|&at| spec.out(at) <= SPOT_OUT && self.roomy(at, SPOT_BERTH))
    }

    /// How far beyond the hearth's edge `at` is.
    pub fn beyond_hearth(&self, (x, y): (f32, f32)) -> f32 {
        (x.abs() - self.half_size.0).max(y.abs() - self.half_size.1).max(0.0)
    }

    fn in_camp(&self, (x, y): (f32, f32)) -> bool {
        x.is_finite() && y.is_finite() && x.abs() <= self.half_size.0 && y.abs() <= self.half_size.1
    }

    /// The NPCs shown to a player who has played `runs` runs.
    pub fn shown(&self, runs: u32) -> impl Iterator<Item = &NpcSpec> + '_ {
        self.npcs.iter().filter(move |spec| runs >= spec.after_runs)
    }

    /// Whether a signpost stands for a player with `runs` runs: not while
    /// nobody is yet where it leads.
    pub fn sign_shown(&self, sign: &Sign, runs: u32) -> bool {
        sign.to == PlaceId::Hearth || self.people_in(sign.to, runs).next().is_some()
    }

    /// Who is in `place` for a player with `runs` runs.
    pub fn people_in(&self, place: PlaceId, runs: u32) -> impl Iterator<Item = NpcId> + '_ {
        self.shown(runs).filter(move |spec| self.place_at(spec.at) == Some(place)).map(|spec| spec.npc)
    }

    /// `npc`'s place, if the camp has them.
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

    /// Whether the hero can stand at `at`: in the camp, and not on someone or
    /// something. A foot blocks half as far up the screen as across it, as
    /// the ground is seen aslant.
    pub fn open(&self, at: (f32, f32)) -> bool {
        self.roomy(at, 0.0)
    }

    /// [`HubTable::open`], with `berth` to spare round everything.
    fn roomy(&self, at: (f32, f32), berth: f32) -> bool {
        let clear = |foot: (f32, f32), blocks: f32| {
            let (dx, dy) = (at.0 - foot.0, (at.1 - foot.1) * 2.0);
            dx * dx + dy * dy >= (blocks + berth) * (blocks + berth)
        };
        self.inside(at)
            && self.npcs.iter().all(|npc| clear(npc.at, self.npc_blocks))
            && self.props.iter().all(|prop| clear(prop.at, prop.blocks))
            && self.signs.iter().all(|sign| clear(sign.at, self.sign_blocks))
    }

    /// How far along the way from the camp's right edge to the ledge `at` is:
    /// 0 in the camp and its other places, 1 on the ledge.
    pub fn along_trail(&self, at: (f32, f32)) -> f32 {
        if self.elsewhere(at) {
            return 0.0;
        }
        let (edge, ledge) = (self.half_size.0, self.trail.ledge.0);
        ((at.0 - edge) / (ledge - edge).max(1.0)).clamp(0.0, 1.0)
    }

    /// `at` moved by `step`, sliding along whatever is in the way and kept
    /// inside the camp and its path.
    pub fn walk(&self, at: (f32, f32), step: (f32, f32)) -> (f32, f32) {
        // Out on the path the hero is eased round its bends, so a steady push
        // to the right leads all the way to the cliff.
        let assist = if self.in_camp(at) { 0.0 } else { TRAIL_ASSIST };
        let (x, y) = slide(|x, y| self.open((x, y)), at, step, assist);
        if self.inside((x, y)) {
            return (x, y);
        }
        let (w, h) = self.half_size;
        (x.clamp(-w, w), y.clamp(-h, h))
    }

    /// Where the hero stands to talk to whoever is at `foot`: before them, a
    /// little to the side the middle of their place is on.
    fn before(&self, foot: (f32, f32)) -> (f32, f32) {
        let across = foot.0 - self.middle_of(foot).0;
        let aside = if across.abs() < 1.0 { 0.0 } else { -across.signum() * BEFORE.0 };
        (foot.0 + aside, foot.1 - BEFORE.1)
    }

    /// One step of `seconds` from `at` to where `npc` is talked to (tap to
    /// walk), round whatever is in the way; `None` once there (or for an NPC
    /// the camp lacks). `way` is the walk's own, kept between its steps: the corner it is
    /// making for, so the way round is only searched at corners.
    pub fn step_towards(
        &self,
        at: (f32, f32),
        npc: NpcId,
        seconds: f32,
        way: &mut Option<(f32, f32)>,
    ) -> Option<(f32, f32)> {
        self.step_to(at, self.before(self.spec(npc)?.at), seconds, way)
    }

    /// [`HubTable::step_towards`], to the point `goal`.
    pub fn step_to(
        &self,
        at: (f32, f32),
        goal: (f32, f32),
        seconds: f32,
        way: &mut Option<(f32, f32)>,
    ) -> Option<(f32, f32)> {
        let (dx, dy) = (goal.0 - at.0, goal.1 - at.1);
        let left = (dx * dx + dy * dy).sqrt();
        if left <= 0.5 {
            return None;
        }
        let towards = if self.clear(at, goal) {
            *way = None;
            goal
        } else {
            let far = |spot: (f32, f32)| (spot.0 - at.0).abs() + (spot.1 - at.1).abs() > 0.01;
            *way = way
                .filter(|&corner| far(corner) && self.clear(at, corner))
                .or_else(|| self.way_round(at, goal));
            way.unwrap_or(goal)
        };
        let (dx, dy) = (towards.0 - at.0, towards.1 - at.1);
        let stretch = (dx * dx + dy * dy).sqrt().max(0.001);
        let stride = (self.speed * seconds).min(stretch);
        let step = (dx / stretch * stride, dy / stretch * stride);
        let next = (at.0 + step.0, at.1 + step.1);
        // Checked in steps, a line may graze something between two of them,
        // or cross a corner of the woods: that is stepped over whole.
        let along = |by: f32| (at.0 + dx / stretch * by, at.1 + dy / stretch * by);
        let over = |by: &f32| *by <= stretch && self.roomy(along(*by), -GRAZE);
        Some(if self.roomy(next, -GRAZE) {
            next
        } else if let Some(by) = (1..=8).map(|n| stride + n as f32 * LOOK_EVERY / 4.0).find(over) {
            along(by)
        } else {
            self.walk(at, step)
        })
    }

    /// Whether the hero can walk straight from `from` to `to`, keeping a
    /// little clear of things on the way. Checked at steps counted back from
    /// `to`, so the answer stays the same all along the line.
    fn clear(&self, from: (f32, f32), to: (f32, f32)) -> bool {
        let (dx, dy) = (from.0 - to.0, from.1 - to.1);
        let length = (dx * dx + dy * dy).sqrt();
        (0..(length / LOOK_EVERY).ceil() as u32).all(|step| {
            let back = step as f32 * LOOK_EVERY;
            // Where the hero stands they may be right up against something.
            let berth = if length - back > GRID * 0.5 { BERTH } else { 0.0 };
            self.roomy((to.0 + dx / length * back, to.1 + dy / length * back), berth)
        })
    }

    /// The corners of everywhere the hero can walk, on the way's grid.
    fn bounds(&self) -> ((f32, f32), (f32, f32)) {
        let (w, h) = self.half_size;
        let (mut low, mut high) = ((-w, -h), (w.max(self.trail.ledge.0 + self.trail.ledge_half.0), h));
        for place in &self.places {
            let ((x, y), (across, up)) = (place.at, place.half);
            low = (low.0.min(x - across), low.1.min(y - up));
            high = (high.0.max(x + across), high.1.max(y + up));
        }
        // On the hearth's own grid, wherever the places lie.
        let snap = |low: f32, from: f32| from - ((from - low) / GRID).ceil() * GRID;
        ((snap(low.0, -w), snap(low.1, -h)), high)
    }

    /// The point in sight of `at` that the shortest way to `goal` leads
    /// through, found on a coarse grid of the camp and its path; `None` if there is no way.
    fn way_round(&self, at: (f32, f32), goal: (f32, f32)) -> Option<(f32, f32)> {
        // The hearth's own grid, drawn out as far as the ledge and the places.
        let (low, high) = self.bounds();
        let (columns, rows) = (((high.0 - low.0) / GRID) as i32 + 1, ((high.1 - low.1) / GRID) as i32 + 1);
        let point = |(x, y): (i32, i32)| (x as f32 * GRID + low.0, y as f32 * GRID + low.1);
        let index = |(x, y): (i32, i32)| (y * columns + x) as usize;
        let gap = |a: (f32, f32), b: (f32, f32)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
        // How far each open point is from the goal, spreading out from it.
        let mut far = vec![f32::INFINITY; (columns * rows) as usize];
        let mut edge = std::collections::VecDeque::new();
        for y in 0..rows {
            for x in 0..columns {
                let spot = point((x, y));
                if gap(spot, goal) < GRID * 1.5 && self.open(spot) && self.clear(spot, goal) {
                    far[index((x, y))] = gap(spot, goal);
                    edge.push_back((x, y));
                }
            }
        }
        // Nothing further from the goal than the hero is on the shortest way.
        let mut reach = f32::INFINITY;
        while let Some(cell) = edge.pop_front() {
            let so_far = far[index(cell)];
            if so_far > reach {
                continue;
            }
            let short = gap(point(cell), at);
            if short < GRID * 1.5 && self.clear(point(cell), at) {
                reach = reach.min(so_far + short);
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let next = (cell.0 + dx, cell.1 + dy);
                if !(0..columns).contains(&next.0) || !(0..rows).contains(&next.1) {
                    continue;
                }
                let reached = so_far + gap(point(cell), point(next));
                if reached + 0.01 < far[index(next)] && self.clear(point(next), point(cell)) {
                    far[index(next)] = reached;
                    edge.push_back(next);
                }
            }
        }
        (0..rows)
            .flat_map(|y| (0..columns).map(move |x| (x, y)))
            .filter(|&cell| far[index(cell)].is_finite())
            .map(|cell| (point(cell), far[index(cell)]))
            .filter(|&(spot, _)| gap(at, spot) > 0.01 && gap(at, spot) < SIGHT && self.clear(at, spot))
            .min_by(|a, b| (a.1 + gap(at, a.0)).total_cmp(&(b.1 + gap(at, b.0))))
            .map(|(spot, _)| spot)
    }

    /// Whether the woods keep clear of `at` for `place`: its oval and its way,
    /// and room before them, so no tree stands between them and the player.
    fn place_cleared(&self, place: &Place, at: (f32, f32)) -> bool {
        [0.0, TRAIL_FRONT].iter().any(|&front| {
            let at = (at.0, at.1 + front);
            place.out(at) <= PLACE_EDGE || place.off_way(at) <= self.trail.half_width + TRAIL_EDGE
        })
    }

    /// The camp's ground: a clearing in the woods, with trodden paths from
    /// the fire to everyone and out to the cliff, past whose edge there is
    /// nothing but bare ground (the view cuts it away). The fire burns in the middle of the map (its
    /// spawn point). `to_screen` turns a step across the ground into camp
    /// units, as the view shows it.
    pub fn ground(&self, to_screen: impl Fn((f32, f32)) -> (f32, f32)) -> WorldMap {
        let middle = WorldMap::tile_center(Self::MAP_TILES as i32 / 2, Self::MAP_TILES as i32 / 2);
        let (w, h) = self.half_size;
        let mut tiles = Vec::with_capacity((Self::MAP_TILES * Self::MAP_TILES) as usize);
        for y in 0..Self::MAP_TILES as i32 {
            for x in 0..Self::MAP_TILES as i32 {
                let centre = WorldMap::tile_center(x, y);
                let at = to_screen((centre.0 - middle.0, centre.1 - middle.1));
                let roll = scatter(x, y);
                // How far out of the clearing, as an oval rather than a box.
                let (ox, oy) = (at.0 / (w + EDGE), at.1 / (h + EDGE));
                let out = ox * ox * ox * ox + oy * oy * oy * oy;
                let trodden = {
                    let (dx, dy) = (at.0, at.1 * 2.0);
                    dx * dx + dy * dy < HEARTH_FLOOR * HEARTH_FLOOR
                        || self.npcs.iter().any(|npc| to_segment(at, self.middle_of(npc.at), npc.at) < PATH)
                        || self.trail.off_path(at) < PATH
                        || self.places.iter().any(|place| place.off_way(at) < PATH)
                };
                let place = self.places.iter().find(|place| self.place_cleared(place, at));
                let out = if self.trail.cleared(at) || place.is_some() { 0.0 } else { out };
                let blooms = place.is_some_and(|place| place.place == PlaceId::Meadow);
                tiles.push(match (out, roll) {
                    _ if self.trail.past_rim(at) > 0.0 => Tile::Grass,
                    _ if trodden => Tile::Dirt,
                    (out, 0..=61) if out > 1.0 => Tile::Tree,
                    (out, 62..=67) if out > 1.0 => Tile::Rock,
                    (_, 0..=22) if blooms => Tile::Flowers,
                    (_, 23..=48) if blooms => Tile::TallGrass,
                    (_, 68..=78) => Tile::TallGrass,
                    (_, 79..=84) => Tile::Flowers,
                    _ => Tile::Grass,
                });
            }
        }
        WorldMap::from_tiles(Self::MAP_TILES, Self::MAP_TILES, tiles)
    }
}

/// How far before someone, and how far aside, the hero stands to talk.
const BEFORE: (f32, f32) = (12.0, 13.0);
/// A tapped walk's way round things: how closely it checks a straight line,
/// how far that may let it graze something, how much berth it gives things,
/// the spacing of the grid it searches, and how far along it aims at once.
const LOOK_EVERY: f32 = 1.0;
const GRAZE: f32 = 0.05;
const BERTH: f32 = 0.6;
const GRID: f32 = 6.0;
const SIGHT: f32 = 60.0;
/// How many throws [`HubTable::spot_in`] has, how far out of the oval's middle
/// it takes one, and the room it leaves round everything.
const SPOT_TRIES: usize = 40;
const SPOT_OUT: f32 = 0.82;
const SPOT_BERTH: f32 = 6.0;
/// How far the clearing reaches past where the hero can walk.
const EDGE: f32 = 34.0;
/// The bare ground round the fire, and half a path's width.
const HEARTH_FLOOR: f32 = 44.0;
const PATH: f32 = 14.0;

/// How far past the path's sides and the ledge's oval the woods begin, and
/// how much further before them (down the screen).
const TRAIL_EDGE: f32 = 18.0;
const LEDGE_EDGE: f32 = 1.7;
const TRAIL_FRONT: f32 = 14.0;
/// How far past a place's oval, as a share of it, its woods begin; and how far
/// past it someone still belongs to it.
const PLACE_EDGE: f32 = 1.22;
const NEARLY: f32 = 1.1;
/// How far sideways a push along the path may ease the hero round a bend.
const TRAIL_ASSIST: f32 = 4.0;

/// How far `at` is from the path through `points`, steps up the screen counted
/// double.
fn off_path(points: &[(f32, f32)], at: (f32, f32)) -> f32 {
    points.windows(2).map(|pair| to_segment(at, pair[0], pair[1])).fold(f32::INFINITY, f32::min)
}

/// How far `at` is from the line between `start` and `end`, in camp units
/// with steps up the screen counted double, as the ground is seen aslant.
fn to_segment(at: (f32, f32), start: (f32, f32), end: (f32, f32)) -> f32 {
    let (px, py) = (at.0 - start.0, (at.1 - start.1) * 2.0);
    let (ex, ey) = (end.0 - start.0, (end.1 - start.1) * 2.0);
    let along = ((px * ex + py * ey) / (ex * ex + ey * ey).max(1.0)).clamp(0.0, 1.0);
    let (dx, dy) = (px - ex * along, py - ey * along);
    (dx * dx + dy * dy).sqrt()
}

/// A steady roll in 0..100 for a tile.
fn scatter(x: i32, y: i32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    (n ^ (n >> 13)) % 100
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
        assert_eq!(hub.in_reach(hub.start, u32::MAX), None, "the hero starts by the fire, talking to no one");
    }

    /// The camp fills up run by run: a new player finds the way out, their
    /// dragon's keeper and the storyteller, and each of the first runs brings
    /// someone.
    #[test]
    fn people_arrive_a_few_at_a_time() {
        let hub = HubTable::shipped();
        let first: Vec<_> = hub.shown(0).map(|spec| spec.npc).collect();
        assert_eq!(first, [NpcId::DragonKeeper, NpcId::RealmGate, NpcId::Storyteller]);
        let last = hub.npcs.iter().map(|spec| spec.after_runs).max().unwrap();
        for runs in 1..=last {
            assert!(hub.shown(runs).count() > hub.shown(runs - 1).count(), "someone comes after run {runs}");
        }
        for sign in &hub.signs {
            assert!(hub.sign_shown(sign, last));
            assert_eq!(hub.sign_shown(sign, 0), matches!(sign.to, PlaceId::Hearth | PlaceId::Meadow));
        }
    }

    #[test]
    fn the_nearest_npc_in_reach_is_the_one_to_talk_to() {
        let hub = HubTable::shipped();
        let smith = hub.spec(NpcId::Smith).unwrap().at;
        assert_eq!(hub.in_reach((smith.0 + 10.0, smith.1), u32::MAX), Some(NpcId::Smith));
        assert_eq!(hub.in_reach((smith.0 - hub.reach - 1.0, smith.1), u32::MAX), None);
    }

    #[test]
    fn walking_stays_in_the_camp_and_tap_to_walk_arrives() {
        let hub = HubTable::shipped();
        let mut corner = (70.0, -80.0);
        for _ in 0..600 {
            corner = hub.walk(corner, (1.0, -1.0));
        }
        assert_eq!(corner, (hub.half_size.0, -hub.half_size.1), "the corner, and no further");
        let mut at = hub.start;
        let (mut steps, mut way) = (0, None);
        while let Some(next) = hub.step_towards(at, NpcId::Chronicler, 1.0 / 60.0, &mut way) {
            at = next;
            steps += 1;
            assert!(steps < 10_000, "never arrived");
        }
        assert_eq!(hub.in_reach(at, u32::MAX), Some(NpcId::Chronicler));
    }

    /// Out along the path to the cliff and back, by the stick alone (#447).
    #[test]
    fn the_hero_walks_the_path_to_the_cliff_and_back_and_never_off_it() {
        let hub = HubTable::shipped();
        let trail = &hub.trail;
        let go = |mut at: (f32, f32), to: (f32, f32)| {
            for _ in 0..2_000 {
                let (dx, dy) = (to.0 - at.0, to.1 - at.1);
                let left = (dx * dx + dy * dy).sqrt();
                if left < 1.0 {
                    return at;
                }
                at = hub.walk(at, (dx / left, dy / left));
                assert!(hub.open(at), "{at:?}");
            }
            panic!("stuck at {at:?} on the way to {to:?}")
        };
        let mut at = go(hub.start, (110.0, -5.0));
        for &point in &trail.path {
            at = go(at, point);
        }
        assert!(trail.on_ledge(at) && hub.along_trail(at) > 0.9);
        // Pushed at the edge from everywhere on the ledge, the hero stays on it.
        for push in [(0.0, 1.0), (0.7, 0.7), (-0.7, 0.7), (1.0, 0.0), (1.0, -0.5)] {
            let mut pushed = at;
            for _ in 0..400 {
                pushed = hub.walk(pushed, (push.0 * 1.4, push.1 * 1.4));
                assert!(trail.past_rim(pushed) < 0.0 && hub.open(pushed), "{pushed:?}");
            }
        }
        for &point in trail.path.iter().rev() {
            at = go(at, point);
        }
        assert_eq!(hub.along_trail(at), 0.0);
        // Off the ways, the camp's edges are as closed as they were.
        let mut left = (-100.0, 70.0);
        (0..400).for_each(|_| left = hub.walk(left, (-1.0, 0.0)));
        assert!(left.0 >= -hub.half_size.0);
    }

    /// From anywhere on the path or the ledge, at any frame rate: where the
    /// path meets the camp a corner of the woods lies across some of the ways.
    #[test]
    fn a_tap_on_anyone_leads_back_from_the_path() {
        let hub = HubTable::shipped();
        let along = hub.trail.path.windows(2).flat_map(|pair| {
            [0.0, 0.5]
                .map(|t| (pair[0].0 + (pair[1].0 - pair[0].0) * t, pair[0].1 + (pair[1].1 - pair[0].1) * t))
        });
        let starts: Vec<_> = along
            .flat_map(|(x, y)| [-8.0, 0.0, 8.0].map(|side| (x, y + side)))
            .chain([hub.trail.ledge, (470.0, 0.0)])
            .filter(|&at| hub.open(at))
            .collect();
        let walk_all = &|seconds: f32| {
            for (&start, &to) in starts.iter().flat_map(|start| NpcId::ALL.iter().map(move |to| (start, to)))
            {
                let (mut at, mut way, mut walked) = (start, None, 0.0);
                while let Some(next) = hub.step_towards(at, to, seconds, &mut way) {
                    at = next;
                    walked += seconds;
                    assert!(walked < 14.0, "{start:?} to {to:?} at {seconds}: stuck at {at:?}");
                    assert!(hub.roomy(at, -GRAZE), "{start:?} to {to:?}: off the path at {at:?}");
                }
                assert_eq!(hub.in_reach(at, u32::MAX), Some(to));
            }
        };
        std::thread::scope(|threads| {
            for seconds in [1.0 / 30.0, 1.0 / 60.0, 1.0 / 90.0, 1.0 / 120.0] {
                threads.spawn(move || walk_all(seconds));
            }
        });
    }

    #[test]
    fn a_steady_push_to_the_right_leads_to_the_cliff() {
        let hub = HubTable::shipped();
        for y in -14..=4 {
            let mut at = (150.0, y as f32);
            for _ in 0..600 {
                at = hub.walk(at, (hub.speed / 60.0, 0.0));
                assert!(hub.open(at), "{at:?}");
            }
            assert!(hub.trail.on_ledge(at), "from {y}: stopped at {at:?}");
        }
    }

    #[test]
    fn every_torch_is_passed_in_turn_and_stands_off_the_path() {
        let trail = HubTable::shipped().trail;
        assert!(trail.torches.is_sorted_by(|a, b| a.0 < b.0) && trail.torches.len() >= 5);
        for &torch in &trail.torches {
            let near = trail.path.windows(2).map(|pair| to_segment(torch, pair[0], pair[1]));
            let off = near.fold(f32::INFINITY, f32::min);
            assert!(off > trail.half_width && off < trail.torch_reach, "{torch:?}: {off}");
            assert!(trail.past_rim(torch) < 0.0, "{torch:?} stands on the ground");
        }
    }

    #[test]
    fn a_tapped_walk_gets_round_everything_from_anyone_to_anyone() {
        let hub = HubTable::shipped();
        let walk = |mut at: (f32, f32), to: NpcId, seconds: f32| {
            let (mut steps, mut way) = (0, None);
            while let Some(next) = hub.step_towards(at, to, seconds, &mut way) {
                assert!(hub.roomy(next, -GRAZE), "to {to:?}: walked into something at {next:?}");
                at = next;
                steps += 1;
                assert!((steps as f32) * seconds < 12.0, "to {to:?}: stuck at {at:?}");
            }
            assert_eq!(hub.in_reach(at, u32::MAX), Some(to));
            at
        };
        // At a quick and at a slow frame rate, and from wherever the hero
        // may have wandered: gaps between people and their things too.
        for seconds in [1.0 / 60.0, 0.1] {
            for &from in NpcId::ALL {
                let there = walk(hub.start, from, seconds);
                for &to in NpcId::ALL {
                    walk(there, to, seconds);
                }
            }
        }
        // The pocket between the Alchemist and the cauldron is the tightest.
        let wandered = (-3..=3).flat_map(|x| [-1, 0, 1].map(|y| (x as f32 * 50.0, y as f32 * 70.0)));
        for at in wandered.chain([(-60.0, -70.0), (-57.0, -76.0)]).filter(|&at| hub.open(at)) {
            NpcId::ALL.iter().for_each(|&to| _ = walk(at, to, 0.1));
        }
    }

    /// Every sign leads where it says, by a tap and by the stick alone.
    #[test]
    fn every_place_is_walked_to_and_back() {
        let hub = HubTable::shipped();
        assert_eq!(hub.places.len(), PlaceId::ALL.len() - 1);
        let tap = |from: (f32, f32), to: PlaceId| {
            let (mut at, mut way, mut walked) = (from, None, 0.0);
            while let Some(next) = hub.step_to(at, hub.arrival(to).unwrap(), 1.0 / 60.0, &mut way) {
                assert!(hub.roomy(next, -GRAZE), "to {to:?}: walked into something at {next:?}");
                at = next;
                walked += 1.0 / 60.0;
                assert!(walked < 14.0, "to {to:?}: stuck at {at:?}");
            }
            assert_eq!(hub.place_at(at), Some(to));
            assert_eq!(hub.along_trail(at), 0.0, "{to:?} is not on the way to the cliff");
            at
        };
        for &from in PlaceId::ALL {
            let there = tap(hub.start, from);
            PlaceId::ALL.iter().for_each(|&to| _ = tap(there, to));
        }
        for place in &hub.places {
            let mut at = place.way[0];
            for &to in &place.way {
                for _ in 0..400 {
                    let (dx, dy) = (to.0 - at.0, to.1 - at.1);
                    let left = (dx * dx + dy * dy).sqrt();
                    if left < 1.0 {
                        break;
                    }
                    at = hub.walk(at, (dx / left, dy / left));
                    assert!(hub.open(at), "{at:?}");
                }
            }
            assert_eq!(hub.place_at(at), Some(place.place));
            let signs = |to: PlaceId, from: PlaceId| {
                hub.signs.iter().any(|sign| sign.to == to && hub.place_at(sign.at) == Some(from))
            };
            assert!(signs(place.place, PlaceId::Hearth) && signs(PlaceId::Hearth, place.place));
        }
    }

    #[test]
    fn nobody_walks_through_the_fire_or_a_person() {
        let hub = HubTable::shipped();
        assert!(!hub.open((0.0, 0.0)), "the fire");
        assert!(!hub.open(hub.spec(NpcId::Smith).unwrap().at));
        let mut at = hub.start;
        for _ in 0..600 {
            at = hub.walk(at, (0.0, 1.0));
            assert!(hub.open(at), "{at:?}");
        }
        assert!(at.1 < 0.0, "straight up from the start is the fire");
    }

    #[test]
    fn the_ground_is_a_clearing_with_paths_in_the_woods() {
        let hub = HubTable::shipped();
        let flat = hub.ground(|step| step);
        let slanted = hub.ground(|(x, y)| ((x + y) * 0.707, (y - x) * 0.354));
        for map in [flat, slanted] {
            let (x, y) = (HubTable::MAP_TILES as i32 / 2, HubTable::MAP_TILES as i32 / 2);
            assert_eq!(map.tile(x, y), Tile::Dirt, "bare round the fire");
            let count = |tile: Tile| {
                (0..HubTable::MAP_TILES as i32)
                    .flat_map(|x| (0..HubTable::MAP_TILES as i32).map(move |y| (x, y)))
                    .filter(|&(x, y)| map.tile(x, y) == tile)
                    .count()
            };
            let (dirt, trees) = (count(Tile::Dirt), count(Tile::Tree));
            assert!(dirt > 60 && trees > 1_000, "paths and woods: {dirt}, {trees}");
            for dx in -4..=4 {
                assert!(map.tile(x + dx, y).is_walkable());
            }
        }
    }

    #[test]
    fn an_npc_is_a_row_of_data() {
        // A new keeper of the potions shop, placed by data alone, who shows
        // after the first run.
        let text = SHIPPED_HUB.replacen(
            "(npc: Alchemist, at: (84.0, -200.0), greetings: 3, after_runs: 2),",
            "(npc: Alchemist, at: (160.0, 84.0), greetings: 1, after_runs: 1),",
            1,
        );
        let hub = HubTable::from_ron(&text).unwrap();
        let spec = hub.spec(NpcId::Alchemist).unwrap();
        assert_eq!((spec.at, spec.greetings), ((160.0, 84.0), 1));
        assert_eq!(hub.in_reach((160.0, 84.0), 0), None, "not before the first run");
        assert_eq!(hub.in_reach((160.0, 84.0), 1), Some(NpcId::Alchemist));
    }

    #[test]
    fn a_bad_camp_is_refused() {
        let outside = SHIPPED_HUB.replacen("at: (-104.0, 30.0)", "at: (-999.0, 30.0)", 1);
        assert!(HubTable::from_ron(&outside).unwrap_err().0.contains("outside"));
        let mute = SHIPPED_HUB.replacen("greetings: 1, after_runs: 3),\n    ],", "greetings: 0),\n    ],", 1);
        assert!(HubTable::from_ron(&mute).is_err());
        let twice = SHIPPED_HUB.replacen("npc: Tailor", "npc: Smith", 1);
        assert!(HubTable::from_ron(&twice).unwrap_err().0.contains("twice"));
        let mut hub = HubTable::shipped();
        hub.trail.rim.reverse();
        assert!(hub.validate().unwrap_err().0.contains("rim"));
        let mut hub = HubTable::shipped();
        hub.trail.path.pop();
        assert!(hub.validate().unwrap_err().0.contains("ledge"));
    }
}
