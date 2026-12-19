//! `Behavior::Pack`: snow wolves hunt together. A pack arrives as one,
//! spreads out on a circle around the hero and runs round it; once every
//! wolf of the pack is close (or the pack has waited long enough), they all
//! rush in at once from their sides of the circle, then fall back to circle
//! again.
//!
//! Every wolf carries its pack's state ([`PackHunt`]). The members of a pack
//! are made on the same step with the same state, and every change to it
//! depends only on what the pack as a whole sees, so they stay in step
//! without one wolf leading the others.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use emberbound_core::{Monster, Tuning, Velocity};
use emberbound_domain::bestiary::Behavior;
use emberbound_domain::bestiary::ai::PackAi;

use super::Brain;
use super::steering::Detour;
use crate::hero::HeroPos;
use crate::route::Trail;

// How far beyond the circle (a share of its radius) a wolf still counts as
// close (`gather_reach`) and beyond which it follows the route in instead
// (`far_reach`), how long a pack waits for a straggler (`patience`, times
// its circling time), how fast its places run round the hero
// (`orbit_rate`, radians a second) and the distances over which a wolf
// eases into its place (`radial_ease` off the circle, `arc_ease` along it)
// are data: `ai.pack` in `assets/data/bestiary.ron`.

/// Where a pack is in its hunt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PackPhase {
    /// Circling the hero; `left` seconds of circling until the rush (the
    /// time runs only while the whole pack is close), `waited` seconds
    /// circled in all.
    Circle { left: f32, waited: f32 },
    /// Rushing in along `direction` (each wolf its own) for `left` seconds.
    Rush { left: f32, direction: Vec2 },
}

/// A snow wolf's part in its pack's hunt.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct PackHunt {
    /// The pack: the entity of its first member, alive or not.
    pub pack: Entity,
    /// This wolf's place on the circle, as an angle from the pack's.
    pub slot: f32,
    /// Seconds the pack has circled since it arrived: turns the places round.
    pub orbit: f32,
    pub phase: PackPhase,
}

impl PackHunt {
    /// A wolf that hunts alone (a pack of one), about to circle.
    pub fn alone(wolf: Entity, circle_time: f32) -> Self {
        Self {
            pack: wolf,
            slot: 0.0,
            orbit: 0.0,
            phase: PackPhase::Circle { left: circle_time, waited: 0.0 },
        }
    }

    /// The hunts of a pack of `members`, about to circle: their places are
    /// spread evenly round the hero, starting from `facing`, the angle from
    /// the hero at which the pack came in.
    pub fn pack(members: &[Entity], facing: f32, circle_time: f32) -> Vec<(Entity, Self)> {
        let Some(&first) = members.first() else { return Vec::new() };
        let share = TAU / members.len() as f32;
        members
            .iter()
            .enumerate()
            .map(|(index, &wolf)| {
                let hunt = Self {
                    pack: first,
                    slot: facing + share * index as f32,
                    ..Self::alone(wolf, circle_time)
                };
                (wolf, hunt)
            })
            .collect()
    }

    /// The angle from the hero of this wolf's place on the circle now, its
    /// places running round at `orbit_rate`.
    fn place(&self, orbit_rate: f32) -> f32 {
        self.slot + orbit_rate * self.orbit
    }
}

/// Unit-or-shorter heading for a wolf at `position` to reach, and keep, its
/// place on the circle of `radius` round `hero` at angle `place`: back onto
/// the circle and along it, never across the middle, easing in as `ai` says.
pub(crate) fn circle_heading(position: Vec2, hero: Vec2, radius: f32, place: f32, ai: &PackAi) -> Vec2 {
    let offset = position - hero;
    let distance = offset.length();
    let Some(out) = offset.try_normalize() else { return Vec2::from_angle(place) };
    let radial = out * ((radius - distance) / ai.radial_ease).clamp(-1.0, 1.0);
    let behind = (place - out.to_angle() + PI).rem_euclid(TAU) - PI;
    let along = out.perp() * (behind * radius / ai.arc_ease).clamp(-1.0, 1.0);
    (radial + along).clamp_length_max(1.0)
}

