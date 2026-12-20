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
//! - shots fly as flat models a little above the ground, glowing if they
//!   are fire or magic;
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
use bevy::math::Affine3A;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::{GameState, MainCamera, SpriteId, SpriteLibrary};

use crate::COS_PITCH;
use crate::life::Gait;
use crate::voxel::{self, Puff};

/// How high shots fly, in world units.
const SHOT_HEIGHT: f32 = 6.0;
/// How high sweeps of a blade or a flame are drawn.
const SWEEP_HEIGHT: f32 = 5.0;
/// Marks on the ground lie just above it, so they never flicker with it.
const MARK_HEIGHT: f32 = 0.3;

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
    /// Flies flat above the ground, lit: stones, arrows, knives.
    Shot,
    /// Flies flat above the ground, glowing: fire and magic.
    Glowing,
    /// Lies flat at waist height, glowing: a blade's or a flame's sweep.
    Sweep,
    /// Lies on the ground, glowing: slams, fire, aim marks.
    Mark,
    /// Lies on the ground, lit like the ground and not glowing: puddles of
    /// venom, moss and ice. They stay a while and can sit under the hero,
    /// so they keep the scene's light instead of adding to it.
    Stain,
    /// Floats facing the camera, glowing: sparks, puffs, notes.
    Mote,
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
            | ImpFaded | ObsidianGolem | AshWraith | DragonMoss | DragonFrost | DragonAshen
            | YetiChieftain | FrostShaman | DragonFrostTrue | DrownedCaptain | BogWitch | LeechMother
            | Hydra | HydraHead | HydraStump | ScorpionQueen | TombGuardian | SandSerpent | IcePillar
            | ObsidianColossus | ImpLord | WraithQueen | DragonAshenTrue | EmberOrb | Heart | BossChest
            | Relic | Hearth | EmberCoal | BeaconCold | BeaconLit | ShrineStone => Self::Body,
            SlingStone | Arrow | Bolt | Glaive | Knife | FlailBall | IceShard | FrostShard | MireDrop
            | SandSpit => Self::Shot,
            Firebolt | VenomSpit | AshFlame | FireOrb | Spore | CurseBolt => Self::Glowing,
            SlashArc | ThrustStreak | FlameCone | ShieldBash | SlashWave | HalberdSpin | BulwarkWard
            | Lightning | SunBeam | TombBeam | AshGale => Self::Sweep,
            GroundSlam | FlameNova | HammerQuake | MeteorMark | ChargeLane | FirePatch | HydraScar
            | AimMark | AimPointer | LavaCrack | ImpPortal | LavaFlood | SafeRing => Self::Mark,
            MossPatch | IcePatch | PoisonPuddle => Self::Stain,
            Spark | Puff | WhistleNote | Glow => Self::Mote,
            Shadow => Self::Hidden,
            _ => Self::Flat,
        }
    }

    /// Whether its twin casts a shadow.
    fn casts_shadow(self) -> bool {
        matches!(self, Self::Body | Self::Shot)
    }

    /// Whether its twin is lit by the sun, and so takes shadows too.
    fn lit(self) -> bool {
        matches!(self, Self::Body | Self::Shot | Self::Stain)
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
/// is built again).
type ModelKey = (SpriteId, u32, usize, bool);

/// A material: its tint as sRGB bytes, whether it glows, and how much
/// more light it takes, in hundredths ([`BodyLight`]).
type MaterialKey = ([u8; 4], bool, u16);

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

/// The models and materials built so far, kept for the whole session: a
/// frame looks the same in every run.
#[derive(Resource, Default)]
pub(crate) struct Library {
    /// `None` for a frame with nothing in it.
    models: HashMap<ModelKey, Option<Handle<Mesh>>>,
    materials: HashMap<MaterialKey, Handle<StandardMaterial>>,
}

impl Library {
    fn model(
        &mut self,
        key: ModelKey,
        class: Class,
        sprites: &SpriteLibrary,
        meshes: &mut Assets<Mesh>,
    ) -> Option<Handle<Mesh>> {
        self.models
            .entry(key)
            .or_insert_with(|| {
                let (id, _, frame, flip) = key;
                let size = sprites.size(id).as_uvec2();
                // Bodies keep their dark rim, so a hero or a creature reads
                // against any ground at a glance (#338); everything else is
                // shaped by the light alone.
                let pixels = if class == Class::Body {
                    sprites.pixels(id, frame).to_vec()
                } else {
                    voxel::peel_outline(sprites.pixels(id, frame), size.x, size.y)
                };
                let model = voxel::model(&pixels, size.x, size.y, flip, class.puff(size));
                (!model.is_empty()).then(|| meshes.add(model.mesh()))
            })
            .clone()
    }

    fn material(
        &mut self,
        tint: Color,
        glows: bool,
        light: f32,
        materials: &mut Assets<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        let light = if glows { 1.0 } else { light };
        let key = (tint.to_srgba().to_u8_array(), glows, (light * 100.0).round() as u16);
        self.materials
            .entry(key)
            .or_insert_with(|| {
                let alpha = key.0[3];
                materials.add(StandardMaterial {
                    // The models carry their colours in their vertices; the
                    // material only tints them (a hit flash, a chill).
                    // Brighter than white takes more light than the ground.
                    base_color: if key.2 == 100 { tint } else { brighter(tint, light) },
                    unlit: glows,
                    perceptual_roughness: 0.9,
                    reflectance: 0.15,
                    alpha_mode: match (glows, alpha) {
                        (true, _) => AlphaMode::Add,
                        (false, 255) => AlphaMode::Opaque,
                        (false, _) => AlphaMode::Blend,
                    },
                    ..default()
                })
            })
            .clone()
    }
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
        Class::Body | Class::Mote => {
            // Standing things face the screen however the ground is turned
            // (#339): their own axes and the step down to their feet are
            // the screen's, from where their middle shows.
            // A sprite drawn above its own middle (a flyer) hovers: its
            // body stands on the ground under it, its model lifted.
            let hover =
                if anchor.y < 0.0 && anchor.y > -0.5 { -anchor.y * size.y * along_y.length() } else { 0.0 };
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
                Class::Shot | Class::Glowing => SHOT_HEIGHT,
                Class::Sweep => SWEEP_HEIGHT,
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

/// Gives every world sprite a twin, keeps it on the sprite's frame and
/// place, and drops twins whose sprite is gone.
pub(crate) fn mirror(
    mut commands: Commands,
    sheets: Res<Sheets>,
    sprites: Res<SpriteLibrary>,
    mut library: ResMut<Library>,
    body_light: Res<BodyLight>,
    time: Res<Time>,
    mut twins: ResMut<Twins>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut frame: Local<u32>,
    sources: Query<(Entity, &Sprite, &Anchor, &GlobalTransform, &InheritedVisibility), Without<Twin>>,
    mut shown: Query<
        (&mut Mesh3d, &mut MeshMaterial3d<StandardMaterial>, &mut GlobalTransform, &mut InheritedVisibility),
        With<Twin>,
    >,
) {
    *frame = frame.wrapping_add(1);
    let now = *frame;
    let twins = &mut *twins;
    twins.hidden.clear();
    for (entity, sprite, anchor, world, visible) in &sources {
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
        let Some(mesh) = library.model(
            (id, sprites.revision(id), index, sprite.flip_x ^ sprite.flip_y),
            class,
            &sprites,
            &mut meshes,
        ) else {
            continue;
        };
        let light = if class == Class::Body { body_light.0 } else { 1.0 };
        let material = library.material(sprite.color, !class.lit(), light, &mut materials);
        let size = sprite.custom_size.unwrap_or_else(|| sprites.size(id));
        let place = placement(class, world, anchor.0, size, sprite.flip_y);
        let gait = twins.of.get_mut(&entity).map(|shown| &mut shown.gait);
        let (place, gait) = match (class, gait) {
            (Class::Body, Some(gait)) => {
                // On the screen, so a body leans the way it is seen to go.
                let on_screen = emberbound_core::ViewAngle::get().to_screen(world.translation().truncate());
                let motion = gait.step(on_screen, time.delta_secs());
                (motion.over(place), None)
            }
            _ => (place, Some(Gait::new(entity.index_u32()))),
        };
        let place = GlobalTransform::from(place);
        let visibility =
            if visible.get() { InheritedVisibility::VISIBLE } else { InheritedVisibility::HIDDEN };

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
            DespawnOnExit(GameState::InRun),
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

fn forget(mut twins: ResMut<Twins>) {
    // The twins went with the previous run's state.
    twins.of.clear();
    twins.hidden.clear();
}

pub(crate) fn register(app: &mut App) {
    app.init_resource::<Sheets>()
        .init_resource::<Library>()
        .init_resource::<Twins>()
        .add_systems(OnEnter(GameState::InRun), (index_sheets, forget));
}

#[cfg(test)]
mod tests {
    use super::*;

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
            Heart,
        ] {
            assert_eq!(Class::of(id), Class::Body, "{id:?}");
        }
        assert_eq!(Class::of(Shadow), Class::Hidden);
        assert_eq!(Class::of(Arrow), Class::Shot);
        assert_eq!(Class::of(Firebolt), Class::Glowing);
        assert_eq!(Class::of(PoisonPuddle), Class::Stain);
        assert_eq!(Class::of(FirePatch), Class::Mark);
        assert_eq!(Class::of(PadKnob), Class::Flat);
        // Kulzar's bosses stand in the world; their hazards lie on the ground.
        for id in [ObsidianColossus, ImpLord, WraithQueen, DragonAshenTrue] {
            assert_eq!(Class::of(id), Class::Body, "{id:?}");
        }
        for id in [LavaCrack, ImpPortal, LavaFlood, SafeRing] {
            assert_eq!(Class::of(id), Class::Mark, "{id:?}");
        }
        assert_eq!(Class::of(AshGale), Class::Sweep);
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
            (Class::Shot, Vec2::ZERO, 0.7),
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

    /// A twin turned or mirrored any way stays right handed, so its faces
    /// still look out of it.
    #[test]
    fn twins_keep_their_faces_out() {
        for class in [Class::Body, Class::Sweep] {
            for flip_y in [false, true] {
                let world = GlobalTransform::from(Transform::from_rotation(Quat::from_rotation_z(2.0)));
                let place = placement(class, &world, Vec2::ZERO, Vec2::splat(8.0), flip_y);
                assert!(place.matrix3.determinant() > 0.0, "{class:?} flip_y {flip_y}");
            }
        }
    }
}
