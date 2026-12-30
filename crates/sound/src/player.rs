//! Plays a [`Score`] live: a [`Performance`] hands out one sample after
//! another for as long as anyone listens, so the music takes neither time
//! at start-up nor memory. Its voices are band-limited, so they do not
//! rasp at the game's low sample rate, and share an echo and a small room.

use std::f32::consts::TAU;
use std::sync::Arc;

use crate::music::{Band, Channel, Cue, Instrument, Part, Score, Tone, Turn, What, hz};
use crate::synth::Wave;

/// Every layer is mixed down by this much, so a calm layer, its fight
/// layer and the effects on top of them don't clip.
const MIX: f32 = 0.62;
/// Samples worked out at a time, and how often a voice's pitch moves.
const BLOCK: usize = 64;
/// How much of the echo comes back into it, and how much of it is heard.
const ECHO_BACK: f32 = 0.34;
const ECHO_LEVEL: f32 = 0.45;
/// The room: its combs in seconds, how much comes back, how much is heard.
const ROOM: [f32; 3] = [0.0297, 0.0371, 0.0437];
const ROOM_BACK: f32 = 0.74;
const ROOM_LEVEL: f32 = 0.16;
/// Louder than this is pressed together rather than cut off.
const KNEE: f32 = 0.7;
/// How much the loudness of the notes strays, as a player's hand does.
const HAND: f32 = 0.07;
/// A slid note starts this share of its pitch low, and takes this long.
const SLIDE_FROM: f32 = 0.891;
const SLIDE_SECONDS: f32 = 0.07;
/// Seconds before a held note begins to waver, and until it does fully.
const VIBRATO_AFTER: f32 = 0.18;
const VIBRATO_RISE: f32 = 0.3;
/// Keeps the echoes from fading into numbers so small they are slow.
const HUSH: f32 = 1e-15;

/// The random numbers of the plucks' noise and the players' hands.
#[derive(Debug, Clone)]
struct Dice(u32);

impl Dice {
    /// `-1..1`.
    fn spread(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / (u32::MAX / 2) as f32 - 1.0
    }
}

/// A note's loudness, followed a sample at a time: up in a line, then
/// towards the held level and at last to silence in curves, as things that
/// are struck or blown do.
#[derive(Debug, Clone)]
struct Contour {
    level: f32,
    rise: f32,
    fall: f32,
    sustain: f32,
    fade: f32,
    /// Samples left before the note is let go.
    held: usize,
    rising: bool,
}

/// The share kept each sample to fall to a hundredth in `seconds`.
fn decay(seconds: f32, rate: f32) -> f32 {
    (-4.6 / (seconds * rate).max(1.0)).exp()
}

impl Contour {
    fn next(&mut self) -> f32 {
        if self.held == 0 {
            self.level *= self.fade;
        } else {
            self.held -= 1;
            if self.rising {
                self.level += self.rise;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.rising = false;
                }
            } else {
                self.level = self.sustain + (self.level - self.sustain) * self.fall;
            }
        }
        self.level
    }

    fn over(&self) -> bool {
        self.held == 0 && self.level < 1e-3
    }
}

#[derive(Debug, Clone)]
enum Source {
    Wave {
        wave: Wave,
        phases: [f32; 2],
        detune: f32,
        breath: f32,
    },
    /// A string: a loop of samples, dulled a little each time round.
    Pluck {
        string: Vec<f32>,
        at: usize,
        last: f32,
        soft: f32,
        keep: f32,
        tune: f32,
        tuned: (f32, f32),
    },
    Drum {
        drum: usize,
        at: usize,
    },
}

#[derive(Debug, Clone)]
struct Voice {
    source: Source,
    contour: Contour,
    gain: f32,
    space: f32,
    hz: f32,
    slid: bool,
    vibrato: (f32, f32),
    /// Samples played.
    age: usize,
    /// The low-pass filter: its share taken each sample and its two stages.
    lowpass: Option<f32>,
    filtered: (f32, f32),
}

