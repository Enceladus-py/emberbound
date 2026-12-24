//! The first-run tutorial: a short guided opening that teaches by playing.
//! The dragon friend hatches, then speaks up for one lesson at a time (move,
//! strike, the special move, the first kut), and each lesson is learned by
//! doing it, in any order. A lesson the player ignores is let go after a
//! while, and the whole opening never lasts longer than [`MAX_SECONDS`] of
//! fighting, so the tutorial never holds a run back.
//!
//! This is the bookkeeping alone, fed what the player did ([`Seen`]) and how
//! much run time passed; the UI shows the [`Prompt`]s and the profile keeps
//! whether the tutorial is done (`Profile::tutorial_done`). Nothing here
//! touches gameplay.

/// Seconds of moving that teach moving.
pub const MOVE_SECONDS: f32 = 1.2;
/// Monsters to slay to learn the strike.
pub const STRIKE_KILLS: u32 = 3;
/// Seconds of fighting a lesson's prompt stays up before it is let go.
pub const LESSON_PATIENCE: f32 = 25.0;
/// The first kut needs a level-up, which takes longer to come.
pub const BOON_PATIENCE: f32 = 45.0;
/// Seconds a "well done" stays up after a lesson is learned.
pub const CHEER_SECONDS: f32 = 1.4;
/// Seconds of fighting after which the tutorial ends, learned or not.
pub const MAX_SECONDS: f32 = 90.0;

/// One thing the tutorial teaches, in the order it asks for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lesson {
    Move,
    Strike,
    /// The hero's signature move (a dash for the Warrior).
    Special,
    /// Gathering embers to level up, and picking the first kut.
    Boon,
}

impl Lesson {
    pub const ALL: [Lesson; 4] = [Lesson::Move, Lesson::Strike, Lesson::Special, Lesson::Boon];

    /// The stable name analytics know it by.
    pub fn slug(self) -> &'static str {
        match self {
            Lesson::Move => "move",
            Lesson::Strike => "strike",
            Lesson::Special => "special",
            Lesson::Boon => "boon",
        }
    }

    fn index(self) -> usize {
        self as usize
    }

    fn patience(self) -> f32 {
        match self {
            Lesson::Boon => BOON_PATIENCE,
            _ => LESSON_PATIENCE,
        }
    }
}

/// What the player did, read from the run each frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Seen {
    /// The hero is being steered.
    pub moving: bool,
    /// Lesser monsters slain this run so far.
    pub kills: u32,
    /// The signature move was used since the last look.
    pub special: bool,
    /// A kut was picked since the last look.
    pub boon_picked: bool,
}

/// What the dragon friend says now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prompt {
    /// Asks for this lesson, in the fight.
    Lesson(Lesson),
    /// On the kut screen: pick one.
    Choose,
    /// A lesson was just learned.
    Cheer,
    /// The last lesson was just learned: off you go.
    Ready,
}

/// Something worth counting (analytics).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Progress {
    /// The lesson was learned (`true`) or let go (`false`), `at` seconds of
    /// fighting into the tutorial.
    Lesson { lesson: Lesson, learned: bool, at: f32 },
    /// Every lesson is behind the player and the last cheer is over.
    Finished { at: f32 },
}

/// How a tutorial ended, for analytics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TutorialOutcome {
    /// Played to the end.
    Completed,
    /// The player skipped it.
    Skipped,
    /// The run ended (or was left) before the tutorial did.
    Left,
}

impl TutorialOutcome {
    pub fn slug(self) -> &'static str {
        match self {
            TutorialOutcome::Completed => "completed",
            TutorialOutcome::Skipped => "skipped",
            TutorialOutcome::Left => "left",
        }
    }
}

/// A line the tutorial says, with the input device's wording where it
/// differs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TutorialLine {
    MoveKeys,
    MoveTouch,
    /// With left-handed controls ([`crate::lexicon::Key::for_hand`]).
    MoveTouchLeftHanded,
    /// `{0}`: how many to slay.
    StrikeKeys,
    /// `{0}`: how many to slay.
    StrikeTouch,
    /// `{0}`: how many to slay. With left-handed controls.
    StrikeTouchLeftHanded,
    /// `{0}`: the signature move's name.
    SpecialKeys,
    /// `{0}`: the signature move's name.
    SpecialTouch,
    Embers,
    ChooseKeys,
    ChooseTouch,
    Cheer,
    Ready,
}

