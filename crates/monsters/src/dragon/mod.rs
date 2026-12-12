//! Elder dragons: the bosses of the `Dragon` pattern, Buzhan's true form,
//! whose last phase is a blizzard (`blizzard`), and Kulhan's, the Ash Lord,
//! who calls down ash meteors and floods the ground with lava (`ash`).
//!
//! Every number that matters for balance comes from the domain's
//! [`BossSpec`] and its [`DragonPattern`]; this module only adds pacing and
//! presentation. It is the AI of the `Dragon` boss pattern: a new pattern
//! gets a module of its own (see `BossPattern`).

mod ash;
mod attacks;
mod blizzard;
mod flight;
mod spawn;

pub(crate) use spawn::bring_in;

use bevy::prelude::*;
use emberbound_core::GameRng;
use emberbound_domain::bestiary::{BossSpec, DragonPattern};
use emberbound_domain::ports::RandomSource;

use crate::AiStep;
use crate::hero::hero_alive;

/// Seconds between charge passes.
const CHARGE_EVERY: (f32, f32) = (9.0, 12.0);
/// Seconds between reversals of the circling direction.
const REVERSE_EVERY: (f32, f32) = (3.0, 7.0);
/// Delay before an enraged dragon first calls for minions.
const FIRST_SUMMON_DELAY: f32 = 2.5;

/// What a dragon is doing right now.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Action {
    /// Closing in to the orbit distance and circling the hero.
    Orbit,
    /// Rearing back; breathes when `left` runs out.
    BreathWindup { left: f32 },
    /// Coiling up; charges when `left` runs out.
    ChargeWindup { left: f32 },
    /// Flying straight along `direction` for `left` more seconds.
    Charge { left: f32, direction: Vec2 },
}

/// A dragon's state machine and attack timers (all in seconds).
#[derive(Component, Debug, Clone)]
pub(crate) struct DragonBrain {
    spec: BossSpec,
    /// How it breathes and bursts: the spec's `Dragon` pattern.
    pattern: DragonPattern,
    action: Action,
    /// Set once health drops below the spec's enrage threshold.
    enraged: bool,
    /// `1.0` circles counter-clockwise, `-1.0` clockwise.
    orbit_side: f32,
    reverse_in: f32,
    breath_in: f32,
    charge_in: f32,
    nova_in: f32,
    /// Start angle of the next nova, rotated after each one.
    nova_angle: f32,
    summon_in: f32,
}

impl DragonBrain {
    fn new(spec: BossSpec, pattern: DragonPattern, rng: &mut GameRng) -> Self {
        Self {
            spec,
            pattern,
            action: Action::Orbit,
            enraged: false,
            orbit_side: if rng.chance(0.5) { 1.0 } else { -1.0 },
            reverse_in: rng.range(REVERSE_EVERY.0, REVERSE_EVERY.1),
            breath_in: pattern.breath_cooldown,
            charge_in: rng.range(CHARGE_EVERY.0, CHARGE_EVERY.1),
            nova_in: pattern.nova_cooldown * 0.5,
            nova_angle: 0.0,
            summon_in: FIRST_SUMMON_DELAY,
        }
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (
            attacks::enrage,
            flight::fly,
            attacks::nova,
            blizzard::rage,
            ash::rain,
            ash::flood,
            attacks::summon,
            flight::telegraph,
        )
            .chain()
            .run_if(hero_alive)
            .in_set(AiStep::Dragon),
    );
}

/// A headless app for driving dragon systems frame by frame.
#[cfg(test)]
pub(super) mod test_support {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::{CorePlugin, Dragon, Health, Player, SpawnProjectile, Terrain, Velocity};
    use emberbound_domain::bestiary::BossKind;
    use emberbound_domain::world;

    use super::*;

    /// Seconds per frame.
    pub const DT: f32 = 0.05;

    /// An app that runs `systems` every frame, with a hero at the origin.
    pub fn app<M>(systems: impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, M>) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(Terrain::Valley(world::generate(72, 72, &mut GameRng::new(3))))
            .insert_resource(GameRng::new(4))
            .init_resource::<crate::director::RunDirector>()
            .init_resource::<crate::route::Trail>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(DT)))
            .add_systems(Update, systems);
        app.world_mut().spawn((Player, Transform::default(), Health::full(100.0)));
        // The first update only starts the clock.
        app.update();
        app
    }

    /// The shipped Moss Wyrm's stats.
    pub fn moss_wyrm() -> BossSpec {
        emberbound_domain::bestiary::Bestiary::shipped().dragon(BossKind::MossWyrm)
    }

    /// The shipped Moss Wyrm's breath and novas.
    pub fn moss_wyrm_pattern() -> DragonPattern {
        let emberbound_domain::bestiary::BossPattern::Dragon(pattern) = moss_wyrm().pattern else {
            panic!("the Moss Wyrm is a dragon")
        };
        pattern
    }

    /// Spawns a Moss Wyrm at `position` whose brain `setup` adjusts.
    pub fn spawn_dragon(app: &mut App, position: Vec2, setup: impl FnOnce(&mut DragonBrain)) -> Entity {
        let kind = BossKind::MossWyrm;
        let mut brain = DragonBrain::new(moss_wyrm(), moss_wyrm_pattern(), &mut GameRng::new(5));
        // Quiet unless a test asks for something.
        brain.breath_in = 100.0;
        brain.charge_in = 100.0;
        brain.reverse_in = 100.0;
        brain.nova_in = 100.0;
        brain.summon_in = 100.0;
        setup(&mut brain);
        let spec = brain.spec;
        app.world_mut()
            .spawn((
                Dragon { kind, xp_reward: spec.xp_reward },
                Transform::from_translation(position.extend(0.0)),
                Health::full(spec.max_health),
                Velocity::default(),
                brain,
            ))
            .id()
    }

    pub fn brain(app: &App, dragon: Entity) -> DragonBrain {
        app.world().get::<DragonBrain>(dragon).unwrap().clone()
    }

    pub fn brain_mut(app: &mut App, dragon: Entity) -> Mut<'_, DragonBrain> {
        app.world_mut().get_mut::<DragonBrain>(dragon).unwrap()
    }

    pub fn velocity(app: &App, dragon: Entity) -> Vec2 {
        app.world().get::<Velocity>(dragon).unwrap().0
    }

    /// Projectiles written since the last call.
    pub fn shots(app: &mut App) -> Vec<SpawnProjectile> {
        app.world_mut().resource_mut::<Messages<SpawnProjectile>>().drain().collect()
    }
}
