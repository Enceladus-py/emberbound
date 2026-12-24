//! The synth: oscillators, an envelope, pitch slide and vibrato, a one-pole
//! low-pass filter, a sweeping band-pass and a bit-crusher, mixed in layers.

use std::f32::consts::{PI, TAU};

/// How wide a band [`SoundSpec::band`] keeps: its width over its middle.
const BAND_WIDTH: f32 = 0.9;

/// The oscillator shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wave {
    /// A pulse wave; `duty` is the share of each cycle spent high (0.5 is a
    /// square).
    Square {
        duty: f32,
    },
    Saw,
    Triangle,
    Sine,
    /// White noise, resampled at the oscillator's pitch: low pitches rumble,
    /// high ones hiss.
    Noise,
}

/// Loudness over time, in seconds: rise, fall to the sustain level, hold it,
/// then fade out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Envelope {
    pub attack: f32,
    pub decay: f32,
    /// Level held after the decay, `0..=1`.
    pub sustain: f32,
    pub hold: f32,
    pub release: f32,
}

impl Envelope {
    /// A quick attack and a fade over `release` seconds: a blip.
    pub const fn blip(release: f32) -> Envelope {
        Envelope { attack: 0.003, decay: 0.0, sustain: 1.0, hold: 0.0, release }
    }

    /// The whole length in seconds.
    pub fn length(&self) -> f32 {
        self.attack + self.decay + self.hold + self.release
    }

    /// Loudness `0..=1` at `t` seconds.
    pub fn level(&self, t: f32) -> f32 {
        let mut t = t;
        if t < self.attack {
            return t / self.attack.max(1e-6);
        }
        t -= self.attack;
        if t < self.decay {
            return 1.0 - (1.0 - self.sustain) * t / self.decay;
        }
        t -= self.decay;
        if t < self.hold {
            return self.sustain;
        }
        t -= self.hold;
        if t < self.release {
            return self.sustain * (1.0 - t / self.release);
        }
        0.0
    }
}

/// One synthesised voice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoundSpec {
    pub wave: Wave,
    pub envelope: Envelope,
    /// Pitch at the start and the end, in Hz; it slides exponentially.
    pub start_hz: f32,
    pub end_hz: f32,
    /// Vibrato depth as a share of the pitch, and its rate in Hz.
    pub vibrato_depth: f32,
    pub vibrato_hz: f32,
    /// Low-pass cut-off in Hz; `None` leaves the sound bright.
    pub lowpass_hz: Option<f32>,
    /// Keeps only what lies around a pitch that slides from the first to the
    /// second, in Hz: over noise, a breath of air rushing past.
    pub band_hz: Option<(f32, f32)>,
    /// Bits kept by the bit-crusher; `None` keeps them all.
    pub crush_bits: Option<u8>,
    /// Loudness `0..=1`.
    pub volume: f32,
}

impl SoundSpec {
    /// A plain tone: `wave` at `hz`, shaped by `envelope`.
    pub const fn tone(wave: Wave, hz: f32, envelope: Envelope) -> SoundSpec {
        SoundSpec {
            wave,
            envelope,
            start_hz: hz,
            end_hz: hz,
            vibrato_depth: 0.0,
            vibrato_hz: 0.0,
            lowpass_hz: None,
            band_hz: None,
            crush_bits: None,
            volume: 0.8,
        }
    }

    pub const fn slide(self, to_hz: f32) -> SoundSpec {
        SoundSpec { end_hz: to_hz, ..self }
    }

    pub const fn vibrato(self, depth: f32, hz: f32) -> SoundSpec {
        SoundSpec { vibrato_depth: depth, vibrato_hz: hz, ..self }
    }

    pub const fn lowpass(self, hz: f32) -> SoundSpec {
        SoundSpec { lowpass_hz: Some(hz), ..self }
    }

    pub const fn band(self, from_hz: f32, to_hz: f32) -> SoundSpec {
        SoundSpec { band_hz: Some((from_hz, to_hz)), ..self }
    }

    pub const fn crush(self, bits: u8) -> SoundSpec {
        SoundSpec { crush_bits: Some(bits), ..self }
    }

    pub const fn volume(self, volume: f32) -> SoundSpec {
        SoundSpec { volume, ..self }
    }
}

/// A voice that starts `delay` seconds into the sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    pub spec: SoundSpec,
    pub delay: f32,
}

