//! Roster context: who the player can be. Each hero has a body (health,
//! speed, armour), a signature move and an armory of three weapons; each
//! weapon has its own blow.
//!
//! What a hero or weapon *is* (the armory, the signature, the attack pattern)
//! stays in code. The numbers are data: [`Roster`] is read from
//! `assets/data/heroes.ron`, which every build embeds. A hero is playable once
//! the roster lists it and its starting weapon; [`Roster::resolve`] turns any
//! pick into a playable one.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::combat::AttackProfile;
use crate::combo::Combo;
use crate::profile::{HeroId, slug_id};
use crate::tuning::{TuningError, check_numbers};

slug_id! {
    /// A weapon in one hero's armory.
    WeaponId {
        /// The Warrior's wide sword arc. Today's sword.
        #[default]
        Longsword => "longsword",
        Greatsword => "greatsword",
        Spear => "spear",
        TwinDaggers => "twin_daggers",
        Katana => "katana",
        ThrowingKnives => "throwing_knives",
        EmberStaff => "ember_staff",
        FlameTome => "flame_tome",
        MeteorRod => "meteor_rod",
        Longbow => "longbow",
        Crossbow => "crossbow",
        Glaive => "glaive",
        ShieldMace => "shield_mace",
        Warhammer => "warhammer",
        Halberd => "halberd",
        BoneStaff => "bone_staff",
        DragonWhistle => "dragon_whistle",
        ChainFlail => "chain_flail",
    }
}

/// A hero's signature move, which takes the place of the dash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Signature {
    /// A quick dash with mercy frames.
    Dash,
    /// A dash through enemies; the next hit crits.
    Shadowstep,
    /// A ring of fire that knocks back what is close.
    FlameNova,
    /// A roll backward that fires a fan of arrows.
    VolleyRoll,
    /// A short block that reflects projectiles.
    Bulwark,
    /// The dragon attacks twice as fast for a while.
    Rally,
}

impl Signature {
    /// Whether the move carries the hero somewhere (a dash, a step, a
    /// roll), as opposed to one cast where they stand.
    pub fn carries_the_hero(self) -> bool {
        matches!(self, Signature::Dash | Signature::Shadowstep | Signature::VolleyRoll)
    }
}

/// How a weapon strikes. Several weapons share a pattern, with their own numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponPattern {
    /// A sweep around the hero's facing.
    Arc,
    /// A straight line ahead.
    Thrust,
    /// A short cone ahead.
    Cone,
    /// Something thrown or shot.
    Projectile,
    /// Circles the hero.
    Orbit,
    /// An impact on the ground at a distance.
    Ground,
    /// Hits everything the hero dashes through.
    DashCut,
    /// No attack of its own: the dragon fights harder instead.
    Companion,
}

impl HeroId {
    /// The hero's three weapons; the first is unlocked with the hero.
    pub fn armory(self) -> [WeaponId; 3] {
        use WeaponId::*;
        match self {
            HeroId::Warrior => [Longsword, Greatsword, Spear],
            HeroId::Duelist => [TwinDaggers, Katana, ThrowingKnives],
            HeroId::Emberseer => [EmberStaff, FlameTome, MeteorRod],
            HeroId::Ranger => [Longbow, Crossbow, Glaive],
            HeroId::Bastion => [ShieldMace, Warhammer, Halberd],
            HeroId::Wyrmcaller => [BoneStaff, DragonWhistle, ChainFlail],
        }
    }

    /// The weapon the hero comes with.
    pub fn starting_weapon(self) -> WeaponId {
        self.armory()[0]
    }

    /// Gold to unlock the hero; the Warrior comes free. Placeholder prices
    /// from the roster design until the economy (#64) tunes them.
    pub fn price(self) -> u64 {
        match self {
            HeroId::Warrior => 0,
            HeroId::Duelist => 1_500,
            HeroId::Emberseer | HeroId::Ranger => 2_500,
            HeroId::Bastion => 4_000,
            HeroId::Wyrmcaller => 6_000,
        }
    }

    /// The hero's signature move.
    pub fn signature(self) -> Signature {
        match self {
            HeroId::Warrior => Signature::Dash,
            HeroId::Duelist => Signature::Shadowstep,
            HeroId::Emberseer => Signature::FlameNova,
            HeroId::Ranger => Signature::VolleyRoll,
            HeroId::Bastion => Signature::Bulwark,
            HeroId::Wyrmcaller => Signature::Rally,
        }
    }
}

impl WeaponId {
    /// The hero whose armory holds this weapon.
    pub fn hero(self) -> HeroId {
        HeroId::ALL.iter().copied().find(|hero| hero.armory().contains(&self)).unwrap_or_default()
    }

    /// Gold to unlock the weapon once its hero is unlocked; the starting
    /// weapon comes with the hero. Placeholder prices until the economy (#64)
    /// tunes them.
    pub fn price(self) -> u64 {
        let hero = self.hero();
        match hero.armory().iter().position(|weapon| *weapon == self) {
            Some(0) | None => 0,
            Some(1) => 800,
            Some(_) => 1_200,
        }
    }

    /// Whether its shots fly out and back, hitting on both ways (the Glaive).
    pub fn returns(self) -> bool {
        self == WeaponId::Glaive
    }

    /// Whether its shots seek the nearest enemy as they fly (the Ember Staff).
    pub fn homes(self) -> bool {
        self == WeaponId::EmberStaff
    }

    /// How the weapon strikes.
    pub fn pattern(self) -> WeaponPattern {
        use WeaponId::*;
        match self {
            Longsword | Greatsword | Halberd => WeaponPattern::Arc,
            Spear | TwinDaggers | BoneStaff => WeaponPattern::Thrust,
            FlameTome | ShieldMace => WeaponPattern::Cone,
            ThrowingKnives | EmberStaff | Longbow | Crossbow | Glaive => WeaponPattern::Projectile,
            ChainFlail => WeaponPattern::Orbit,
            MeteorRod | Warhammer => WeaponPattern::Ground,
            Katana => WeaponPattern::DashCut,
            DragonWhistle => WeaponPattern::Companion,
        }
    }
}

/// A hero's body, as read from `assets/data/heroes.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroSpec {
    pub max_health: f32,
    /// World units per second.
    pub move_speed: f32,
    pub armor: f32,
    /// Seconds between uses of the signature move. For a move that holds
    /// for a while (the Bulwark, the Rally) it starts once the move ends.
    pub signature_cooldown: f32,
    /// What the Wyrmcaller's Rally does (hers alone; none for the others).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rally: Option<Rally>,
    /// What the Bastion's Bulwark does (theirs alone; left out, the shipped
    /// numbers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bulwark: Option<Bulwark>,
    /// What the Emberseer's Flame Nova does (theirs alone; left out, the
    /// shipped numbers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flame_nova: Option<FlameNova>,
    /// What the Ranger's Volley Roll looses (theirs alone; left out, the
    /// shipped numbers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volley_roll: Option<VolleyRoll>,
}

/// The Wyrmcaller's Rally: for `seconds` her dragon attacks `haste` times as
/// often. Her signature cooldown starts once it ends, so cooldown boons can
/// never keep it up for good.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rally {
    pub seconds: f32,
    pub haste: f32,
}

/// The Bastion's Bulwark: for `seconds` nothing hurts them and missiles
/// that reach them fly back. Its cooldown starts once it lowers. A missile
/// is turned back `ward_margin` world units beyond where it would strike
/// the hero, so it never reaches them first.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bulwark {
    #[serde(default = "Bulwark::default_seconds")]
    pub seconds: f32,
    #[serde(default = "Bulwark::default_ward_margin")]
    pub ward_margin: f32,
}

impl Bulwark {
    fn default_seconds() -> f32 {
        1.5
    }
    fn default_ward_margin() -> f32 {
        6.0
    }
}

impl Default for Bulwark {
    fn default() -> Self {
        Self { seconds: Self::default_seconds(), ward_margin: Self::default_ward_margin() }
    }
}

/// The Emberseer's Flame Nova: a ring of fire `radius` world units round
/// the hero that deals `damage` times a blow of their weapon and throws
/// back with `knockback`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlameNova {
    #[serde(default = "FlameNova::default_radius")]
    pub radius: f32,
    #[serde(default = "FlameNova::default_damage")]
    pub damage: f32,
    #[serde(default = "FlameNova::default_knockback")]
    pub knockback: f32,
}

impl FlameNova {
    fn default_radius() -> f32 {
        40.0
    }
    fn default_damage() -> f32 {
        0.6
    }
    fn default_knockback() -> f32 {
        280.0
    }
}

