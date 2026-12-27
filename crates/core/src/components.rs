use bevy::prelude::*;
use emberbound_domain::bestiary::{BossKind, MonsterKind, Venom};
use emberbound_domain::combat;
use emberbound_domain::grudge::Grudge;
use emberbound_domain::math;
use emberbound_domain::objective::EliteTrait;
use emberbound_domain::shade::Shade;

/// The hero. Exactly one exists during a run. Spawned by `world` with at
/// least: `Transform`, `Sprite`, [`Health`], [`Armor`], [`Team::Hero`],
/// [`Velocity`], [`Knockback`], [`Body`], [`Facing`], [`YSort`].
#[derive(Component, Debug, Default)]
pub struct Player;

/// A lesser monster. Spawned by `monsters`.
#[derive(Component, Debug)]
pub struct Monster {
    pub kind: MonsterKind,
    pub xp_reward: u32,
}

/// Marks a guard of a lair (#567). Spawned by `monsters`.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct LairGuard {
    /// The lair's index in [`crate::RunStats::hunt`], or none once that lair
    /// has shut.
    pub lair: Option<usize>,
    /// How much larger than its kind it is drawn (a giant, #610).
    pub size: f32,
}

/// Marks an elite (a larger, tougher [`Monster`]): the Elite objective's, or
/// the one that remembers the hero ([`GrudgeFoe`]). Spawned by `monsters`; the
/// app counts the former's death for the objective.
#[derive(Component, Debug, Clone, Copy)]
pub struct Elite {
    /// Its extra trait; the grudge elite has none.
    pub quirk: Option<EliteTrait>,
    /// How much larger than its kind it is drawn.
    pub size: f32,
}

/// Marks the [`Elite`] that struck the hero down in the last run and came back
/// (#559), with the name it bears. Spawned by `monsters`; its death settles the
/// grudge (the app) and drops an item of gear for sure (`combat`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrudgeFoe(pub Grudge);

/// Marks the shade of the hero who fell last (#627), risen at their balbal.
/// Spawned by `monsters`, drawn as that hero in shadow. Its death is no kill
/// ([`crate::ActorDied::raised`]); the app gives back the kut it held.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShadeFoe(pub Shade);

/// A lesser monster a summoner boss raised, and the boss that raised it
/// (each summoner counts only its own against its cap). Spawned by
/// `monsters`. Its death rewards nothing and counts as no kill: `combat`
/// marks it [`crate::ActorDied::raised`], so a summoner fight can't be
/// stalled to farm embers, gold, kills or hunts.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Raised {
    pub by: Entity,
}

/// An elder dragon (boss). Spawned by `monsters`.
#[derive(Component, Debug)]
pub struct Dragon {
    pub kind: BossKind,
    pub xp_reward: u32,
}

/// The hero's bonded dragon. Spawned and driven by `combat`.
#[derive(Component, Debug, Default)]
pub struct Companion;

/// The main 2D camera. Spawned once at start-up by `world`.
#[derive(Component, Debug, Default)]
pub struct MainCamera;

/// Hit points. Only `combat` may reduce them (via [`crate::DamageRequest`],
/// or the slow, never fatal drain of [`Poisoned`]).
#[derive(Component, Debug, Clone, Copy, Deref, DerefMut)]
pub struct Health(pub combat::Health);

impl Health {
    pub fn full(max: f32) -> Self {
        Self(combat::Health::full(max))
    }
}

/// Flat damage reduction.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Armor(pub f32);

/// Which side something fights for. Attacks only hurt the other side.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Team {
    Hero,
    Horde,
}

/// Which side a shot in flight is on, for its looks only (the 3D view
/// colours the glow round the hero's shots and the horde's apart, #350).
/// `combat` keeps it in step with the shot's own side: a shot turned back
/// on the horde changes sides.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShotSide(pub Team);

/// A torch beside the Hearth camp's path (#447), standing at its transform,
/// and how brightly it burns: 0 unlit, 1 in full. `ui` lights it, the 3D view
/// casts its light.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct TorchLight(pub f32);

/// The colour a [`TorchLight`] casts, where it is not a plain fire's.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct TorchTint(pub Color);

/// A sprite carved in stone (the undercity's statues): the 3D view draws it
/// so, standing still.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stone;

/// Intended velocity in world units per second. Integrated by `world`.
/// Moving things are drawn smoothly between fixed steps ([`Interpolated`]).
#[derive(Component, Debug, Clone, Copy, Default, Deref, DerefMut)]
#[require(crate::Interpolated)]
pub struct Velocity(pub Vec2);

/// Extra velocity from being hit; added to [`Velocity`] and decayed by `world`.
#[derive(Component, Debug, Clone, Copy, Default, Deref, DerefMut)]
pub struct Knockback(pub Vec2);

