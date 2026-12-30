//! # Emberbound audio
//!
//! Plays the game's sounds and music. Every sound is synthesised at
//! start-up by `emberbound_sound` (no audio files) and played when the game
//! says something happened: core's messages, [`GameCue`]s, the hero's
//! health. The music (`music`) is played live, and follows the screen and
//! the fight.
//!
//! What is heard often has several takes, never the same one twice running,
//! and each play varies slightly in pitch and loudness. Each sound has a cap
//! on voices and a crowd of blows is played softer, so big fights don't clip.
//! Sounds are mixed on the profile's buses ([`Bus`]) on top of the master
//! volume, and fall silent while the game is hidden.

// Presentation only: its maths never feeds a run, so the platform's float functions are fine here (#410).
#![allow(clippy::disallowed_methods)]

mod attacks;
mod cues;
mod music;

use bevy::audio::{AudioSinkPlayback, Volume};
use bevy::ecs::system::SystemParam;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::window::{AppLifecycle, WindowOccluded};
use emberbound_core::{GameCue, HeroState, PlayerProfile};
use emberbound_domain::profile::{Bus, Volumes};
use emberbound_domain::weather::WeatherKind;
use emberbound_sound::{SoundId, wav};
use std::collections::HashMap;

/// Synthesis rate: plenty for chiptune-style effects, and cheap.
const SAMPLE_RATE: u32 = 22_050;
/// How far each play strays from the recorded pitch and loudness.
const PITCH_JITTER: f32 = 0.05;
const VOLUME_JITTER: f32 = 0.1;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        // Synthesised while the app is built, so the first menu has sound.
        let bank = SoundBank::synthesise(&mut app.world_mut().resource_mut::<Assets<AudioSource>>());
        app.insert_resource(bank)
            .init_resource::<Hidden>()
            .init_resource::<Queued>()
            .init_resource::<LastTakes>()
            .insert_resource(SoundRng(0x2545_f491_4f6c_dd1d))
            .add_systems(First, |mut queued: ResMut<Queued>| queued.0.clear())
            .add_systems(PreUpdate, (follow_occlusion, follow_lifecycle).chain())
            .add_systems(PostUpdate, apply_volumes);
        cues::register(app);
        music::register(app);
    }
}

/// Every sound, ready to play: all its takes ([`SoundId::takes`]).
#[derive(Resource)]
struct SoundBank(HashMap<SoundId, Vec<Handle<AudioSource>>>);

impl SoundBank {
    fn synthesise(sources: &mut Assets<AudioSource>) -> SoundBank {
        let start = Instant::now();
        let bank = SoundId::ALL
            .into_iter()
            .map(|id| {
                let takes = (0..id.takes()).map(|take| {
                    let bytes = wav(&id.take(take, SAMPLE_RATE), SAMPLE_RATE);
                    sources.add(AudioSource { bytes: bytes.into() })
                });
                (id, takes.collect())
            })
            .collect();
        info!("Synthesised {} sounds in {:?}", SoundId::ALL.len(), start.elapsed());
        SoundBank(bank)
    }
}

/// Voices asked for this frame, per sound. They are spawned through
/// commands, so the [`Voice`] query can't see them until the frame ends;
/// counting them here keeps a burst (ten slimes in one swing) within the
/// limit.
#[derive(Resource, Default)]
struct Queued(HashMap<SoundId, usize>);

/// The takes last played of each sound, the latest first.
#[derive(Resource, Default)]
struct LastTakes(HashMap<SoundId, [Option<usize>; 2]>);

impl LastTakes {
    /// One of `id`'s takes by a draw from `0..1`: never the last one again,
    /// nor the one before it where there are plenty.
    fn draw(&mut self, id: SoundId, share: f32) -> usize {
        let takes = id.takes();
        let last = self.0.entry(id).or_default();
        let barred = if takes >= 4 { &last[..] } else { &last[..1] };
        let free: Vec<usize> = (0..takes).filter(|take| !barred.contains(&Some(*take))).collect();
        let take = free.get((share * free.len() as f32) as usize).copied().unwrap_or(0);
        *last = [Some(take), last[0]];
        take
    }
}

/// The game is hidden (another tab, the app in the background): stay quiet.
#[derive(Resource, Default, PartialEq)]
struct Hidden(bool);

/// Randomness for pitch and loudness, kept apart from the game's own so
/// sound never changes a seeded run.
#[derive(Resource)]
struct SoundRng(u64);

impl SoundRng {
    /// `0..1`.
    fn share(&mut self) -> f32 {
        (self.spread() + 1.0) / 2.0
    }

    /// Mixes in something that differs from one start of the game to the
    /// next, such as how long it has been running for.
    fn stir(&mut self, with: u64) {
        // Never zero, which the generator could not leave.
        self.0 = (self.0 ^ with.wrapping_mul(0x9e37_79b9_7f4a_7c15)).max(1);
    }

