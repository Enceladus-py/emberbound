//! An elder dragon's fight: fast and heavy, in E minor, 4/4 in eighths,
//! eight steps a bar; eight bars are twelve seconds. The fight layer joins
//! when the dragon enrages: a high arpeggio over a driving kick.

use crate::music::{Band, Fight, Instrument, Section, Song};
use crate::synth::Wave;

pub(super) static ELDER_DRAGON: Song = Song {
    bpm: 160.0,
    steps_per_beat: 2,
    bar: 8,
    arp_ticks: 2,
    swing: 0.0,
    echo_steps: 3.0,
    looping: true,
    band: Band {
        lead: Instrument::new(Wave::Saw, 0.15)
            .shape(0.01, 0.25, 0.7, 0.08)
            .vibrato(0.01, 6.0)
            .detune(0.006)
            .lowpass(2_000.0)
            .space(0.35),
        second: Instrument::pluck(0.6, 0.2, 0.34).lowpass(3_600.0).space(0.3).low(52),
        bass: Instrument::new(Wave::Square { duty: 0.5 }, 0.17)
            .shape(0.005, 0.12, 0.6, 0.03)
            .gate(0.7)
            .lowpass(560.0)
            .space(0.04)
            .low(35),
        arp: Instrument::pluck(0.35, 0.35, 0.11).lowpass(2_600.0).space(0.3).low(52),
        drums: 0.6,
    },
    fight: Some(Band {
        lead: Instrument::new(Wave::Sine, 0.0),
        second: Instrument::new(Wave::Square { duty: 0.25 }, 0.09)
            .shape(0.004, 0.1, 0.35, 0.04)
            .gate(0.7)
            .lowpass(2_200.0)
            .space(0.4)
            .low(64),
        bass: Instrument::new(Wave::Saw, 0.13)
            .shape(0.005, 0.1, 0.5, 0.03)
            .gate(0.6)
            .lowpass(420.0)
            .space(0.03)
            .low(35),
        arp: Instrument::new(Wave::Sine, 0.0),
        drums: 0.6,
    }),
    sections: &[
        // A: the dragon's call.
        Section {
            chords: "Em C D B Em C D B",
            lead: "E4 - G4 - B4 - E5 - | D5 - C5 - B4 - G4 - | A4 - D5 - F#5 - D5 - | D#5 - - - B4 - F#4 - \
                 | E5 - - D5 E5 - G5 - | E5 - - D5 C5 - G4 - | F#5 - - E5 D5 - A4 - | B4 - - - - - . .",
            bass: "1 8 1 8 1 8 1 8",
            arp: "1 . 5 . 8 . 5 .",
            drums: "k h s h k k s h",
            fill: "k h s h k s s s",
            fight: Fight {
                second: "1 5 8 10 8 5 10 8",
                bass: "1 1 1 1 1 1 1 1",
                drums: "kh h kh h kh h kh h",
                fill: "kh h kh h ks s ks s",
            },
            ..Section::REST
        },
        // B: it takes wing.
        Section {
            chords: "Am Em C B Am Em C B",
            lead: "A4 - C5 - E5 - A5 - | G5 - F#5 - E5 - B4 - | C5 - E5 - G5 - E5 - | F#5 - - - D#5 - - - \
                 | A5 - - G5 E5 - C5 - | B4 - - - E5 - G5 - | G5 - F#5 - E5 - C5 - | D#5 - - - B4 - D#5 F#5",
            second: ". . 5 . . 5 8 .",
            bass: "1 . 1 8 . 1 8 5",
            drums: "k h s k h k s h",
            fill: "k s s k s s s s",
            fight: Fight {
                second: "8 . 5 8 . 5 10 .",
                bass: "1 . 1 1 . 1 1 .",
                drums: "k h k h s h k h",
                fill: "k s k s k s s s",
            },
            ..Section::REST
        },
        // C: its shadow falls: a half step up, half the pace.
        Section {
            chords: "Em F Em F G F Em B",
            lead: "B4 - - - E5 - - - | F5 - - E5 C5 - A4 - | G5 - - - E5 - B4 - | A4 - C5 - F5 - - - \
                 | D5 - G5 - - - E5 D5 | C5 - F5 - - - E5 C5 | B4 - E5 - G5 - E5 - | D#5 - F#5 - B5 - - -",
            bass: "1 - - 1 - - 1 1",
            drums: "d . . k s . . k | d . k . s . . .",
            fill: "d . d d s . s s",
            fight: Fight {
                second: "1 . . 8 . . 5 .",
                bass: "1 1 . 1 1 . 1 1",
                drums: "k . h k s . h h",
                fill: "k . s k s . s s",
            },
            ..Section::REST
        },
        // D: the hunters ride: a kopuz at full gallop.
        Section {
            chords: "Em D C B Em D C B",
            second: "E4 E4 B4 E4 G4 F#4 E4 - | D4 D4 A4 D4 F#4 E4 D4 - | C4 E4 G4 C5 B4 G4 E4 - | B3 D#4 F#4 B4 A4 F#4 D#4 - \
                   | E5 E5 G5 E5 B4 C5 B4 - | D5 D5 F#5 D5 A4 B4 A4 - | G4 C5 E5 C5 G4 E4 G4 - | F#4 B4 D#5 F#5 D#5 B4 F#4 -",
            bass: "1 - 1 1 - 1 5 -",
            drums: "d t t d d t t t",
            fill: "d t d t d d t t",
            fight: Fight {
                second: "",
                bass: "1 1 8 1 1 8 1 8",
                drums: "k k h k k h s h",
                fill: "k k s k k s s s",
            },
            ..Section::REST
        },
        // E: it circles, high up; everyone looks for it.
        Section {
            chords: "C D Em G Am Em B B",
            lead: "E5 - - - - - G5 - | F#5 - - - D5 - A4 - | B4 - - - - - E5 - | D5 - - - B4 - - - \
                 | C5 - - - E5 - A5 - | G5 - - - E5 - B4 - | D#5 - - - F#5 - - - | B4 - - - - - . .",
            bass: "1 - - - 5 - - -",
            arp: "1 . 3 . 5 . 8 . 10 . 8 . 5 . 3 .",
            drums: "d . . r t . . r",
            fill: "d . d . d d s s",
            fight: Fight {
                second: "",
                bass: "1 . 1 . 1 . 1 8",
                drums: "kh . h h ks . h h",
                fill: "k . s . k s s s",
            },
            ..Section::REST
        },
        // F: claws.
        Section {
            chords: "Em C Am B",
            second: "1 1 5 1 1 5 8 5",
            bass: "1 1 . 1 1 . 1 8",
            drums: "k t s k t k s t",
            fill: "k s t k s t s s",
            fight: Fight {
                second: "8 10 8 5 8 10 12 10",
                bass: "1 1 1 1 1 1 1 1",
                drums: "kh h ks h kh h ks h",
                fill: "ks s . ks s . ks s",
            },
            ..Section::REST
        },
    ],
    forms: &["A B C D E F B' A C*", "D A F C B A' E D B", "F B D C A* E- A B D"],
};
