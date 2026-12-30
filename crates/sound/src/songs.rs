//! The game's music, written as note strings (see [`crate::music`]).

use crate::music::Song;

mod caldera;
mod dragon;
mod emberwood;
mod frostfang;
mod hearth;
mod marsh;
mod stingers;
mod sunscar;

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
}

/// The song for `id`.
pub fn song(id: TrackId) -> &'static Song {
    match id {
        TrackId::Hearth => &hearth::HEARTH,
        TrackId::Emberwood => &emberwood::EMBERWOOD,
        TrackId::Frostfang => &frostfang::FROSTFANG,
        TrackId::Sunscar => &sunscar::SUNSCAR,
        TrackId::Marsh => &marsh::MARSH,
        TrackId::Caldera => &caldera::CALDERA,
        TrackId::ElderDragon => &dragon::ELDER_DRAGON,
        TrackId::Victory => &stingers::VICTORY,
        TrackId::Defeat => &stingers::DEFEAT,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::sync::Arc;

    use super::*;
    use crate::music::{Channel, Cue, Part, Score, What, chords};
    use crate::player::Performance;

    const RATE: u32 = 22_050;

    fn score(id: TrackId) -> Arc<Score> {
        Arc::new(song(id).score(RATE).unwrap_or_else(|error| panic!("{id:?}: {error}")))
    }

    fn looping() -> impl Iterator<Item = TrackId> {
        TrackId::ALL.into_iter().filter(|id| song(*id).looping)
    }

    fn rms(samples: &[f32]) -> f32 {
        (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
    }

    /// Nobody hears the same stretch come round soon: the songs once looped
    /// after some twenty seconds.
    #[test]
    fn every_song_is_long_and_seldom_repeats_a_section_the_same_way() {
        for id in looping() {
            let score = score(id);
            for form in 0..score.forms.len() {
                let seconds = score.form_length(form) as f32 / RATE as f32;
                assert!(seconds > 90.0, "{id:?}'s form {form} lasts only {seconds} s");
            }
            let seconds = score.length() as f32 / RATE as f32;
            assert!(seconds > 270.0, "{id:?} comes round after only {seconds} s");
            // No section follows itself, not even from one form to the next.
            let turns: Vec<usize> = score.forms.iter().flatten().map(|turn| turn.section).collect();
            for at in 0..turns.len() {
                assert_ne!(turns[at], turns[(at + 1) % turns.len()], "{id:?} at turn {at}");
            }
            // The forms start differently, so two runs do.
            let starts: HashSet<usize> = score.forms.iter().map(|form| form[0].section).collect();
            assert!(starts.len() > 1 && score.forms.len() > 2, "{id:?}");
            let used: HashSet<usize> = turns.into_iter().collect();
            assert_eq!(used.len(), score.sections.len(), "{id:?} has a section it never plays");
        }
    }

    /// The notes each song may use: its scale, and the few colours it
    /// borrows on purpose.
    fn scale(id: TrackId) -> &'static [u8] {
        match id {
            TrackId::Hearth => &[5, 7, 9, 10, 0, 2, 4],
            // G major, with the dance's F.
            TrackId::Emberwood => &[7, 9, 11, 0, 2, 4, 6, 5],
            // D minor, its leading note C# and the G chord's B.
            TrackId::Frostfang => &[2, 4, 5, 7, 9, 10, 0, 1, 11],
            // E Hijaz, G natural on the way down.
            TrackId::Sunscar => &[4, 5, 8, 9, 11, 0, 2, 7],
            // F minor, its E and the lament's D.
            TrackId::Marsh => &[5, 7, 8, 10, 0, 1, 3, 4, 2],
            // C harmonic minor, with Bb and the mountain's Db.
            TrackId::Caldera => &[0, 2, 3, 5, 7, 8, 11, 10, 1],
            // E minor, with its D# and the shadow's F.
            TrackId::ElderDragon => &[4, 6, 7, 9, 11, 0, 2, 3, 5],
            TrackId::Victory => &[7, 9, 11, 0, 2, 4, 6],
            TrackId::Defeat => &[4, 6, 7, 9, 11, 0, 3],
        }
    }

    #[test]
    fn every_note_is_in_its_songs_scale_and_strong_ones_fit_the_chord() {
        for id in TrackId::ALL {
            let (score, song) = (score(id), song(id));
            let step = song.samples_per_step(RATE);
            let (mut strong, mut fitting) = (0, 0);
            for (index, (parts, _)) in score.sections.iter().enumerate() {
                let chords = chords(song.sections[index].chords, song.bar).unwrap();
                let letter = (b'A' + index as u8) as char;
                for cue in parts.iter().flat_map(|cues| &cues.0) {
                    let What::Note { midi, .. } = cue.what else { continue };
                    let at = cue.at / step;
                    assert!(
                        scale(id).contains(&(midi % 12)),
                        "{id:?} {letter} step {at}: {midi} is out of tune"
                    );
                    assert!((28..=93).contains(&midi), "{id:?} {letter} step {at}: {midi} is out of range");
                    if at % song.bar == 0 && matches!(cue.channel, Channel::Lead | Channel::Second) {
                        let above = (midi % 12 + 12 - chords[at].root) % 12;
                        strong += 1;
                        fitting += usize::from([0, if chords[at].minor { 3 } else { 4 }, 7].contains(&above));
                    }
                }
            }
            // The fall's own tune leans on its chords on purpose.
            assert!(
                fitting * 10 >= strong * 7 || !song.looping,
                "{id:?}: {fitting} of {strong} downbeats fit their chord"
            );
        }
    }

    /// The held notes of a section agree with each other: none sit a
    /// semitone apart for long.
    #[test]
    fn held_notes_do_not_grind_against_each_other() {
        for id in TrackId::ALL {
            let score = score(id);
            let step = song(id).samples_per_step(RATE);
            for (index, (parts, _)) in score.sections.iter().enumerate() {
                let held: Vec<&Cue> = parts[0].0.iter().filter(|cue| cue.samples >= 3 * step).collect();
                for (i, a) in held.iter().enumerate() {
                    for b in &held[i + 1..] {
                        let (What::Note { midi: x, .. }, What::Note { midi: y, .. }) = (a.what, b.what)
                        else {
                            continue;
                        };
                        let together =
                            (a.at + a.samples).min(b.at + b.samples).saturating_sub(a.at.max(b.at));
                        let apart = x.abs_diff(y) % 12;
                        assert!(
                            together < 3 * step || !matches!(apart, 1 | 11),
                            "{id:?} {}: {x} against {y} at step {}",
                            (b'A' + index as u8) as char,
                            b.at / step
                        );
                    }
                }
            }
        }
    }

    /// Both layers through a whole form: never cut off, as loud as each
    /// other's, and without a click where sections meet.
    #[test]
    fn songs_are_balanced_unclipped_and_seamless() {
        let mut loudness = Vec::new();
        for id in TrackId::ALL {
            let score = score(id);
            let length = score.form_length(0) + if song(id).looping { 10 * RATE as usize } else { 0 };
            let calm: Vec<f32> = Performance::new(score.clone(), Part::Calm, 0).take(length).collect();
            let peak = |samples: &[f32]| samples.iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
            assert!((0.15..0.8).contains(&peak(&calm)), "{id:?} peaks at {}", peak(&calm));
            // Where one turn ends and the next begins, the last seam being
            // from the first form to the second.
            let steps = |samples: &[f32]| samples.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
            let biggest = steps(&calm);
            let mut seam = 0;
            for turn in score.forms[0].iter().filter(|_| song(id).looping) {
                seam += score.sections[turn.section].1;
                let jump = (calm[seam] - calm[seam - 1]).abs();
                let turn = rms(&calm[seam - score.sections[turn.section].1..seam]) / rms(&calm);
                assert!(
                    (0.4..1.7).contains(&turn),
                    "{id:?}: the turn up to {seam} is {turn} of the song's loudness"
                );
                assert!(jump < biggest * 0.8, "{id:?} jumps {jump} at {seam}, {biggest} at most elsewhere");
            }
            if song(id).fight.is_some() {
                let fight: Vec<f32> = Performance::new(score, Part::Fight, 0).take(length).collect();
                let share = rms(&fight) / rms(&calm);
                assert!((0.3..1.0).contains(&share), "{id:?}'s fight layer is {share} of the calm one");
                let clipped = calm.iter().zip(&fight).filter(|(a, b)| (**a + **b).abs() >= 1.0).count();
                assert!(clipped * 20_000 < length, "{id:?} clips on {clipped} samples");
            }
            loudness.push((id, rms(&calm)));
        }
        let of = |wanted| loudness.iter().find(|(id, _)| *id == wanted).unwrap().1;
        for &(id, loud) in &loudness {
            assert!((0.05..0.13).contains(&loud), "{id:?} is {loud} loud");
        }
        assert!(of(TrackId::Hearth) < of(TrackId::ElderDragon), "the camp is the quieter");
    }

    /// Both layers count the same bars: started together, they stay so.
    #[test]
    fn the_layers_keep_together() {
        for id in looping().filter(|id| song(*id).fight.is_some()) {
            for (parts, length) in &score(id).sections {
                assert!(
                    parts.iter().all(|cues| !cues.0.is_empty()),
                    "{id:?} has a section one layer rests in"
                );
                assert!(parts.iter().flat_map(|cues| &cues.0).all(|cue| cue.at < *length), "{id:?}");
            }
        }
    }
}
