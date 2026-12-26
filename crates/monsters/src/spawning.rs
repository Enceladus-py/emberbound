//! Where and how lesser monsters (and dragons) enter play: on a ring just
//! outside the view, wherever the hero is.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::{
    Armor, Body, ContactDamage, Dragon, Facing, GameRng, GameState, Health, HeroState, Interpolated,
    Knockback, Language, Monster, Player, SpawnHorde, SpriteId, SpriteLibrary, Team, Terrain, Tuning,
    Velocity, YSort, layer, monster_sprite,
};
use emberbound_domain::bestiary::{Behavior, MonsterSpec};
use emberbound_domain::encounter::Spawning;
use emberbound_domain::ports::RandomSource;
use emberbound_domain::world::TILE_SIZE;

use crate::AiStep;
use crate::ai::{PackHunt, attach_brain};
use crate::director::RunDirector;
use crate::hero::{HeroPos, hero_alive};
use crate::route::Trail;

// Where monsters appear (a ring just outside the ~384x216 view), where a
// horde fills the view (from just outside sword reach out to the ring) and
// at what difficulty (a late-run spec), how far from the first of a pack
// the others arrive, and beyond what distance from the hero a creature is
// moved back to the ring are data: `spawning` in `assets/data/director.ron`.

/// Random spots tried before a spawn is given up.
const SPOT_ATTEMPTS: usize = 8;
/// The outermost tiles are solid forest; nothing spawns in there.
const MAP_MARGIN: f32 = TILE_SIZE * 2.0;
/// How far above their body position flyers are drawn.
const FLYER_HOVER: f32 = 5.0;
/// Shadow z relative to its owner: under every y-sorted actor, above pickups.
const SHADOW_Z: f32 = -4.0;
pub(crate) const WALK_FPS: f32 = 5.0;
const FLAP_FPS: f32 = 10.0;

/// A soft ground shadow to attach as a child, `drop` units below its owner.
pub(crate) fn shadow(sprites: &SpriteLibrary, drop: f32, scale: f32) -> impl Bundle {
    (
        sprites.sprite(SpriteId::Shadow),
        Transform::from_xyz(0.0, -drop, SHADOW_Z).with_scale(Vec3::new(scale, scale, 1.0)),
    )
}

/// Transform of a freshly spawned actor. `world` sorts its z by y (from a
/// depth origin near the hero) before it is first drawn.
pub(crate) fn actor_transform(position: Vec2) -> Transform {
    Transform::from_translation(position.extend(layer::ACTORS))
}

/// Everything needed to place and build creatures.
#[derive(SystemParam)]
pub(crate) struct Spawner<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub sprites: Res<'w, SpriteLibrary>,
    pub terrain: Res<'w, Terrain>,
    pub rng: ResMut<'w, GameRng>,
    pub language: Res<'w, Language>,
    pub tuning: Res<'w, Tuning>,
    /// The hero's run, for its Ember Trial (tougher bosses).
    pub hero: Option<Res<'w, HeroState>>,
    /// The walking route to the hero, once there is one.
    trail: Option<Res<'w, Trail>>,
}

impl Spawner<'_, '_> {
    /// Whether a creature fits at `position`: inside the valley, and on
    /// open ground if it walks.
    fn fits(&self, position: Vec2, radius: f32, walks: bool) -> bool {
        let tiles = self.terrain.tiles();
        if walks {
            return tiles.is_walkable_at(position.x, position.y, radius);
        }
        let Some((width, height)) = tiles.bounds() else { return true };
        let margin = MAP_MARGIN + radius;
        (margin..width - margin).contains(&position.x) && (margin..height - margin).contains(&position.y)
    }

    /// A random fitting spot between `min` and `max` units from `centre`.
    pub fn spot_around(
        &mut self,
        centre: Vec2,
        (min, max): (f32, f32),
        radius: f32,
        walks: bool,
    ) -> Option<Vec2> {
        (0..SPOT_ATTEMPTS).find_map(|_| {
            let spot = centre + self.rng.direction() * self.rng.range(min, max);
            self.fits(spot, radius, walks).then_some(spot)
        })
    }

