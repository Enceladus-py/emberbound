//! A little life in the air: embers rising through the woods, where
//! flecks of sunlight through the leaves shimmer on the ground, a light
//! snowfall over Buzkar, streaks of sand blown low over Kumsar's dunes
//! along the wind that shaped them, over Sazkara's
//! bog the same few embers, all the brighter in the dark, under banks of low
//! fog drifting over the water, and over Kulzar
//! ash falling slowly while embers rise from its lava. A few dozen specks,
//! one shared mesh and material for each kind, wrapped around the view as
//! it moves, so they cost almost nothing.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use emberbound_core::ground::GroundLook;
use emberbound_core::{GameState, HeroState, MainCamera, PlayerProfile, Terrain};
use emberbound_domain::realm::Layout;

use crate::{ground_direction, ground_view, to_3d};

/// How many specks are in the air at once: a few, so the air stays calm
/// to look at for a whole run.
const COUNT: usize = 10;
/// How many embers are in the air at once.
const EMBERS: usize = 3;
/// The highest a speck flies.
const TOP: f32 = 40.0;
/// How many streaks of sand are blowing at once, how high they fly at
/// most and how long each is.
const SAND: usize = 12;
const SAND_TOP: f32 = 7.0;
const SAND_STREAK: f32 = 4.5;
/// How many flecks of sunlight lie on the woods' floor at once, how wide
/// one is at most, and how high over the ground (enough not to flicker
/// into it).
const FLECKS: usize = 6;
const FLECK: f32 = 7.0;
const FLECK_HEIGHT: f32 = 0.3;
/// How many banks of fog lie over the bog at once, how wide one is, and
/// how high over the ground and water it drifts.
const FOG_BANKS: usize = 7;
const FOG: f32 = 30.0;
const FOG_HEIGHT: f32 = 2.0;
/// Where the wind blows over a realm without one of its own, in degrees.
const STILL_WIND: f32 = 35.0;

/// One speck in the air.
#[derive(Component, Debug)]
pub(crate) struct Mote {
    /// Where it is over the 2D world, and how high.
    at: Vec2,
    height: f32,
    /// The highest it flies.
    top: f32,
    /// How it drifts each second, and how fast it sinks (below zero: it
    /// rises).
    drift: Vec2,
    sink: f32,
    /// Where it is in its sway.
    phase: f32,
    /// Whether it has been spread over the view yet.
    placed: bool,
    /// How far past the view it goes before it comes back in on the other
    /// side: a wide bank of fog goes all the way out, so it never pops.
    margin: f32,
}

impl Mote {
    /// A speck of the weather (`crate::storm`), somewhere in the view.
    pub(crate) fn new(seed: u32, height: f32, top: f32, drift: Vec2, sink: f32, margin: f32) -> Self {
        let at = Vec2::new(roll(seed + 2) - 0.5, roll(seed + 3) - 0.5);
        let phase = roll(seed + 5) * std::f32::consts::TAU;
        Self { at, height, top, drift, sink, phase, placed: false, margin }
    }
}

/// A number in `[0, 1)` from a seed, steady and cheap.
pub(crate) fn roll(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x % 10_000) as f32 / 10_000.0
}

/// What drifts in a realm's air.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Air {
    /// Flakes of snow, falling.
    Snow,
    /// Streaks of sand blown low along the wind.
    Sand,
    /// The game's own sparks, rising and glowing in the shade.
    Embers,
    /// Grey flakes of ash, falling slowly and swaying.
    Ash,
    /// Flecks of sunlight on the woods' floor, through the leaves,
    /// shimmering as they sway.
    Flecks,
    /// Low banks of fog drifting over Sazkara's bog.
    Fog,
}

