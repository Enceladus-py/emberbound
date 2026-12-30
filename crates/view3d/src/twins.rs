//! 3D twins: every sprite of the world drawn as a voxel model.
//!
//! The gameplay and animation code knows nothing of 3D. It keeps spawning,
//! moving, turning, flipping, tinting and animating ordinary 2D sprites.
//! Each frame, every world sprite whose image is one of the game's sprite
//! sheets gets a twin in the 3D scene that copies it: the same frame of the
//! same animation as a voxel model ([`crate::voxel`]), at the same place on
//! the screen, turned, flipped, sized and tinted the same, and shown only
//! while the sprite is. The 2D sprite itself is left as it is, components
//! and all, and only kept out of the 2D camera's view.
//!
//! What a sprite becomes depends on what it is ([`Class`]):
//!
//! - heroes, monsters, bosses, dragons and pickups stand up as lit voxel
//!   models that cast shadows, keeping their dark rim so they read against
//!   any ground;
//! - shots fly standing up, facing the camera at their art's own size,
//!   keeping their dark edge, each in a glow with a short trail: warm gold
//!   round the hero's, a pulsing magenta round the horde's, so on a phone
//!   both read at a glance and never mix up (#350);
//! - sweeps of a blade or a flame lie flat at waist height, and marks on
//!   the ground (a slam, a burning patch, an aiming mark) lie on it,
//!   glowing, while puddles of venom, moss and ice lie on it lit like the
//!   ground, so a puddle under the hero never blows out to white;
//! - sparks, puffs and glows float facing the camera and glow;
//! - the flat game's blob shadows are not drawn: the sun casts real ones.
//!
//! Meshes are built once for each frame (and mirror image) and shared, and
//! so are materials, so a horde of the same monster draws in a few
//! batches.

use std::any::TypeId;
use std::collections::HashMap;

use bevy::camera::visibility::{NoFrustumCulling, VisibleEntities};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::math::{Affine3A, Vec3A};
use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::{
    Companion, GameState, MainCamera, Player, Riding, ShotSide, SpriteId, SpriteLibrary, Stone, Team,
    ViewAngle, WORLD_SCREENS,
};

use crate::life::Gait;
use crate::voxel::{self, Puff};
use crate::{COS_PITCH, Detail, SIN_PITCH};

/// How high shots fly, in world units: high enough that a shot standing
/// up at its drawn size clears the ground, its shadow falling under it.
const SHOT_HEIGHT: f32 = 12.0;
/// How many times their art's size shots are drawn: at their own size, as
/// twice was far too big; the coloured glow is what makes them read (#350).
const SHOT_SCALE: f32 = 1.0;
/// How many times its art's size the glow round a shot is drawn: a little
/// wider than the shot, with a short trail.
const GLOW_SCALE: f32 = 0.75;
/// How far behind a shot the middle of its glow is, in the glow's own
/// pixels: its bright head sits on the shot, its trail behind.
const GLOW_BEHIND: f32 = 5.0;
/// How much further from the camera a shot's glow is than the shot, so the
/// shot is always seen in front of it.
const GLOW_DEPTH: f32 = 3.0;
/// The glow round the hero's shots: a warm gold.
const HERO_GLOW: Color = Color::srgb(1.0, 0.78, 0.32);
/// The glow round the horde's shots: a hot magenta, unlike any realm's
/// light and any of the hero's colours.
const HORDE_GLOW: Color = Color::srgb(1.0, 0.18, 0.62);
/// How often a second the glow round the horde's shots swells, and by how
/// much of its size, so they catch the eye.
const PULSE_HZ: f32 = 3.0;
const PULSE: f32 = 0.12;
/// How high sweeps of a blade or a flame are drawn.
const SWEEP_HEIGHT: f32 = 5.0;
/// Marks on the ground lie just above it, so they never flicker with it.
const MARK_HEIGHT: f32 = 0.3;
/// A ring to stand in lies over most of the grass.
const RING_HEIGHT: f32 = 4.0;

/// The camp's props and people (#424). They stand still: its people move in
/// their own art.
const CAMP_THINGS: [SpriteId; 36] = [
    SpriteId::SmithIdle,
    SpriteId::SmithTalk,
    SpriteId::QuartermasterIdle,
    SpriteId::QuartermasterTalk,
    SpriteId::AlchemistIdle,
    SpriteId::AlchemistTalk,
    SpriteId::TailorIdle,
    SpriteId::TailorTalk,
    SpriteId::ChroniclerIdle,
    SpriteId::ChroniclerTalk,
    SpriteId::StorytellerIdle,
    SpriteId::StorytellerTalk,
    SpriteId::KeeperIdle,
    SpriteId::KeeperTalk,
    SpriteId::CampFire,
    SpriteId::CampAnvil,
    SpriteId::CampRack,
    SpriteId::CampCauldron,
    SpriteId::CampVats,
    SpriteId::CampLectern,
    SpriteId::CampRoost,
    SpriteId::CampGate,
    SpriteId::CampBoard,
    SpriteId::CampStairs,
    SpriteId::CampYurt,
    SpriteId::CampSign,
    SpriteId::CampStall,
    SpriteId::CampHay,
    SpriteId::Balbal,
    SpriteId::CampBottles,
    SpriteId::CampTorch,
    SpriteId::CampTorchLit,
    SpriteId::StatuePlinth,
    SpriteId::StatueCloth,
    SpriteId::HallWall,
    SpriteId::HallGate,
];
/// What stands as flat as it is drawn: walls, not bodies to round out.
const WALLS: [SpriteId; 2] = [SpriteId::HallWall, SpriteId::HallGate];
/// How deep the dragon breathes in the quiet of the camp, as a share
/// of a run's breath.
const CAMP_BREATH: f32 = 0.4;

/// What a sprite becomes in 3D.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Class {
    /// Not drawn in 3D: left to the 2D camera (the interface).
    Flat,
    /// Not drawn at all: the flat game's blob shadows.
    Hidden,
    /// Stands up, lit, casting a shadow: heroes, monsters, bosses, dragons,
    /// pickups.
    Body,
    /// Flies above the ground standing up, facing the camera, lit and
    /// keeping its dark edge: stones, arrows, knives.
    Shot,
    /// Flies above the ground standing up, facing the camera, bright
    /// whatever the light and keeping its dark edge: fire and magic.
    Glowing,
    /// Lies flat at waist height, glowing: a blade's or a flame's sweep.
    Sweep,
    /// Lies on the ground, glowing: slams, aim marks.
    Mark,
    /// Lies on the ground, bright but solid: where a boss is about to
    /// charge, the hero's own meteors. A glow only adds light, so on snow or sand its red would wash
    /// out to near white (#521); this keeps its colour on any ground.
    Warning,
    /// Lies over the grass, bright but solid: the ring that shows where to
    /// stand must not vanish in tall grass (#659).
    Ring,
    /// Lies on the ground, lit like the ground and not glowing: puddles of
    /// venom, moss and ice. They stay a while and can sit under the hero,
    /// so they keep the scene's light instead of adding to it.
    Stain,
    /// Floats facing the camera, glowing: sparks, puffs, notes.
    Mote,
    /// Stands on the ground facing the camera, bright but solid: flames
    /// (#552). Lying down they looked like a picture on the floor.
    Flame,
}