/// One or more voices mixed together.
#[derive(Debug, Clone, PartialEq)]
pub struct Sound {
    pub layers: Vec<Layer>,
}

impl Sound {
    pub fn of(spec: SoundSpec) -> Sound {
        Sound { layers: vec![Layer { spec, delay: 0.0 }] }
    }

    /// Adds a voice `delay` seconds in.
    pub fn and(mut self, delay: f32, spec: SoundSpec) -> Sound {
        self.layers.push(Layer { spec, delay });
        self
    }

    /// The whole length in seconds.
    pub fn length(&self) -> f32 {
        self.layers.iter().map(|layer| layer.delay + layer.spec.envelope.length()).fold(0.0, f32::max)
    }
}

/// Synthesises `sound` at `sample_rate` into mono 16-bit samples. The same
/// sound always gives the same samples, and they never clip.
pub fn render(sound: &Sound, sample_rate: u32) -> Vec<i16> {
    to_pcm(render_mix(sound, sample_rate as f32))
}

/// Take number `take` of `sound`: the same thing happening again, never quite
/// the same way. Take 0 is [`render`]'s; the others lie a little higher or
/// lower, and their noise is drawn afresh.
pub fn render_take(sound: &Sound, sample_rate: u32, take: u64) -> Vec<i16> {
    // Evenly spread, up and down in turn: 1, 1.07, 0.93, 1.14, ...
    let step = take.div_ceil(2) as f32 * 0.07;
    let pitch = if take % 2 == 1 { 1.0 + step } else { 1.0 - step };
    let mut sound = sound.clone();
    for layer in &mut sound.layers {
        layer.spec.start_hz *= pitch;
        layer.spec.end_hz *= pitch;
        layer.spec.band_hz = layer.spec.band_hz.map(|(from, to)| (from * pitch, to * pitch));
    }
    to_pcm(render_seeded(&sound, sample_rate as f32, take << 16))
}

/// Seconds of a loop's end laid over its start.
const LOOP_OVERLAP: f32 = 0.5;

/// Synthesises a steady `sound` into a loop with no seam: its last half
/// second fades out over its first, which fades in, so the loop is that much
/// shorter. Meant for noise, whose loudness stays level through such a fade.
pub fn render_loop(sound: &Sound, sample_rate: u32) -> Vec<i16> {
    let mut mix = render_mix(sound, sample_rate as f32);
    let overlap = ((LOOP_OVERLAP * sample_rate as f32) as usize).min(mix.len() / 2);
    let tail = mix.split_off(mix.len() - overlap);
    for (at, (start, end)) in mix.iter_mut().zip(tail).enumerate() {
        let share = at as f32 / overlap as f32;
        *start = *start * share.sqrt() + end * (1.0 - share).sqrt();
    }
    to_pcm(mix)
}

/// `sound` mixed at `rate`, as floats, before clamping.
pub(crate) fn render_mix(sound: &Sound, rate: f32) -> Vec<f32> {
    render_seeded(sound, rate, 0)
}

fn render_seeded(sound: &Sound, rate: f32, seed: u64) -> Vec<f32> {
    let mut mix = vec![0.0f32; (sound.length() * rate).ceil() as usize];
    for (index, layer) in sound.layers.iter().enumerate() {
        let start = (layer.delay * rate) as usize;
        let voice = render_voice(&layer.spec, rate, (0x5eed_0000 + index as u64) ^ (seed << 16));
        for (out, sample) in mix[start..].iter_mut().zip(voice) {
            *out += sample;
        }
    }
    mix
}

