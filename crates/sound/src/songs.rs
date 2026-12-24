//! The game's music, written as note strings (see [`crate::music`]).

use crate::music::{Band, Instrument, Layer, Part, Song};
use crate::synth::Wave;

/// Every piece of music in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TrackId {
    /// The camp and the menus: a slow, sparse lullaby in F, over the fire.
    Hearth,
    /// Emberwood Vale: a folk tune in G, with a combat layer of driving
    /// bass and busier drums.
    Emberwood,
    /// Buzkar (Frostfang Tundra): slow and sparse in D minor, a bare
    /// tune over long bass notes, a glinting high arpeggio and ticks of
    /// ice; the combat layer is a pulsing bass and a loping beat.
    Frostfang,
    /// Kumsar (Sunscar Dunes): E Hijaz (Phrygian dominant) over a 3+3+2
    /// dum-tek; the combat layer brings darbuka rolls and an octave bass.
    Sunscar,
    /// Sazkara (Drowned Marsh): slow and murky in F minor, a muffled reed
    /// over a sinking lament bass and a heartbeat; the combat layer throbs.
    Marsh,
    /// Kulzar (Ashen Caldera), the last realm: heavy and urgent in C
    /// harmonic minor; the combat layer pounds the kick on every eighth.
    Caldera,
    /// An elder dragon's fight: faster and heavier, in E minor; the combat
    /// layer (a high arpeggio and four-on-the-floor) joins when it enrages.
    ElderDragon,
    /// Played once when a realm is cleared.
    Victory,
    /// Played once when the hero falls for good.
    Defeat,
}

impl TrackId {
    pub const ALL: [TrackId; 9] = [
        TrackId::Hearth,
        TrackId::Emberwood,
        TrackId::Frostfang,
        TrackId::Sunscar,
        TrackId::Marsh,
        TrackId::Caldera,
        TrackId::ElderDragon,
        TrackId::Victory,
        TrackId::Defeat,
    ];

    /// The rate this track is rendered at when the game's sounds are at
    /// `rate`. The Hearth's is half of it: it is long, and its low, soft
    /// voices have next to nothing above what half the rate can carry, so it
    /// takes half the memory and half the time.
    pub fn sample_rate(self, rate: u32) -> u32 {
        if self == TrackId::Hearth { rate / 2 } else { rate }
    }
}

/// The song for `id`.
pub fn song(id: TrackId) -> &'static Song {
    match id {
        TrackId::Hearth => &HEARTH,
        TrackId::Emberwood => &EMBERWOOD,
        TrackId::Frostfang => &FROSTFANG,
        TrackId::Sunscar => &SUNSCAR,
        TrackId::Marsh => &MARSH,
        TrackId::Caldera => &CALDERA,
        TrackId::ElderDragon => &ELDER_DRAGON,
        TrackId::Victory => &VICTORY,
        TrackId::Defeat => &DEFEAT,
    }
}

const SQUARE: Wave = Wave::Square { duty: 0.5 };
const PULSE: Wave = Wave::Square { duty: 0.25 };
const THIN: Wave = Wave::Square { duty: 0.125 };

// The Hearth: 3/4 in eighths, six steps a bar, about a second and a half a
// half bar. Forty-eight bars, close to two and a half minutes (#449): the
// lullaby comes in phrases with bars of rest between them, no two phrases
// the same, over single long bass notes and a few plucked chord tones.