    /// Whether a creature at `position` can come to the hero: it flies, or
    /// ground leads there.
    fn comes(&self, position: Vec2, walks: bool) -> bool {
        !walks || self.trail.as_ref().is_none_or(|trail| trail.reaches(position))
    }

    /// A fitting spot on the off-screen ring around the hero, for a walker
    /// one with a way to the hero if any is found: behind rock or water it
    /// would only take up a place in the horde (#640).
    pub fn ring_spot(&mut self, hero: Vec2, radius: f32, walks: bool) -> Option<Vec2> {
        let ring = self.tuning.director.spawning.ring;
        let mut cut_off = None;
        for _ in 0..SPOT_ATTEMPTS {
            let spot = hero + self.rng.direction() * self.rng.range(ring.0, ring.1);
            if !self.fits(spot, radius, walks) {
                continue;
            }
            if self.comes(spot, walks) {
                return Some(spot);
            }
            cut_off.get_or_insert(spot);
        }
        cut_off
    }

    /// Like [`Self::ring_spot`] for a flyer that must appear no matter what:
    /// falls back to the nearest point inside the valley.
    pub fn ring_spot_or_nearest(&mut self, hero: Vec2, radius: f32) -> Vec2 {
        self.ring_spot(hero, radius, false).unwrap_or_else(|| {
            let spot = hero + self.rng.direction() * self.tuning.director.spawning.ring.0;
            let Some((width, height)) = self.terrain.tiles().bounds() else { return spot };
            let margin = Vec2::splat(MAP_MARGIN + radius);
            spot.clamp(margin, Vec2::new(width, height) - margin)
        })
    }

    /// Builds one lesser monster at `position`.
    pub fn spawn_monster(&mut self, spec: &MonsterSpec, position: Vec2) -> Entity {
        let id = monster_sprite(spec.kind);
        let size = self.sprites.size(id);
        let (hover, fps) = if spec.flies { (FLYER_HOVER, FLAP_FPS) } else { (0.0, WALK_FPS) };
        // Flyers: the sprite is lifted off the body and the shadow sinks.
        let shadow_drop = size.y * 0.5 - 1.0 + hover * 0.5;
        let mut entity = self.commands.spawn((
            (
                Monster { kind: spec.kind, xp_reward: spec.xp_reward },
                Health::full(spec.max_health),
                Armor(spec.armor),
                Team::Horde,
                ContactDamage::new(spec.contact_damage),
                Body { radius: spec.radius, walks: !spec.flies },
            ),
            (Velocity::default(), Knockback::default(), Facing::default(), YSort),
            self.sprites.animated(id, fps),
            Anchor(Vec2::new(0.0, -hover / size.y)),
            actor_transform(position),
            DespawnOnExit(GameState::InRun),
            children![shadow(&self.sprites, shadow_drop, 1.0)],
        ));
        attach_brain(&mut entity, spec, &self.tuning.bestiary.ai, &mut self.rng);
        entity.id()
    }

    /// Spawns a monster just off-screen; skipped when no spot fits.
    pub fn spawn_monster_on_ring(&mut self, spec: &MonsterSpec, hero: Vec2) {
        if let Some(spot) = self.ring_spot(hero, spec.radius, !spec.flies) {
            self.spawn_monster(spec, spot);
        }
    }

    /// Spawns `count` monsters of a kind that comes in groups together just
    /// off-screen: a pack hunter's as one pack whose places on the circle
    /// round the hero start from where it came in, a swarm's (Kumsar's
    /// scarabs) just side by side; skipped when no spot fits the first,
    /// and the others that find no room near it are left out.
    pub fn spawn_pack_on_ring(&mut self, spec: &MonsterSpec, count: u32, hero: Vec2) {
        let Some(den) = self.ring_spot(hero, spec.radius, !spec.flies) else { return };
        let mut members = vec![self.spawn_monster(spec, den)];
        let spread = self.tuning.director.spawning.pack_spread;
        for _ in 1..count {
            if let Some(spot) = self.spot_around(den, spread, spec.radius, !spec.flies) {
                members.push(self.spawn_monster(spec, spot));
            }
        }
        self.form_pack(spec, &members, (den - hero).to_angle());
    }

