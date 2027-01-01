//! When each sound plays.

use std::collections::HashMap;

use bevy::prelude::*;
use emberbound_core::{
    ActorDied, ActorKind, BoonChosen, Crashed, DamageApplied, Dragon, DuetStruck, GameState, Health,
    HeroState, LeveledUp, PerfectDodged, Player, RideTurned, RunPhase, SpawnProjectile, SpriteId, Team,
    XpCollected,
};
use emberbound_domain::bestiary::MonsterKind;
use emberbound_domain::ride::RideEvent;
use emberbound_sound::SoundId;
use emberbound_sound::night::{FirePops, NightSounds};

use crate::{Ambience, Speaker, attacks, play_cues};

/// How low a foe knocked into something thuds.
const CRASH_PITCH: f32 = 0.7;
/// How low the wings beat that lift the hero.
const WINGS_PITCH: f32 = 0.6;
/// How high a perfect dodge rings.
const DODGE_PITCH: f32 = 2.25;
/// Embers picked up within this many seconds of each other are a run, and
/// chime no closer together than the gap.
const EMBER_RUN_SECONDS: f32 = 0.7;
const EMBER_GAP_SECONDS: f32 = 0.055;
/// The steps a run of embers climbs by: a scale with no wrong notes in it.
const EMBER_SCALE: [f32; 6] = [1.0, 9.0 / 8.0, 5.0 / 4.0, 3.0 / 2.0, 5.0 / 3.0, 2.0];
/// Once at the top, the run wanders about the scale, never far and never
/// ringing the same note twice.
const EMBER_WANDER: [usize; 12] = [3, 4, 2, 3, 1, 2, 4, 3, 5, 4, 2, 4];
/// How much softer each ember of a run is, and the softest.
const EMBER_SOFTER: f32 = 0.03;
const EMBER_SOFTEST: f32 = 0.6;
/// Below this share of health the heart pounds, once per period.
const HEARTBEAT_BELOW: f32 = 0.25;
const HEARTBEAT_SECONDS: f32 = 0.9;

pub(crate) fn register(app: &mut App) {
    app.add_systems(
        Update,
        (play_cues, hits, deaths, embers, milestones, bolts, arrivals, heartbeat, dodges, clashes)
            .run_if(not(emberbound_core::catching_up)),
    )
    .add_systems(Update, (hearth_fire, camp_night, fade_ambience).chain());
}

fn hits(
    time: Res<Time>,
    hero: Option<Res<HeroState>>,
    mut hits: MessageReader<DamageApplied>,
    mut heard: Local<attacks::Hits>,
    mut speaker: Speaker,
) {
    let (mut hurt, mut critical, mut hit) = (false, false, false);
    for event in hits.read() {
        match event.victim {
            ActorKind::Hero => hurt = true,
            _ if event.critical => critical = true,
            _ => hit = true,
        }
    }
    // One of each per frame is plenty, however many blows landed.
    if hurt {
        speaker.play(SoundId::HeroHurt, 1.0);
    }
    if !critical && !hit {
        return;
    }
    let Some((critical, loudness)) = heard.land(time.elapsed_secs(), critical) else { return };
    let (hit, weight) = attacks::hit(hero.map(|hero| hero.weapon).unwrap_or_default());
    speaker.play_at(if critical { SoundId::CriticalHit } else { hit }, weight, loudness);
}

/// The slain, each kind of sound once a frame at most, and like the hits
/// quieter in quick succession: a horde burnt at once falls with one voice.
fn deaths(
    time: Res<Time>,
    mut deaths: MessageReader<ActorDied>,
    mut last: Local<HashMap<SoundId, f32>>,
    mut speaker: Speaker,
) {
    let now = time.elapsed_secs();
    for id in deaths.read().filter_map(|death| death_sound(death.kind)) {
        let since = last.get(&id).map_or(f32::MAX, |last| now - last);
        let Some(loudness) = attacks::hit_loudness(since) else { continue };
        last.insert(id, now);
        speaker.play_at(id, 1.0, loudness);
    }
}

