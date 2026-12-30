//! The stingers, played once.

use crate::music::{Band, Instrument, Section, Song};
use crate::synth::Wave;

pub(super) static VICTORY: Song = Song {
    bpm: 150.0,
    steps_per_beat: 2,
    bar: 4,
    arp_ticks: 2,
    swing: 0.0,
    echo_steps: 3.0,
    looping: false,
    band: Band {
        lead: Instrument::new(Wave::Square { duty: 0.5 }, 0.17)
            .shape(0.01, 0.3, 0.7, 0.5)
            .vibrato(0.01, 5.8)
            .detune(0.005)
            .lowpass(2_800.0)
            .space(0.45),
        second: Instrument::pluck(1.2, 0.25, 0.3).lowpass(4_000.0).space(0.4).low(55),
        bass: Instrument::new(Wave::Triangle, 0.35).shape(0.008, 0.4, 0.7, 0.3).space(0.1).low(40),
        arp: Instrument::pluck(0.6, 0.35, 0.13).lowpass(3_200.0).low(55),
        drums: 0.6,
    },
    fight: None,
    sections: &[Section {
        chords: "G G C D G",
        lead: "G4 B4 D5 G5 | - - . . | E5 - F#5 - | G5 - - - | - - - -",
        second: ". . . . | . . . . | C4 E4 G4 C5 | D4 F#4 A4 D5 | G4 B4 D5 G5",
        bass: "G2 - - - | - - . . | C3 - - - | D3 - - - | G2 - - -",
        arp: "1 3 5 8 10 8 5 3",
        drums: "k . . . | d . t t | k . . . | s . s s | kc . . .",
        ..Section::REST
    }],
    forms: &["A"],
};

pub(super) static DEFEAT: Song = Song {
    bpm: 84.0,
    steps_per_beat: 2,
    bar: 4,
    arp_ticks: 1,
    swing: 0.0,
    echo_steps: 2.0,
    looping: false,
    band: Band {
        lead: Instrument::new(Wave::Triangle, 0.33)
            .shape(0.04, 0.4, 0.65, 0.6)
            .vibrato(0.01, 4.6)
            .breath(0.03)
            .lowpass(2_200.0)
            .space(0.6),
        second: Instrument::pluck(1.6, 0.4, 0.25).lowpass(2_200.0).space(0.5).low(52),
        bass: Instrument::new(Wave::Triangle, 0.32)
            .shape(0.03, 0.5, 0.6, 0.5)
            .lowpass(500.0)
            .space(0.1)
            .low(40),
        arp: Instrument::pluck(1.0, 0.45, 0.18).lowpass(1_800.0).space(0.5).low(52),
        drums: 0.35,
    },
    fight: None,
    sections: &[Section {
        chords: "C B Em Em",
        lead: "B4 - A4 - | G4 - F#4 - | E4 - - - | - - - -",
        bass: "C2 - - - | B1 - - - | E2 - - - | - - - -",
        arp: "1 . 5 . | 1 . 5 . | 1 5 8 10 | . . . .",
        drums: "d . . . | . . . . | d . . . | . . . .",
        ..Section::REST
    }],
    forms: &["A"],
};
