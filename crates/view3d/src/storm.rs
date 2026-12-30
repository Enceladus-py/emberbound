//! What the weather (#608) puts in the air while it lasts: rain, driven snow,
//! sand on the wind, banks of mist, embers raining down. It thickens as the
//! weather gathers and thins as it dies down. A shared mesh and material for
//! all of it, like the realm's own air ([`crate::ambience`]), which moves it.

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use emberbound_core::{GameState, HeroState, PlayerProfile, RunStats, Tuning, ViewAngle};
use emberbound_domain::flight::Area;
use emberbound_domain::weather::WeatherKind;

use crate::ambience::{Mote, roll, soft_disc};
use crate::ground_direction;

/// The highest any of it falls from.
const TOP: f32 = 70.0;
/// How wide a bank of mist is, and how high it drifts.
const BANK: f32 = 34.0;
const BANK_HEIGHT: f32 = 4.0;

/// The weather's look: how many specks, the size of each, its colour at full
/// strength, how fast it is blown along the wind and how fast it falls.
struct Look {
    count: usize,
    size: Vec3,
    color: [f32; 4],
    blown: f32,
    falls: f32,
    top: f32,
}

fn look(kind: WeatherKind) -> Look {
    let (count, size, color, blown, falls, top) = match kind {
        WeatherKind::Thunderstorm => {
            (170, Vec3::new(0.9, 10.0, 0.9), [0.72, 0.82, 0.95, 0.5], 12.0, 170.0, TOP)
        }
        WeatherKind::Blizzard => (170, Vec3::splat(1.8), [1.0, 1.0, 1.0, 0.95], 95.0, 26.0, TOP),
        WeatherKind::Sandstorm => (150, Vec3::new(16.0, 1.0, 1.0), [0.98, 0.86, 0.6, 0.6], 170.0, 0.0, 26.0),
        WeatherKind::Mist => (14, Vec3::ONE, [0.8, 0.88, 0.84, 0.34], 6.0, 0.0, BANK_HEIGHT),
        WeatherKind::EmberRain => (80, Vec3::new(1.4, 4.0, 1.4), [1.0, 0.5, 0.16, 0.95], 10.0, 60.0, TOP),
    };
    Look { count, size, color, blown, falls, top }
}

/// What comes down, how hard (0 to 1), and the way across the ground it is
/// blown.
struct Falls {
    kind: WeatherKind,
    heading: Vec2,
    strength: f32,
}

/// The rain over a dragon's area in the ember vale, if it rains there.
fn rain(area: &Area) -> Option<Falls> {
    let blows = area.wind.map_or(Vec2::ZERO, |wind| wind.blows.into());
    let heading = ViewAngle::get().to_ground(blows).normalize_or_zero();
    (area.sky.rain > 0.0).then_some(Falls {
        kind: WeatherKind::Thunderstorm,
        heading,
        strength: area.sky.rain,
    })
}

/// One speck of the weather.
#[derive(Component, Debug)]
pub(crate) struct Speck;

/// Brings the weather's specks in, fades them with its strength and takes
/// them away when it is over. A run's last weather hangs on over the camp;
/// none of it comes down into the undercity. Each screen has specks of its
/// own, spread over its own view.
pub(crate) fn blow(
    (stats, hero, tuning): (Res<RunStats>, Res<HeroState>, Res<Tuning>),
    screen: Res<State<GameState>>,
    profile: Res<PlayerProfile>,
    specks: Query<(Entity, &MeshMaterial3d<StandardMaterial>), With<Speck>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    let now = match screen.get() {
        GameState::Undercity => None,
        // A dragon's area has its own, always the same.
        GameState::EmberVale => rain(tuning.bond.flight.area(hero.dragon)),
        _ => stats.weather.now.map(|now| Falls {
            kind: now.spec.kind,
            heading: now.heading.into(),
            strength: now.strength(),
        }),
    };
    let Some(now) = now else {
        for (speck, _) in &specks {
            commands.entity(speck).despawn();
        }
        return;
    };
    let look = look(now.kind);
    let [red, green, blue, alpha] = look.color;
    let color = Color::srgba(red, green, blue, alpha * now.strength);
    if let Some((_, material)) = specks.iter().next() {
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.base_color = color;
        }
        return;
    }
    let mist = now.kind == WeatherKind::Mist;
    let mesh = meshes.add(if mist {
        Plane3d::default().mesh().size(BANK * 2.0, BANK * 2.0).build()
    } else {
        Cuboid::from_size(look.size).into()
    });
    let material = materials.add(StandardMaterial {
        base_color: color,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        base_color_texture: mist.then(|| images.add(soft_disc())),
        ..default()
    });
    let screen = *screen.get();
    let count = if profile.settings.graphics.is_low() { look.count / 2 } else { look.count };
    commands.spawn_batch(
        (0..count as u32)
            .map(|i| speck(i, &now, &look, mist))
            .map(move |(mote, transform)| {
                (
                    Speck,
                    mote,
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    transform,
                    NotShadowCaster,
                    NotShadowReceiver,
                    DespawnOnExit(screen),
                )
            })
            .collect::<Vec<_>>(),
    );
}

