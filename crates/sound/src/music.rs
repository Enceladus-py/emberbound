//! Music: a small tracker. A [`Song`] is a handful of [`Section`]s written
//! as note strings and the orders they are played in ([`Song::forms`]).
//! Parsed into a [`Score`], it is performed live, a sample at a time, by
//! [`crate::player::Performance`]: nothing is rendered ahead, so a song may
//! be minutes long and costs no memory.
//!
//! # Note strings
//!
//! A section's `chords` give one token for each bar: a chord root, `C`,
//! `F#` (major) or `Am`, `Bbm` (minor); `Am/D` splits the bar in halves.
//! They say how long the section is.
//!
//! The other strings are rows of steps separated by spaces; `|` marks bars
//! for the reader and is skipped. Each step is one of:
//!
//! - a note, `C4`, `F#3`, `Bb2` (letter, optional `#` or `b`, octave);
//!   with a `~` after it, slid into from below, as on a kopuz;
//! - a chord tone: `1`, `3`, `5`, `7`, `8`, `10`, `12`, counted from the
//!   root of the chord of the moment, laid at or just above the
//!   instrument's lowest note ([`Instrument::low`]);
//! - drum hits struck together, a letter each (see [`Drum`]);
//! - `-`, which holds the note before it one more step;
//! - `.`, a rest.
//!
//! A string shorter than its section is a figure, played over and over to
//! fill it; an empty one rests. The arpeggio's steps are `arp_ticks` times
//! quicker than the others'.
//!
//! # Forms
//!
//! A form is an order through the sections, by letter: `A` is the first.
//! What follows the letter changes how the section is played that time:
//! `'` swaps the instruments of the lead and the second voice, `-` leaves
//! the drums out and `*` the lead. The forms are played in turn.
//!
//! A realm's sections also hold what its fight layer plays over them. Both
//! layers go through the same forms, so the game can fade the fight layer
//! in and out over the calm one in time.

use std::fmt;

use crate::synth::{Envelope, Sound, SoundSpec, Wave, render_mix};

/// Who plays a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Lead,
    Second,
    Bass,
    Arp,
    Drums,
}

/// The two layers of a song.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    Calm,
    /// Faded in while the fight is fierce.
    Fight,
}

/// A drum, by its letter in a drum string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drum {
    /// `k`: a round, thumping kick.
    Kick,
    /// `s`: a soft snare.
    Snare,
    /// `h`: a ticking hat.
    Hat,
    /// `d`: the davul's deep skin.
    Dum,
    /// `t`: the thin stick on the davul's other skin.
    Tek,
    /// `r`: a shaker.
    Shaker,
    /// `c`: a soft cymbal, to open a section.
    Cymbal,
}

impl Drum {
    pub const ALL: [(char, Drum); 7] = [
        ('k', Drum::Kick),
        ('s', Drum::Snare),
        ('h', Drum::Hat),
        ('d', Drum::Dum),
        ('t', Drum::Tek),
        ('r', Drum::Shaker),
        ('c', Drum::Cymbal),
    ];

    fn sound(self) -> Sound {
        let tone = SoundSpec::tone;
        let swell = |attack, release| Envelope { attack, decay: 0.0, sustain: 1.0, hold: 0.0, release };
        let noise = |attack, release| tone(Wave::Noise, 22_000.0, swell(attack, release));
        match self {
            Drum::Kick => Sound::of(tone(Wave::Sine, 135.0, swell(0.004, 0.18)).slide(43.0).volume(0.7))
                .and(0.0, noise(0.002, 0.02).band(900.0, 400.0).volume(0.3)),
            Drum::Snare => Sound::of(noise(0.002, 0.13).band(2_300.0, 1_300.0).volume(0.6))
                .and(0.0, tone(Wave::Triangle, 200.0, swell(0.002, 0.08)).slide(140.0).volume(0.35)),
            Drum::Hat => Sound::of(noise(0.002, 0.035).band(6_500.0, 6_500.0).volume(0.24)),
            Drum::Dum => Sound::of(tone(Wave::Sine, 98.0, swell(0.005, 0.3)).slide(58.0).volume(0.75))
                .and(0.0, tone(Wave::Triangle, 196.0, swell(0.003, 0.06)).slide(120.0).volume(0.2))
                .and(0.0, noise(0.003, 0.04).band(500.0, 260.0).volume(0.4)),
            Drum::Tek => Sound::of(tone(Wave::Triangle, 430.0, swell(0.002, 0.05)).slide(340.0).volume(0.28))
                .and(0.0, noise(0.002, 0.04).band(2_600.0, 1_900.0).volume(0.4)),
            Drum::Shaker => Sound::of(noise(0.025, 0.05).band(5_000.0, 5_600.0).volume(0.24)),
            Drum::Cymbal => Sound::of(noise(0.01, 1.3).band(6_500.0, 4_200.0).volume(0.3)),
        }
    }
}

