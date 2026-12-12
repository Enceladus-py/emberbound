//! Music: a small tracker. A [`Song`] is four channels of note strings
//! (lead, bass, arpeggio, drums), played by the synth's voices and rendered
//! to a loop whose end flows straight into its start.
//!
//! # Note strings
//!
//! A note string is a row of steps separated by spaces; `|` marks bars for
//! the reader and is skipped. Each step is one of:
//!
//! - a note, `C4`, `F#3`, `Bb2` (letter, optional `#` or `b`, octave);
//!   on the arpeggio channel a chord root, `C3` (major) or `A2m` (minor),
//!   broken into its tones;
//! - drum hits struck together, `k` (kick), `s` (snare), `h` (hat), `ks`;
//! - `-`, which holds the note or chord before it one more step;
//! - `.`, a rest.
//!
//! A song's realm tracks have a calm layer and a combat layer of the same
//! length, rendered separately so the game can fade the combat layer in and
//! out over the calm one in time.

use std::collections::HashMap;
use std::fmt;

use crate::synth::{Envelope, Sound, SoundSpec, Wave, render_mix, render_voice, to_pcm};

/// A song's four channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Lead,
    Bass,
    Arp,
    Drums,
}

impl Channel {
    pub const ALL: [Channel; 4] = [Channel::Lead, Channel::Bass, Channel::Arp, Channel::Drums];
}

/// What a step starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    /// A note, by its MIDI number (`A4` is 69).
    Note(u8),
    /// A chord broken into an arpeggio: its root's MIDI number and whether
    /// it is minor.
    Chord { root: u8, minor: bool },
    /// Drums struck together.
    Drums { kick: bool, snare: bool, hat: bool },
}

/// A note, chord or drum hit, `steps` long, starting at step `step`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub step: usize,
    pub steps: usize,
    pub what: What,
}

/// A parsed note string: its events and how many steps it lasts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sequence {
    pub events: Vec<Event>,
    pub steps: usize,
}

/// A note string that doesn't parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub channel: Channel,
    /// The step the bad token stands at.
    pub step: usize,
    pub token: String,
    pub reason: &'static str,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} step {}: `{}` {}", self.channel, self.step, self.token, self.reason)
    }
}

/// A song that can't be rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SongError(pub String);

impl fmt::Display for SongError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<ParseError> for SongError {
    fn from(error: ParseError) -> Self {
        SongError(error.to_string())
    }
}

/// The steps of a note string, bars skipped.
fn steps(text: &str) -> impl Iterator<Item = &str> {
    text.split_whitespace().filter(|token| *token != "|")
}

/// The MIDI number of a note such as `C4`, `F#3` or `Bb2`, and what is left
/// after it.
fn note(token: &str) -> Option<(u8, &str)> {
    let mut chars = token.char_indices().peekable();
    let (_, letter) = chars.next()?;
    let semitone: i32 = match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let accidental = match chars.peek() {
        Some((_, '#')) => 1,
        Some((_, 'b')) => -1,
        _ => 0,
    };
    if accidental != 0 {
        chars.next();
    }
    let (at, octave) = chars.next()?;
    let octave = octave.to_digit(10)? as i32;
    let midi = 12 * (octave + 1) + semitone + accidental;
    let midi = u8::try_from(midi).ok().filter(|midi| *midi <= 127)?;
    Some((midi, &token[at + 1..]))
}

/// Parses `text` as `channel`'s note string.
pub fn parse(channel: Channel, text: &str) -> Result<Sequence, ParseError> {
    let mut sequence = Sequence::default();
    // Whether the last step started or held something a `-` may hold.
    let mut holding = false;
    for (step, token) in steps(text).enumerate() {
        let error = |reason| ParseError { channel, step, token: token.to_owned(), reason };
        sequence.steps = step + 1;
        let what = match token {
            "." => {
                holding = false;
                continue;
            }
            "-" => {
                if channel == Channel::Drums {
                    return Err(error("holds nothing: drums ring by themselves"));
                }
                match sequence.events.last_mut() {
                    Some(event) if holding => event.steps += 1,
                    _ => return Err(error("holds nothing: it follows a rest or starts the string")),
                }
                continue;
            }
            _ if channel == Channel::Drums => {
                let has = |hit| token.contains(hit);
                if !token.chars().all(|hit| matches!(hit, 'k' | 's' | 'h')) {
                    return Err(error("is not a drum hit (k, s, h)"));
                }
                What::Drums { kick: has('k'), snare: has('s'), hat: has('h') }
            }
            _ => {
                let Some((midi, rest)) = note(token) else {
                    return Err(error("is not a note (such as C4, F#3 or Bb2)"));
                };
                match (channel, rest) {
                    (Channel::Arp, "") => What::Chord { root: midi, minor: false },
                    (Channel::Arp, "m") => What::Chord { root: midi, minor: true },
                    (_, "") => What::Note(midi),
                    _ => return Err(error("has something after the note")),
                }
            }
        };
        holding = channel != Channel::Drums;
        sequence.events.push(Event { step, steps: 1, what });
    }
    Ok(sequence)
}