static HEARTH: Song = Song {
    bpm: 58.0,
    steps_per_beat: 2,
    arp_ticks: 1,
    looping: true,
    calm: Layer {
        band: Band {
            lead: Instrument::new(Wave::Triangle, 0.27)
                .shape(0.09, 0.5, 0.55, 0.9)
                .gate(0.95)
                .vibrato(0.004, 4.0)
                .lowpass(1_500.0),
            bass: Instrument::new(Wave::Triangle, 0.3).shape(0.35, 0.8, 0.6, 1.2).lowpass(380.0),
            arp: Instrument::new(Wave::Sine, 0.18).shape(0.02, 0.45, 0.25, 0.9),
            drums: 0.0,
        },
        parts: &[
            Part {
                lead: "C5 - - - - - | A4 - - - - . | . . . . G4 A4 | G4 - - - - - \
                     | . . . . . . | D5 - - - C5 - | A4 - - - - - | . . . . . .",
                bass: "F2 - - - - - | - - - - - - | Bb2 - - - - - | C3 - - - - - \
                     | D2 - - - - - | Bb2 - - - - - | F2 - - - - - | C2 - - - - -",
                arp: "F3 - - . . . | . . . . . . | Bb2 - - - . . | . . . . . . \
                    | D3m - - - . . | . . . . . . | F3 - - . . . | . . C3 - - .",
                drums: "",
            },
            Part {
                lead: ". . A4 - C5 - | D5 - - - - - | C5 - - - - . | . . F4 - G4 - \
                     | A4 - - - - - | G4 - - - - - | F4 - - - - - | . . . . . .",
                bass: "F2 - - - - - | Bb2 - - - - - | F2 - - - - - | D2 - - - - - \
                     | - - - - - - | C2 - - - - - | F2 - - - - - | - - - - - -",
                arp: "F3 - - . . . | Bb2 - - . . . | . . . . . . | D3m - - . . . \
                    | . . . . . . | C3 - - - - . | . . . . . . | F3 - - - . .",
                drums: "",
            },
            Part {
                lead: "F5 - - - - - | E5 - - - D5 - | A4 - - - - - | . . . . . . \
                     | D5 - - - - - | C5 - - - Bb4 - | G4 - - - - - | . . . . . .",
                bass: "D2 - - - - - | A2 - - - - - | F2 - - - - - | - - - - - - \
                     | Bb2 - - - - - | C3 - - - - - | G2 - - - - - | C2 - - - - -",
                arp: "D3m - - . . . | . . . . . . | F3 - - - . . | . . . F3 - - \
                    | . . . . . . | C3 - - . . . | . . . . . . | C3 - - - - .",
                drums: "",
            },
            Part {
                lead: ". . . . . . | . . . . . . | . . . . . . | . . . . . . \
                     | . . . . C5 - | A4 - - - - - | . . . . . . | . . . . G4 -",
                bass: "F2 - - - - - | A2 - - - - - | Bb2 - - - - - | C3 - - - - - \
                     | F2 - - - - - | - - - - - - | Bb2 - - - - - | C2 - - - - -",
                arp: "F3 - - - - . | A2m - - - . . | Bb2 - - - - . | . . C3 - - . \
                    | F3 - - . . . | . . . . . . | Bb2 - - - - - | . . . . . .",
                drums: "",
            },
            Part {
                lead: "A4 - - - - - | F4 - - - - . | . . G4 - A4 - | Bb4 - - - - - \
                     | A4 - - - G4 - | D4 - - - - - | E4 - - - - - | . . . . . .",
                bass: "F2 - - - - - | D2 - - - - - | C2 - - - - - | Bb2 - - - - - \
                     | F2 - - - - - | Bb2 - - - - - | C2 - - - - - | - - - - - -",
                arp: "F3 - - . . . | . . . D3m - - | . . . . . . | Bb2 - - - . . \
                    | . . . . . . | Bb2 - - . . . | . . . . . . | C3 - - - . .",
                drums: "",
            },
            Part {
                lead: ". . C5 - - - | D5 - - - - - | . . . . . . | A4 - - - C5 - \
                     | G4 - - - - - | . . . . . . | F4 - - - - - | . . . . . .",
                bass: "F2 - - - - - | Bb2 - - - - - | - - - - - - | D2 - - - - - \
                     | C2 - - - - - | - - - - - - | F2 - - - - - | - - - - - .",
                arp: "F3 - - . . . | . . . . . . | Bb2 - - - . . | . . . . . . \
                    | C3 - - - . . | . . . . . . | F3 - - - - . | . . . . . .",
                drums: "",
            },
        ],
    },
    combat: None,
};

// Emberwood Vale: 4/4 in eighths, eight steps a bar.

const EMBERWOOD_DRUMS: &str = "k . h . s . h . | k . h . s . h . | k . h . s . h . | k . h . s . h . \
                             | k . h . s . h . | k . h . s . h . | k . h . s . h . | k . h . s . s s";
const EMBERWOOD_FIGHT_DRUMS: &str = "h h k h h h k h | h h k h h h k h | h h k h h h k h | h h k h h h k h \
                                   | h h k h h h k h | h h k h h h k h | h h k h h h k h | s s s s ks s ks s";