/// What a step starts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum What {
    /// A note, by its MIDI number (`A4` is 69), and whether it is slid into.
    Note { midi: u8, slid: bool },
    /// Drums struck together: a bit for each of [`Drum::ALL`].
    Drums(u8),
}

/// A note or drum hit, `steps` long, starting at step `step` of its channel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Event {
    pub step: usize,
    pub steps: usize,
    pub what: What,
}

/// A song that can't be played, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SongError(pub String);

impl fmt::Display for SongError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The steps of a note string, bars skipped.
fn steps(text: &str) -> impl Iterator<Item = &str> {
    text.split_whitespace().filter(|token| *token != "|")
}

/// The pitch class (`C` is 0) a token starts with, and what is left of it.
fn pitch_class(token: &str) -> Option<(i32, &str)> {
    let semitone = match token.chars().next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = &token[1..];
    Some(if let Some(rest) = rest.strip_prefix('#') {
        (semitone + 1, rest)
    } else if let Some(rest) = rest.strip_prefix('b') {
        (semitone - 1, rest)
    } else {
        (semitone, rest)
    })
}

/// The MIDI number of a note such as `C4`, `F#3` or `Bb2`, and what is left
/// after it.
fn note(token: &str) -> Option<(u8, &str)> {
    let (semitone, rest) = pitch_class(token)?;
    let octave = rest.chars().next()?.to_digit(10)? as i32;
    let midi = u8::try_from(12 * (octave + 1) + semitone).ok().filter(|midi| *midi <= 127)?;
    Some((midi, &rest[1..]))
}

/// The chord of the moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    /// The root's pitch class, `0..12`.
    pub root: u8,
    pub minor: bool,
}

impl Chord {
    fn parse(token: &str) -> Option<Chord> {
        let (semitone, rest) = pitch_class(token)?;
        let minor = match rest {
            "" => false,
            "m" => true,
            _ => return None,
        };
        Some(Chord { root: semitone.rem_euclid(12) as u8, minor })
    }

    /// The MIDI number of chord tone `degree`, the root lying within an
    /// octave above `low`.
    fn tone(self, degree: &str, low: u8) -> Option<u8> {
        let third = if self.minor { 3 } else { 4 };
        let above = match degree {
            "1" => 0,
            "3" => third,
            "5" => 7,
            "7" => 10,
            "8" => 12,
            "10" => 12 + third,
            "12" => 19,
            _ => return None,
        };
        Some(low + (self.root as i32 - low as i32).rem_euclid(12) as u8 + above)
    }
}

/// The chord at each step of a section, from its `chords`.
pub fn chords(text: &str, bar: usize) -> Result<Vec<Chord>, SongError> {
    let mut out = Vec::new();
    for token in steps(text) {
        let parsed: Option<Vec<Chord>> = token.split('/').map(Chord::parse).collect();
        let parsed = parsed.ok_or_else(|| SongError(format!("`{token}` is not a chord")))?;
        if !bar.is_multiple_of(parsed.len()) {
            return Err(SongError(format!("`{token}` does not divide a bar of {bar} steps")));
        }
        for chord in &parsed {
            out.extend(std::iter::repeat_n(*chord, bar / parsed.len()));
        }
    }
    Ok(out)
}