/// Physical presence used for hits and terrain collision.
#[derive(Component, Debug, Clone, Copy)]
pub struct Body {
    /// Collision / hurt radius in world units.
    pub radius: f32,
    /// `true` for things on foot (blocked by water, trees, rocks...).
    /// `false` for anything that flies over terrain.
    pub walks: bool,
}

/// Unit vector the entity looks along. Sprites face right; `world` flips the
/// hero, `monsters` flips its own sprites.
#[derive(Component, Debug, Clone, Copy, Deref, DerefMut)]
pub struct Facing(pub Vec2);

impl Default for Facing {
    fn default() -> Self {
        Self(Vec2::X)
    }
}

/// Where the hero's next sword swing goes, settled every frame by `combat`
/// from the player's explicit aim, aim assist or [`Facing`]. Read by `world`
/// (an attacking hero turns to face a chosen or assisted aim) and `ui` (the
/// aim pointer).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Aim {
    /// Unit vector.
    pub direction: Vec2,
    /// The enemy aim assist locked onto, if that is what chose the direction.
    pub target: Option<Entity>,
    /// The sword can swing right now.
    pub ready: bool,
    /// The player chose this direction (mouse or a sliding sword finger),
    /// rather than aim assist or facing.
    pub deliberate: bool,
}

impl Default for Aim {
    fn default() -> Self {
        Self { direction: Vec2::X, target: None, ready: true, deliberate: false }
    }
}

/// Hurts the opposing team on touch (applied by `combat`). `shove`, when
/// set, is the knockback of the touch instead of the usual one: a yeti
/// sets it while its lunge lasts (`monsters`).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ContactDamage {
    pub damage: f32,
    pub shove: Option<f32>,
}

impl ContactDamage {
    /// A touch that hurts `damage` and shoves as usual.
    pub fn new(damage: f32) -> Self {
        Self { damage, shove: None }
    }
}

/// The entity is chilled by a frost breath (Rime's shards): it walks
/// `slow` slower (a share of its speed, `0.0..1.0`) for `remaining`
/// seconds. Knockback is not slowed. `combat` adds it on a hit, counts it
/// down and removes it; `world` slows the walk; `ui` tints the chilled.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Chilled {
    pub slow: f32,
    pub remaining: f32,
}

/// The hero is poisoned by a venomous touch (a dune scorpion's sting): they
/// lose `per_second` health a second for `remaining` seconds, but never
/// below 1, since the drain gives no mercy window. `combat` lays it on when
/// a [`Venomous`] monster's touch lands (a new sting starts the time
/// afresh), drains the health, counts it down and removes it; `ui` tints
/// the poisoned hero.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Poisoned {
    pub per_second: f32,
    pub remaining: f32,
}

impl Poisoned {
    /// The worse of two poisons: the stronger drain, for the longer time.
    /// Poisons laid together don't add up.
    pub fn worst(self, other: Self) -> Self {
        Self {
            per_second: self.per_second.max(other.per_second),
            remaining: self.remaining.max(other.remaining),
        }
    }
}

/// A monster whose touch poisons (its `venom` in the bestiary). `monsters`
/// gives it at spawn; `combat` poisons the hero ([`Poisoned`]) when its
/// touch lands.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Venomous(pub Venom);

/// A monster bears a shield in front (a drowned knight's): of every blow
/// that comes from within `arc` radians of `facing` (either side), `combat`
/// lets only `through` land (a share of its damage and its push, at least 1
/// damage), or nothing at all if that is 0 (a charging Drowned captain's).
/// `monsters` gives it at spawn, facing nowhere (blocking nothing)
/// until its first step, and turns `facing` to the hero at only `turn`
/// radians a second, so a quick hero can get round it.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Shielded {
    pub facing: Vec2,
    pub arc: f32,
    pub turn: f32,
    pub through: f32,
}

impl Shielded {
    /// Blows from closer than this to the bearer come from no side (a
    /// blast at its feet, a smite): no shield turns them.
    pub const SIDELESS: f32 = 3.0;

    /// Whether a blow coming from `origin` against a bearer standing at
    /// `at` strikes the shield.
    pub fn blocks(&self, at: Vec2, origin: Vec2) -> bool {
        let offset = origin - at;
        self.facing != Vec2::ZERO
            && offset.length() >= Self::SIDELESS
            && offset.normalize().dot(self.facing) >= math::cos(self.arc)
    }

    /// The share of a blow from `origin` that gets past the shield of a
    /// bearer standing at `at`: 1.0 when it does not strike the shield.
    pub fn lets_through(&self, at: Vec2, origin: Vec2) -> f32 {
        if self.blocks(at, origin) { self.through } else { 1.0 }
    }
}

/// A boss that veils the valley in fog while it lives (Sazkara's Bog
/// witch): only `view` world units round the hero can be seen. `monsters`
/// gives it at spawn; `ui` draws the fog. Gameplay never reads it, so the
/// fog only changes what the player sees.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Fog {
    pub view: f32,
}