impl TutorialLine {
    pub const ALL: [TutorialLine; 13] = [
        TutorialLine::MoveKeys,
        TutorialLine::MoveTouch,
        TutorialLine::MoveTouchLeftHanded,
        TutorialLine::StrikeKeys,
        TutorialLine::StrikeTouch,
        TutorialLine::StrikeTouchLeftHanded,
        TutorialLine::SpecialKeys,
        TutorialLine::SpecialTouch,
        TutorialLine::Embers,
        TutorialLine::ChooseKeys,
        TutorialLine::ChooseTouch,
        TutorialLine::Cheer,
        TutorialLine::Ready,
    ];
}

impl Prompt {
    /// The line for this prompt, for a keyboard (`touch` false) or touch
    /// player.
    pub fn line(self, touch: bool) -> TutorialLine {
        let pick = |keys, finger| if touch { finger } else { keys };
        match self {
            Prompt::Lesson(Lesson::Move) => pick(TutorialLine::MoveKeys, TutorialLine::MoveTouch),
            Prompt::Lesson(Lesson::Strike) => pick(TutorialLine::StrikeKeys, TutorialLine::StrikeTouch),
            Prompt::Lesson(Lesson::Special) => pick(TutorialLine::SpecialKeys, TutorialLine::SpecialTouch),
            Prompt::Lesson(Lesson::Boon) => TutorialLine::Embers,
            Prompt::Choose => pick(TutorialLine::ChooseKeys, TutorialLine::ChooseTouch),
            Prompt::Cheer => TutorialLine::Cheer,
            Prompt::Ready => TutorialLine::Ready,
        }
    }
}

/// Where a run's tutorial stands.
#[derive(Debug, Clone, PartialEq)]
pub struct Tutorial {
    /// Lessons behind the player (learned or let go), by [`Lesson::index`].
    behind: [bool; 4],
    /// Seconds spent moving.
    moved: f32,
    /// The run's kills when the tutorial started.
    kills_at_start: Option<u32>,
    /// Seconds the current lesson's prompt has been up.
    waited: f32,
    /// Seconds left of the cheer, and whether it is the last one.
    cheer: f32,
    ready: bool,
    /// Seconds of fighting since the tutorial began.
    elapsed: f32,
    finished: bool,
}

impl Default for Tutorial {
    fn default() -> Self {
        Tutorial::new()
    }
}

impl Tutorial {
    pub fn new() -> Tutorial {
        Tutorial {
            behind: [false; 4],
            moved: 0.0,
            kills_at_start: None,
            waited: 0.0,
            cheer: 0.0,
            ready: false,
            elapsed: 0.0,
            finished: false,
        }
    }