/// Parses `text` as `channel`'s string over `chords`, `ticks` of its steps
/// to each of theirs; a figure is repeated to fill the section.
pub fn parse(
    channel: Channel,
    text: &str,
    chords: &[Chord],
    ticks: usize,
    low: u8,
) -> Result<Vec<Event>, SongError> {
    let tokens: Vec<&str> = steps(text).collect();
    let length = chords.len() * ticks;
    let mut events: Vec<Event> = Vec::new();
    if tokens.is_empty() {
        return Ok(events);
    }
    if !length.is_multiple_of(tokens.len()) {
        return Err(SongError(format!(
            "{channel:?} has {} steps where the section has {length}",
            tokens.len()
        )));
    }
    // Whether the last step started or held something a `-` may hold.
    let mut holding = false;
    for step in 0..length {
        let token = tokens[step % tokens.len()];
        let error = |reason| Err(SongError(format!("{channel:?} step {step}: `{token}` {reason}")));
        let what = match token {
            "." => {
                holding = false;
                continue;
            }
            "-" if channel == Channel::Drums => return error("holds nothing: drums ring by themselves"),
            "-" => {
                match events.last_mut() {
                    Some(event) if holding => event.steps += 1,
                    _ => return error("holds nothing: it follows a rest or starts the string"),
                }
                continue;
            }
            _ if channel == Channel::Drums => {
                let mut hits = 0;
                for letter in token.chars() {
                    match Drum::ALL.iter().position(|(drum, _)| *drum == letter) {
                        Some(index) => hits |= 1 << index,
                        None => return error("is not a drum hit"),
                    }
                }
                What::Drums(hits)
            }
            _ => {
                if let Some(midi) = chords[step / ticks].tone(token, low) {
                    What::Note { midi, slid: false }
                } else {
                    match note(token) {
                        Some((midi, "")) => What::Note { midi, slid: false },
                        Some((midi, "~")) => What::Note { midi, slid: true },
                        _ => return error("is neither a note (such as C4, F#3 or Bb2~) nor a chord tone"),
                    }
                }
            }
        };
        holding = channel != Channel::Drums;
        events.push(Event { step, steps: 1, what });
    }
    Ok(events)
}

/// What makes an instrument's sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tone {
    Wave(Wave),
    /// A plucked string: `ring` is about how many seconds a middle note
    /// rings, `soft` how dull it is, `0..=0.5`.
    Pluck {
        ring: f32,
        soft: f32,
    },
}

/// How a channel's notes sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Instrument {
    pub tone: Tone,
    pub attack: f32,
    pub decay: f32,
    /// Level held after the decay, `0..=1`.
    pub sustain: f32,
    /// Seconds the note fades for once it ends.
    pub release: f32,
    /// Share of its length a note sounds before it lets go, so repeated
    /// notes stay apart.
    pub gate: f32,
    /// Vibrato depth as a share of the pitch, and its rate in Hz. It sets in
    /// once a note has been held for a moment.
    pub vibrato: (f32, f32),
    /// A second voice this share of the pitch away, beating against the
    /// first as two strings or two pipes do; 0 for none.
    pub detune: f32,
    /// How much breath is heard round the note, `0..=1`.
    pub breath: f32,
    pub lowpass: Option<f32>,
    /// How much of it the echo and the room take up.
    pub space: f32,
    /// The lowest MIDI note chord tones are laid on.
    pub low: u8,
    pub volume: f32,
}

impl Instrument {
    /// A plain voice: `wave` at `volume`, a quick attack and a short fade.
    pub const fn new(wave: Wave, volume: f32) -> Instrument {
        Instrument {
            tone: Tone::Wave(wave),
            attack: 0.008,
            decay: 0.1,
            sustain: 0.7,
            release: 0.08,
            gate: 0.9,
            vibrato: (0.0, 0.0),
            detune: 0.0,
            breath: 0.0,
            lowpass: None,
            space: 0.3,
            low: 48,
            volume,
        }
    }