impl Air {
    /// What drifts in the air of a realm that looks like `look`: Kulzar's
    /// ash falls, and its lava sends up embers through it.
    fn of(look: GroundLook) -> &'static [Self] {
        if look == GroundLook::SNOW {
            &[Self::Snow]
        } else if look == GroundLook::DUNES {
            &[Self::Sand]
        } else if look == GroundLook::CALDERA {
            &[Self::Ash, Self::Embers]
        } else if look == GroundLook::WOODS {
            &[Self::Flecks, Self::Embers]
        } else if look == GroundLook::MARSH {
            &[Self::Fog, Self::Embers]
        } else {
            &[Self::Embers]
        }
    }

    /// Its colour and size.
    fn look(self) -> (Color, f32) {
        match self {
            Self::Snow => (Color::srgba(1.0, 1.0, 1.0, 0.9), 1.0),
            Self::Sand => (Color::srgba(0.96, 0.88, 0.68, 0.45), 0.35),
            Self::Embers => (Color::srgba(1.0, 0.56, 0.22, 0.9), 0.6),
            Self::Ash => (Color::srgba(0.64, 0.64, 0.68, 0.75), 0.8),
            Self::Flecks => (Color::srgba(1.0, 0.9, 0.55, 0.22), FLECK),
            Self::Fog => (Color::srgba(0.8, 0.86, 0.82, 0.26), FOG),
        }
    }

    /// How many are in the air at once. Embers are rare, so each one is
    /// noticed: a few on screen at once.
    fn count(self) -> usize {
        match self {
            Self::Embers => EMBERS,
            Self::Sand => SAND,
            Self::Flecks => FLECKS,
            Self::Fog => FOG_BANKS,
            _ => COUNT,
        }
    }

    /// The highest it flies: sand keeps low to the dunes.
    fn top(self) -> f32 {
        match self {
            Self::Sand => SAND_TOP,
            Self::Flecks => FLECK_HEIGHT,
            Self::Fog => FOG_HEIGHT,
            _ => TOP,
        }
    }

    /// Its shape: a speck, for sand a streak lying along the wind, and for
    /// a fleck of light a round patch lying on the ground.
    fn mesh(self, size: f32) -> Mesh {
        match self {
            Self::Sand => Cuboid::new(SAND_STREAK, size, size).into(),
            // Soft round patches lying flat (see `soft_disc`).
            Self::Flecks | Self::Fog => Plane3d::default().mesh().size(size * 2.0, size * 2.0).build(),
            _ => Cuboid::from_length(size).into(),
        }
    }

    /// How a speck drifts each second, and how fast it sinks (below zero:
    /// it rises).
    fn motion(self, seed: u32, wind: Vec2) -> (Vec2, f32) {
        match self {
            // Snow drifts along Buzkar's wind as it falls.
            Self::Snow => (Vec2::new(8.0 + roll(seed) * 8.0, -3.0), 6.0 + roll(seed + 1) * 4.0),
            Self::Embers => {
                (Vec2::new(roll(seed) * 4.0 - 1.0, roll(seed + 1) * 2.0 - 1.0), -(2.0 + roll(seed + 6) * 3.0))
            }
            Self::Sand => {
                (wind * (45.0 + roll(seed) * 35.0) + Vec2::new(0.0, roll(seed + 1) * 4.0 - 2.0), 0.0)
            }
            Self::Ash => (Vec2::new(roll(seed) * 3.0 - 1.5, -1.0), 2.0 + roll(seed + 1) * 2.0),
            // Light stays on the ground: it only sways with the leaves.
            Self::Flecks => (Vec2::ZERO, 0.0),
            Self::Fog => (Vec2::new(2.0 + roll(seed) * 3.0, roll(seed + 1) - 0.5), 0.0),
        }
    }
}

/// Whether it is a soft patch lying on the ground rather than a speck.
fn lies_flat(air: Air) -> bool {
    matches!(air, Air::Flecks | Air::Fog)
}