/// How a channel's notes sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Instrument {
    pub wave: Wave,
    pub attack: f32,
    pub decay: f32,
    /// Level held after the decay, `0..=1`.
    pub sustain: f32,
    /// Seconds the note fades for once it ends.
    pub release: f32,
    /// Share of its length a note sounds before it lets go, so repeated
    /// notes stay apart.
    pub gate: f32,
    /// Vibrato depth as a share of the pitch, and its rate in Hz.
    pub vibrato: (f32, f32),
    pub lowpass: Option<f32>,
    pub volume: f32,
}

impl Instrument {
    /// A plain voice: `wave` at `volume`, a quick attack and a short fade.
    pub const fn new(wave: Wave, volume: f32) -> Instrument {
        Instrument {
            wave,
            attack: 0.005,
            decay: 0.05,
            sustain: 0.7,
            release: 0.06,
            gate: 0.9,
            vibrato: (0.0, 0.0),
            lowpass: None,
            volume,
        }
    }

    pub const fn shape(self, attack: f32, decay: f32, sustain: f32, release: f32) -> Instrument {
        Instrument { attack, decay, sustain, release, ..self }
    }

    pub const fn gate(self, gate: f32) -> Instrument {
        Instrument { gate, ..self }
    }

    pub const fn vibrato(self, depth: f32, hz: f32) -> Instrument {
        Instrument { vibrato: (depth, hz), ..self }
    }

    pub const fn lowpass(self, hz: f32) -> Instrument {
        Instrument { lowpass: Some(hz), ..self }
    }

    /// The synth voice for a note at `hz`, `seconds` long.
    fn voice(&self, hz: f32, seconds: f32) -> SoundSpec {
        let envelope = Envelope {
            attack: self.attack,
            decay: self.decay,
            sustain: self.sustain,
            hold: (seconds * self.gate - self.attack - self.decay).max(0.0),
            release: self.release,
        };
        let mut spec = SoundSpec::tone(self.wave, hz, envelope)
            .vibrato(self.vibrato.0, self.vibrato.1)
            .volume(self.volume);
        if let Some(cutoff) = self.lowpass {
            spec = spec.lowpass(cutoff);
        }
        spec
    }
}

/// The players of one layer: an instrument for each pitched channel, and
/// how loud the drum kit plays.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub lead: Instrument,
    pub bass: Instrument,
    pub arp: Instrument,
    pub drums: f32,
}

/// A stretch of a layer: one note string per channel, all as long as each
/// other. An empty string rests for the part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part {
    pub lead: &'static str,
    pub bass: &'static str,
    pub arp: &'static str,
    pub drums: &'static str,
}

impl Part {
    /// Every channel resting; fill in the ones that play.
    pub const REST: Part = Part { lead: "", bass: "", arp: "", drums: "" };

    fn channel(&self, channel: Channel) -> &'static str {
        match channel {
            Channel::Lead => self.lead,
            Channel::Bass => self.bass,
            Channel::Arp => self.arp,
            Channel::Drums => self.drums,
        }
    }
}

/// The parts of one layer, played in order, and who plays them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    pub band: Band,
    pub parts: &'static [Part],
}