/// Float samples as 16-bit ones, clamped so they never wrap.
pub(crate) fn to_pcm(samples: Vec<f32>) -> Vec<i16> {
    samples.into_iter().map(|sample| (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).collect()
}

pub(crate) fn render_voice(spec: &SoundSpec, rate: f32, seed: u64) -> Vec<f32> {
    let length = (spec.envelope.length() * rate).ceil() as usize;
    let duration = spec.envelope.length().max(1e-6);
    let mut rng = seed | 1;
    let mut random = move || {
        rng ^= rng >> 12;
        rng ^= rng << 25;
        rng ^= rng >> 27;
        (rng.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 40) as f32 / (1u64 << 24) as f32
    };
    let mut phase = 0.0f32;
    let mut noise = random() * 2.0 - 1.0;
    let mut filtered = 0.0f32;
    let mut band = (0.0f32, 0.0f32);
    let ratio = spec.end_hz / spec.start_hz.max(1e-3);
    let alpha = spec.lowpass_hz.map(|cutoff| 1.0 - (-TAU * cutoff / rate).exp());

    (0..length)
        .map(|i| {
            let t = i as f32 / rate;
            let progress = t / duration;
            // Skipped when they change nothing: music renders many voices.
            let vibrato = if spec.vibrato_depth == 0.0 {
                1.0
            } else {
                1.0 + spec.vibrato_depth * (TAU * spec.vibrato_hz * t).sin()
            };
            let slide = if ratio == 1.0 { 1.0 } else { ratio.powf(progress) };
            let hz = spec.start_hz * slide * vibrato;
            let last_phase = phase;
            phase = (phase + hz / rate).fract();
            let sample = match spec.wave {
                Wave::Square { duty } => {
                    if phase < duty {
                        1.0
                    } else {
                        -1.0
                    }
                }
                Wave::Saw => phase * 2.0 - 1.0,
                Wave::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
                Wave::Sine => (TAU * phase).sin(),
                Wave::Noise => {
                    // A new random value each cycle of the oscillator.
                    if phase < last_phase {
                        noise = random() * 2.0 - 1.0;
                    }
                    noise
                }
            };
            let mut sample = sample * spec.envelope.level(t) * spec.volume;
            if let Some((from, to)) = spec.band_hz {
                // A state-variable filter, kept below half the sample rate.
                let centre = (from * (to / from.max(1e-3)).powf(progress)).min(rate * 0.45);
                let g = (PI * centre / rate).tan();
                let rise = (sample - band.0 * (BAND_WIDTH + g) - band.1) / (1.0 + g * (g + BAND_WIDTH));
                let middle = g * rise + band.0;
                let low = g * middle + band.1;
                band = (g * rise + middle, g * middle + low);
                sample = middle * BAND_WIDTH;
            }
            if let Some(alpha) = alpha {
                filtered += alpha * (sample - filtered);
                sample = filtered;
            }
            if let Some(bits) = spec.crush_bits {
                let steps = (1u32 << bits.clamp(1, 15)) as f32 / 2.0;
                sample = (sample * steps).round() / steps;
            }
            sample
        })
        .collect()
}

/// `samples` as a mono 16-bit PCM WAV file.
pub fn wav(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&sample_rate.to_le_bytes());
    bytes.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // bytes per second
    bytes.extend_from_slice(&2u16.to_le_bytes()); // block align
    bytes.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 22_050;

    fn beep(wave: Wave) -> Sound {
        Sound::of(SoundSpec::tone(wave, 440.0, Envelope::blip(0.1)))
    }

    #[test]
    fn the_envelope_rises_holds_and_fades() {
        let envelope = Envelope { attack: 0.1, decay: 0.1, sustain: 0.5, hold: 0.2, release: 0.2 };
        assert_eq!(envelope.level(0.0), 0.0);
        assert!((envelope.level(0.1) - 1.0).abs() < 1e-5);
        assert!((envelope.level(0.3) - 0.5).abs() < 1e-5);
        assert!((envelope.level(0.5) - 0.25).abs() < 1e-5);
        assert_eq!(envelope.level(0.7), 0.0);
        assert!((envelope.length() - 0.6).abs() < 1e-6);
    }

    #[test]
    fn every_wave_renders_the_right_length_and_is_audible() {
        let waves = [Wave::Square { duty: 0.5 }, Wave::Saw, Wave::Triangle, Wave::Sine, Wave::Noise];
        for wave in waves {
            let samples = render(&beep(wave), RATE);
            assert_eq!(samples.len(), (0.103 * RATE as f32).ceil() as usize, "{wave:?}");
            let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
            assert!(peak > 3_000, "{wave:?} is too quiet ({peak})");
        }
    }

    #[test]
    fn rendering_is_deterministic() {
        let sound = beep(Wave::Noise).and(0.05, SoundSpec::tone(Wave::Saw, 200.0, Envelope::blip(0.1)));
        assert_eq!(render(&sound, RATE), render(&sound, RATE));
    }

    #[test]
    fn loud_layers_are_clamped_instead_of_wrapping() {
        let loud = SoundSpec::tone(Wave::Square { duty: 0.5 }, 100.0, Envelope::blip(0.05)).volume(1.0);
        let sound = Sound::of(loud).and(0.0, loud).and(0.0, loud);
        let samples = render(&sound, RATE);
        assert!(samples.contains(&i16::MAX) || samples.contains(&-i16::MAX));
        // A wrapped sample would flip sign in the middle of a high stretch.
        assert!(samples.windows(2).all(|pair| (pair[0] as i32 - pair[1] as i32).abs() <= u16::MAX as i32));
    }

    #[test]
    fn a_pitch_slide_ends_where_it_says() {
        // Count zero crossings in the first and last tenths.
        let sound = Sound::of(SoundSpec::tone(Wave::Sine, 200.0, Envelope::blip(1.0)).slide(800.0));
        let samples = render(&sound, RATE);
        let crossings = |part: &[i16]| part.windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count();
        let tenth = samples.len() / 10;
        assert!(crossings(&samples[samples.len() - tenth..]) > crossings(&samples[..tenth]) * 3);
    }

    #[test]
    fn the_low_pass_softens_and_the_crusher_quantises() {
        let hiss = SoundSpec::tone(Wave::Noise, 10_000.0, Envelope::blip(0.1));
        let bright = render(&Sound::of(hiss), RATE);
        let soft = render(&Sound::of(hiss.lowpass(300.0)), RATE);
        let roughness = |s: &[i16]| s.windows(2).map(|w| (w[0] as i64 - w[1] as i64).abs()).sum::<i64>();
        assert!(roughness(&soft) < roughness(&bright) / 2);

        let crushed =
            render(&Sound::of(SoundSpec::tone(Wave::Sine, 440.0, Envelope::blip(0.1)).crush(3)), RATE);
        let mut levels: Vec<_> = crushed.clone();
        levels.sort_unstable();
        levels.dedup();
        assert!(levels.len() <= 9, "3 bits leave at most 9 levels, got {}", levels.len());
    }

    #[test]
    fn a_band_keeps_what_is_around_it() {
        let loudness = |hz: f32| {
            let tone = SoundSpec::tone(Wave::Sine, hz, Envelope::blip(0.3)).band(800.0, 800.0);
            render(&Sound::of(tone), RATE).iter().map(|s| s.unsigned_abs() as u64).sum::<u64>()
        };
        let middle = loudness(800.0);
        assert!(middle > loudness(150.0) * 2 && middle > loudness(4_000.0) * 2);
    }

    #[test]
    fn takes_differ_and_repeat_themselves() {
        let sound = beep(Wave::Noise);
        let takes: Vec<Vec<i16>> = (0..4).map(|take| render_take(&sound, RATE, take)).collect();
        assert_eq!(takes[0], render(&sound, RATE), "the first is the sound itself");
        assert_eq!(takes[2], render_take(&sound, RATE, 2));
        for (i, take) in takes.iter().enumerate() {
            assert!(!takes[..i].contains(take), "take {i} is another over again");
        }
    }

    #[test]
    fn a_loop_of_noise_has_no_seam() {
        let level = Envelope { attack: 0.0, decay: 0.0, sustain: 1.0, hold: 3.0, release: 0.0 };
        let sound = Sound::of(SoundSpec::tone(Wave::Noise, 300.0, level).lowpass(250.0));
        let samples = render_loop(&sound, RATE);
        assert_eq!(samples.len(), (2.5 * RATE as f32) as usize);
        let jump = |a: i16, b: i16| (a as i32 - b as i32).abs();
        let biggest = samples.windows(2).map(|w| jump(w[0], w[1])).max().unwrap();
        assert!(jump(samples[samples.len() - 1], samples[0]) <= biggest, "no click");
        // Nor a dip or a swell where the ends meet.
        let loudness =
            |part: &[i16]| (part.iter().map(|&s| (s as f64).powi(2)).sum::<f64>() / part.len() as f64).sqrt();
        let (seam, rest) = (loudness(&samples[..RATE as usize / 2]), loudness(&samples[RATE as usize / 2..]));
        assert!((0.75..1.33).contains(&(seam / rest)), "{seam} against {rest}");
    }

    #[test]
    fn wav_has_a_valid_header() {
        let samples = render(&beep(Wave::Sine), RATE);
        let bytes = wav(&samples, RATE);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..16], b"WAVEfmt ");
        assert_eq!(u32::from_le_bytes(bytes[24..28].try_into().unwrap()), RATE);
        assert_eq!(&bytes[36..40], b"data");
        assert_eq!(bytes.len(), 44 + samples.len() * 2);
        assert_eq!(u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize, bytes.len() - 8);
    }
}