    /// The lesson being asked for: the first one not yet behind the player.
    pub fn current(&self) -> Option<Lesson> {
        Lesson::ALL.into_iter().find(|lesson| !self.behind[lesson.index()])
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Seconds of fighting since the tutorial began.
    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    /// How many lessons are behind the player.
    pub fn lessons_behind(&self) -> usize {
        self.behind.iter().filter(|behind| **behind).count()
    }

    /// What to show now; `choosing` while the kut screen is up.
    pub fn prompt(&self, choosing: bool) -> Option<Prompt> {
        if self.finished {
            return None;
        }
        if choosing {
            // The kut screen can come before the lessons ahead of it.
            return (!self.behind[Lesson::Boon.index()]).then_some(Prompt::Choose);
        }
        if self.cheer > 0.0 {
            return Some(if self.ready { Prompt::Ready } else { Prompt::Cheer });
        }
        self.current().map(Prompt::Lesson)
    }

    /// Moves the tutorial on by `dt` seconds of fighting (zero while the
    /// fight is frozen) and what the player did, and says what came of it.
    pub fn update(&mut self, dt: f32, seen: Seen) -> Vec<Progress> {
        let mut progress = Vec::new();
        if self.finished {
            return progress;
        }
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        self.elapsed += dt;
        let start = *self.kills_at_start.get_or_insert(seen.kills);
        if seen.moving {
            self.moved += dt;
        }
        let shown = (self.cheer <= 0.0).then(|| self.current()).flatten();

        let done = [
            self.moved >= MOVE_SECONDS,
            seen.kills.saturating_sub(start) >= STRIKE_KILLS,
            seen.special,
            seen.boon_picked,
        ];
        for lesson in Lesson::ALL {
            if done[lesson.index()] && !self.behind[lesson.index()] {
                self.behind[lesson.index()] = true;
                progress.push(Progress::Lesson { lesson, learned: true, at: self.elapsed });
                // Only the lesson being asked for earns a cheer; one learned
                // ahead of time just won't be asked for.
                if shown == Some(lesson) || lesson == Lesson::Boon {
                    self.cheer = CHEER_SECONDS;
                }
            }
        }

        if self.cheer > 0.0 && progress.is_empty() {
            self.cheer -= dt;
        } else if let Some(lesson) = self.current().filter(|_| self.cheer <= 0.0) {
            if shown == Some(lesson) {
                self.waited += dt;
            } else {
                self.waited = 0.0;
            }
            if self.waited >= lesson.patience() {
                self.behind[lesson.index()] = true;
                self.waited = 0.0;
                progress.push(Progress::Lesson { lesson, learned: false, at: self.elapsed });
            }
        }

        if self.elapsed >= MAX_SECONDS {
            for lesson in Lesson::ALL {
                if !self.behind[lesson.index()] {
                    self.behind[lesson.index()] = true;
                    progress.push(Progress::Lesson { lesson, learned: false, at: self.elapsed });
                }
            }
            self.cheer = 0.0;
        }
        if self.current().is_none() {
            if self.cheer > 0.0 {
                self.ready = true;
            } else {
                self.finished = true;
                progress.push(Progress::Finished { at: self.elapsed });
            }
        }
        progress
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    /// Plays `seconds` of frames, all seeing `seen` (a one-off press only
    /// in the first frame), and gathers the progress.
    fn play(tutorial: &mut Tutorial, seconds: f32, seen: Seen) -> Vec<Progress> {
        let mut progress = Vec::new();
        let frames = (seconds / FRAME).round() as usize;
        for frame in 0..frames {
            let seen = if frame == 0 { seen } else { Seen { special: false, boon_picked: false, ..seen } };
            progress.extend(tutorial.update(FRAME, seen));
        }
        progress
    }

    fn learned(progress: &[Progress]) -> Vec<Lesson> {
        progress
            .iter()
            .filter_map(|step| match step {
                Progress::Lesson { lesson, learned: true, .. } => Some(*lesson),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn each_lesson_is_learned_by_doing_it_with_a_cheer_between() {
        let mut tutorial = Tutorial::new();
        assert_eq!(tutorial.prompt(false), Some(Prompt::Lesson(Lesson::Move)));
        let moved = play(&mut tutorial, MOVE_SECONDS + 0.1, Seen { moving: true, ..Seen::default() });
        assert_eq!(learned(&moved), [Lesson::Move]);
        assert_eq!(tutorial.prompt(false), Some(Prompt::Cheer));
        play(&mut tutorial, CHEER_SECONDS, Seen::default());
        assert_eq!(tutorial.prompt(false), Some(Prompt::Lesson(Lesson::Strike)));

        let struck = play(&mut tutorial, 1.0, Seen { kills: STRIKE_KILLS, ..Seen::default() });
        assert_eq!(learned(&struck), [Lesson::Strike]);
        play(&mut tutorial, CHEER_SECONDS, Seen { kills: STRIKE_KILLS, ..Seen::default() });
        assert_eq!(tutorial.prompt(false), Some(Prompt::Lesson(Lesson::Special)));

        let special =
            play(&mut tutorial, 0.5, Seen { special: true, kills: STRIKE_KILLS, ..Seen::default() });
        assert_eq!(learned(&special), [Lesson::Special]);
        play(&mut tutorial, CHEER_SECONDS, Seen { kills: STRIKE_KILLS, ..Seen::default() });
        assert_eq!(tutorial.prompt(false), Some(Prompt::Lesson(Lesson::Boon)));
        assert_eq!(tutorial.prompt(true), Some(Prompt::Choose), "the kut screen asks for a pick");

        let picked = tutorial.update(0.0, Seen { boon_picked: true, kills: STRIKE_KILLS, ..Seen::default() });
        assert_eq!(learned(&picked), [Lesson::Boon]);
        assert_eq!(tutorial.prompt(true), None, "nothing more to say on the kut screen");
        assert_eq!(tutorial.prompt(false), Some(Prompt::Ready));
        let end = play(&mut tutorial, CHEER_SECONDS + 0.1, Seen::default());
        assert!(tutorial.is_finished());
        assert!(matches!(end.last(), Some(Progress::Finished { .. })), "{end:?}");
        assert_eq!(tutorial.prompt(false), None);
        assert!(tutorial.update(FRAME, Seen { moving: true, ..Seen::default() }).is_empty(), "done is done");
    }

    #[test]
    fn kills_count_from_when_the_tutorial_began() {
        let mut tutorial = Tutorial::new();
        tutorial.update(FRAME, Seen { kills: 10, ..Seen::default() });
        let progress = tutorial.update(FRAME, Seen { kills: 10 + STRIKE_KILLS - 1, ..Seen::default() });
        assert!(learned(&progress).is_empty());
        let progress = tutorial.update(FRAME, Seen { kills: 10 + STRIKE_KILLS, ..Seen::default() });
        assert_eq!(learned(&progress), [Lesson::Strike]);
    }

    #[test]
    fn a_lesson_learned_early_is_never_asked_for() {
        let mut tutorial = Tutorial::new();
        // A level-up while still learning to move: the kut screen asks.
        assert_eq!(tutorial.prompt(true), Some(Prompt::Choose));
        let progress = tutorial.update(0.0, Seen { boon_picked: true, special: true, ..Seen::default() });
        assert_eq!(learned(&progress), [Lesson::Special, Lesson::Boon]);
        play(&mut tutorial, CHEER_SECONDS + 0.1, Seen::default());
        assert_eq!(
            tutorial.prompt(false),
            Some(Prompt::Lesson(Lesson::Move)),
            "the first lesson still waits"
        );
        play(&mut tutorial, MOVE_SECONDS + 0.1, Seen { moving: true, ..Seen::default() });
        play(&mut tutorial, CHEER_SECONDS + 0.1, Seen::default());
        assert_eq!(tutorial.current(), Some(Lesson::Strike), "special and boon are behind the player");
    }

    #[test]
    fn an_ignored_lesson_is_let_go() {
        let mut tutorial = Tutorial::new();
        let progress = play(&mut tutorial, LESSON_PATIENCE + 0.5, Seen::default());
        assert_eq!(
            progress
                .first()
                .map(|step| matches!(step, Progress::Lesson { lesson: Lesson::Move, learned: false, .. })),
            Some(true),
            "{progress:?}"
        );
        assert_eq!(tutorial.current(), Some(Lesson::Strike));
        assert_eq!(
            tutorial.prompt(false),
            Some(Prompt::Lesson(Lesson::Strike)),
            "no cheer for a lesson let go"
        );
    }

    #[test]
    fn the_tutorial_never_outlasts_its_time_and_a_frozen_fight_does_not_count() {
        let mut tutorial = Tutorial::new();
        for _ in 0..10_000 {
            tutorial.update(0.0, Seen::default());
        }
        assert_eq!(tutorial.elapsed(), 0.0);
        assert_eq!(tutorial.current(), Some(Lesson::Move), "paused time asks nothing more");
        let progress = play(&mut tutorial, MAX_SECONDS + 1.0, Seen::default());
        assert!(tutorial.is_finished());
        assert!(tutorial.elapsed() <= MAX_SECONDS + 0.1);
        assert_eq!(tutorial.lessons_behind(), Lesson::ALL.len());
        assert!(learned(&progress).is_empty());
        assert!(matches!(progress.last(), Some(Progress::Finished { .. })));
    }

    #[test]
    fn a_broken_clock_moves_nothing() {
        let mut tutorial = Tutorial::new();
        tutorial.update(f32::NAN, Seen { moving: true, ..Seen::default() });
        tutorial.update(-5.0, Seen { moving: true, ..Seen::default() });
        assert_eq!(tutorial.elapsed(), 0.0);
        assert_eq!(tutorial.current(), Some(Lesson::Move));
    }

    #[test]
    fn prompts_speak_to_the_device() {
        assert_eq!(Prompt::Lesson(Lesson::Move).line(false), TutorialLine::MoveKeys);
        assert_eq!(Prompt::Lesson(Lesson::Move).line(true), TutorialLine::MoveTouch);
        assert_eq!(Prompt::Lesson(Lesson::Special).line(true), TutorialLine::SpecialTouch);
        assert_eq!(Prompt::Choose.line(false), TutorialLine::ChooseKeys);
        assert_eq!(Prompt::Cheer.line(true), Prompt::Cheer.line(false));
        let slugs: Vec<_> = Lesson::ALL.map(Lesson::slug).into();
        assert_eq!(slugs, ["move", "strike", "special", "boon"]);
    }
}