/// Rounds off the corner a square or a saw jumps at, which would ring at
/// pitches the sample rate can't hold (a "polyBLEP").
fn round_off(phase: f32, step: f32) -> f32 {
    if phase < step {
        let t = phase / step;
        t + t - t * t - 1.0
    } else if phase > 1.0 - step {
        let t = (phase - 1.0) / step;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

fn wave_at(wave: Wave, phase: f32, step: f32) -> f32 {
    match wave {
        Wave::Square { duty } => {
            let high = if phase < duty { 1.0 } else { -1.0 };
            let fall = (phase - duty).rem_euclid(1.0);
            // A narrow pulse leans to one side: brought back to the middle.
            high + round_off(phase, step) - round_off(fall, step) - (2.0 * duty - 1.0)
        }
        Wave::Saw => phase * 2.0 - 1.0 - round_off(phase, step),
        Wave::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
        // A sine drawn with two parabolas, close enough for the ear.
        Wave::Sine | Wave::Noise => {
            let x = phase * 2.0 - 1.0;
            let arc = -4.0 * x * (1.0 - x.abs());
            arc * (0.775 + 0.225 * arc.abs())
        }
    }
}

impl Voice {
    fn note(player: &Instrument, midi: u8, slid: bool, cue: &Cue, rate: f32, dice: &mut Dice) -> Voice {
        let hz = hz(midi);
        let source = match player.tone {
            Tone::Wave(wave) => {
                Source::Wave { wave, phases: [0.0, 0.37], detune: player.detune, breath: player.breath }
            }
            Tone::Pluck { ring, soft } => {
                // The string's length, less what the dulling itself delays;
                // the rest of a sample is made up by an all-pass.
                let period = rate / hz - soft;
                let length = (period - 0.2).floor().max(2.0);
                let rest = period - length;
                let mut last = 0.0;
                let mut string: Vec<f32> = (0..length as usize)
                    .map(|_| {
                        last += 0.55 * (dice.spread() - last);
                        last
                    })
                    .collect();
                let middle = string.iter().sum::<f32>() / length;
                let power = string.iter().map(|s| (s - middle).powi(2)).sum::<f32>() / length;
                let louder = 0.5 / power.sqrt().max(1e-3);
                for sample in &mut string {
                    *sample = (*sample - middle) * louder;
                }
                // High strings ring shorter than low ones.
                let ring = ring * (261.6 / hz).sqrt().clamp(0.4, 2.0);
                let keep = 10f32.powf(-2.0 / (ring * hz));
                Source::Pluck {
                    string,
                    at: 0,
                    last: 0.0,
                    soft,
                    keep,
                    tune: (1.0 - rest) / (1.0 + rest),
                    tuned: (0.0, 0.0),
                }
            }
        };
        let attack = player.attack * rate;
        Voice {
            source,
            contour: Contour {
                level: if attack < 1.0 { 1.0 } else { 0.0 },
                rise: 1.0 / attack.max(1.0),
                fall: decay(player.decay, rate),
                sustain: player.sustain,
                fade: decay(player.release, rate),
                held: ((cue.samples as f32 * player.gate) as usize).max(attack as usize + 1),
                rising: attack >= 1.0,
            },
            gain: player.volume,
            space: player.space,
            hz,
            slid,
            vibrato: player.vibrato,
            age: 0,
            lowpass: player.lowpass.map(|cutoff| 1.0 - (-TAU * cutoff * 1.5 / rate).exp()),
            filtered: (0.0, 0.0),
        }
    }

    fn drum(drum: usize, gain: f32) -> Voice {
        Voice {
            source: Source::Drum { drum, at: 0 },
            contour: Contour {
                level: 1.0,
                rise: 0.0,
                fall: 1.0,
                sustain: 1.0,
                fade: 0.0,
                held: usize::MAX,
                rising: false,
            },
            gain,
            space: 0.12,
            hz: 0.0,
            slid: false,
            vibrato: (0.0, 0.0),
            age: 0,
            lowpass: None,
            filtered: (0.0, 0.0),
        }
    }

    /// Adds the voice's next samples to `dry`, and its share of them to
    /// `wet`; `false` once it has died away.
    fn play(
        &mut self,
        dry: &mut [f32],
        wet: &mut [f32],
        kit: &[Vec<f32>],
        rate: f32,
        dice: &mut Dice,
    ) -> bool {
        let age = self.age as f32 / rate;
        self.age += dry.len();
        // The pitch moves once a block.
        let mut hz = self.hz;
        if self.slid && age < SLIDE_SECONDS {
            hz *= SLIDE_FROM + (1.0 - SLIDE_FROM) * age / SLIDE_SECONDS;
        }
        if self.vibrato.0 > 0.0 && age > VIBRATO_AFTER {
            let depth = self.vibrato.0 * ((age - VIBRATO_AFTER) / VIBRATO_RISE).min(1.0);
            hz *= 1.0 + depth * (TAU * self.vibrato.1 * (age - VIBRATO_AFTER)).sin();
        }
        for (dry, wet) in dry.iter_mut().zip(wet) {
            let mut sample = match &mut self.source {
                Source::Wave { wave, phases, detune, breath } => {
                    let step = hz / rate;
                    let mut sample = wave_at(*wave, phases[0], step);
                    phases[0] = (phases[0] + step).fract();
                    if *detune > 0.0 {
                        let step = step * (1.0 + *detune);
                        sample = 0.62 * (sample + wave_at(*wave, phases[1], step));
                        phases[1] = (phases[1] + step).fract();
                    }
                    if *breath > 0.0 {
                        sample += *breath * dice.spread();
                    }
                    sample
                }
                Source::Pluck { string, at, last, soft, keep, tune, tuned } => {
                    let sample = string[*at];
                    let dulled = ((1.0 - *soft) * sample + *soft * *last) * *keep;
                    *last = sample;
                    let out = *tune * (dulled - tuned.1) + tuned.0;
                    *tuned = (dulled, out);
                    string[*at] = out;
                    *at = if *at + 1 == string.len() { 0 } else { *at + 1 };
                    sample
                }
                Source::Drum { drum, at } => {
                    let Some(sample) = kit[*drum].get(*at) else { return false };
                    *at += 1;
                    *sample
                }
            };
            sample *= self.contour.next() * self.gain;
            if let Some(share) = self.lowpass {
                self.filtered.0 += share * (sample - self.filtered.0);
                self.filtered.1 += share * (self.filtered.0 - self.filtered.1);
                sample = self.filtered.1;
            }
            *dry += sample;
            *wet += sample * self.space;
        }
        !self.contour.over()
    }
}

/// The echo and the room every voice shares.
#[derive(Debug, Clone)]
struct Space {
    echo: Vec<f32>,
    echo_at: usize,
    echo_dull: f32,
    combs: [(Vec<f32>, usize, f32); ROOM.len()],
}

impl Space {
    fn new(echo: usize, rate: f32) -> Space {
        Space {
            echo: vec![0.0; echo.max(1)],
            echo_at: 0,
            echo_dull: 0.0,
            combs: ROOM.map(|seconds| (vec![0.0; (seconds * rate) as usize], 0, 0.0)),
        }
    }

    fn next(&mut self, sample: f32) -> f32 {
        let echo = self.echo[self.echo_at];
        // Each answer comes back duller than the last.
        self.echo_dull += 0.4 * (echo - self.echo_dull) + HUSH;
        self.echo[self.echo_at] = sample + self.echo_dull * ECHO_BACK;
        self.echo_at = if self.echo_at + 1 == self.echo.len() { 0 } else { self.echo_at + 1 };
        let into = sample + 0.5 * echo;
        let mut room = 0.0;
        for (comb, at, dull) in &mut self.combs {
            let back = comb[*at];
            *dull += 0.45 * (back - *dull) + HUSH;
            comb[*at] = into + *dull * ROOM_BACK;
            *at = if *at + 1 == comb.len() { 0 } else { *at + 1 };
            room += back;
        }
        echo * ECHO_LEVEL + room * ROOM_LEVEL
    }
}

/// One layer of a [`Score`] being played, sample by sample: without end for
/// a looping song, until its last note has died away for a stinger.
#[derive(Debug, Clone)]
pub struct Performance {
    score: Arc<Score>,
    part: Part,
    /// Which form, and which turn of it, is being played.
    form: usize,
    turn: usize,
    /// Samples into that turn, and the next of its cues.
    at: usize,
    cue: usize,
    /// The last form of a stinger is over.
    done: bool,
    /// Samples of silence after it.
    rest: usize,
    voices: Vec<Voice>,
    space: Space,
    dice: Dice,
    block: [f32; BLOCK],
    ready: usize,
    taken: usize,
}

impl Performance {
    /// `part` of `score`, starting with form number `form` (counted round).
    /// Two parts started with the same form stay together.
    pub fn new(score: Arc<Score>, part: Part, form: usize) -> Performance {
        let rate = score.sample_rate as f32;
        let step = score.song.samples_per_step(score.sample_rate);
        let echo = (score.song.echo_steps * step as f32) as usize;
        Performance {
            part,
            form: form % score.forms.len(),
            turn: 0,
            at: 0,
            cue: 0,
            done: false,
            rest: 0,
            voices: Vec::with_capacity(32),
            space: Space::new(echo, rate),
            dice: Dice(0x9e37_79b9 ^ form as u32),
            block: [0.0; BLOCK],
            ready: 0,
            taken: 0,
            score,
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.score.sample_rate
    }

    fn band(&self) -> &Band {
        let song = &self.score.song;
        match self.part {
            Part::Calm => &song.band,
            Part::Fight => song.fight.as_ref().unwrap_or(&song.band),
        }
    }

    fn strike(&mut self, turn: Turn, cue: Cue) {
        let calm = self.part == Part::Calm;
        let gain = cue.weight * (1.0 + HAND * self.dice.spread());
        let band = *self.band();
        let mut player = match cue.channel {
            Channel::Lead if turn.tuneless => return,
            Channel::Drums if turn.undrummed && calm => return,
            // The tune on the other's instrument, and the other way round.
            Channel::Lead if turn.swapped => band.second,
            Channel::Second if turn.swapped && calm => band.lead,
            Channel::Lead => band.lead,
            Channel::Second => band.second,
            Channel::Bass => band.bass,
            Channel::Arp | Channel::Drums => band.arp,
        };
        match cue.what {
            What::Note { midi, slid } => {
                player.volume *= gain;
                let rate = self.score.sample_rate as f32;
                self.voices.push(Voice::note(&player, midi, slid, &cue, rate, &mut self.dice));
            }
            What::Drums(hits) => {
                for drum in (0..self.score.kit.len()).filter(|drum| hits & (1 << drum) != 0) {
                    self.voices.push(Voice::drum(drum, band.drums * gain));
                }
            }
        }
    }

    /// Works out the next samples: up to a block, or to the next cue.
    fn work(&mut self) {
        self.taken = 0;
        let mut length = BLOCK;
        if self.done {
            self.rest += BLOCK;
            // The echo of the last note fades within a couple of seconds.
            if self.voices.is_empty() && self.rest > self.score.sample_rate as usize * 2 {
                self.ready = 0;
                return;
            }
        } else {
            let score = self.score.clone();
            let turn = score.forms[self.form][self.turn];
            let (parts, end) = &score.sections[turn.section];
            let cues = &parts[(self.part == Part::Fight) as usize].0;
            while let Some(cue) = cues.get(self.cue).filter(|cue| cue.at <= self.at) {
                self.cue += 1;
                self.strike(turn, *cue);
            }
            let next = cues.get(self.cue).map_or(*end, |cue| cue.at.min(*end));
            length = length.min(next - self.at);
            self.at += length;
            if self.at == *end {
                (self.at, self.cue) = (0, 0);
                self.turn += 1;
                if self.turn == score.forms[self.form].len() {
                    self.turn = 0;
                    self.form = (self.form + 1) % score.forms.len();
                    self.done = !score.song.looping;
                }
            }
        }
        let mut wet = [0.0; BLOCK];
        let dry = &mut self.block[..length];
        dry.fill(0.0);
        let (rate, kit, dice) = (self.score.sample_rate as f32, &self.score.kit, &mut self.dice);
        self.voices.retain_mut(|voice| voice.play(dry, &mut wet[..length], kit, rate, dice));
        for (sample, wet) in dry.iter_mut().zip(wet) {
            *sample = press((*sample + self.space.next(wet)) * MIX);
        }
        self.ready = length;
    }
}

/// Presses what is louder than [`KNEE`] together, so it never reaches 1.
fn press(sample: f32) -> f32 {
    let over = sample.abs() - KNEE;
    if over <= 0.0 { sample } else { (KNEE + (1.0 - KNEE) * over / (over + 1.0 - KNEE)).copysign(sample) }
}

impl Iterator for Performance {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        while self.taken == self.ready {
            self.work();
            if self.ready == 0 {
                return None;
            }
        }
        self.taken += 1;
        Some(self.block[self.taken - 1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::{Section, Song};

    const RATE: u32 = 22_050;
    const QUIET: Instrument = Instrument::new(Wave::Sine, 0.4).space(0.0);

    fn song(lead: Instrument, sections: &'static [Section], forms: &'static [&'static str]) -> Arc<Score> {
        let band = Band { lead, second: QUIET, bass: QUIET, arp: QUIET, drums: 1.0 };
        let song = Song {
            bpm: 120.0,
            steps_per_beat: 2,
            bar: 4,
            arp_ticks: 2,
            swing: 0.0,
            echo_steps: 3.0,
            looping: false,
            band,
            fight: Some(band),
            sections,
            forms,
        };
        Arc::new(song.score(RATE).unwrap())
    }

    /// The pitch of `samples`, from the shift at which they match themselves
    /// best, in parts of a sample.
    fn pitch(samples: &[f32], near: f32) -> f32 {
        let match_at = |lag: usize| -> f32 {
            samples[..samples.len() - lag].iter().zip(&samples[lag..]).map(|(a, b)| a * b).sum()
        };
        // Ten periods along, for a finer reading.
        let middle = 10.0 * RATE as f32 / near;
        let lags = (middle * 0.97) as usize..(middle * 1.03) as usize;
        let best = lags.max_by(|a, b| match_at(*a).total_cmp(&match_at(*b))).unwrap();
        10.0 * RATE as f32 / best as f32
    }

    #[test]
    fn plucks_and_waves_are_in_tune() {
        static HELD: [Section; 2] = [
            Section { chords: "C", lead: "A3 - - -", ..Section::REST },
            Section { chords: "C", lead: "E5 - - -", ..Section::REST },
        ];
        for (lead, name) in [
            (QUIET, "sine"),
            (Instrument::new(Wave::Saw, 0.4).space(0.0), "saw"),
            (Instrument::pluck(1.5, 0.3, 0.5).space(0.0), "pluck"),
            (Instrument::pluck(1.5, 0.5, 0.5).space(0.0), "soft pluck"),
        ] {
            for (form, wanted) in [(["A"], 220.0), (["B"], 659.26)] {
                let forms: &'static [&'static str] = if form == ["A"] { &["A"] } else { &["B"] };
                let samples: Vec<f32> = Performance::new(song(lead, &HELD, forms), Part::Calm, 0).collect();
                let heard = pitch(&samples[2_000..9_000], wanted);
                let cents = 1_200.0 * (heard / wanted).log2();
                assert!(cents.abs() < 9.0, "{name}: {heard} Hz where {wanted} was written ({cents} cents)");
            }
        }
    }

    #[test]
    fn a_turn_may_leave_the_drums_or_the_tune_out() {
        static BOTH: [Section; 1] =
            [Section { chords: "C C", lead: "C4 - E4 -", drums: "k h s h", ..Section::REST }];
        let loudness = |forms| {
            let played = Performance::new(song(QUIET, &BOTH, forms), Part::Calm, 0);
            played.map(|s| s * s).sum::<f32>()
        };
        let whole = loudness(&["A"]);
        assert!(loudness(&["A-"]) < whole && loudness(&["A*"]) < whole);
        assert!(loudness(&["A-*"]) < 1e-9);
    }

    #[test]
    fn a_stinger_ends_once_its_last_note_has_died_away() {
        static ONE: [Section; 1] = [Section { chords: "C", lead: "C4 - - E4", ..Section::REST }];
        let score = song(QUIET, &ONE, &["A"]);
        let samples: Vec<f32> = Performance::new(score.clone(), Part::Calm, 0).collect();
        assert!(samples.len() > score.length() && samples.len() < score.length() + 3 * RATE as usize);
        assert!(samples[samples.len() - 100..].iter().all(|s| s.abs() < 1e-3));
    }

    #[test]
    fn loud_music_is_pressed_not_cut() {
        assert_eq!(press(0.5), 0.5);
        assert!(press(0.9) < 0.9 && press(9.0) < 1.0 && press(2.0) > press(1.5));
        assert_eq!(press(-1.3), -press(1.3));
    }
}