    /// A plucked string (see [`Tone::Pluck`]).
    pub const fn pluck(ring: f32, soft: f32, volume: f32) -> Instrument {
        Instrument {
            tone: Tone::Pluck { ring, soft },
            attack: 0.0,
            decay: 0.0,
            sustain: 1.0,
            release: 0.12,
            gate: 1.0,
            ..Instrument::new(Wave::Sine, volume)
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

    pub const fn detune(self, share: f32) -> Instrument {
        Instrument { detune: share, ..self }
    }

    pub const fn breath(self, breath: f32) -> Instrument {
        Instrument { breath, ..self }
    }

    pub const fn lowpass(self, hz: f32) -> Instrument {
        Instrument { lowpass: Some(hz), ..self }
    }

    pub const fn space(self, space: f32) -> Instrument {
        Instrument { space, ..self }
    }

    pub const fn low(self, midi: u8) -> Instrument {
        Instrument { low: midi, ..self }
    }
}

/// The players of one layer: an instrument for each pitched channel, and
/// how loud the drums play.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub lead: Instrument,
    pub second: Instrument,
    pub bass: Instrument,
    pub arp: Instrument,
    pub drums: f32,
}

/// What the fight layer plays over a section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fight {
    pub second: &'static str,
    pub bass: &'static str,
    pub drums: &'static str,
    /// Takes the place of the drums' last steps.
    pub fill: &'static str,
}

/// A stretch of a song (see the module's notes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Section {
    pub chords: &'static str,
    pub lead: &'static str,
    pub second: &'static str,
    pub bass: &'static str,
    pub arp: &'static str,
    pub drums: &'static str,
    /// Takes the place of the drums' last steps.
    pub fill: &'static str,
    pub fight: Fight,
}

impl Section {
    /// Everyone resting; fill in the ones that play.
    pub const REST: Section = Section {
        chords: "",
        lead: "",
        second: "",
        bass: "",
        arp: "",
        drums: "",
        fill: "",
        fight: Fight { second: "", bass: "", drums: "", fill: "" },
    };
}

/// A piece of music.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Song {
    pub bpm: f32,
    /// Steps per beat: 2 makes each step an eighth note, 4 a sixteenth.
    pub steps_per_beat: u32,
    /// Steps in a bar.
    pub bar: usize,
    /// The arpeggio's steps to each of the others'.
    pub arp_ticks: usize,
    /// How late every other step comes, as a share of a step.
    pub swing: f32,
    /// How many steps later the echo answers.
    pub echo_steps: f32,
    /// Goes on for ever (screens and realms) or is played once (stingers).
    pub looping: bool,
    pub band: Band,
    /// The fight layer's players, if it has one; its lead and arpeggio rest.
    pub fight: Option<Band>,
    pub sections: &'static [Section],
    pub forms: &'static [&'static str],
}

/// The pitch of MIDI note `midi`, in Hz.
pub fn hz(midi: u8) -> f32 {
    440.0 * 2f32.powf((midi as f32 - 69.0) / 12.0)
}

/// How a section is played this time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turn {
    pub section: usize,
    /// The lead and the second voice trade instruments.
    pub swapped: bool,
    /// The drums rest.
    pub undrummed: bool,
    /// The lead rests.
    pub tuneless: bool,
}

fn form(text: &str, sections: usize) -> Result<Vec<Turn>, SongError> {
    text.split_whitespace()
        .map(|token| {
            let bad = || SongError(format!("form `{text}`: `{token}` is not a section"));
            let letter = token.bytes().next().ok_or_else(bad)?;
            let section = letter.checked_sub(b'A').map(usize::from).filter(|at| *at < sections);
            let mut turn =
                Turn { section: section.ok_or_else(bad)?, swapped: false, undrummed: false, tuneless: false };
            for how in token[1..].chars() {
                match how {
                    '\'' => turn.swapped = true,
                    '-' => turn.undrummed = true,
                    '*' => turn.tuneless = true,
                    _ => return Err(bad()),
                }
            }
            Ok(turn)
        })
        .collect()
}

/// An [`Event`] placed in time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Cue {
    /// Samples from the section's start.
    pub at: usize,
    /// How long it is held, in samples.
    pub samples: usize,
    pub channel: Channel,
    pub what: What,
    /// How heavily it falls: the bar's first step the most.
    pub weight: f32,
}

