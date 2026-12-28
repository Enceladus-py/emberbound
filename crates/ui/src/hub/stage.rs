//! The camp as it is drawn: its ground, props and people are ordinary world
//! sprites, on the isometric ground a run is played on, so the 3D view gives
//! each its voxel twin and lights them by the fire (`view3d`). Presentation
//! only: the camp borrows the run's [`Terrain`] and [`HeroState`] to be drawn
//! with, and a run sets up its own as it starts.
//!
//! What was picked on the screens shows here at once ([`dress`] reads the
//! profile each frame): the hero in the weapon, skin and dye they wear, the
//! dragon by their side, the gear worn on the Quartermaster's table, the
//! belt's potions beside the cauldron, a blade on the anvil glowing in the
//! colour of the Forge branch bought most, and the gate lit in the colour of
//! the realm picked.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use emberbound_core::{
    DailyRun, Facing, FxRng, GameState, Heading, HeroState, MainCamera, Player, PlayerProfile, RunSetup,
    SpriteAnim, SpriteId, SpriteLibrary, Terrain, TorchLight, Tuning, Velocity, ViewAngle, YSort,
    animate_sprites, companion_sprite, facing_toward, gear_icon_frame, hero_cycle, layer,
};
use emberbound_domain::forge::Branch;
use emberbound_domain::gear::Slot;
use emberbound_domain::hub::{CampProp, HubTable, NpcId};
use emberbound_domain::ports::RandomSource;
use emberbound_domain::potions::BELT_SLOTS;
use emberbound_domain::profile::{Profile, RealmId};
use emberbound_domain::world::TILE_SIZE;

use super::CampHero;
use crate::end_screens::gear_rarity_color;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Hearth), lay_ground.in_set(RunSetup::Reset))
        .add_systems(OnEnter(GameState::Hearth), raise.in_set(RunSetup::Spawn))
        .add_systems(
            Update,
            (dress, move_hero, fly_dragon, gesture, catch_fire, rise, follow)
                .chain()
                .after(super::walk)
                .before(super::place)
                .before(animate_sprites)
                .run_if(in_state(GameState::Hearth)),
        );
}

/// Frames a second of the hero, the people, the fire, the dragon, the slower
/// props and the gate's light.
pub(crate) const HERO_FPS: f32 = 8.0;
const IDLE_FPS: f32 = 2.5;
const FIRE_FPS: f32 = 8.0;
pub(crate) const DRAGON_FPS: f32 = 8.0;
const PROP_FPS: f32 = 4.0;
const PORTAL_FPS: f32 = 5.0;
/// The hero's sprite is centred this far above their feet.
pub(crate) const HERO_MIDDLE: f32 = 8.0;
/// How far behind the hero their dragon trots, how quickly it catches up,
/// and how high it hovers and bobs (shares of its height).
const DRAGON_BEHIND: f32 = 20.0;
const DRAGON_RATE: f32 = 4.0;
pub(crate) const HOVER: f32 = 0.28;
const BOB: f32 = 0.12;
const BOB_RATE: f32 = 3.4;
/// How much of the hero's way from the fire the camera follows, and how
/// quickly.
const LEASH: Vec2 = Vec2::new(0.62, 0.7);
/// How far out of the hearth it lets the hero go, and between which shares of
/// another place's reach.
const LET_GO: f32 = 70.0;
const HELD_TO: f32 = 1.5;
const HELD_OVER: f32 = 0.6;
/// How far up the screen from there it looks, so the gate is in sight from
/// where the hero starts.
const LOOK_UP: f32 = 20.0;
const FOLLOW_RATE: f32 = 5.0;
/// How far up the screen it looks from the hero on the cliff (#447): they
/// stand low, under the open sky.
const LOOK_AT_SKY: f32 = 46.0;
/// The torches' frames a second, how long one takes to catch, and the sparks
/// it catches in (and on Low graphics quality), over its foot.
pub(crate) const TORCH_FPS: f32 = 7.0;
const CATCH_SECONDS: f32 = 0.6;
const CATCH_SPARKS: usize = 7;
const CATCH_SPARKS_LOW: usize = 2;
const TORCH_TOP: f32 = 19.0;
/// Seconds between sparks off the fire (and on Low graphics quality), how
/// long each lives, and how fast it climbs the screen.
const SPARK_EVERY: f32 = 0.14;
const SPARK_EVERY_LOW: f32 = 0.6;
const SPARK_SECONDS: f32 = 1.8;
const SPARK_CLIMB: f32 = 26.0;
/// How large the worn gear lies on the table.
const GEAR_SCALE: f32 = 0.6;
/// The sparks a newly picked dragon arrives in.
const ARRIVAL_SPARKS: usize = 14;

/// The fire, in the middle of the camp's map.
fn fire() -> Vec2 {
    let middle = HubTable::MAP_TILES as f32 * 0.5;
    Vec2::splat((middle + 0.5) * TILE_SIZE)
}

/// Where camp point `at` is in the world, however the view turns it.
pub(super) fn to_world(at: Vec2) -> Vec2 {
    fire() + ViewAngle::get().to_ground(at)
}

/// The camp point the world point `at` shows.
pub(crate) fn to_camp(at: Vec2) -> Vec2 {
    ViewAngle::get().to_screen(at - fire())
}

