//! Kumsar (Sunscar Dunes): 4/4 in eighths grouped 3+3+2, eight steps a bar;
//! E Hijaz (E F G# A B C D), its F to G# the step that sounds of the
//! desert. Eight bars are some eighteen seconds. A reed and a saz over the
//! darbuka's dum and tek.

use crate::music::{Band, Fight, Instrument, Section, Song};
use crate::synth::Wave;

pub(super) static SUNSCAR: Song = Song {
    bpm: 108.0,
    steps_per_beat: 2,
    bar: 8,
    arp_ticks: 2,
    swing: 0.0,
    echo_steps: 3.0,
    looping: true,
    band: Band {
        lead: Instrument::new(Wave::Square { duty: 0.25 }, 0.17)
            .shape(0.02, 0.3, 0.7, 0.12)
            .vibrato(0.013, 5.4)
            .breath(0.05)
            .lowpass(2_200.0)
            .space(0.45),
        second: Instrument::pluck(0.8, 0.2, 0.32).lowpass(4_600.0).space(0.35).low(52),
        bass: Instrument::new(Wave::Triangle, 0.38)
            .shape(0.008, 0.3, 0.6, 0.08)
            .gate(0.8)
            .space(0.05)
            .low(40),
        arp: Instrument::pluck(0.6, 0.45, 0.12).lowpass(2_400.0).space(0.4).low(57),
        drums: 0.55,
    },
    fight: Some(Band {
        lead: Instrument::new(Wave::Sine, 0.0),
        second: Instrument::pluck(0.3, 0.3, 0.15).lowpass(2_600.0).low(52),
        bass: Instrument::new(Wave::Square { duty: 0.5 }, 0.13)
            .shape(0.004, 0.1, 0.5, 0.03)
            .gate(0.6)
            .lowpass(700.0)
            .space(0.03)
            .low(40),
        arp: Instrument::new(Wave::Sine, 0.0),
        drums: 0.5,
    }),
    sections: &[
        // A: the caravan's tune.
        Section {
            chords: "E F Am E Am Dm F E",
            lead: "E4 F4 G#4 A4 B4 - A4 G#4 | A4 - G#4 F4 A4 - - . | F4 G#4 A4 B4 C5 - B4 A4 | G#4 - F4 - E4 - - . \
                 | B4 C5 D5 - C5 B4 A4 - | D5 - C5 B4 A4 - F4 - | A4 - G#4 F4 E4 - F4 G#4 | E4 - - - - - . .",
            bass: "1 - - 1 - - 5 -",
            arp: "1 . . . . . 5 . . . . . 8 . 5 .",
            drums: "d . . d . . t . | d . r d . r t .",
            fill: "d . . d . . t t",
            fight: Fight {
                bass: "1 . 8 1 . 8 1 8",
                drums: "k h h k h h s h",
                fill: "k h s k h s s s",
                second: "",
            },
            ..Section::REST
        },
        // B: down the four steps from the high dune.
        Section {
            chords: "Am G F E Am G F E",
            lead: "E5 - - D5 C5 - A4 - | D5 - - C5 B4 - G4 - | C5 - - B4 A4 - F4 - | G#4 - A4 - B4 - - - \
                 | A4 B4 C5 - E5 - - - | D5 C5 B4 - D5 - - - | C5 B4 A4 - C5 - A4 - | B4 - G#4 - E4 - - -",
            second: "1 . 5 8 . 5 10 .",
            bass: "1 - - 5 - - 8 -",
            drums: "d . t d . t t . | d t t d . t t .",
            fill: "d t t d t t t t",
            fight: Fight {
                bass: "1 1 8 1 1 8 1 8",
                drums: "k . h k . h s h",
                fill: "k . s k . s k s",
                second: "",
            },
            ..Section::REST
        },
        // C: the saz lets go, the darbuka with it.
        Section {
            chords: "E E F E Dm E F E",
            second: "E4 E4 F4 G#4 A4 G#4 F4 E4 | G#4 A4 B4 - B4 A4 G#4 - | A4 C5 B4 A4 G#4 A4 F4 - | E4 F4 G#4 F4 E4 - - - \
                   | D5 C5 D5 F5 D5 C5 A4 - | B4 C5 D5 C5 B4 A4 G#4 - | A4 G#4 F4 A4 G#4 F4 A4 - | G#4 F4 E4 - E4 - - -",
            bass: "1 - - - - - 1 -",
            drums: "d r t d r t t r | d t r d r t t t",
            fill: "d t d t d t t t",
            fight: Fight {
                bass: "1 . . 1 . . 5 8",
                drums: "k . . k . . s h",
                fill: "k s . k s . s s",
                second: "",
            },
            ..Section::REST
        },
        // D: a taksim: the reed alone in the heat, no beat to hurry it.
        Section {
            chords: "E E Am E F Dm E E",
            lead: "B4~ - - - - - C5 B4 | A4 - - G#4 - - - . | A4 - C5 - E5 - - - | D5 - C5 - B4 - - . \
                 | C5~ - - - A4 - F4 - | D5 - - C5 A4 - - . | G#4 - A4 - B4 - D5 - | B4 - - - - - . .",
            bass: "1 - - - - - - -",
            arp: "1 . . . . . . . 5 . . . . . . . | . . . . 8 . . . . . . . 5 . . .",
            fight: Fight {
                bass: "1 . 8 . 1 8 . 8",
                drums: "k . h h s . h h",
                fill: "k . s s k . s s",
                second: "1 1 5 1 1 5 8 5",
            },
            ..Section::REST
        },
        // E: camels' feet.
        Section {
            chords: "E F Dm E",
            second: "1 . 1 5 . 5 8 .",
            bass: "1 - - 1 - - 5 -",
            drums: "d . r t . r t r",
            fill: "d d t d d t t t",
            fight: Fight {
                bass: "1 8 1 1 8 1 8 5",
                drums: "k h k k h k s h",
                fill: "k k s k k s s s",
                second: "",
            },
            ..Section::REST
        },
    ],
    forms: &["A B C A' D E B' C A", "E C A B D A* C' B", "D A E B A' C D B* E"],
};
