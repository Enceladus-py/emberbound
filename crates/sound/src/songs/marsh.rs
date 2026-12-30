//! Sazkara (Drowned Marsh): 4/4 in eighths, eight steps a bar, slow, in F
//! minor; eight bars are some twenty-seven seconds. A muffled reed over a
//! bass that sinks a semitone a bar, dripping strings and a heartbeat, all
//! of it as if heard through water.

use crate::music::{Band, Fight, Instrument, Section, Song};
use crate::synth::Wave;

pub(super) static MARSH: Song = Song {
    bpm: 72.0,
    steps_per_beat: 2,
    bar: 8,
    arp_ticks: 1,
    swing: 0.0,
    echo_steps: 3.0,
    looping: true,
    band: Band {
        lead: Instrument::new(Wave::Saw, 0.17)
            .shape(0.09, 0.6, 0.6, 0.5)
            .vibrato(0.01, 3.6)
            .detune(0.005)
            .breath(0.04)
            .lowpass(1_000.0)
            .space(0.55),
        second: Instrument::pluck(1.5, 0.45, 0.36).lowpass(1_900.0).space(0.7).low(53),
        bass: Instrument::new(Wave::Triangle, 0.4)
            .shape(0.04, 0.8, 0.6, 0.4)
            .lowpass(380.0)
            .space(0.1)
            .low(37),
        arp: Instrument::new(Wave::Sine, 0.12).shape(0.006, 0.2, 0.1, 0.25).space(0.8).low(60),
        drums: 0.5,
    },
    fight: Some(Band {
        lead: Instrument::new(Wave::Sine, 0.0),
        second: Instrument::pluck(0.4, 0.45, 0.2).lowpass(1_500.0).low(41),
        bass: Instrument::new(Wave::Square { duty: 0.5 }, 0.15)
            .shape(0.004, 0.14, 0.45, 0.05)
            .gate(0.5)
            .lowpass(480.0)
            .space(0.03)
            .low(37),
        arp: Instrument::new(Wave::Sine, 0.0),
        drums: 0.55,
    }),
    sections: &[
        // A: the lament, sinking.
        Section {
            chords: "Fm C Fm Bb Db C Fm C",
            lead: "C5 - - - Ab4 - - - | G4 - - - - - E4 - | F4 - - - Ab4 - C5 - | Bb4 - - - - - . . \
                 | Ab4 - - - F4 - Db5 - | C5 - - - Bb4 - G4 - | Ab4 - - - G4 - F4 - | E4 - - - - - . .",
            bass: "F2 - - - - - - - | E2 - - - - - - - | Eb2 - - - - - - - | D2 - - - - - - - \
                 | Db2 - - - - - - - | C2 - - - - - - - | F2 - - - - - - - | C2 - - - - - - -",
            arp: "8 . . 5 . . 10 . | . . 8 . . . . .",
            drums: "k . k . . . . .",
            fill: "k . k . . . h .",
            fight: Fight {
                bass: "1 . 1 1 . 1 1 .",
                drums: "k . k s . k h s",
                fill: "k . k s . s s s",
                second: "",
            },
            ..Section::REST
        },
        // B: a light over the water, too far off.
        Section {
            chords: "Ab Eb Fm Db Ab Eb Db C",
            lead: "C5 - - - Eb5 - - - | Bb4 - - - - - G4 - | Ab4 - - - C5 - - - | Db5 - - - - - . . \
                 | Eb5 - - - C5 - Ab4 - | G4 - - - Bb4 - Eb5 - | Db5 - - - Ab4 - F4 - | E4 - - - G4 - C5 -",
            second: "1 . 5 . . 8 . 5",
            bass: "1 - - - - - 5 -",
            drums: "d . . . t . . . | d . . d t . . .",
            fight: Fight {
                bass: "1 1 . 1 8 . 1 .",
                drums: "k . h . s . k .",
                fill: "k . k . s k s s",
                second: "",
            },
            ..Section::REST
        },
        // C: only drips, off the beat, no two alike.
        Section {
            chords: "Fm Fm Bbm Fm Db Db C C",
            second: "F4 - . C5 . . Ab4 - | . . G4 - F4 - . . | Bb4 - . F4 . . Db5 - | C5 - - - . . . . \
                   | Ab4 - . F4 . . Db5 - | . . C5 - Ab4 - . . | G4 - . E4 . . C5 - | Bb4 - G4 - E4 - . .",
            bass: "1 - - - - - - -",
            arp: ". . . . . 12 . . | . 10 . . . . . 8 | . . . . 5 . . . | . . . . . . . .",
            drums: "k . k . . . . . | . . . . . . . .",
            fight: Fight {
                bass: "1 . . 1 . . 1 1",
                drums: "k . . k s . . h",
                fill: "k . . s k . s s",
                second: "1 . 1 8 . 1 5 .",
            },
            ..Section::REST
        },
        // D: the reed at its lowest, where the drowned lie.
        Section {
            chords: "Bbm Fm C Fm Bbm Fm Db C",
            lead: "F4 - - - Bb4 - Db5 - | C5 - - - Ab4 - - - | Bb4 - - G4 E4 - - - | F4 - - - - - . . \
                 | Db5 - - C5 Bb4 - F4 - | Ab4 - - - C5 - - - | Db5 - C5 - Ab4 - F4 - | G4~ - - - - - . .",
            bass: "1 - - - 5 - - -",
            arp: "1 . 5 . 8 . 5 .",
            drums: "d . . . . . t . | . . d . . . t .",
            fill: "d . . d . . d t",
            fight: Fight {
                bass: "1 . 1 . 8 . 1 8",
                drums: "k . h k . h s .",
                fill: "k . s k . s s .",
                second: "",
            },
            ..Section::REST
        },
        // E: something wades past.
        Section {
            chords: "Fm Db Bbm C",
            second: ". . 1 . . 5 . .",
            bass: "1 - - 1 - - - -",
            arp: "8 . . . 10 . . . | 5 . . . . . . .",
            drums: "d . . t . . d .",
            fight: Fight {
                bass: "1 1 . 1 1 . 8 5",
                drums: "k k . s k . s .",
                fill: "k k . s s . s s",
                second: "",
            },
            ..Section::REST
        },
    ],
    forms: &["A B C D E A'", "E C A D' B A*", "C- A E B D C' B"],
};