/// What the fall of `kind` sounds like; the hero's is silent.
fn death_sound(kind: ActorKind) -> Option<SoundId> {
    Some(match kind {
        // Buzkar's monsters (#191) borrow the sound of their woods kin.
        ActorKind::Monster(
            MonsterKind::Slime
            | MonsterKind::FrostSlime
            | MonsterKind::Scarab
            | MonsterKind::BogToad
            | MonsterKind::Leech
            | MonsterKind::MagmaSlime
            | MonsterKind::BurstBeetle
            | MonsterKind::CinderBomb,
        ) => SoundId::SlimeDeath,
        ActorKind::Monster(
            MonsterKind::Bat
            | MonsterKind::IceBat
            | MonsterKind::Wisp
            | MonsterKind::Imp
            | MonsterKind::AshWraith
            | MonsterKind::FrostSprite
            | MonsterKind::Vulture
            | MonsterKind::Mosquito,
        ) => SoundId::BatDeath,
        ActorKind::Monster(
            MonsterKind::Goblin
            | MonsterKind::SnowWolf
            | MonsterKind::MummyArcher
            | MonsterKind::DuneScorpion
            | MonsterKind::Drummer
            | MonsterKind::IceThrower
            | MonsterKind::EmberHound,
        ) => SoundId::GoblinDeath,
        ActorKind::Monster(
            MonsterKind::Wyrmling
            | MonsterKind::Yeti
            | MonsterKind::SandWurm
            | MonsterKind::DrownedKnight
            | MonsterKind::ObsidianGolem
            | MonsterKind::Boar
            | MonsterKind::Crocodile,
        ) => SoundId::WyrmlingDeath,
        ActorKind::Dragon(_) => SoundId::DragonRoar,
        ActorKind::Hero => return None,
    })
}

/// The pitch and loudness of ember number `count` of a run, from 0.
pub(crate) fn ember_note(count: u32) -> (f32, f32) {
    let count = count as usize;
    let step = match count.checked_sub(EMBER_SCALE.len()) {
        None => count,
        Some(over) => EMBER_WANDER[over % EMBER_WANDER.len()],
    };
    (EMBER_SCALE[step], (1.0 - EMBER_SOFTER * count as f32).max(EMBER_SOFTEST))
}

/// A run of embers is a little tune, a note a frame at most: a heap of them
/// gathered at once does not ring as one chord.
fn embers(
    time: Res<Time>,
    mut collected: MessageReader<XpCollected>,
    mut run: Local<Option<(u32, f32)>>,
    mut speaker: Speaker,
) {
    if collected.read().count() == 0 {
        return;
    }
    let now = time.elapsed_secs();
    let count = match *run {
        Some((_, last)) if now - last < EMBER_GAP_SECONDS => return,
        Some((count, last)) if now - last <= EMBER_RUN_SECONDS => count + 1,
        _ => 0,
    };
    *run = Some((count, now));
    let (pitch, loudness) = ember_note(count);
    speaker.play_in_tune(SoundId::EmberPickup, pitch, loudness);
}

fn milestones(
    mut levels: MessageReader<LeveledUp>,
    mut boons: MessageReader<BoonChosen>,
    mut speaker: Speaker,
) {
    if levels.read().count() > 0 {
        speaker.play(SoundId::LevelUp, 1.0);
    }
    if boons.read().count() > 0 {
        speaker.play(SoundId::BoonPick, 1.0);
    }
}

/// A perfect dodge (#555) rings soft and high.
fn dodges(mut dodged: MessageReader<PerfectDodged>, mut speaker: Speaker) {
    if dodged.read().count() > 0 {
        speaker.play(SoundId::EmberPickup, DODGE_PITCH);
    }
}

/// A foe knocked into something thuds low (#556); a dragon duet booms (#557);
/// the dragon friend's wings beat as it picks the hero up (#591).
fn clashes(
    mut crashed: MessageReader<Crashed>,
    mut duets: MessageReader<DuetStruck>,
    mut rides: MessageReader<RideTurned>,
    mut speaker: Speaker,
) {
    if rides.read().any(|ride| ride.event == RideEvent::Mounted) {
        speaker.play(SoundId::Dash, WINGS_PITCH);
    }
    if crashed.read().count() > 0 {
        speaker.play(SoundId::BluntHit, CRASH_PITCH);
    }
    if duets.read().count() > 0 {
        speaker.play(SoundId::FlameNova, 1.0);
    }
}

/// Kivo's fire bolts: one sound per volley.
fn bolts(mut shots: MessageReader<SpawnProjectile>, mut speaker: Speaker) {
    if shots.read().any(|shot| shot.team == Team::Hero && shot.sprite == SpriteId::Firebolt) {
        speaker.play(SoundId::DragonBolt, 1.0);
    }
}

/// An elder dragon roars as it lands.
fn arrivals(dragons: Query<(), Added<Dragon>>, mut speaker: Speaker) {
    if !dragons.is_empty() {
        speaker.play(SoundId::DragonRoar, 1.0);
    }
}

