//! Scripts of commands: how many ticks each takes, and recording a run as
//! one.

use std::collections::VecDeque;

/// How a command spends ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Timing<I> {
    /// One tick played with this input.
    Tick(I),
    /// The same input held for `ticks` ticks.
    Hold { input: I, ticks: u32 },
    /// No input for `ticks` ticks.
    Wait { ticks: u32 },
}

/// A game's command: either input for some ticks, or something carried out
/// between two of them.
pub trait TimedCommand: Sized {
    /// What the player asks for in one tick; its default is no input.
    type Input: Copy + PartialEq + Default;

    /// The ticks it takes; `None` if it is carried out between ticks.
    fn timing(&self) -> Option<Timing<Self::Input>>;

    /// The command that spends ticks as `timing` says: what
    /// [`timing`](Self::timing) reads back as the same.
    fn timed(timing: Timing<Self::Input>) -> Self;
}

/// How many ticks `command` takes.
pub fn tick_count<C: TimedCommand>(command: &C) -> u64 {
    match command.timing() {
        Some(Timing::Tick(_)) => 1,
        Some(Timing::Hold { ticks, .. } | Timing::Wait { ticks }) => u64::from(ticks),
        None => 0,
    }
}

/// Takes one tick's input off the front of `queue`: a `Tick`, or one tick of
/// a `Hold` or `Wait`, which stays with one less until it is used up. A
/// `Hold` or `Wait` of no ticks is dropped. `None` if the queue is empty or
/// a command between ticks comes first.
pub fn take_tick<C: TimedCommand>(queue: &mut VecDeque<C>) -> Option<C::Input> {
    loop {
        let (input, rest) = match queue.front()?.timing()? {
            Timing::Hold { ticks: 0, .. } | Timing::Wait { ticks: 0 } => {
                queue.pop_front();
                continue;
            }
            Timing::Tick(input) | Timing::Hold { input, ticks: 1 } => (input, None),
            Timing::Hold { input, ticks } => (input, Some(Timing::Hold { input, ticks: ticks - 1 })),
            Timing::Wait { ticks: 1 } => (C::Input::default(), None),
            Timing::Wait { ticks } => (C::Input::default(), Some(Timing::Wait { ticks: ticks - 1 })),
        };
        match rest {
            Some(rest) => queue[0] = C::timed(rest),
            None => _ = queue.pop_front(),
        }
        return Some(input);
    }
}

/// The first `ticks` ticks of `commands`, with what came between the last
/// one kept and the next left out, and how many ticks that is (fewer than
/// asked if `commands` is shorter).
pub fn truncated<C: TimedCommand + Clone>(commands: &[C], ticks: u64) -> (Vec<C>, u64) {
    let mut left = ticks;
    let mut kept = Vec::new();
    for command in commands {
        // The state right after the last tick kept: what came after it waits.
        if left == 0 {
            break;
        }
        let takes = tick_count(command);
        if takes <= left {
            kept.push(command.clone());
            left -= takes;
            continue;
        }
        // Longer than what is left, which therefore fits a `u32`.
        let cut = match command.timing() {
            Some(Timing::Hold { input, .. }) => Timing::Hold { input, ticks: left as u32 },
            _ => Timing::Wait { ticks: left as u32 },
        };
        kept.push(C::timed(cut));
        left = 0;
    }
    (kept, ticks - left)
}

/// Commands a [`Recorder`] keeps by default (about a megabyte).
pub const MAX_RECORDED: usize = 100_000;

/// Builds a replay's command list tick by tick, run-length encoding ticks
/// with the same input into a `Hold`.
///
/// It keeps at most its cap of commands ([`MAX_RECORDED`] by default). Once
/// full it is frozen: later ticks and commands are neither kept nor
/// counted, so [`Recorder::steps`] always equals the ticks its commands
/// play, and the recording is a correct (if short) start of the run.
#[derive(Debug, Clone, PartialEq)]
pub struct Recorder<C> {
    commands: Vec<C>,
    steps: u64,
    cap: usize,
}

impl<C: TimedCommand> Default for Recorder<C> {
    fn default() -> Self {
        Recorder::with_cap(MAX_RECORDED)
    }
}

impl<C: TimedCommand> Recorder<C> {
    /// A recorder that keeps at most `cap` commands.
    pub fn with_cap(cap: usize) -> Self {
        Recorder { commands: Vec::new(), steps: 0, cap }
    }

    /// A command carried out before the next tick.
    pub fn command(&mut self, command: C) {
        if !self.is_full() {
            self.commands.push(command);
        }
    }

    /// One tick played with `input`.
    pub fn step(&mut self, input: C::Input) {
        if self.is_full() {
            return;
        }
        self.steps += 1;
        let last = self.commands.last_mut();
        let longer = match last.as_ref().and_then(|last| last.timing()) {
            Some(Timing::Tick(held)) if held == input => Some(2),
            Some(Timing::Hold { input: held, ticks }) if held == input => ticks.checked_add(1),
            _ => None,
        };
        match (last, longer) {
            (Some(last), Some(ticks)) => *last = C::timed(Timing::Hold { input, ticks }),
            _ => self.commands.push(C::timed(Timing::Tick(input))),
        }
    }

    /// Ticks recorded so far (all of them until the recorder is full).
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Whether the recording hit its cap: it stops at [`Recorder::steps`]
    /// and the run went on without it.
    pub fn is_full(&self) -> bool {
        self.commands.len() >= self.cap
    }

    pub fn commands(&self) -> &[C] {
        &self.commands
    }
}

/// Why a replay could not be read.
#[derive(Debug, Clone, PartialEq)]
pub enum ReplayError {
    /// Not a replay at all.
    Malformed(String),
    /// Recorded by another version of the game, which may play out
    /// differently.
    WrongVersion { recorded: String, running: String },
}

impl ReplayError {
    /// Refuses a replay `recorded` by another version than the one `running`.
    pub fn check_version(recorded: &str, running: &str) -> Result<(), ReplayError> {
        if recorded == running {
            return Ok(());
        }
        Err(ReplayError::WrongVersion { recorded: recorded.to_owned(), running: running.to_owned() })
    }
}

impl std::fmt::Display for ReplayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReplayError::Malformed(error) => write!(f, "not a replay: {error}"),
            ReplayError::WrongVersion { recorded, running } => write!(
                f,
                "this replay was recorded with version {recorded}, but this is version {running}; \
                 replays only play back on the version that recorded them"
            ),
        }
    }
}

impl std::error::Error for ReplayError {}