/// One pillar of an ice wall (Buzkar's Frost shaman): nothing on foot
/// walks into the disc of `radius` round it, though flyers and shots pass
/// over. `monsters` raises the pillars and melts them; `world` stops
/// walkers at them, as at a tree or a rock. A walker caught inside one as
/// it rises walks out freely.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct IceWall {
    pub radius: f32,
}

/// The entity is cursed by a shadow breath (Umbra's bolts): every blow
/// against it deals `per_stack` more per stack (a share of the blow), for
/// `remaining` seconds. Each hit adds a stack, up to `max_stacks`, and
/// starts the time afresh. `combat` lays it on, counts it down, removes it
/// and raises the damage; `ui` tints the cursed.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Cursed {
    pub stacks: u32,
    pub max_stacks: u32,
    pub per_stack: f32,
    pub remaining: f32,
}

impl Cursed {
    /// What every blow against the cursed is multiplied by.
    pub fn factor(&self) -> f32 {
        1.0 + self.stacks as f32 * self.per_stack
    }
}

/// The monster is dazed after it crashed into something (#556): for
/// `remaining` seconds it does not walk and its touch does no harm. `combat`
/// lays it on and counts it down, `world` keeps it still, `ui` shows it.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Dazed {
    pub remaining: f32,
}

/// The dragon friend carries the hero (#591). `combat` puts it on and takes it
/// off, `world` makes the hero faster and seats them higher.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Riding {
    /// The way the dragon goes of its own accord, whatever the player steers:
    /// on to ground where it can set the hero down.
    pub onward: Option<Vec2>,
    /// Trees or water lie below, or just ahead.
    pub over: bool,
}

/// The dragon friend's breath marked this foe (#557): the hero's own blow on
/// it within `remaining` seconds sets off a burst. Kept by `combat`, shown by
/// `ui`.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct DuetMark {
    pub remaining: f32,
}

/// While present, damage requests against the entity are ignored.
/// `combat` ticks the timer and removes the component when it finishes.
#[derive(Component, Debug, Clone)]
pub struct Invulnerable(pub Timer);

impl Invulnerable {
    pub fn seconds(secs: f32) -> Self {
        Self(Timer::from_seconds(secs, TimerMode::Once))
    }
}

/// Marker: the hero is lunging, carried by a blow (the Katana's dash-cut),
/// and cannot be hurt while it lasts. `world` adds and removes it with the
/// lunge's [`Invulnerable`]; `ui` does not blink the hero for it, as a cut
/// is not a hit taken.
#[derive(Component, Debug, Default)]
pub struct Lunging;

/// The Bastion's Bulwark is raised on the hero. For `remaining` seconds
/// they cannot be hurt (`world` grants an [`Invulnerable`] of the Bulwark's
/// `seconds`, read from the roster; this counts down from the next step, so
/// it lasts a step longer) and `combat` turns the horde's missiles back as they reach
/// them, an elder dragon's breath included. Its cooldown starts once it
/// lowers. `world` adds
/// it, counts it down and removes it, and draws a ward around the hero
/// meanwhile; `ui` does not blink the hero for it, as a block is not a hit
/// taken.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Guarding {
    pub remaining: f32,
}

/// Marker: keep `Transform.translation.z` sorted by y so lower things draw
/// in front. `world` sets `z` from `y`, measured from a depth origin near the hero.
#[derive(Component, Debug, Default)]
pub struct YSort;

/// The hero's dash. Lives on the [`Player`]; owned and updated by `world`,
/// read by `ui` to draw the cooldown.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct DashCooldown {
    /// Seconds until the dash is ready again (`0.0` = ready).
    pub remaining: f32,
    /// Full cooldown length in seconds.
    pub total: f32,
    /// Seconds the last signature move still holds (the Wyrmcaller's
    /// Rally); the cooldown only starts once it is over.
    pub hold: f32,
}

/// One of a hydra's heads (Sazkara's Yedra, #194): a target of its own,
/// with its own [`Health`], beside the hydra's body, a [`Dragon`].
/// `monsters` spawns and drives it. `combat` hurts it like any of the
/// horde, but a head that falls is no death: it sends no
/// [`crate::ActorDied`] and stays, for `monsters` to turn into a stump, so
/// a head is no kill and no boss slain. Its blows show as the hydra's.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct HydraHead {
    /// The body it grows from.
    pub hydra: Entity,
    pub kind: BossKind,
}

/// The wandering goblin merchant (#558), on their visit. No [`Team`], no
/// [`Health`], no [`Monster`]: nothing can hurt them, they hurt no one, and
/// they count as nothing slain. `monsters` drives them; `ui` shows their ware,
/// its price and what they say.
#[derive(Component, Debug, Clone, Copy, PartialEq, Deref, DerefMut)]
pub struct Merchant(pub emberbound_domain::merchant::Visit);