static EMBERWOOD: Song = Song {
    bpm: 126.0,
    steps_per_beat: 2,
    arp_ticks: 2,
    looping: true,
    calm: Layer {
        band: Band {
            lead: Instrument::new(PULSE, 0.17)
                .shape(0.005, 0.08, 0.7, 0.08)
                .vibrato(0.008, 6.0)
                .lowpass(3_500.0),
            bass: Instrument::new(Wave::Triangle, 0.38).shape(0.005, 0.1, 0.8, 0.05).gate(0.85),
            arp: Instrument::new(THIN, 0.06).shape(0.002, 0.04, 0.5, 0.02).lowpass(3_000.0),
            drums: 0.5,
        },
        parts: &[
            Part {
                lead: "G4 - B4 - D5 - B4 D5 | E5 - - D5 C5 - E5 - | D5 - B4 - G4 - B4 D5 | A4 - - - F#4 - A4 - \
                     | B4 - E5 - G5 - E5 - | G5 - E5 - C5 - E5 G5 | F#5 - E5 - D5 - C5 A4 | G4 - - - - - . .",
                bass: "G2 - - - D3 - - - | C3 - - - G2 - - - | G2 - - - D3 - - - | D3 - - - A2 - - - \
                     | E2 - - - B2 - - - | C3 - - - G2 - - - | D3 - - - A2 - - - | G2 - - - D3 - - -",
                arp: "G3 - - - - - - - | C3 - - - - - - - | G3 - - - - - - - | D3 - - - - - - - \
                    | E3m - - - - - - - | C3 - - - - - - - | D3 - - - - - - - | G3 - - - - - - -",
                drums: EMBERWOOD_DRUMS,
            },
            Part {
                lead: "E5 - - F#5 G5 - E5 - | F#5 - - E5 D5 - A4 - | B4 - D5 - F#5 - D5 - | E5 - - - B4 - - . \
                     | C5 - E5 - G5 - E5 C5 | D5 - B4 - G4 - B4 D5 | C5 - A4 - D5 - F#5 - | G5 - - - G4 - . .",
                bass: "C3 - - - G2 - - - | D3 - - - A2 - - - | B2 - - - F#2 - - - | E2 - - - B2 - - - \
                     | C3 - - - G2 - - - | G2 - - - D3 - - - | A2 - - - D3 - - - | G2 - - - D3 - - -",
                arp: "C3 - - - - - - - | D3 - - - - - - - | B2m - - - - - - - | E3m - - - - - - - \
                    | C3 - - - - - - - | G3 - - - - - - - | A2m - - - D3 - - - | G3 - - - - - - -",
                drums: EMBERWOOD_DRUMS,
            },
        ],
    },
    combat: Some(Layer {
        band: Band {
            lead: Instrument::new(PULSE, 0.0),
            bass: Instrument::new(SQUARE, 0.12).shape(0.003, 0.05, 0.6, 0.03).gate(0.6).lowpass(900.0),
            arp: Instrument::new(THIN, 0.0),
            drums: 0.55,
        },
        parts: &[
            Part {
                bass: "G2 G3 G2 G3 G2 G3 G2 G3 | C3 C4 C3 C4 C3 C4 C3 C4 \
                     | G2 G3 G2 G3 G2 G3 G2 G3 | D3 D4 D3 D4 D3 D4 D3 D4 \
                     | E2 E3 E2 E3 E2 E3 E2 E3 | C3 C4 C3 C4 C3 C4 C3 C4 \
                     | D3 D4 D3 D4 D3 D4 D3 D4 | G2 G3 G2 G3 G2 G3 G2 G3",
                drums: EMBERWOOD_FIGHT_DRUMS,
                ..Part::REST
            },
            Part {
                bass: "C3 C4 C3 C4 C3 C4 C3 C4 | D3 D4 D3 D4 D3 D4 D3 D4 \
                     | B2 B3 B2 B3 B2 B3 B2 B3 | E2 E3 E2 E3 E2 E3 E2 E3 \
                     | C3 C4 C3 C4 C3 C4 C3 C4 | G2 G3 G2 G3 G2 G3 G2 G3 \
                     | A2 A3 A2 A3 D3 D4 D3 D4 | G2 G3 G2 G3 G2 G3 G2 G3",
                drums: EMBERWOOD_FIGHT_DRUMS,
                ..Part::REST
            },
        ],
    }),
};

// Buzkar (Frostfang Tundra): 4/4 in eighths, eight steps a bar. Sparse:
// the tune rests often, the bass holds whole bars, the drums only tick.

const FROSTFANG_DRUMS: &str = "h . . . . . . . | . . . . h . . . | h . . . . . . . | . . . . h . h .";
const FROSTFANG_FIGHT_DRUMS: &str = "k . h k s . h . | k . h k s . h . | k . h k s . h . | k . h k s . s s";