/// The heart pounds while the hero is close to death.
fn heartbeat(
    time: Res<Time>,
    phase: Option<Res<State<RunPhase>>>,
    hero: Query<&Health, With<Player>>,
    mut since: Local<f32>,
    mut speaker: Speaker,
) {
    let fighting = phase.is_some_and(|phase| *phase.get() == RunPhase::Fighting);
    let in_danger =
        hero.single().is_ok_and(|health| !health.is_dead() && health.fraction() < HEARTBEAT_BELOW);
    if !fighting || !in_danger {
        *since = HEARTBEAT_SECONDS;
        return;
    }
    *since += time.delta_secs();
    if *since >= HEARTBEAT_SECONDS {
        *since = 0.0;
        speaker.play(SoundId::Heartbeat, 1.0);
    }
}

/// Seconds the fire and the night take to fade in and out with their
/// screens.
const AMBIENCE_FADE_SECONDS: f32 = 1.2;
/// The fire's bed plays twice over at these speeds: the two never line up
/// the same way again while anyone listens.
const FIRE_BED_SPEEDS: [f32; 2] = [1.0, 0.83];

/// The Hearth's fire, under the camp and every menu.
#[derive(Component)]
struct Fire;

/// The camp's night sounds.
#[derive(Component)]
struct Night;

fn by_the_fire(screen: &GameState) -> bool {
    matches!(
        screen,
        GameState::MainMenu
            | GameState::Settings
            | GameState::Licences
            | GameState::Forge
            | GameState::Equipment
            | GameState::Records
            | GameState::Achievements
            | GameState::Scrolls
            | GameState::Ranking
            | GameState::Undercity
            | GameState::EmberVale
            | GameState::Shop
            | GameState::Skins
            | GameState::Potions
            | GameState::Hearth
            | GameState::Heroes
            | GameState::Dragons
            | GameState::Realms
    )
}

/// The fire: a low bed that loops, and pops over it that never do.
fn hearth_fire(
    state: Res<State<GameState>>,
    time: Res<Time>,
    beds: Query<(), (With<Fire>, With<Ambience>)>,
    mut pops: Local<FirePops>,
    mut speaker: Speaker,
) {
    if !by_the_fire(state.get()) {
        return;
    }
    if beds.is_empty() {
        for speed in FIRE_BED_SPEEDS {
            speaker.start_loop(SoundId::FireBed, speed, Fire);
        }
    }
    let pop = pops.tick(time.delta_secs(), &mut || speaker.rng.share());
    if let Some(pop) = pop {
        speaker.play_exactly(pop.id, pop.pitch, pop.loudness, ());
    }
}

/// The camp's night: a sound now and then, far apart (#449).
fn camp_night(
    state: Res<State<GameState>>,
    time: Res<Time>,
    real: Res<Time<Real>>,
    mut night: Local<Option<NightSounds>>,
    mut speaker: Speaker,
) {
    if *state.get() != GameState::Hearth {
        *night = None;
        return;
    }
    if night.is_none() {
        // The game opens here in its very first frame, when no time has
        // passed yet to tell one start of the game from another.
        if real.elapsed().is_zero() {
            return;
        }
        speaker.rng.stir(real.elapsed().as_nanos() as u64);
    }
    // Back at the camp: quiet at first, and in an order of its own.
    let night = night.get_or_insert_default();
    let play = night.tick(time.delta_secs(), &mut || speaker.rng.share());
    if let Some(play) = play {
        speaker.play_exactly(play.id, play.pitch, play.loudness, (Ambience { fade: 1.0 }, Night));
    }
}

