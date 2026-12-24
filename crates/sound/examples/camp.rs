//! Renders the Hearth camp as the game plays it (its song, the fire and the
//! night sounds, at the default volumes) to a WAV file to listen to:
//!
//! ```bash
//! cargo run --release -p emberbound_sound --example camp -- camp.wav [SECONDS] [SEED]
//! ```

use emberbound_sound::night::{FirePops, NightSounds, Play};
use emberbound_sound::{SoundId, TrackId, song, wav};

const RATE: u32 = 22_050;
/// The fire's two beds, as `crates/audio` plays them.
const FIRE_BED_SPEEDS: [f32; 2] = [1.0, 0.83];
/// The default Music volume.
const GAIN: f32 = 0.48;

/// `samples` at `at`, a place between two of them; past their end comes
/// silence.
fn sample(samples: &[i16], at: f64) -> f32 {
    let (index, part) = (at as usize, at.fract() as f32);
    let get = |index: usize| samples.get(index).copied().unwrap_or(0) as f32 / 32_768.0;
    get(index) * (1.0 - part) + get(index + 1) * part
}

/// [`sample`] of a loop, whose end runs on into its start.
fn looped(samples: &[i16], at: f64) -> f32 {
    let (at, part) = (at % samples.len() as f64, at.fract() as f32);
    let get = |index: usize| samples[index % samples.len()] as f32 / 32_768.0;
    get(at as usize) * (1.0 - part) + get(at as usize + 1) * part
}

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap_or_else(|| "camp.wav".into());
    let seconds: usize = args.next().and_then(|text| text.parse().ok()).unwrap_or(300);
    let mut state: u64 = args.next().and_then(|text| text.parse().ok()).unwrap_or(1);
    let mut random = move || {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 40) as f32 / (1u64 << 24) as f32
    };

    let music_rate = TrackId::Hearth.sample_rate(RATE);
    let music = song(TrackId::Hearth).render(music_rate).expect("the song parses").calm;
    let bed = SoundId::FireBed.samples(RATE);
    let mut out: Vec<f32> = (0..seconds * RATE as usize)
        .map(|i| {
            let song = looped(&music, i as f64 * f64::from(music_rate) / f64::from(RATE));
            let fire = FIRE_BED_SPEEDS.map(|speed| looped(&bed, i as f64 * f64::from(speed)));
            song + fire[0] + fire[1]
        })
        .collect();
    let (mut night, mut pops) = (NightSounds::default(), FirePops::default());
    let mut add = |start: usize, play: Play| {
        let sound = play.id.samples(RATE);
        let length = (sound.len() as f32 / play.pitch) as usize;
        for (i, slot) in out.iter_mut().skip(start).take(length).enumerate() {
            *slot += sample(&sound, i as f64 * f64::from(play.pitch)) * play.loudness;
        }
    };
    for frame in 0..seconds * 60 {
        let start = frame * RATE as usize / 60;
        if let Some(play) = night.tick(1.0 / 60.0, &mut random) {
            println!("{:>6.1} s  {:?}", frame as f32 / 60.0, play.id);
            add(start, play);
        }
        if let Some(play) = pops.tick(1.0 / 60.0, &mut random) {
            add(start, play);
        }
    }
    let pcm: Vec<i16> = out.iter().map(|s| (s * GAIN * 32_767.0).clamp(-32_767.0, 32_767.0) as i16).collect();
    std::fs::write(&path, wav(&pcm, RATE)).expect("the WAV file");
    println!("{path}: {seconds} s; the song repeats after {} s", music.len() as u32 / music_rate);
}