static FROSTFANG: Song = Song {
    bpm: 88.0,
    steps_per_beat: 2,
    arp_ticks: 2,
    looping: true,
    calm: Layer {
        band: Band {
            lead: Instrument::new(Wave::Triangle, 0.34)
                .shape(0.01, 0.3, 0.45, 0.6)
                .gate(0.9)
                .vibrato(0.004, 4.5),
            bass: Instrument::new(Wave::Triangle, 0.3).shape(0.05, 0.4, 0.6, 0.4).lowpass(600.0),
            arp: Instrument::new(Wave::Sine, 0.07).shape(0.002, 0.08, 0.2, 0.15),
            drums: 0.35,
        },
        parts: &[
            Part {
                lead: "A4 - - - . . D5 - | F5 - - - - - . . | E5 - - - G4 - . . | A4 - - - - - - .",
                bass: "D3 - - - - - - - | Bb2 - - - - - - - | C3 - - - - - - - | A2 - - - - - - -",
                arp: "D4m - - - - - - - | Bb3 - - - - - - - | C4 - - - - - - - | A3m - - - - - - -",
                drums: FROSTFANG_DRUMS,
            },
            Part {
                lead: ". . D5 - E5 - F5 - | B4 - - - - - . . | D5 - - - C5 - Bb4 - | C#5 - - - - - . .",
                bass: "D3 - - - - - - - | G2 - - - - - - - | Bb2 - - - - - - - | A2 - - - - - - -",
                arp: "D4m - - - - - - - | G3 - - - - - - - | Bb3 - - - - - - - | A3 - - - - - - -",
                drums: FROSTFANG_DRUMS,
            },
        ],
    },
    combat: Some(Layer {
        band: Band {
            lead: Instrument::new(Wave::Triangle, 0.0),
            bass: Instrument::new(SQUARE, 0.12).shape(0.003, 0.05, 0.6, 0.03).gate(0.5).lowpass(800.0),
            arp: Instrument::new(Wave::Sine, 0.0),
            drums: 0.55,
        },
        parts: &[
            Part {
                bass: "D2 . D2 D3 . D2 D3 . | Bb1 . Bb1 Bb2 . Bb1 Bb2 . \
                     | C2 . C2 C3 . C2 C3 . | A1 . A1 A2 . A1 A2 .",
                drums: FROSTFANG_FIGHT_DRUMS,
                ..Part::REST
            },
            Part {
                bass: "D2 . D2 D3 . D2 D3 . | G1 . G1 G2 . G1 G2 . \
                     | Bb1 . Bb1 Bb2 . Bb1 Bb2 . | A1 . A1 A2 . A1 A2 .",
                drums: FROSTFANG_FIGHT_DRUMS,
                ..Part::REST
            },
        ],
    }),
};

// Kumsar (Sunscar Dunes): 4/4 in eighths grouped 3+3+2, eight steps a bar;
// E Hijaz (E F G# A B C D), its F to G# the step that sounds of the desert.

const SUNSCAR_DRUMS: &str = "k . . k . . s . | k . . k . . s . | k . . k . . s . | k . . k . . s s";
const SUNSCAR_FIGHT_DRUMS: &str = "k h h k h h s h | k h h k h h s h | k h h k h h s h | k h s k h s s s";

static SUNSCAR: Song = Song {
    bpm: 108.0,
    steps_per_beat: 2,
    arp_ticks: 2,
    looping: true,
    calm: Layer {
        band: Band {
            lead: Instrument::new(PULSE, 0.17)
                .shape(0.01, 0.08, 0.75, 0.1)
                .vibrato(0.014, 5.5)
                .lowpass(3_000.0),
            bass: Instrument::new(Wave::Triangle, 0.36).shape(0.005, 0.1, 0.8, 0.06).gate(0.8),
            arp: Instrument::new(THIN, 0.06).shape(0.002, 0.06, 0.25, 0.05).lowpass(2_500.0),
            drums: 0.5,
        },
        parts: &[
            Part {
                lead: "E4 F4 G#4 A4 B4 - A4 G#4 | A4 - G#4 F4 G#4 - - . \
                     | F4 G#4 A4 B4 C5 - B4 A4 | G#4 - F4 - E4 - - .",
                bass: "E2 - - E2 - - B1 - | F2 - - F2 - - C2 - | A1 - - A1 - - E2 - | E2 - - E2 - - B1 -",
                arp: "E3 - - - - - - - | F3 - - - - - - - | A2m - - - - - - - | E3 - - - - - - -",
                drums: SUNSCAR_DRUMS,
            },
            Part {
                lead: "B4 C5 D5 - C5 B4 A4 - | D5 - C5 B4 A4 - F4 - \
                     | A4 - G#4 F4 E4 - F4 G#4 | E4 - - - - - . .",
                bass: "A1 - - A1 - - E2 - | D2 - - D2 - - A1 - | F2 - - F2 - - C2 - | E2 - - E2 - - B1 -",
                arp: "A2m - - - - - - - | D3m - - - - - - - | F3 - - - - - - - | E3 - - - - - - -",
                drums: SUNSCAR_DRUMS,
            },
        ],
    },
    combat: Some(Layer {
        band: Band {
            lead: Instrument::new(PULSE, 0.0),
            bass: Instrument::new(SQUARE, 0.12).shape(0.003, 0.05, 0.6, 0.03).gate(0.6).lowpass(900.0),
            arp: Instrument::new(THIN, 0.0),
            drums: 0.5,
        },
        parts: &[
            Part {
                bass: "E2 . E3 E2 . E3 E2 E3 | F2 . F3 F2 . F3 F2 F3 \
                     | A1 . A2 A1 . A2 A1 A2 | E2 . E3 E2 . E3 E2 E3",
                drums: SUNSCAR_FIGHT_DRUMS,
                ..Part::REST
            },
            Part {
                bass: "A1 . A2 A1 . A2 A1 A2 | D2 . D3 D2 . D3 D2 D3 \
                     | F2 . F3 F2 . F3 F2 F3 | E2 . E3 E2 . E3 E2 E3",
                drums: SUNSCAR_FIGHT_DRUMS,
                ..Part::REST
            },
        ],
    }),
};

