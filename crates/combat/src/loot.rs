//! Loot dropped by the slain, and the pickups the hero gathers.

use bevy::prelude::*;
use emberbound_core::{
    ActorDied, Dragon, Elite, FxRng, GameRng, GameState, GearPickedUp, GrudgeFoe, Health, HeroState,
    Interpolated, Monster, Player, RunFinds, RunSeed, RunStats, ScrollPickedUp, SpriteId, SpriteLibrary,
    Terrain, Tuning, XpCollected, gear_icon_frame, layer,
};
use emberbound_domain::chunk::CHUNK_SIZE;
use emberbound_domain::gear::{FIELD_DROP_SALT, Fallen, GearId};
use emberbound_domain::math;
use emberbound_domain::ports::RandomSource;
use emberbound_domain::scrolls::SCROLL_DROP_SALT;
use emberbound_domain::world::{FlowField, WorldMap};

// How many orbs drop, how they pop out and fly to the hero, and how many
// may lie on the ground at once are data: `loot` in
// `assets/data/progression.ron` (`emberbound_domain::progression::Loot`).
// What is left here only changes how they look.

const PICKUP_FPS: f32 = 8.0;
const BOB_HEIGHT: f32 = 1.5;
/// An ember orb is drawn small, so the many on the ground leave the fight in
/// sight; a folded one larger, so it reads as a richer prize.
const EMBER_SCALE: f32 = 0.7;
const FOLDED_SCALE: f32 = 1.1;
const BOB_SPEED: f32 = 4.0;

#[derive(Clone, Copy)]
enum Reward {
    Embers(u32),
    Heart(f32),
    /// A slain boss's chest: a choice of rare and legendary kut.
    Chest,
    /// An item of gear (#422), banked in the profile when the run ends.
    Gear(GearId),
    /// A lore scroll (#548); the app finds which.
    Scroll,
}

/// An item's pickup is drawn in its rarity's bright colour, so it glows
/// among the orbs (the menus' rarity colours, brightened past white).
fn rarity_glow(rarity: emberbound_domain::gear::Rarity) -> Color {
    use emberbound_domain::gear::Rarity;
    match rarity {
        Rarity::Common => Color::srgb(1.4, 1.35, 1.25),
        Rarity::Rare => Color::srgb(0.7, 1.5, 1.8),
        Rarity::Epic => Color::srgb(1.9, 1.1, 0.5),
        Rarity::Legendary => Color::srgb(2.0, 1.7, 0.4),
    }
}

/// The field drops' own random source (#422): seeded from the run's seed
/// when the run starts, so whether the slain drop gear never draws from the
/// run's [`GameRng`].
#[derive(Resource, Default)]
pub struct FieldDropRng {
    gear: GameRng,
    scrolls: GameRng,
}

/// Seeds the field drops for the new run and forgets the last run's finds.
pub fn reset_field_drops(seed: Res<RunSeed>, mut rng: ResMut<FieldDropRng>, mut finds: ResMut<RunFinds>) {
    rng.gear = GameRng::new(seed.current ^ FIELD_DROP_SALT);
    rng.scrolls = GameRng::new(seed.current ^ SCROLL_DROP_SALT);
    finds.0.clear();
}

/// Something lying on the ground for the hero to gather. It moves itself
/// (no `Velocity`/`Body`): terrain never blocks loot, but loot that comes to
/// rest where the hero cannot walk drifts to where they can ([`Rest`]).
#[derive(Component)]
pub struct Pickup {
    reward: Reward,
    /// Resting position; the sprite bobs around it.
    position: Vec2,
    velocity: Vec2,
    /// Offset into the bob cycle so a pile of loot does not move in unison.
    phase: f32,
    rest: Rest,
}

impl Pickup {
    /// Where it lies.
    pub fn position(&self) -> Vec2 {
        self.position
    }
}

/// Whether a pickup lies where the hero can walk to it (#436).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Rest {
    /// Not looked at yet: it still flies, or lies too far from the hero.
    #[default]
    Unknown,
    /// It lies in water, among trees or on an islet, and drifts to here.
    Ashore(Vec2),
    /// The hero can walk to it.
    Settled,
}

/// Splits `total` into at most `parts` positive shares that add up to it.
fn shares(total: u32, parts: u32) -> impl Iterator<Item = u32> {
    let parts = parts.clamp(1, total.max(1));
    (0..parts).map(move |i| total / parts + u32::from(i < total % parts)).filter(|share| *share > 0)
}

/// Spawns one pickup that pops out of `origin` in a random direction.
fn spawn_pickup(
    commands: &mut Commands,
    library: &SpriteLibrary,
    rng: &mut GameRng,
    fx_rng: &mut FxRng,
    reward: Reward,
    origin: Vec2,
    speed: (f32, f32),
) {
    let sprite = match reward {
        Reward::Embers(_) => SpriteId::EmberOrb,
        Reward::Heart(_) => SpriteId::Heart,
        Reward::Chest => SpriteId::BossChest,
        Reward::Gear(_) => SpriteId::GearIcons,
        Reward::Scroll => SpriteId::LoreScroll,
    };
    let scale = if matches!(reward, Reward::Embers(_)) { EMBER_SCALE } else { 1.0 };
    commands.spawn((
        library.animated(sprite, PICKUP_FPS),
        Transform::from_translation(origin.extend(layer::PICKUP)).with_scale(Vec3::new(scale, scale, 1.0)),
        Pickup {
            reward,
            position: origin,
            velocity: rng.direction() * rng.range(speed.0, speed.1),
            // Cosmetic, so it never shifts the run's own draws.
            phase: fx_rng.range(0.0, std::f32::consts::TAU),
            rest: Rest::default(),
        },
        Interpolated::default(),
        DespawnOnExit(GameState::InRun),
    ));
}