/// Speck number `i`: how it moves, and how it is turned.
fn speck(i: u32, now: &Falls, look: &Look, mist: bool) -> (Mote, Transform) {
    let seed = i * 7 + 1_001;
    let wind = now.heading;
    let quick = 0.75 + roll(seed) * 0.5;
    let mote = Mote::new(
        seed,
        if mist { BANK_HEIGHT } else { 0.5 + roll(seed + 4) * (look.top - 0.5) },
        look.top,
        wind * look.blown * quick,
        look.falls * quick,
        if mist { BANK * 2.0 } else { 10.0 },
    );
    let turn = if now.kind == WeatherKind::Sandstorm {
        Quat::from_rotation_arc(Vec3::X, ground_direction(wind).normalize())
    } else {
        Quat::IDENTITY
    };
    let scale =
        if mist { Vec3::new(1.4 + roll(seed + 7), 1.0, 0.7 + roll(seed + 8) * 0.5) } else { Vec3::ONE };
    (mote, Transform::from_rotation(turn).with_scale(scale))
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::GameRng;
    use emberbound_domain::profile::{DragonId, RealmId};
    use emberbound_domain::weather::WeatherRules;

    use super::*;

    /// The weather a run ended in falls on the camp too, but never in the
    /// undercity, and each screen gets fresh specks rather than the last one's.
    #[test]
    fn no_weather_falls_in_the_undercity_and_the_camp_gets_its_own() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<GameState>()
            .init_resource::<RunStats>()
            .init_resource::<PlayerProfile>()
            .init_resource::<HeroState>()
            .init_resource::<Tuning>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .add_systems(PostUpdate, blow);
        let (rules, mut rng) = (WeatherRules::shipped(), GameRng::new(3));
        let mut stats = app.world_mut().resource_mut::<RunStats>();
        for dt in [rules.after.1, rules.lasts / 2.0] {
            stats.weather.step(dt, &rules, RealmId::Sunscar, None, false, &mut rng);
        }
        assert!(stats.weather.now.is_some());
        let mut specks = |screen: GameState| {
            app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
            app.update();
            let world = app.world_mut();
            world.query_filtered::<Entity, With<Speck>>().iter(world).collect::<Vec<_>>()
        };
        let run = specks(GameState::InRun);
        let camp = specks(GameState::Hearth);
        assert!(!run.is_empty());
        assert_eq!(camp.len(), run.len());
        assert!(camp.iter().all(|speck| !run.contains(speck)), "the run's specks stayed behind");
        assert!(specks(GameState::Undercity).is_empty(), "it rains under the ground");
        assert_eq!(specks(GameState::Hearth).len(), camp.len(), "back up the stairs it still falls");
    }

    /// Over the ember vale it rains where a dragon's area says so, and nowhere else.
    #[test]
    fn the_vale_has_the_rain_of_its_own_area() {
        let rules = Tuning::default().bond.flight.clone();
        for &dragon in DragonId::ALL {
            let area = rules.area(dragon);
            let falls = rain(area);
            assert_eq!(falls.is_some(), area.sky.rain > 0.0, "{dragon:?}");
            assert!(falls.is_none_or(|falls| falls.strength <= 1.0 && falls.heading.is_finite()));
        }
        assert!(rain(rules.area(DragonId::Volta)).is_some(), "no storm over the storm steppe");
    }

    #[test]
    fn rain_snow_and_embers_fall_and_the_sand_blows_level() {
        for kind in WeatherKind::ALL {
            let look = look(kind);
            assert_eq!(
                look.falls == 0.0,
                matches!(kind, WeatherKind::Sandstorm | WeatherKind::Mist),
                "{kind:?}"
            );
            assert!(look.count <= 170, "{kind:?} is too much for a phone");
        }
        assert!(look(WeatherKind::Sandstorm).blown > look(WeatherKind::Thunderstorm).blown);
    }
}