// Sazkara (Drowned Marsh): 4/4 in eighths, eight steps a bar, slow. The
// bass sinks a semitone a bar (F E Eb D Db C), the arpeggio drips one tone
// a step, and everything is muffled as if heard through water.

const MARSH_DRUMS: &str = "k . k . . . . . | k . k . . . . . | k . k . . . . . | k . k . . . h .";
const MARSH_FIGHT_DRUMS: &str = "k . k s . k h s | k . k s . k h s | k . k s . k h s | k . k s . s s s";

static MARSH: Song = Song {
    bpm: 72.0,
    steps_per_beat: 2,
    arp_ticks: 1,
    looping: true,
    calm: Layer {
        band: Band {
            lead: Instrument::new(Wave::Saw, 0.17)
                .shape(0.08, 0.3, 0.6, 0.5)
                .vibrato(0.01, 3.5)
                .lowpass(1_100.0),
            bass: Instrument::new(Wave::Triangle, 0.4).shape(0.03, 0.4, 0.7, 0.4).lowpass(350.0),
            arp: Instrument::new(Wave::Triangle, 0.12).shape(0.01, 0.15, 0.3, 0.2).lowpass(900.0),
            drums: 0.45,
        },
        parts: &[
            Part {
                lead: "C5 - - - Ab4 - - - | G4 - - - - - E4 - | F4 - - - Ab4 - C5 - | Bb4 - - - - - . .",
                bass: "F2 - - - - - - - | E2 - - - - - - - | Eb2 - - - - - - - | D2 - - - - - - -",
                arp: "F3m - - - - - - - | C3 - - - - - - - | F3m - - - - - - - | Bb2 - - - - - - -",
                drums: MARSH_DRUMS,
            },
            Part {
                lead: "Ab4 - - - F4 - Db5 - | C5 - - - Bb4 - G4 - | Ab4 - - - G4 - F4 - | E4 - - - - - . .",
                bass: "Db2 - - - - - - - | C2 - - - - - - - | F2 - - - - - - - | C2 - - - - - - -",
                arp: "Db3 - - - - - - - | C3 - - - - - - - | F3m - - - - - - - | C3 - - - - - - -",
                drums: MARSH_DRUMS,
            },
        ],
    },
    combat: Some(Layer {
        band: Band {
            lead: Instrument::new(Wave::Saw, 0.0),
            bass: Instrument::new(SQUARE, 0.13).shape(0.003, 0.05, 0.6, 0.04).gate(0.5).lowpass(500.0),
            arp: Instrument::new(Wave::Triangle, 0.0),
            drums: 0.55,
        },
        parts: &[
            Part {
                bass: "F2 . F2 F2 . F2 F2 . | E2 . E2 E2 . E2 E2 . \
                     | Eb2 . Eb2 Eb2 . Eb2 Eb2 . | D2 . D2 D2 . D2 D2 .",
                drums: MARSH_FIGHT_DRUMS,
                ..Part::REST
            },
            Part {
                bass: "Db2 . Db2 Db2 . Db2 Db2 . | C2 . C2 C2 . C2 C2 . \
                     | F2 . F2 F2 . F2 F2 . | C2 . C2 C2 . C2 C2 .",
                drums: MARSH_FIGHT_DRUMS,
                ..Part::REST
            },
        ],
    }),
};

// Kulzar (Ashen Caldera), the last realm: 4/4 in eighths, eight steps a
// bar, four bars a part; C harmonic minor, its B pulling hard back to C.

const CALDERA_DRUMS: &str = "k . s . k k s . | k . s . k k s . | k . s . k k s . | k k s . k s ks s";
const CALDERA_FIGHT_DRUMS: &str =
    "kh kh ks kh kh kh ks kh | kh kh ks kh kh kh ks kh | kh kh ks kh kh kh ks kh | ks ks ks ks ks ks ks ks";
const CALDERA_BASS_A: &str = "C2 C2 C3 C2 . C2 C3 C2 | Ab1 Ab1 Ab2 Ab1 . Ab1 Ab2 Ab1 \
                            | Bb1 Bb1 Bb2 Bb1 . Bb1 Bb2 Bb1 | G1 G1 G2 G1 . G1 G2 G1";
const CALDERA_BASS_B: &str = "F1 F1 F2 F1 . F1 F2 F1 | C2 C2 C3 C2 . C2 C3 C2 \
                            | Ab1 Ab1 Ab2 Ab1 . Ab1 Ab2 Ab1 | G1 G1 G2 G1 . G1 G2 G1";