/// Someone of the camp.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Folk(pub(super) NpcId);
/// The anvil, the gate's light, a slot of the Quartermaster's table and one
/// of the belt beside the cauldron: what changes with the profile.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Shows {
    Daily,
    Forge,
    Realm,
    Gear(Slot),
    Potion(usize),
}
/// The hero's dragon, and where it hovers.
#[derive(Component, Debug)]
pub(crate) struct Dragon {
    pub(crate) shown: SpriteId,
    pub(crate) at: Vec2,
}
/// One of the path's torches, by its place in the row.
#[derive(Component, Debug, Clone, Copy)]
struct Torch(usize);
/// A spark off the fire.
#[derive(Component, Debug)]
struct Spark {
    from: Vec2,
    drift: f32,
    age: f32,
}

/// Lays the camp's clearing and dresses the hero, as a run's setup does.
fn lay_ground(
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    mut terrain: ResMut<Terrain>,
    mut hero: ResMut<HeroState>,
) {
    let angle = ViewAngle::get();
    *terrain = Terrain::Valley(tuning.hub.ground(|step| angle.to_screen(step.into()).into()));
    *hero = camp_hero(&profile, &tuning);
}

/// The hero as the profile has them picked.
pub(crate) fn camp_hero(profile: &Profile, tuning: &Tuning) -> HeroState {
    let picked = profile.playable(profile.selected, tuning.realms.objectives_to_unlock);
    let mut hero = HeroState::new(tuning, picked.hero, picked.weapon);
    hero.dragon = tuning.companions.resolve(picked.dragon);
    hero
}

/// The dragon at `hero`'s side, as young as it starts a run.
pub(crate) fn dragon_of(hero: &HeroState, tuning: &Tuning) -> SpriteId {
    let stage = tuning.companions.growth.stage_for(hero.hero, hero.progress.level());
    companion_sprite(hero.dragon, stage)
}

/// Their idle and talking sheets; the gate, the stairs, the board and the bowl have one.
pub(super) fn sheets(npc: NpcId) -> (SpriteId, SpriteId) {
    match npc {
        NpcId::Smith => (SpriteId::SmithIdle, SpriteId::SmithTalk),
        NpcId::Quartermaster => (SpriteId::QuartermasterIdle, SpriteId::QuartermasterTalk),
        NpcId::Alchemist => (SpriteId::AlchemistIdle, SpriteId::AlchemistTalk),
        NpcId::Tailor => (SpriteId::TailorIdle, SpriteId::TailorTalk),
        NpcId::Chronicler => (SpriteId::ChroniclerIdle, SpriteId::ChroniclerTalk),
        NpcId::Storyteller => (SpriteId::StorytellerIdle, SpriteId::StorytellerTalk),
        NpcId::DragonKeeper => (SpriteId::KeeperIdle, SpriteId::KeeperTalk),
        NpcId::RealmGate => (SpriteId::CampGate, SpriteId::CampGate),
        NpcId::Undercity => (SpriteId::CampStairs, SpriteId::CampStairs),
        NpcId::NoticeBoard => (SpriteId::CampBoard, SpriteId::CampBoard),
        NpcId::SparkBowl => (SpriteId::Hearth, SpriteId::Hearth),
    }
}

fn prop_sprite(prop: CampProp) -> (SpriteId, f32) {
    match prop {
        CampProp::Fire => (SpriteId::CampFire, FIRE_FPS),
        // Its frames are the Forge's branches: `dress` picks one.
        CampProp::Anvil => (SpriteId::CampAnvil, 0.0),
        CampProp::Rack => (SpriteId::CampRack, 0.0),
        CampProp::Cauldron => (SpriteId::CampCauldron, PROP_FPS),
        CampProp::Vats => (SpriteId::CampVats, 0.0),
        CampProp::Lectern => (SpriteId::CampLectern, PROP_FPS),
        CampProp::Roost => (SpriteId::CampRoost, 0.0),
        CampProp::Yurt => (SpriteId::CampYurt, 0.0),
        CampProp::Stall => (SpriteId::CampStall, 0.0),
        CampProp::Hay => (SpriteId::CampHay, 0.0),
        CampProp::Balbal => (SpriteId::Balbal, 0.0),
    }
}

/// `id` standing with its foot on camp point `at`; still if `fps` is 0.
fn stand(commands: &mut Commands, library: &SpriteLibrary, id: SpriteId, fps: f32, at: Vec2) -> Entity {
    let mut thing = commands.spawn((
        library.sprite(id),
        Anchor::BOTTOM_CENTER,
        Transform::from_translation(to_world(at).extend(layer::ACTORS)),
        YSort,
        DespawnOnExit(GameState::Hearth),
    ));
    if fps > 0.0 {
        thing.insert(SpriteAnim::looping(library.frames(id), fps));
    }
    thing.id()
}