impl Layer {
    /// Each channel's whole note string, parsed. A `-` may hold a note over
    /// from one part into the next.
    pub fn sequences(&self) -> Result<[Sequence; 4], SongError> {
        let mut texts: [String; 4] = Default::default();
        for (index, part) in self.parts.iter().enumerate() {
            let lengths = Channel::ALL.map(|channel| steps(part.channel(channel)).count());
            let length = lengths.into_iter().max().unwrap_or(0);
            if length == 0 {
                return Err(SongError(format!("part {index} is empty")));
            }
            for (slot, channel) in Channel::ALL.into_iter().enumerate() {
                let text = &mut texts[slot];
                text.push(' ');
                match lengths[slot] {
                    0 => text.push_str(&" .".repeat(length)),
                    n if n == length => text.push_str(part.channel(channel)),
                    n => {
                        return Err(SongError(format!(
                            "part {index}: {channel:?} has {n} steps where the part has {length}"
                        )));
                    }
                }
            }
        }
        let mut sequences: [Sequence; 4] = Default::default();
        for (slot, channel) in Channel::ALL.into_iter().enumerate() {
            sequences[slot] = parse(channel, &texts[slot])?;
        }
        Ok(sequences)
    }

    /// How many steps the layer lasts.
    pub fn steps(&self) -> Result<usize, SongError> {
        Ok(self.sequences()?[0].steps)
    }
}

/// A piece of music.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Song {
    pub bpm: f32,
    /// Steps per beat: 2 makes each step an eighth note, 4 a sixteenth.
    pub steps_per_beat: u32,
    /// Chord tones per step on the arpeggio channel.
    pub arp_ticks: u32,
    /// A loop (screens and realms) or played once (stingers).
    pub looping: bool,
    pub calm: Layer,
    /// Extra parts faded in while the fight is fierce; as long as `calm`.
    pub combat: Option<Layer>,
}

/// A rendered song: mono 16-bit samples for each layer.
#[derive(Debug, Clone, PartialEq)]
pub struct Rendered {
    pub calm: Vec<i16>,
    pub combat: Option<Vec<i16>>,
    pub looping: bool,
}

/// The pitch of MIDI note `midi`, in Hz.
pub fn hz(midi: u8) -> f32 {
    440.0 * 2f32.powf((midi as f32 - 69.0) / 12.0)
}

/// Every layer is mixed down by this much, so a calm layer, its combat
/// layer and the effects on top of them don't clip.
const MIX: f32 = 0.5;

/// The order an arpeggio walks a chord in: root, third, fifth, octave and
/// back down; the third is filled in by the chord.
const ARP_WALK: [u8; 6] = [0, 255, 7, 12, 7, 255];

/// The drum kit: a thumping kick, a noisy snare and a ticking hat.
fn kit(rate: f32) -> [Vec<f32>; 3] {
    let tone = SoundSpec::tone;
    let kick = Sound::of(tone(Wave::Sine, 150.0, Envelope::blip(0.16)).slide(42.0).volume(0.65))
        .and(0.0, tone(Wave::Noise, 1_800.0, Envelope::blip(0.012)).volume(0.2));
    let snare = Sound::of(tone(Wave::Noise, 5_000.0, Envelope::blip(0.13)).slide(2_000.0).volume(0.45))
        .and(0.0, tone(Wave::Triangle, 210.0, Envelope::blip(0.07)).slide(140.0).volume(0.4));
    let hat = Sound::of(tone(Wave::Noise, 11_000.0, Envelope::blip(0.035)).volume(0.2));
    [render_mix(&kick, rate), render_mix(&snare, rate), render_mix(&hat, rate)]
}

/// A layer being mixed: voices are added at their start, `passes` times
/// in a row, or wrapped round into one pass.
struct Mix {
    out: Vec<f32>,
    length: usize,
    passes: usize,
    wrap: bool,
}

impl Mix {
    fn place(&mut self, start: usize, voice: &[f32]) {
        if self.wrap {
            for (i, sample) in voice.iter().enumerate() {
                self.out[(start + i) % self.length] += sample;
            }
            return;
        }
        for pass in 0..self.passes {
            let start = start + pass * self.length;
            if self.out.len() < start + voice.len() {
                self.out.resize(start + voice.len(), 0.0);
            }
            for (slot, sample) in self.out[start..].iter_mut().zip(voice) {
                *slot += sample;
            }
        }
    }
}

impl Song {
    /// Samples in one step at `sample_rate`; a whole number, so the loop
    /// lands exactly on its start.
    pub fn samples_per_step(&self, sample_rate: u32) -> usize {
        (sample_rate as f32 * 60.0 / (self.bpm * self.steps_per_beat as f32)).round() as usize
    }

    /// Samples in one pass of the song (tails left out).
    pub fn length(&self, sample_rate: u32) -> Result<usize, SongError> {
        Ok(self.calm.steps()? * self.samples_per_step(sample_rate))
    }