/// One layer of a section, in the order it is played.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Cues(pub Vec<Cue>);

/// A song parsed and timed for one sample rate, ready to be performed.
#[derive(Debug, Clone, PartialEq)]
pub struct Score {
    pub song: Song,
    pub sample_rate: u32,
    pub(crate) forms: Vec<Vec<Turn>>,
    /// Each section's calm and fight cues, and its length in samples.
    pub(crate) sections: Vec<([Cues; 2], usize)>,
    /// The sound of each of [`Drum::ALL`].
    pub(crate) kit: Vec<Vec<f32>>,
}

impl Song {
    /// Samples in one step at `sample_rate`; a whole number, so both layers
    /// stay together.
    pub fn samples_per_step(&self, sample_rate: u32) -> usize {
        (sample_rate as f32 * 60.0 / (self.bpm * self.steps_per_beat as f32)).round() as usize
    }

    /// Parses the song and times it at `sample_rate`.
    pub fn score(&self, sample_rate: u32) -> Result<Score, SongError> {
        let step = self.samples_per_step(sample_rate);
        let mut sections = Vec::new();
        for (index, section) in self.sections.iter().enumerate() {
            let letter = (b'A' + index as u8) as char;
            let named = |error: SongError| SongError(format!("section {letter}: {error}"));
            let chords = chords(section.chords, self.bar).map_err(named)?;
            if chords.is_empty() {
                return Err(named(SongError("has no chords".into())));
            }
            let calm = [
                (Channel::Lead, section.lead, self.band.lead.low),
                (Channel::Second, section.second, self.band.second.low),
                (Channel::Bass, section.bass, self.band.bass.low),
                (Channel::Arp, section.arp, self.band.arp.low),
            ];
            let calm = self.cues(&chords, &calm, (section.drums, section.fill), step).map_err(named)?;
            let fight = match &self.fight {
                Some(band) => {
                    let voices = [
                        (Channel::Second, section.fight.second, band.second.low),
                        (Channel::Bass, section.fight.bass, band.bass.low),
                    ];
                    self.cues(&chords, &voices, (section.fight.drums, section.fight.fill), step)
                        .map_err(named)?
                }
                None => Cues::default(),
            };
            sections.push(([calm, fight], chords.len() * step));
        }
        let forms: Vec<Vec<Turn>> =
            self.forms.iter().map(|text| form(text, sections.len())).collect::<Result<_, _>>()?;
        if forms.is_empty() || forms.iter().any(Vec::is_empty) {
            return Err(SongError("a form is empty".into()));
        }
        let kit = Drum::ALL.iter().map(|(_, drum)| render_mix(&drum.sound(), sample_rate as f32)).collect();
        Ok(Score { song: *self, sample_rate, forms, sections, kit })
    }

    fn cues(
        &self,
        chords: &[Chord],
        voices: &[(Channel, &str, u8)],
        (drums, fill): (&str, &str),
        step: usize,
    ) -> Result<Cues, SongError> {
        let mut cues = Vec::new();
        let mut add = |channel, ticks: usize, events: Vec<Event>| {
            for event in events {
                let tick = event.step;
                let late = if ticks == 1 && tick % 2 == 1 { (self.swing * step as f32) as usize } else { 0 };
                let weight = match (tick % (self.bar * ticks), tick % (2 * ticks)) {
                    (0, _) => 1.0,
                    (_, 0) => 0.92,
                    _ => 0.8,
                };
                cues.push(Cue {
                    at: tick * step / ticks + late,
                    samples: event.steps * step / ticks,
                    channel,
                    what: event.what,
                    weight,
                });
            }
        };
        for &(channel, text, low) in voices {
            let ticks = if channel == Channel::Arp { self.arp_ticks.max(1) } else { 1 };
            add(channel, ticks, parse(channel, text, chords, ticks, low)?);
        }
        let mut hits = parse(Channel::Drums, drums, chords, 1, 0)?;
        let filled = steps(fill).count();
        if filled > 0 {
            let from = chords
                .len()
                .checked_sub(filled)
                .ok_or_else(|| SongError("the fill is longer than its section".into()))?;
            hits.retain(|hit| hit.step < from);
            let last = parse(Channel::Drums, fill, &chords[from..], 1, 0)?;
            hits.extend(last.into_iter().map(|hit| Event { step: hit.step + from, ..hit }));
        }
        add(Channel::Drums, 1, hits);
        cues.sort_by_key(|cue| cue.at);
        Ok(Cues(cues))
    }
}