const CALDERA_ARP_A: &str = "C3m - - - - - - - | Ab2 - - - - - - - | Bb2 - - - - - - - | G2 - - - - - - -";
const CALDERA_ARP_B: &str = "F2m - - - - - - - | C3m - - - - - - - | Ab2 - - - - - - - | G2 - - - - - - -";
const CALDERA_FIGHT_A: Part = Part {
    bass: "C2 C3 C2 C3 C2 C3 C2 C3 | Ab1 Ab2 Ab1 Ab2 Ab1 Ab2 Ab1 Ab2 \
         | Bb1 Bb2 Bb1 Bb2 Bb1 Bb2 Bb1 Bb2 | G1 G2 G1 G2 G1 G2 G1 G2",
    drums: CALDERA_FIGHT_DRUMS,
    ..Part::REST
};
const CALDERA_FIGHT_B: Part = Part {
    bass: "F1 F2 F1 F2 F1 F2 F1 F2 | C2 C3 C2 C3 C2 C3 C2 C3 \
         | Ab1 Ab2 Ab1 Ab2 Ab1 Ab2 Ab1 Ab2 | G1 G2 G1 G2 G1 G2 G1 G2",
    drums: CALDERA_FIGHT_DRUMS,
    ..Part::REST
};

static CALDERA: Song = Song {
    bpm: 152.0,
    steps_per_beat: 2,
    arp_ticks: 2,
    looping: true,
    calm: Layer {
        band: Band {
            lead: Instrument::new(SQUARE, 0.15)
                .shape(0.003, 0.08, 0.75, 0.05)
                .vibrato(0.008, 7.0)
                .lowpass(2_400.0),
            bass: Instrument::new(Wave::Saw, 0.14).shape(0.003, 0.05, 0.7, 0.03).gate(0.75).lowpass(600.0),
            arp: Instrument::new(PULSE, 0.05).shape(0.002, 0.04, 0.5, 0.02).lowpass(2_000.0),
            drums: 0.7,
        },
        parts: &[
            Part {
                lead: "C5 - - Eb5 D5 - C5 - | Eb5 - - - C5 - Ab4 - | D5 - - F5 Eb5 - D5 - | B4 - - - G4 - B4 D5",
                bass: CALDERA_BASS_A,
                arp: CALDERA_ARP_A,
                drums: CALDERA_DRUMS,
            },
            Part {
                lead: "Eb5 - - G5 F5 - Eb5 - | Ab5 - G5 - F5 - Eb5 - | F5 - D5 - Bb4 - D5 F5 | G5 - - - F5 - D5 B4",
                bass: CALDERA_BASS_A,
                arp: CALDERA_ARP_A,
                drums: CALDERA_DRUMS,
            },
            Part {
                lead: "F5 - Eb5 - C5 - Ab4 - | G4 - C5 - Eb5 - G5 - | Ab5 - - - G5 - Eb5 - | D5 - - - B4 - G4 -",
                bass: CALDERA_BASS_B,
                arp: CALDERA_ARP_B,
                drums: CALDERA_DRUMS,
            },
            Part {
                lead: "Ab5 - G5 - F5 - Eb5 - | G5 - - - Eb5 - C5 - | Eb5 - C5 - Ab4 - C5 - | D5 - - - B4 - - -",
                bass: CALDERA_BASS_B,
                arp: CALDERA_ARP_B,
                drums: CALDERA_DRUMS,
            },
        ],
    },
    combat: Some(Layer {
        band: Band {
            lead: Instrument::new(SQUARE, 0.0),
            bass: Instrument::new(SQUARE, 0.12).shape(0.003, 0.05, 0.6, 0.03).gate(0.6).lowpass(800.0),
            arp: Instrument::new(PULSE, 0.0),
            drums: 0.5,
        },
        parts: &[CALDERA_FIGHT_A, CALDERA_FIGHT_A, CALDERA_FIGHT_B, CALDERA_FIGHT_B],
    }),
};

// An elder dragon's fight: 4/4 in eighths, eight steps a bar, four bars a
// part.

const DRAGON_DRUMS: &str = "k h s h k k s h | k h s h k k s h | k h s h k k s h | k h s h k s s s";
const DRAGON_RAGE_DRUMS: &str =
    "kh h kh h kh h kh h | kh h kh h kh h kh h | kh h kh h kh h kh h | kh h kh h ks ks ks ks";
const DRAGON_BASS_A: &str = "E2 E3 E2 E3 E2 E3 E2 E3 | C2 C3 C2 C3 C2 C3 C2 C3 \
                           | D2 D3 D2 D3 D2 D3 D2 D3 | B1 B2 B1 B2 B1 B2 B1 B2";
const DRAGON_BASS_B: &str = "A1 A2 A1 A2 A1 A2 A1 A2 | E2 E3 E2 E3 E2 E3 E2 E3 \
                           | C2 C3 C2 C3 C2 C3 C2 C3 | B1 B2 B1 B2 B1 B2 B1 B2";