    /// `-1..1`.
    fn spread(&mut self) -> f32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        ((self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

/// A sound being played.
#[derive(Component, Debug, Clone, Copy)]
struct Voice {
    id: SoundId,
    /// This play's own loudness, before the mix.
    loudness: f32,
}

/// A sound of the camp or the menus' fire, which fades in and out with the
/// screens it belongs to instead of cutting off.
#[derive(Component, Debug, Clone, Copy)]
struct Ambience {
    /// `0` silent, `1` full.
    fade: f32,
}

/// The bus a sound is mixed on.
fn bus(id: SoundId) -> Bus {
    match id {
        SoundId::UiTap | SoundId::Talk => Bus::Interface,
        SoundId::FireBed | SoundId::FirePop | SoundId::Owl | SoundId::LeafRustle | SoundId::LogSettle => {
            Bus::Music
        }
        _ => Bus::Effects,
    }
}

/// At most this many of a sound play at once.
fn voice_limit(id: SoundId) -> usize {
    match id {
        SoundId::Heartbeat
        | SoundId::DragonRoar
        | SoundId::Gale
        | SoundId::Talk
        | SoundId::Owl
        | SoundId::LeafRustle
        | SoundId::LogSettle => 1,
        // Two beds at different speeds (`cues::hearth_fire`).
        SoundId::FireBed => 2,
        // Blows and deaths come thick: more at once is only noise.
        id if id.attack() || id.death() => 2,
        SoundId::EmberPickup | SoundId::LevelUp | SoundId::BoonPick => 3,
        _ => 4,
    }
}

/// As many voices as may sound together before the next ones are softened.
const CROWD: usize = 5;

/// How loud one more `id` is with `voices` sounding already: the blows, the
/// slain and their embers make room for each other, so a whole horde struck
/// at once is about as loud as a few of it. What tells the player something
/// keeps its loudness.
fn crowded(id: SoundId, voices: usize) -> f32 {
    let common = (id.attack() || id.death() || id == SoundId::EmberPickup) && id != SoundId::CriticalHit;
    if common && voices > CROWD { (CROWD as f32 / voices as f32).sqrt() } else { 1.0 }
}

/// What everything that plays sounds needs.
#[derive(SystemParam)]
pub(crate) struct Speaker<'w, 's> {
    pub(crate) commands: Commands<'w, 's>,
    bank: Res<'w, SoundBank>,
    voices: Query<'w, 's, &'static Voice>,
    profile: Res<'w, PlayerProfile>,
    hidden: Res<'w, Hidden>,
    rng: ResMut<'w, SoundRng>,
    queued: ResMut<'w, Queued>,
    last_takes: ResMut<'w, LastTakes>,
}

impl Speaker<'_, '_> {
    /// Plays `id` once, at `pitch` times its own pitch (give or take a
    /// little), unless as many are already playing as it may.
    fn play(&mut self, id: SoundId, pitch: f32) {
        self.play_at(id, pitch, 1.0);
    }

    /// [`Speaker::play`] at `loudness` times its own.
    fn play_at(&mut self, id: SoundId, pitch: f32, loudness: f32) {
        let speed = pitch * (1.0 + PITCH_JITTER * self.rng.spread());
        let loudness = loudness * (1.0 + VOLUME_JITTER * self.rng.spread());
        self.play_exactly(id, speed, loudness, ());
    }

    /// [`Speaker::play_at`] at exactly `pitch`: a note of a tune.
    fn play_in_tune(&mut self, id: SoundId, pitch: f32, loudness: f32) {
        let loudness = loudness * (1.0 + VOLUME_JITTER * self.rng.spread());
        self.play_exactly(id, pitch, loudness, ());
    }

    /// Plays `id` once at `speed` times its own and at `loudness`, tagged
    /// with `marker`, within the same limit.
    fn play_exactly(&mut self, id: SoundId, speed: f32, loudness: f32, marker: impl Bundle) {
        let playing = self.voices.iter().filter(|voice| voice.id == id).count();
        let effects = self.voices.iter().filter(|voice| bus(voice.id) == Bus::Effects).count();
        let loudness = loudness * crowded(id, effects + self.queued.0.values().sum::<usize>());
        let queued = self.queued.0.entry(id).or_default();
        if playing + *queued >= voice_limit(id) {
            return;
        }
        *queued += 1;
        // Drawn only where there is a choice.
        let take = if id.takes() > 1 { self.last_takes.draw(id, self.rng.share()) } else { 0 };
        let settings = PlaybackSettings {
            volume: Volume::Linear(loudness * self.gain(id)),
            speed,
            ..PlaybackSettings::DESPAWN
        };
        self.commands.spawn((
            AudioPlayer(self.bank.0[&id][take].clone()),
            settings,
            Voice { id, loudness },
            marker,
        ));
    }

    /// Starts `id` looping at `speed` times its own, silent until it fades
    /// in ([`Ambience`]), tagged with `marker`.
    fn start_loop(&mut self, id: SoundId, speed: f32, marker: impl Bundle) {
        let settings = PlaybackSettings { volume: Volume::Linear(0.0), speed, ..PlaybackSettings::LOOP };
        self.commands.spawn((
            AudioPlayer(self.bank.0[&id][0].clone()),
            settings,
            Voice { id, loudness: 1.0 },
            Ambience { fade: 0.0 },
            marker,
        ));
    }

    fn gain(&self, id: SoundId) -> f32 {
        mix(&self.profile.settings.volumes, self.hidden.0, id)
    }
}

/// The loudness a sound plays at before its own variation.
fn mix(volumes: &Volumes, hidden: bool, id: SoundId) -> f32 {
    bus_gain(volumes, hidden, bus(id))
}

/// The loudness of everything on `bus`.
fn bus_gain(volumes: &Volumes, hidden: bool, bus: Bus) -> f32 {
    if hidden { 0.0 } else { volumes.gain(bus) }
}

fn follow_occlusion(mut occlusion: MessageReader<WindowOccluded>, mut hidden: ResMut<Hidden>) {
    if let Some(event) = occlusion.read().last() {
        hidden.set_if_neq(Hidden(event.occluded));
    }
}

/// Phones suspend the app instead of hiding its window. The last frame before
/// that sees the message, so the sounds go quiet with it.
fn follow_lifecycle(mut lifecycle: MessageReader<AppLifecycle>, mut hidden: ResMut<Hidden>) {
    if let Some(state) = lifecycle.read().last() {
        hidden.set_if_neq(Hidden(matches!(state, AppLifecycle::WillSuspend | AppLifecycle::Suspended)));
    }
}

/// Sounds already playing follow the volume settings, the game hiding and
/// the camp's own fades.
fn apply_volumes(
    profile: Res<PlayerProfile>,
    hidden: Res<Hidden>,
    mut sinks: Query<(&Voice, Option<Ref<Ambience>>, &mut AudioSink)>,
) {
    let all = profile.is_changed() || hidden.is_changed();
    for (voice, ambience, mut sink) in &mut sinks {
        if !all && !ambience.as_ref().is_some_and(|ambience| ambience.is_changed()) {
            continue;
        }
        let fade = ambience.map_or(1.0, |ambience| ambience.fade);
        let mix = mix(&profile.settings.volumes, hidden.0, voice.id);
        sink.set_volume(Volume::Linear(voice.loudness * fade * mix));
    }
}

/// Plays the sounds for [`GameCue`]s.
pub(crate) fn play_cues(
    mut cues: MessageReader<GameCue>,
    hero: Option<Res<HeroState>>,
    time: Res<Time>,
    mut pace: Local<attacks::Pace>,
    mut speaker: Speaker,
) {
    for cue in cues.read() {
        let (mut pitch, mut loudness) = (1.0, 1.0);
        let id = match cue {
            GameCue::SwordSwing => {
                let weapon = hero.as_ref().map(|hero| hero.weapon).unwrap_or_default();
                let Some((swing, weight)) = attacks::swing(weapon) else { continue };
                (pitch, loudness) = (weight, pace.beat(time.elapsed_secs()));
                swing
            }
            GameCue::ComboFinisher => SoundId::Finisher,
            GameCue::Dash => SoundId::Dash,
            GameCue::FlameNova => SoundId::FlameNova,
            GameCue::Bulwark => SoundId::Bulwark,
            GameCue::Rally => SoundId::Rally,
            GameCue::DragonRoar => SoundId::DragonRoar,
            GameCue::UiTap => SoundId::UiTap,
            GameCue::Drink => SoundId::Drink,
            GameCue::Trade => SoundId::Coins,
            GameCue::Weather(WeatherKind::Thunderstorm) | GameCue::Thunder => SoundId::Thunder,
            GameCue::Weather(_) => SoundId::Gale,
            GameCue::Wish => SoundId::Rally,
            GameCue::Spark { streak } => {
                // The tune of a run of embers.
                let (pitch, loudness) = cues::ember_note(u32::from(*streak));
                speaker.play_in_tune(SoundId::EmberPickup, pitch, loudness);
                continue;
            }
            GameCue::Talk { voice } => {
                // From the Smith's rumble up, a step a voice.
                pitch = 0.7 + 0.12 * f32::from(*voice);
                SoundId::Talk
            }
        };
        speaker.play_at(id, pitch, loudness);
    }
}

#[cfg(test)]
mod tests {
    use emberbound_sound::night::NIGHT_SOUNDS;

    use super::*;

    #[test]
    fn interface_and_ambience_have_their_own_buses() {
        assert_eq!(bus(SoundId::UiTap), Bus::Interface);
        for id in [SoundId::FireBed, SoundId::FirePop].into_iter().chain(NIGHT_SOUNDS) {
            assert_eq!(bus(id), Bus::Music, "{id:?}: one slider quiets the whole camp");
        }
        assert_eq!(bus(SoundId::BladeHit), Bus::Effects);
    }

    #[test]
    fn hidden_games_are_silent() {
        let volumes = Volumes::default();
        assert!(mix(&volumes, false, SoundId::BladeHit) > 0.0);
        assert_eq!(mix(&volumes, true, SoundId::BladeHit), 0.0);
    }

    #[test]
    fn a_suspended_app_is_silent_until_it_runs_again() {
        let mut app = App::new();
        app.init_resource::<Hidden>().add_message::<AppLifecycle>().add_systems(PreUpdate, follow_lifecycle);
        for (state, hidden) in [
            (AppLifecycle::Running, false),
            (AppLifecycle::WillSuspend, true),
            (AppLifecycle::Suspended, true),
            (AppLifecycle::Running, false),
        ] {
            app.world_mut().write_message(state);
            app.update();
            assert_eq!(app.world().resource::<Hidden>().0, hidden, "{state:?}");
        }
    }

    #[test]
    fn every_sound_may_play_at_least_once() {
        for id in SoundId::ALL {
            assert!(voice_limit(id) >= 1);
        }
    }

    /// Just enough app for a [`Speaker`]: no audio output, so voices stay.
    fn speaker_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<PlayerProfile>()
            .init_resource::<Hidden>()
            .init_resource::<Queued>()
            .init_resource::<LastTakes>()
            .insert_resource(SoundRng(1))
            .insert_resource(SoundBank(
                SoundId::ALL.into_iter().map(|id| (id, vec![Handle::default(); id.takes()])).collect(),
            ))
            .add_systems(First, |mut queued: ResMut<Queued>| queued.0.clear());
        app
    }

    fn voices(app: &mut App, id: SoundId) -> usize {
        let world = app.world_mut();
        world.query::<&Voice>().iter(world).filter(|voice| voice.id == id).count()
    }

    #[test]
    fn a_burst_in_one_frame_stays_within_the_voice_limit() {
        let mut app = speaker_app();
        // Two systems in the same frame, ten plays each.
        let burst = |mut speaker: Speaker| {
            for _ in 0..10 {
                speaker.play(SoundId::SlimeDeath, 1.0);
            }
        };
        app.add_systems(Update, (burst, burst));
        app.update();
        assert_eq!(voices(&mut app, SoundId::SlimeDeath), voice_limit(SoundId::SlimeDeath));

        app.update();
        assert_eq!(
            voices(&mut app, SoundId::SlimeDeath),
            voice_limit(SoundId::SlimeDeath),
            "the next frame sees the voices still playing"
        );
        assert_eq!(voices(&mut app, SoundId::BladeHit), 0);
    }

    #[test]
    fn no_take_is_heard_twice_running_and_all_are_heard() {
        let (mut last, mut rng) = (LastTakes::default(), SoundRng(7));
        for id in SoundId::ALL.into_iter().filter(|id| id.takes() > 1) {
            let drawn: Vec<usize> = (0..200).map(|_| last.draw(id, rng.share())).collect();
            assert!(drawn.windows(2).all(|pair| pair[0] != pair[1]), "{id:?}: {drawn:?}");
            if id.takes() >= 4 {
                assert!(drawn.windows(3).all(|three| three[0] != three[2]), "{id:?}: {drawn:?}");
            }
            assert!((0..id.takes()).all(|take| drawn.contains(&take)), "{id:?}: {drawn:?}");
        }
    }

    #[test]
    fn a_crowd_of_blows_makes_room_but_what_matters_does_not() {
        assert_eq!(crowded(SoundId::BladeHit, CROWD), 1.0);
        assert!(crowded(SoundId::BladeHit, 12) < 0.7);
        for id in [SoundId::CriticalHit, SoundId::HeroHurt, SoundId::LevelUp, SoundId::DragonRoar] {
            assert_eq!(crowded(id, 20), 1.0, "{id:?}");
        }
    }

    #[test]
    fn the_jitter_stays_within_its_bounds() {
        let mut rng = SoundRng(42);
        let spreads: Vec<f32> = (0..1000).map(|_| rng.spread()).collect();
        assert!(spreads.iter().all(|s| (-1.0..1.0).contains(s)));
        assert!(spreads.iter().any(|s| *s < -0.5) && spreads.iter().any(|s| *s > 0.5));
    }
}
