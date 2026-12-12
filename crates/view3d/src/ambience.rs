//! A little life in the air: embers rising through the woods, a light
//! snowfall over Buzkar, fine sand on the wind in Kumsar, over Sazkara's
//! bog the same few embers, all the brighter in the dark, and over Kulzar
//! ash falling slowly while embers rise from its lava. A few dozen specks,
//! one shared mesh and material for each kind, wrapped around the view as
//! it moves, so they cost almost nothing.

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use emberbound_core::ground::GroundLook;
use emberbound_core::{GameState, HeroState, MainCamera, PlayerProfile};

use crate::{main_view, to_3d};

/// How many specks are in the air at once.
const COUNT: usize = 30;
/// How many embers are in the air at once.
const EMBERS: usize = 6;
/// The highest a speck flies.
const TOP: f32 = 40.0;

/// One speck in the air.
#[derive(Component, Debug)]
pub(crate) struct Mote {
    /// Where it is over the 2D world, and how high.
    at: Vec2,
    height: f32,
    /// How it drifts each second, and how fast it sinks (below zero: it
    /// rises).
    drift: Vec2,
    sink: f32,
    /// Where it is in its sway.
    phase: f32,
    /// Whether it has been spread over the view yet.
    placed: bool,
}

/// A number in `[0, 1)` from a seed, steady and cheap.
fn roll(seed: u32) -> f32 {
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
    /// Fine sand on the wind, level with the ground.
    Sand,
    /// The game's own sparks, rising and glowing in the shade.
    Embers,
    /// Grey flakes of ash, falling slowly and swaying.
    Ash,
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
        } else {
            &[Self::Embers]
        }
    }

    /// Its colour and size.
    fn look(self) -> (Color, f32) {
        match self {
            Self::Snow => (Color::srgba(1.0, 1.0, 1.0, 0.9), 1.0),
            Self::Sand => (Color::srgba(0.94, 0.86, 0.65, 0.6), 0.6),
            Self::Embers => (Color::srgba(1.0, 0.56, 0.22, 0.9), 0.6),
            Self::Ash => (Color::srgba(0.64, 0.64, 0.68, 0.75), 0.8),
        }
    }

    /// How many are in the air at once. Embers are rare, so each one is
    /// noticed: a few on screen at once.
    fn count(self) -> usize {
        match self {
            Self::Embers => EMBERS,
            _ => COUNT,
        }
    }

    /// How a speck drifts each second, and how fast it sinks (below zero:
    /// it rises).
    fn motion(self, seed: u32) -> (Vec2, f32) {
        match self {
            Self::Snow => (Vec2::new(roll(seed) * 6.0 - 1.0, -2.0), 6.0 + roll(seed + 1) * 4.0),
            Self::Embers => {
                (Vec2::new(roll(seed) * 4.0 - 1.0, roll(seed + 1) * 2.0 - 1.0), -(2.0 + roll(seed + 6) * 3.0))
            }
            Self::Sand => (Vec2::new(roll(seed) * 8.0 - 4.0, roll(seed + 1) * 4.0 - 1.0), 0.0),
            Self::Ash => (Vec2::new(roll(seed) * 3.0 - 1.5, -1.0), 2.0 + roll(seed + 1) * 2.0),
        }
    }
}

/// Fills the air for the run's realm.
pub(crate) fn set_up(
    mut commands: Commands,
    hero: Res<HeroState>,
    profile: Res<PlayerProfile>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (kind, &air) in Air::of(GroundLook::of(hero.realm)).iter().enumerate() {
        let (color, size) = air.look();
        let mesh = meshes.add(Cuboid::from_length(size));
        let material = materials.add(StandardMaterial {
            base_color: color,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        // Half as many on Low graphics quality.
        let count = if profile.settings.graphics.is_low() { air.count() / 2 } else { air.count() };
        for i in 0..count {
            let seed = (kind * COUNT + i) as u32 * 7 + 1;
            let (drift, sink) = air.motion(seed);
            commands.spawn((
                Mote {
                    // Spread over the view on the first frame.
                    at: Vec2::new(roll(seed + 2) - 0.5, roll(seed + 3) - 0.5),
                    height: 4.0 + roll(seed + 4) * (TOP - 4.0),
                    drift,
                    sink,
                    phase: roll(seed + 5) * std::f32::consts::TAU,
                    placed: false,
                },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                NotShadowCaster,
                NotShadowReceiver,
                DespawnOnExit(GameState::InRun),
            ));
        }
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
    let (centre, view) = main_view(main);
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
            mote.height = TOP;
        } else if mote.height > TOP {
            mote.height = 0.5;
        }
        // Out of view on one side: back in on the other.
        let half = view * 0.5 + Vec2::splat(8.0);
        let from = mote.at - centre;
        if from.x.abs() > half.x {
            mote.at.x = centre.x - from.x.signum() * (half.x - 1.0);
        }
        if from.y.abs() > half.y {
            mote.at.y = centre.y - from.y.signum() * (half.y - 1.0);
        }
        transform.translation = to_3d(mote.at, mote.height);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each realm has its own air: snow, sand, embers, and in Kulzar ash
    /// falling with embers rising through it.
    #[test]
    fn every_realm_has_its_own_air() {
        assert_eq!(Air::of(GroundLook::SNOW), [Air::Snow]);
        assert_eq!(Air::of(GroundLook::DUNES), [Air::Sand]);
        assert_eq!(Air::of(GroundLook::WOODS), [Air::Embers]);
        assert_eq!(Air::of(GroundLook::MARSH), [Air::Embers]);
        assert_eq!(Air::of(GroundLook::CALDERA), [Air::Ash, Air::Embers]);
        for seed in [1, 8, 15] {
            assert!(Air::Ash.motion(seed).1 > 0.0, "ash falls");
            assert!(Air::Embers.motion(seed).1 < 0.0, "embers rise");
            assert!(Air::Ash.motion(seed).1 < Air::Snow.motion(seed).1, "ash falls slower than snow");
        }
    }
}
