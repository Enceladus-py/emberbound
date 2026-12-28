//! The hero's bonded dragon (Cinder, or the dragon friend picked): hovers at
//! their side, breathes at the horde (Cinder's fire bolts, Rime's chilling
//! ice shards, Volta's leaping lightning, Mossback's blooming spores, Umbra's cursing bolts,
//! Aurelion's sweeping beam) and grows as the hero levels up. The Wyrmcaller's dragon
//! starts a growth stage ahead, her Rally has it attack twice as fast for a
//! while, and her Dragon Whistle has it attack more often (`dragon_haste`).

use bevy::prelude::*;
use emberbound_core::{
    Announce, Body, Companion, Dragon, DragonCharge, Facing, FxKind, FxRequest, GameState, Heading, Health,
    HeroState, Interpolated, Invulnerable, Language, Player, RideTurned, Riding, RunStats, ShotFlight,
    SignatureUsed, SpawnProjectile, SpriteAnim, SpriteId, SpriteLibrary, Team, Terrain, Tuning,
    breath_sprite, companion_sprite, layer,
};
use emberbound_domain::combat::AttackProfile;
use emberbound_domain::companion::{CompanionSpec, GrowthStage};
use emberbound_domain::lexicon::{Key, fill, text};
use emberbound_domain::math;
use emberbound_domain::ride::{Ride, RideEvent};
use emberbound_domain::roster::Signature;
use emberbound_domain::world::{FlowField, TileSource, WorldMap};

use crate::beam::Sweep;

// Where the dragon flies (its spawn offset, resting place, wander, spring
// and hover) and how it grows (bolts, damage and sight by stage) are data:
// `flight` and `growth` in `assets/data/dragons.ron`
// (`emberbound_domain::companion::{Flight, Growth}`). Its breath leaves
// from where it hovers, so they change a run. What is left here only
// changes how it looks.

const COMPANION_FPS: f32 = 6.0;
/// Drawn above every y-sorted actor because it flies.
const COMPANION_Z: f32 = layer::PROJECTILE - 1.0;
/// Below this speed over the ground it looks where the hero does, not where
/// it goes: well over the drift of its hovering beside them (about 12).
const TURN_SPEED: f32 = 25.0;
/// Seconds it draws its head back before a breath, and holds its jaws open after.
const DRAWS_BREATH: f32 = 0.16;
const BREATHES: f32 = 0.24;
/// The frames of those in a facing, after its flight's.
const DRAWING_FRAME: usize = 6;
const BREATHING_FRAME: usize = 7;
const SHADOW_SCALE: f32 = 0.7;
/// The warm glow a rallied dragon is drawn in.
pub(crate) const RALLY_TINT: Color = Color::srgb(1.0, 0.82, 0.45);

/// Private flight state of the companion.
#[derive(Component)]
pub struct Flight {
    stage: GrowthStage,
    /// Point on the ground it hovers above; the sprite is drawn higher.
    ground: Vec2,
    velocity: Vec2,
    /// Seconds until the next volley.
    cooldown: f32,
    /// Seconds the Wyrmcaller's Rally still lasts (0: not rallied).
    rally: f32,
    /// Whether it carries the hero (#591), where the hero stood a step ago,
    /// and how far from under them it still is.
    ride: Ride,
    hero_was: Option<Vec2>,
    seat: Vec2,
    /// How far the hero went in the last step.
    hero_moved: Vec2,
    /// Where it looks, on the ground.
    looks: Vec2,
    /// Whether a foe is in sight, and the seconds since it last breathed at one.
    hunts: bool,
    since_breath: f32,
    /// Breaths taken this run, for the HUD's charge ring ([`show_charge`]).
    breaths: u32,
}

/// What its look follows ([`crate::feast`]).
impl Flight {
    pub(crate) fn stage(&self) -> GrowthStage {
        self.stage
    }

    pub(crate) fn rallied(&self) -> bool {
        self.rally > 0.0
    }

    pub(crate) fn carries(&self) -> bool {
        self.ride.riding()
    }

    /// Where it looks, on the ground.
    pub(crate) fn looks(&self) -> Vec2 {
        self.looks
    }

    /// The frame of its breath it shows, if it is at one: its head drawn back
    /// as the next comes up, then its jaws open as it goes out.
    pub(crate) fn breath_frame(&self) -> Option<usize> {
        if self.since_breath < BREATHES {
            Some(BREATHING_FRAME)
        } else {
            (self.hunts && self.cooldown < DRAWS_BREATH).then_some(DRAWING_FRAME)
        }
    }

    #[cfg(test)]
    pub(crate) fn set_stage(&mut self, stage: GrowthStage) {
        self.stage = stage;
    }
}

/// The companion's shadow, kept on the ground while the body bobs. Its
/// offset below the body is set each gameplay step and, like the body's
/// [`Interpolated`] position, drawn blended between steps by [`place_shadow`].
#[derive(Component, Debug, Clone, Copy)]
pub struct CompanionShadow {
    /// Offset below the body (local `y`) before the latest step.
    previous: f32,
    /// Offset below the body after the latest step.
    current: f32,
}

impl CompanionShadow {
    fn at(offset: f32) -> Self {
        Self { previous: offset, current: offset }
    }
}

