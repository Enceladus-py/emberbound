//! Kulzar (Ashen Caldera), the last realm: heavy and urgent, 4/4 in
//! eighths, eight steps a bar; C harmonic minor, its B pulling hard back to
//! C. Eight bars are some thirteen seconds.

use crate::music::{Band, Fight, Instrument, Section, Song};
use crate::synth::Wave;

pub(super) static CALDERA: Song = Song {
    bpm: 152.0,
    steps_per_beat: 2,
    bar: 8,
    arp_ticks: 2,
    swing: 0.0,
    echo_steps: 3.0,
    looping: true,
    band: Band {
        lead: Instrument::new(Wave::Square { duty: 0.5 }, 0.14)
            .shape(0.008, 0.25, 0.65, 0.07)
            .vibrato(0.009, 6.2)
            .detune(0.005)
            .lowpass(1_900.0)
            .space(0.35),
        second: Instrument::pluck(0.7, 0.2, 0.34).lowpass(3_600.0).space(0.3).low(48),
        bass: Instrument::new(Wave::Saw, 0.2)
            .shape(0.005, 0.12, 0.6, 0.04)
            .gate(0.75)
            .lowpass(480.0)
            .space(0.04)
            .low(36),
        arp: Instrument::pluck(0.35, 0.35, 0.11).lowpass(2_400.0).space(0.3).low(55),
        drums: 0.6,
    },
    fight: Some(Band {
        lead: Instrument::new(Wave::Sine, 0.0),
        second: Instrument::new(Wave::Saw, 0.07)
            .shape(0.004, 0.09, 0.3, 0.04)
            .gate(0.6)
            .lowpass(1_500.0)
            .low(48),
        bass: Instrument::new(Wave::Square { duty: 0.5 }, 0.13)
            .shape(0.004, 0.1, 0.5, 0.03)
            .gate(0.6)
            .lowpass(650.0)
            .space(0.03)
            .low(36),
        arp: Instrument::new(Wave::Sine, 0.0),
        drums: 0.5,
    }),
    sections: &[
        // A: the march up the slope.
        Section {
            chords: "Cm Ab Bb G Cm Ab Bb G",
            lead: "C5 - - Eb5 D5 - C5 - | Eb5 - - - C5 - Ab4 - | D5 - - F5 Eb5 - D5 - | B4 - - - G4 - B4 D5 \
                 | Eb5 - - G5 F5 - Eb5 - | Ab5 - G5 - F5 - Eb5 - | F5 - D5 - Bb4 - D5 F5 | G5 - - - F5 - D5 B4",
            bass: "1 1 8 1 . 1 8 1",
            arp: "1 . 5 . 8 . 5 .",
            drums: "k . s . k k s .",
            fill: "k k s . k s ks s",
            fight: Fight {
                bass: "1 8 1 8 1 8 1 8",
                drums: "kh h ks h kh h ks h",
                fill: "ks . ks . ks s ks s",
                second: "",
            },
            ..Section::REST
        },
        // B: it turns and climbs again.
        Section {
            chords: "Fm Cm Ab G Fm Cm Ab G",
            lead: "F5 - Eb5 - C5 - Ab4 - | G4 - C5 - Eb5 - G5 - | Ab5 - - - G5 - Eb5 - | D5 - - - B4 - G4 - \
                 | Ab5 - G5 - F5 - Eb5 - | G5 - - - Eb5 - C5 - | Eb5 - C5 - Ab4 - C5 - | D5 - - - B4 - - -",
            second: "1 . . 5 . . 8 .",
            bass: "1 . 1 8 . 1 5 .",
            drums: "k . s k . k s r",
            fill: "k s . k s . s s",
            fight: Fight {
                bass: "1 1 8 1 1 8 1 8",
                drums: "k h h k h h s h",
                fill: "k s k s k s s s",
                second: "",
            },
            ..Section::REST
        },
        // C: half as fast and twice as heavy, the mountain itself.
        Section {
            chords: "Cm Cm Fm Cm Db Db G G",
            lead: "C5 - - - - - G4 - | Eb5 - - - D5 - C5 - | F5 - - - - - Ab4 - | C5 - - - - - . . \
                 | Db5~ - - - - - F5 - | Ab5 - - - F5 - Db5 - | D5 - - - B4 - G4 - | B4 - D5 - F5 - - -",
            bass: "1 - - - - - 1 1",
            drums: "d . . . s . . d | d . . d s . . .",
            fill: "d . d . s . s s",
            fight: Fight {
                bass: "1 1 1 . 1 1 1 .",
                drums: "k . k h s . h k",
                fill: "k . k s s . s s",
                second: "",
            },
            ..Section::REST
        },
        // D: the riders: a kopuz at the gallop.
        Section {
            chords: "Cm Bb Ab G Cm Bb Ab G",
            second: "C4 C4 G4 C4 Eb4 D4 C4 - | Bb3 Bb3 F4 Bb3 D4 C4 Bb3 - | Ab3 C4 Eb4 Ab4 G4 Eb4 C4 - | G3 B3 D4 G4 F4 D4 B3 - \
                   | C5 C5 Eb5 C5 G4 Ab4 G4 - | D5 D5 F5 D5 Bb4 C5 Bb4 - | Eb5 C5 Ab4 C5 Eb5 D5 C5 - | B4 D5 G5 F5 D5 B4 G4 -",
            bass: "1 - 1 1 - 1 5 -",
            drums: "d . t d . t t . | d t t d . t t .",
            fill: "d t d t d t t t",
            fight: Fight {
                bass: "1 . 1 1 . 1 1 8",
                drums: "k . k k s . k k",
                fill: "k k s k k s s s",
                second: "",
            },
            ..Section::REST
        },
        // E: ash falling; the fire holds its breath.
        Section {
            chords: "Fm Cm G Cm Fm Cm Ab G",
            lead: "Ab4 - - - C5 - - - | G4 - - - - - Eb5 - | D5 - - - F5 - - - | Eb5 - - - - - . . \
                 | F5 - - - C5 - Ab4 - | Eb5 - - - C5 - G4 - | C5 - - - Eb5 - Ab5 - | G5 - - - - - . .",
            bass: "1 - - - - - - -",
            arp: "1 . 3 . 5 . 8 . 10 . 8 . 5 . 3 .",
            drums: "d . . . . . . . | . . . . r . r .",
            fill: "d . d . d d t t",
            fight: Fight {
                bass: "1 . 8 . 1 . 8 5",
                drums: "k h . h s h k h",
                fill: "k h s h s s s s",
                second: "",
            },
            ..Section::REST
        },
        // F: four bars of hammer and anvil.
        Section {
            chords: "Cm Ab Fm G",
            second: "1 . 1 5 . 1 8 .",
            bass: "1 1 . 1 1 . 8 .",
            drums: "k t . k s t . t",
            fill: "k t s k t s s s",
            fight: Fight {
                bass: "1 1 1 8 1 1 1 8",
                drums: "kh h h kh s h kh h",
                fill: "ks s . ks s . ks s",
                second: "8 . 5 8 . 5 10 .",
            },
            ..Section::REST
        },
    ],
    forms: &["A B C D A' E F B D A*", "F D A C B' E- A D* B", "C A F B E D B' A C- D"],
};