impl Class {
    /// What `id` becomes.
    pub(crate) fn of(id: SpriteId) -> Self {
        use SpriteId::*;
        if format!("{id:?}").starts_with("Hero") {
            return Self::Body;
        }
        match id {
            CompanionHatchling | CompanionFledgling | CompanionDrake | RimeHatchling | RimeFledgling
            | RimeDrake | VoltaHatchling | VoltaFledgling | VoltaDrake | MossbackHatchling
            | MossbackFledgling | MossbackDrake | UmbraHatchling | UmbraFledgling | UmbraDrake
            | AurelionHatchling | AurelionFledgling | AurelionDrake | Slime | Bat | Goblin | Wyrmling
            | FrostSlime | IceBat | Yeti | SnowWolf | Scarab | MummyArcher | DuneScorpion | SandWurm
            | SandMound | BogToad | Leech | DrownedKnight | Wisp | WispFaded | MagmaSlime | Imp
            | ImpFaded | ObsidianGolem | AshWraith | Boar | Drummer | IceThrower | FrostSprite | Vulture
            | BurstBeetle | Mosquito | Crocodile | EmberHound | CinderBomb | DragonMoss | DragonFrost
            | DragonAshen | YetiChieftain | FrostShaman | DragonFrostTrue | DrownedCaptain | BogWitch
            | LeechMother | Hydra | HydraHead | HydraStump | ScorpionQueen | TombGuardian | SandSerpent
            | IcePillar | ObsidianColossus | ImpLord | WraithQueen | DragonAshenTrue | GoblinKing
            | IceSentinel | DuneBreaker | ReedWatcher | CinderCaller | EmberOrb | Heart | BossChest
            | LoreScroll | GoblinMerchant | GoblinMerchantIdle | GoblinMerchantRefuse | Relic | Hearth
            | EmberCoal | BeaconCold | BeaconLit | ShrineStone | WarBanner | TamgaStone | MirrorShard
            | EagleCage | SealedHoard | MarshLight | Lair | Morsel | WishingTree | WishRibbon | Balbal
            | Horse | GearIcons | SmithIdle | SmithTalk | QuartermasterIdle | QuartermasterTalk
            | AlchemistIdle | AlchemistTalk | TailorIdle | TailorTalk | ChroniclerIdle | ChroniclerTalk
            | StorytellerIdle | StorytellerTalk | KeeperIdle | KeeperTalk | CampFire | CampAnvil
            | CampRack | CampCauldron | CampVats | CampLectern | CampRoost | CampGate | CampBoard
            | CampStairs | CampYurt | CampBottles | CampTorch | CampTorchLit | CampSign | CampStall
            | CampHay | StatuePlinth | StatueCloth | HallWall | HallGate => Self::Body,
            SlingStone | Arrow | Bolt | Glaive | Knife | FlailBall | ChainLink | IceShard | FrostShard
            | MireDrop | SandSpit => Self::Shot,
            Firebolt | VenomSpit | AshFlame | FireOrb | Spore | CurseBolt => Self::Glowing,
            SlashArc | ComboArc | ThrustStreak | FlameCone | ShieldBash | SlashWave | HalberdSpin
            | BulwarkWard | Lightning | SunBeam | TombBeam | AshGale | ChainArc => Self::Sweep,
            GroundSlam | FlameNova | HammerQuake | MeteorMark | HydraScar | AimMark | AimPointer
            | LavaCrack | ImpPortal | LavaFlood | SafeRing | FrostRing => Self::Mark,
            ChargeLane | OwnMark | Hoofprint => Self::Warning,
            WishRing => Self::Ring,
            FirePatch => Self::Flame,
            MossPatch | IcePatch | PoisonPuddle => Self::Stain,
            Spark | Puff | WhistleNote | Glow | ComboBurst | SkyBolt | CampPortal => Self::Mote,
            Shadow => Self::Hidden,
            _ => Self::Flat,
        }
    }

    /// Whether a body of `id` is alive, and so hops, leans and breathes: a
    /// tent, a stone or an item on the ground stands still.
    fn lives(id: SpriteId) -> bool {
        use SpriteId::*;
        !matches!(
            id,
            EmberOrb
                | Heart
                | BossChest
                | LoreScroll
                | Relic
                | Hearth
                | EmberCoal
                | BeaconCold
                | BeaconLit
                | ShrineStone
                | WarBanner
                | TamgaStone
                | MirrorShard
                | EagleCage
                | SealedHoard
                | MarshLight
                | Lair
                | Morsel
                | WishingTree
                | WishRibbon
                | Balbal
                | GearIcons
                | IcePillar
                | SandMound
                | HydraStump
        ) && !(CAMP_THINGS.contains(&id))
    }

    /// Whether its twin casts a shadow.
    fn casts_shadow(self) -> bool {
        matches!(self, Self::Body | Self::Shot)
    }

    /// Whether its twin is lit by the sun, and so takes shadows too.
    fn lit(self) -> bool {
        matches!(self, Self::Body | Self::Shot | Self::Stain)
    }

    /// How its twin's material shows it.
    fn finish(self) -> Finish {
        match self {
            Self::Body | Self::Shot | Self::Stain => Finish::Lit,
            Self::Glowing | Self::Warning | Self::Ring | Self::Flame => Finish::Bright,
            _ => Finish::Glow,
        }
    }

    /// Whether it is a shot in flight, drawn standing up in a glow.
    fn flies(self) -> bool {
        matches!(self, Self::Shot | Self::Glowing)
    }

    /// Whether its twin keeps the art's dark outline: heroes and creatures,
    /// so they read against any ground at a glance (#338), and shots, so
    /// they read against their own glow (#350).
    fn keeps_outline(self) -> bool {
        matches!(self, Self::Body | Self::Shot | Self::Glowing)
    }

    /// How its pixels are puffed into voxels.
    fn puff(self, size: UVec2) -> Puff {
        match self {
            Self::Body => Puff::for_size(size.x, size.y),
            _ => Puff::FLAT,
        }
    }
}

/// Every image of the game's sprite sheets, and the sprite it holds.
#[derive(Resource, Debug, Default)]
pub(crate) struct Sheets(HashMap<AssetId<Image>, SpriteId>);

/// A voxel model of one frame of one sprite, mirrored or not, as drawn at
/// one revision ([`SpriteLibrary::revision`]: a hero redrawn in a new dye
/// is built again), and whether it is carved in [`Stone`].
type ModelKey = (SpriteId, u32, usize, bool, bool);

/// How a material shows a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Finish {
    /// Lit by the sun and the sky.
    Lit,
    /// Unlit and added onto what is behind it: a glow.
    Glow,
    /// Unlit but solid: bright whatever the light, its dark edge kept.
    Bright,
    /// Lit and see-through: a body fading out or in.
    Faint,
}

/// The model of one frame.
#[derive(Debug, Clone)]
struct Model {
    mesh: Handle<Mesh>,
    /// Whether its art is faint all through ([`voxel::is_faint`]), so it
    /// is drawn see-through.
    faint: bool,
}

impl Model {
    /// How a model of `class` shows.
    fn finish(&self, class: Class) -> Finish {
        match class.finish() {
            Finish::Glow => Finish::Glow,
            _ if self.faint => Finish::Faint,
            solid => solid,
        }
    }
}

