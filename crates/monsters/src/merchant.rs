//! The wandering goblin merchant (#558): brings them in for the visits the
//! domain planned (`emberbound_domain::merchant`), walks them up to the hero
//! and away again, and hands over what is bought. They are no monster: no
//! health, no team, no kill. Their dice are their own, so a visit never
//! shifts the run's.

use bevy::prelude::*;
use emberbound_core::{
    Body, Dragon, FxKind, FxRequest, GameCue, GameRng, GameState, GearPickedUp, Health, HeroState, Merchant,
    Player, RunFinds, RunSeed, RunSetup, RunStats, SpriteAnim, SpriteId, SpriteLibrary, Terrain, Tuning,
    Velocity, ViewAngle, WareBought, YSort,
};
use emberbound_domain::merchant::{Call, Deal, Errand, MERCHANT_SALT, Scene, Visit, Ware};
use emberbound_domain::ports::RandomSource;
use emberbound_domain::world::{FlowField, WorldMap};

use crate::AiStep;
use crate::hero::hero_alive;
use crate::route::{ROUTE_RADIUS, Trail};
use crate::spawning::{actor_transform, shadow};

/// Spots tried in one step before the merchant waits for the next.
const SPOT_ATTEMPTS: usize = 4;
const WALK_FPS: f32 = 5.0;
/// Horizontal dead zone, so they do not turn about when right above or below.
const FLIP_DEAD_ZONE: f32 = 1.0;

/// The visits still to come this run, soonest first, and their dice.
#[derive(Resource, Default)]
struct Visits {
    calls: Vec<Call>,
    rng: GameRng,
}

/// The way back to where they came in, worked out as they turn to go.
#[derive(Component)]
struct WayOut {
    /// Where they came in, until they are back there.
    from: Option<Vec2>,
    route: Option<FlowField>,
}

fn plan(seed: Res<RunSeed>, tuning: Res<Tuning>, mut visits: ResMut<Visits>) {
    let mut rng = GameRng::new(seed.current ^ MERCHANT_SALT);
    visits.calls = tuning.merchant.plan(&mut rng);
    visits.rng = rng;
}

/// Brings the merchant in just out of view once a visit is due, where they
/// can walk up to the hero: never while a boss is about or they are still here.
fn arrive(
    stats: Res<RunStats>,
    tuning: Res<Tuning>,
    terrain: Res<Terrain>,
    trail: Res<Trail>,
    sprites: Res<SpriteLibrary>,
    hero: Single<&Transform, With<Player>>,
    about: Query<(), Or<(With<Merchant>, With<Dragon>)>>,
    mut visits: ResMut<Visits>,
    mut commands: Commands,
) {
    let Some(&call) = visits.calls.first().filter(|call| stats.elapsed >= call.at) else { return };
    if !about.is_empty() {
        return;
    }
    let (rules, ring) = (&tuning.merchant, tuning.director.spawning.ring);
    let hero = hero.translation.truncate();
    let spot = (0..SPOT_ATTEMPTS).find_map(|_| {
        let spot = hero + visits.rng.direction() * visits.rng.range(ring.0, ring.1);
        let fits = terrain.tiles().is_walkable_at(spot.x, spot.y, rules.radius);
        (fits && trail.reaches(spot)).then_some(spot)
    });
    let Some(spot) = spot else { return };
    visits.calls.remove(0);
    let feet = sprites.size(SpriteId::GoblinMerchant).y * 0.5 - 1.0;
    commands.spawn((
        Merchant(Visit::new(call)),
        WayOut { from: Some(spot), route: None },
        Body { radius: rules.radius, walks: true },
        Velocity::default(),
        YSort,
        sprites.animated(SpriteId::GoblinMerchant, WALK_FPS),
        actor_transform(spot),
        DespawnOnExit(GameState::InRun),
        children![shadow(&sprites, feet, 1.0)],
    ));
}

