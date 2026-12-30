//! Measures the music and writes it to WAV files to listen to: each song's
//! length, loudness, peak and brightness, and what a second of it costs.
//!
//! ```bash
//! cargo run --release -p emberbound_sound --example songs -- FOLDER [SECONDS]
//! ```
//!
//! Without a folder it only measures. A realm's file fades its fight layer
//! in for the second half of every minute.

use std::sync::Arc;
use std::time::Instant;

use emberbound_sound::{Part, Performance, TrackId, song, wav};

const RATE: u32 = 22_050;

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let folder = args.next();
    let seconds: Option<usize> = args.next().and_then(|text| text.parse().ok());
    for id in TrackId::ALL {
        let start = Instant::now();
        let score = Arc::new(song(id).score(RATE).expect("the song parses"));
        let parsed = start.elapsed();
        let whole = score.length();
        let length = seconds.map_or(whole, |seconds| seconds * RATE as usize);
        let play = |part| {
            let start = Instant::now();
            let samples: Vec<f32> = Performance::new(score.clone(), part, 0).take(length).collect();
            let cost = start.elapsed().as_secs_f32() / (samples.len() as f32 / RATE as f32);
            let peak = samples.iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
            let steps: f32 = samples.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
            let bright = steps / samples.iter().map(|s| s * s).sum::<f32>();
            println!(
                "{:<12} {part:?}: rms {:.3}, peak {peak:.2}, brightness {bright:.3}, {:.2} ms a second",
                format!("{id:?}"),
                rms(&samples),
                cost * 1e3
            );
            samples
        };
        println!(
            "{id:?}: comes round after {:.0} s ({} sections, {} forms), parsed in {parsed:?}",
            whole as f32 / RATE as f32,
            song(id).sections.len(),
            song(id).forms.len()
        );
        let mut mix = play(Part::Calm);
        if song(id).fight.is_some() {
            for (at, (mix, fight)) in mix.iter_mut().zip(play(Part::Fight)).enumerate() {
                let second = at as f32 / RATE as f32 % 60.0;
                *mix += fight * (second - 30.0).clamp(0.0, 1.0).min(60.0 - second);
            }
        }
        if let Some(folder) = &folder {
            let pcm: Vec<i16> = mix.iter().map(|s| (s.clamp(-1.0, 1.0) * 32_767.0) as i16).collect();
            std::fs::write(format!("{folder}/{id:?}.wav"), wav(&pcm, RATE)).expect("the WAV file");
        }
    }
}
