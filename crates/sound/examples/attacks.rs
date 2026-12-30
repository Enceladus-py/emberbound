//! Renders the hero's attack sounds as a fight plays them, each weapon's in
//! turn at its own pace, to a WAV file to listen to, and tells what all the
//! game's sounds take to make and to keep:
//!
//! ```bash
//! cargo run --release -p emberbound_sound --example attacks -- attacks.wav
//! ```

use emberbound_sound::{SoundId, wav};

const RATE: u32 = 22_050;
/// The default Effects volume.
const GAIN: f32 = 0.64;
/// Seconds each weapon is heard, and the silence after it.
const TURN: f32 = 4.0;
const REST: f32 = 0.8;

/// A weapon, its swing, what it meets, and the seconds between its blows.
const WEAPONS: [(&str, SoundId, SoundId, f32); 12] = [
    ("Longsword", SoundId::BladeSwing, SoundId::BladeHit, 0.42),
    ("Twin Daggers", SoundId::LightSwing, SoundId::BladeHit, 0.24),
    ("Greatsword", SoundId::HeavySwing, SoundId::BladeHit, 0.75),
    ("Spear", SoundId::Thrust, SoundId::BladeHit, 0.48),
    ("Shield and Mace", SoundId::ShieldBash, SoundId::BluntHit, 0.55),
    ("Warhammer", SoundId::HeavySwing, SoundId::BluntHit, 1.0),
    ("Chain Flail", SoundId::FlailSwing, SoundId::BluntHit, 0.5),
    ("Longbow", SoundId::BowShot, SoundId::BladeHit, 0.5),
    ("Crossbow", SoundId::CrossbowShot, SoundId::BluntHit, 0.9),
    ("Glaive", SoundId::GlaiveThrow, SoundId::BladeHit, 0.7),
    ("Ember Staff", SoundId::EmberCast, SoundId::FireHit, 0.8),
    ("Flame Tome", SoundId::FlameBreath, SoundId::FireHit, 0.15),
];

fn main() {
    let start = std::time::Instant::now();
    let takes: usize = SoundId::ALL.iter().map(|id| id.takes()).sum();
    let samples: usize =
        SoundId::ALL.iter().flat_map(|id| (0..id.takes()).map(|take| id.take(take, RATE).len())).sum();
    println!(
        "All {} sounds, {takes} takes: {} KB in {:?}",
        SoundId::ALL.len(),
        samples * 2 / 1024,
        start.elapsed()
    );
    let path = std::env::args().nth(1).unwrap_or_else(|| "attacks.wav".into());
    let seconds = WEAPONS.len() as f32 * (TURN + REST) + 1.0;
    let mut out = vec![0.0f32; (seconds * RATE as f32) as usize];
    let mut add = |at: f32, id: SoundId, take: usize| {
        let start = (at * RATE as f32) as usize;
        for (out, sample) in out[start..].iter_mut().zip(id.take(take % id.takes(), RATE)) {
            *out += sample as f32 / 32_768.0;
        }
    };
    for (turn, (name, swing, hit, pace)) in WEAPONS.into_iter().enumerate() {
        let from = turn as f32 * (TURN + REST);
        println!("{from:>5.1} s  {name}");
        for blow in 0..(TURN / pace) as usize {
            let at = from + blow as f32 * pace;
            // Every third is a finisher, every seventh a critical hit.
            add(at, swing, blow * 3 + 1);
            if blow % 3 == 2 {
                add(at, SoundId::Finisher, blow / 3);
            }
            add(at + 0.05, if blow % 7 == 6 { SoundId::CriticalHit } else { hit }, blow);
        }
    }
    let peak = out.iter().fold(0.0f32, |peak, s| peak.max(s.abs() * GAIN));
    println!("peak {peak:.2}");
    let pcm: Vec<i16> = out.iter().map(|s| (s * GAIN * 32_767.0).clamp(-32_767.0, 32_767.0) as i16).collect();
    std::fs::write(&path, wav(&pcm, RATE)).expect("the WAV file");
}