/// Turns this frame's deaths into pickups. Runs before the dead are buried,
/// so their reward components are still there to read.
pub fn drop_loot(
    mut deaths: MessageReader<ActorDied>,
    monsters: Query<(&Monster, Has<Elite>, Has<GrudgeFoe>)>,
    dragons: Query<&Dragon>,
    library: Res<SpriteLibrary>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    mut rng: ResMut<GameRng>,
    mut fx_rng: ResMut<FxRng>,
    mut commands: Commands,
    // Gear in the field (#422), from its own dice.
    (mut field_rng, run): (ResMut<FieldDropRng>, Res<RunStats>),
) {
    let (heart_chance, heart_heal) = (hero_state.stats.heart_chance, hero_state.stats.heart_heal);
    let loot = &tuning.progression.loot;
    // Umbra's bond (or what the dragon ate, #567): a slain monster sometimes drops its embers twice. The
    // die is only cast when it can come up, so other runs draw as before.
    let double_embers = tuning.companions.spec(hero_state.dragon).double_embers
        + tuning.hunt.power(&run.hunt.held).double_embers;
    // A monster a summoner raised drops nothing (no embers, no heart), so
    // its fight can't be stalled to farm.
    // In order of place, not of writing: deaths are written in the order
    // blows were struck, and each draws from the run's rng (#396).
    // The bosses slain before this step: the app counts these later in it.
    let mut bosses = run.dragons_slain;
    let chain = tuning.realms.spec(hero_state.realm).chain_length();
    let mut fallen: Vec<&ActorDied> = deaths.read().filter(|death| !death.raised).collect();
    fallen.sort_by(|a, b| a.position.x.total_cmp(&b.position.x).then(a.position.y.total_cmp(&b.position.y)));
    for death in fallen {
        let at = death.position;
        // Gear first, from its own dice; it lies where the foe fell, so
        // the run's dice roll as they would without it.
        let fallen_as = match (monsters.get(death.entity), dragons.get(death.entity)) {
            (Ok((_, true, _)), _) => Some(Fallen::Elite),
            (Ok(_), _) => Some(Fallen::Monster),
            (_, Ok(_)) => Some(Fallen::Boss),
            _ => None,
        };
        // The one that held a grudge (#559) always leaves an item.
        let sure = matches!(monsters.get(death.entity), Ok((.., true)));
        bosses += u32::from(fallen_as == Some(Fallen::Boss));
        let (gear, dice) = (&tuning.gear, &mut field_rng.gear);
        let item = match fallen_as {
            Some(_) if sure => gear.field_item(run.elapsed, dice),
            Some(Fallen::Elite) => gear.elite_drop(run.elapsed, dice),
            Some(Fallen::Boss) => gear.boss_drop(bosses, chain, run.elapsed, dice),
            Some(Fallen::Monster) | None => None,
        };
        if let Some(item) = item {
            let mut look = library.sprite_frame(SpriteId::GearIcons, gear_icon_frame(item));
            look.color = rarity_glow(tuning.gear.rarity(item));
            commands.spawn((
                look,
                Transform::from_translation(at.extend(layer::PICKUP)),
                Pickup {
                    reward: Reward::Gear(item),
                    position: at,
                    velocity: Vec2::ZERO,
                    phase: fx_rng.range(0.0, std::f32::consts::TAU),
                    rest: Rest::default(),
                },
                Interpolated::default(),
                DespawnOnExit(GameState::InRun),
            ));
        }
        if fallen_as.is_some_and(|fallen| loot.scrolls.roll(fallen, &mut field_rng.scrolls)) {
            commands.spawn((
                library.animated(SpriteId::LoreScroll, PICKUP_FPS),
                Transform::from_translation(at.extend(layer::PICKUP)),
                Pickup {
                    reward: Reward::Scroll,
                    position: at,
                    velocity: Vec2::ZERO,
                    phase: fx_rng.range(0.0, std::f32::consts::TAU),
                    rest: Rest::default(),
                },
                Interpolated::default(),
                DespawnOnExit(GameState::InRun),
            ));
        }
        if let Ok((monster, ..)) = monsters.get(death.entity) {
            let orbs = 1 + rng.index(loot.monster_orbs_max as usize) as u32;
            let times = if double_embers > 0.0 && rng.chance(double_embers) { 2 } else { 1 };
            for share in (0..times).flat_map(|_| shares(monster.xp_reward, orbs)) {
                spawn_pickup(
                    &mut commands,
                    &library,
                    &mut rng,
                    &mut fx_rng,
                    Reward::Embers(share),
                    at,
                    loot.scatter_speed,
                );
            }
            if rng.chance(heart_chance * run.wishes.now().hearts) {
                spawn_pickup(
                    &mut commands,
                    &library,
                    &mut rng,
                    &mut fx_rng,
                    Reward::Heart(heart_heal),
                    at,
                    loot.scatter_speed,
                );
            }
        } else if let Ok(dragon) = dragons.get(death.entity) {
            let (least, most) = loot.dragon_orbs;
            let orbs = least + rng.index((most - least + 1) as usize) as u32;
            for share in shares(dragon.xp_reward, orbs) {
                spawn_pickup(
                    &mut commands,
                    &library,
                    &mut rng,
                    &mut fx_rng,
                    Reward::Embers(share),
                    at,
                    loot.shower_speed,
                );
            }
            for _ in 0..loot.dragon_hearts {
                spawn_pickup(
                    &mut commands,
                    &library,
                    &mut rng,
                    &mut fx_rng,
                    Reward::Heart(heart_heal),
                    at,
                    loot.shower_speed,
                );
            }
            // The chests do not scatter: no draw from the run's
            // dice, so the rest of the run rolls as it did before chests.
            for _ in 0..loot.boss_chests {
                commands.spawn((
                    library.animated(SpriteId::BossChest, PICKUP_FPS),
                    Transform::from_translation(at.extend(layer::PICKUP)),
                    Pickup {
                        reward: Reward::Chest,
                        position: at,
                        velocity: Vec2::ZERO,
                        phase: fx_rng.range(0.0, std::f32::consts::TAU),
                        rest: Rest::default(),
                    },
                    Interpolated::default(),
                    DespawnOnExit(GameState::InRun),
                ));
            }
        }
    }
}