/// The fire and the night fade with the screens they belong to.
fn fade_ambience(
    state: Res<State<GameState>>,
    time: Res<Time>,
    mut sounds: Query<(Entity, &mut Ambience, Has<Night>)>,
    mut commands: Commands,
) {
    let step = time.delta_secs() / AMBIENCE_FADE_SECONDS;
    for (entity, mut ambience, night) in &mut sounds {
        let wanted = if night { *state.get() == GameState::Hearth } else { by_the_fire(state.get()) };
        if !wanted && ambience.fade <= step {
            commands.entity(entity).despawn();
        } else if !wanted {
            ambience.fade -= step;
        } else if ambience.fade < 1.0 {
            ambience.fade = (ambience.fade + step).min(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::PlayerProfile;
    use emberbound_sound::night::NIGHT_SOUNDS;

    use super::*;
    use crate::{Hidden, LastTakes, Queued, SoundBank, SoundRng, Voice};

    /// The camp's sounds over states and a silent bank, a tenth of a second
    /// a frame.
    fn camp_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .init_state::<GameState>()
            .init_resource::<PlayerProfile>()
            .init_resource::<Hidden>()
            .init_resource::<Queued>()
            .init_resource::<LastTakes>()
            .insert_resource(SoundRng(1))
            .insert_resource(SoundBank(
                SoundId::ALL.into_iter().map(|id| (id, vec![Handle::default(); id.takes()])).collect(),
            ))
            .add_systems(First, |mut queued: ResMut<Queued>| queued.0.clear())
            .add_systems(Update, (hearth_fire, camp_night, fade_ambience).chain());
        app
    }

    fn go(app: &mut App, screen: GameState, seconds: f32) {
        app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
        for _ in 0..(seconds * 10.0).round() as usize {
            app.update();
        }
    }

    /// The fade of each voice of `ids` there is.
    fn fades(app: &mut App, ids: &[SoundId]) -> Vec<f32> {
        let world = app.world_mut();
        let mut voices = world.query::<(&Voice, &Ambience)>();
        voices.iter(world).filter(|(voice, _)| ids.contains(&voice.id)).map(|(_, a)| a.fade).collect()
    }

    #[test]
    fn the_fire_burns_under_every_menu_and_fades_out_for_a_run() {
        let mut app = camp_app();
        go(&mut app, GameState::MainMenu, 0.5);
        let rising = fades(&mut app, &[SoundId::FireBed]);
        assert!(rising.len() == 2 && rising.iter().all(|fade| *fade > 0.0 && *fade < 1.0), "{rising:?}");
        go(&mut app, GameState::Hearth, 2.0);
        assert_eq!(fades(&mut app, &[SoundId::FireBed]), [1.0, 1.0], "the same fire, not another");
        go(&mut app, GameState::InRun, 0.6);
        let falling = fades(&mut app, &[SoundId::FireBed]);
        assert!(falling.len() == 2 && falling.iter().all(|fade| *fade > 0.0 && *fade < 1.0), "{falling:?}");
        go(&mut app, GameState::InRun, 1.5);
        assert!(fades(&mut app, &[SoundId::FireBed]).is_empty());
    }

    #[test]
    fn the_night_is_heard_at_the_camp_only_and_fades_as_it_is_left() {
        let mut app = camp_app();
        go(&mut app, GameState::MainMenu, 60.0);
        assert!(fades(&mut app, &NIGHT_SOUNDS).is_empty(), "nothing on a menu");
        // No audio output, so what has played stays.
        go(&mut app, GameState::Hearth, 60.0);
        assert!(!fades(&mut app, &NIGHT_SOUNDS).is_empty());
        go(&mut app, GameState::Heroes, 0.6);
        assert!(fades(&mut app, &NIGHT_SOUNDS).iter().all(|fade| *fade > 0.0 && *fade < 1.0));
        go(&mut app, GameState::Heroes, 1.5);
        assert!(fades(&mut app, &NIGHT_SOUNDS).is_empty());
    }

    #[test]
    fn a_run_of_embers_climbs_and_then_wanders() {
        let notes: Vec<(f32, f32)> = (0..60).map(ember_note).collect();
        assert!(notes[..EMBER_SCALE.len()].windows(2).all(|pair| pair[1].0 > pair[0].0));
        assert!(notes.windows(2).all(|pair| pair[1].0 != pair[0].0 && pair[1].1 <= pair[0].1));
        assert!(notes.iter().all(|(pitch, loudness)| *pitch <= 2.0 && *loudness >= EMBER_SOFTEST));
    }

    /// A horde burnt in one step falls with one voice for each kind of
    /// sound, not a stack of the same one (#479).
    #[test]
    fn a_horde_falling_at_once_is_heard_once() {
        let mut app = camp_app();
        app.add_message::<ActorDied>().add_systems(Update, deaths);
        let fallen = [MonsterKind::Bat, MonsterKind::IceBat, MonsterKind::Slime];
        for kind in fallen.into_iter().cycle().take(12) {
            let kind = ActorKind::Monster(kind);
            let died = ActorDied { entity: Entity::PLACEHOLDER, kind, position: Vec2::ZERO, raised: false };
            app.world_mut().write_message(died);
        }
        app.update();
        let world = app.world_mut();
        let mut heard: Vec<SoundId> = world.query::<&Voice>().iter(world).map(|voice| voice.id).collect();
        heard.retain(|id| id.death());
        assert_eq!(heard.len(), 2, "{heard:?}");
        assert!(heard.contains(&SoundId::BatDeath) && heard.contains(&SoundId::SlimeDeath));
    }
}