const DRAGON_ARP_A: &str = "E3m - - - - - - - | C3 - - - - - - - | D3 - - - - - - - | B2 - - - - - - -";
const DRAGON_ARP_B: &str = "A2m - - - - - - - | E3m - - - - - - - | C3 - - - - - - - | B2 - - - - - - -";
const DRAGON_RAGE_A: Part = Part {
    arp: "E4m - - - - - - - | C4 - - - - - - - | D4 - - - - - - - | B3 - - - - - - -",
    drums: DRAGON_RAGE_DRUMS,
    ..Part::REST
};
const DRAGON_RAGE_B: Part = Part {
    arp: "A3m - - - - - - - | E4m - - - - - - - | C4 - - - - - - - | B3 - - - - - - -",
    drums: DRAGON_RAGE_DRUMS,
    ..Part::REST
};

static ELDER_DRAGON: Song = Song {
    bpm: 160.0,
    steps_per_beat: 2,
    arp_ticks: 2,
    looping: true,
    calm: Layer {
        band: Band {
            lead: Instrument::new(Wave::Saw, 0.16)
                .shape(0.005, 0.1, 0.75, 0.06)
                .vibrato(0.01, 6.5)
                .lowpass(2_600.0),
            bass: Instrument::new(SQUARE, 0.14).shape(0.003, 0.05, 0.7, 0.03).gate(0.7).lowpass(700.0),
            arp: Instrument::new(PULSE, 0.06).shape(0.002, 0.04, 0.5, 0.02).lowpass(2_500.0),
            drums: 0.7,
        },
        parts: &[
            Part {
                lead: "E4 - G4 - B4 - E5 - | D5 - C5 - B4 - G4 - | A4 - D5 - F#5 - D5 - | D#5 - - - B4 - F#4 -",
                bass: DRAGON_BASS_A,
                arp: DRAGON_ARP_A,
                drums: DRAGON_DRUMS,
            },
            Part {
                lead: "E5 - - D5 E5 - G5 - | E5 - - D5 C5 - G4 - | F#5 - - E5 D5 - A4 - | B4 - - - - - . .",
                bass: DRAGON_BASS_A,
                arp: DRAGON_ARP_A,
                drums: DRAGON_DRUMS,
            },
            Part {
                lead: "A4 - C5 - E5 - A5 - | G5 - F#5 - E5 - B4 - | C5 - E5 - G5 - E5 - | F#5 - - - D#5 - - -",
                bass: DRAGON_BASS_B,
                arp: DRAGON_ARP_B,
                drums: DRAGON_DRUMS,
            },
            Part {
                lead: "A5 - - G5 E5 - C5 - | B4 - - - E5 - G5 - | G5 - F#5 - E5 - C5 - | D#5 - - - B4 - D#5 F#5",
                bass: DRAGON_BASS_B,
                arp: DRAGON_ARP_B,
                drums: DRAGON_DRUMS,
            },
        ],
    },
    combat: Some(Layer {
        band: Band {
            lead: Instrument::new(Wave::Saw, 0.0),
            bass: Instrument::new(SQUARE, 0.0),
            arp: Instrument::new(THIN, 0.07).shape(0.002, 0.03, 0.5, 0.02).lowpass(4_000.0),
            drums: 0.6,
        },
        parts: &[DRAGON_RAGE_A, DRAGON_RAGE_A, DRAGON_RAGE_B, DRAGON_RAGE_B],
    }),
};

// The stingers, played once.

static VICTORY: Song = Song {
    bpm: 150.0,
    steps_per_beat: 2,
    arp_ticks: 2,
    looping: false,
    calm: Layer {
        band: Band {
            lead: Instrument::new(SQUARE, 0.2)
                .shape(0.005, 0.1, 0.7, 0.5)
                .vibrato(0.01, 6.0)
                .lowpass(4_000.0),
            bass: Instrument::new(Wave::Triangle, 0.35).shape(0.005, 0.1, 0.8, 0.3),
            arp: Instrument::new(PULSE, 0.07).shape(0.002, 0.04, 0.5, 0.03).lowpass(3_000.0),
            drums: 0.6,
        },
        parts: &[Part {
            lead: "G4 B4 D5 G5 - - . . | E5 - F#5 - G5 - - - | - - - -",
            bass: "G2 - - - - - . . | C3 - - - D3 - - - | G2 - - -",
            arp: "G3 - - - - - - - | C3 - - - D3 - - - | G3 - - -",
            drums: "k . . . s . . . | k . . . s . s s | k . . .",
        }],
    },
    combat: None,
};