pub(super) fn hunt(
    time: Res<Time>,
    hero: HeroPos,
    trail: Res<Trail>,
    tuning: Res<Tuning>,
    mut wolves: Query<(&Transform, &Brain, &mut Detour, &mut PackHunt, &mut Velocity), With<Monster>>,
    mut gathered: Local<Vec<(Entity, bool)>>,
) {
    let dt = time.delta_secs();
    let hero_pos = hero.translation.truncate();
    let (ai, steering) = (&tuning.bestiary.ai.pack, &tuning.bestiary.ai.steering);

    // Which packs have every wolf close. The answer does not depend on the
    // order the wolves are visited in.
    gathered.clear();
    for (transform, brain, _, hunt, _) in &wolves {
        let Behavior::Pack { circle_distance, .. } = brain.behavior else { continue };
        let close = transform.translation.truncate().distance(hero_pos) <= circle_distance * ai.gather_reach;
        match gathered.iter_mut().find(|(pack, _)| *pack == hunt.pack) {
            Some((_, all_close)) => *all_close &= close,
            None => gathered.push((hunt.pack, close)),
        }
    }

    for (transform, brain, mut detour, mut hunt, mut velocity) in &mut wolves {
        let Behavior::Pack { circle_distance, circle_time, rush_speed, rush_time, .. } = brain.behavior
        else {
            continue;
        };
        let position = transform.translation.truncate();
        let ready = gathered.iter().any(|&(pack, all_close)| pack == hunt.pack && all_close);
        hunt.phase = match hunt.phase {
            PackPhase::Circle { left, waited } => {
                let left = if ready { left - dt } else { left };
                let waited = waited + dt;
                if left <= 0.0 || waited >= circle_time * ai.patience {
                    // Each wolf locks its line from its own side: they meet
                    // where the hero stood, so a step aside dodges them all.
                    let direction = (hero_pos - position).normalize_or_zero();
                    detour.rest();
                    velocity.0 = direction * rush_speed;
                    PackPhase::Rush { left: rush_time, direction }
                } else {
                    hunt.orbit += dt;
                    let heading = if position.distance(hero_pos) > circle_distance * ai.far_reach {
                        trail.heading(position, hero_pos)
                    } else {
                        circle_heading(position, hero_pos, circle_distance, hunt.place(ai.orbit_rate), ai)
                    };
                    let pace = heading.length();
                    let steered = detour.steer(
                        position,
                        heading.normalize_or_zero(),
                        brain.speed * pace * dt,
                        dt,
                        steering,
                    );
                    velocity.0 = steered * brain.speed * pace;
                    PackPhase::Circle { left, waited }
                }
            }
            PackPhase::Rush { left, .. } if left <= 0.0 => {
                velocity.0 = Vec2::ZERO;
                PackPhase::Circle { left: circle_time, waited: 0.0 }
            }
            PackPhase::Rush { left, direction } => {
                velocity.0 = direction * rush_speed;
                PackPhase::Rush { left: left - dt, direction }
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::Player;
    use emberbound_domain::bestiary::{Bestiary, MonsterKind};

    use super::*;

    const DT: f32 = 1.0 / 60.0;
    /// The shipped pack numbers.
    const AI: PackAi = PackAi {
        gather_reach: 1.35,
        far_reach: 1.8,
        patience: 3.0,
        orbit_rate: 0.7,
        radial_ease: 12.0,
        arc_ease: 18.0,
    };

    #[test]
    fn the_tests_play_the_shipped_pack_numbers() {
        assert_eq!(AI, Bestiary::shipped().ai.pack);
    }

    fn wolf_numbers() -> (f32, f32, f32, f32, f32) {
        let spec = Bestiary::shipped().monster(MonsterKind::SnowWolf, 1.0);
        let Behavior::Pack { circle_distance, circle_time, rush_speed, rush_time, .. } = spec.behavior else {
            panic!("snow wolves hunt in packs");
        };
        (spec.speed, circle_distance, circle_time, rush_speed, rush_time)
    }

    /// An app that runs the hunt and moves the wolves by their velocity,
    /// with the hero standing at the origin.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(DT)))
            .init_resource::<Trail>()
            .init_resource::<Tuning>()
            .add_systems(Update, (hunt, walk).chain());
        app.world_mut().spawn((Player, Transform::default()));
        // The first update only starts the clock.
        app.update();
        app
    }

    fn walk(time: Res<Time>, mut movers: Query<(&mut Transform, &Velocity)>) {
        for (mut transform, velocity) in &mut movers {
            transform.translation += (velocity.0 * time.delta_secs()).extend(0.0);
        }
    }

    /// A pack of wolves at `spots`, spawned together.
    fn pack(app: &mut App, spots: &[Vec2]) -> Vec<Entity> {
        let spec = Bestiary::shipped().monster(MonsterKind::SnowWolf, 1.0);
        let (_, _, circle_time, _, _) = wolf_numbers();
        let wolves: Vec<Entity> = spots
            .iter()
            .map(|spot| {
                let mut rng = emberbound_core::GameRng::new(1);
                app.world_mut()
                    .spawn((
                        Monster { kind: MonsterKind::SnowWolf, xp_reward: 1 },
                        Brain { behavior: spec.behavior, speed: spec.speed },
                        Detour::new(&mut rng),
                        Velocity::default(),
                        Transform::from_translation(spot.extend(0.0)),
                    ))
                    .id()
            })
            .collect();
        let facing = spots[0].to_angle();
        for (wolf, hunt) in PackHunt::pack(&wolves, facing, circle_time) {
            app.world_mut().entity_mut(wolf).insert(hunt);
        }
        wolves
    }

    fn hunt_of(app: &App, wolf: Entity) -> PackHunt {
        *app.world().get::<PackHunt>(wolf).unwrap()
    }

    fn position(app: &App, wolf: Entity) -> Vec2 {
        app.world().get::<Transform>(wolf).unwrap().translation.truncate()
    }

    fn rushing(app: &App, wolves: &[Entity]) -> Vec<bool> {
        wolves.iter().map(|&wolf| matches!(hunt_of(app, wolf).phase, PackPhase::Rush { .. })).collect()
    }

    #[test]
    fn a_pack_shares_one_hunt_with_its_places_spread_round_the_hero() {
        let mut world = World::new();
        let wolves: [Entity; 3] = std::array::from_fn(|_| world.spawn_empty().id());
        let hunts = PackHunt::pack(&wolves, 0.5, 2.0);
        assert_eq!(hunts.len(), 3);
        for (index, (wolf, hunt)) in hunts.iter().enumerate() {
            assert_eq!(*wolf, wolves[index]);
            assert_eq!(hunt.pack, wolves[0], "the pack is named for its first wolf");
            assert_eq!(hunt.phase, PackPhase::Circle { left: 2.0, waited: 0.0 });
            assert!((hunt.slot - (0.5 + TAU / 3.0 * index as f32)).abs() < 1e-5);
        }
        assert!(PackHunt::pack(&[], 0.0, 2.0).is_empty());
    }

    #[test]
    fn a_wolf_runs_round_the_circle_to_its_place_never_across_the_middle() {
        let hero = Vec2::new(10.0, -4.0);
        let radius = 70.0;
        // On the circle, its place a quarter turn ahead: it runs along the circle.
        let on = circle_heading(hero + Vec2::X * radius, hero, radius, PI / 2.0, &AI);
        assert!(on.y > 0.9 && on.x.abs() < 0.1, "{on}");
        // Its place right across the hero: it goes round, not through.
        let across = circle_heading(hero + Vec2::X * radius, hero, radius, PI - 0.01, &AI);
        assert!(across.x > -0.1, "never towards the hero: {across}");
        // Too close: back out. Too far: back in.
        assert!(circle_heading(hero + Vec2::X * 20.0, hero, radius, 0.0, &AI).x > 0.9);
        assert!(circle_heading(hero + Vec2::X * 120.0, hero, radius, 0.0, &AI).x < -0.9);
        // In its place it stands.
        assert!(
            circle_heading(hero + Vec2::from_angle(1.0) * radius, hero, radius, 1.0, &AI).length() < 1e-4
        );
    }

    #[test]
    fn the_pack_circles_then_rushes_in_together_from_its_sides() {
        let (_, radius, circle_time, rush_speed, rush_time) = wolf_numbers();
        let mut app = app();
        let wolves = pack(&mut app, &[Vec2::new(90.0, 0.0), Vec2::new(-80.0, 30.0), Vec2::new(10.0, -95.0)]);
        let mut first_rush = None;
        for step in 0..(circle_time * AI.patience / DT) as usize + 10 {
            app.update();
            let rushing = rushing(&app, &wolves);
            assert!(rushing.iter().all(|r| *r == rushing[0]), "step {step}: the pack split up: {rushing:?}");
            if rushing[0] {
                first_rush = Some(step);
                break;
            }
        }
        let first_rush = first_rush.expect("the pack never rushed");
        assert!(first_rush as f32 * DT >= circle_time - DT, "rushed after {} s", first_rush as f32 * DT);
        // Before the rush they held the circle, spread round the hero.
        let directions: Vec<Vec2> = wolves
            .iter()
            .map(|&wolf| match hunt_of(&app, wolf).phase {
                PackPhase::Rush { direction, .. } => direction,
                PackPhase::Circle { .. } => unreachable!(),
            })
            .collect();
        for (a, b) in [(0, 1), (1, 2), (0, 2)] {
            assert!(directions[a].dot(directions[b]) < 0.5, "they come from their own sides: {directions:?}");
        }
        for &wolf in &wolves {
            let distance = position(&app, wolf).length();
            assert!((distance - radius).abs() < radius * (AI.gather_reach - 1.0), "{distance} from the hero");
        }
        // They close in at rush speed, all at once, then fall back to circle.
        for &wolf in &wolves {
            assert!((app.world().get::<Velocity>(wolf).unwrap().0.length() - rush_speed).abs() < 1e-3);
        }
        let mut steps = 0;
        while rushing(&app, &wolves)[0] {
            app.update();
            steps += 1;
            let rushing = rushing(&app, &wolves);
            assert!(rushing.iter().all(|r| *r == rushing[0]), "the pack split up mid-rush: {rushing:?}");
            assert!(steps as f32 * DT <= rush_time + 2.0 * DT, "the rush never ends");
        }
        assert!(steps as f32 * DT >= rush_time - DT, "the rush ended after {steps} steps");
        for &wolf in &wolves {
            assert!(position(&app, wolf).length() < radius * 0.6, "the rush reached the hero");
            let PackPhase::Circle { left, waited } = hunt_of(&app, wolf).phase else { unreachable!() };
            assert!((left - circle_time).abs() <= DT * 1.01 && waited <= DT * 1.01, "{left} {waited}");
        }
    }

    #[test]
    fn a_pack_waits_for_its_straggler_but_not_for_ever() {
        let (_, radius, circle_time, _, _) = wolf_numbers();
        let mut app = app();
        let wolves = pack(&mut app, &[Vec2::new(radius, 0.0), Vec2::new(-radius, 0.0)]);
        // The second wolf is held far off (a pond, say) every step.
        let held = wolves[1];
        let mut rushed_at = None;
        for step in 0..(circle_time * AI.patience / DT) as usize + 10 {
            app.world_mut().get_mut::<Transform>(held).unwrap().translation =
                Vec3::new(-radius * 3.0, 0.0, 0.0);
            app.update();
            let rushing = rushing(&app, &wolves);
            assert_eq!(rushing[0], rushing[1], "step {step}");
            if rushing[0] {
                rushed_at = Some(step as f32 * DT);
                break;
            }
        }
        let rushed_at = rushed_at.expect("the pack waited for ever");
        assert!(rushed_at > circle_time * 2.0, "rushed after {rushed_at} s without its straggler");
        assert!(rushed_at <= circle_time * AI.patience + DT, "waited {rushed_at} s");
    }

    #[test]
    fn a_lone_wolf_hunts_as_a_pack_of_one() {
        let (_, _, circle_time, _, _) = wolf_numbers();
        let mut app = app();
        let wolves = pack(&mut app, &[Vec2::new(75.0, 0.0)]);
        let steps = (circle_time / DT) as usize + 3;
        for _ in 0..steps {
            app.update();
        }
        assert_eq!(rushing(&app, &wolves), [true]);
    }
}
