//! The music: each screen and realm has its own track, rendered at
//! start-up by `emberbound_sound`'s tracker, looping seamlessly.
//!
//! What is wanted follows the screen, the run's realm and whether an elder
//! dragon is in the fight ([`Mood`]); a change crossfades the old track out
//! and the new one in. A realm track's combat layer plays in time under its
//! calm layer, loud as the number of monsters near the hero; the dragon's
//! track brings its combat layer in when the dragon enrages. Victory and
//! defeat play a stinger once. All of it is mixed on the Music bus.
//!
//! Presentation only: these systems run in `Update`, read gameplay state
//! and never touch it, and draw no randomness.

use std::collections::HashMap;

use bevy::audio::{AudioSinkPlayback, Volume};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use emberbound_core::{
    Dragon, GameState, Health, HeroState, Monster, Player, PlayerProfile, Tuning, VIEW_HEIGHT,
};
use emberbound_domain::bestiary::DragonPhase;
use emberbound_domain::profile::{Bus, RealmId};
use emberbound_sound::{TrackId, song, wav};

use crate::{Hidden, SAMPLE_RATE, bus_gain};

/// How long one track takes to fade into the next.
const CROSSFADE_SECONDS: f32 = 1.5;
/// Monsters closer than this to the hero count toward the fight's
/// intensity: about the height of the screen around them.
const NEAR: f32 = VIEW_HEIGHT * 0.65;
/// The combat layer is silent with this many monsters near or fewer...
const QUIET_UP_TO: usize = 2;
/// ... and at full with this many or more.
const FIERCE_AT: usize = 14;
/// Seconds the combat layer takes to swell from silent to full, and to die
/// away again: it comes in quickly and lingers after the fight.
const COMBAT_RISE_SECONDS: f32 = 1.0;
const COMBAT_FALL_SECONDS: f32 = 3.0;

pub(crate) fn register(app: &mut App) {
    let bank = MusicBank::render(&mut app.world_mut().resource_mut::<Assets<AudioSource>>());
    app.insert_resource(bank).init_resource::<Mood>().add_systems(Update, (listen, conduct).chain());
}

/// Every track's layers, ready to play.
#[derive(Resource)]
pub(crate) struct MusicBank(HashMap<TrackId, Track>);

pub(crate) struct Track {
    calm: Handle<AudioSource>,
    combat: Option<Handle<AudioSource>>,
    looping: bool,
}

impl MusicBank {
    fn render(sources: &mut Assets<AudioSource>) -> MusicBank {
        let start = Instant::now();
        let mut bytes = 0;
        let mut add = |samples: Vec<i16>, rate| {
            let wav = wav(&samples, rate);
            bytes += wav.len();
            sources.add(AudioSource { bytes: wav.into() })
        };
        let bank = TrackId::ALL
            .into_iter()
            .map(|id| {
                let song = song(id);
                let rate = id.sample_rate(SAMPLE_RATE);
                let rendered = song.render(rate).unwrap_or_else(|error| panic!("{id:?}: {error}"));
                let calm = add(rendered.calm, rate);
                let combat = rendered.combat.map(|samples| add(samples, rate));
                (id, Track { calm, combat, looping: song.looping })
            })
            .collect();
        info!(
            "Rendered {} music tracks ({:.1} MB) in {:?}",
            TrackId::ALL.len(),
            bytes as f32 / 1_048_576.0,
            start.elapsed()
        );
        MusicBank(bank)
    }

    /// A bank of empty handles, for tests: nothing plays without audio
    /// output anyway.
    #[cfg(test)]
    pub(crate) fn silent() -> MusicBank {
        let bank = TrackId::ALL
            .into_iter()
            .map(|id| {
                let song = song(id);
                let combat = song.combat.map(|_| Handle::default());
                (id, Track { calm: Handle::default(), combat, looping: song.looping })
            })
            .collect();
        MusicBank(bank)
    }
}

/// What the music should be doing: the track wanted, and how loud its
/// combat layer should be (`0..=1`).
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Mood {
    pub(crate) track: Option<TrackId>,
    pub(crate) combat: f32,
}