impl Default for FlameNova {
    fn default() -> Self {
        Self {
            radius: Self::default_radius(),
            damage: Self::default_damage(),
            knockback: Self::default_knockback(),
        }
    }
}

/// The Ranger's Volley Roll: `arrows` shots of their bow, spread evenly up
/// to `half_fan` degrees either side of the aim, each dealing `damage` times
/// a shot's damage.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VolleyRoll {
    #[serde(default = "VolleyRoll::default_arrows")]
    pub arrows: u32,
    #[serde(default = "VolleyRoll::default_half_fan")]
    pub half_fan: f32,
    #[serde(default = "VolleyRoll::default_damage")]
    pub damage: f32,
}

impl VolleyRoll {
    fn default_arrows() -> u32 {
        5
    }
    fn default_half_fan() -> f32 {
        30.0
    }
    fn default_damage() -> f32 {
        0.75
    }
}

impl Default for VolleyRoll {
    fn default() -> Self {
        Self {
            arrows: Self::default_arrows(),
            half_fan: Self::default_half_fan(),
            damage: Self::default_damage(),
        }
    }
}

/// How the hero moves when a move carries them, shared by every hero, how
/// fast any knockback dies away, and the hero's body.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Movement {
    /// A dash's speed (and a lunge's), as a multiple of the hero's move speed.
    #[serde(default = "Movement::default_dash_speed_factor")]
    pub dash_speed_factor: f32,
    /// Seconds a dash (a Shadowstep, a Volley Roll) lasts.
    #[serde(default = "Movement::default_dash_seconds")]
    pub dash_seconds: f32,
    /// Seconds the hero cannot be hurt after starting a dash.
    #[serde(default = "Movement::default_dash_mercy_seconds")]
    pub dash_mercy_seconds: f32,
    /// A lunge (the Katana's dash-cut) lasts as long as it takes to cover
    /// its distance at dash speed, at most this long.
    #[serde(default = "Movement::default_lunge_max_seconds")]
    pub lunge_max_seconds: f32,
    /// The hero is unhurt for a lunge's motion, at most this long, so boons
    /// that lengthen or repeat the lunge cannot stretch the cover.
    #[serde(default = "Movement::default_lunge_cover_seconds")]
    pub lunge_cover_seconds: f32,
    /// Seconds in which any knockback (the hero's or a monster's) loses
    /// half of its speed.
    #[serde(default = "Movement::default_knockback_half_life")]
    pub knockback_half_life: f32,
    /// The radius of the hero's body: what bumps into the ground and the
    /// horde, and what blows must reach to hurt them.
    #[serde(default = "Movement::default_body_radius")]
    pub body_radius: f32,
    /// How far (world units) the hero is eased sideways towards an opening
    /// it pushes past, so a one-tile gap (a sand tile between water) can be
    /// entered without lining up to the pixel; 0 for none.
    #[serde(default = "Movement::default_corner_assist")]
    pub corner_assist: f32,
}

impl Movement {
    fn default_dash_speed_factor() -> f32 {
        3.4
    }
    fn default_dash_seconds() -> f32 {
        0.18
    }
    fn default_dash_mercy_seconds() -> f32 {
        0.3
    }
    fn default_lunge_max_seconds() -> f32 {
        0.25
    }
    fn default_lunge_cover_seconds() -> f32 {
        0.125
    }
    fn default_knockback_half_life() -> f32 {
        0.08
    }
    fn default_body_radius() -> f32 {
        5.0
    }
    fn default_corner_assist() -> f32 {
        8.0
    }
}

impl Default for Movement {
    fn default() -> Self {
        Self {
            dash_speed_factor: Self::default_dash_speed_factor(),
            dash_seconds: Self::default_dash_seconds(),
            dash_mercy_seconds: Self::default_dash_mercy_seconds(),
            lunge_max_seconds: Self::default_lunge_max_seconds(),
            lunge_cover_seconds: Self::default_lunge_cover_seconds(),
            knockback_half_life: Self::default_knockback_half_life(),
            body_radius: Self::default_body_radius(),
            corner_assist: Self::default_corner_assist(),
        }
    }
}

/// How each weapon pattern strikes, shared by every weapon of that pattern,
/// and the Crescent Wave's crescent, shared by every weapon.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patterns {
    /// An arc's sweep (the Longsword, the Greatsword, the Halberd).
    #[serde(default)]
    pub arc: ArcPattern,
    /// The slam around the hero every few swings (the Greatsword).
    #[serde(default)]
    pub slam: Slam,
    /// A projectile weapon's shots.
    #[serde(default)]
    pub shot: ShotPattern,
    /// A ground blow's fall (the Meteor Rod, the Warhammer).
    #[serde(default)]
    pub ground: GroundPattern,
    /// A dash-cut's landing (the Katana).
    #[serde(default)]
    pub dash_cut: DashCut,
    /// The crescent the Crescent Wave boon sends out every few blows.
    #[serde(default)]
    pub crescent_wave: CrescentWave,
    /// The combo: every few blows in a row, a finisher (see
    /// [`crate::combo`]).
    #[serde(default)]
    pub combo: Combo,
}

/// An arc's sweep: anything within `point_blank` world units (plus its own
/// radius) is struck whatever the angle. The slash is drawn `span` reaches
/// wide and `offset` reaches out (looks only).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArcPattern {
    #[serde(default = "ArcPattern::default_point_blank")]
    pub point_blank: f32,
    #[serde(default = "ArcPattern::default_span")]
    pub span: f32,
    #[serde(default = "ArcPattern::default_offset")]
    pub offset: f32,
}

impl ArcPattern {
    fn default_point_blank() -> f32 {
        10.0
    }
    fn default_span() -> f32 {
        1.6
    }
    fn default_offset() -> f32 {
        0.6
    }
}

impl Default for ArcPattern {
    fn default() -> Self {
        Self {
            point_blank: Self::default_point_blank(),
            span: Self::default_span(),
            offset: Self::default_offset(),
        }
    }
}

/// A slam: its radius is `reach` times the weapon's reach, and it deals
/// `damage` times the swing's damage with `knockback` times its knockback.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slam {
    #[serde(default = "Slam::default_reach")]
    pub reach: f32,
    #[serde(default = "Slam::default_damage")]
    pub damage: f32,
    #[serde(default = "Slam::default_knockback")]
    pub knockback: f32,
}

impl Slam {
    fn default_reach() -> f32 {
        1.3
    }
    fn default_damage() -> f32 {
        1.25
    }
    fn default_knockback() -> f32 {
        1.5
    }
}

impl Default for Slam {
    fn default() -> Self {
        Self {
            reach: Self::default_reach(),
            damage: Self::default_damage(),
            knockback: Self::default_knockback(),
        }
    }
}

/// A projectile weapon's shot leaves the hero `offset` world units along its
/// heading; a seeking one (the Ember Staff's orb) turns toward the nearest
/// enemy within `homing_seek` world units, by at most `homing_turn` radians
/// a second.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShotPattern {
    #[serde(default = "ShotPattern::default_offset")]
    pub offset: f32,
    #[serde(default = "ShotPattern::default_homing_seek")]
    pub homing_seek: f32,
    #[serde(default = "ShotPattern::default_homing_turn")]
    pub homing_turn: f32,
}

impl ShotPattern {
    fn default_offset() -> f32 {
        6.0
    }
    fn default_homing_seek() -> f32 {
        80.0
    }
    fn default_homing_turn() -> f32 {
        4.0
    }
}

impl Default for ShotPattern {
    fn default() -> Self {
        Self {
            offset: Self::default_offset(),
            homing_seek: Self::default_homing_seek(),
            homing_turn: Self::default_homing_turn(),
        }
    }
}

/// Seconds between a ground blow's call and its impact: a meteor's fall
/// (the Meteor Rod), a hammer's swing (the Warhammer).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroundPattern {
    #[serde(default = "GroundPattern::default_meteor_seconds")]
    pub meteor_seconds: f32,
    #[serde(default = "GroundPattern::default_hammer_seconds")]
    pub hammer_seconds: f32,
}

impl GroundPattern {
    fn default_meteor_seconds() -> f32 {
        0.6
    }
    fn default_hammer_seconds() -> f32 {
        0.3
    }
}

impl Default for GroundPattern {
    fn default() -> Self {
        Self {
            meteor_seconds: Self::default_meteor_seconds(),
            hammer_seconds: Self::default_hammer_seconds(),
        }
    }
}

/// A dash-cut lands the hero `landing_margin` world units clear of every
/// body, so that they do not finish the cut standing in the horde.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DashCut {
    #[serde(default = "DashCut::default_landing_margin")]
    pub landing_margin: f32,
}

impl DashCut {
    fn default_landing_margin() -> f32 {
        5.0
    }
}