    /// Makes `members`, just spawned, one pack if `spec`'s kind hunts in
    /// packs, their places on the circle starting at angle `facing`.
    pub fn form_pack(&mut self, spec: &MonsterSpec, members: &[Entity], facing: f32) {
        let Behavior::Pack { circle_time, .. } = spec.behavior else { return };
        for (wolf, hunt) in PackHunt::pack(members, facing, circle_time) {
            self.commands.entity(wolf).insert(hunt);
        }
    }
}

/// Creatures the hero has left far behind quietly re-enter from the ring
/// instead of being lost somewhere in the valley, and so do walkers out of
/// sight with no way to the hero (#640).
pub(crate) fn recall_strays(
    hero: HeroPos,
    mut strays: Query<
        (&mut Transform, &Body, Option<&mut Interpolated>),
        (Or<(With<Monster>, With<Dragon>)>, Without<Player>),
    >,
    mut spawner: Spawner,
) {
    let hero_pos = hero.translation.truncate();
    let Spawning { leash, ring, .. } = spawner.tuning.director.spawning;
    for (mut transform, body, interpolated) in &mut strays {
        let position = transform.translation.truncate();
        let away = position.distance_squared(hero_pos);
        let lost = away > leash * leash;
        if !lost && (away < ring.0 * ring.0 || spawner.comes(position, body.walks)) {
            continue;
        }
        // One cut off moves only to where it can come from.
        if let Some(spot) = spawner
            .ring_spot(hero_pos, body.radius, body.walks)
            .filter(|&spot| lost || spawner.comes(spot, body.walks))
        {
            transform.translation.x = spot.x;
            transform.translation.y = spot.y;
            // Drawn at the ring at once, not sliding across the screen.
            if let Some(mut interpolated) = interpolated {
                interpolated.teleport(spot);
            }
        }
    }
}