/// One layer of a track being played.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Music {
    pub(crate) track: TrackId,
    /// The combat layer, rather than the calm one.
    pub(crate) combat: bool,
    /// The crossfade: `0` silent, `1` full.
    pub(crate) fade: f32,
    /// The layer's own level: always `1` for a calm layer.
    pub(crate) level: f32,
}

impl Music {
    fn volume(&self, gain: f32) -> f32 {
        gain * self.fade * self.level
    }
}

/// The track for a screen.
pub(crate) fn wanted(screen: &GameState, realm: RealmId, fight: Option<DragonPhase>) -> TrackId {
    match screen {
        GameState::MainMenu
        | GameState::Settings
        | GameState::Licences
        | GameState::Forge
        | GameState::Equipment
        | GameState::Records
        | GameState::Achievements
        | GameState::Scrolls
        | GameState::Undercity
        | GameState::EmberVale
        | GameState::Shop
        | GameState::Skins
        | GameState::Potions
        | GameState::Hearth
        | GameState::Heroes
        | GameState::Dragons
        | GameState::Realms => TrackId::Hearth,
        GameState::InRun if fight.is_some() => TrackId::ElderDragon,
        GameState::InRun => realm_track(realm),
        GameState::Victory => TrackId::Victory,
        GameState::GameOver => TrackId::Defeat,
    }
}

/// A realm's own track.
fn realm_track(realm: RealmId) -> TrackId {
    match realm {
        RealmId::Emberwood => TrackId::Emberwood,
        RealmId::Frostfang => TrackId::Frostfang,
        RealmId::Sunscar => TrackId::Sunscar,
        RealmId::Marsh => TrackId::Marsh,
        RealmId::Caldera => TrackId::Caldera,
    }
}

/// How fierce the fight is, `0..=1`, from the monsters near the hero.
pub(crate) fn intensity(nearby: usize) -> f32 {
    let over = nearby.saturating_sub(QUIET_UP_TO) as f32;
    (over / (FIERCE_AT - QUIET_UP_TO) as f32).min(1.0)
}

/// How loud `track`'s combat layer should be.
pub(crate) fn combat_level(track: TrackId, nearby: usize, fight: Option<DragonPhase>) -> f32 {
    match track {
        TrackId::ElderDragon => f32::from(u8::from(fight == Some(DragonPhase::Enraged))),
        TrackId::Emberwood | TrackId::Frostfang | TrackId::Sunscar | TrackId::Marsh | TrackId::Caldera => {
            intensity(nearby)
        }
        TrackId::Hearth | TrackId::Victory | TrackId::Defeat => 0.0,
    }
}

/// `current` moved toward `target` by `dt` seconds at the combat layer's
/// rates.
pub(crate) fn approach(current: f32, target: f32, dt: f32) -> f32 {
    if current < target {
        (current + dt / COMBAT_RISE_SECONDS).min(target)
    } else {
        (current - dt / COMBAT_FALL_SECONDS).max(target)
    }
}

/// Reads the screen and the fight into the [`Mood`].
fn listen(
    screen: Res<State<GameState>>,
    hero_state: Res<HeroState>,
    tuning: Res<Tuning>,
    hero: Query<&Transform, With<Player>>,
    monsters: Query<&Transform, With<Monster>>,
    dragons: Query<(&Dragon, &Health)>,
    mut mood: ResMut<Mood>,
) {
    let in_run = *screen.get() == GameState::InRun;
    // An elder dragon still standing; enraged if any of them is.
    let fight = dragons
        .iter()
        .filter(|(_, health)| in_run && !health.is_dead())
        .map(|(dragon, health)| tuning.bestiary.dragon(dragon.kind).phase(health.fraction()))
        .max_by_key(|phase| *phase == DragonPhase::Enraged);
    let nearby = match hero.single() {
        Ok(hero) if in_run => {
            let at = hero.translation.truncate();
            monsters.iter().filter(|monster| monster.translation.truncate().distance(at) < NEAR).count()
        }
        _ => 0,
    };
    let track = wanted(screen.get(), hero_state.realm, fight);
    mood.set_if_neq(Mood { track: Some(track), combat: combat_level(track, nearby, fight) });
}