/// Finds, for each pickup that has come to rest near the hero, whether they can
/// walk to it, and if not the nearest place they can (#436). It draws nothing
/// from the run's rng.
pub fn find_shore(
    terrain: Res<Terrain>,
    tuning: Res<Tuning>,
    hero: Single<&Transform, (With<Player>, Without<Pickup>)>,
    mut pickups: Query<&mut Pickup>,
) {
    let tile = |at: Vec2| IVec2::from(WorldMap::tile_coords(at.x, at.y));
    let hero = tile(hero.translation.truncate());
    // The ground kept loaded round the hero.
    let window = Terrain::LOADED_RADIUS * CHUNK_SIZE;
    let slow = tuning.progression.loot.ashore_speed * 0.1;
    let mut route = None;
    for mut pickup in &mut pickups {
        let near = (tile(pickup.position) - hero).abs().max_element() <= window;
        if pickup.rest != Rest::Unknown || !near || pickup.velocity.length() > slow {
            continue;
        }
        let route = route.get_or_insert_with(|| FlowField::around(terrain.tiles(), hero.into(), window));
        pickup.rest = match route.landing(pickup.position.x, pickup.position.y) {
            Some(shore) => Rest::Ashore(shore.into()),
            None => Rest::Settled,
        };
        // It stops here, so it cannot slide on into the water it was found clear of.
        pickup.velocity = Vec2::ZERO;
    }
}

/// Moves pickups: the pop-out settles, the living hero's magnet pulls, and the
/// sprite bobs gently around the resting position.
pub fn drift(
    time: Res<Time>,
    run: Res<RunStats>,
    potions: Res<emberbound_core::PotionEffects>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    hero: Single<(&Transform, &Health), (With<Player>, Without<Pickup>)>,
    mut pickups: Query<(&mut Transform, &mut Pickup)>,
) {
    let dt = time.delta_secs();
    let loot = &tuning.progression.loot;
    let (hero_transform, hero_health) = *hero;
    let hero_position = hero_transform.translation.truncate();
    // The Lodestone Dust (#421) reaches farther.
    let reach = hero_state.stats.pickup_radius * (1.0 + potions.magnet);
    let magnet_radius = if hero_health.is_dead() { 0.0 } else { reach };

    for (mut transform, mut pickup) in &mut pickups {
        let to_hero = hero_position - pickup.position;
        if to_hero.length() < magnet_radius {
            pickup.rest = Rest::Unknown;
            let pull = to_hero.normalize_or_zero() * loot.magnet_speed;
            pickup.velocity = pickup.velocity.lerp(pull, 1.0 - math::exp(-loot.magnet_rate * dt));
        } else if let Rest::Ashore(shore) = pickup.rest {
            pickup.velocity = Vec2::ZERO;
            pickup.position = pickup.position.move_towards(shore, loot.ashore_speed * dt);
            if pickup.position == shore {
                pickup.rest = Rest::Settled;
            }
        } else {
            pickup.velocity *= math::exp(-loot.settle_rate * dt);
        }
        // Paced like every other mover, so the magnet keeps up with a hero
        // walking up or down the screen.
        let step = emberbound_core::ViewAngle::get().pace(pickup.velocity * dt);
        pickup.position += step;
        let bob = math::sin(run.elapsed * BOB_SPEED + pickup.phase) * BOB_HEIGHT;
        transform.translation = (pickup.position + Vec2::Y * bob).extend(layer::PICKUP);
    }
}