impl Default for DashCut {
    fn default() -> Self {
        Self { landing_margin: Self::default_landing_margin() }
    }
}

/// The Crescent Wave's crescent: it deals `damage` times the blow's damage,
/// flies at `speed` world units a second for `lifetime` seconds, `radius`
/// wide, through `pierce` extra enemies.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrescentWave {
    #[serde(default = "CrescentWave::default_damage")]
    pub damage: f32,
    #[serde(default = "CrescentWave::default_speed")]
    pub speed: f32,
    #[serde(default = "CrescentWave::default_radius")]
    pub radius: f32,
    #[serde(default = "CrescentWave::default_lifetime")]
    pub lifetime: f32,
    #[serde(default = "CrescentWave::default_pierce")]
    pub pierce: u32,
}

impl CrescentWave {
    fn default_damage() -> f32 {
        0.7
    }
    fn default_speed() -> f32 {
        175.0
    }
    fn default_radius() -> f32 {
        7.0
    }
    fn default_lifetime() -> f32 {
        0.75
    }
    fn default_pierce() -> u32 {
        4
    }
}

impl Default for CrescentWave {
    fn default() -> Self {
        Self {
            damage: Self::default_damage(),
            speed: Self::default_speed(),
            radius: Self::default_radius(),
            lifetime: Self::default_lifetime(),
            pierce: Self::default_pierce(),
        }
    }
}

/// A weapon's blow, as read from `assets/data/heroes.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeaponSpec {
    pub attack: AttackProfile,
    /// Seconds between blows.
    pub cooldown: f32,
    /// How far a blow reaches, in world units (the radius of an arc or a
    /// cone, the length of a thrust, how far a shot flies, how far away a
    /// ground blow lands).
    pub reach: f32,
    /// How wide a blow is: half the sweep of an arc or a cone in degrees,
    /// half the width of a thrust or of a shot, or the radius of a ground
    /// blow's impact, in world units.
    pub spread: f32,
    /// Every n-th blow also slams the ground around the hero (0: never).
    #[serde(default)]
    pub slam_every: u32,
    /// A shot's speed in world units per second (projectile weapons), or how
    /// fast the ball flies round its circle (orbit weapons).
    #[serde(default)]
    pub speed: f32,
    /// How many extra targets a shot passes through (projectile weapons only).
    #[serde(default)]
    pub pierce: u32,
    /// A shot that strikes also hits everything within this radius of the
    /// impact, in world units (0: no burst; projectile weapons only).
    #[serde(default)]
    pub burst: f32,
    /// Shots loosed at once, fanned around the aim (projectile weapons
    /// only; 0 or 1: a single shot).
    #[serde(default)]
    pub shots: u32,
    /// Degrees between neighbouring shots of a fan.
    #[serde(default)]
    pub fan: f32,
    /// How many times as often the hero's dragon attacks while this weapon
    /// is held (companion weapons only, at least 1; 0 elsewhere).
    #[serde(default)]
    pub dragon_haste: f32,
}

impl WeaponSpec {
    /// How many times as often the dragon attacks with this weapon held: 1
    /// unless it is a companion weapon (the Dragon Whistle).
    pub fn dragon_haste_factor(&self) -> f32 {
        self.dragon_haste.max(1.0)
    }

    /// How fast an orbit weapon's ball flies round its circle, in world
    /// units a second, with the hero's attack cooldown at `attack_cooldown`:
    /// cooldown boons speed it up as much as they shorten the cooldown, so
    /// it meets each enemy more often (it strikes each at most once per
    /// cooldown). Never so fast that it skips past what it meets in one
    /// gameplay step.
    pub fn orbit_speed(&self, attack_cooldown: f32) -> f32 {
        let haste = self.cooldown / attack_cooldown;
        if !(haste.is_finite() && haste > 0.0) {
            return self.speed;
        }
        (self.speed * haste).min(MAX_ORBIT_STEP * self.spread / STEP_SECONDS)
    }

    /// How much a blow's area grows with the hero's reach at `attack_reach`:
    /// Long Reach widens a ground blow's impact and a bolt's burst as much
    /// as it lengthens the reach (1 at the weapon's own reach).
    pub fn area_scale(&self, attack_reach: f32) -> f32 {
        attack_reach / self.reach
    }

    /// The unit headings of one blow's shots around `aim`, `fan` degrees
    /// apart and centred on it: just `aim` for a single shot.
    pub fn headings(&self, aim: (f32, f32)) -> Vec<(f32, f32)> {
        let shots = self.shots.max(1);
        (0..shots)
            .map(|i| {
                let turn = (i as f32 - (shots - 1) as f32 * 0.5) * self.fan.to_radians();
                let (sin, cos) = turn.sin_cos();
                (aim.0 * cos - aim.1 * sin, aim.0 * sin + aim.1 * cos)
            })
            .collect()
    }
}

/// The most a companion weapon may hasten the dragon.
pub const MAX_DRAGON_HASTE: f32 = 5.0;

/// The furthest an orbit weapon's ball may fly in one gameplay step, in
/// its own radii: any further and it could skip past what it meets.
const MAX_ORBIT_STEP: f32 = 2.0;

/// One gameplay step, in seconds.
const STEP_SECONDS: f32 = 1.0 / 60.0;

/// The most shots one blow may loose.
pub const MAX_SHOTS: u32 = 16;

/// Every playable hero and weapon, as read from `assets/data/heroes.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roster {
    pub heroes: BTreeMap<HeroId, HeroSpec>,
    pub weapons: BTreeMap<WeaponId, WeaponSpec>,
    /// Dashes, lunges and knockback (left out, the shipped numbers).
    #[serde(default)]
    pub movement: Movement,
    /// How each weapon pattern strikes (left out, the shipped numbers).
    #[serde(default)]
    pub patterns: Patterns,
}

/// The shipped roster file, embedded in every build.
pub const SHIPPED_ROSTER: &str = include_str!("../../../assets/data/heroes.ron");

impl Default for Roster {
    fn default() -> Self {
        Self::shipped()
    }
}

impl Roster {
    /// The roster every build ships with. Its tests make sure it loads.
    pub fn shipped() -> Self {
        Self::from_ron(SHIPPED_ROSTER).unwrap_or_else(|error| panic!("assets/data/heroes.ron: {error}"))
    }

    /// Reads and validates a roster file.
    pub fn from_ron(text: &str) -> Result<Self, TuningError> {
        let roster: Roster = ron::from_str(text).map_err(|error| TuningError(error.to_string()))?;
        roster.validate()?;
        Ok(roster)
    }

