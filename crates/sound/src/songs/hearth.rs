//! The Hearth: 3/4 in eighths, six steps a bar, about three seconds long
//! (#449). The lullaby comes in phrases with bars of rest between them, over
//! single long bass notes and a few plucked chord tones, like someone
//! thinking on a kopuz by the fire.

use crate::music::{Band, Instrument, Section, Song};
use crate::synth::Wave;

pub(super) static HEARTH: Song = Song {
    bpm: 58.0,
    steps_per_beat: 2,
    bar: 6,
    arp_ticks: 1,
    swing: 0.0,
    echo_steps: 3.0,
    looping: true,
    band: Band {
        lead: Instrument::new(Wave::Triangle, 0.27)
            .shape(0.09, 0.8, 0.5, 0.9)
            .gate(0.95)
            .vibrato(0.005, 4.2)
            .breath(0.02)
            .lowpass(1_700.0)
            .space(0.55),
        second: Instrument::pluck(2.2, 0.42, 0.3).lowpass(2_600.0).space(0.5),
        bass: Instrument::new(Wave::Triangle, 0.3)
            .shape(0.3, 1.2, 0.55, 1.2)
            .lowpass(380.0)
            .space(0.1)
            .low(36),
        arp: Instrument::pluck(1.8, 0.48, 0.17).lowpass(1_900.0).space(0.6).low(53),
        drums: 0.0,
    },
    fight: None,
    sections: &[
        // A: the lullaby's opening.
        Section {
            chords: "F F Bb C Dm Bb F C",
            lead: "C5 - - - - - | A4 - - - - . | . . . . G4 A4 | G4 - - - - - \
                 | . . . . . . | D5 - - - C5 - | A4 - - - - - | . . . . . .",
            bass: "F2 - - - - - | - - - - - - | Bb2 - - - - - | C3 - - - - - \
                 | D2 - - - - - | Bb2 - - - - - | F2 - - - - - | C2 - - - - -",
            arp: "1 . 5 . . . | . . . . . .",
            ..Section::REST
        },
        // B: its answer.
        Section {
            chords: "F Bb F Dm Dm C F F",
            lead: ". . A4 - C5 - | D5 - - - - - | C5 - - - - . | . . F4 - G4 - \
                 | A4 - - - - - | G4 - - - - - | F4 - - - - - | . . . . . .",
            bass: "F2 - - - - - | Bb2 - - - - - | F2 - - - - - | D2 - - - - - \
                 | - - - - - - | C2 - - - - - | F2 - - - - - | - - - - - -",
            arp: "1 . . 5 . . | 8 . . . . . | . . 5 . . . | 1 . . . . .",
            ..Section::REST
        },
        // C: it climbs, and sighs down again.
        Section {
            chords: "Dm Am F F Bb C Gm C",
            lead: "F5 - - - - - | E5 - - - D5 - | A4 - - - - - | . . . . . . \
                 | D5 - - - - - | C5 - - - Bb4 - | G4 - - - - - | . . . . . .",
            bass: "D2 - - - - - | A2 - - - - - | F2 - - - - - | - - - - - - \
                 | Bb2 - - - - - | C3 - - - - - | G2 - - - - - | C2 - - - - -",
            arp: "1 . . . . . | . . 5 . 8 . | . . . . . . | 1 . 3 . 5 .",
            ..Section::REST
        },
        // D: hardly a tune at all: the fire's turn.
        Section {
            chords: "F Am Bb C F F Bb C",
            lead: ". . . . . . | . . . . . . | . . . . . . | . . . . . . \
                 | . . . . C5 - | A4 - - - - - | . . . . . . | . . . . G4 -",
            bass: "F2 - - - - - | A2 - - - - - | Bb2 - - - - - | C3 - - - - - \
                 | F2 - - - - - | - - - - - - | Bb2 - - - - - | C2 - - - - -",
            arp: "1 . 5 . 8 . | 10 . . . . . | 8 . 5 . . . | 3 . . . . .",
            ..Section::REST
        },
        // E: the lullaby again, turned round.
        Section {
            chords: "F Dm C Bb F Bb C C",
            lead: "A4 - - - - - | F4 - - - - . | . . G4 - A4 - | Bb4 - - - - - \
                 | A4 - - - G4 - | D4 - - - - - | E4 - - - - - | . . . . . .",
            bass: "F2 - - - - - | D2 - - - - - | C2 - - - - - | Bb2 - - - - - \
                 | F2 - - - - - | Bb2 - - - - - | C2 - - - - - | - - - - - -",
            arp: "1 . . . 5 . | . . . . . . | 8 . . 5 . . | . . . . . .",
            ..Section::REST
        },
        // F: a kopuz by itself, in the minor.
        Section {
            chords: "Dm Dm Gm Dm Bb F C C",
            second: "D4 - A4 - F4 - | E4 - D4 - - - | G4 - Bb4 - A4 G4 | A4 - - - - - \
                   | D5 - - C5 Bb4 - | A4 - C5 - - - | G4 - - - E4~ - | G4 - - - . .",
            bass: "D2 - - - - - | - - - - - - | G2 - - - - - | D2 - - - - - \
                 | Bb2 - - - - - | F2 - - - - - | C2 - - - - - | - - - - - -",
            ..Section::REST
        },
        // G: the warmest: the tune high over rocking strings.
        Section {
            chords: "Bb C F Dm Gm C F F",
            lead: "D5 - - - F5 - | E5 - - - C5 - | A4 - - - - - | . . . . D5 - \
                 | Bb4 - - - D5 - | C5 - Bb4 - G4 - | A4 - - - - - | . . . . . .",
            second: "1 . 5 . 10 . | . . 8 . 5 .",
            bass: "Bb2 - - - - - | C3 - - - - - | F2 - - - - - | D2 - - - - - \
                 | G2 - - - - - | C2 - - - - - | F2 - - - - - | - - - - - -",
            ..Section::REST
        },
        // H: the way home, the last word left to the strings.
        Section {
            chords: "F Bb Bb Dm C C F F",
            lead: ". . C5 - - - | D5 - - - - - | . . . . . . | A4 - - - C5 - \
                 | G4 - - - - - | . . . . . . | F4 - - - - - | . . . . . .",
            second: ". . . . . . | . . . . . . | F4 - G4 - Bb4 - | . . . . . . \
                   | . . . . . . | E4 - G4 - C5 - | . . . . . . | C5 - A4 - F4 -",
            bass: "F2 - - - - - | Bb2 - - - - - | - - - - - - | D2 - - - - - \
                 | C2 - - - - - | - - - - - - | F2 - - - - - | - - - - - .",
            arp: "1 . . . . . | . . . . . . | . . . . . . | 5 . . . . .",
            ..Section::REST
        },
    ],
    forms: &["A B C D E H F G", "A' D G B F C E H", "D F A G C' H B E"],
};