/// Ember orbs to fold together: `absorb` are removed and their embers go to
/// `keep`, which then carries `amount`.
#[derive(Debug, PartialEq)]
struct Fold {
    keep: usize,
    absorb: Vec<usize>,
    amount: u32,
}

/// Chooses how to bring `orbs` (position and embers each) down to `cap` by
/// folding the ones farthest from the hero into one. Orbs within the
/// magnet's reach are never touched, so it may fold fewer than needed, and
/// does nothing when fewer than two orbs could be folded.
fn plan_fold(orbs: &[(Vec2, u32)], hero: Vec2, magnet_radius: f32, cap: usize) -> Option<Fold> {
    let excess = orbs.len().checked_sub(cap).filter(|excess| *excess > 0)?;
    let mut far: Vec<(usize, f32)> = orbs
        .iter()
        .enumerate()
        .map(|(index, (position, _))| (index, position.distance(hero)))
        .filter(|(_, distance)| *distance >= magnet_radius)
        .collect();
    // Farthest first; folding n + 1 orbs into one removes n.
    far.sort_by(|a, b| b.1.total_cmp(&a.1));
    far.truncate(excess + 1);
    if far.len() < 2 {
        return None;
    }
    // The nearest of the chosen survives, so the prize stays as close as it was.
    let (keep, _) = far.pop()?;
    let absorb: Vec<usize> = far.into_iter().map(|(index, _)| index).collect();
    let amount = orbs[keep].1 + absorb.iter().map(|index| orbs[*index].1).sum::<u32>();
    Some(Fold { keep, absorb, amount })
}

/// Keeps the number of ember orbs bounded without losing any embers.
pub fn fold_far_orbs(
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    hero: Single<(&Transform, &Health), (With<Player>, Without<Pickup>)>,
    mut pickups: Query<(Entity, &mut Pickup, &mut Transform)>,
    mut commands: Commands,
) {
    let orbs: Vec<(Entity, Vec2, u32)> = pickups
        .iter()
        .filter_map(|(entity, pickup, _)| match pickup.reward {
            Reward::Embers(amount) => Some((entity, pickup.position, amount)),
            Reward::Heart(_) | Reward::Chest | Reward::Gear(_) | Reward::Scroll => None,
        })
        .collect();
    let cap = tuning.progression.loot.max_ember_orbs as usize;
    if orbs.len() <= cap {
        return;
    }
    let (hero_transform, hero_health) = *hero;
    let magnet_radius = if hero_health.is_dead() { 0.0 } else { hero_state.stats.pickup_radius };
    let layout: Vec<(Vec2, u32)> = orbs.iter().map(|(_, position, amount)| (*position, *amount)).collect();
    let Some(fold) = plan_fold(&layout, hero_transform.translation.truncate(), magnet_radius, cap) else {
        return;
    };
    for index in fold.absorb {
        commands.entity(orbs[index].0).try_despawn();
    }
    if let Ok((_, mut pickup, mut transform)) = pickups.get_mut(orbs[fold.keep].0) {
        pickup.reward = Reward::Embers(fold.amount);
        transform.scale = Vec3::new(FOLDED_SCALE, FOLDED_SCALE, 1.0);
    }
}