/// What a trade touches: the hero, the run's gold and finds, and who tells
/// the player.
#[derive(bevy::ecs::system::SystemParam)]
struct Till<'w> {
    stats: ResMut<'w, RunStats>,
    hero: ResMut<'w, HeroState>,
    finds: ResMut<'w, RunFinds>,
    bought: MessageWriter<'w, WareBought>,
    geared: MessageWriter<'w, GearPickedUp>,
    cues: MessageWriter<'w, GameCue>,
    fx: MessageWriter<'w, FxRequest>,
}

impl Till<'_> {
    /// Takes the price and hands the ware to the hero at `position`.
    fn sell(&mut self, call: Call, health: &mut Health, position: Vec2, tuning: &Tuning, rng: &mut GameRng) {
        let item = match call.ware {
            Ware::Gear => tuning.gear.field_item(self.stats.elapsed, rng),
            Ware::Heal | Ware::Reroll => None,
        };
        // Nothing to hand over, nothing to pay.
        if (call.ware == Ware::Gear && item.is_none()) || !self.stats.spend(call.price) {
            return;
        }
        match call.ware {
            Ware::Heal => {
                let most = health.max();
                health.heal(most);
            }
            Ware::Reroll => self.hero.rerolls += 1,
            Ware::Gear => {
                if let Some(item) = item {
                    self.finds.0.push(item);
                    self.geared.write(GearPickedUp { item, position });
                }
            }
        }
        self.bought.write(WareBought { ware: call.ware, position });
        self.cues.write(GameCue::Trade);
        self.fx.write(FxRequest::at(FxKind::EmberBurst, position));
    }
}

/// Moves the visit on: walks them up, trades, and sees them off.
fn tend(
    time: Res<Time>,
    tuning: Res<Tuning>,
    terrain: Res<Terrain>,
    trail: Res<Trail>,
    bosses: Query<(), With<Dragon>>,
    hero: Single<(&Transform, &mut Health), With<Player>>,
    mut merchants: Query<
        (Entity, &Transform, &mut Merchant, &mut WayOut, &mut Velocity),
        (Without<Player>, Without<Dragon>),
    >,
    mut visits: ResMut<Visits>,
    mut till: Till,
    mut commands: Commands,
) {
    let (hero, mut health) = hero.into_inner();
    let hero = hero.translation.truncate();
    let rules = &tuning.merchant;
    for (entity, transform, mut merchant, mut way, mut velocity) in &mut merchants {
        let at = transform.translation.truncate();
        let scene = Scene {
            distance: at.distance(hero),
            purse: till.stats.purse(),
            wanted: merchant.call.ware != Ware::Heal || health.current() < health.max(),
            boss: !bosses.is_empty(),
        };
        if merchant.step(time.delta_secs(), &scene, rules) == Deal::Sold {
            till.sell(merchant.call, &mut health, hero, &tuning, &mut visits.rng);
        }
        let heading = match merchant.errand {
            Errand::Arriving => trail.heading(at, hero),
            Errand::Waiting => Vec2::ZERO,
            Errand::Leaving { .. } => {
                let out_of_view = scene.distance > tuning.director.spawning.ring.0;
                if out_of_view || merchant.clock > rules.leave_within {
                    if !out_of_view {
                        till.fx.write(FxRequest::at(FxKind::DeathPuff, at));
                    }
                    commands.entity(entity).despawn();
                    continue;
                }
                // Back the way they came, then straight on away from the hero.
                let back = way.from.and_then(|door| {
                    let door = WorldMap::tile_coords(door.x, door.y);
                    let field = || FlowField::around(terrain.tiles(), door, ROUTE_RADIUS);
                    way.route.get_or_insert_with(field).direction(at.x, at.y).map(Vec2::from)
                });
                if back.is_none() {
                    way.from = None;
                }
                back.or_else(|| (at - hero).try_normalize()).unwrap_or(Vec2::X)
            }
        };
        velocity.0 = heading * rules.speed;
    }
}