pub fn spawn(
    terrain: Res<Terrain>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    mut commands: Commands,
) {
    let (flight, growth) = (&tuning.companions.flight, &tuning.companions.growth);
    let stage = growth.stage_for(hero_state.hero, hero_state.progress.level());
    let ground = Vec2::from(terrain.tiles().spawn_point()) + Vec2::from(flight.spawn_offset);
    let hover_height = flight.hover_height;
    commands.spawn((
        Companion,
        library.animated(companion_sprite(hero_state.dragon, stage), COMPANION_FPS),
        Transform::from_translation((ground + Vec2::Y * hover_height).extend(COMPANION_Z)),
        Flight {
            stage,
            ground,
            velocity: Vec2::ZERO,
            cooldown: hero_state.stats.companion_cooldown,
            rally: 0.0,
            ride: Ride::default(),
            hero_was: None,
            seat: Vec2::ZERO,
            hero_moved: Vec2::ZERO,
            looks: Vec2::X,
            hunts: false,
            since_breath: f32::INFINITY,
            breaths: 0,
        },
        Heading::default(),
        Interpolated::default(),
        DespawnOnExit(GameState::InRun),
        children![(
            CompanionShadow::at(-hover_height),
            library.sprite(SpriteId::Shadow),
            // Local to the parent: back down on the ground, in the shadow layer.
            Transform::from_xyz(0.0, -hover_height, layer::SHADOW - COMPANION_Z).with_scale(Vec3::new(
                SHADOW_SCALE,
                SHADOW_SCALE,
                1.0
            )),
        )],
    ));
}

/// Switches to the next growth stage once the hero's level calls for it.
pub fn grow(
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    language: Res<Language>,
    mut companion: Single<(&Transform, &mut Sprite, &mut SpriteAnim, &mut Flight), With<Companion>>,
    mut announce: MessageWriter<Announce>,
    mut fx: MessageWriter<FxRequest>,
) {
    let growth = &tuning.companions.growth;
    let stage = growth.stage_for(hero_state.hero, hero_state.progress.level());
    let (transform, sprite, anim, flight) = &mut *companion;
    if flight.stage == stage {
        return;
    }
    flight.stage = stage;
    library.switch(sprite, anim, companion_sprite(hero_state.dragon, stage));
    announce.write(Announce {
        title: fill(language.0, Key::CompanionGrows, &[&text(language.0, Key::Companion(hero_state.dragon))]),
        subtitle: fill(
            language.0,
            Key::CompanionVolley(hero_state.dragon.breath()),
            &[&text(language.0, Key::GrowthStage(stage)), &growth.bolts(stage)],
        ),
    });
    fx.write(FxRequest::at(FxKind::EmberBurst, transform.translation.truncate()));
}

/// The Wyrmcaller's Rally: for its `seconds` (`heroes.ron`) the dragon
/// attacks its `haste` times as fast (counted down in [`aim_and_fire`]). A
/// new Rally while one holds starts it afresh.
pub fn rally(
    tuning: Res<Tuning>,
    mut used: MessageReader<SignatureUsed>,
    mut companion: Single<(&Transform, &mut Flight), With<Companion>>,
    mut fx: MessageWriter<FxRequest>,
) {
    let (transform, flight) = &mut *companion;
    for used in used.read() {
        if used.signature != Signature::Rally {
            continue;
        }
        let Some(rally) = tuning.roster.rally() else { continue };
        flight.rally = rally.seconds;
        fx.write(FxRequest::at(FxKind::EmberBurst, transform.translation.truncate()));
    }
}

/// Tells the HUD how far the next breath has charged and how many have
/// been taken ([`DragonCharge`]). Presentation only: it reads the flight
/// and writes nothing the gameplay step reads.
pub fn show_charge(
    hero: Res<HeroState>,
    companion: Single<&Flight, With<Companion>>,
    mut charge: ResMut<DragonCharge>,
) {
    let full = hero.stats.companion_cooldown;
    let charged = if full > 0.0 { (1.0 - companion.cooldown / full).clamp(0.0, 1.0) } else { 1.0 };
    let wanted = DragonCharge { charged, breaths: companion.breaths, rallied: companion.rally > 0.0 };
    if *charge != wanted {
        *charge = wanted;
    }
}

/// Steps of its flight the carrying dragon looks ahead, to climb in time.
/// Looks only.
const LOOK_AHEAD: f32 = 10.0;
/// Ground to be set down on goes on for at least this many tiles.
const LEADS_ON: i32 = 14;

/// Whether a walker at `from` can get [`LEADS_ON`] tiles away.
fn leads_on(tiles: &dyn TileSource, from: Vec2) -> bool {
    let (x, y) = WorldMap::tile_coords(from.x, from.y);
    let ways = FlowField::around(tiles, (x, y), LEADS_ON);
    (-LEADS_ON..=LEADS_ON).any(|along| {
        [(along, LEADS_ON), (along, -LEADS_ON), (LEADS_ON, along), (-LEADS_ON, along)]
            .iter()
            .any(|(dx, dy)| ways.steps(x + dx, y + dy).is_some())
    })
}

