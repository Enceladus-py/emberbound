//! Scripts, recordings and replays of another tiny game: a counter that adds
//! its input each tick, and can be doubled between ticks.

use std::collections::VecDeque;

use simharness::{Recorder, ReplayError, TimedCommand, Timing, take_tick, tick_count, truncated};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Command {
    Add(i64),
    AddFor(i64, u32),
    Rest(u32),
    Double,
}
use Command::{Add, AddFor, Double, Rest};

impl TimedCommand for Command {
    type Input = i64;

    fn timing(&self) -> Option<Timing<i64>> {
        match *self {
            Add(input) => Some(Timing::Tick(input)),
            AddFor(input, ticks) => Some(Timing::Hold { input, ticks }),
            Rest(ticks) => Some(Timing::Wait { ticks }),
            Double => None,
        }
    }

    fn timed(timing: Timing<i64>) -> Self {
        match timing {
            Timing::Tick(input) => Add(input),
            Timing::Hold { input, ticks } => AddFor(input, ticks),
            Timing::Wait { ticks } => Rest(ticks),
        }
    }
}

/// Plays `script` to its end, recording it: the total, and the recording.
fn play(script: &[Command]) -> (i64, Recorder<Command>) {
    let mut queue: VecDeque<Command> = script.iter().copied().collect();
    let (mut total, mut recorder) = (0i64, Recorder::default());
    loop {
        if let Some(input) = take_tick(&mut queue) {
            total += input;
            recorder.step(input);
        } else if let Some(command) = queue.pop_front() {
            assert_eq!(command, Double);
            total *= 2;
            recorder.command(command);
        } else {
            return (total, recorder);
        }
    }
}

#[test]
fn a_recording_plays_back_to_the_same_end() {
    let script = [Add(1), Add(1), AddFor(1, 3), Double, AddFor(5, 0), Rest(2), Rest(0), Add(4)];
    let (total, recorder) = play(&script);
    assert_eq!((total, recorder.steps()), (14, 8));
    // The same input in a row is one hold, whatever commands gave it.
    assert_eq!(recorder.commands(), [AddFor(1, 5), Double, AddFor(0, 2), Add(4)]);
    assert_eq!(recorder.commands().iter().map(tick_count).sum::<u64>(), recorder.steps());
    assert_eq!(play(recorder.commands()), (total, recorder));
}

#[test]
fn a_hold_is_taken_a_tick_at_a_time() {
    let mut queue = VecDeque::from([AddFor(3, 2), Double, Rest(1)]);
    assert_eq!(take_tick(&mut queue), Some(3));
    assert_eq!(queue, [AddFor(3, 1), Double, Rest(1)]);
    assert_eq!(take_tick(&mut queue), Some(3));
    assert_eq!(take_tick(&mut queue), None, "a command between ticks comes first");
    queue.pop_front();
    assert_eq!(take_tick(&mut queue), Some(0));
    assert_eq!(take_tick(&mut queue), None, "used up");
}

#[test]
fn a_full_recorder_keeps_a_correct_start() {
    let mut recorder = Recorder::with_cap(2);
    for input in [1, 1, 2, 3, 2] {
        recorder.step(input);
    }
    recorder.command(Double);
    assert!(recorder.is_full());
    assert_eq!((recorder.commands(), recorder.steps()), (&[AddFor(1, 2), Add(2)][..], 3));
}

#[test]
fn a_hold_that_can_grow_no_longer_starts_another() {
    let mut recorder = Recorder::default();
    recorder.command(AddFor(1, u32::MAX));
    recorder.step(1);
    assert_eq!(recorder.commands(), [AddFor(1, u32::MAX), Add(1)]);
}

#[test]
fn a_script_can_be_cut_after_any_tick() {
    let script = [AddFor(1, 5), Double, Rest(3), Double, Add(2)];
    assert_eq!(truncated(&script, 5), (vec![AddFor(1, 5)], 5));
    assert_eq!(truncated(&script, 7), (vec![AddFor(1, 5), Double, Rest(2)], 7));
    assert_eq!(truncated(&script, 2), (vec![AddFor(1, 2)], 2));
    assert_eq!(truncated(&script, 99), (script.to_vec(), 9));
}

#[test]
fn another_version_is_refused() {
    assert_eq!(ReplayError::check_version("1.0", "1.0"), Ok(()));
    let error = ReplayError::check_version("1.0", "1.1").unwrap_err();
    assert!(error.to_string().contains("version 1.0, but this is version 1.1"));
}