/// With the hero fallen they stand where they are.
fn stand_still(mut merchants: Query<&mut Velocity, With<Merchant>>) {
    for mut velocity in &mut merchants {
        velocity.0 = Vec2::ZERO;
    }
}

/// Faces them where they walk, or the hero, and shows them walking, standing
/// or shaking their head.
fn pose(
    sprites: Res<SpriteLibrary>,
    hero: Single<&Transform, With<Player>>,
    mut merchants: Query<(&Transform, &Merchant, &Velocity, &mut Sprite, &mut SpriteAnim), Without<Player>>,
) {
    for (transform, merchant, velocity, mut sprite, mut anim) in &mut merchants {
        let look = match velocity.0 {
            Vec2::ZERO => (hero.translation - transform.translation).truncate(),
            walking => walking,
        };
        let across = ViewAngle::get().to_screen(look).x;
        if across.abs() > FLIP_DEAD_ZONE && sprite.flip_x != (across < 0.0) {
            sprite.flip_x = across < 0.0;
        }
        let shown = if merchant.refusing > 0.0 {
            SpriteId::GoblinMerchantRefuse
        } else if merchant.errand == Errand::Waiting {
            SpriteId::GoblinMerchantIdle
        } else {
            SpriteId::GoblinMerchant
        };
        sprites.switch(&mut sprite, &mut anim, shown);
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Visits>()
        .add_systems(OnEnter(GameState::InRun), plan.in_set(RunSetup::Spawn))
        .add_systems(
            FixedUpdate,
            ((arrive, tend).chain().run_if(hero_alive), stand_still.run_if(not(hero_alive)), pose)
                .chain()
                .in_set(AiStep::Merchant),
        );
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::{CorePlugin, Monster, Team};
    use emberbound_domain::bestiary::BossKind;
    use emberbound_domain::world::{TILE_SIZE, Tile};

    use super::*;

    /// A hero in the middle of a meadow, 80 gold gathered, and a merchant
    /// due now with `ware`.
    fn app(ware: Ware) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .init_resource::<Visits>()
            .insert_resource(Terrain::Valley(WorldMap::from_tiles(64, 64, vec![Tile::Grass; 64 * 64])))
            .init_resource::<Trail>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs_f32(1.0 / 60.0),
            ))
            .add_systems(Update, (crate::route::track_hero, arrive, tend, pose, walk).chain());
        app.world_mut().resource_mut::<RunStats>().kills = 80;
        app.world_mut().resource_mut::<Visits>().calls = vec![Call { at: 0.0, ware, price: 60, greeting: 0 }];
        let mut health = Health::full(100.0);
        health.damage(70.0);
        let middle = Vec3::splat(32.0 * TILE_SIZE);
        app.world_mut().spawn((Player, Transform::from_translation(middle), health));
        app
    }

    /// Stands in for `world`'s movement.
    fn walk(time: Res<Time>, mut movers: Query<(&mut Transform, &Velocity)>) {
        for (mut transform, velocity) in &mut movers {
            transform.translation += (velocity.0 * time.delta_secs()).extend(0.0);
        }
    }

    fn play(app: &mut App, seconds: f32) {
        for _ in 0..(seconds * 60.0) as u32 {
            app.update();
        }
    }

    fn merchant(app: &mut App) -> Option<(Vec2, Merchant)> {
        let mut merchants = app.world_mut().query::<(&Transform, &Merchant)>();
        merchants.iter(app.world()).next().map(|(at, merchant)| (at.translation.truncate(), *merchant))
    }

    /// Puts the hero right beside the merchant.
    fn step_up(app: &mut App) {
        let (at, _) = merchant(app).expect("the merchant is here");
        let mut hero = app.world_mut().query_filtered::<&mut Transform, With<Player>>();
        hero.single_mut(app.world_mut()).unwrap().translation = at.extend(0.0) + Vec3::X * 8.0;
    }

    fn health(app: &mut App) -> f32 {
        app.world_mut().query::<&Health>().single(app.world()).unwrap().current()
    }

    #[test]
    fn they_walk_up_sell_once_and_wander_off() {
        let mut app = app(Ware::Heal);
        play(&mut app, 8.0);
        let (_, visit) = merchant(&mut app).expect("they came");
        assert_eq!(visit.errand, Errand::Waiting);
        assert_eq!(app.world().resource::<RunStats>().gold_spent, 0, "a hero who stands still buys nothing");
        step_up(&mut app);
        play(&mut app, 1.0);
        assert_eq!(app.world().resource::<RunStats>().gold_spent, 60);
        assert_eq!(app.world().resource::<RunStats>().purse(), 20);
        assert_eq!(health(&mut app), 100.0);
        play(&mut app, 15.0);
        assert_eq!(merchant(&mut app), None, "gone, and the visit is over");
        assert_eq!(app.world().resource::<RunStats>().gold_spent, 60);
    }

    #[test]
    fn every_ware_does_what_it_says() {
        for ware in [Ware::Reroll, Ware::Gear] {
            let mut app = app(ware);
            let rerolls = app.world().resource::<HeroState>().rerolls;
            play(&mut app, 8.0);
            step_up(&mut app);
            play(&mut app, 1.0);
            let more = app.world().resource::<HeroState>().rerolls - rerolls;
            let finds = app.world().resource::<RunFinds>().0.len();
            assert_eq!((more, finds), if ware == Ware::Reroll { (1, 0) } else { (0, 1) });
        }
    }

    #[test]
    fn a_hero_short_of_gold_keeps_it_and_gets_nothing() {
        let mut app = app(Ware::Heal);
        app.world_mut().resource_mut::<RunStats>().kills = 59;
        play(&mut app, 8.0);
        step_up(&mut app);
        play(&mut app, 1.0);
        let (_, visit) = merchant(&mut app).unwrap();
        assert!(visit.refusing > 0.0, "they shake their head");
        assert_eq!((app.world().resource::<RunStats>().gold_spent, health(&mut app)), (0, 30.0));
    }

    #[test]
    fn they_stay_away_from_a_boss_fight() {
        let mut app = app(Ware::Heal);
        let boss = app.world_mut().spawn(Dragon { kind: BossKind::MossWyrm, xp_reward: 1 }).id();
        play(&mut app, 2.0);
        assert_eq!(merchant(&mut app), None);
        app.world_mut().despawn(boss);
        play(&mut app, 1.0);
        assert!(merchant(&mut app).is_some(), "once it is over they come");
        app.world_mut().spawn(Dragon { kind: BossKind::MossWyrm, xp_reward: 1 });
        play(&mut app, 0.1);
        assert!(merchant(&mut app).is_none_or(|(_, visit)| visit.errand == Errand::Leaving { sold: false }));
    }

    #[test]
    fn nothing_can_take_them_for_a_foe() {
        let mut app = app(Ware::Heal);
        play(&mut app, 1.0);
        let mut foes = app
            .world_mut()
            .query_filtered::<(), (With<Merchant>, Or<(With<Monster>, With<Team>, With<Health>)>)>();
        assert_eq!(foes.iter(app.world()).count(), 0);
        assert!(merchant(&mut app).is_some());
    }

    #[test]
    fn a_runs_visits_come_from_its_seed_and_leave_its_dice_alone() {
        let planned = |seed: u64| {
            let mut app = app(Ware::Heal);
            app.insert_resource(RunSeed { current: seed, ..default() }).insert_resource(GameRng::new(5));
            app.world_mut().run_system_cached(plan).unwrap();
            assert_eq!(
                app.world_mut().resource_mut::<GameRng>().next_u64(),
                GameRng::new(5).next_u64(),
                "the run's dice are untouched"
            );
            app.world().resource::<Visits>().calls.clone()
        };
        assert_eq!(planned(9), planned(9));
        assert!((1..20).any(|seed| planned(seed) != planned(seed + 1)));
    }
}
