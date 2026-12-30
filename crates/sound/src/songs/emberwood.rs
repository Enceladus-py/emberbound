//! Emberwood Vale: a folk tune in G, 4/4 in eighths, eight steps a bar;
//! eight bars are some fifteen seconds. A whistle and a kopuz trade the
//! tune over a walking bass; the fight layer drives.

use crate::music::{Band, Fight, Instrument, Section, Song};
use crate::synth::Wave;

pub(super) static EMBERWOOD: Song = Song {
    bpm: 126.0,
    steps_per_beat: 2,
    bar: 8,
    arp_ticks: 2,
    swing: 0.08,
    echo_steps: 3.0,
    looping: true,
    band: Band {
        lead: Instrument::new(Wave::Square { duty: 0.25 }, 0.17)
            .shape(0.012, 0.25, 0.65, 0.1)
            .vibrato(0.008, 5.6)
            .detune(0.004)
            .lowpass(2_600.0)
            .space(0.35),
        second: Instrument::pluck(0.9, 0.3, 0.34).lowpass(4_200.0).space(0.35).low(55),
        bass: Instrument::new(Wave::Triangle, 0.38)
            .shape(0.008, 0.3, 0.6, 0.06)
            .gate(0.85)
            .space(0.05)
            .low(40),
        arp: Instrument::pluck(0.5, 0.4, 0.11).lowpass(3_000.0).space(0.3).low(55),
        drums: 0.5,
    },
    fight: Some(Band {
        lead: Instrument::new(Wave::Sine, 0.0),
        second: Instrument::new(Wave::Square { duty: 0.25 }, 0.05)
            .shape(0.004, 0.09, 0.3, 0.04)
            .gate(0.6)
            .lowpass(1_900.0)
            .low(55),
        bass: Instrument::new(Wave::Square { duty: 0.5 }, 0.13)
            .shape(0.004, 0.1, 0.5, 0.03)
            .gate(0.6)
            .lowpass(700.0)
            .space(0.03)
            .low(40),
        arp: Instrument::new(Wave::Sine, 0.0),
        drums: 0.55,
    }),
    sections: &[
        // A: the tune everyone knows the vale by.
        Section {
            chords: "G C G D Em C D G",
            lead: "G4 - B4 - D5 - B4 D5 | E5 - - D5 C5 - E5 - | D5 - B4 - G4 - B4 D5 | A4 - - - F#4 - A4 - \
                 | B4 - E5 - G5 - E5 - | G5 - E5 - C5 - E5 G5 | F#5 - E5 - D5 - C5 A4 | G4 - - - - - . .",
            bass: "1 - - - 5 - - -",
            arp: "1 . 5 . 8 . 5 . 10 . 8 . 5 . 3 .",
            drums: "k . h . s . h .",
            fill: "k . h . s . s s",
            fight: Fight {
                bass: "1 8 1 8 1 8 1 8",
                drums: "h h k h h h k h",
                fill: "s s . s ks . ks s",
                second: "",
            },
            ..Section::REST
        },
        // B: it lifts, and comes down by way of the minor.
        Section {
            chords: "C D Bm Em C G Am/D G",
            lead: "E5 - - F#5 G5 - E5 - | F#5 - - E5 D5 - A4 - | B4 - D5 - F#5 - D5 - | E5 - - - B4 - - . \
                 | C5 - E5 - G5 - E5 C5 | D5 - B4 - G4 - B4 D5 | C5 - A4 - D5 - F#5 - | G5 - - - G4 - . .",
            second: ". . 5 . 8 . 5 .",
            bass: "1 - - 1 5 - 8 -",
            drums: "k . h r s . h r | k . h k s . h r",
            fill: "k . s . k s s .",
            fight: Fight {
                bass: "1 . 1 8 . 1 8 .",
                drums: "k h h k s h k h",
                fill: "k s . s k s s s",
                second: "8 5 . 8 5 . 10 8",
            },
            ..Section::REST
        },
        // C: the bridge, dark and long-breathed, under picked strings.
        Section {
            chords: "Em D C G Am Em C D",
            lead: "E5 - - - B4 - - - | D5 - - E5 F#5 - D5 - | E5 - - - G4 - C5 - | D5 - - - - - . . \
                 | C5 - - B4 A4 - C5 - | B4 - - - G4 - E4 - | C5 - E5 - D5 - C5 - | F#4 - A4 - D5 - - -",
            second: "1 . 5 . 8 . 5 .",
            bass: "1 - - - - - 5 -",
            drums: "d . . r t . r .",
            fill: "d . d . t . t t",
            fight: Fight {
                bass: "1 1 . 1 1 . 8 .",
                drums: "k . h k s . h h",
                fill: "k . k s k s s s",
                second: "",
            },
            ..Section::REST
        },
        // D: the village dances: a kopuz over a drone and the davul.
        Section {
            chords: "G G F G G G C D",
            second: "G4 A4 B4 D5 B4 A4 G4 - | D4 G4 A4 B4 A4 G4 D4 - | F4 A4 C5 A4 F4 A4 C5 D5 | B4~ - G4 - D4 - - - \
                   | G4 A4 B4 D5 E5 D5 B4 - | D5 B4 A4 G4 A4 B4 D5 - | E5 D5 C5 B4 C5 - E5 - | D5 C5 A4 F#4 D4 - - -",
            bass: "1 - - 1 - - 5 -",
            drums: "d . t t d . t . | d . t t d t t .",
            fill: "d d t d d t t t",
            fight: Fight {
                bass: "1 . 8 1 . 8 1 8",
                drums: "k h h h k h s h",
                fill: "k s k s k s s s",
                second: "",
            },
            ..Section::REST
        },
        // E: the whistle calls, the kopuz answers.
        Section {
            chords: "Em C G D Em C D G",
            lead: "E5 - D5 E5 G5 - - - | . . . . . . . . | D5 - B4 D5 G5 - - - | . . . . . . . . \
                 | B4 - E5 - G5 - F#5 E5 | . . . . . . . . | F#5 - - G5 F#5 - D5 - | G5 - - - - - . .",
            second: ". . . . . . . . | E4 G4 C5 G4 E4 G4 C5 - | . . . . . . . . | D4 F#4 A4 F#4 D4 F#4 A4 - \
                   | . . . . . . . . | C5 B4 G4 E4 G4 - C5 - | A4 - D4 - F#4 - A4 - | B4 - D4 - G4 - - -",
            bass: "1 - 5 - 8 - 5 -",
            drums: "k r h r s r h r",
            fill: "k r s r s . s s",
            fight: Fight {
                bass: "1 8 1 8 5 8 5 8",
                drums: "k h s h k k s h",
                fill: "k h s s k s s s",
                second: "",
            },
            ..Section::REST
        },
        // F: four bars of the road, nobody singing.
        Section {
            chords: "G C/D Em D",
            second: ". . 5 . 8 . 5 .",
            bass: "1 - - 1 - 5 - -",
            arp: "1 . 5 . 8 . 10 . 12 . 10 . 8 . 5 .",
            drums: "d . r r t . r r",
            fill: "d . t . d t t t",
            fight: Fight {
                bass: "1 . . 1 . . 1 8",
                drums: "k . . k s . h h",
                fill: "k s s k s s s s",
                second: "",
            },
            ..Section::REST
        },
    ],
    forms: &["A B A' C D E- B F A* C' D B'", "F D A E B' C- A D* E B F", "A- B C E' F D B A' C F- E"],
};