/// Spawns every requested horde at once, cycling through the kinds of
/// lesser monster the run's realm sends. Monsters that find no spot are
/// skipped. A horde's pack hunters hunt in packs as large as their kind's
/// largest, each wolf's place on the circle on its own side of the hero.
fn spawn_horde(
    mut requests: MessageReader<SpawnHorde>,
    hero: HeroPos,
    director: Res<RunDirector>,
    mut spawner: Spawner,
) {
    let hero_pos = hero.translation.truncate();
    let count: u32 = requests.read().map(|request| request.count).sum();
    if count == 0 {
        return;
    }
    let mut packs: Vec<(MonsterSpec, Vec<(f32, Entity)>)> = Vec::new();
    let spawning = spawner.tuning.director.spawning;
    for kind in director.roster().into_iter().cycle().take(count as usize) {
        let spec = spawner.tuning.bestiary.monster(kind, spawning.horde_difficulty);
        let horde = (spawning.horde_from, spawning.ring.1);
        let Some(spot) = spawner.spot_around(hero_pos, horde, spec.radius, !spec.flies) else {
            continue;
        };
        let monster = spawner.spawn_monster(&spec, spot);
        let Some((_, most)) = spec.behavior.pack_size() else { continue };
        let member = ((spot - hero_pos).to_angle(), monster);
        match packs.iter_mut().find(|(pack, members)| pack.kind == kind && members.len() < most as usize) {
            Some((_, members)) => members.push(member),
            None => packs.push((spec, vec![member])),
        }
    }
    for (spec, mut members) in packs {
        members.sort_by(|a, b| a.0.total_cmp(&b.0));
        let facing = members[0].0;
        let members: Vec<Entity> = members.into_iter().map(|(_, monster)| monster).collect();
        spawner.form_pack(&spec, &members, facing);
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        (spawn_horde, recall_strays)
            .chain()
            .after(crate::shade::tend_balbal)
            .run_if(hero_alive)
            .in_set(AiStep::Direct),
    );
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::state::app::StatesPlugin;
    use emberbound_core::CorePlugin;
    use emberbound_domain::bestiary::{Bestiary, BossKind, MonsterKind};
    use emberbound_domain::encounter::{Director, Pacing};
    use emberbound_domain::profile::RealmId;
    use emberbound_domain::realm::Realms;
    use emberbound_domain::world::{self, Tile, WorldMap};

    use super::*;

    const TRIES: usize = 300;
    /// The shipped spawn ring, horde start, leash and pack spread.
    const RING_MIN: f32 = 235.0;
    const RING_MAX: f32 = 280.0;
    const HORDE_MIN: f32 = 60.0;
    const LEASH: f32 = 420.0;
    const PACK_SPREAD: (f32, f32) = (8.0, 22.0);

    #[test]
    fn the_tests_play_the_shipped_spawning() {
        let spawning = Pacing::shipped().spawning;
        assert_eq!((spawning.ring, spawning.horde_from), ((RING_MIN, RING_MAX), HORDE_MIN));
        assert_eq!((spawning.leash, spawning.pack_spread), (LEASH, PACK_SPREAD));
    }

    fn app(seed: u64) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(Terrain::Valley(world::generate(72, 72, &mut GameRng::new(seed))))
            .insert_resource(GameRng::new(seed + 1))
            .init_resource::<RunDirector>()
            .add_systems(Update, recall_strays);
        app
    }

    fn map(app: &App) -> WorldMap {
        let Terrain::Valley(map) = app.world().resource::<Terrain>() else { panic!("tests use a valley") };
        map.clone()
    }

    fn centre(app: &App) -> Vec2 {
        Vec2::from(map(app).spawn_point())
    }

    /// Runs `pick` with a fresh [`Spawner`] `TRIES` times and returns every answer.
    fn sample<T: Send + 'static>(app: &mut App, pick: fn(&mut Spawner) -> T) -> Vec<T> {
        app.world_mut()
            .run_system_once(move |mut spawner: Spawner| {
                (0..TRIES).map(|_| pick(&mut spawner)).collect::<Vec<T>>()
            })
            .unwrap()
    }

    fn in_ring(spot: Vec2, hero: Vec2) -> bool {
        // A little slack for float rounding.
        (RING_MIN - 0.01..=RING_MAX + 0.01).contains(&spot.distance(hero))
    }

    fn inside_margin(map: &WorldMap, spot: Vec2, radius: f32) -> bool {
        let (width, height) = map.world_size();
        let margin = MAP_MARGIN + radius;
        (margin..=width - margin).contains(&spot.x) && (margin..=height - margin).contains(&spot.y)
    }

    #[test]
    fn ring_spots_lie_on_the_ring_and_fit() {
        for seed in [1, 2, 3] {
            let mut app = app(seed);
            let hero = centre(&app);
            for walks in [true, false] {
                let spots = app
                    .world_mut()
                    .run_system_once(move |mut spawner: Spawner| {
                        let mut spots = Vec::new();
                        for _ in 0..TRIES {
                            if let Some(spot) = spawner.ring_spot(hero, 6.0, walks) {
                                spots.push((spot, spawner.fits(spot, 6.0, walks)));
                            }
                        }
                        spots
                    })
                    .unwrap();
                assert!(spots.len() > TRIES / 2, "seed {seed}: most tries find a spot");
                for (spot, fits) in spots {
                    assert!(in_ring(spot, hero), "seed {seed}: {spot} is off the ring around {hero}");
                    assert!(fits, "seed {seed}: {spot} does not fit");
                }
            }
        }
    }

    #[test]
    fn walkers_are_never_placed_on_blocked_ground() {
        for seed in [4, 5, 6] {
            let mut app = app(seed);
            let map = map(&app);
            let spots = sample(&mut app, |spawner| {
                let hero = Vec2::from(spawner.terrain.tiles().spawn_point());
                spawner.ring_spot(hero, 7.0, true)
            });
            let found: Vec<Vec2> = spots.into_iter().flatten().collect();
            assert!(!found.is_empty(), "seed {seed}: no walker spot at all");
            for spot in found {
                assert!(map.is_walkable_at(spot.x, spot.y, 7.0), "seed {seed}: walker at {spot}");
                let (tx, ty) = WorldMap::tile_coords(spot.x, spot.y);
                assert!(map.tile(tx, ty).is_walkable());
            }
        }
    }

    #[test]
    fn flyers_fit_anywhere_inside_the_margin_but_not_beyond() {
        let mut app = app(7);
        let map = map(&app);
        let (width, height) = map.world_size();
        let verdicts = app
            .world_mut()
            .run_system_once(move |spawner: Spawner| {
                let margin = MAP_MARGIN + 4.0;
                [
                    spawner.fits(Vec2::new(margin + 1.0, margin + 1.0), 4.0, false),
                    spawner.fits(Vec2::new(width - margin - 1.0, height / 2.0), 4.0, false),
                    spawner.fits(Vec2::new(margin - 1.0, height / 2.0), 4.0, false),
                    spawner.fits(Vec2::new(width / 2.0, height - margin + 1.0), 4.0, false),
                    // The forest border blocks walkers, though a flyer may hover near it.
                    spawner.fits(Vec2::new(1.0, 1.0), 4.0, true),
                ]
            })
            .unwrap();
        assert_eq!(verdicts, [true, true, false, false, false]);
    }

    #[test]
    fn a_spot_is_given_up_when_nothing_fits() {
        let mut app = app(8);
        // Far outside the valley: no flyer spot on that ring can fit.
        let misses = sample(&mut app, |spawner| spawner.ring_spot(Vec2::new(-5_000.0, -5_000.0), 4.0, false));
        assert!(misses.iter().all(Option::is_none));
    }

    #[test]
    fn the_nearest_fallback_stays_inside_the_valley_from_any_corner() {
        let mut app = app(9);
        let map = map(&app);
        let (width, height) = map.world_size();
        // The last hero stands so far out that no ring spot fits: only the fallback answers.
        let corners = [
            Vec2::ZERO,
            Vec2::new(width, 0.0),
            Vec2::new(0.0, height),
            Vec2::new(width, height),
            Vec2::splat(-2_000.0),
        ];
        for corner in corners {
            let spots = app
                .world_mut()
                .run_system_once(move |mut spawner: Spawner| {
                    (0..TRIES).map(|_| spawner.ring_spot_or_nearest(corner, 10.0)).collect::<Vec<_>>()
                })
                .unwrap();
            for spot in spots {
                assert!(inside_margin(&map, spot, 10.0), "{spot} from corner {corner}");
            }
        }
    }

    #[test]
    fn strays_beyond_the_leash_return_to_the_ring_and_near_ones_stay() {
        let mut app = app(10);
        let hero = centre(&app);
        app.world_mut().spawn((Player, Transform::from_translation(hero.extend(0.0)), Health::full(100.0)));
        let far = hero + Vec2::new(LEASH + 40.0, 0.0);
        let near = hero + Vec2::new(0.0, LEASH - 10.0);
        let flyer = Body { radius: 5.0, walks: false };
        let stray = app
            .world_mut()
            .spawn((Monster { kind: MonsterKind::Bat, xp_reward: 1 }, actor_transform(far), flyer))
            .id();
        let lost_dragon = app
            .world_mut()
            .spawn((Dragon { kind: BossKind::FrostDrake, xp_reward: 1 }, actor_transform(far), flyer))
            .id();
        let nearby = app
            .world_mut()
            .spawn((Monster { kind: MonsterKind::Bat, xp_reward: 1 }, actor_transform(near), flyer))
            .id();
        app.update();

        let position = |entity: Entity| app.world().get::<Transform>(entity).unwrap().translation.truncate();
        for recalled in [stray, lost_dragon] {
            assert!(in_ring(position(recalled), hero), "{} was not recalled", position(recalled));
        }
        assert_eq!(position(nearby), near, "a creature within the leash is left alone");
    }

    /// Behind a wall from top to bottom (#640).
    #[test]
    fn walkers_cut_off_out_of_sight_come_round_and_none_enter_there() {
        const SIDE: u32 = 72;
        const WALL: u32 = 48;
        let tiles = (0..SIDE * SIDE).map(|i| if i % SIDE == WALL { Tile::Rock } else { Tile::Grass });
        let mut app = app(12);
        app.insert_resource(Terrain::Valley(WorldMap::from_tiles(SIDE, SIDE, tiles.collect())));
        let hero = centre(&app);
        app.world_mut().spawn((Player, Transform::from_translation(hero.extend(0.0)), Health::full(100.0)));
        app.init_resource::<Trail>();
        app.world_mut().run_system_once(crate::route::track_hero).unwrap();
        let wall = WALL as f32 * TILE_SIZE;
        let ring = Tuning::default().director.spawning.ring;

        let mut stand = |away: f32, walks: bool| {
            let body = Body { radius: 5.0, walks };
            let at = actor_transform(hero + Vec2::new(away, 0.0));
            app.world_mut().spawn((Monster { kind: MonsterKind::Goblin, xp_reward: 1 }, at, body)).id()
        };
        let (cut_off, in_sight) = (stand(ring.0 + 10.0, true), stand(ring.0 - 10.0, true));
        let (flyer, open) = (stand(ring.0 + 10.0, false), stand(-ring.0 - 10.0, true));
        app.update();
        let x = |entity: Entity| app.world().get::<Transform>(entity).unwrap().translation.x - hero.x;
        assert!(hero.x + ring.0 - 10.0 > wall, "all of them stand behind the wall");
        assert!(x(cut_off) + hero.x < wall, "comes round to the hero's side");
        assert_eq!((x(in_sight), x(flyer), x(open)), (ring.0 - 10.0, ring.0 + 10.0, -ring.0 - 10.0));

        let spots = sample(&mut app, |spawner| {
            let hero = Vec2::from(spawner.terrain.tiles().spawn_point());
            spawner.ring_spot(hero, 5.0, true)
        });
        let entered = spots.into_iter().flatten().collect::<Vec<Vec2>>();
        let behind = entered.iter().filter(|spot| spot.x > wall).count();
        assert!(entered.len() > TRIES / 2 && behind * 20 < entered.len(), "{behind} of {}", entered.len());
    }

    #[test]
    fn on_the_endless_world_spots_ring_the_hero_wherever_they_roam() {
        let mut app = app(11);
        let hero = Vec2::new(23_456.0, -17_890.0);
        let mut terrain = Terrain::endless(77);
        terrain.load_around(hero);
        app.insert_resource(terrain);
        let spots = app
            .world_mut()
            .run_system_once(move |mut spawner: Spawner| {
                (0..TRIES)
                    .map(|i| {
                        let walks = i % 2 == 0;
                        (spawner.ring_spot(hero, 6.0, walks), walks, spawner.ring_spot_or_nearest(hero, 10.0))
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap();
        let found = spots.iter().filter(|(spot, _, _)| spot.is_some()).count();
        assert!(found > TRIES / 2, "only {found} spots found");
        let terrain = app.world().resource::<Terrain>();
        for (spot, walks, dragon) in spots {
            if let Some(spot) = spot {
                assert!(in_ring(spot, hero), "{spot} is off the ring");
                assert!(!walks || terrain.tiles().is_walkable_at(spot.x, spot.y, 6.0), "walker at {spot}");
            }
            // No map edge to pull a dragon back to: it always arrives on the ring.
            assert!(in_ring(dragon, hero), "dragon at {dragon}");
        }
    }

    #[test]
    fn a_horde_surrounds_the_hero_in_view() {
        let mut app = app(21);
        let hero = centre(&app);
        app.world_mut().spawn((Player, Transform::from_translation(hero.extend(0.0)), Health::full(100.0)));
        app.add_systems(Update, spawn_horde);
        app.world_mut().write_message(SpawnHorde { count: 120 });
        app.update();

        let world = app.world_mut();
        let monsters: Vec<(MonsterKind, Vec2)> = world
            .query::<(&Monster, &Transform)>()
            .iter(world)
            .map(|(monster, transform)| (monster.kind, transform.translation.truncate()))
            .collect();
        assert!(monsters.len() > 100, "only {} of 120 spawned", monsters.len());
        // The woods' monsters, and only those.
        let woods = [
            MonsterKind::Slime,
            MonsterKind::Bat,
            MonsterKind::Goblin,
            MonsterKind::Wyrmling,
            MonsterKind::Boar,
            MonsterKind::Drummer,
        ];
        for kind in MonsterKind::ALL {
            let found = monsters.iter().any(|(k, _)| *k == kind);
            assert_eq!(found, woods.contains(&kind), "{kind:?} in the woods' horde: {found}");
        }
        for (_, spot) in monsters {
            let distance = spot.distance(hero);
            assert!((HORDE_MIN - 0.01..=RING_MAX + 0.01).contains(&distance), "{spot} is {distance} away");
        }

        // The request is used up: nothing more spawns on the next frame.
        let before = app.world_mut().query::<&Monster>().iter(app.world()).count();
        app.update();
        assert_eq!(app.world_mut().query::<&Monster>().iter(app.world()).count(), before);
    }

    fn in_buzkar(app: &mut App) {
        let realm = Realms::shipped().spec(RealmId::Frostfang).clone();
        let director = Director::new(Pacing::shipped(), &realm, &Bestiary::shipped());
        app.insert_resource(RunDirector(director));
    }

    #[test]
    fn a_horde_in_buzkar_is_buzkars_monsters() {
        let mut app = app(22);
        in_buzkar(&mut app);
        let hero = centre(&app);
        app.world_mut().spawn((Player, Transform::from_translation(hero.extend(0.0)), Health::full(100.0)));
        app.add_systems(Update, spawn_horde);
        app.world_mut().write_message(SpawnHorde { count: 60 });
        app.update();
        let world = app.world_mut();
        let kinds: Vec<MonsterKind> =
            world.query::<&Monster>().iter(world).map(|monster| monster.kind).collect();
        assert!(kinds.len() > 50, "only {} of 60 spawned", kinds.len());
        let buzkar = [
            MonsterKind::FrostSlime,
            MonsterKind::IceBat,
            MonsterKind::Yeti,
            MonsterKind::SnowWolf,
            MonsterKind::IceThrower,
            MonsterKind::FrostSprite,
        ];
        for kind in MonsterKind::ALL {
            assert_eq!(kinds.contains(&kind), buzkar.contains(&kind), "{kind:?}");
        }
        // Its snow wolves hunt in packs of five at most.
        let wolves = kinds.iter().filter(|kind| **kind == MonsterKind::SnowWolf).count();
        let world = app.world_mut();
        let mut packs = std::collections::BTreeMap::<Entity, usize>::new();
        for hunt in world.query::<&PackHunt>().iter(world) {
            *packs.entry(hunt.pack).or_default() += 1;
        }
        assert_eq!(packs.values().sum::<usize>(), wolves);
        assert_eq!(packs.len(), wolves.div_ceil(5), "{packs:?}");
        assert!(packs.values().all(|members| *members <= 5), "{packs:?}");
    }

    #[test]
    fn a_pack_arrives_together_and_hunts_as_one() {
        let mut app = app(23);
        let hero = centre(&app);
        let spec = Bestiary::shipped().monster(MonsterKind::SnowWolf, 1.0);
        let packs = app.world_mut().run_system_once(move |mut spawner: Spawner| {
            for count in [5, 3] {
                spawner.spawn_pack_on_ring(&spec, count, hero);
            }
        });
        packs.unwrap();
        let world = app.world_mut();
        let wolves: Vec<(Entity, Vec2, PackHunt)> = world
            .query::<(Entity, &Transform, &PackHunt)>()
            .iter(world)
            .map(|(entity, transform, hunt)| (entity, transform.translation.truncate(), *hunt))
            .collect();
        assert!(wolves.len() >= 6, "{} wolves", wolves.len());
        let packs: std::collections::BTreeSet<Entity> = wolves.iter().map(|(_, _, hunt)| hunt.pack).collect();
        assert_eq!(packs.len(), 2, "two packs");
        for pack in packs {
            let members: Vec<_> = wolves.iter().filter(|(_, _, hunt)| hunt.pack == pack).collect();
            let Some(den) = members.iter().find(|(wolf, ..)| *wolf == pack) else {
                panic!("a pack is named for one of its wolves");
            };
            assert!(in_ring(den.1, hero));
            for (_, spot, hunt) in &members {
                assert!(spot.distance(den.1) <= PACK_SPREAD.1 + 0.01, "{spot} strayed from its pack");
                assert_eq!(hunt.phase, den.2.phase, "one hunt for the whole pack");
            }
            let mut slots: Vec<f32> = members.iter().map(|(_, _, hunt)| hunt.slot).collect();
            slots.dedup();
            assert_eq!(slots.len(), members.len(), "every wolf has a place of its own");
        }
    }
}