/// A material: its tint as sRGB bytes, how it shows, and how much more
/// light it takes, in hundredths ([`BodyLight`]).
type MaterialKey = ([u8; 4], Finish, u16);

/// How much more light the bodies on the field (heroes, monsters, bosses,
/// dragons, pickups) take than the ground, so they stand out where the
/// ground is dark (#283). Set for each run from the realm's light.
#[derive(Resource, Debug, Clone, Copy)]
pub(crate) struct BodyLight(pub f32);

impl Default for BodyLight {
    fn default() -> Self {
        Self(1.0)
    }
}

/// How often (seconds) the library is tidied, how long unseen a model goes,
/// and from which width (pixels) on: every turning boss's, wider than the
/// heroes and the dragon friends.
const TIDY_EVERY: f32 = 5.0;
const UNSEEN: f32 = 20.0;
const BIG: f32 = 32.0;

/// The models and materials built so far, kept for the whole session: a
/// frame looks the same in every run. All but the bosses drawn from every
/// side, whose sheets are tens of megabytes as models: theirs go once they
/// haven't been seen for a while ([`Library::tidy`]).
#[derive(Resource, Default)]
pub(crate) struct Library {
    /// `None` for a frame with nothing in it. With when it was last asked for.
    models: HashMap<ModelKey, (Option<Model>, f32)>,
    /// Seconds the app has run, and when the models were last tidied.
    clock: f32,
    tidied: f32,
    materials: HashMap<MaterialKey, Handle<StandardMaterial>>,
}

impl Library {
    fn model(
        &mut self,
        key: ModelKey,
        class: Class,
        sprites: &SpriteLibrary,
        meshes: &mut Assets<Mesh>,
    ) -> Option<Model> {
        let clock = self.clock;
        let kept = self.models.entry(key).or_insert_with(|| {
            let (id, _, frame, flip, stone) = key;
            let size = sprites.size(id).as_uvec2();
            // Bodies and shots keep their dark rim; everything else is
            // shaped by the light alone. Gear is drawn with a rim for the
            // interface, and loses it lying in the world (#434).
            let pixels = if class.keeps_outline() && id != SpriteId::GearIcons {
                sprites.pixels(id, frame).to_vec()
            } else {
                voxel::peel_outline(sprites.pixels(id, frame), size.x, size.y)
            };
            // See-through, a puffed body would show its own far steps.
            let faint = voxel::is_faint(&pixels);
            let puff = if faint || WALLS.contains(&id) { Puff::FLAT } else { class.puff(size) };
            let pixels = if stone { carved(&pixels) } else { pixels };
            let model = voxel::model(&pixels, size.x, size.y, flip, puff);
            ((!model.is_empty()).then(|| Model { mesh: meshes.add(model.mesh()), faint }), clock)
        });
        kept.1 = clock;
        kept.0.clone()
    }

    /// Lets go of the models of big creatures drawn from every side that
    /// nobody has seen for [`UNSEEN`] seconds. A twin still wearing one
    /// keeps its mesh alive by its own handle.
    fn tidy(&mut self, clock: f32, sprites: &SpriteLibrary) {
        self.clock = clock;
        if clock - self.tidied < TIDY_EVERY {
            return;
        }
        self.tidied = clock;
        self.models.retain(|(id, ..), (_, seen)| {
            let big = sprites.facings(*id) > 1 && sprites.size(*id).x >= BIG;
            !big || clock - *seen < UNSEEN
        });
    }

    fn material(
        &mut self,
        tint: Color,
        finish: Finish,
        light: f32,
        materials: &mut Assets<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        let lit = matches!(finish, Finish::Lit | Finish::Faint);
        let light = if lit { light } else { 1.0 };
        let tint = coarse_fade(tint);
        let key = (tint.to_srgba().to_u8_array(), finish, (light * 100.0).round() as u16);
        self.materials
            .entry(key)
            .or_insert_with(|| {
                let alpha = key.0[3];
                materials.add(StandardMaterial {
                    // The models carry their colours in their vertices; the
                    // material only tints them (a hit flash, a chill).
                    // Brighter than white takes more light than the ground.
                    base_color: if key.2 == 100 { tint } else { brighter(tint, light) },
                    unlit: !lit,
                    perceptual_roughness: 0.9,
                    reflectance: 0.15,
                    alpha_mode: match (finish, alpha) {
                        (Finish::Glow, _) => AlphaMode::Add,
                        (Finish::Faint, _) => AlphaMode::Blend,
                        (_, 255) => AlphaMode::Opaque,
                        (_, _) => AlphaMode::Blend,
                    },
                    ..default()
                })
            })
            .clone()
    }
}

/// `tint` with its alpha in steps of 1/32. Materials are kept for the whole
/// session, so a fade must not leave a new one behind for each of its frames.
/// What is see-through stays so: only a full alpha is opaque.
fn coarse_fade(tint: Color) -> Color {
    let alpha = tint.alpha();
    if alpha >= 1.0 { tint } else { tint.with_alpha((alpha * 32.0).round().min(31.0) / 32.0) }
}

/// `tint` taking `light` times the light, its alpha kept.
fn brighter(tint: Color, light: f32) -> Color {
    let linear = tint.to_linear();
    Color::LinearRgba(LinearRgba::new(
        linear.red * light,
        linear.green * light,
        linear.blue * light,
        linear.alpha,
    ))
}

/// `pixels` in grey stone, a little of the light kept from each colour. What
/// is seen through in life is as solid as the rest.
fn carved(pixels: &[u8]) -> Vec<u8> {
    let stone = |&[r, g, b, a]: &[u8; 4]| {
        let light = (u32::from(r) * 30 + u32::from(g) * 59 + u32::from(b) * 11) / 100;
        let shade = (62 + light * 150 / 255) as u8;
        [shade, shade, shade.saturating_add(12), if a < 48 { 0 } else { 255 }]
    };
    pixels.as_chunks::<4>().0.iter().flat_map(stone).collect()
}

/// A 3D twin of the sprite `source`.
#[derive(Component, Debug)]
pub(crate) struct Twin;

/// The twin of each sprite drawn in 3D, and what it showed last.
#[derive(Resource, Debug, Default)]
pub(crate) struct Twins {
    of: HashMap<Entity, Shown>,
    /// The sprites twinned (or hidden) this frame, sorted, kept out of the
    /// 2D camera's view.
    hidden: Vec<Entity>,
}

impl Twins {
    /// The twin of `sprite`, if it has one.
    pub(crate) fn of(&self, sprite: Entity) -> Option<Entity> {
        self.of.get(&sprite).map(|shown| shown.twin)
    }
}

/// The glow drawn round each shot in flight ([`Class::flies`]), by its
/// sprite, and the frame it was last kept on.
#[derive(Resource, Debug, Default)]
pub(crate) struct Glows(HashMap<Entity, (Entity, u32)>);

/// The glow round a shot in flight.
#[derive(Component, Debug)]
pub(crate) struct ShotGlowTwin;

#[derive(Debug)]
struct Shown {
    twin: Entity,
    class: Class,
    /// The frame this twin was last kept on.
    seen: u32,
    /// How a body moves, for its hop, lean and breath.
    gait: Gait,
}