/// Hands pickups that reached the living hero over to them.
pub fn collect(
    mut hero: Single<(&Transform, &mut Health), With<Player>>,
    mut hero_state: ResMut<HeroState>,
    tuning: Res<Tuning>,
    pickups: Query<(Entity, &Pickup)>,
    mut commands: Commands,
    mut collected: MessageWriter<XpCollected>,
    run: Res<RunStats>,
    // Gear gathered (#422).
    (mut finds, mut picked, mut scrolls): (
        ResMut<RunFinds>,
        MessageWriter<GearPickedUp>,
        MessageWriter<ScrollPickedUp>,
    ),
) {
    let (hero_transform, hero_health) = &mut *hero;
    if hero_health.is_dead() {
        return;
    }
    let hero_position = hero_transform.translation.truncate();
    let collect_radius = tuning.progression.loot.collect_radius;
    for (entity, pickup) in &pickups {
        if pickup.position.distance(hero_position) > collect_radius {
            continue;
        }
        match pickup.reward {
            Reward::Embers(amount) => {
                let richer = (amount as f32 * run.wishes.now().embers).round() as u32;
                collected.write(XpCollected { amount: hero_state.stats.xp_for(richer) });
            }
            Reward::Heart(amount) => hero_health.heal(amount),
            // A choice like a level-up's, of rare and legendary kut only
            // (the app's session deals it).
            Reward::Chest => hero_state.chests += 1,
            Reward::Gear(item) => {
                finds.0.push(item);
                picked.write(GearPickedUp { item, position: pickup.position });
            }
            Reward::Scroll => _ = scrolls.write(ScrollPickedUp { position: pickup.position }),
        }
        commands.entity(entity).try_despawn();
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;
    use emberbound_core::{ActorKind, CorePlugin};
    use emberbound_domain::bestiary::{BossKind, MonsterKind};
    use emberbound_domain::profile::DragonId;

    use super::*;

    /// The shipped loot, which the tests' app plays.
    fn loot() -> emberbound_domain::progression::Loot {
        Tuning::default().progression.loot
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            // The sprite library uploads into these; no renderer is needed.
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_plugins(CorePlugin)
            .insert_resource(GameRng::new(7))
            .init_resource::<FieldDropRng>()
            .add_systems(Update, (drop_loot, collect));
        // Hearts from ordinary monsters are left to chance; keep them out.
        app.world_mut().resource_mut::<HeroState>().stats.heart_chance = 0.0;
        app
    }

    fn spawn_hero(app: &mut App) -> Entity {
        app.world_mut().spawn((Player, Transform::default(), Health::full(100.0))).id()
    }

    fn spawn_pickup_at(app: &mut App, reward: Reward, position: Vec2) -> Entity {
        let pickup = Pickup { reward, position, velocity: Vec2::ZERO, phase: 0.0, rest: Rest::default() };
        app.world_mut().spawn((pickup, Transform::from_translation(position.extend(layer::PICKUP)))).id()
    }

    fn kill(app: &mut App, entity: Entity, kind: ActorKind) {
        app.world_mut().write_message(ActorDied {
            entity,
            kind,
            position: Vec2::new(500.0, 500.0),
            raised: false,
        });
    }

    fn rewards(app: &mut App) -> Vec<Reward> {
        let world = app.world_mut();
        world.query::<&Pickup>().iter(world).map(|pickup| pickup.reward).collect()
    }

    fn embers(rewards: &[Reward]) -> Vec<u32> {
        rewards.iter().filter_map(|r| if let Reward::Embers(n) = r { Some(*n) } else { None }).collect()
    }

    fn hearts(rewards: &[Reward]) -> usize {
        rewards.iter().filter(|r| matches!(r, Reward::Heart(_))).count()
    }

    fn drain<M: Message>(app: &mut App) -> Vec<M> {
        app.world_mut().resource_mut::<Messages<M>>().drain().collect()
    }

    fn total_embers(app: &mut App) -> u32 {
        embers(&rewards(app)).iter().sum()
    }

    /// Loot from one slain bat, with presentation randomness seeded by
    /// `fx_seed`: each pickup's motion and bob phase, then the next roll of
    /// the run's own rng.
    fn bat_loot(fx_seed: u64) -> (Vec<(Vec2, f32)>, u64) {
        let mut app = app();
        app.insert_resource(FxRng(GameRng::new(fx_seed)));
        let bat = app.world_mut().spawn(Monster { kind: MonsterKind::Bat, xp_reward: 9 }).id();
        kill(&mut app, bat, ActorKind::Monster(MonsterKind::Bat));
        app.update();
        let world = app.world_mut();
        let pickups = world.query::<&Pickup>().iter(world).map(|p| (p.velocity, p.phase)).collect();
        (pickups, app.world_mut().resource_mut::<GameRng>().next_u64())
    }

    #[test]
    fn the_bob_phase_never_touches_the_runs_randomness() {
        let (a, roll_a) = bat_loot(1);
        let (b, roll_b) = bat_loot(2);
        assert!(!a.is_empty());
        let velocities = |loot: &[(Vec2, f32)]| loot.iter().map(|(v, _)| *v).collect::<Vec<_>>();
        assert_eq!(velocities(&a), velocities(&b), "same scatter");
        assert_eq!(roll_a, roll_b, "same draws from the run's rng");
        assert_ne!(a, b, "only the bob differs");
    }

    /// Embers from one slain bat worth 9 bonded to `dragon`, with Umbra
    /// sure to double them when `sure`, and the next roll of the run's rng.
    fn bonded_bat_loot(dragon: DragonId, sure: bool) -> (u32, u64) {
        let mut app = app();
        app.world_mut().resource_mut::<HeroState>().dragon = dragon;
        if sure {
            let mut tuning = app.world_mut().resource_mut::<Tuning>();
            tuning.companions.dragons.get_mut(&DragonId::Umbra).unwrap().double_embers = 1.0;
        }
        let bat = app.world_mut().spawn(Monster { kind: MonsterKind::Bat, xp_reward: 9 }).id();
        kill(&mut app, bat, ActorKind::Monster(MonsterKind::Bat));
        app.update();
        (total_embers(&mut app), app.world_mut().resource_mut::<GameRng>().next_u64())
    }

    #[test]
    fn a_raised_monster_drops_nothing_and_draws_nothing() {
        let mut app = app();
        app.world_mut().resource_mut::<HeroState>().stats.heart_chance = 1.0;
        let bat = app.world_mut().spawn(Monster { kind: MonsterKind::Bat, xp_reward: 9 }).id();
        let kind = ActorKind::Monster(MonsterKind::Bat);
        app.world_mut().write_message(ActorDied { entity: bat, kind, position: Vec2::ZERO, raised: true });
        app.update();
        assert!(rewards(&mut app).is_empty(), "no embers and no heart");
        let mut untouched = GameRng::new(7);
        assert_eq!(app.world_mut().resource_mut::<GameRng>().next_u64(), untouched.next_u64());
    }

    #[test]
    fn a_beaten_grudge_always_drops_an_item_of_gear() {
        use emberbound_domain::grudge::{Grudge, GrudgeName};
        let kind = MonsterKind::Bat;
        for (grudge, wanted) in [(true, 1), (false, 0)] {
            let mut app = app();
            let mut tuning = app.world_mut().resource_mut::<Tuning>();
            tuning.gear.field_drops.elite = 0.0;
            let foe = (Monster { kind, xp_reward: 9 }, Elite { quirk: None, size: 1.7 });
            let foe = app.world_mut().spawn(foe).id();
            if grudge {
                let grudge = Grudge { kind, name: GrudgeName::Kindar };
                app.world_mut().entity_mut(foe).insert(GrudgeFoe(grudge));
            }
            kill(&mut app, foe, ActorKind::Monster(kind));
            app.update();
            let gear = rewards(&mut app).iter().filter(|r| matches!(r, Reward::Gear(_))).count();
            assert_eq!(gear, wanted);
        }
    }

    #[test]
    fn umbras_bond_may_drop_a_monsters_embers_twice() {
        assert_eq!(bonded_bat_loot(DragonId::Umbra, true).0, 18);
        let (cinder, cinder_roll) = bonded_bat_loot(DragonId::Cinder, false);
        assert_eq!(cinder, 9);
        // Without the bond no extra die is cast: the run draws as before.
        assert_eq!(cinder_roll, bat_loot(1).1);
    }

    #[test]
    fn nothing_is_folded_at_or_under_the_cap() {
        let orbs = vec![(Vec2::new(500.0, 0.0), 1); 5];
        assert_eq!(plan_fold(&orbs, Vec2::ZERO, 10.0, 5), None);
        assert_eq!(plan_fold(&orbs, Vec2::ZERO, 10.0, 9), None);
        assert_eq!(plan_fold(&[], Vec2::ZERO, 10.0, 0), None);
    }

    #[test]
    fn the_farthest_orbs_fold_into_the_nearest_of_them() {
        // Index = distance rank: orb i lies 100 * (i + 1) units away.
        let orbs: Vec<(Vec2, u32)> =
            (0..6).map(|i| (Vec2::new(100.0 * (i + 1) as f32, 0.0), i + 1)).collect();
        let fold = plan_fold(&orbs, Vec2::ZERO, 10.0, 4).unwrap();
        // Two too many: the three farthest become one.
        assert_eq!(fold.keep, 3);
        let mut absorb = fold.absorb.clone();
        absorb.sort();
        assert_eq!(absorb, vec![4, 5]);
        assert_eq!(fold.amount, 4 + 5 + 6);
        assert_eq!(orbs.len() - fold.absorb.len(), 4);
    }

    #[test]
    fn folding_keeps_every_ember() {
        for (count, cap) in [(10, 3), (40, 39), (300, 250), (7, 1)] {
            let orbs: Vec<(Vec2, u32)> = (0..count)
                .map(|i| (Vec2::from_angle(i as f32) * (50.0 + i as f32 * 3.0), 1 + i % 7))
                .collect();
            let before: u32 = orbs.iter().map(|(_, amount)| amount).sum();
            let fold = plan_fold(&orbs, Vec2::ZERO, 20.0, cap as usize).unwrap();
            let after: u32 = orbs
                .iter()
                .enumerate()
                .filter(|(index, _)| *index != fold.keep && !fold.absorb.contains(index))
                .map(|(_, (_, amount))| amount)
                .sum::<u32>()
                + fold.amount;
            assert_eq!(after, before, "{count} orbs, cap {cap}");
            assert_eq!(count as usize - fold.absorb.len(), cap as usize, "{count} orbs, cap {cap}");
        }
    }

    #[test]
    fn orbs_within_the_magnet_are_never_folded() {
        let near = (Vec2::new(5.0, 0.0), 9);
        let mut orbs = vec![near; 6];
        orbs.push((Vec2::new(400.0, 0.0), 1));
        orbs.push((Vec2::new(300.0, 0.0), 1));
        orbs.push((Vec2::new(200.0, 0.0), 1));
        // Six too many, but only three lie outside the magnet.
        let fold = plan_fold(&orbs, Vec2::ZERO, 34.0, 3).unwrap();
        let touched: Vec<usize> = fold.absorb.iter().copied().chain([fold.keep]).collect();
        assert!(touched.iter().all(|index| *index >= 6), "{touched:?}");
        assert_eq!(fold.amount, 3);

        // With a single far orb there is nothing to fold it into.
        assert_eq!(plan_fold(&orbs[..7], Vec2::ZERO, 34.0, 3), None);
    }

    #[test]
    fn the_ground_never_holds_more_than_the_cap_of_ember_orbs() {
        let mut app = app();
        app.add_systems(Update, fold_far_orbs.after(collect));
        spawn_hero(&mut app);
        let radius = app.world().resource::<HeroState>().stats.pickup_radius;
        let near = spawn_pickup_at(&mut app, Reward::Embers(2), Vec2::new(radius - 5.0, 0.0));
        let heart = spawn_pickup_at(&mut app, Reward::Heart(10.0), Vec2::new(900.0, 900.0));
        for i in 0..loot().max_ember_orbs as usize + 30 {
            spawn_pickup_at(&mut app, Reward::Embers(3), Vec2::from_angle(i as f32) * (100.0 + i as f32));
        }
        let before = total_embers(&mut app);
        app.update();

        let after = rewards(&mut app);
        assert_eq!(embers(&after).len(), loot().max_ember_orbs as usize);
        assert_eq!(total_embers(&mut app), before, "no embers are lost");
        assert_eq!(hearts(&after), 1);
        assert!(app.world().get_entity(heart).is_ok(), "hearts are never folded");
        let near_pickup = app.world().get::<Pickup>(near).expect("an orb in reach is never folded");
        assert!(matches!(near_pickup.reward, Reward::Embers(2)));

        let world = app.world_mut();
        let folded: Vec<u32> = world
            .query::<(&Pickup, &Transform)>()
            .iter(world)
            .filter(|(_, transform)| transform.scale.x == FOLDED_SCALE)
            .filter_map(|(pickup, _)| if let Reward::Embers(n) = pickup.reward { Some(n) } else { None })
            .collect();
        // 31 too many (the near orb counts too): the 32 farthest become one larger orb.
        assert_eq!(folded, vec![3 * 32]);
    }

    #[test]
    fn shares_add_up_and_respect_the_part_count() {
        for total in 0..=40 {
            for parts in 0..=15 {
                let split: Vec<u32> = shares(total, parts).collect();
                assert_eq!(split.iter().sum::<u32>(), total, "total {total}, parts {parts}");
                assert!(split.iter().all(|share| *share > 0), "total {total}, parts {parts}");
                assert!(split.len() as u32 <= parts.max(1), "total {total}, parts {parts}");
            }
        }
    }

    #[test]
    fn nothing_to_share_yields_nothing() {
        assert_eq!(shares(0, 0).count(), 0);
        assert_eq!(shares(0, 3).count(), 0);
        assert_eq!(shares(2, 5).collect::<Vec<_>>(), vec![1, 1]);
    }

    #[test]
    fn a_slain_monster_drops_embers_worth_its_reward() {
        let mut app = app();
        spawn_hero(&mut app);
        for xp_reward in [1, 2, 7, 30] {
            let monster = app.world_mut().spawn(Monster { kind: MonsterKind::Slime, xp_reward }).id();
            kill(&mut app, monster, ActorKind::Monster(MonsterKind::Slime));
            app.update();

            let dropped = rewards(&mut app);
            let orbs = embers(&dropped);
            assert!((1..=loot().monster_orbs_max as usize).contains(&orbs.len()), "{} orbs", orbs.len());
            assert_eq!(orbs.iter().sum::<u32>(), xp_reward);
            assert_eq!(hearts(&dropped), 0);

            let world = app.world_mut();
            let pickups: Vec<Entity> = world.query_filtered::<Entity, With<Pickup>>().iter(world).collect();
            for pickup in pickups {
                world.despawn(pickup);
            }
        }
    }

    #[test]
    fn a_slain_dragon_always_drops_its_hearts() {
        let mut app = app();
        spawn_hero(&mut app);
        let dragon = app.world_mut().spawn(Dragon { kind: BossKind::MossWyrm, xp_reward: 120 }).id();
        kill(&mut app, dragon, ActorKind::Dragon(BossKind::MossWyrm));
        app.update();

        let dropped = rewards(&mut app);
        assert_eq!(hearts(&dropped), loot().dragon_hearts as usize);
        let orbs = embers(&dropped);
        assert!(
            (loot().dragon_orbs.0 as usize..=loot().dragon_orbs.1 as usize).contains(&orbs.len()),
            "{} orbs",
            orbs.len()
        );
        assert_eq!(orbs.iter().sum::<u32>(), 120);
    }

    #[test]
    fn a_slain_dragon_leaves_its_chest_where_it_fell() {
        let mut app = app();
        spawn_hero(&mut app);
        let dragon = app.world_mut().spawn(Dragon { kind: BossKind::MossWyrm, xp_reward: 120 }).id();
        kill(&mut app, dragon, ActorKind::Dragon(BossKind::MossWyrm));
        app.update();

        let world = app.world_mut();
        let chests: Vec<Vec2> = world
            .query::<&Pickup>()
            .iter(world)
            .filter(|pickup| matches!(pickup.reward, Reward::Chest))
            .map(|pickup| pickup.position)
            .collect();
        assert_eq!(chests.len(), loot().boss_chests as usize);
        assert!(chests.iter().all(|at| *at == Vec2::new(500.0, 500.0)), "chests don't scatter");
    }

    /// Water but for the west shore, where the hero stands, and an islet.
    fn lake() -> Terrain {
        use emberbound_domain::world::Tile;
        let tile = |x: i32, y: i32| match (x, y) {
            (0..5, _) | (12, 12) => Tile::Grass,
            _ => Tile::Water,
        };
        let tiles = (0..16).flat_map(|y| (0..16).map(move |x| tile(x, y))).collect();
        Terrain::Valley(WorldMap::from_tiles(16, 16, tiles))
    }

    #[test]
    fn loot_out_of_reach_drifts_to_where_the_hero_can_walk() {
        let mut app = app();
        app.insert_resource(lake());
        app.add_systems(Update, (find_shore, drift).chain().before(collect));
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f32(1.0 / 60.0),
        ));
        let at = |x, y| Vec2::from(WorldMap::tile_center(x, y));
        let hero = spawn_hero(&mut app);
        app.world_mut().get_mut::<Transform>(hero).unwrap().translation = at(1, 1).extend(0.0);
        let sunk = spawn_pickup_at(&mut app, Reward::Chest, at(10, 8));
        let islet = spawn_pickup_at(&mut app, Reward::Heart(5.0), at(12, 12));
        let dry = spawn_pickup_at(&mut app, Reward::Embers(3), at(3, 12));
        for _ in 0..180 {
            app.update();
        }
        let place = |entity| app.world().get::<Pickup>(entity).unwrap().position;
        assert_eq!(place(sunk), at(4, 8), "the nearest shore");
        assert_eq!(place(islet), at(4, 12), "an islet is no use either");
        assert_eq!(place(dry), at(3, 12), "stays where it lies");
    }

    #[test]
    fn a_gathered_chest_is_owed_to_the_hero() {
        let mut app = app();
        spawn_hero(&mut app);
        let chest = spawn_pickup_at(&mut app, Reward::Chest, Vec2::ZERO);
        app.update();

        assert!(app.world().get_entity(chest).is_err(), "a reached chest is gathered");
        assert_eq!(app.world().resource::<HeroState>().chests, 1);
    }

    #[test]
    fn the_living_hero_collects_embers_within_reach() {
        let mut app = app();
        spawn_hero(&mut app);
        app.world_mut().resource_mut::<HeroState>().stats.xp_multiplier = 1.5;
        let near = spawn_pickup_at(&mut app, Reward::Embers(4), Vec2::new(loot().collect_radius - 1.0, 0.0));
        let far = spawn_pickup_at(&mut app, Reward::Embers(4), Vec2::new(loot().collect_radius + 1.0, 0.0));
        app.update();

        assert!(app.world().get_entity(near).is_err(), "a reached pickup is gathered");
        assert!(app.world().get_entity(far).is_ok(), "a distant pickup stays put");
        let collected: Vec<u32> = drain::<XpCollected>(&mut app).iter().map(|m| m.amount).collect();
        assert_eq!(collected, vec![6], "xp goes through the hero's multiplier");
    }

    #[test]
    fn hearts_heal_but_never_beyond_max() {
        let mut app = app();
        let hero = spawn_hero(&mut app);
        app.world_mut().get_mut::<Health>(hero).unwrap().damage(50.0);
        spawn_pickup_at(&mut app, Reward::Heart(20.0), Vec2::ZERO);
        app.update();
        assert_eq!(app.world().get::<Health>(hero).unwrap().current(), 70.0);

        spawn_pickup_at(&mut app, Reward::Heart(20.0), Vec2::ZERO);
        spawn_pickup_at(&mut app, Reward::Heart(20.0), Vec2::ZERO);
        app.update();
        assert_eq!(app.world().get::<Health>(hero).unwrap().current(), 100.0);
        assert_eq!(rewards(&mut app).len(), 0);
        assert!(drain::<XpCollected>(&mut app).is_empty(), "hearts grant no xp");
    }

    #[test]
    fn a_dead_hero_collects_nothing() {
        let mut app = app();
        let hero = spawn_hero(&mut app);
        app.world_mut().get_mut::<Health>(hero).unwrap().damage(1_000.0);
        let orb = spawn_pickup_at(&mut app, Reward::Embers(3), Vec2::ZERO);
        let heart = spawn_pickup_at(&mut app, Reward::Heart(20.0), Vec2::ZERO);
        app.update();

        assert!(app.world().get_entity(orb).is_ok());
        assert!(app.world().get_entity(heart).is_ok());
        assert!(drain::<XpCollected>(&mut app).is_empty());
        assert!(app.world().get::<Health>(hero).unwrap().is_dead());
    }

    /// A boss that leaves a lore scroll (#548): walked over, it is handed to
    /// the app once and gone.
    #[test]
    fn a_scroll_is_gathered_once() {
        let mut app = app();
        app.world_mut().resource_mut::<Tuning>().progression.loot.scrolls.boss = 1.0;
        spawn_hero(&mut app);
        let dragon = app.world_mut().spawn(Dragon { kind: BossKind::MossWyrm, xp_reward: 120 }).id();
        kill(&mut app, dragon, ActorKind::Dragon(BossKind::MossWyrm));
        app.update();
        let scrolls = |app: &mut App| {
            let mut pickups = app.world_mut().query::<&Pickup>();
            pickups.iter(app.world()).filter(|pickup| matches!(pickup.reward, Reward::Scroll)).count()
        };
        assert_eq!(scrolls(&mut app), 1);
        let mut hero = app.world_mut().query_filtered::<&mut Transform, With<Player>>();
        hero.single_mut(app.world_mut()).unwrap().translation = Vec3::new(500.0, 500.0, 0.0);
        app.update();
        app.update();
        assert_eq!(scrolls(&mut app), 0);
        assert_eq!(app.world().resource::<Messages<ScrollPickedUp>>().len(), 1);
    }
}