    /// Renders both layers. A looping song is exactly [`Song::length`]
    /// long, notes still ringing at its end carried round to its start;
    /// a stinger keeps its tail.
    pub fn render(&self, sample_rate: u32) -> Result<Rendered, SongError> {
        let calm = self.render_layer(&self.calm, sample_rate, 1, self.looping)?;
        let combat = match &self.combat {
            Some(layer) => {
                let (calm_steps, combat_steps) = (self.calm.steps()?, layer.steps()?);
                if combat_steps != calm_steps {
                    return Err(SongError(format!(
                        "the combat layer lasts {combat_steps} steps, the calm one {calm_steps}"
                    )));
                }
                Some(to_pcm(self.render_layer(layer, sample_rate, 1, self.looping)?))
            }
            None => None,
        };
        Ok(Rendered { calm: to_pcm(calm), combat, looping: self.looping })
    }

    /// `layer` as floats, played `passes` times in a row; with `wrap` into
    /// one pass's length, whatever rings past its end added to its start.
    pub(crate) fn render_layer(
        &self,
        layer: &Layer,
        sample_rate: u32,
        passes: usize,
        wrap: bool,
    ) -> Result<Vec<f32>, SongError> {
        let rate = sample_rate as f32;
        let step = self.samples_per_step(sample_rate);
        let ticks = self.arp_ticks.max(1) as usize;
        let tick = step / ticks;
        let [lead, bass, arp, drums] = layer.sequences()?;
        let length = lead.steps * step;
        let mut mix = Mix { out: vec![0.0; length * if wrap { 1 } else { passes }], length, passes, wrap };

        // Notes of the same pitch and length sound the same: render each once.
        let mut cache: HashMap<(u8, u8, usize), Vec<f32>> = HashMap::new();
        fn voice<'c>(
            cache: &'c mut HashMap<(u8, u8, usize), Vec<f32>>,
            rate: f32,
            (slot, instrument): (u8, &Instrument),
            midi: u8,
            samples: usize,
        ) -> &'c [f32] {
            cache
                .entry((slot, midi, samples))
                .or_insert_with(|| render_voice(&instrument.voice(hz(midi), samples as f32 / rate), rate, 1))
        }
        for (slot, sequence, instrument) in [(0, &lead, &layer.band.lead), (1, &bass, &layer.band.bass)] {
            for event in &sequence.events {
                if let What::Note(midi) = event.what {
                    mix.place(
                        event.step * step,
                        voice(&mut cache, rate, (slot, instrument), midi, event.steps * step),
                    );
                }
            }
        }
        for event in &arp.events {
            if let What::Chord { root, minor } = event.what {
                let third = if minor { 3 } else { 4 };
                for at in 0..event.steps * ticks {
                    let offset = match ARP_WALK[at % ARP_WALK.len()] {
                        255 => third,
                        offset => offset,
                    };
                    let tone = root.saturating_add(offset).min(127);
                    mix.place(
                        event.step * step + at * tick,
                        voice(&mut cache, rate, (2, &layer.band.arp), tone, tick),
                    );
                }
            }
        }
        let kit = kit(rate).map(|hit| hit.into_iter().map(|s| s * layer.band.drums).collect::<Vec<f32>>());
        for event in &drums.events {
            if let What::Drums { kick, snare, hat } = event.what {
                for (struck, samples) in [kick, snare, hat].into_iter().zip(&kit) {
                    if struck {
                        mix.place(event.step * step, samples);
                    }
                }
            }
        }
        let mut out = mix.out;
        for sample in &mut out {
            *sample *= MIX;
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(channel: Channel, text: &str) -> Vec<(usize, usize, What)> {
        let sequence = parse(channel, text).unwrap();
        sequence.events.into_iter().map(|e| (e.step, e.steps, e.what)).collect()
    }

    #[test]
    fn notes_name_their_midi_numbers() {
        assert_eq!(note("A4"), Some((69, "")));
        assert_eq!(note("C4"), Some((60, "")));
        assert_eq!(note("C#4"), Some((61, "")));
        assert_eq!(note("Bb2"), Some((46, "")));
        assert_eq!(note("A2m"), Some((45, "m")));
        assert_eq!(note("H4"), None);
        assert_eq!(note("C"), None);
        assert!((hz(69) - 440.0).abs() < 1e-3);
        assert!((hz(81) - 880.0).abs() < 1e-2);
    }

    #[test]
    fn holds_lengthen_notes_and_rests_and_bars_are_steps_or_nothing() {
        assert_eq!(
            parsed(Channel::Lead, "C4 - - . | E4 G4 -"),
            vec![(0, 3, What::Note(60)), (4, 1, What::Note(64)), (5, 2, What::Note(67))]
        );
        assert_eq!(parse(Channel::Lead, "C4 - - . | E4 G4 -").unwrap().steps, 7);
        assert_eq!(parse(Channel::Bass, ". . . .").unwrap(), Sequence { events: vec![], steps: 4 });
    }

    #[test]
    fn the_arpeggio_takes_chords_and_the_drums_take_hits() {
        assert_eq!(
            parsed(Channel::Arp, "C3 - A2m"),
            vec![
                (0, 2, What::Chord { root: 48, minor: false }),
                (2, 1, What::Chord { root: 45, minor: true })
            ]
        );
        assert_eq!(
            parsed(Channel::Drums, "k . sh"),
            vec![
                (0, 1, What::Drums { kick: true, snare: false, hat: false }),
                (2, 1, What::Drums { kick: false, snare: true, hat: true })
            ]
        );
    }

    #[test]
    fn mistakes_are_refused_with_where_they_are() {
        let refused = |channel, text| parse(channel, text).unwrap_err();
        assert_eq!(refused(Channel::Lead, "C4 X4").step, 1);
        assert_eq!(refused(Channel::Lead, "C4 . -").token, "-");
        assert_eq!(refused(Channel::Lead, "- C4").step, 0);
        assert_eq!(refused(Channel::Lead, "C4m").token, "C4m", "only chords are minor");
        assert_eq!(refused(Channel::Drums, "k -").step, 1);
        assert_eq!(refused(Channel::Drums, "kx").token, "kx");
        assert!(refused(Channel::Bass, "Q4").reason.contains("not a note"));
    }

    const BAND: Band = Band {
        lead: Instrument::new(Wave::Square { duty: 0.5 }, 0.3),
        bass: Instrument::new(Wave::Triangle, 0.3),
        arp: Instrument::new(Wave::Square { duty: 0.25 }, 0.1),
        drums: 0.5,
    };

    fn song(parts: &'static [Part]) -> Song {
        Song {
            bpm: 120.0,
            steps_per_beat: 2,
            arp_ticks: 2,
            looping: true,
            calm: Layer { band: BAND, parts },
            combat: None,
        }
    }

    #[test]
    fn parts_rest_where_a_channel_is_empty_and_must_agree_on_length() {
        static PARTS: [Part; 2] = [
            Part { lead: "C4 - E4 -", ..Part::REST },
            Part { lead: "- . . .", bass: "C2 - - -", ..Part::REST },
        ];
        let [lead, bass, arp, drums] = song(&PARTS).calm.sequences().unwrap();
        assert_eq!(lead.events[1], Event { step: 2, steps: 3, what: What::Note(64) }, "held over the part");
        assert_eq!(bass.events, vec![Event { step: 4, steps: 4, what: What::Note(36) }]);
        assert_eq!((lead.steps, bass.steps, arp.steps, drums.steps), (8, 8, 8, 8));

        static UNEVEN: [Part; 1] = [Part { lead: "C4 - E4 -", bass: "C2 -", ..Part::REST }];
        assert!(song(&UNEVEN).render(22_050).unwrap_err().0.contains("Bass has 2 steps"));
    }

    #[test]
    fn a_loop_lasts_its_steps_exactly() {
        static PARTS: [Part; 1] =
            [Part { lead: "C4 - E4 G4", arp: "C3 - - -", drums: "k h s h", ..Part::REST }];
        let song = song(&PARTS);
        // 120 bpm in eighths: a step is a quarter of a second.
        assert_eq!(song.samples_per_step(22_050), 5_513);
        let rendered = song.render(22_050).unwrap();
        assert_eq!(rendered.calm.len(), 4 * 5_513);
        assert_eq!(rendered.calm.len(), song.length(22_050).unwrap());
    }

    #[test]
    fn a_note_ringing_past_the_end_comes_round_to_the_start() {
        // A long release on the last note, and nothing at the start.
        static PARTS: [Part; 1] = [Part { lead: ". . . C5", ..Part::REST }];
        let mut song = song(&PARTS);
        song.calm.band.lead = song.calm.band.lead.shape(0.005, 0.0, 1.0, 0.2);
        let samples = song.render(22_050).unwrap().calm;
        let start = samples[..2_000].iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!(start > 1_000, "the tail is heard at the start ({start})");
    }
}