/// Builds the map from images to sprites, once the sprites are loaded.
fn index_sheets(sprites: Option<Res<SpriteLibrary>>, mut sheets: ResMut<Sheets>) {
    let Some(sprites) = sprites else { return };
    if !sheets.0.is_empty() {
        return;
    }
    for id in SpriteId::ALL {
        let image = sprites.image(id).id();
        // A library with nothing uploaded (no renderer) has no images to tell apart.
        if image != AssetId::default() {
            sheets.0.insert(image, id);
        }
    }
}

/// Where a model point lands in 3D, as a transform from model space.
///
/// `world` is the sprite's transform in the 2D world, `anchor` and `size`
/// its anchor and size, `flip_y` whether it is drawn upside down. The model
/// stands on `y = 0`, centred on `x = 0` and `z = 0`, already mirrored when
/// the sprite is flipped left to right on its own (see [`Library::model`]).
pub(crate) fn placement(
    class: Class,
    world: &GlobalTransform,
    anchor: Vec2,
    size: Vec2,
    flip_y: bool,
) -> Affine3A {
    let affine = world.affine();
    let (along_x, along_y) = (affine.matrix3.x_axis.truncate(), affine.matrix3.y_axis.truncate());
    let origin = affine.translation.truncate();
    // A mirror both ways is a half turn: the model is mirrored left to
    // right too, and both of its axes turned.
    let turn = if flip_y { -1.0 } else { 1.0 };
    let (along_x, along_y) = (along_x * turn, along_y * turn);
    // Where the model's origin (the middle of its bottom edge) is from the
    // sprite's middle, in the sprite's own space, then in the 2D world.
    let base = Vec2::new(-anchor.x * size.x, if flip_y { size.y } else { 0.0 } - (anchor.y + 0.5) * size.y);
    let offset = affine.matrix3.x_axis.truncate() * base.x + affine.matrix3.y_axis.truncate() * base.y;
    let depth = (along_x.length() + along_y.length()) * 0.5;
    match class {
        Class::Shot | Class::Glowing => {
            standing(&Flight::of(world, anchor, size, flip_y), size.y, SHOT_SCALE, 0.0, 0.0)
        }
        Class::Body | Class::Mote | Class::Flame => {
            // Standing things face the screen however the ground is turned
            // (#339): their own axes and the step down to their feet are
            // the screen's, from where their middle shows.
            // A sprite drawn above its own middle (a flyer) hovers: its
            // body stands on the ground under it, its model lifted.
            let hover =
                if anchor.y < 0.0 && anchor.y != -0.5 { -anchor.y * size.y * along_y.length() } else { 0.0 };
            let upright = |v: Vec2| Vec3::new(v.x, v.y / COS_PITCH, 0.0);
            let feet = crate::to_3d(origin, hover / COS_PITCH) + crate::on_screen(offset - Vec2::Y * hover);
            Affine3A::from_cols(
                upright(along_x).into(),
                upright(along_y).into(),
                (Vec3::Z * depth).into(),
                feet.into(),
            )
        }
        _ => {
            let height = match class {
                Class::Sweep => SWEEP_HEIGHT,
                Class::Ring => RING_HEIGHT,
                _ => MARK_HEIGHT,
            };
            // Lying things lie on the 2D world's ground, turned as it is.
            // Raised `height`, it shows `height cos PITCH` higher: laid that
            // much lower on the screen, it shows where the sprite is.
            let at = crate::to_3d(origin + offset, height) + crate::on_screen(-Vec2::Y * height * COS_PITCH);
            Affine3A::from_cols(
                crate::ground_direction(along_x).into(),
                crate::ground_direction(along_y).into(),
                (Vec3::Y * depth).into(),
                at.into(),
            )
        }
    }
}

/// `place` with its model leaning along the camera's line of sight, so that
/// how deep a pixel is no longer moves it on the screen: every row of the art
/// shows on a row of the picture. Upright, a hero's thicker middle shows up to
/// two rows below its edges, and by a fraction of one, so rows double and
/// vanish from frame to frame (an eye two pixels tall, the other one).
fn face_on(mut place: Affine3A) -> Affine3A {
    let depth = place.matrix3.z_axis;
    place.matrix3.z_axis.y += depth.z * SIN_PITCH / COS_PITCH;
    place
}

/// Stretches a model, one unit a pixel of its `art`, to the `size` its sprite
/// is drawn in: a struck body squashes, wider (and deeper) and shorter.
fn drawn_as(size: Vec2, art: Vec2) -> Affine3A {
    let by = size / art;
    Affine3A::from_scale(Vec3::new(by.x, by.y, by.x))
}

/// A shot in flight as the screen shows it.
#[derive(Debug, Clone, Copy)]
struct Flight {
    /// Where its sprite's middle is in the 2D world.
    middle: Vec2,
    /// The way it heads on the screen (its art's right), a unit vector.
    heading: Vec2,
    /// How long one pixel of its art is in the 2D world, across its art
    /// and up it.
    pixel: Vec2,
    /// 1, or -1 when its art is mirrored by its transform.
    hand: f32,
}

impl Flight {
    /// The flight of a sprite of `size` at `world`, by `anchor`, drawn
    /// upside down when `flip_y`.
    fn of(world: &GlobalTransform, anchor: Vec2, size: Vec2, flip_y: bool) -> Self {
        let affine = world.affine();
        let (along_x, along_y) = (affine.matrix3.x_axis.truncate(), affine.matrix3.y_axis.truncate());
        let middle =
            affine.translation.truncate() - along_x * anchor.x * size.x - along_y * anchor.y * size.y;
        // Upside down is a half turn (see `placement`).
        let turn = if flip_y { -1.0 } else { 1.0 };
        Self {
            middle,
            heading: ViewAngle::get().to_screen(along_x * turn).normalize_or(Vec2::X),
            pixel: Vec2::new(along_x.length(), along_y.length()),
            hand: if along_x.perp_dot(along_y) < 0.0 { -1.0 } else { 1.0 },
        }
    }
}

/// Where a model of art `height` pixels tall lands standing up at
/// `flight`'s place: facing the screen, `scale` times its art's size,
/// turned to show the shot's heading, its middle `back` of its own pixels
/// behind the shot along the heading and `deeper` world units further from
/// the camera, [`SHOT_HEIGHT`] above the ground. However high, it shows
/// where the flat sprite would.
fn standing(flight: &Flight, height: f32, scale: f32, back: f32, deeper: f32) -> Affine3A {
    // A step on the screen as a step up the standing model, as it shows.
    let upright = |v: Vec2| Vec3::new(v.x, v.y / COS_PITCH, 0.0);
    let x = upright(flight.heading * flight.pixel.x * scale);
    let y = upright(flight.heading.perp() * flight.pixel.y * scale * flight.hand);
    let z = Vec3::Z * (flight.pixel.x + flight.pixel.y) * 0.5 * scale;
    // Further along the camera's line of sight shows at the same place.
    let away = crate::facing_camera() * Vec3::NEG_Z;
    let middle = crate::to_3d(flight.middle, SHOT_HEIGHT)
        + crate::on_screen(-Vec2::Y * SHOT_HEIGHT * COS_PITCH)
        + away * deeper
        - x * back;
    Affine3A::from_cols(x.into(), y.into(), z.into(), (middle - y * height * 0.5).into())
}