/// Starts the wanted track, crossfades the rest out, moves the combat
/// layers toward the mood and sets every layer's volume.
fn conduct(
    time: Res<Time>,
    mood: Res<Mood>,
    bank: Res<MusicBank>,
    profile: Res<PlayerProfile>,
    hidden: Res<Hidden>,
    mut playing: Local<Option<TrackId>>,
    mut layers: Query<(Entity, &mut Music, Option<&mut AudioSink>)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let gain = bus_gain(&profile.settings.volumes, hidden.0, Bus::Music);
    if mood.track != *playing {
        *playing = mood.track;
        // A track still fading out comes back; any other starts afresh.
        let fading = mood.track.is_some_and(|track| layers.iter().any(|(_, music, _)| music.track == track));
        if let Some(track) = mood.track.filter(|_| !fading) {
            start(&mut commands, &bank, track, mood.combat, gain);
        }
    }
    for (entity, mut music, sink) in &mut layers {
        let fade = dt / CROSSFADE_SECONDS;
        if Some(music.track) == *playing {
            music.fade = (music.fade + fade).min(1.0);
            if music.combat {
                music.level = approach(music.level, mood.combat, dt);
            }
        } else {
            music.fade -= fade;
            if music.fade <= 0.0 {
                commands.entity(entity).despawn();
                continue;
            }
        }
        if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(music.volume(gain)));
        }
    }
}