/// Picks the hero up once they have run one way long enough, and sets them
/// down again ([`emberbound_domain::ride`], #591). A hatchling is too small to
/// carry anyone, and while a boss is out the dragon friend fights.
pub fn carry(
    time: Res<Time>,
    run: Res<RunStats>,
    tuning: Res<Tuning>,
    hero_state: Res<HeroState>,
    language: Res<Language>,
    terrain: Res<Terrain>,
    mut hero: Single<
        (Entity, &Transform, &Health, Option<&Body>, Option<&mut Riding>),
        (With<Player>, Without<Companion>),
    >,
    bosses: Query<(), With<Dragon>>,
    mut flight: Single<&mut Flight, With<Companion>>,
    mut turned: MessageWriter<RideTurned>,
    mut announce: MessageWriter<Announce>,
    mut commands: Commands,
) {
    let (entity, at, health, body, riding) = &mut *hero;
    let position = at.translation.truncate();
    let moved = position - flight.hero_was.replace(position).unwrap_or(position);
    flight.hero_moved = moved;
    let able = flight.stage > GrowthStage::Hatchling && bosses.is_empty() && !health.is_dead();
    let rules = &tuning.progression.ride;
    let tiles = terrain.tiles();
    let radius = body.map_or(0.0, |body| body.radius);
    let fits = |at: Vec2| tiles.is_walkable_at(at.x, at.y, radius);
    // Ground to be set down on leads somewhere: no clearing shut in by trees,
    // no molten bank.
    let ground = || {
        fits(position)
            && !crate::lava::scorches(&tuning, &hero_state, &terrain, position)
            && leads_on(tiles, position)
    };
    let event = flight.ride.step(time.delta_secs(), moved.into(), able, ground, rules);
    if let Some(riding) = riding {
        let ahead = position + moved * LOOK_AHEAD;
        let now =
            Riding { onward: flight.ride.onward().map(Vec2::from), over: !fits(position) || !fits(ahead) };
        if **riding != now {
            **riding = now;
        }
    }
    let Some(event) = event else { return };
    if event == RideEvent::Mounted {
        flight.seat = flight.ground - position;
        commands.entity(*entity).insert(Riding::default());
        // The first time in a run it says how.
        if run.rides == 0 {
            announce.write(Announce {
                title: text(language.0, Key::RideBegins).into(),
                subtitle: fill(
                    language.0,
                    Key::RideHint,
                    &[&text(language.0, Key::Companion(hero_state.dragon))],
                ),
            });
        }
    } else {
        commands.entity(*entity).remove::<Riding>();
    }
    turned.write(RideTurned { event, position });
}

/// Springs towards a wandering point behind the hero and hovers above it.
pub fn follow(
    time: Res<Time>,
    run: Res<RunStats>,
    tuning: Res<Tuning>,
    hero: Single<(&Transform, &Facing), (With<Player>, Without<Companion>)>,
    mut companion: Single<(&mut Transform, &mut Flight), With<Companion>>,
    mut shadow: Single<(&mut Transform, &mut CompanionShadow), (Without<Companion>, Without<Player>)>,
) {
    let dt = time.delta_secs();
    // The run's own clock: the app's counts time on menus too, so the
    // wander would depend on how long the player took to press Play.
    let t = run.elapsed;
    let (hero_transform, facing) = *hero;
    let (transform, flight) = &mut *companion;
    let path = &tuning.companions.flight;

    if flight.ride.riding() {
        // Under the hero, wherever they steer.
        let ride = &tuning.progression.ride;
        // The hero goes on in this step after it, as far as in the last.
        let under = hero_transform.translation.truncate() + flight.hero_moved;
        flight.seat *= (1.0 - dt / ride.swoop).max(0.0);
        let ground = under + flight.seat;
        flight.velocity = (ground - flight.ground) / dt.max(f32::EPSILON);
        flight.ground = ground;
        transform.translation = (ground + Vec2::Y * ride.hover).extend(COMPANION_Z);
        let (shadow_transform, offset) = &mut *shadow;
        offset.previous = offset.current;
        offset.current = -ride.hover - path.side_height;
        shadow_transform.translation.y = offset.current;
        return;
    }

    // Stay behind the hero's back; a figure-eight (x at half the frequency
    // of y) keeps it from ever sitting still.
    let side = if facing.x >= 0.0 { -1.0 } else { 1.0 };
    let wander = Vec2::new(math::sin(t * path.wander_speed), math::sin(t * path.wander_speed * 2.0))
        * Vec2::from(path.wander);
    let goal = hero_transform.translation.truncate()
        + Vec2::new(side * path.side_distance, path.side_height)
        + wander;

    let acceleration = (goal - flight.ground) * path.spring_stiffness - flight.velocity * path.spring_damping;
    flight.velocity += acceleration * dt;
    let step = flight.velocity * dt;
    flight.ground += step;

    let hover = path.hover_height + math::sin(t * path.hover_bob_speed) * path.hover_bob;
    transform.translation = (flight.ground + Vec2::Y * hover).extend(COMPANION_Z);
    let (shadow_transform, offset) = &mut *shadow;
    offset.previous = offset.current;
    offset.current = -hover;
    shadow_transform.translation.y = -hover;
}

/// Draws the shadow's offset part of the way into the latest step, in step
/// with the body it hangs from.
pub fn place_shadow(time: Res<Time<Fixed>>, mut shadow: Single<(&mut Transform, &CompanionShadow)>) {
    let (transform, offset) = &mut *shadow;
    let y = offset.previous + (offset.current - offset.previous) * time.overstep_fraction();
    if transform.translation.y != y {
        transform.translation.y = y;
    }
}

/// How a dragon's bolts fly: leaping on (Volta's lightning), blooming where
/// they land (Mossback's spores) or straight.
fn breath_flight(breath: &CompanionSpec) -> ShotFlight {
    if let Some(chain) = breath.chain {
        ShotFlight::Chain { leaps: chain.leaps, range: chain.range }
    } else if let Some(bloom) = breath.bloom {
        ShotFlight::Bloom(bloom)
    } else {
        ShotFlight::Straight
    }
}