/// The colour of the glow round a shot of `side`, at `seconds` into the
/// session, and how many times its size it is drawn: the horde's pulses.
fn glow_of(side: Team, seconds: f32) -> (Color, f32) {
    match side {
        Team::Hero => (HERO_GLOW, GLOW_SCALE),
        Team::Horde => {
            let swell = (seconds * PULSE_HZ * std::f32::consts::TAU).sin() * PULSE;
            (HORDE_GLOW, GLOW_SCALE * (1.0 + swell))
        }
    }
}

/// Gives every world sprite a twin, keeps it on the sprite's frame and
/// place, and drops twins whose sprite is gone.
pub(crate) fn mirror(
    mut commands: Commands,
    sheets: Res<Sheets>,
    sprites: Res<SpriteLibrary>,
    mut library: ResMut<Library>,
    // One: a system takes 16 parameters at most.
    (body_light, detail): (Res<BodyLight>, Res<Detail>),
    time: Res<Time>,
    screen: Res<State<GameState>>,
    hero: Query<(&Transform, Has<Riding>), With<Player>>,
    mut twins: ResMut<Twins>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut frame: Local<u32>,
    mut glows: ResMut<Glows>,
    sources: Query<
        (
            Entity,
            &Sprite,
            &Anchor,
            &GlobalTransform,
            &InheritedVisibility,
            Option<&ShotSide>,
            Has<Stone>,
            Has<Companion>,
        ),
        (Without<Twin>, Without<ShotGlowTwin>),
    >,
    mut shown: Query<
        (&mut Mesh3d, &mut MeshMaterial3d<StandardMaterial>, &mut GlobalTransform, &mut InheritedVisibility),
        (With<Twin>, Without<ShotGlowTwin>),
    >,
    mut glowing: Query<
        (&mut MeshMaterial3d<StandardMaterial>, &mut GlobalTransform, &mut InheritedVisibility),
        (With<ShotGlowTwin>, Without<Twin>),
    >,
) {
    *frame = frame.wrapping_add(1);
    let now = *frame;
    library.tidy(time.elapsed_secs(), &sprites);
    let breath = if *screen.get() == GameState::Hearth { CAMP_BREATH } else { 1.0 };
    let hero = hero.iter().next().map(|(hero, riding)| (hero.translation.truncate(), riding));
    let twins = &mut *twins;
    twins.hidden.clear();
    // The glows to keep this frame: by shot, where, in what, and whether shown.
    let mut keep_glows: Vec<(Entity, GlobalTransform, Handle<StandardMaterial>, InheritedVisibility)> =
        Vec::new();
    for (entity, sprite, anchor, world, visible, side, stone, companion) in &sources {
        let Some(&id) = sheets.0.get(&sprite.image.id()) else { continue };
        let class = Class::of(id);
        match class {
            Class::Flat => continue,
            Class::Hidden => {
                twins.hidden.push(entity);
                continue;
            }
            _ => {}
        }
        twins.hidden.push(entity);
        let index = sprite.texture_atlas.as_ref().map_or(0, |atlas| atlas.index);
        let index = index % sprites.frames(id).max(1);
        let Some(model) = library.model(
            (id, sprites.revision(id), index, sprite.flip_x ^ sprite.flip_y, stone),
            class,
            &sprites,
            &mut meshes,
        ) else {
            continue;
        };
        // Bodies and shots take more light than the ground, so they stand
        // out where it is dark.
        let light = if matches!(class, Class::Body | Class::Shot) { body_light.0 } else { 1.0 };
        let material = library.material(sprite.color, model.finish(class), light, &mut materials);
        let mesh = model.mesh;
        let size = sprite.custom_size.unwrap_or_else(|| sprites.size(id));
        let place = placement(class, world, anchor.0, size, sprite.flip_y);
        let gait = twins.of.get_mut(&entity).map(|shown| &mut shown.gait);
        let (place, gait) = match (class, gait) {
            (Class::Body, Some(gait)) if Class::lives(id) && !stone => {
                // On the screen, so a body leans the way it is seen to go.
                let on_screen = emberbound_core::ViewAngle::get().to_screen(world.translation().truncate());
                let motion = gait.step(on_screen, time.delta_secs(), breath);
                // A hero's art breathes and walks by itself, on whole pixels:
                // moved too, its rows would jump, the eyes with them. The same
                // for every sheet they stand on, so a blow doesn't change
                // their size.
                (if sprites.facings(id) > 1 { face_on(place) } else { motion.over(place) }, None)
            }
            _ => (place, Some(Gait::new(entity.index_u32()))),
        };
        let mut place = place * drawn_as(size, sprites.size(id));
        // What walks, and what goes with it. Pieces of one thing (walls, a line
        // of fire) stay where they meet.
        let at = world.translation().truncate();
        let walks = (class == Class::Body && Class::lives(id) && !stone)
            || matches!(id, SpriteId::AimMark | SpriteId::BulwarkWard);
        let with = match hero {
            // The dragon under its rider too: each with a step of its own, they
            // would jump against each other.
            Some((hero, riding)) if id == SpriteId::AimPointer || (companion && riding) => Some(hero),
            _ => walks.then_some(at),
        };
        if let Some(with) = with {
            place.translation += Vec3A::from(detail.step(with));
        }
        let place = GlobalTransform::from(place);
        let visibility =
            if visible.get() { InheritedVisibility::VISIBLE } else { InheritedVisibility::HIDDEN };
        if let Some(ShotSide(side)) = side.filter(|_| class.flies()) {
            let (tint, scale) = glow_of(*side, time.elapsed_secs());
            let glow_size = sprites.size(SpriteId::ShotGlow);
            let flight = Flight::of(world, anchor.0, size, sprite.flip_y);
            let at = standing(&flight, glow_size.y, scale, GLOW_BEHIND, GLOW_DEPTH);
            let material = library.material(tint, Finish::Glow, 1.0, &mut materials);
            keep_glows.push((entity, GlobalTransform::from(at), material, visibility));
        }

        // A twin of the right kind already: keep it up to date.
        if let Some(twin) = twins.of.get_mut(&entity)
            && twin.class.lit() == class.lit()
            && twin.class.casts_shadow() == class.casts_shadow()
            && let Ok((mut mesh_now, mut material_now, mut transform, mut shows)) = shown.get_mut(twin.twin)
        {
            twin.class = class;
            twin.seen = now;
            if mesh_now.0 != mesh {
                mesh_now.0 = mesh;
            }
            if material_now.0 != material {
                material_now.0 = material;
            }
            *transform = place;
            if *shows != visibility {
                *shows = visibility;
            }
            continue;
        }
        if let Some(old) = twins.of.remove(&entity) {
            commands.entity(old.twin).try_despawn();
        }
        // Placed and shown from the next frame on, once it exists.
        let mut twin = commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::Hidden,
            NoFrustumCulling,
            Twin,
            DespawnOnExit(*screen.get()),
        ));
        if !class.casts_shadow() {
            twin.insert(NotShadowCaster);
        }
        if !class.lit() {
            twin.insert(NotShadowReceiver);
        }
        twins.of.insert(entity, Shown { twin: twin.id(), class, seen: now, gait: gait.unwrap_or_default() });
    }
    twins.of.retain(|_, shown| {
        let keep = shown.seen == now;
        if !keep {
            commands.entity(shown.twin).try_despawn();
        }
        keep
    });
    twins.hidden.sort_unstable();

    // The glows round shots in flight: one mesh, a material for each side.
    if !keep_glows.is_empty() {
        let key = (SpriteId::ShotGlow, sprites.revision(SpriteId::ShotGlow), 0, false, false);
        if let Some(Model { mesh, .. }) = library.model(key, Class::Mote, &sprites, &mut meshes) {
            for (shot, place, material, visibility) in keep_glows {
                if let Some((glow, seen)) = glows.0.get_mut(&shot)
                    && let Ok((mut material_now, mut transform, mut shows)) = glowing.get_mut(*glow)
                {
                    *seen = now;
                    if material_now.0 != material {
                        material_now.0 = material;
                    }
                    *transform = place;
                    if *shows != visibility {
                        *shows = visibility;
                    }
                    continue;
                }
                // Placed and shown from the next frame on, once it exists.
                let glow = commands
                    .spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material),
                        Transform::default(),
                        Visibility::Hidden,
                        NoFrustumCulling,
                        NotShadowCaster,
                        NotShadowReceiver,
                        ShotGlowTwin,
                        DespawnOnExit(*screen.get()),
                    ))
                    .id();
                glows.0.insert(shot, (glow, now));
            }
        }
    }
    glows.0.retain(|_, (glow, seen)| {
        let keep = *seen == now;
        if !keep {
            commands.entity(*glow).try_despawn();
        }
        keep
    });
}