impl Score {
    /// Samples in form number `index`, without the tails of its last notes.
    pub fn form_length(&self, index: usize) -> usize {
        self.forms[index].iter().map(|turn| self.sections[turn.section].1).sum()
    }

    /// Samples until everything has been played and the first form comes
    /// round again.
    pub fn length(&self) -> usize {
        (0..self.forms.len()).map(|index| self.form_length(index)).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AM: Chord = Chord { root: 9, minor: true };
    const C: Chord = Chord { root: 0, minor: false };

    fn note_at(step: usize, steps: usize, midi: u8) -> Event {
        Event { step, steps, what: What::Note { midi, slid: false } }
    }

    #[test]
    fn notes_name_their_midi_numbers() {
        assert_eq!(note("A4"), Some((69, "")));
        assert_eq!(note("C#4~"), Some((61, "~")));
        assert_eq!(note("Bb2"), Some((46, "")));
        assert_eq!(note("Cb4"), Some((59, "")), "a flat may fall below its octave");
        assert_eq!(note("H4"), None);
        assert_eq!(note("C"), None);
        assert!((hz(69) - 440.0).abs() < 1e-3);
        assert!((hz(81) - 880.0).abs() < 1e-2);
    }

    #[test]
    fn chords_last_a_bar_or_half_of_one() {
        assert_eq!(chords("Am C/Am", 4).unwrap(), [AM, AM, AM, AM, C, C, AM, AM]);
        assert!(chords("Am7", 4).is_err() && chords("Am/C", 3).is_err());
    }

    #[test]
    fn holds_lengthen_notes_and_figures_repeat() {
        let parsed = parse(Channel::Lead, "C4 - - . | E4~ G4 - .", &[C; 8], 1, 48).unwrap();
        let slid = Event { step: 4, steps: 1, what: What::Note { midi: 64, slid: true } };
        assert_eq!(parsed, [note_at(0, 3, 60), slid, note_at(5, 2, 67)]);
        // Chord tones follow the chords, from the lowest note up.
        let chords = [AM, AM, C, C];
        let bass = parse(Channel::Bass, "1 5", &chords, 1, 40).unwrap();
        assert_eq!(bass, [note_at(0, 1, 45), note_at(1, 1, 52), note_at(2, 1, 48), note_at(3, 1, 55)]);
        assert_eq!(parse(Channel::Arp, "1 3 8", &[AM, AM, AM], 2, 57).unwrap()[1], note_at(1, 1, 60));
    }

    #[test]
    fn mistakes_are_refused_with_where_they_are() {
        let refused = |channel, text| parse(channel, text, &[C; 4], 1, 48).unwrap_err().0;
        assert!(refused(Channel::Lead, "C4 X4 . .").contains("step 1: `X4`"));
        assert!(refused(Channel::Lead, "C4 . - .").contains("holds nothing"));
        assert!(refused(Channel::Lead, "- C4").contains("step 0"));
        assert!(refused(Channel::Drums, "k -").contains("step 1"));
        assert!(refused(Channel::Drums, "kx .").contains("`kx`"));
        assert!(refused(Channel::Bass, "C2 . .").contains("3 steps where the section has 4"));
    }

    #[test]
    fn a_form_says_how_each_section_is_played() {
        let turns = form("A B'-  C*", 3).unwrap();
        let plain = Turn { section: 0, swapped: false, undrummed: false, tuneless: false };
        assert_eq!(turns[0], plain);
        assert_eq!(turns[1], Turn { section: 1, swapped: true, undrummed: true, ..plain });
        assert_eq!(turns[2], Turn { section: 2, tuneless: true, ..plain });
        assert!(form("A D", 3).is_err() && form("A?", 3).is_err());
    }
}