    /// Checks the Warrior and every listed hero's starting weapon are there,
    /// and no number is out of range.
    pub fn validate(&self) -> Result<(), TuningError> {
        let fail = |message: String| Err(TuningError(message));
        if !self.heroes.contains_key(&HeroId::Warrior) {
            return fail("heroes: Warrior must be listed".into());
        }
        for (hero, spec) in &self.heroes {
            check_numbers(
                &format!("heroes.{hero:?}"),
                &[
                    ("max_health", spec.max_health, true),
                    ("move_speed", spec.move_speed, true),
                    ("armor", spec.armor, false),
                    ("signature_cooldown", spec.signature_cooldown, true),
                ],
            )?;
            let rallies = hero.signature() == Signature::Rally;
            match spec.rally {
                None if rallies => return fail(format!("heroes.{hero:?}: the Rally needs a rally")),
                Some(_) if !rallies => {
                    return fail(format!("heroes.{hero:?}: rally is for the Rally's hero only"));
                }
                Some(rally) => {
                    check_numbers(
                        &format!("heroes.{hero:?}.rally"),
                        &[("seconds", rally.seconds, true), ("haste", rally.haste, true)],
                    )?;
                    if !(1.0..=MAX_DRAGON_HASTE).contains(&rally.haste) {
                        return fail(format!(
                            "heroes.{hero:?}.rally: haste must be between 1 and {MAX_DRAGON_HASTE}, got {}",
                            rally.haste
                        ));
                    }
                }
                None => {}
            }
            let signature = hero.signature();
            let only = |field: &str, theirs: Signature| -> Result<(), TuningError> {
                if signature == theirs {
                    Ok(())
                } else {
                    Err(TuningError(format!("heroes.{hero:?}: {field} is for the {theirs:?}'s hero only")))
                }
            };
            if let Some(bulwark) = spec.bulwark {
                only("bulwark", Signature::Bulwark)?;
                check_numbers(
                    &format!("heroes.{hero:?}.bulwark"),
                    &[("seconds", bulwark.seconds, true), ("ward_margin", bulwark.ward_margin, false)],
                )?;
            }
            if let Some(nova) = spec.flame_nova {
                only("flame_nova", Signature::FlameNova)?;
                check_numbers(
                    &format!("heroes.{hero:?}.flame_nova"),
                    &[
                        ("radius", nova.radius, true),
                        ("damage", nova.damage, true),
                        ("knockback", nova.knockback, false),
                    ],
                )?;
            }
            if let Some(volley) = spec.volley_roll {
                only("volley_roll", Signature::VolleyRoll)?;
                let name = format!("heroes.{hero:?}.volley_roll");
                check_numbers(
                    &name,
                    &[("half_fan", volley.half_fan, false), ("damage", volley.damage, true)],
                )?;
                if !(1..=MAX_SHOTS).contains(&volley.arrows) {
                    return fail(format!(
                        "{name}: arrows must be between 1 and {MAX_SHOTS}, got {}",
                        volley.arrows
                    ));
                }
                if volley.half_fan > 180.0 {
                    return fail(format!(
                        "{name}: half_fan is degrees either side of the aim, at most 180, got {}",
                        volley.half_fan
                    ));
                }
            }
            if !self.weapons.contains_key(&hero.starting_weapon()) {
                return fail(format!(
                    "heroes.{hero:?}: its starting weapon {:?} is not listed",
                    hero.starting_weapon()
                ));
            }
        }
        let movement = &self.movement;
        check_numbers(
            "movement",
            &[
                ("dash_speed_factor", movement.dash_speed_factor, true),
                ("dash_seconds", movement.dash_seconds, true),
                ("dash_mercy_seconds", movement.dash_mercy_seconds, false),
                ("lunge_max_seconds", movement.lunge_max_seconds, true),
                ("lunge_cover_seconds", movement.lunge_cover_seconds, false),
                ("knockback_half_life", movement.knockback_half_life, true),
                ("body_radius", movement.body_radius, true),
                ("corner_assist", movement.corner_assist, false),
            ],
        )?;
        let Patterns { arc, slam, shot, ground, dash_cut, crescent_wave, combo } = &self.patterns;
        check_numbers(
            "patterns.arc",
            &[
                ("point_blank", arc.point_blank, false),
                ("span", arc.span, true),
                ("offset", arc.offset, false),
            ],
        )?;
        check_numbers(
            "patterns.slam",
            &[
                ("reach", slam.reach, true),
                ("damage", slam.damage, true),
                ("knockback", slam.knockback, false),
            ],
        )?;
        check_numbers(
            "patterns.shot",
            &[
                ("offset", shot.offset, false),
                ("homing_seek", shot.homing_seek, false),
                ("homing_turn", shot.homing_turn, false),
            ],
        )?;
        check_numbers(
            "patterns.ground",
            &[
                ("meteor_seconds", ground.meteor_seconds, true),
                ("hammer_seconds", ground.hammer_seconds, true),
            ],
        )?;
        check_numbers("patterns.dash_cut", &[("landing_margin", dash_cut.landing_margin, false)])?;
        check_numbers(
            "patterns.crescent_wave",
            &[
                ("damage", crescent_wave.damage, true),
                ("speed", crescent_wave.speed, true),
                ("radius", crescent_wave.radius, true),
                ("lifetime", crescent_wave.lifetime, true),
            ],
        )?;
        check_numbers(
            "patterns.combo",
            &[
                ("damage", combo.damage, true),
                ("knockback", combo.knockback, false),
                ("reach", combo.reach, true),
                ("break_seconds", combo.break_seconds, false),
            ],
        )?;
        for (weapon, spec) in &self.weapons {
            let name = format!("weapons.{weapon:?}");
            let attack = &spec.attack;
            check_numbers(
                &name,
                &[
                    ("attack.damage", attack.damage, true),
                    ("attack.crit_chance", attack.crit_chance, false),
                    ("attack.knockback", attack.knockback, false),
                    ("cooldown", spec.cooldown, true),
                    ("reach", spec.reach, true),
                    ("spread", spec.spread, true),
                    ("burst", spec.burst, false),
                    ("fan", spec.fan, false),
                    ("dragon_haste", spec.dragon_haste, false),
                ],
            )?;
            let companion = weapon.pattern() == WeaponPattern::Companion;
            if companion && !(1.0..=MAX_DRAGON_HASTE).contains(&spec.dragon_haste) {
                return fail(format!(
                    "{name}: a companion weapon needs a dragon_haste between 1 and {MAX_DRAGON_HASTE}, got {}",
                    spec.dragon_haste
                ));
            }
            if !companion && spec.dragon_haste != 0.0 {
                return fail(format!("{name}: dragon_haste is for companion weapons only"));
            }
            if spec.shots > MAX_SHOTS {
                return fail(format!("{name}: shots must be at most {MAX_SHOTS}, got {}", spec.shots));
            }
            if (spec.shots > 1 || spec.fan > 0.0) && weapon.pattern() != WeaponPattern::Projectile {
                return fail(format!("{name}: shots and fan are for projectile weapons only"));
            }
            if spec.fan > 90.0 {
                return fail(format!("{name}: fan is degrees between shots, at most 90, got {}", spec.fan));
            }
            if matches!(weapon.pattern(), WeaponPattern::Arc | WeaponPattern::Cone) && spec.spread > 180.0 {
                return fail(format!(
                    "{name}: spread is half an arc or cone in degrees, at most 180, got {}",
                    spec.spread
                ));
            }
            if weapon.pattern() == WeaponPattern::Projectile && !(spec.speed > 0.0 && spec.speed.is_finite())
            {
                return fail(format!(
                    "{name}: a projectile weapon needs a speed above 0, got {}",
                    spec.speed
                ));
            }
            if weapon.pattern() == WeaponPattern::Orbit {
                if !(spec.speed > 0.0 && spec.speed.is_finite()) {
                    return fail(format!(
                        "{name}: an orbit weapon needs a speed above 0, got {}",
                        spec.speed
                    ));
                }
                // In one gameplay step the ball must not fly further than
                // its own width, or it could skip past what it meets.
                if spec.speed * STEP_SECONDS > MAX_ORBIT_STEP * spec.spread {
                    return fail(format!(
                        "{name}: an orbit weapon's ball would skip past what it meets: a speed of {} \
                         needs a spread of at least {}",
                        spec.speed,
                        spec.speed * STEP_SECONDS / MAX_ORBIT_STEP
                    ));
                }
            }
            if attack.crit_chance > 1.0 {
                return fail(format!(
                    "{name}: attack.crit_chance must be between 0.0 and 1.0, got {}",
                    attack.crit_chance
                ));
            }
            if !(attack.crit_multiplier >= 1.0 && attack.crit_multiplier.is_finite()) {
                return fail(format!(
                    "{name}: attack.crit_multiplier must be 1 or more, got {}",
                    attack.crit_multiplier
                ));
            }
        }
        Ok(())
    }

    /// Whether `hero` can be played: the roster lists it.
    pub fn is_playable(&self, hero: HeroId) -> bool {
        self.heroes.contains_key(&hero)
    }

    /// The hero and weapon a run with this pick plays: the Warrior in place
    /// of a hero the roster does not list, and the hero's starting weapon in
    /// place of a weapon that is not in their armory or not listed.
    pub fn resolve(&self, hero: HeroId, weapon: WeaponId) -> (HeroId, WeaponId) {
        let hero = if self.is_playable(hero) { hero } else { HeroId::Warrior };
        let weapon = if hero.armory().contains(&weapon) && self.weapons.contains_key(&weapon) {
            weapon
        } else {
            hero.starting_weapon()
        };
        (hero, weapon)
    }

    /// What the Rally does: the numbers of the hero whose signature it is
    /// (none when the roster does not list her).
    pub fn rally(&self) -> Option<Rally> {
        self.heroes.values().find_map(|hero| hero.rally)
    }

    /// What the Bulwark does: the numbers of the hero whose signature it is,
    /// else the shipped ones.
    pub fn bulwark(&self) -> Bulwark {
        self.heroes.values().find_map(|hero| hero.bulwark).unwrap_or_default()
    }

    /// What the Flame Nova does: the numbers of the hero whose signature it
    /// is, else the shipped ones.
    pub fn flame_nova(&self) -> FlameNova {
        self.heroes.values().find_map(|hero| hero.flame_nova).unwrap_or_default()
    }

    /// What the Volley Roll looses: the numbers of the hero whose signature
    /// it is, else the shipped ones.
    pub fn volley_roll(&self) -> VolleyRoll {
        self.heroes.values().find_map(|hero| hero.volley_roll).unwrap_or_default()
    }