/// Looks at the nearest enemy in sight (or along its travel) and spits a
/// volley at it whenever the cooldown allows.
pub fn aim_and_fire(
    time: Res<Time>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    run: Res<RunStats>,
    hero_facing: Single<&Facing, With<Player>>,
    mut companion: Single<(&Transform, &mut Flight), With<Companion>>,
    // A burrowed sand wurm can't be hurt, so the dragon friend doesn't waste breath on its mound.
    horde: Query<(&Transform, &Team, &Health), (Without<Companion>, Without<Invulnerable>)>,
    mut shots: MessageWriter<SpawnProjectile>,
    library: Res<SpriteLibrary>,
    mut commands: Commands,
) {
    let (transform, flight) = &mut *companion;
    let dt = time.delta_secs();
    // A Rally makes the cooldown run out faster while it lasts, and a
    // companion weapon (the Dragon Whistle) while it is held.
    let rally = match tuning.roster.rally() {
        Some(rally) if flight.rally > 0.0 => rally.haste,
        _ => 1.0,
    };
    let (hero, weapon) = tuning.roster.resolve(hero_state.hero, hero_state.weapon);
    // What it ate (#567) changes how it breathes.
    let power = tuning.hunt.power(&run.hunt.held);
    let haste = rally
        * tuning.roster.specs(hero, weapon).1.dragon_haste_factor()
        * power.haste
        * run.wishes.now().breath;
    flight.rally = (flight.rally - dt).max(0.0);
    flight.cooldown = (flight.cooldown - dt * haste).max(0.0);
    flight.since_breath += dt;

    let muzzle = transform.translation.truncate();
    let growth = &tuning.companions.growth;
    let sight = growth.sight(flight.stage);
    let nearest = horde
        .iter()
        .filter(|(_, team, health)| **team == Team::Horde && !health.is_dead())
        .map(|(target, ..)| target.translation.truncate() - muzzle)
        .filter(|offset| offset.length() <= sight)
        .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));

    flight.hunts = nearest.is_some();
    // Looks at its target; carrying the hero or with none in sight, the way
    // it goes; and hovering, where the hero looks.
    flight.looks = match nearest {
        Some(offset) if !flight.ride.riding() => offset,
        _ if flight.velocity.length() > TURN_SPEED => flight.velocity,
        _ => hero_facing.0,
    };
    let Some(offset) = nearest else { return };
    if flight.cooldown > 0.0 {
        return;
    }

    let stats = &hero_state.stats;
    // How the bolts fly comes from the dragon in play (`dragons.ron`).
    let (breath, more_bolts) = power.in_breath(tuning.companions.spec(hero_state.dragon));
    flight.cooldown = stats.companion_cooldown;
    flight.breaths = flight.breaths.wrapping_add(1);
    flight.since_breath = 0.0;
    let aim = offset.normalize_or(Vec2::X);
    let bolts = growth.bolts(flight.stage) + more_bolts;
    let damage = stats.companion_damage * growth.damage(flight.stage) * power.damage;
    let attack = AttackProfile { dragon_blow: true, ..AttackProfile::flat(damage, breath.knockback) };
    if let Some(beam) = breath.beam {
        // A radiant breath sweeps a beam in place of bolts, wider as it grows.
        crate::beam::kindle(&mut commands, &library, Sweep::new(muzzle, aim, beam, bolts, attack));
        return;
    }
    for bolt in 0..bolts {
        let fan = (bolt as f32 - (bolts - 1) as f32 * 0.5) * breath.spread;
        shots.write(SpawnProjectile {
            team: Team::Hero,
            sprite: breath_sprite(hero_state.dragon),
            position: muzzle,
            velocity: Vec2::from_angle(fan).rotate(aim) * breath.bolt_speed,
            attack,
            radius: breath.bolt_radius,
            lifetime: breath.bolt_lifetime,
            pierce: breath.pierce + stats.companion_pierce + power.pierce,
            flight: breath_flight(&breath),
            chill: breath.chill,
            curse: breath.curse,
        });
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::ecs::system::{RunSystemOnce, ScheduleSystem};
    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::CorePlugin;

    use super::*;
    use emberbound_domain::bestiary::BossKind;
    use emberbound_domain::profile::{DragonId, HeroId};
    use emberbound_domain::roster::Roster;

    use emberbound_domain::world::{TILE_SIZE, Tile};

    /// Seconds per frame.
    const DT: f32 = 0.05;

    /// An app running `systems`, with the hero and Cinder spawned.
    fn app<M>(systems: impl IntoScheduleConfigs<ScheduleSystem, M>) -> (App, Entity, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            // Filled for the HUD by the view plugin's `show_charge`.
            .init_resource::<DragonCharge>()
            .init_resource::<crate::feast::Feast>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(DT)))
            .add_systems(Update, systems);
        let start = Vec2::from(app.world().resource::<Terrain>().tiles().spawn_point());
        let hero = app
            .world_mut()
            .spawn((Player, Transform::from_translation(start.extend(0.0)), Facing(Vec2::X)))
            .id();
        app.world_mut().run_system_once(spawn).unwrap();
        let cinder = app.world_mut().query_filtered::<Entity, With<Companion>>().single(app.world()).unwrap();
        // The first update only starts the clock.
        app.update();
        (app, hero, cinder)
    }

    fn flight(app: &mut App, cinder: Entity) -> Mut<'_, Flight> {
        app.world_mut().get_mut::<Flight>(cinder).unwrap()
    }

    fn muzzle(app: &App, cinder: Entity) -> Vec2 {
        app.world().get::<Transform>(cinder).unwrap().translation.truncate()
    }

    fn spawn_actor(app: &mut App, position: Vec2, team: Team, alive: bool) -> Entity {
        let mut health = Health::full(10.0);
        if !alive {
            health.damage(100.0);
        }
        app.world_mut().spawn((Transform::from_translation(position.extend(0.0)), team, health)).id()
    }

    fn shots(app: &mut App) -> Vec<SpawnProjectile> {
        app.world_mut().resource_mut::<Messages<SpawnProjectile>>().drain().collect()
    }

    fn announcements(app: &mut App) -> usize {
        app.world_mut().resource_mut::<Messages<Announce>>().drain().count()
    }

    fn level_to(app: &mut App, level: u32) {
        let mut hero_state = app.world_mut().resource_mut::<HeroState>();
        while hero_state.progress.level() < level {
            let needed = hero_state.progress.xp_to_next();
            hero_state.progress.add_xp(needed);
        }
    }

    /// Runs the hero east for `frames`; whether the dragon carries them after.
    fn run_east(app: &mut App, hero: Entity, frames: u32) -> bool {
        for _ in 0..frames {
            app.world_mut().get_mut::<Transform>(hero).unwrap().translation.x += 80.0 * DT;
            app.update();
        }
        app.world().get::<Riding>(hero).is_some()
    }

    #[test]
    fn a_grown_dragon_comes_under_a_running_hero_until_a_boss() {
        let (mut app, hero, cinder) = app((carry, follow).chain());
        let meadow = WorldMap::from_tiles(400, 60, vec![Tile::Grass; 400 * 60]);
        app.insert_resource(Terrain::Valley(meadow));
        let start = Vec3::new(30.0 * TILE_SIZE, 30.0 * TILE_SIZE, 0.0);
        app.world_mut().entity_mut(hero).insert((Health::full(10.0), Transform::from_translation(start)));
        assert!(!run_east(&mut app, hero, 80), "a hatchling is too small");
        flight(&mut app, cinder).set_stage(GrowthStage::Fledgling);
        assert!(run_east(&mut app, hero, 20));
        let apart = muzzle(&app, cinder) - muzzle(&app, hero);
        assert!(apart.length() < 8.0, "it flies under the hero: {apart}");

        let boss = app.world_mut().spawn(Dragon { kind: BossKind::MossWyrm, xp_reward: 1 }).id();
        assert!(!run_east(&mut app, hero, 80), "it fights the boss");
        app.world_mut().despawn(boss);
        assert!(!run_east(&mut app, hero, 40), "it rests after a ride");
    }

    #[test]
    fn over_a_lake_it_flies_on_to_the_shore_and_over_a_clearing_shut_in_too() {
        let (mut app, hero, cinder) = app((carry, follow).chain());
        // Grass to column 40, a lake to 60 with an islet at 48, grass beyond.
        let tile = |x: u32| if (40..60).contains(&x) && x != 48 { Tile::Water } else { Tile::Grass };
        let lake = WorldMap::from_tiles(120, 60, (0..120 * 60).map(|i| tile(i % 120)).collect());
        // The islet runs the height of the map, so close it off.
        let mut tiles: Vec<Tile> = (0..120 * 60).map(|i| tile(i % 120)).collect();
        for y in (0..60).filter(|y| !(28..33).contains(y)) {
            tiles[y * 120 + 48] = Tile::Water;
        }
        assert!(leads_on(&lake, Vec2::new(30.5, 30.5) * TILE_SIZE));
        app.insert_resource(Terrain::Valley(WorldMap::from_tiles(120, 60, tiles)));
        app.world_mut().entity_mut(hero).insert((Health::full(10.0), Body { radius: 5.0, walks: true }));
        app.world_mut().get_mut::<Transform>(hero).unwrap().translation =
            (Vec2::new(24.5, 30.5) * TILE_SIZE).extend(0.0);
        flight(&mut app, cinder).set_stage(GrowthStage::Fledgling);
        let column = |app: &App| app.world().get::<Transform>(hero).unwrap().translation.x / TILE_SIZE;
        while column(&app) < 42.0 {
            run_east(&mut app, hero, 1);
        }
        let riding = |app: &App| app.world().get::<Riding>(hero).copied();
        assert!(riding(&app).is_some_and(|riding| riding.over && riding.onward.is_none()));
        // The player lets go above the water.
        for _ in 0..10 {
            app.update();
        }
        assert_eq!(riding(&app).unwrap().onward, Some(Vec2::X));
        while column(&app) < 59.5 {
            assert!(run_east(&mut app, hero, 1), "down at column {}", column(&app));
        }
        assert!(!run_east(&mut app, hero, 6), "on the far shore");
    }

    /// Hovering beside a hero who stands still, it looks where they look and
    /// doesn't turn round with its drift; flying after them, where it goes.
    #[test]
    fn hovering_it_looks_where_the_hero_does() {
        let (mut app, hero, cinder) = app((follow, aim_and_fire).chain());
        // The run's clock, which its wander goes by.
        app.add_systems(PreUpdate, |mut run: ResMut<RunStats>| run.elapsed += DT);
        for _ in 0..60 {
            app.update();
        }
        for _ in 0..200 {
            app.update();
            assert_eq!(flight(&mut app, cinder).looks, Vec2::X);
        }
        app.world_mut().get_mut::<Facing>(hero).unwrap().0 = Vec2::NEG_Y;
        for _ in 0..30 {
            app.world_mut().get_mut::<Transform>(hero).unwrap().translation.y += 80.0 * DT;
            app.update();
        }
        let looks = flight(&mut app, cinder).looks.normalize();
        assert!(looks.y > 0.9, "it looks where it flies: {looks}");
    }

    /// It turns to its foe on the screen, draws its head back before a breath
    /// and opens its jaws with it, then flies on.
    #[test]
    fn it_turns_to_its_foe_and_shows_its_breath() {
        let (mut app, _, cinder) = app((aim_and_fire, crate::feast::show).chain());
        app.init_resource::<crate::feast::Feast>();
        let at = muzzle(&app, cinder);
        // Left on the screen, however the world is turned.
        let left = emberbound_core::ViewAngle::get().to_ground(Vec2::NEG_X).normalize();
        spawn_actor(&mut app, at + left * 20.0, Team::Horde, true);
        flight(&mut app, cinder).cooldown = 1.0;
        let per = DRAWING_FRAME + 2;
        let mut seen = Vec::new();
        for _ in 0..40 {
            app.update();
            let sprite = app.world().get::<Sprite>(cinder).unwrap();
            seen.push((sprite.texture_atlas.as_ref().unwrap().index, shots(&mut app).len()));
        }
        assert!(seen[20..].iter().all(|(index, _)| index / per == 6), "it looks west: {seen:?}");
        let fired = seen.iter().position(|&(_, shots)| shots > 0).expect("it breathes");
        assert_eq!(seen[fired].0 % per, BREATHING_FRAME, "{seen:?}");
        assert_eq!(seen[fired - 1].0 % per, DRAWING_FRAME, "{seen:?}");
        assert!(seen[fired..].iter().any(|(index, _)| index % per < DRAWING_FRAME), "it flies on: {seen:?}");
    }

    #[test]
    fn no_volley_without_a_living_horde_member_in_sight() {
        let (mut app, _, cinder) = app(aim_and_fire);
        flight(&mut app, cinder).cooldown = 0.0;
        let at = muzzle(&app, cinder);
        let sight = app.world().resource::<Tuning>().companions.growth.sight(GrowthStage::Hatchling);
        spawn_actor(&mut app, at + Vec2::X * (sight + 5.0), Team::Horde, true);
        spawn_actor(&mut app, at + Vec2::X * 10.0, Team::Horde, false);
        spawn_actor(&mut app, at + Vec2::Y * 10.0, Team::Hero, true);
        for _ in 0..40 {
            app.update();
        }
        assert!(shots(&mut app).is_empty());
    }

    #[test]
    fn a_volley_fans_out_at_the_nearest_target_then_waits_for_the_cooldown() {
        let (mut app, _, cinder) = app(aim_and_fire);
        level_to(&mut app, 8);
        {
            let mut hero_state = app.world_mut().resource_mut::<HeroState>();
            hero_state.stats.companion_pierce = 2;
        }
        // The breath comes from `dragons.ron`: an edited spec flies as edited.
        let breath = {
            let mut tuning = app.world_mut().resource_mut::<Tuning>();
            let cinder = tuning.companions.dragons.get_mut(&DragonId::Cinder).unwrap();
            cinder.spread = 0.3;
            cinder.bolt_speed = 170.0;
            *cinder
        };
        let stats = app.world().resource::<HeroState>().stats;
        let growth = app.world().resource::<Tuning>().companions.growth;
        let stage = GrowthStage::Drake;
        {
            let mut flight = flight(&mut app, cinder);
            flight.stage = stage;
            flight.cooldown = 0.0;
        }
        let at = muzzle(&app, cinder);
        let near = at + Vec2::new(-30.0, 40.0);
        spawn_actor(&mut app, at + Vec2::new(90.0, 0.0), Team::Horde, true);
        spawn_actor(&mut app, near, Team::Horde, true);
        spawn_actor(&mut app, at + Vec2::new(0.0, 5.0), Team::Horde, false);

        app.update();
        let volley = shots(&mut app);
        assert_eq!(volley.len(), growth.bolts(stage) as usize);
        let aim = (near - at).normalize();
        let middle = volley[volley.len() / 2].velocity.normalize();
        assert!(middle.distance(aim) < 1e-4, "the fan centres on the nearest target: {middle} vs {aim}");
        for pair in volley.windows(2) {
            let between = pair[0].velocity.angle_to(pair[1].velocity);
            assert!((between - breath.spread).abs() < 1e-4, "bolts {between} rad apart");
        }
        let damage = stats.companion_damage * growth.damage(stage);
        for bolt in &volley {
            assert_eq!(bolt.team, Team::Hero);
            assert_eq!(bolt.position, at);
            assert!((bolt.attack.damage - damage).abs() < 1e-5);
            assert_eq!(bolt.pierce, 3, "through one of its own fire, and the kuts' two");
            assert!((bolt.velocity.length() - breath.bolt_speed).abs() < 1e-3);
            assert_eq!((bolt.radius, bolt.lifetime), (breath.bolt_radius, breath.bolt_lifetime));
            assert_eq!(bolt.attack.knockback, breath.knockback);
        }

        // Quiet until the cooldown has run out, then the next volley.
        let frames = (stats.companion_cooldown / DT).round() as usize;
        for _ in 1..frames {
            app.update();
            assert!(shots(&mut app).is_empty(), "fired before the cooldown elapsed");
        }
        app.update();
        app.update();
        assert_eq!(shots(&mut app).len(), growth.bolts(stage) as usize);
    }

    #[test]
    fn the_hud_sees_the_breath_charge_and_each_breath_taken() {
        let (mut app, _, cinder) = app((aim_and_fire, show_charge).chain());
        let full = app.world().resource::<HeroState>().stats.companion_cooldown;
        flight(&mut app, cinder).cooldown = full * 0.25;
        app.update();
        let charge = *app.world().resource::<DragonCharge>();
        assert!(charge.charged > 0.75 && charge.charged < 0.8, "charged {}", charge.charged);
        assert_eq!((charge.breaths, charge.rallied), (0, false));

        // Nothing in sight: it charges up and waits, full.
        for _ in 0..40 {
            app.update();
        }
        assert_eq!(app.world().resource::<DragonCharge>().charged, 1.0);
        assert_eq!(app.world().resource::<DragonCharge>().breaths, 0);

        let at = muzzle(&app, cinder);
        spawn_actor(&mut app, at + Vec2::X * 20.0, Team::Horde, true);
        app.update();
        let charge = *app.world().resource::<DragonCharge>();
        assert_eq!(charge.breaths, 1, "one breath taken");
        assert!(charge.charged < 0.1, "and the next one starts charging");
    }

    #[test]
    fn rime_breathes_ice_shards_that_chill_and_grows_in_her_own_look() {
        let (mut app, _, cinder) = app((grow, aim_and_fire).chain());
        flight(&mut app, cinder).cooldown = 0.0;
        let at = muzzle(&app, cinder);
        spawn_actor(&mut app, at + Vec2::X * 20.0, Team::Horde, true);
        app.update();
        let fire = shots(&mut app);
        assert_eq!(fire[0].sprite, SpriteId::Firebolt);
        assert_eq!(fire[0].chill, None, "Cinder's bolts do not chill");

        app.world_mut().entity_mut(cinder).despawn();
        app.world_mut().resource_mut::<HeroState>().dragon = DragonId::Rime;
        app.world_mut().run_system_once(spawn).unwrap();
        let rime = app.world_mut().query_filtered::<Entity, With<Companion>>().single(app.world()).unwrap();
        let hatchling = app.world().resource::<SpriteLibrary>().image(SpriteId::RimeHatchling);
        assert_eq!(app.world().get::<Sprite>(rime).unwrap().image, hatchling, "a frost hatchling");
        flight(&mut app, rime).cooldown = 0.0;
        app.update();
        let ice = shots(&mut app);
        let chill = app.world().resource::<Tuning>().companions.spec(DragonId::Rime).chill;
        assert!(chill.is_some());
        assert!(ice.iter().all(|shard| shard.sprite == SpriteId::IceShard && shard.chill == chill));

        level_to(&mut app, 4);
        app.update();
        let fledgling = app.world().resource::<SpriteLibrary>().image(SpriteId::RimeFledgling);
        assert_eq!(app.world().get::<Sprite>(rime).unwrap().image, fledgling, "she grows as Rime");
    }

    #[test]
    fn volta_breathes_lightning_that_leaps() {
        let (mut app, _, cinder) = app(aim_and_fire);
        app.world_mut().resource_mut::<HeroState>().dragon = DragonId::Volta;
        flight(&mut app, cinder).cooldown = 0.0;
        let at = muzzle(&app, cinder);
        spawn_actor(&mut app, at + Vec2::X * 20.0, Team::Horde, true);
        app.update();
        let chain = app.world().resource::<Tuning>().companions.spec(DragonId::Volta).chain.unwrap();
        let bolts = shots(&mut app);
        assert!(!bolts.is_empty());
        for bolt in bolts {
            assert_eq!(bolt.sprite, SpriteId::Lightning);
            assert_eq!(bolt.flight, ShotFlight::Chain { leaps: chain.leaps, range: chain.range });
            assert_eq!(bolt.chill, None);
        }
    }

    #[test]
    fn mossback_lobs_spores_that_bloom() {
        let (mut app, _, cinder) = app(aim_and_fire);
        app.world_mut().resource_mut::<HeroState>().dragon = DragonId::Mossback;
        flight(&mut app, cinder).cooldown = 0.0;
        let at = muzzle(&app, cinder);
        spawn_actor(&mut app, at + Vec2::X * 20.0, Team::Horde, true);
        app.update();
        let spec = *app.world().resource::<Tuning>().companions.spec(DragonId::Mossback);
        let bolts = shots(&mut app);
        assert!(!bolts.is_empty());
        for bolt in bolts {
            assert_eq!(bolt.sprite, SpriteId::Spore);
            assert_eq!(bolt.flight, ShotFlight::Bloom(spec.bloom.unwrap()));
            assert!((bolt.velocity.length() - spec.bolt_speed).abs() < 1e-3, "a slow lob");
        }
    }

    #[test]
    fn umbra_spits_cursing_bolts() {
        let (mut app, _, cinder) = app(aim_and_fire);
        app.world_mut().resource_mut::<HeroState>().dragon = DragonId::Umbra;
        flight(&mut app, cinder).cooldown = 0.0;
        let at = muzzle(&app, cinder);
        spawn_actor(&mut app, at + Vec2::X * 20.0, Team::Horde, true);
        app.update();
        let curse = app.world().resource::<Tuning>().companions.spec(DragonId::Umbra).curse;
        assert!(curse.is_some());
        let bolts = shots(&mut app);
        assert!(!bolts.is_empty());
        for bolt in bolts {
            assert_eq!(bolt.sprite, SpriteId::CurseBolt);
            assert_eq!(bolt.curse, curse);
            assert_eq!((bolt.flight, bolt.chill), (ShotFlight::Straight, None));
        }
    }

    #[test]
    fn aurelion_sweeps_a_beam_in_place_of_bolts() {
        let (mut app, _, cinder) = app(aim_and_fire);
        app.world_mut().resource_mut::<HeroState>().dragon = DragonId::Aurelion;
        flight(&mut app, cinder).cooldown = 0.0;
        let at = muzzle(&app, cinder);
        spawn_actor(&mut app, at + Vec2::X * 20.0, Team::Horde, true);
        app.update();
        assert!(shots(&mut app).is_empty(), "no bolts");
        let beams = app.world_mut().query::<(&Sweep, &Sprite)>().iter(app.world()).count();
        assert_eq!(beams, 1);
        assert!(flight(&mut app, cinder).cooldown > 0.0, "then waits for the cooldown");
    }

    #[test]
    fn cinder_grows_once_per_stage_with_a_banner() {
        let (mut app, _, cinder) = app(grow);
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(announcements(&mut app), 0, "no banner while the stage holds");
        assert_eq!(flight(&mut app, cinder).stage, GrowthStage::Hatchling);

        level_to(&mut app, 4);
        app.update();
        assert_eq!(flight(&mut app, cinder).stage, GrowthStage::Fledgling);
        assert_eq!(announcements(&mut app), 1);
        let bursts = app.world_mut().resource_mut::<Messages<FxRequest>>().drain().count();
        assert_eq!(bursts, 1);

        // Another level within the same stage changes nothing.
        level_to(&mut app, 5);
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(announcements(&mut app), 0);

        level_to(&mut app, 8);
        app.update();
        assert_eq!(flight(&mut app, cinder).stage, GrowthStage::Drake);
        assert_eq!(announcements(&mut app), 1);
    }

    #[test]
    fn the_wyrmcallers_dragon_hatches_a_stage_ahead_and_keeps_it() {
        let (mut app, _, cinder) = app(grow);
        assert_eq!(flight(&mut app, cinder).stage, GrowthStage::Hatchling);
        app.world_mut().entity_mut(cinder).despawn();
        app.world_mut().resource_mut::<HeroState>().hero = HeroId::Wyrmcaller;
        app.world_mut().run_system_once(spawn).unwrap();
        let cinder = app.world_mut().query_filtered::<Entity, With<Companion>>().single(app.world()).unwrap();
        assert_eq!(flight(&mut app, cinder).stage, GrowthStage::Fledgling);
        app.update();
        assert_eq!(announcements(&mut app), 0, "no banner for the head start");

        level_to(&mut app, 4);
        app.update();
        assert_eq!(flight(&mut app, cinder).stage, GrowthStage::Drake);
        assert_eq!(announcements(&mut app), 1);
    }

    /// Bolts spat over `seconds` at a target close by, with or without a
    /// Rally called first, and the bursts of embers seen meanwhile.
    fn volleys_over(seconds: f32, rallied: bool) -> (usize, usize, App, Entity) {
        let (mut app, _, cinder) = app((rally, aim_and_fire, crate::feast::show).chain());
        flight(&mut app, cinder).cooldown = 0.0;
        let at = muzzle(&app, cinder);
        spawn_actor(&mut app, at + Vec2::X * 20.0, Team::Horde, true);
        if rallied {
            app.world_mut().write_message(SignatureUsed {
                signature: Signature::Rally,
                origin: Vec2::ZERO,
                aim: Vec2::X,
            });
        }
        let (mut volleys, mut bursts) = (0, 0);
        for _ in 0..(seconds / DT).round() as usize {
            app.update();
            volleys += shots(&mut app).len();
            bursts += app.world_mut().resource_mut::<Messages<FxRequest>>().drain().count();
        }
        (volleys, bursts, app, cinder)
    }

    #[test]
    fn a_rally_has_the_dragon_attack_twice_as_fast_then_wears_off() {
        // Just short of the Rally's end.
        let seconds = Roster::shipped().rally().unwrap().seconds - 0.2;
        let (plain, bursts, app, cinder) = volleys_over(seconds, false);
        assert_eq!(app.world().get::<Sprite>(cinder).unwrap().color, Color::WHITE);
        assert_eq!(bursts, 0);
        let (rallied, bursts, mut app, cinder) = volleys_over(seconds, true);
        assert!(plain >= 2, "{plain}");
        assert!(rallied.abs_diff(2 * plain) <= 1, "{rallied} volleys rallied, {plain} without");
        assert_eq!(bursts, 1, "a burst of embers as the dragon answers");

        // It glows while rallied and wears off on time.
        assert_eq!(app.world().get::<Sprite>(cinder).unwrap().color, RALLY_TINT);
        for _ in 0..6 {
            app.update();
        }
        assert_eq!(flight(&mut app, cinder).rally, 0.0);
        assert_eq!(app.world().get::<Sprite>(cinder).unwrap().color, Color::WHITE);
    }

    #[test]
    fn a_dragon_whistle_has_the_dragon_attack_more_often() {
        let seconds = 6.0;
        let (plain, ..) = volleys_over(seconds, false);
        let (mut app, _, cinder) = app((rally, aim_and_fire, crate::feast::show).chain());
        {
            let mut hero = app.world_mut().resource_mut::<HeroState>();
            hero.hero = HeroId::Wyrmcaller;
            hero.weapon = emberbound_domain::roster::WeaponId::DragonWhistle;
        }
        flight(&mut app, cinder).cooldown = 0.0;
        let at = muzzle(&app, cinder);
        spawn_actor(&mut app, at + Vec2::X * 20.0, Team::Horde, true);
        let mut whistled = 0;
        for _ in 0..(seconds / DT).round() as usize {
            app.update();
            whistled += shots(&mut app).len();
        }
        assert!(plain >= 4, "{plain}");
        let haste =
            Roster::shipped().weapons[&emberbound_domain::roster::WeaponId::DragonWhistle].dragon_haste;
        let expected = plain as f32 * haste;
        assert!((whistled as f32 - expected).abs() <= 1.0, "{whistled} whistled, {plain} without");
        assert_eq!(app.world().get::<Sprite>(cinder).unwrap().color, Color::WHITE, "no Rally glow");
    }

    #[test]
    fn cinder_hovers_behind_the_heros_back_and_switches_sides() {
        let (mut app, hero, cinder) = app(follow);
        let hero_x = app.world().get::<Transform>(hero).unwrap().translation.x;
        let path = app.world().resource::<Tuning>().companions.flight;
        // Wander plus a little spring overshoot.
        let slack = path.wander.0 + 4.0;
        let settle = |app: &mut App| {
            for _ in 0..(4.0 / DT) as usize {
                app.update();
            }
        };

        settle(&mut app);
        let ground = flight(&mut app, cinder).ground;
        assert!(
            (ground.x - (hero_x - path.side_distance)).abs() <= slack,
            "facing right, Cinder is at {ground}"
        );
        let body = muzzle(&app, cinder);
        let mut shadow = app.world_mut().query_filtered::<&Transform, With<CompanionShadow>>();
        let shadow_y = shadow.single(app.world()).unwrap().translation.y;
        assert!((shadow_y - (ground.y - body.y)).abs() < 1e-4, "the shadow stays on the ground");

        app.world_mut().get_mut::<Facing>(hero).unwrap().0 = Vec2::NEG_X;
        settle(&mut app);
        let ground = flight(&mut app, cinder).ground;
        assert!(
            (ground.x - (hero_x + path.side_distance)).abs() <= slack,
            "facing left, Cinder is at {ground}"
        );
    }
}
