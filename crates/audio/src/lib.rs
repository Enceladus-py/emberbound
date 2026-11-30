//! # Emberbound audio
//!
//! Plays the game's sounds. Every sound is synthesised at start-up by
//! `emberbound_sound` (no audio files) and played when the game says
//! something happened: core's messages, [`GameCue`]s, the hero's health.
//!
//! Each play varies slightly in pitch and loudness so repeats never sound
//! robotic, and each sound has a cap on voices so big fights don't clip.
//! Sounds are mixed on the profile's buses ([`Bus`]) on top of the master
//! volume, and fall silent while the game is hidden.

mod cues;

use bevy::audio::{AudioSinkPlayback, Volume};
use bevy::ecs::system::SystemParam;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::window::WindowOccluded;
use emberbound_core::{GameCue, PlayerProfile};
use emberbound_domain::profile::{Bus, Volumes};
use emberbound_sound::{SoundId, render, sound, wav};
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
            .insert_resource(SoundRng(0x2545_f491_4f6c_dd1d))
            .add_systems(PreUpdate, follow_occlusion)
            .add_systems(PostUpdate, apply_volumes);
        cues::register(app);
    }
}

/// Every sound, ready to play.
#[derive(Resource)]
struct SoundBank(HashMap<SoundId, Handle<AudioSource>>);

impl SoundBank {
    fn synthesise(sources: &mut Assets<AudioSource>) -> SoundBank {
        let start = Instant::now();
        let bank = SoundId::ALL
            .into_iter()
            .map(|id| {
                let bytes = wav(&render(&sound(id), SAMPLE_RATE), SAMPLE_RATE);
                (id, sources.add(AudioSource { bytes: bytes.into() }))
            })
            .collect();
        info!("Synthesised {} sounds in {:?}", SoundId::ALL.len(), start.elapsed());
        SoundBank(bank)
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

/// The bus a sound is mixed on.
fn bus(id: SoundId) -> Bus {
    match id {
        SoundId::UiTap => Bus::Interface,
        SoundId::FireCrackle => Bus::Music,
        _ => Bus::Effects,
    }
}

/// At most this many of a sound play at once.
fn voice_limit(id: SoundId) -> usize {
    match id {
        SoundId::Heartbeat | SoundId::DragonRoar | SoundId::FireCrackle => 1,
        SoundId::EmberPickup | SoundId::LevelUp | SoundId::BoonPick => 3,
        _ => 4,
    }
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
}

impl Speaker<'_, '_> {
    /// Plays `id` once, at `pitch` times its own pitch (give or take a
    /// little), unless as many are already playing as it may.
    fn play(&mut self, id: SoundId, pitch: f32) {
        if self.voices.iter().filter(|voice| voice.id == id).count() >= voice_limit(id) {
            return;
        }
        let loudness = 1.0 + VOLUME_JITTER * self.rng.spread();
        let speed = pitch * (1.0 + PITCH_JITTER * self.rng.spread());
        let settings = PlaybackSettings {
            volume: Volume::Linear(loudness * self.gain(id)),
            speed,
            ..PlaybackSettings::DESPAWN
        };
        self.commands.spawn((AudioPlayer(self.bank.0[&id].clone()), settings, Voice { id, loudness }));
    }

    /// Starts `id` looping, tagged with `marker`, at its own pitch.
    fn start_loop(&mut self, id: SoundId, marker: impl Bundle) {
        let settings = PlaybackSettings { volume: Volume::Linear(self.gain(id)), ..PlaybackSettings::LOOP };
        self.commands.spawn((
            AudioPlayer(self.bank.0[&id].clone()),
            settings,
            Voice { id, loudness: 1.0 },
            marker,
        ));
    }

    fn gain(&self, id: SoundId) -> f32 {
        mix(&self.profile.settings.volumes, self.hidden.0, id)
    }
}

/// The loudness a sound plays at before its own variation.
fn mix(volumes: &Volumes, hidden: bool, id: SoundId) -> f32 {
    if hidden { 0.0 } else { volumes.gain(bus(id)) }
}

fn follow_occlusion(mut occlusion: MessageReader<WindowOccluded>, mut hidden: ResMut<Hidden>) {
    if let Some(event) = occlusion.read().last() {
        hidden.set_if_neq(Hidden(event.occluded));
    }
}

/// Sounds already playing follow the volume settings and the game hiding.
fn apply_volumes(
    profile: Res<PlayerProfile>,
    hidden: Res<Hidden>,
    mut sinks: Query<(&Voice, &mut AudioSink)>,
) {
    if !profile.is_changed() && !hidden.is_changed() {
        return;
    }
    for (voice, mut sink) in &mut sinks {
        sink.set_volume(Volume::Linear(voice.loudness * mix(&profile.settings.volumes, hidden.0, voice.id)));
    }
}

/// Plays the sounds for [`GameCue`]s.
pub(crate) fn play_cues(mut cues: MessageReader<GameCue>, mut speaker: Speaker) {
    for cue in cues.read() {
        let id = match cue {
            GameCue::SwordSwing => SoundId::SwordSwing,
            GameCue::Dash => SoundId::Dash,
            GameCue::DragonRoar => SoundId::DragonRoar,
            GameCue::UiTap => SoundId::UiTap,
        };
        speaker.play(id, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interface_and_ambience_have_their_own_buses() {
        assert_eq!(bus(SoundId::UiTap), Bus::Interface);
        assert_eq!(bus(SoundId::FireCrackle), Bus::Music);
        assert_eq!(bus(SoundId::SwordHit), Bus::Effects);
    }

    #[test]
    fn hidden_games_are_silent() {
        let volumes = Volumes::default();
        assert!(mix(&volumes, false, SoundId::SwordHit) > 0.0);
        assert_eq!(mix(&volumes, true, SoundId::SwordHit), 0.0);
    }

    #[test]
    fn every_sound_may_play_at_least_once() {
        for id in SoundId::ALL {
            assert!(voice_limit(id) >= 1);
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