/// Spawns `track`'s layers. A loop fades in; a stinger plays at once.
fn start(commands: &mut Commands, bank: &MusicBank, track: TrackId, combat: f32, gain: f32) {
    let Some(sources) = bank.0.get(&track) else { return };
    let (fade, mode) = match sources.looping {
        true => (0.0, PlaybackSettings::LOOP),
        false => (1.0, PlaybackSettings::DESPAWN),
    };
    let layers = [(false, Some(&sources.calm), 1.0), (true, sources.combat.as_ref(), combat)];
    // Both layers spawn together, so they start and loop in time.
    for (is_combat, source, level) in layers {
        let Some(source) = source else { continue };
        let music = Music { track, combat: is_combat, fade, level };
        let settings = PlaybackSettings { volume: Volume::Linear(music.volume(gain)), ..mode };
        commands.spawn((AudioPlayer(source.clone()), settings, music));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use emberbound_core::RunPhase;
    use emberbound_domain::bestiary::{BossKind, MonsterKind};

    use super::*;

    #[test]
    fn every_screen_has_its_track() {
        let realm = RealmId::Emberwood;
        for screen in [
            GameState::MainMenu,
            GameState::Settings,
            GameState::Licences,
            GameState::Forge,
            GameState::Equipment,
            GameState::Records,
            GameState::Achievements,
            GameState::Scrolls,
            GameState::Undercity,
            GameState::EmberVale,
            GameState::Shop,
            GameState::Skins,
            GameState::Potions,
            GameState::Hearth,
            GameState::Heroes,
            GameState::Dragons,
            GameState::Realms,
        ] {
            assert_eq!(wanted(&screen, realm, None), TrackId::Hearth, "{screen:?}");
        }
        assert_eq!(wanted(&GameState::InRun, realm, None), TrackId::Emberwood);
        assert_eq!(wanted(&GameState::InRun, realm, Some(DragonPhase::Stalking)), TrackId::ElderDragon);
        assert_eq!(wanted(&GameState::InRun, realm, Some(DragonPhase::Enraged)), TrackId::ElderDragon);
        assert_eq!(wanted(&GameState::Victory, realm, None), TrackId::Victory);
        assert_eq!(wanted(&GameState::GameOver, realm, None), TrackId::Defeat);
        let mut realm_tracks = Vec::new();
        for &realm in RealmId::ALL {
            let track = wanted(&GameState::InRun, realm, None);
            assert!(song(track).combat.is_some(), "{realm:?}");
            assert!(!realm_tracks.contains(&track), "{realm:?} shares {track:?}");
            realm_tracks.push(track);
            assert_eq!(wanted(&GameState::InRun, realm, Some(DragonPhase::Stalking)), TrackId::ElderDragon);
        }
    }

    #[test]
    fn the_combat_layer_follows_the_monsters_near_and_the_dragons_rage() {
        assert_eq!(intensity(0), 0.0);
        assert_eq!(intensity(QUIET_UP_TO), 0.0);
        assert!(intensity(QUIET_UP_TO + 1) > 0.0);
        assert!(intensity(8) < intensity(10));
        assert_eq!(intensity(FIERCE_AT), 1.0);
        assert_eq!(intensity(500), 1.0);
        for &realm in RealmId::ALL {
            let track = realm_track(realm);
            assert_eq!(combat_level(track, FIERCE_AT, None), 1.0, "{track:?}");
            assert_eq!(combat_level(track, QUIET_UP_TO, None), 0.0, "{track:?}");
        }
        assert_eq!(combat_level(TrackId::Hearth, FIERCE_AT, None), 0.0);
        assert_eq!(combat_level(TrackId::ElderDragon, 0, Some(DragonPhase::Stalking)), 0.0);
        assert_eq!(combat_level(TrackId::ElderDragon, 0, Some(DragonPhase::Enraged)), 1.0);
    }

    #[test]
    fn the_combat_layer_swells_fast_and_lingers() {
        assert_eq!(approach(0.0, 1.0, COMBAT_RISE_SECONDS / 2.0), 0.5);
        assert_eq!(approach(0.0, 0.3, 10.0), 0.3, "never overshoots");
        assert!((approach(1.0, 0.0, COMBAT_RISE_SECONDS / 2.0) - 0.5).abs() > 0.2, "falls slower");
        assert_eq!(approach(1.0, 0.0, COMBAT_FALL_SECONDS), 0.0);
    }

    /// The music systems over states and a silent bank, a tenth of a second
    /// a frame.
    fn music_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .init_state::<GameState>()
            .add_sub_state::<RunPhase>()
            .init_resource::<HeroState>()
            .init_resource::<Tuning>()
            .init_resource::<PlayerProfile>()
            .init_resource::<Hidden>()
            .insert_resource(MusicBank::silent())
            .init_resource::<Mood>()
            .add_systems(Update, (listen, conduct).chain());
        app
    }

    fn seconds(app: &mut App, seconds: f32) {
        for _ in 0..(seconds * 10.0).round() as usize {
            app.update();
        }
    }

    fn layers(app: &mut App) -> Vec<Music> {
        let world = app.world_mut();
        let mut layers: Vec<Music> = world.query::<&Music>().iter(world).copied().collect();
        layers.sort_by_key(|music| (music.track as u8, music.combat));
        layers
    }

    fn go(app: &mut App, screen: GameState) {
        app.world_mut().resource_mut::<NextState<GameState>>().set(screen);
    }

    #[test]
    fn screens_crossfade_from_one_track_to_the_next() {
        let mut app = music_app();
        seconds(&mut app, 2.0);
        assert_eq!(
            layers(&mut app),
            vec![Music { track: TrackId::Hearth, combat: false, fade: 1.0, level: 1.0 }],
            "the Hearth plays on the main menu"
        );

        go(&mut app, GameState::InRun);
        seconds(&mut app, 0.8);
        let midway = layers(&mut app);
        let hearth = midway.iter().find(|music| music.track == TrackId::Hearth).unwrap();
        let realm = midway.iter().find(|music| music.track == TrackId::Emberwood && !music.combat).unwrap();
        assert!(hearth.fade > 0.0 && hearth.fade < 1.0 && realm.fade > 0.0 && realm.fade < 1.0, "{midway:?}");
        assert!(midway.iter().any(|music| music.track == TrackId::Emberwood && music.combat));

        seconds(&mut app, 1.5);
        let tracks: Vec<_> = layers(&mut app).iter().map(|music| (music.track, music.combat)).collect();
        assert_eq!(tracks, vec![(TrackId::Emberwood, false), (TrackId::Emberwood, true)]);

        // Back to the menu before the realm has faded out: it fades back in.
        go(&mut app, GameState::Records);
        seconds(&mut app, 0.5);
        go(&mut app, GameState::MainMenu);
        seconds(&mut app, 0.5);
        assert_eq!(layers(&mut app).iter().filter(|music| music.track == TrackId::Hearth).count(), 1);
    }

    #[test]
    fn an_elder_dragon_brings_its_track_and_its_rage_the_combat_layer() {
        let mut app = music_app();
        go(&mut app, GameState::InRun);
        seconds(&mut app, 2.0);
        let dragon = app
            .world_mut()
            .spawn((Dragon { kind: BossKind::MossWyrm, xp_reward: 0 }, Health::full(100.0)))
            .id();
        seconds(&mut app, 2.0);
        let tracks: Vec<_> =
            layers(&mut app).iter().map(|music| (music.track, music.combat, music.level)).collect();
        assert_eq!(tracks, vec![(TrackId::ElderDragon, false, 1.0), (TrackId::ElderDragon, true, 0.0)]);

        app.world_mut().get_mut::<Health>(dragon).unwrap().damage(90.0);
        seconds(&mut app, 1.5);
        assert_eq!(layers(&mut app)[1].level, 1.0, "the enraged dragon brings in the combat layer");

        app.world_mut().get_mut::<Health>(dragon).unwrap().damage(100.0);
        seconds(&mut app, 2.0);
        assert!(layers(&mut app).iter().all(|music| music.track == TrackId::Emberwood), "back to the realm");
    }

    #[test]
    fn the_combat_layer_rises_with_monsters_near_the_hero() {
        let mut app = music_app();
        go(&mut app, GameState::InRun);
        app.world_mut().spawn((Player, Transform::default()));
        // A crowd, but far away.
        let crowd: Vec<Entity> = (0..20)
            .map(|i| {
                let at = Vec3::new(NEAR * 3.0 + i as f32, 0.0, 0.0);
                app.world_mut()
                    .spawn((
                        Monster { kind: MonsterKind::Slime, xp_reward: 1 },
                        Transform::from_translation(at),
                    ))
                    .id()
            })
            .collect();
        seconds(&mut app, 2.0);
        let combat = |app: &mut App| layers(app).into_iter().find(|music| music.combat).unwrap().level;
        assert_eq!(combat(&mut app), 0.0, "monsters out of reach don't count");

        for (i, &monster) in crowd.iter().enumerate() {
            let at = Vec3::new(NEAR * 0.5, i as f32, 0.0);
            app.world_mut().get_mut::<Transform>(monster).unwrap().translation = at;
        }
        seconds(&mut app, 0.5);
        let rising = combat(&mut app);
        assert!(rising > 0.3 && rising < 1.0, "{rising}");
        seconds(&mut app, 1.0);
        assert_eq!(combat(&mut app), 1.0);

        for &monster in &crowd {
            app.world_mut().despawn(monster);
        }
        seconds(&mut app, 1.0);
        let falling = combat(&mut app);
        assert!(falling > 0.5 && falling < 1.0, "it lingers: {falling}");
        seconds(&mut app, 3.0);
        assert_eq!(combat(&mut app), 0.0);
    }

    #[test]
    fn the_music_follows_the_music_bus_and_a_stinger_plays_at_once() {
        let mut app = music_app();
        seconds(&mut app, 2.0);
        let hearth = layers(&mut app)[0];
        let volumes = app.world().resource::<PlayerProfile>().settings.volumes;
        assert_eq!(hearth.volume(bus_gain(&volumes, false, Bus::Music)), volumes.gain(Bus::Music));
        assert_eq!(hearth.volume(bus_gain(&volumes, true, Bus::Music)), 0.0, "silent while hidden");

        let stinger_volume = |app: &mut App, screen| {
            go(app, screen);
            app.update();
            app.update();
            let world = app.world_mut();
            let (music, settings) = world
                .query::<(&Music, &PlaybackSettings)>()
                .iter(world)
                .find(|(music, _)| !song(music.track).looping)
                .map(|(music, settings)| (*music, *settings))
                .unwrap();
            assert_eq!(music.fade, 1.0, "a stinger doesn't fade in");
            settings.volume
        };
        assert_eq!(stinger_volume(&mut app, GameState::Victory), Volume::Linear(volumes.gain(Bus::Music)));

        go(&mut app, GameState::MainMenu);
        seconds(&mut app, 2.0);
        app.world_mut().resource_mut::<PlayerProfile>().settings.volumes.music = 0;
        assert_eq!(stinger_volume(&mut app, GameState::GameOver), Volume::Linear(0.0));
    }
}
