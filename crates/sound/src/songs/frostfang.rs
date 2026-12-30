//! Buzkar (Frostfang Tundra): slow, in D minor, 4/4 in eighths, eight steps
//! a bar; eight bars are some twenty-two seconds. Sparse: a bare tune over
//! bass notes that hold whole bars, glints of ice, the drums mostly far off.

use crate::music::{Band, Fight, Instrument, Section, Song};
use crate::synth::Wave;

pub(super) static FROSTFANG: Song = Song {
    bpm: 88.0,
    steps_per_beat: 2,
    bar: 8,
    arp_ticks: 2,
    swing: 0.0,
    echo_steps: 3.0,
    looping: true,
    band: Band {
        lead: Instrument::new(Wave::Triangle, 0.3)
            .shape(0.03, 0.5, 0.5, 0.6)
            .vibrato(0.006, 4.6)
            .breath(0.03)
            .lowpass(2_600.0)
            .space(0.6),
        second: Instrument::pluck(1.6, 0.25, 0.32).lowpass(3_800.0).space(0.55).low(62),
        bass: Instrument::new(Wave::Triangle, 0.32)
            .shape(0.05, 0.8, 0.55, 0.5)
            .lowpass(600.0)
            .space(0.1)
            .low(40),
        arp: Instrument::new(Wave::Sine, 0.07).shape(0.003, 0.14, 0.12, 0.2).space(0.9).low(62),
        drums: 0.45,
    },
    fight: Some(Band {
        lead: Instrument::new(Wave::Sine, 0.0),
        second: Instrument::pluck(0.4, 0.3, 0.16).lowpass(2_600.0).low(50),
        bass: Instrument::new(Wave::Square { duty: 0.5 }, 0.13)
            .shape(0.004, 0.12, 0.45, 0.04)
            .gate(0.55)
            .lowpass(650.0)
            .space(0.03)
            .low(38),
        arp: Instrument::new(Wave::Sine, 0.0),
        drums: 0.55,
    }),
    sections: &[
        // A: the bare tune.
        Section {
            chords: "Dm Bb C Am Dm G Bb A",
            lead: "A4 - - - . . D5 - | F5 - - - - - . . | E5 - - - G4 - . . | A4 - - - - - - . \
                 | . . D5 - E5 - F5 - | B4~ - - - - - . . | D5 - - - C5 - Bb4 - | C#5 - - - - - . .",
            bass: "1 - - - - - - -",
            arp: "8 . . . 5 . . . 10 . . . 5 . . . | 8 . . . . . . . 12 . . . 10 . . .",
            drums: "r . . . . . . . | . . . . r . h .",
            fight: Fight {
                bass: "1 . 1 8 . 1 8 .",
                drums: "k . h k s . h .",
                fill: "k . h k s . s s",
                second: "",
            },
            ..Section::REST
        },
        // B: the sun comes out over the snow, for a while.
        Section {
            chords: "F C Dm Bb F C Gm A",
            lead: "C5 - - - A4 - - - | G4 - - - - - E4 G4 | A4 - - - F4 - A4 - | Bb4 - - - - - . . \
                 | C5 - - D5 F5 - - - | E5 - - - C5 - G4 - | Bb4 - - A4 G4 - Bb4 - | A4 - - - C#5 - E5 -",
            second: "1 . 5 . 8 . 5 . | 10 . 8 . 5 . . .",
            bass: "1 - - - 5 - - -",
            drums: "d . . . t . r . | d . . d t . r .",
            fill: "d . . d . d t t",
            fight: Fight {
                bass: "1 1 . 8 1 . 8 5",
                drums: "k . h . s . k h",
                fill: "k . k s . k s s",
                second: "",
            },
            ..Section::REST
        },
        // C: a kopuz alone in a tent, the wind outside.
        Section {
            chords: "Dm Dm Gm Dm Bb C Dm Dm",
            second: "D4 - A4 - - - F4 - | E4 - F4 - D4 - - - | G4 - Bb4 - D5 - Bb4 - | A4~ - - - F4 - - - \
                   | Bb4 - D5 - F5 - D5 - | E5 - C5 - G4 - - - | F4 - E4 - F4 - A4 - | D4 - - - - - . .",
            bass: "1 - - - - - 5 -",
            drums: "d . . . . . t . | . . d . . . . .",
            fight: Fight {
                bass: "1 . . 1 . . 1 .",
                drums: "k . . k . . s .",
                fill: "k . s k . s k s",
                second: "1 1 8 1 5 1 8 5",
            },
            ..Section::REST
        },
        // D: high and glassy, nothing under it but the ice.
        Section {
            chords: "Gm Dm Bb F Gm Dm A A",
            lead: "D5 - - - - - Bb4 - | A4 - - - - - - - | F5 - - - - - D5 - | C5 - - - - - . . \
                 | Bb4 - - - D5 - G5 - | F5 - - - D5 - A4 - | C#5 - - - E5 - - - | A4 - - - - - . .",
            bass: "1 - - - - - - -",
            arp: "1 . 5 . 8 . 10 . 12 . 10 . 8 . 5 .",
            drums: ". . . . r . . . | . . . . r . r .",
            fight: Fight {
                bass: "1 . 8 . 1 . 8 1",
                drums: "k h . h s h . h",
                fill: "k h s h k s s s",
                second: "",
            },
            ..Section::REST
        },
        // E: a sledge going by.
        Section {
            chords: "Dm C Bb A",
            second: "8 . 5 . 1 . 5 .",
            bass: "1 - - 1 - - 5 -",
            arp: ". . . . 8 . . . . . . . 12 . . .",
            drums: "d . r r t . r r",
            fill: "d . r d t . t t",
            fight: Fight {
                bass: "1 8 . 1 8 . 1 8",
                drums: "k . h k s h k h",
                fill: "k . s k s . s s",
                second: "",
            },
            ..Section::REST
        },
    ],
    forms: &["A B C A' D E B", "C E A D B' E A*", "E B A C D- B* A' D"],
};