/// Keeps the twinned sprites out of the 2D camera's view (sprites are
/// drawn as 2D meshes).
pub(crate) fn hide_twinned(twins: Res<Twins>, mut cameras: Query<&mut VisibleEntities, With<MainCamera>>) {
    if twins.hidden.is_empty() {
        return;
    }
    for mut visible in &mut cameras {
        visible.get_mut(TypeId::of::<Mesh2d>()).retain(|entity| twins.hidden.binary_search(entity).is_err());
    }
}

fn forget(mut twins: ResMut<Twins>, mut glows: ResMut<Glows>) {
    // The twins went with the previous run's state.
    twins.of.clear();
    twins.hidden.clear();
    glows.0.clear();
}

pub(crate) fn register(app: &mut App) {
    app.init_resource::<Sheets>()
        .init_resource::<Library>()
        .init_resource::<Twins>()
        .init_resource::<Glows>();
    for screen in WORLD_SCREENS {
        app.add_systems(OnEnter(screen), (index_sheets, forget));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A whole fade shares a few materials, and none of it turns opaque.
    #[test]
    fn stone_keeps_its_shape_and_loses_its_colour() {
        let stone = carved(&[255, 0, 0, 255, 255, 255, 255, 120, 9, 9, 9, 0]);
        assert_eq!([stone[3], stone[7], stone[11]], [255, 255, 0], "solid, or not there");
        assert_eq!(stone[0], stone[1], "grey");
        assert!(stone[4] > stone[0], "white is lighter than red");
    }

    #[test]
    fn a_fade_leaves_few_materials_behind() {
        let mut library = Library::default();
        let mut materials = Assets::<StandardMaterial>::default();
        for step in 0..1000 {
            let tint = Color::srgb(0.9, 0.4, 0.2).with_alpha(step as f32 / 1000.0);
            let material = library.material(tint, Finish::Lit, 1.0, &mut materials);
            assert_eq!(materials.get(&material).unwrap().alpha_mode, AlphaMode::Blend);
        }
        assert!(materials.len() <= 32, "{} materials", materials.len());
        let solid = library.material(Color::WHITE, Finish::Lit, 1.0, &mut materials);
        assert_eq!(materials.get(&solid).unwrap().alpha_mode, AlphaMode::Opaque);
    }

    /// Nothing the world shows is lost on the way to 3D: every frame with a
    /// pixel in it has a model, and one drawn faint (a wisp or an imp fading,
    /// the glow round a rallied dragon) is see-through, never solid.
    #[test]
    fn every_frame_of_the_world_has_a_model() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(emberbound_core::CorePlugin);
        app.update();
        let sprites = app.world().resource::<SpriteLibrary>();
        let mut library = Library::default();
        let mut meshes = Assets::<Mesh>::default();
        let mut faint = Vec::new();
        for id in SpriteId::ALL {
            let class = Class::of(id);
            if matches!(class, Class::Flat | Class::Hidden) {
                continue;
            }
            for frame in 0..sprites.frames(id) {
                let drawn = sprites.pixels(id, frame).as_chunks::<4>().0.iter().any(|pixel| pixel[3] > 0);
                let model = library.model((id, 0, frame, false, false), class, sprites, &mut meshes);
                assert_eq!(model.is_some(), drawn, "{id:?} frame {frame}");
                if model.is_some_and(|model| model.finish(class) == Finish::Faint) {
                    faint.push(id);
                }
            }
        }
        faint.dedup();
        assert_eq!(faint, [SpriteId::WispFaded, SpriteId::ImpFaded]);
        let mut materials = Assets::<StandardMaterial>::default();
        let fading = library.material(Color::WHITE, Finish::Faint, 1.3, &mut materials);
        let fading = materials.get(&fading).unwrap();
        assert!(fading.alpha_mode == AlphaMode::Blend && !fading.unlit);
    }

    /// A boss's models go once it hasn't been seen for a while; those of the
    /// small and the common stay.
    #[test]
    fn a_boss_long_gone_leaves_no_models_behind() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(emberbound_core::CorePlugin);
        app.update();
        let sprites = app.world().resource::<SpriteLibrary>();
        let (mut library, mut meshes) = (Library::default(), Assets::<Mesh>::default());
        let see = |library: &mut Library, meshes: &mut Assets<Mesh>, id| {
            library.model((id, 0, 0, false, false), Class::Body, sprites, meshes);
        };
        for id in [SpriteId::DragonAshen, SpriteId::BogWitch, SpriteId::DragonMoss, SpriteId::HeroIdle] {
            see(&mut library, &mut meshes, id);
        }
        library.tidy(UNSEEN - 1.0, sprites);
        assert_eq!(library.models.len(), 4, "not yet");
        see(&mut library, &mut meshes, SpriteId::DragonMoss);
        library.tidy(UNSEEN + TIDY_EVERY, sprites);
        let left: Vec<SpriteId> = library.models.keys().map(|key| key.0).collect();
        assert!(left.len() == 2 && left.contains(&SpriteId::HeroIdle), "{left:?}");
        assert!(left.contains(&SpriteId::DragonMoss), "{left:?}");
        // What is by the hero all the time is never big enough to go.
        for id in SpriteId::ALL.into_iter().filter(|&id| sprites.facings(id) > 1) {
            let hero = format!("{id:?}").starts_with("Hero");
            assert!(!hero || sprites.size(id).x < BIG, "{id:?}");
        }
    }

    /// Only the living breathe (#424): nothing of the camp sways but the hero
    /// and their dragon.
    #[test]
    fn the_camps_things_and_the_fields_stand_still() {
        use SpriteId::*;
        for id in SpriteId::ALL {
            if format!("{id:?}").starts_with("Camp") && Class::of(id) == Class::Body {
                assert!(!Class::lives(id), "{id:?}");
            }
        }
        for id in [SmithIdle, KeeperTalk, BossChest, TamgaStone, GearIcons] {
            assert!(!Class::lives(id), "{id:?}");
        }
        for id in [HeroIdle, CompanionHatchling, Slime, DragonMoss] {
            assert!(Class::lives(id), "{id:?}");
        }
    }

    #[test]
    fn every_hero_monster_and_boss_stands_up() {
        use SpriteId::*;
        for id in [
            HeroIdle,
            HeroWalkBastionHalberd,
            HeroStrikeWyrmcallerFlail,
            HeroTumbleRangerGlaive,
            Slime,
            Yeti,
            DragonAshen,
            YetiChieftain,
            AurelionDrake,
            DuneScorpion,
            SandWurm,
            BogToad,
            Leech,
            DrownedKnight,
            Wisp,
            MagmaSlime,
            Imp,
            ImpFaded,
            ObsidianGolem,
            AshWraith,
            Boar,
            Drummer,
            IceThrower,
            FrostSprite,
            Vulture,
            BurstBeetle,
            Mosquito,
            Crocodile,
            EmberHound,
            CinderBomb,
            Heart,
            GoblinMerchant,
            GoblinMerchantIdle,
            GoblinMerchantRefuse,
        ] {
            assert_eq!(Class::of(id), Class::Body, "{id:?}");
        }
        assert_eq!(Class::of(Shadow), Class::Hidden);
        assert_eq!(Class::of(Arrow), Class::Shot);
        assert_eq!(Class::of(Firebolt), Class::Glowing);
        assert_eq!(Class::of(PoisonPuddle), Class::Stain);
        // Fire on the ground stands up, and stays fire on snow (#552).
        assert_eq!(Class::of(FirePatch), Class::Flame);
        assert_eq!(Class::Flame.finish(), Finish::Bright);
        // The line of a charge stays red on snow: solid, not a glow (#521).
        assert_eq!(Class::of(ChargeLane), Class::Warning);
        assert_eq!(Class::Warning.finish(), Finish::Bright);
        assert_eq!(Class::of(PadKnob), Class::Flat);
        // The sign over the merchant's head (#558) is read, not stood on the ground.
        assert_eq!(Class::of(MerchantWares), Class::Flat);
        // Kulzar's bosses stand in the world; their hazards lie on the ground.
        for id in [ObsidianColossus, ImpLord, WraithQueen, DragonAshenTrue] {
            assert_eq!(Class::of(id), Class::Body, "{id:?}");
        }
        for id in [LavaCrack, ImpPortal, LavaFlood, SafeRing] {
            assert_eq!(Class::of(id), Class::Mark, "{id:?}");
        }
        assert_eq!(Class::of(AshGale), Class::Sweep);
        // The herd stands (#659): a sprite of the field that no class names is
        // left flat, and looks painted on the ground. Only the interface and
        // what the terrain draws may be.
        assert_eq!(Class::of(Horse), Class::Body);
        let flat = |id: &SpriteId| Class::of(*id) == Class::Flat && !format!("{id:?}").starts_with("Tile");
        let left: Vec<SpriteId> = SpriteId::ALL.iter().copied().filter(flat).collect();
        let meant = [
            Tree,
            Rock,
            Ruin,
            SnowPine,
            SnowRock,
            SnowRuin,
            Cactus,
            SandRock,
            BleachedBones,
            DrownedTree,
            MarshRock,
            SunkenRuin,
            CharredTree,
            BasaltRock,
            AshenRuin,
            MerchantWares,
            ForgeNodes,
            ForgeStones,
            ForgeRims,
            ForgeHalo,
            ForgeEmblems,
            Badge,
            FogVeil,
            ShotGlow,
            BoonGlyphs,
            PadRing,
            PadKnob,
            PadGlyphs,
            GearGlyphs,
            UiIcons,
            MapIcons,
            CooldownSweep,
            ChargeRing,
            TalkButton,
            ThanksName,
        ];
        for id in left {
            assert!(meant.contains(&id), "{id:?} would lie flat: give it a class");
        }
        assert_eq!(Class::of(TileGrass), Class::Flat);
        // Kulzar's ground is drawn by the terrain, not twinned.
        for id in [TileLava, TileMoltenBank, CharredTree, BasaltRock, AshenRuin] {
            assert_eq!(Class::of(id), Class::Flat, "{id:?}");
        }
    }

    /// Seen through the 3D camera, a twin's model covers exactly the
    /// sprite it copies: its bottom corners land on the sprite's bottom
    /// corners, and its top on the sprite's top.
    #[test]
    fn a_twin_covers_its_sprite() {
        let rotation = crate::facing_camera();
        let (right, up) = (rotation * Vec3::X, rotation * Vec3::Y);
        let on_screen = |p: Vec3| Vec2::new(p.dot(right), p.dot(up));
        let ground_zero = on_screen(crate::to_3d(Vec2::ZERO, 0.0));
        let seen = |p: Vec3| on_screen(p) - ground_zero;
        let size = Vec2::new(16.0, 20.0);
        let cases = [
            (Class::Body, Vec2::ZERO, 0.0),
            (Class::Body, Vec2::new(0.0, -0.3), 0.0),
            (Class::Sweep, Vec2::ZERO, 0.7),
            (Class::Mark, Vec2::new(-0.5, 0.0), -1.1),
        ];
        for (class, anchor, angle) in cases {
            let world = GlobalTransform::from(
                Transform::from_xyz(30.0, -12.0, 5.0)
                    .with_rotation(Quat::from_rotation_z(angle))
                    .with_scale(Vec3::new(1.5, 1.0, 1.0)),
            );
            let place = placement(class, &world, anchor, size, false);
            // The sprite's own corners, in its space, then on the screen:
            // a standing body shows its art square on the screen from where
            // its middle shows, a lying one lies on the turned ground (#339).
            let view = emberbound_core::ViewAngle::get();
            let middle = world.translation().truncate();
            let corner = |x: f32, y: f32| {
                let local = Vec2::new(x, y) * size - anchor * size;
                let in_world = world.transform_point(local.extend(0.0)).truncate();
                match class {
                    Class::Body => view.to_screen(middle) + in_world - middle,
                    _ => view.to_screen(in_world),
                }
            };
            for (model, sprite) in [
                (Vec3::new(-8.0, 0.0, 0.0), corner(-0.5, -0.5)),
                (Vec3::new(8.0, 0.0, 0.0), corner(0.5, -0.5)),
                (Vec3::new(8.0, 20.0, 0.0), corner(0.5, 0.5)),
            ] {
                let landed = seen(place.transform_point3(model));
                assert!(
                    (landed - sprite).length() < 1e-3,
                    "{class:?} {model} lands at {landed}, not {sprite}"
                );
            }
        }
    }

    /// A struck body squashes in 3D as its sprite does (#530): drawn wider
    /// and shorter than its art, its model still covers exactly the sprite.
    #[test]
    fn a_squashed_sprite_squashes_its_twin() {
        let (art, size) = (Vec2::splat(16.0), Vec2::new(20.0, 12.0));
        let world = GlobalTransform::from(Transform::from_xyz(30.0, -12.0, 5.0));
        let middle = emberbound_core::ViewAngle::get().to_screen(world.translation().truncate());
        let place = placement(Class::Body, &world, Vec2::ZERO, size, false) * drawn_as(size, art);
        for (model, corner) in [
            (Vec3::new(-8.0, 0.0, 0.0), Vec2::new(-10.0, -6.0)),
            (Vec3::new(8.0, 16.0, 0.0), Vec2::new(10.0, 6.0)),
        ] {
            let landed = seen(place.transform_point3(model));
            assert!((landed - middle - corner).length() < 1e-3, "{model} lands at {landed}");
        }
        assert_eq!(drawn_as(art, art), Affine3A::IDENTITY);
    }

    /// Wherever a hero walks, every pixel of their art, however deep, shows on
    /// whole texels of the picture, and always on the same ones of theirs.
    #[test]
    fn a_walking_heros_pixels_keep_to_the_pictures_grid() {
        let size = Vec2::splat(16.0);
        for step in 0..200 {
            let at = Vec2::new(0.37, -0.61) * step as f32;
            let world = GlobalTransform::from(Transform::from_translation(at.extend(5.0)));
            let mut place = face_on(placement(Class::Body, &world, Vec2::ZERO, size, false));
            assert!(place.matrix3.determinant() > 0.0, "its faces still look out of it");
            place.translation += Vec3A::from(Detail::default().step(at));
            let hero = Detail::default().snap(emberbound_core::ViewAngle::get().to_screen(at));
            for (x, y, deep) in [(-8.0, 0.0, 1.0), (-2.0, 7.0, 3.0), (3.0, 9.0, 2.5), (8.0, 16.0, -1.5)] {
                let shows = seen(place.transform_point3(Vec3::new(x, y, deep)));
                let texel = hero + Vec2::new(x, y - 8.0);
                assert!((shows - texel).length() < 1e-3, "at {at}, ({x}, {y}) {deep} deep shows at {shows}");
            }
        }
    }

    /// A twin turned or mirrored any way stays right handed, so its faces
    /// still look out of it.
    #[test]
    fn twins_keep_their_faces_out() {
        for class in [Class::Body, Class::Sweep, Class::Shot] {
            for flip_y in [false, true] {
                let world = GlobalTransform::from(Transform::from_rotation(Quat::from_rotation_z(2.0)));
                let place = placement(class, &world, Vec2::ZERO, Vec2::splat(8.0), flip_y);
                assert!(place.matrix3.determinant() > 0.0, "{class:?} flip_y {flip_y}");
            }
        }
    }

    /// Where `p` in 3D shows on the screen, from where the ground's origin
    /// shows.
    fn seen(p: Vec3) -> Vec2 {
        let rotation = crate::facing_camera();
        let (right, up) = (rotation * Vec3::X, rotation * Vec3::Y);
        let on_screen = |p: Vec3| Vec2::new(p.dot(right), p.dot(up));
        on_screen(p) - on_screen(crate::to_3d(Vec2::ZERO, 0.0))
    }

    /// #350: a shot stands up at its art's size, its middle where
    /// the flat sprite's middle shows, pointing the way the 2D camera shows
    /// it heading, whichever way that is.
    #[test]
    fn a_shot_stands_up_where_its_sprite_shows_heading_its_way() {
        let view = emberbound_core::ViewAngle::get();
        let size = Vec2::new(8.0, 8.0);
        let at = Vec2::new(30.0, -12.0);
        for angle in [0.0, 0.7, 2.5, -1.9] {
            let world = GlobalTransform::from(
                Transform::from_translation(at.extend(5.0)).with_rotation(Quat::from_rotation_z(angle)),
            );
            let place = placement(Class::Shot, &world, Vec2::ZERO, size, false);
            let middle = seen(place.transform_point3(Vec3::new(0.0, size.y * 0.5, 0.0)));
            assert!((middle - view.to_screen(at)).length() < 1e-3, "{angle}: {middle}");
            let tip = seen(place.transform_point3(Vec3::new(size.x * 0.5, size.y * 0.5, 0.0)));
            let heading = view.to_screen(Vec2::from_angle(angle)).normalize();
            let along = tip - middle;
            assert!((along - heading * size.x * 0.5 * SHOT_SCALE).length() < 1e-3, "{angle}: {along}");
            let top = seen(place.transform_point3(Vec3::new(0.0, size.y, 0.0)));
            assert!(((top - middle).length() - size.y * 0.5 * SHOT_SCALE).abs() < 1e-3, "{angle}");
            // It stands up: none of it lies along the ground's depth.
            assert!(place.matrix3.y_axis.y.abs() + place.matrix3.x_axis.y.abs() > 0.0);
            assert!(place.transform_point3(Vec3::ZERO).y > 0.0, "{angle}: above the ground");
        }
    }

    /// #350: the glow round a shot is seen with its bright head on the
    /// shot and its trail behind, further from the camera than the shot.
    #[test]
    fn a_shots_glow_has_its_head_on_the_shot_and_lies_behind_it() {
        let world = GlobalTransform::from(
            Transform::from_xyz(-14.0, 20.0, 5.0).with_rotation(Quat::from_rotation_z(0.7)),
        );
        let size = Vec2::splat(8.0);
        let shot = placement(Class::Shot, &world, Vec2::ZERO, size, false);
        let glow_art = Vec2::new(24.0, 12.0);
        let flight = Flight::of(&world, Vec2::ZERO, size, false);
        let glow = standing(&flight, glow_art.y, GLOW_SCALE, GLOW_BEHIND, GLOW_DEPTH);
        let head = glow.transform_point3(Vec3::new(GLOW_BEHIND, glow_art.y * 0.5, 0.0));
        let middle = shot.transform_point3(Vec3::new(0.0, size.y * 0.5, 0.0));
        assert!((seen(head) - seen(middle)).length() < 1e-3);
        let away = crate::facing_camera() * Vec3::NEG_Z;
        assert!(((head - middle).dot(away) - GLOW_DEPTH).abs() < 1e-3);
        // The trail runs back along the heading.
        let tail = glow.transform_point3(Vec3::new(-glow_art.x * 0.5, glow_art.y * 0.5, 0.0));
        assert!((seen(tail) - seen(middle)).dot(flight.heading) < 0.0);
    }

    /// #350: the hero's shots and the horde's glow in colours of their own;
    /// only the horde's pulse.
    #[test]
    fn the_hero_and_the_horde_shots_glow_apart() {
        let (hero, hero_scale) = glow_of(Team::Hero, 0.1);
        let (horde, _) = glow_of(Team::Horde, 0.1);
        assert_ne!(hero, horde);
        assert_eq!(glow_of(Team::Hero, 0.3).1, hero_scale);
        let sizes: Vec<f32> = (0..20).map(|i| glow_of(Team::Horde, i as f32 * 0.05).1).collect();
        assert!(sizes.iter().any(|size| *size > GLOW_SCALE) && sizes.iter().any(|size| *size < GLOW_SCALE));
        assert_eq!(Class::of(SpriteId::ComboArc), Class::Sweep);
        assert_eq!(Class::of(SpriteId::ComboBurst), Class::Mote);
        assert!(Class::of(SpriteId::Arrow).flies() && Class::of(SpriteId::FireOrb).flies());
        assert_eq!(Class::of(SpriteId::Firebolt).finish(), Finish::Bright);
    }
}