/// Raises the camp: its props, its people, the hero and their dragon.
pub(super) fn raise(
    mut commands: Commands,
    library: Res<SpriteLibrary>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    hero: Res<HeroState>,
    camp: Res<CampHero>,
    mut camera: Query<&mut Transform, With<MainCamera>>,
) {
    let hub = &tuning.hub;
    for spec in &hub.props {
        let at = Vec2::from(spec.at);
        let (id, fps) = prop_sprite(spec.prop);
        let prop = stand(&mut commands, &library, id, fps, at);
        match spec.prop {
            CampProp::Anvil => _ = commands.entity(prop).insert(Shows::Forge),
            CampProp::Rack => {
                // Along the table's top, just behind its front edge.
                for (index, &slot) in Slot::ALL.iter().enumerate() {
                    let along = (index as f32 - (Slot::ALL.len() - 1) as f32 * 0.5) * 7.5;
                    let item =
                        stand(&mut commands, &library, SpriteId::GearIcons, 0.0, at + Vec2::new(along, 15.0));
                    commands.entity(item).insert((Shows::Gear(slot), Visibility::Hidden));
                }
            }
            CampProp::Cauldron => {
                for slot in 0..BELT_SLOTS {
                    let beside = at + Vec2::new(14.0 + slot as f32 * 7.0, -3.0);
                    let bottle = stand(&mut commands, &library, SpriteId::CampBottles, 0.0, beside);
                    commands.entity(bottle).insert((Shows::Potion(slot), Visibility::Hidden));
                }
            }
            _ => {}
        }
    }
    for (index, &foot) in hub.trail.torches.iter().enumerate() {
        let lit = burns(index, camp.torches);
        let (id, fps) = if lit { (SpriteId::CampTorchLit, TORCH_FPS) } else { (SpriteId::CampTorch, 0.0) };
        let torch = stand(&mut commands, &library, id, fps, foot.into());
        commands.entity(torch).insert((Torch(index), TorchLight(if lit { 1.0 } else { 0.0 })));
    }
    for &foot in &hub.lamps {
        let lamp = stand(&mut commands, &library, SpriteId::CampTorchLit, TORCH_FPS, foot.into());
        commands.entity(lamp).insert(TorchLight(1.0));
    }
    for sign in hub.signs.iter().filter(|sign| hub.sign_shown(sign, profile.camp_runs())) {
        let post = library.sprite(SpriteId::CampSign);
        // Its arm points where it leads.
        let left = hub.arrival(sign.to).is_some_and(|to| to.0 < sign.at.0);
        commands.spawn((
            Sprite { flip_x: left, ..post },
            Anchor::BOTTOM_CENTER,
            Transform::from_translation(to_world(sign.at.into()).extend(layer::ACTORS)),
            YSort,
            DespawnOnExit(GameState::Hearth),
        ));
    }
    for spec in hub.shown(profile.camp_runs()) {
        let at = Vec2::from(spec.at);
        let fps = match spec.npc {
            NpcId::RealmGate => 1.5,
            // Its frames are today's challenge, open or done: `dress` picks.
            NpcId::NoticeBoard => 0.0,
            NpcId::SparkBowl => PROP_FPS,
            _ => IDLE_FPS,
        };
        let id = sheets(spec.npc).0;
        let folk = stand(&mut commands, &library, id, fps, at);
        commands.entity(folk).insert(Folk(spec.npc));
        if library.facings(id) > 1 {
            commands.entity(folk).insert((library.animated(id, fps), Heading::default()));
        }
        if spec.npc == NpcId::NoticeBoard {
            commands.entity(folk).insert(Shows::Daily);
        }
        if spec.npc == NpcId::RealmGate {
            // The light stands in the arch, a step behind its stones.
            let light =
                stand(&mut commands, &library, SpriteId::CampPortal, PORTAL_FPS, at + Vec2::new(0.0, 2.0));
            commands.entity(light).insert(Shows::Realm);
        }
    }
    let at = camp.at.map_or(Vec2::from(hub.start), Vec2::from);
    // Back from someone's screen, the hero still faces them; else the player.
    let near = hub.in_reach(at.into(), profile.camp_runs()).and_then(|npc| hub.spec(npc));
    let look = near.map_or(Vec2::NEG_Y, |spec| Vec2::from(spec.at) - at);
    commands.spawn((
        Player,
        library.animated(hero_cycle(hero.weapon, false), HERO_FPS),
        Transform::from_translation(to_world(at + Vec2::Y * HERO_MIDDLE).extend(layer::ACTORS)),
        Velocity::default(),
        Facing(ViewAngle::get().to_ground(look).normalize_or(Vec2::X)),
        YSort,
        DespawnOnExit(GameState::Hearth),
    ));
    let shown = dragon_of(&hero, &tuning);
    let beside = beside_hero(|spot| hub.open(spot), at, look);
    commands.spawn((
        Dragon { shown, at: beside },
        library.animated(shown, DRAGON_FPS),
        Heading::default(),
        Anchor(Vec2::new(0.0, -HOVER)),
        Transform::from_translation(to_world(beside).extend(layer::ACTORS)),
        YSort,
        DespawnOnExit(GameState::Hearth),
    ));
    if let Ok(mut camera) = camera.single_mut() {
        camera.translation = to_world(aim(hub, at)).extend(camera.translation.z);
    }
}

/// The anvil's frame: cold with nothing bought, else the colour of the branch
/// with the most nodes.
fn forge_glow(profile: &Profile) -> usize {
    let bought = profile.forge.active().bought();
    let count = |branch: Branch| bought.iter().filter(|node| node.branch() == branch).count();
    [(Branch::Blade, 1), (Branch::Hearth, 2), (Branch::Ember, 3)]
        .into_iter()
        .rev()
        .map(|(branch, frame)| (count(branch), frame))
        .max_by_key(|&(nodes, _)| nodes)
        .filter(|&(nodes, _)| nodes > 0)
        .map_or(0, |(_, frame)| frame)
}

/// The colour of the light in the gate: the picked realm's own.
pub(crate) fn realm_light(realm: RealmId) -> Color {
    match realm {
        RealmId::Emberwood => Color::srgb(0.45, 1.0, 0.5),
        RealmId::Frostfang => Color::srgb(0.5, 0.8, 1.0),
        RealmId::Sunscar => Color::srgb(1.0, 0.75, 0.3),
        RealmId::Marsh => Color::srgb(0.7, 0.45, 1.0),
        RealmId::Caldera => Color::srgb(1.0, 0.35, 0.2),
    }
}