static DEFEAT: Song = Song {
    bpm: 84.0,
    steps_per_beat: 2,
    arp_ticks: 1,
    looping: false,
    calm: Layer {
        band: Band {
            lead: Instrument::new(Wave::Triangle, 0.35).shape(0.03, 0.2, 0.7, 0.6).vibrato(0.01, 5.0),
            bass: Instrument::new(Wave::Triangle, 0.3).shape(0.02, 0.3, 0.6, 0.5).lowpass(500.0),
            arp: Instrument::new(SQUARE, 0.09).shape(0.01, 0.2, 0.3, 0.3).lowpass(1_000.0),
            drums: 0.0,
        },
        parts: &[Part {
            lead: "B4 - A4 - G4 - F#4 - | E4 - - - - - - -",
            bass: "C2 - - - B1 - - - | E2 - - - - - - -",
            arp: "C3 - - - B2 - - - | E3m - - - - - - -",
            drums: "",
        }],
    },
    combat: None,
};

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    const RATE: u32 = 22_050;

    fn peak(samples: &[i16]) -> u16 {
        samples.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0)
    }

    #[test]
    fn every_song_parses_and_its_layers_agree() {
        for id in TrackId::ALL {
            let song = song(id);
            let steps = song.calm.steps().unwrap_or_else(|error| panic!("{id:?}: {error}"));
            if let Some(combat) = &song.combat {
                assert_eq!(combat.steps().unwrap(), steps, "{id:?}");
            }
        }
    }

    #[test]
    fn every_track_renders_to_its_length() {
        for id in TrackId::ALL {
            let song = song(id);
            let rendered = song.render(RATE).unwrap();
            let length = song.length(RATE).unwrap();
            if song.looping {
                assert_eq!(rendered.calm.len(), length, "{id:?}");
                assert_eq!(rendered.combat.as_ref().map(Vec::len).unwrap_or(length), length, "{id:?}");
            } else {
                // A stinger keeps the tail of its last notes, and no more.
                assert!(
                    rendered.calm.len() > length && rendered.calm.len() < length + RATE as usize,
                    "{id:?}"
                );
            }
            let seconds = rendered.calm.len() as f32 / RATE as f32;
            let expected = match (id, song.looping) {
                (TrackId::Hearth, _) => 120.0..180.0,
                (_, true) => 12.0..40.0,
                (_, false) => 2.0..8.0,
            };
            assert!(expected.contains(&seconds), "{id:?} lasts {seconds} s");
        }
    }

    /// A loop played over and over is what the song played straight through
    /// sounds like once it is under way: the end flows into the start.
    #[test]
    fn every_loop_is_seamless() {
        for id in TrackId::ALL {
            let song = song(id);
            if !song.looping {
                continue;
            }
            let length = song.length(RATE).unwrap();
            for layer in [Some(&song.calm), song.combat.as_ref()].into_iter().flatten() {
                let looped = song.render_layer(layer, RATE, 1, true).unwrap();
                let straight = song.render_layer(layer, RATE, 3, false).unwrap();
                let middle = &straight[length..2 * length];
                let worst = looped.iter().zip(middle).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
                assert!(worst < 1e-4, "{id:?}: the loop strays {worst} from steady playing");

                // And no jump across the seam bigger than the song makes
                // between any two samples.
                let pcm = crate::synth::to_pcm(looped);
                let biggest = pcm.windows(2).map(|w| (w[0] as i32 - w[1] as i32).abs()).max().unwrap();
                let seam = (pcm[pcm.len() - 1] as i32 - pcm[0] as i32).abs();
                assert!(seam <= biggest, "{id:?}: the seam jumps {seam}, the song at most {biggest}");
            }
        }
    }

    #[test]
    fn every_track_is_audible_and_leaves_headroom_for_its_combat_layer() {
        for id in TrackId::ALL {
            let rendered = song(id).render(RATE).unwrap();
            let calm = peak(&rendered.calm);
            assert!(calm > 4_000, "{id:?} is too quiet ({calm})");
            let Some(combat) = rendered.combat else { continue };
            assert!(peak(&combat) > 2_000, "{id:?}'s combat layer is too quiet");
            // Both layers at full, as the mixer adds them, rarely clip.
            let clipped = rendered
                .calm
                .iter()
                .zip(&combat)
                .filter(|(a, b)| (**a as i32 + **b as i32).abs() >= i16::MAX as i32)
                .count();
            assert!(clipped * 1_000 < combat.len(), "{id:?} clips on {clipped} samples");
        }
    }

    #[test]
    fn the_soundtrack_is_quick_to_render() {
        let start = Instant::now();
        let samples: usize = TrackId::ALL
            .iter()
            .map(|&id| {
                let rendered = song(id).render(id.sample_rate(RATE)).unwrap();
                rendered.calm.len() + rendered.combat.map_or(0, |combat| combat.len())
            })
            .sum();
        let elapsed = start.elapsed();
        let megabytes = samples as f32 * 2.0 / 1_048_576.0;
        println!("rendered {samples} samples ({megabytes:.2} MB of 16-bit audio) in {elapsed:?}");
        // Nine tracks, five of them with a combat layer, held as 16-bit mono
        // at the game's 22 050 Hz: about 14 MB. More would call for
        // streaming the loops in chunks instead.
        assert!(megabytes < 16.0, "the soundtrack takes {megabytes:.2} MB");
        // A loose bound for an unoptimised test build on a busy machine.
        assert!(elapsed.as_secs_f32() < 5.0, "took {elapsed:?}");
    }
}