/// A white disc whose edge fades out softly, for patches of light and
/// banks of fog that must have no hard rim.
pub(crate) fn soft_disc() -> Image {
    const SIDE: u32 = 64;
    let mut pixels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let at = (Vec2::new(x as f32, y as f32) + 0.5) / SIDE as f32 * 2.0 - 1.0;
            let fade = (1.0 - at.length()).clamp(0.0, 1.0);
            let alpha = fade * fade * (3.0 - 2.0 * fade);
            pixels.extend_from_slice(&[255, 255, 255, (alpha * 255.0) as u8]);
        }
    }
    let mut image = Image::new(
        Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

/// Fills the air for the run's realm.
pub(crate) fn set_up(
    mut commands: Commands,
    hero: Res<HeroState>,
    screen: Res<State<GameState>>,
    terrain: Res<Terrain>,
    profile: Res<PlayerProfile>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let wind = wind_of(&terrain).to_radians();
    let mut soft = None;
    let wind_dir = Vec2::new(wind.cos(), wind.sin());
    // A sand streak lies along the way it blows, as the ground is drawn.
    let wind_turn = Quat::from_rotation_arc(Vec3::X, ground_direction(wind_dir).normalize());
    // The camp's night has fireflies of its own fire rather than sunlight, and
    // nothing falls or blows under the ground.
    let airs: &[Air] = match screen.get() {
        GameState::Hearth => &[Air::Embers],
        GameState::Undercity => &[],
        // And the vale is where embers come from.
        GameState::EmberVale => &[Air::Embers],
        _ => Air::of(GroundLook::of(hero.realm)),
    };
    for (kind, &air) in airs.iter().enumerate() {
        let (color, size) = air.look();
        let mesh = meshes.add(air.mesh(size));
        let material = materials.add(StandardMaterial {
            base_color: color,
            unlit: true,
            alpha_mode: if air == Air::Flecks { AlphaMode::Add } else { AlphaMode::Blend },
            base_color_texture: lies_flat(air)
                .then(|| soft.get_or_insert_with(|| images.add(soft_disc())).clone()),
            ..default()
        });
        // Half as many on Low graphics quality.
        let count = if profile.settings.graphics.is_low() { air.count() / 2 } else { air.count() };
        for i in 0..count {
            let seed = (kind * COUNT + i) as u32 * 7 + 1;
            let (drift, sink) = air.motion(seed, wind_dir);
            commands.spawn((
                Mote {
                    // Spread over the view on the first frame.
                    at: Vec2::new(roll(seed + 2) - 0.5, roll(seed + 3) - 0.5),
                    // Sand skims the ground; the rest starts high and falls.
                    height: {
                        let low = match air {
                            Air::Sand => 0.5,
                            Air::Flecks => FLECK_HEIGHT,
                            Air::Fog => FOG_HEIGHT,
                            _ => 4.0,
                        };
                        low + roll(seed + 4) * (air.top() - low)
                    },
                    top: air.top(),
                    drift,
                    sink,
                    phase: roll(seed + 5) * std::f32::consts::TAU,
                    placed: false,
                    margin: if air == Air::Fog { FOG * 2.8 } else { 8.0 },
                },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_rotation(if air == Air::Sand { wind_turn } else { Quat::IDENTITY })
                    // Flecks of light come in many sizes.
                    .with_scale(match air {
                        Air::Flecks => Vec3::new(0.5 + roll(seed + 7), 1.0, 0.5 + roll(seed + 7)),
                        // Banks lie long and low across the view.
                        Air::Fog => Vec3::new(1.6 + roll(seed + 7), 1.0, 0.6 + roll(seed + 8) * 0.4),
                        _ => Vec3::ONE,
                    }),
                NotShadowCaster,
                NotShadowReceiver,
                DespawnOnExit(*screen.get()),
            ));
        }
    }
}

/// Where the wind blows over the run's land, in degrees (0 is east, 90
/// north): along Kumsar's dunes' own wind.
fn wind_of(terrain: &Terrain) -> f32 {
    match terrain {
        Terrain::Endless(world) => match world.terrain().layout {
            Layout::Dunes { wind, .. } | Layout::Drifts { wind, .. } => wind,
            Layout::Flows { downhill, .. } => downhill,
            Layout::Patches | Layout::Glades { .. } | Layout::Channels { .. } => STILL_WIND,
        },
        Terrain::Valley(_) => STILL_WIND,
    }
}

/// Drifts the specks, wraps them round the view, starts a fallen
/// snowflake again from the top and a risen ember again from the ground.
pub(crate) fn drift(
    time: Res<Time>,
    main: Query<(&Transform, &Projection), (With<MainCamera>, Without<Mote>)>,
    mut motes: Query<(&mut Mote, &mut Transform)>,
) {
    let Ok(main) = main.single() else { return };
    let (centre, view) = ground_view(main);
    let (dt, t) = (time.delta_secs(), time.elapsed_secs());
    for (mut mote, mut transform) in &mut motes {
        if !mote.placed {
            // Placed as fractions of the view until now.
            mote.at = centre + mote.at * view;
            mote.placed = true;
        }
        let sway = Vec2::new((t * 0.9 + mote.phase).sin(), (t * 0.7 + mote.phase).cos()) * 3.0;
        let step = mote.drift;
        mote.at += (step + sway) * dt;
        mote.height -= mote.sink * dt;
        if mote.height < 0.5 {
            mote.height = mote.top;
        } else if mote.height > mote.top {
            mote.height = 0.5;
        }
        mote.at = wrapped(mote.at, centre, view * 0.5 + Vec2::splat(mote.margin));
        transform.translation = to_3d(mote.at, mote.height);
    }
}

/// `at`, brought back in on the other side when it is more than `half` out
/// from `centre`. As far in as it was out, so that specks stay spread out
/// when the view jumps rather than lining up along its edge.
fn wrapped(at: Vec2, centre: Vec2, half: Vec2) -> Vec2 {
    let from = at - centre;
    if from.abs().cmple(half).all() { at } else { centre + (from + half).rem_euclid(half * 2.0) - half }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specks_stay_spread_out_when_the_view_jumps() {
        let half = Vec2::new(100.0, 60.0);
        assert_eq!(wrapped(Vec2::new(99.0, -59.0), Vec2::ZERO, half), Vec2::new(99.0, -59.0));
        assert_eq!(wrapped(Vec2::new(103.0, 0.0), Vec2::ZERO, half), Vec2::new(-97.0, 0.0));
        let far = Vec2::new(5_000.0, -3_000.0);
        let landed = [-80.0, -10.0, 45.0].map(|x| wrapped(Vec2::new(x, x / 2.0), far, half) - far);
        for (i, a) in landed.iter().enumerate() {
            assert!(a.abs().cmple(half).all(), "{a} is out of view");
            assert!(landed[i + 1..].iter().all(|b| a.distance(*b) > 10.0), "{landed:?} bunched up");
        }
    }

    /// Each realm has its own air: snow, sand, embers, and in Kulzar ash
    /// falling with embers rising through it.
    #[test]
    fn every_realm_has_its_own_air() {
        assert_eq!(Air::of(GroundLook::SNOW), [Air::Snow]);
        assert_eq!(Air::of(GroundLook::DUNES), [Air::Sand]);
        assert_eq!(Air::of(GroundLook::WOODS), [Air::Flecks, Air::Embers]);
        assert_eq!(Air::of(GroundLook::MARSH), [Air::Fog, Air::Embers]);
        assert_eq!(Air::of(GroundLook::CALDERA), [Air::Ash, Air::Embers]);
        let wind = Vec2::new(0.8, 0.6);
        for seed in [1, 8, 15] {
            assert!(Air::Ash.motion(seed, wind).1 > 0.0, "ash falls");
            assert!(Air::Embers.motion(seed, wind).1 < 0.0, "embers rise");
            assert!(
                Air::Ash.motion(seed, wind).1 < Air::Snow.motion(seed, wind).1,
                "ash falls slower than snow"
            );
            let (drift, sink) = Air::Sand.motion(seed, wind);
            assert!(sink == 0.0 && drift.dot(wind) > 40.0, "sand streams along the wind");
        }
        assert!(Air::Sand.top() < Air::Snow.top() / 4.0, "sand keeps low");
    }
}