/// Shows what the profile has picked, the frame it changes.
#[allow(clippy::type_complexity)]
fn dress(
    mut commands: Commands,
    library: Res<SpriteLibrary>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    daily: Res<DailyRun>,
    mut hero: ResMut<HeroState>,
    mut shows: Query<(&Shows, &mut Sprite, &mut Visibility, &mut Transform), Without<Dragon>>,
    mut dragon: Query<(&mut Dragon, &mut Sprite, &mut SpriteAnim)>,
    mut rng: ResMut<FxRng>,
    mut last: Local<Option<SpriteId>>,
) {
    let picked = camp_hero(&profile, &tuning);
    if (picked.hero, picked.weapon, picked.dragon) != (hero.hero, hero.weapon, hero.dragon) {
        *hero = picked;
    }
    if let Ok((mut dragon, mut sprite, mut anim)) = dragon.single_mut() {
        let wanted = dragon_of(&hero, &tuning);
        if dragon.shown != wanted {
            library.switch(&mut sprite, &mut anim, wanted);
            dragon.shown = wanted;
        }
        // A dragon not seen here before arrives in a burst of sparks.
        if last.replace(wanted).is_some_and(|last| last != wanted) {
            for _ in 0..ARRIVAL_SPARKS {
                let from = dragon.at + Vec2::new(rng.range(-9.0, 9.0), rng.range(-2.0, 10.0));
                spawn_spark(&mut commands, &library, from, rng.range(-7.0, 7.0));
            }
        }
    }
    let belt = profile.satchel.run_belt();
    for (what, mut sprite, mut visibility, mut transform) in &mut shows {
        let frame = match *what {
            Shows::Daily => Some(usize::from(profile.daily.best_on(daily.today).is_some())),
            Shows::Forge => Some(forge_glow(&profile)),
            Shows::Gear(slot) => {
                if transform.scale.x != GEAR_SCALE {
                    transform.scale = Vec3::splat(GEAR_SCALE);
                }
                profile.equipped.get(slot).map(|item| {
                    let tint = gear_rarity_color(tuning.gear.rarity(item));
                    if sprite.color != tint {
                        sprite.color = tint;
                    }
                    gear_icon_frame(item)
                })
            }
            Shows::Potion(slot) => belt.get(slot).map(|potion| potion as usize),
            Shows::Realm => {
                let light = realm_light(profile.selected.realm);
                if sprite.color != light {
                    sprite.color = light;
                }
                continue;
            }
        };
        visibility.set_if_neq(if frame.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(frame) = frame
            && sprite.texture_atlas.as_ref().is_some_and(|atlas| atlas.index != frame)
            && let Some(atlas) = sprite.texture_atlas.as_mut()
        {
            atlas.index = frame;
        }
    }
}

/// Stands the hero where [`CampHero`] has them, walking and facing as they
/// go, or facing whoever they talk to.
#[allow(clippy::type_complexity)]
fn move_hero(
    time: Res<Time>,
    tuning: Res<Tuning>,
    library: Res<SpriteLibrary>,
    hero: Res<HeroState>,
    camp: Res<CampHero>,
    player: Single<
        (&mut Transform, &mut Velocity, &mut Facing, &mut Sprite, &mut SpriteAnim),
        (With<Player>, Without<Dragon>),
    >,
) {
    let Some(at) = camp.at.map(Vec2::from) else { return };
    // Standing, they face whoever they talk to.
    let npc = camp.talking.and_then(|(npc, _)| tuning.hub.spec(npc));
    let look = npc.map(|npc| Vec2::from(npc.at) - at);
    let to = to_world(at + Vec2::Y * HERO_MIDDLE);
    stride(&library, &hero, to, look, time.delta_secs(), player.into_inner());
}

/// Moves the hero's figure to the world point `to`, walking and facing as it
/// goes, or standing and facing `look` on the screen.
pub(crate) fn stride(
    library: &SpriteLibrary,
    hero: &HeroState,
    to: Vec2,
    look: Option<Vec2>,
    dt: f32,
    (mut transform, mut velocity, mut facing, mut sprite, mut anim): (
        Mut<Transform>,
        Mut<Velocity>,
        Mut<Facing>,
        Mut<Sprite>,
        Mut<SpriteAnim>,
    ),
) {
    let moved = to - transform.translation.truncate();
    velocity.0 = if dt > 0.0 && moved.length() > 0.01 { moved / dt } else { Vec2::ZERO };
    if moved != Vec2::ZERO {
        transform.translation = to.extend(transform.translation.z);
    }
    let walking = velocity.0 != Vec2::ZERO;
    let look = if walking { Some(moved) } else { look.map(|look| ViewAngle::get().to_ground(look)) };
    if let Some(look) = look.and_then(Vec2::try_normalize) {
        facing.0 = look;
    }
    let on_screen = ViewAngle::get().to_screen(facing.0);
    let pose = hero_cycle(hero.weapon, walking);
    library.switch(&mut sprite, &mut anim, pose);
    if library.facings(pose) > 1 {
        library.face(&mut sprite, &mut anim, pose, facing_toward(on_screen), None);
    } else {
        sprite.flip_x = on_screen.x < 0.0;
    }
}

/// Where the dragon keeps to while the hero at `at` looks along `ahead` (on
/// the screen): behind them and a little to the fire's side, or wherever near
/// them there is room, so it never hovers over someone or something.
pub(crate) fn beside_hero(open: impl Fn((f32, f32)) -> bool, at: Vec2, ahead: Vec2) -> Vec2 {
    let ahead = ahead.normalize_or(Vec2::NEG_Y);
    let side = if at.x > 0.0 { -1.0 } else { 1.0 };
    let behind = Vec2::new(-ahead.x * DRAGON_BEHIND + side * 9.0, -ahead.y * DRAGON_BEHIND * 0.5);
    // It is as wide as it is tall: room for its wings either side too.
    let room = |by: Vec2| [-6.0, 0.0, 6.0].iter().all(|&x| open((at + by + Vec2::X * x).into()));
    [behind, Vec2::new(side * 19.0, -6.0), Vec2::new(-side * 19.0, -6.0), Vec2::new(side * 9.0, -13.0)]
        .into_iter()
        .find(|&by| room(by))
        .map_or(at + Vec2::new(side * 9.0, -8.0), |by| at + by)
}

/// The dragon trots a little behind the hero, bobbing, and looks their way.
fn fly_dragon(
    time: Res<Time>,
    tuning: Res<Tuning>,
    camp: Res<CampHero>,
    hero: Single<&Facing, With<Player>>,
    library: Res<SpriteLibrary>,
    dragon: Single<Flown>,
) {
    let Some(at) = camp.at.map(Vec2::from) else { return };
    let ahead = ViewAngle::get().to_screen(hero.0).normalize_or(Vec2::X);
    // In the meadow's game it flies where the hero ran (#650).
    let goal = if camp.playing { at } else { beside_hero(|spot| tuning.hub.open(spot), at, ahead) };
    flutter(&time, &library, (at, goal), to_world, dragon.into_inner());
}

/// The parts of the hero's dragon that [`flutter`] moves.
pub(crate) type Flown = (
    &'static mut Dragon,
    &'static mut Transform,
    &'static mut Anchor,
    &'static mut Sprite,
    &'static mut SpriteAnim,
    &'static mut Heading,
);

/// Flies the dragon after the hero at `at` to its `goal` beside them, bobbing;
/// `to_world` is where a point of the place is in the world.
pub(crate) fn flutter(
    time: &Time,
    library: &SpriteLibrary,
    (at, goal): (Vec2, Vec2),
    to_world: impl Fn(Vec2) -> Vec2,
    (mut dragon, mut transform, mut anchor, mut sprite, mut anim, mut heading): (
        Mut<Dragon>,
        Mut<Transform>,
        Mut<Anchor>,
        Mut<Sprite>,
        Mut<SpriteAnim>,
        Mut<Heading>,
    ),
) {
    let ease = 1.0 - (-DRAGON_RATE * time.delta_secs()).exp();
    dragon.at = dragon.at.lerp(goal, ease);
    let to = to_world(dragon.at + Vec2::Y * HERO_MIDDLE);
    transform.translation = to.extend(transform.translation.z);
    let bob = (time.elapsed_secs() * BOB_RATE).sin() * BOB;
    anchor.0.y = -(HOVER + bob);
    let facing = heading.turn(at - dragon.at, time.delta_secs());
    library.face(&mut sprite, &mut anim, dragon.shown, facing, None);
}

/// Where on the screen `npc`, who stands at `at`, looks while alone: at what
/// they work on. The Storyteller plays for the fire and the player both.
fn work_of(hub: &HubTable, npc: NpcId, at: Vec2) -> Vec2 {
    let prop = match npc {
        NpcId::Smith => CampProp::Anvil,
        NpcId::Quartermaster => CampProp::Rack,
        NpcId::Alchemist => CampProp::Cauldron,
        NpcId::Tailor => CampProp::Vats,
        NpcId::Chronicler => CampProp::Lectern,
        NpcId::DragonKeeper => CampProp::Roost,
        _ => return Vec2::new(-1.0, -1.0),
    };
    let work = hub.props.iter().find(|spec| spec.prop == prop);
    work.map_or(Vec2::NEG_Y, |spec| Vec2::from(spec.at) - at)
}

/// The people talk while they greet the hero, and turn to them when they are
/// near; else they turn back to their work.
fn gesture(
    time: Res<Time>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    camp: Res<CampHero>,
    library: Res<SpriteLibrary>,
    mut folk: Query<(&Folk, &mut Sprite, &mut SpriteAnim, &mut Heading)>,
) {
    let hub = &tuning.hub;
    let near = camp.near(hub, profile.camp_runs());
    for (&Folk(npc), mut sprite, mut anim, mut heading) in &mut folk {
        let Some(spec) = hub.spec(npc) else { continue };
        let talking = camp.talking.is_some_and(|(who, _)| who == npc);
        let (idle, talk) = sheets(npc);
        let id = if talking { talk } else { idle };
        library.switch(&mut sprite, &mut anim, id);
        let at = Vec2::from(spec.at);
        let hero = camp.at.filter(|_| talking || near == Some(npc));
        let look = hero.map_or_else(|| work_of(hub, npc, at), |hero| Vec2::from(hero) - at);
        let facing = heading.turn(look, time.delta_secs());
        library.face(&mut sprite, &mut anim, id, facing, None);
    }
}

fn spawn_spark(commands: &mut Commands, library: &SpriteLibrary, from: Vec2, drift: f32) {
    commands.spawn((
        Spark { from, drift, age: 0.0 },
        library.sprite(SpriteId::Spark),
        Transform::from_translation(to_world(from).extend(layer::FX)),
        DespawnOnExit(GameState::Hearth),
    ));
}

/// Sparks climb off the fire, swaying and dwindling.
fn rise(
    time: Res<Time>,
    profile: Res<PlayerProfile>,
    library: Res<SpriteLibrary>,
    mut rng: ResMut<FxRng>,
    mut due: Local<f32>,
    mut sparks: Query<(Entity, &mut Spark, &mut Transform)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (entity, mut spark, mut transform) in &mut sparks {
        spark.age += dt;
        let left = 1.0 - spark.age / SPARK_SECONDS;
        if left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let sway = (spark.age * 4.0 + spark.drift).sin() * 2.0;
        let at = spark.from + Vec2::new(spark.drift * spark.age + sway, SPARK_CLIMB * spark.age);
        transform.translation = to_world(at).extend(layer::FX);
        transform.scale = Vec3::splat(left * 0.8);
    }
    *due -= dt;
    if *due <= 0.0 {
        *due = if profile.settings.graphics.is_low() { SPARK_EVERY_LOW } else { SPARK_EVERY };
        let from = Vec2::new(rng.range(-7.0, 7.0), rng.range(14.0, 24.0));
        spawn_spark(&mut commands, &library, from, rng.range(-6.0, 6.0));
    }
}

/// Whether torch `index` burns, with `lit` those the hero has lit. The first
/// always does: it shows there is a way.
fn burns(index: usize, lit: u32) -> bool {
    index == 0 || lit & 1 << index != 0
}

/// Each torch catches fire as the hero comes near, and stays lit.
fn catch_fire(
    time: Res<Time>,
    tuning: Res<Tuning>,
    profile: Res<PlayerProfile>,
    library: Res<SpriteLibrary>,
    mut camp: ResMut<CampHero>,
    mut torches: Query<(Entity, &Torch, &mut TorchLight, &mut Sprite)>,
    mut rng: ResMut<FxRng>,
    mut commands: Commands,
) {
    let Some(at) = camp.at.map(Vec2::from) else { return };
    let trail = &tuning.hub.trail;
    for (entity, &Torch(index), mut light, mut sprite) in &mut torches {
        if light.0 >= 1.0 {
            continue;
        }
        if light.0 > 0.0 {
            light.0 = (light.0 + time.delta_secs() / CATCH_SECONDS).min(1.0);
            continue;
        }
        let Some(foot) = trail.torches.get(index).copied().map(Vec2::from) else { continue };
        if at.distance(foot) > trail.torch_reach {
            continue;
        }
        camp.torches |= 1 << index;
        light.0 = 0.05;
        *sprite = library.sprite(SpriteId::CampTorchLit);
        commands
            .entity(entity)
            .insert(SpriteAnim::looping(library.frames(SpriteId::CampTorchLit), TORCH_FPS));
        let sparks = if profile.settings.graphics.is_low() { CATCH_SPARKS_LOW } else { CATCH_SPARKS };
        for _ in 0..sparks {
            let from = foot + Vec2::new(rng.range(-3.0, 3.0), TORCH_TOP + rng.range(-2.0, 4.0));
            spawn_spark(&mut commands, &library, from, rng.range(-8.0, 8.0));
        }
    }
}

/// The camp point the camera looks at with the hero at `at`: between them and
/// the fire, so the fire stays in sight; and along the path more and more at
/// them, until on the cliff they stand low under the sky.
pub(super) fn aim(hub: &HubTable, at: Vec2) -> Vec2 {
    let along = hub.along_trail(at.into());
    if along > 0.0 {
        let sky = along * along * (3.0 - 2.0 * along);
        return at * LEASH.lerp(Vec2::ONE, along) + Vec2::Y * LOOK_UP.lerp(LOOK_AT_SKY, sky);
    }
    // Each place holds the camera towards its middle, less and less for one
    // who leaves it: on the ways between, it looks at the hero (#649).
    let hold = |middle: Vec2, share: f32| (middle - at) * (Vec2::ONE - LEASH) * share.clamp(0.0, 1.0);
    let hearth = hold(Vec2::ZERO, 1.0 - hub.beyond_hearth(at.into()) / LET_GO);
    let places: Vec2 = hub
        .places
        .iter()
        .map(|place| hold(place.at.into(), (HELD_TO - place.out(at.into())) / HELD_OVER))
        .sum();
    at + hearth + places + Vec2::Y * LOOK_UP
}

/// The camera leans after the hero.
fn follow(
    time: Res<Time>,
    tuning: Res<Tuning>,
    camp: Res<CampHero>,
    mut camera: Query<&mut Transform, With<MainCamera>>,
) {
    let (Some(at), Ok(mut camera)) = (camp.at.map(Vec2::from), camera.single_mut()) else { return };
    let goal = to_world(aim(&tuning.hub, at));
    let ease = 1.0 - (-FOLLOW_RATE * time.delta_secs()).exp();
    let to = camera.translation.truncate().lerp(goal, ease);
    camera.translation = to.extend(camera.translation.z);
}

#[cfg(test)]
mod tests {
    use emberbound_domain::forge::{ForgeBuild, ForgeBuilds, ForgeNode};
    use emberbound_domain::gear::GearId;
    use emberbound_domain::potions::PotionId;
    use emberbound_domain::profile::{DragonId, HeroId};
    use emberbound_domain::roster::WeaponId;
    use emberbound_domain::world::{TileSource, WorldMap};

    use super::*;

    #[test]
    fn camp_points_and_the_world_agree() {
        let map = HubTable::shipped().ground(|step| step);
        let (x, y) = TileSource::spawn_point(&map);
        assert_eq!(fire(), Vec2::new(x, y), "the fire burns at the map's spawn point");
        assert_eq!(WorldMap::tile_center(0, 0).0, TILE_SIZE * 0.5);
        for at in [Vec2::ZERO, Vec2::new(120.0, -40.0), Vec2::new(-33.0, 71.0)] {
            assert!((to_camp(to_world(at)) - at).length() < 1e-2);
        }
    }

    #[test]
    fn everyone_has_their_own_figure_and_a_talking_one() {
        let mut seen = std::collections::HashSet::new();
        for &npc in NpcId::ALL {
            let (idle, talk) = sheets(npc);
            assert!(seen.insert(idle), "{npc:?}");
            assert!(
                matches!(npc, NpcId::RealmGate | NpcId::NoticeBoard | NpcId::Undercity | NpcId::SparkBowl)
                    || seen.insert(talk),
                "{npc:?}"
            );
        }
    }

    fn change(app: &mut App, change: impl FnOnce(&mut Profile)) {
        change(&mut app.world_mut().resource_mut::<PlayerProfile>());
        app.update();
    }

    fn shown(app: &mut App, wanted: Shows) -> (bool, usize) {
        let mut shows = app.world_mut().query::<(&Shows, &Visibility, &Sprite)>();
        let (_, visibility, sprite) = shows.iter(app.world()).find(|(shows, ..)| **shows == wanted).unwrap();
        (*visibility != Visibility::Hidden, sprite.texture_atlas.as_ref().unwrap().index)
    }

    /// The torches catch one by one as the hero passes, stay lit behind them,
    /// and are dark again once the camp opens anew.
    #[test]
    fn torches_catch_one_by_one_as_the_hero_passes() {
        let mut app = super::super::tests::app();
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ));
        let hub = HubTable::shipped();
        let lit = |app: &mut App| {
            let mut torches = app.world_mut().query::<(&Torch, &TorchLight)>();
            let mut lit: Vec<_> =
                torches.iter(app.world()).map(|(torch, light)| (torch.0, light.0)).collect();
            lit.sort_by_key(|torch| torch.0);
            lit.iter().map(|&(_, light)| light > 0.0).collect::<Vec<_>>()
        };
        let count = |lit: &[bool]| lit.iter().filter(|&&lit| lit).count();
        let all = hub.trail.torches.len();
        assert_eq!(count(&lit(&mut app)), 1, "the first shows the way");
        app.world_mut().resource_mut::<CampHero>().at = Some(hub.trail.path[0]);
        let mut seen = vec![1];
        for &point in &hub.trail.path[1..] {
            while !app.world_mut().resource_mut::<CampHero>().stroll(&hub, point, 1.4) {
                app.update();
                let now = lit(&mut app);
                let burning = count(&now);
                assert!(now[..burning].iter().all(|&lit| lit), "in their order: {now:?}");
                if seen.last() != Some(&burning) {
                    seen.push(burning);
                }
            }
        }
        assert_eq!(seen, (1..=all).collect::<Vec<_>>(), "one at a time, and none goes out");
        let mut visit = |at: (f32, f32)| {
            app.world_mut().resource_mut::<CampHero>().at = Some(at);
            for screen in [GameState::Settings, GameState::Hearth] {
                app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
                app.update();
            }
            count(&lit(&mut app))
        };
        assert_eq!(visit(hub.trail.ledge), all, "back from Settings on the way, still lit");
        assert_eq!(visit(hub.start), 1, "a new night in the camp");
    }

    /// The camera keeps the hero in view all the way, never jumps, and ends
    /// with them under the sky.
    #[test]
    fn the_camera_follows_the_hero_out_to_the_cliff() {
        let hub = HubTable::shipped();
        assert_eq!(aim(&hub, Vec2::ZERO), Vec2::Y * LOOK_UP);
        let ledge = Vec2::from(hub.trail.ledge);
        assert!((aim(&hub, ledge) - ledge - Vec2::Y * LOOK_AT_SKY).length() < 0.01);
        let mut last = aim(&hub, Vec2::new(100.0, -6.0));
        for x in 101..440 {
            let at = Vec2::new(x as f32, -6.0);
            let now = aim(&hub, at);
            assert!((0.0..2.5).contains(&(now.x - last.x)), "{x}: {last} to {now}");
            assert!((at.x - now.x).abs() < 80.0 && (at.y - now.y).abs() < 60.0, "{x}: {now}");
            last = now;
        }
    }

    /// Back from anyone's screen, the dragon waits in the open, not over them
    /// or their things.
    #[test]
    fn the_dragon_waits_in_the_open_beside_the_hero() {
        let hub = HubTable::shipped();
        for spec in &hub.npcs {
            let (mut at, mut way) = (hub.start, None);
            while let Some(next) = hub.step_towards(at, spec.npc, 0.05, &mut way) {
                at = next;
            }
            let hero = Vec2::from(at);
            for ahead in [Vec2::from(spec.at) - hero, Vec2::NEG_Y, Vec2::X, Vec2::NEG_X] {
                let dragon = beside_hero(|spot| hub.open(spot), hero, ahead);
                assert!(hub.open(dragon.into()), "{:?}: {dragon}", spec.npc);
                assert!((8.0..32.0).contains(&dragon.distance(hero)), "{:?}: {dragon}", spec.npc);
            }
        }
    }

    /// The player's own case (#424): pick a dragon at the Dragon keeper's,
    /// leave, and the new dragon is there. And so for every other choice.
    #[test]
    fn what_was_picked_on_a_screen_shows_on_return() {
        let mut app = super::super::tests::app();
        let dragon = |app: &mut App| {
            let mut dragons = app.world_mut().query::<&Dragon>();
            dragons.single(app.world()).unwrap().shown
        };
        assert_eq!(dragon(&mut app), SpriteId::CompanionHatchling);

        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Dragons);
        app.update();
        assert_eq!(app.world_mut().query::<&Dragon>().iter(app.world()).count(), 0, "the camp is left");
        change(&mut app, |profile| {
            profile.unlocked_dragons.extend(DragonId::ALL);
            profile.selected.dragon = DragonId::Volta;
        });
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Hearth);
        app.update();
        assert_eq!(dragon(&mut app), SpriteId::VoltaHatchling, "the new dragon, on the first frame back");

        // The rest as the profile changes, even if the change lands a frame late.
        change(&mut app, |profile| {
            profile.unlocked_heroes.extend(HeroId::ALL);
            profile.unlocked_weapons.extend(HeroId::ALL.iter().flat_map(|hero| hero.armory()));
            (profile.selected.hero, profile.selected.weapon) = (HeroId::Ranger, WeaponId::Crossbow);
        });
        let library = app.world().resource::<SpriteLibrary>().size(SpriteId::HeroIdleRangerCrossbow);
        assert!(library.x > 0.0);
        let hero = app.world().resource::<HeroState>();
        assert_eq!((hero.hero, hero.weapon), (HeroId::Ranger, WeaponId::Crossbow));

        assert_eq!(shown(&mut app, Shows::Gear(Slot::Ring)), (false, 0), "nothing worn, nothing shown");
        change(&mut app, |profile| profile.equipped.wear(GearId::EmberRing));
        assert_eq!(shown(&mut app, Shows::Gear(Slot::Ring)), (true, gear_icon_frame(GearId::EmberRing)));

        assert!(!shown(&mut app, Shows::Potion(0)).0);
        change(&mut app, |profile| {
            profile.satchel.add(PotionId::FuryFlask, 9);
            profile.satchel.set_belt(0, Some(PotionId::FuryFlask));
        });
        assert_eq!(shown(&mut app, Shows::Potion(0)), (true, PotionId::FuryFlask as usize));

        assert_eq!(shown(&mut app, Shows::Forge), (true, 0), "a cold blade");
        change(&mut app, |profile| {
            profile.forge = ForgeBuilds::with_active(ForgeBuild::of([ForgeNode::EmberSpark]));
        });
        assert_eq!(shown(&mut app, Shows::Forge), (true, 3), "glowing in the Ember branch's gold");
    }

    /// Alone they face their work; the hero comes near and they turn to them,
    /// a facing at a time, wherever the hero stands; and back once they go.
    #[test]
    fn people_turn_to_the_hero_and_back_to_their_work() {
        let mut app = super::super::tests::app();
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ));
        let hub = HubTable::shipped();
        let smith = Vec2::from(hub.spec(NpcId::Smith).unwrap().at);
        // The facing the frame shown belongs to.
        let facing = |app: &mut App| {
            let library = app.world().resource::<SpriteLibrary>();
            let per = library.frames(SpriteId::SmithIdle) / library.facings(SpriteId::SmithIdle);
            let mut folk = app.world_mut().query::<(&Folk, &Sprite, &SpriteAnim)>();
            let (_, sprite, anim) = folk.iter(app.world()).find(|(folk, ..)| folk.0 == NpcId::Smith).unwrap();
            let index = sprite.texture_atlas.as_ref().unwrap().index;
            assert!((anim.first..anim.first + per).contains(&index), "frame {index} of another facing");
            assert!(!sprite.flip_x);
            index / per
        };
        let settle = |app: &mut App, at: Vec2| {
            app.world_mut().resource_mut::<CampHero>().at = Some(at.into());
            let mut seen = vec![facing(app)];
            for _ in 0..60 {
                app.update();
                seen.push(facing(app));
            }
            seen.dedup();
            seen
        };
        let away = Vec2::from(hub.start);
        let work = facing_toward(work_of(&hub, NpcId::Smith, smith));
        assert_eq!(settle(&mut app, away).last(), Some(&work), "at the anvil");
        assert_eq!(work, 2, "which is to his right");
        assert_eq!(
            settle(&mut app, smith + Vec2::new(-14.0, 0.0)).last(),
            Some(&6),
            "to the hero on his left"
        );
        let turn = settle(&mut app, smith + Vec2::new(0.0, -14.0));
        assert_eq!(turn, [6, 7, 0], "through the facing between, to the hero below");
        assert_eq!(settle(&mut app, away), [0, 1, 2], "and back to work");
    }

    #[test]
    fn whoever_greets_the_hero_talks_until_they_walk_off() {
        let mut app = super::super::tests::app();
        let talking = |app: &mut App| {
            let library = app.world().resource::<SpriteLibrary>().image(SpriteId::SmithTalk);
            let frames = app.world().resource::<SpriteLibrary>().layout(SpriteId::SmithTalk);
            let mut folk = app.world_mut().query::<(&Folk, &Sprite)>();
            let (_, smith) = folk.iter(app.world()).find(|(folk, _)| folk.0 == NpcId::Smith).unwrap();
            smith.image == library && smith.texture_atlas.as_ref().unwrap().layout == frames
        };
        let at = HubTable::shipped().spec(NpcId::Smith).unwrap().at;
        app.world_mut().resource_mut::<CampHero>().at = Some((at.0, at.1 - 14.0));
        app.update();
        app.world_mut().resource_mut::<CampHero>().talking = Some((NpcId::Smith, 0));
        app.update();
        assert!(talking(&mut app));
        app.world_mut().resource_mut::<CampHero>().at = Some(HubTable::shipped().start);
        app.update();
        app.update();
        assert!(!talking(&mut app), "back to work");
    }
}