    /// The specs of a pick, after [`Roster::resolve`].
    pub fn specs(&self, hero: HeroId, weapon: WeaponId) -> (&HeroSpec, &WeaponSpec) {
        let (hero, weapon) = self.resolve(hero, weapon);
        (&self.heroes[&hero], &self.weapons[&weapon])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_weapon_is_in_exactly_one_armory() {
        for &weapon in WeaponId::ALL {
            let owners = HeroId::ALL.iter().filter(|hero| hero.armory().contains(&weapon)).count();
            assert_eq!(owners, 1, "{weapon:?}");
            assert!(weapon.hero().armory().contains(&weapon));
        }
        assert_eq!(HeroId::ALL.len() * 3, WeaponId::ALL.len());
        assert_eq!(HeroId::Warrior.signature(), Signature::Dash);
        assert_eq!(WeaponId::Longsword.pattern(), WeaponPattern::Arc);
    }

    #[test]
    fn starting_picks_are_free_and_the_rest_cost_gold() {
        assert_eq!(HeroId::Warrior.price(), 0);
        for &hero in HeroId::ALL {
            assert_eq!(hero.starting_weapon().price(), 0, "{hero:?}");
            assert!(hero.armory()[1..].iter().all(|weapon| weapon.price() > 0), "{hero:?}");
            assert!(hero == HeroId::Warrior || hero.price() > 0, "{hero:?}");
        }
    }

    #[test]
    fn weapons_save_by_slug() {
        for &weapon in WeaponId::ALL {
            assert_eq!(WeaponId::from_slug(weapon.slug()), Some(weapon));
        }
        assert_eq!(WeaponId::from_slug("twin_daggers"), Some(WeaponId::TwinDaggers));
        assert_eq!(WeaponId::from_slug("lightsaber"), None);
    }

    /// Regression: the Warrior with the Longsword is today's hero, number for number.
    #[test]
    fn the_warrior_keeps_todays_numbers() {
        let roster = Roster::shipped();
        let (hero, weapon) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
        assert_eq!(
            *hero,
            HeroSpec {
                max_health: 100.0,
                move_speed: 78.0,
                armor: 0.0,
                signature_cooldown: 1.6,
                rally: None,
                bulwark: None,
                flame_nova: None,
                volley_roll: None,
            }
        );
        assert_eq!(
            *weapon,
            WeaponSpec {
                attack: AttackProfile {
                    damage: 12.0,
                    crit_chance: 0.05,
                    crit_multiplier: 2.0,
                    knockback: 120.0,
                    hero_blow: false,
                },
                cooldown: 0.42,
                reach: 26.0,
                spread: 75.0,
                slam_every: 0,
                speed: 0.0,
                pierce: 0,
                burst: 0.0,
                shots: 0,
                fan: 0.0,
                dragon_haste: 0.0,
            }
        );
    }

    /// The Warrior's other two weapons play: the Greatsword is a slow, wide
    /// arc that hits harder and slams, the Spear a long, narrow thrust.
    #[test]
    fn the_warrior_wields_the_greatsword_and_the_spear() {
        let roster = Roster::shipped();
        let longsword = roster.weapons[&WeaponId::Longsword];
        for weapon in HeroId::Warrior.armory() {
            assert_eq!(roster.resolve(HeroId::Warrior, weapon), (HeroId::Warrior, weapon));
        }
        let greatsword = roster.weapons[&WeaponId::Greatsword];
        assert!(greatsword.cooldown > longsword.cooldown);
        assert!(greatsword.attack.damage > longsword.attack.damage);
        assert!(greatsword.attack.knockback > longsword.attack.knockback);
        assert!(greatsword.spread > longsword.spread && greatsword.reach > longsword.reach);
        assert_eq!(greatsword.slam_every, 3);
        let spear = roster.weapons[&WeaponId::Spear];
        assert_eq!(WeaponId::Spear.pattern(), WeaponPattern::Thrust);
        assert!(spear.reach > greatsword.reach);
        assert!(spear.spread < spear.reach / 4.0, "a thrust is a narrow line");
        assert_eq!(spear.slam_every, 0);
    }

    #[test]
    fn the_ranger_shoots_piercing_arrows_from_afar() {
        let roster = Roster::shipped();
        assert!(roster.is_playable(HeroId::Ranger));
        assert_eq!(roster.resolve(HeroId::Ranger, WeaponId::Longbow), (HeroId::Ranger, WeaponId::Longbow));
        for weapon in HeroId::Ranger.armory() {
            assert_eq!(roster.resolve(HeroId::Ranger, weapon), (HeroId::Ranger, weapon));
        }
        let (ranger, longbow) = roster.specs(HeroId::Ranger, WeaponId::Longbow);
        let (warrior, longsword) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
        assert!(ranger.max_health < warrior.max_health, "kites rather than tanks");
        assert_eq!(WeaponId::Longbow.pattern(), WeaponPattern::Projectile);
        assert!(longbow.reach > 4.0 * longsword.reach, "shoots from afar");
        assert!(longbow.speed > 0.0);
        assert_eq!(longbow.pierce, 1, "an arrow pierces one enemy");
        assert!(!WeaponId::Longbow.returns() && longbow.burst == 0.0);

        let crossbow = roster.weapons[&WeaponId::Crossbow];
        assert!(crossbow.cooldown > longbow.cooldown && crossbow.speed < longbow.speed, "slow");
        assert!(crossbow.attack.damage > longbow.attack.damage);
        assert!(crossbow.burst > 0.0 && crossbow.pierce == 0, "a bolt bursts where it strikes");

        let glaive = roster.weapons[&WeaponId::Glaive];
        assert!(WeaponId::Glaive.returns() && glaive.burst == 0.0);
        assert!(glaive.pierce >= 10, "flies through everything");
        assert!(glaive.reach < longbow.reach, "a shorter throw, out and back");
    }

    #[test]
    fn the_duelist_is_fast_and_fragile_with_quick_keen_daggers() {
        let roster = Roster::shipped();
        assert!(roster.is_playable(HeroId::Duelist));
        assert_eq!(HeroId::Duelist.signature(), Signature::Shadowstep);
        let (duelist, daggers) = roster.specs(HeroId::Duelist, WeaponId::TwinDaggers);
        let (warrior, longsword) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
        assert!(duelist.max_health < warrior.max_health && duelist.move_speed > warrior.move_speed);
        assert!(duelist.signature_cooldown < warrior.signature_cooldown, "steps often");
        assert_eq!(WeaponId::TwinDaggers.pattern(), WeaponPattern::Thrust);
        assert!(daggers.cooldown < longsword.cooldown && daggers.reach < longsword.reach, "quick and short");
        assert!(daggers.attack.crit_chance > longsword.attack.crit_chance, "keen");
    }

    #[test]
    fn the_duelists_katana_cuts_far_and_her_knives_fan_out() {
        let roster = Roster::shipped();
        for weapon in HeroId::Duelist.armory() {
            assert_eq!(roster.resolve(HeroId::Duelist, weapon), (HeroId::Duelist, weapon));
        }
        let daggers = roster.weapons[&WeaponId::TwinDaggers];
        let katana = roster.weapons[&WeaponId::Katana];
        assert_eq!(WeaponId::Katana.pattern(), WeaponPattern::DashCut);
        assert!(katana.reach > daggers.reach && katana.attack.damage > daggers.attack.damage, "a long cut");
        assert!(katana.cooldown > daggers.cooldown, "slower than the stabs");
        let knives = roster.weapons[&WeaponId::ThrowingKnives];
        assert_eq!(WeaponId::ThrowingKnives.pattern(), WeaponPattern::Projectile);
        assert_eq!(knives.shots, 3);
        assert!(knives.reach < roster.weapons[&WeaponId::Longbow].reach, "short range");
        let fan = knives.headings((1.0, 0.0));
        assert_eq!(fan.len(), 3);
        assert!(
            (fan[1].0 - 1.0).abs() < 1e-6 && fan[1].1.abs() < 1e-6,
            "the middle knife flies along the aim"
        );
        let spread = fan[0].1.atan2(fan[0].0).to_degrees();
        assert!((spread + knives.fan).abs() < 1e-3, "{spread}");
        // A single-shot weapon looses along the aim.
        assert_eq!(daggers.headings((0.0, 1.0)), vec![(0.0, 1.0)]);
    }

    #[test]
    fn the_wyrmcaller_pokes_weakly_and_fights_through_her_dragon() {
        let roster = Roster::shipped();
        assert!(roster.is_playable(HeroId::Wyrmcaller));
        assert_eq!(HeroId::Wyrmcaller.signature(), Signature::Rally);
        assert_eq!(
            roster.resolve(HeroId::Wyrmcaller, WeaponId::BoneStaff),
            (HeroId::Wyrmcaller, WeaponId::BoneStaff)
        );
        let (wyrmcaller, staff) = roster.specs(HeroId::Wyrmcaller, WeaponId::BoneStaff);
        let (warrior, longsword) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
        assert!(wyrmcaller.max_health < warrior.max_health, "frail");
        assert!(wyrmcaller.signature_cooldown > warrior.signature_cooldown, "a long call, now and then");
        assert_eq!(WeaponId::BoneStaff.pattern(), WeaponPattern::Thrust);
        assert!(staff.attack.damage < longsword.attack.damage, "a weak poke");
        assert_eq!(staff.dragon_haste_factor(), 1.0, "her dragon at its usual pace");
    }

    #[test]
    fn the_chain_flail_circles_her_with_a_ball() {
        let roster = Roster::shipped();
        let flail = WeaponId::ChainFlail;
        assert_eq!(roster.resolve(HeroId::Wyrmcaller, flail), (HeroId::Wyrmcaller, flail));
        assert_eq!(flail.pattern(), WeaponPattern::Orbit);
        let spec = roster.weapons[&flail];
        assert!(spec.speed > 0.0);
        assert!(spec.speed / 60.0 <= 2.0 * spec.spread, "the ball never skips a step's width");
        assert_eq!(spec.dragon_haste_factor(), 1.0);
        // Every weapon in the roster now ships.
        for &weapon in WeaponId::ALL {
            assert!(roster.weapons.contains_key(&weapon), "{weapon:?}");
        }
    }

    #[test]
    fn the_dragon_whistle_strikes_nothing_and_hastens_the_dragon() {
        let roster = Roster::shipped();
        let whistle = WeaponId::DragonWhistle;
        assert_eq!(roster.resolve(HeroId::Wyrmcaller, whistle), (HeroId::Wyrmcaller, whistle));
        assert_eq!(whistle.pattern(), WeaponPattern::Companion);
        assert_eq!(roster.weapons[&whistle].dragon_haste_factor(), 3.0, "fires three times as often");
        for (weapon, spec) in &roster.weapons {
            if *weapon != whistle {
                assert_eq!(spec.dragon_haste_factor(), 1.0, "{weapon:?}");
            }
        }
    }

    #[test]
    fn the_bastion_is_slow_and_tough_and_bashes_hard() {
        let roster = Roster::shipped();
        assert!(roster.is_playable(HeroId::Bastion));
        assert_eq!(HeroId::Bastion.signature(), Signature::Bulwark);
        assert_eq!(
            roster.resolve(HeroId::Bastion, WeaponId::ShieldMace),
            (HeroId::Bastion, WeaponId::ShieldMace)
        );
        let (bastion, shield) = roster.specs(HeroId::Bastion, WeaponId::ShieldMace);
        let (warrior, longsword) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
        assert!(bastion.max_health > warrior.max_health && bastion.armor > warrior.armor, "a tank");
        assert!(bastion.move_speed < warrior.move_speed, "slow");
        assert!(bastion.signature_cooldown > warrior.signature_cooldown, "a long block, rarely");
        assert_eq!(WeaponId::ShieldMace.pattern(), WeaponPattern::Cone);
        assert!(shield.reach < longsword.reach, "a short cone");
        assert!(shield.attack.knockback > 2.0 * longsword.attack.knockback, "big knockback");
        for weapon in HeroId::Bastion.armory() {
            assert_eq!(roster.resolve(HeroId::Bastion, weapon), (HeroId::Bastion, weapon));
        }
    }

    #[test]
    fn the_bastions_halberd_sweeps_all_the_way_round() {
        let roster = Roster::shipped();
        let halberd = roster.weapons[&WeaponId::Halberd];
        let shield = roster.weapons[&WeaponId::ShieldMace];
        assert_eq!(WeaponId::Halberd.pattern(), WeaponPattern::Arc);
        assert_eq!(halberd.spread, 180.0, "a full circle");
        assert!(halberd.reach > shield.reach, "a long haft");
        assert!(halberd.attack.knockback < shield.attack.knockback, "a sweep, not a bash");
    }

    #[test]
    fn the_bastions_warhammer_slams_slow_and_heavy_close_by() {
        let roster = Roster::shipped();
        assert_eq!(
            roster.resolve(HeroId::Bastion, WeaponId::Warhammer),
            (HeroId::Bastion, WeaponId::Warhammer)
        );
        let shield = roster.weapons[&WeaponId::ShieldMace];
        let hammer = roster.weapons[&WeaponId::Warhammer];
        let rod = roster.weapons[&WeaponId::MeteorRod];
        assert_eq!(WeaponId::Warhammer.pattern(), WeaponPattern::Ground);
        assert!(
            hammer.cooldown > shield.cooldown && hammer.attack.damage > shield.attack.damage,
            "slow, heavy"
        );
        assert!(hammer.reach < rod.reach / 2.0, "lands close, in front of him");
        assert!(hammer.spread > hammer.reach, "its shockwave spreads all around");
    }

    #[test]
    fn the_emberseer_casts_slow_homing_orbs() {
        let roster = Roster::shipped();
        assert!(roster.is_playable(HeroId::Emberseer));
        assert_eq!(
            roster.resolve(HeroId::Emberseer, WeaponId::EmberStaff),
            (HeroId::Emberseer, WeaponId::EmberStaff)
        );
        assert_eq!(HeroId::Emberseer.signature(), Signature::FlameNova);
        let (seer, staff) = roster.specs(HeroId::Emberseer, WeaponId::EmberStaff);
        let (warrior, longsword) = roster.specs(HeroId::Warrior, WeaponId::Longsword);
        let longbow = roster.weapons[&WeaponId::Longbow];
        assert!(seer.max_health < warrior.max_health, "a glass cannon");
        assert_eq!(WeaponId::EmberStaff.pattern(), WeaponPattern::Projectile);
        assert!(WeaponId::EmberStaff.homes() && !WeaponId::Longbow.homes());
        assert!(staff.cooldown > longbow.cooldown, "a slow fire rate");
        assert!(staff.attack.damage > longsword.attack.damage, "each orb hits hard");
        assert!(staff.speed < longbow.speed && staff.pierce == 0 && staff.burst == 0.0);

        for weapon in HeroId::Emberseer.armory() {
            assert_eq!(roster.resolve(HeroId::Emberseer, weapon), (HeroId::Emberseer, weapon));
        }
        let tome = roster.weapons[&WeaponId::FlameTome];
        assert_eq!(WeaponId::FlameTome.pattern(), WeaponPattern::Cone);
        assert!(tome.cooldown < longsword.cooldown / 2.0, "breathed again and again");
        assert!(tome.attack.damage < longsword.attack.damage / 2.0, "many small burns");
        assert!(tome.reach < 2.0 * longsword.reach && tome.spread <= 45.0, "a short, narrow cone");
        let rod = roster.weapons[&WeaponId::MeteorRod];
        assert_eq!(WeaponId::MeteorRod.pattern(), WeaponPattern::Ground);
        assert!(rod.cooldown > staff.cooldown && rod.attack.damage > staff.attack.damage, "slow and heavy");
        assert!(rod.spread < rod.reach, "lands away from the hero");
    }

    #[test]
    fn the_shipped_roster_loads_and_reads_back() {
        let roster = Roster::shipped();
        let text = ron::ser::to_string_pretty(&roster, Default::default()).unwrap();
        assert_eq!(Roster::from_ron(&text), Ok(roster));
    }

    #[test]
    fn a_pick_resolves_to_something_playable() {
        let mut roster = Roster::shipped();
        roster.heroes.retain(|hero, _| *hero == HeroId::Warrior);
        roster.weapons.retain(|weapon, _| *weapon == WeaponId::Longsword);
        assert_eq!(
            roster.resolve(HeroId::Warrior, WeaponId::Longsword),
            (HeroId::Warrior, WeaponId::Longsword)
        );
        assert!(!roster.is_playable(HeroId::Ranger));
        assert_eq!(roster.resolve(HeroId::Ranger, WeaponId::Longbow), (HeroId::Warrior, WeaponId::Longsword));
        assert_eq!(roster.resolve(HeroId::Warrior, WeaponId::Spear), (HeroId::Warrior, WeaponId::Longsword));

        let longsword = roster.weapons[&WeaponId::Longsword];
        let ranger = HeroSpec { max_health: 80.0, ..roster.heroes[&HeroId::Warrior] };
        roster.heroes.insert(HeroId::Ranger, ranger);
        roster.weapons.insert(WeaponId::Longbow, WeaponSpec { reach: 140.0, speed: 200.0, ..longsword });
        roster.weapons.insert(WeaponId::Spear, WeaponSpec { reach: 40.0, ..longsword });
        assert_eq!(roster.validate(), Ok(()));
        assert_eq!(roster.resolve(HeroId::Ranger, WeaponId::Crossbow), (HeroId::Ranger, WeaponId::Longbow));
        assert_eq!(roster.resolve(HeroId::Warrior, WeaponId::Spear), (HeroId::Warrior, WeaponId::Spear));
        assert_eq!(roster.resolve(HeroId::Ranger, WeaponId::Spear), (HeroId::Ranger, WeaponId::Longbow));
        assert_eq!(roster.specs(HeroId::Ranger, WeaponId::Spear).0.max_health, 80.0);
    }

    fn refused(edit: impl FnOnce(&mut Roster)) -> String {
        let mut roster = Roster::shipped();
        edit(&mut roster);
        let text = ron::ser::to_string(&roster).unwrap();
        Roster::from_ron(&text).expect_err("should be refused").0
    }

    #[test]
    fn malformed_files_are_refused_with_a_clear_error() {
        assert!(Roster::from_ron("not ron at all").is_err());
        let typo = SHIPPED_ROSTER.replacen("max_health", "max_heath", 1);
        assert!(Roster::from_ron(&typo).unwrap_err().0.contains("max_heath"));

        assert_eq!(refused(|r| r.heroes.clear()), "heroes: Warrior must be listed");
        assert_eq!(
            refused(|r| r.weapons.clear()),
            "heroes.Warrior: its starting weapon Longsword is not listed"
        );
        assert_eq!(
            refused(|r| r.heroes.get_mut(&HeroId::Warrior).unwrap().max_health = -1.0),
            "heroes.Warrior: max_health must be above 0, got -1"
        );
        assert!(
            refused(|r| r.weapons.get_mut(&WeaponId::Longsword).unwrap().cooldown = 0.0)
                .starts_with("weapons.Longsword: cooldown")
        );
        assert_eq!(
            refused(|r| r.weapons.get_mut(&WeaponId::Longsword).unwrap().spread = 200.0),
            "weapons.Longsword: spread is half an arc or cone in degrees, at most 180, got 200"
        );
        assert!(
            refused(|r| r.weapons.get_mut(&WeaponId::Spear).unwrap().spread = 0.0)
                .starts_with("weapons.Spear: spread")
        );
        assert!(
            refused(|r| r.weapons.get_mut(&WeaponId::Crossbow).unwrap().burst = -1.0)
                .starts_with("weapons.Crossbow: burst")
        );
        assert!(
            refused(|r| r.weapons.get_mut(&WeaponId::ThrowingKnives).unwrap().shots = 100_000)
                .starts_with("weapons.ThrowingKnives: shots must be at most")
        );
        assert_eq!(
            refused(|r| r.weapons.get_mut(&WeaponId::Longsword).unwrap().shots = 3),
            "weapons.Longsword: shots and fan are for projectile weapons only"
        );
        assert!(
            refused(|r| r.weapons.get_mut(&WeaponId::ThrowingKnives).unwrap().fan = 120.0)
                .starts_with("weapons.ThrowingKnives: fan")
        );
        assert_eq!(
            refused(|r| r.weapons.get_mut(&WeaponId::DragonWhistle).unwrap().dragon_haste = 0.5),
            "weapons.DragonWhistle: a companion weapon needs a dragon_haste between 1 and 5, got 0.5"
        );
        assert!(
            refused(|r| r.weapons.get_mut(&WeaponId::DragonWhistle).unwrap().dragon_haste = 150.0)
                .starts_with("weapons.DragonWhistle: a companion weapon needs a dragon_haste between")
        );
        assert_eq!(
            refused(|r| r.weapons.get_mut(&WeaponId::Longsword).unwrap().dragon_haste = 2.0),
            "weapons.Longsword: dragon_haste is for companion weapons only"
        );
        assert_eq!(
            refused(|r| r.weapons.get_mut(&WeaponId::ChainFlail).unwrap().speed = 0.0),
            "weapons.ChainFlail: an orbit weapon needs a speed above 0, got 0"
        );
        assert!(
            refused(|r| r.weapons.get_mut(&WeaponId::ChainFlail).unwrap().speed = 2_000.0)
                .starts_with("weapons.ChainFlail: an orbit weapon's ball would skip past")
        );
        assert_eq!(
            refused(|r| r.weapons.get_mut(&WeaponId::Longbow).unwrap().speed = 0.0),
            "weapons.Longbow: a projectile weapon needs a speed above 0, got 0"
        );
        assert!(
            refused(|r| r.weapons.get_mut(&WeaponId::Longsword).unwrap().attack.crit_chance = 1.5)
                .starts_with("weapons.Longsword: attack.crit_chance")
        );
        assert!(
            refused(|r| r.weapons.get_mut(&WeaponId::Longsword).unwrap().attack.crit_multiplier = 0.5)
                .starts_with("weapons.Longsword: attack.crit_multiplier")
        );
    }

    /// Cooldown boons speed an orbit's ball up as much as they shorten the
    /// cooldown, but never so far that it skips past what it meets.
    #[test]
    fn cooldown_boons_speed_the_flails_ball_up() {
        let flail = Roster::shipped().weapons[&WeaponId::ChainFlail];
        assert_eq!(flail.orbit_speed(flail.cooldown), flail.speed, "no boon, no change");
        assert!((flail.orbit_speed(flail.cooldown * 0.5) - flail.speed * 2.0).abs() < 1e-3);
        let limit = MAX_ORBIT_STEP * flail.spread / STEP_SECONDS;
        assert_eq!(flail.orbit_speed(0.001), limit);
        assert_eq!(flail.orbit_speed(0.0), flail.speed);
    }

    /// Long Reach widens an area blow as much as it lengthens the reach.
    #[test]
    fn the_area_grows_with_the_reach() {
        let rod = Roster::shipped().weapons[&WeaponId::MeteorRod];
        assert_eq!(rod.area_scale(rod.reach), 1.0);
        assert!((rod.area_scale(rod.reach * 1.2) - 1.2).abs() < 1e-6);
    }

    /// The Rally's numbers are the Wyrmcaller's, and hers alone.
    #[test]
    fn the_rally_is_data_and_only_the_wyrmcallers() {
        let roster = Roster::shipped();
        let rally = roster.rally().expect("the Wyrmcaller rallies");
        assert_eq!(roster.heroes[&HeroId::Wyrmcaller].rally, Some(rally));
        assert!(rally.seconds > 0.0 && rally.haste > 1.0);
        let refused = |change: fn(&mut Roster)| {
            let mut roster = Roster::shipped();
            change(&mut roster);
            roster.validate().unwrap_err().0
        };
        assert_eq!(
            refused(|r| r.heroes.get_mut(&HeroId::Wyrmcaller).unwrap().rally = None),
            "heroes.Wyrmcaller: the Rally needs a rally"
        );
        assert_eq!(
            refused(|r| r.heroes.get_mut(&HeroId::Warrior).unwrap().rally =
                Some(Rally { seconds: 4.0, haste: 2.0 })),
            "heroes.Warrior: rally is for the Rally's hero only"
        );
        assert_eq!(
            refused(|r| r.heroes.get_mut(&HeroId::Wyrmcaller).unwrap().rally =
                Some(Rally { seconds: 4.0, haste: 0.5 })),
            "heroes.Wyrmcaller.rally: haste must be between 1 and 5, got 0.5"
        );
        assert!(
            refused(|r| r.heroes.get_mut(&HeroId::Wyrmcaller).unwrap().rally =
                Some(Rally { seconds: 0.0, haste: 2.0 }))
            .contains("seconds must be above 0")
        );
    }

    /// The signatures' and movement's numbers are data; a file from before
    /// they were (none of the blocks) plays exactly as the shipped one.
    #[test]
    fn signatures_and_movement_are_data_with_the_old_numbers_as_defaults() {
        let roster = Roster::shipped();
        assert_eq!(roster.heroes[&HeroId::Bastion].bulwark, Some(roster.bulwark()));
        assert_eq!(roster.heroes[&HeroId::Emberseer].flame_nova, Some(roster.flame_nova()));
        assert_eq!(roster.heroes[&HeroId::Ranger].volley_roll, Some(roster.volley_roll()));
        // The shipped file and the defaults agree, bit for bit, so dropping
        // a block changes nothing.
        assert_eq!(roster.bulwark(), Bulwark::default());
        assert_eq!(roster.flame_nova(), FlameNova::default());
        assert_eq!(roster.volley_roll(), VolleyRoll::default());
        assert_eq!(roster.movement, Movement::default());
        assert_eq!(Bulwark::default(), Bulwark { seconds: 1.5, ward_margin: 6.0 });
        assert_eq!(FlameNova::default(), FlameNova { radius: 40.0, damage: 0.6, knockback: 280.0 });
        assert_eq!(VolleyRoll::default(), VolleyRoll { arrows: 5, half_fan: 30.0, damage: 0.75 });
        assert_eq!(
            Movement::default(),
            Movement {
                dash_speed_factor: 3.4,
                dash_seconds: 0.18,
                dash_mercy_seconds: 0.3,
                lunge_max_seconds: 0.25,
                lunge_cover_seconds: 0.125,
                knockback_half_life: 0.08,
                body_radius: 5.0,
                corner_assist: 8.0,
            }
        );

        // The shipped file as it was: no signature blocks, no movement.
        let start = SHIPPED_ROSTER.find("    movement: (").expect("a movement block");
        let end = start + SHIPPED_ROSTER[start..].find("\n    ),\n").expect("its end") + "\n    ),\n".len();
        let text: String = [&SHIPPED_ROSTER[..start], &SHIPPED_ROSTER[end..]]
            .concat()
            .lines()
            .filter(|line| !["bulwark:", "flame_nova:", "volley_roll:"].iter().any(|key| line.contains(key)))
            .map(|line| format!("{line}\n"))
            .collect();
        assert!(!["movement", "bulwark", "flame_nova", "volley_roll"].iter().any(|key| text.contains(key)));
        let old = Roster::from_ron(&text).expect("an older file still loads");
        assert_eq!(old.movement, roster.movement);
        assert_eq!(
            (old.bulwark(), old.flame_nova(), old.volley_roll()),
            (roster.bulwark(), roster.flame_nova(), roster.volley_roll())
        );

        // A partial block keeps the shipped numbers it leaves out.
        let partial = SHIPPED_ROSTER.replacen("radius: 40.0, ", "", 1);
        assert_ne!(partial, SHIPPED_ROSTER);
        assert_eq!(Roster::from_ron(&partial).unwrap().flame_nova(), roster.flame_nova());
        // A Bulwark from before its ward margin was data (seconds alone).
        let partial = SHIPPED_ROSTER.replacen(", ward_margin: 6.0", "", 1);
        assert_ne!(partial, SHIPPED_ROSTER);
        assert_eq!(Roster::from_ron(&partial).unwrap().bulwark(), roster.bulwark());
    }

    #[test]
    fn signature_and_movement_numbers_are_checked() {
        let refused = |change: fn(&mut Roster)| {
            let mut roster = Roster::shipped();
            change(&mut roster);
            roster.validate().unwrap_err().0
        };
        assert_eq!(
            refused(|r| r.heroes.get_mut(&HeroId::Warrior).unwrap().bulwark = Some(Bulwark::default())),
            "heroes.Warrior: bulwark is for the Bulwark's hero only"
        );
        assert_eq!(
            refused(|r| r.heroes.get_mut(&HeroId::Ranger).unwrap().flame_nova = Some(FlameNova::default())),
            "heroes.Ranger: flame_nova is for the FlameNova's hero only"
        );
        assert!(
            refused(|r| r.heroes.get_mut(&HeroId::Bastion).unwrap().bulwark =
                Some(Bulwark { seconds: 0.0, ..Bulwark::default() }))
            .contains("heroes.Bastion.bulwark: seconds must be above 0")
        );
        assert!(
            refused(|r| r.heroes.get_mut(&HeroId::Emberseer).unwrap().flame_nova =
                Some(FlameNova { radius: -1.0, ..FlameNova::default() }))
            .contains("heroes.Emberseer.flame_nova: radius")
        );
        assert_eq!(
            refused(|r| r.heroes.get_mut(&HeroId::Ranger).unwrap().volley_roll =
                Some(VolleyRoll { arrows: 0, ..VolleyRoll::default() })),
            "heroes.Ranger.volley_roll: arrows must be between 1 and 16, got 0"
        );
        assert!(
            refused(|r| r.heroes.get_mut(&HeroId::Ranger).unwrap().volley_roll =
                Some(VolleyRoll { half_fan: 200.0, ..VolleyRoll::default() }))
            .starts_with("heroes.Ranger.volley_roll: half_fan")
        );
        assert_eq!(
            refused(|r| r.movement.knockback_half_life = 0.0),
            "movement: knockback_half_life must be above 0, got 0"
        );
        assert!(refused(|r| r.movement.dash_seconds = f32::NAN).starts_with("movement: dash_seconds"));
    }

    /// The weapon patterns' numbers are data; a file from before they were
    /// (no `patterns` block) plays exactly as the shipped one.
    #[test]
    fn weapon_patterns_are_data_with_the_old_numbers_as_defaults() {
        let roster = Roster::shipped();
        // The shipped file and the defaults agree, bit for bit, so dropping
        // the block changes nothing.
        assert_eq!(roster.patterns, Patterns::default());
        assert_eq!(
            Patterns::default(),
            Patterns {
                arc: ArcPattern { point_blank: 10.0, span: 1.6, offset: 0.6 },
                slam: Slam { reach: 1.3, damage: 1.25, knockback: 1.5 },
                shot: ShotPattern { offset: 6.0, homing_seek: 80.0, homing_turn: 4.0 },
                ground: GroundPattern { meteor_seconds: 0.6, hammer_seconds: 0.3 },
                dash_cut: DashCut { landing_margin: 5.0 },
                crescent_wave: CrescentWave {
                    damage: 0.7,
                    speed: 175.0,
                    radius: 7.0,
                    lifetime: 0.75,
                    pierce: 4
                },
                combo: Combo { every: 3, damage: 1.6, knockback: 1.5, reach: 1.2, break_seconds: 0.5 },
            }
        );

        // The shipped file as it was: no patterns block.
        let start = SHIPPED_ROSTER.find("    patterns: (").expect("a patterns block");
        let end = start + SHIPPED_ROSTER[start..].find("\n    ),\n").expect("its end") + "\n    ),\n".len();
        let text = [&SHIPPED_ROSTER[..start], &SHIPPED_ROSTER[end..]].concat();
        assert!(
            !["point_blank", "homing_seek", "landing_margin", "crescent_wave", "break_seconds"]
                .iter()
                .any(|key| text.contains(key))
        );
        let old = Roster::from_ron(&text).expect("an older file still loads");
        assert_eq!(old.patterns, roster.patterns);
        assert_eq!(old, roster);

        // A partial block keeps the shipped numbers it leaves out.
        let partial = SHIPPED_ROSTER.replacen("point_blank: 10.0, ", "", 1).replacen("pierce: 4", "", 1);
        assert_ne!(partial, SHIPPED_ROSTER);
        assert_eq!(Roster::from_ron(&partial).unwrap().patterns, roster.patterns);
        // A block of its own may be left out too.
        let partial = SHIPPED_ROSTER.replacen("dash_cut: (landing_margin: 5.0),", "", 1);
        assert_ne!(partial, SHIPPED_ROSTER);
        assert_eq!(Roster::from_ron(&partial).unwrap().patterns, roster.patterns);
    }

    #[test]
    fn weapon_pattern_numbers_are_checked() {
        let refused = |change: fn(&mut Roster)| {
            let mut roster = Roster::shipped();
            change(&mut roster);
            roster.validate().unwrap_err().0
        };
        assert_eq!(refused(|r| r.patterns.slam.reach = 0.0), "patterns.slam: reach must be above 0, got 0");
        assert_eq!(
            refused(|r| r.patterns.arc.point_blank = -1.0),
            "patterns.arc: point_blank must be 0 or more, got -1"
        );
        assert!(
            refused(|r| r.patterns.shot.homing_turn = f32::NAN).starts_with("patterns.shot: homing_turn")
        );
        assert_eq!(
            refused(|r| r.patterns.ground.hammer_seconds = 0.0),
            "patterns.ground: hammer_seconds must be above 0, got 0"
        );
        assert!(
            refused(|r| r.patterns.dash_cut.landing_margin = f32::INFINITY)
                .starts_with("patterns.dash_cut: landing_margin")
        );
        assert_eq!(
            refused(|r| r.patterns.crescent_wave.lifetime = 0.0),
            "patterns.crescent_wave: lifetime must be above 0, got 0"
        );
        assert_eq!(
            refused(|r| r.patterns.combo.damage = 0.0),
            "patterns.combo: damage must be above 0, got 0"
        );
        assert!(
            refused(|r| r.patterns.combo.break_seconds = f32::NAN)
                .starts_with("patterns.combo: break_seconds")
        );
        // Unknown fields are refused, as everywhere else.
        let typo = SHIPPED_ROSTER.replacen("landing_margin:", "landing_margn:", 1);
        assert!(Roster::from_ron(&typo).is_err());
    }
}
