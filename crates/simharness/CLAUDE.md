# simharness

The part of the headless harness that knows no game: meant to become a library of its own.
**No engine and no `emberbound` crate** may be a dependency. Check: `scripts/check.sh simharness` (seconds).

- `run.rs`: the `Game` port (step, snapshot, dump, events) and `play`, which checks a list of expectations tick by tick.
- `expect.rs`: `Expect` (`At`, `Event`, `NoEvent`) over a game's own `Conditions`.
- `outcomes.rs`: the kept one-line outcomes: read, compare, bless, write.
- `script.rs`: `TimedCommand` (a game's own commands), `take_tick`, `truncated`, the `Recorder` and `ReplayError`. A replay's file format is the game's.
- `runs.rs`: many runs in parallel (`play_all`), and what reports are made of: `grouped`, `percentile`, `versus`, Markdown tables, `Spread`. Which bots play and what a report says is the game's (`src/balance.rs`).
- `tests/`: tiny games played through the public API. If a change here needs Alazar's words, it belongs in `src/sim.rs`.

Alazar's side: `Conditions` and `Snapshot` in `crates/domain/src/scenario.rs`, `TimedCommand` in `command.rs`, the replay file in `replay.rs`; the `Game` in `src/sim.rs`.
