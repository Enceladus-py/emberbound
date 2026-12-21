---
name: run-scenario
description: Run Emberbound's headless scenario tests (scenarios/*.ron) with the sim tool and summarise the result, or write, probe and check a new scenario across seeds. Use when asked to run, check, debug or add a scenario, to reproduce a gameplay bug headless, or to confirm a gameplay change didn't break the committed scenarios and replays.
---

# Run a scenario

Scenarios are fixed situations with expected results (see the Harness section of
`CLAUDE.md`). Run them with the release `sim` binary, read what failed, and report back
in a few lines.

## 1. Run

`scripts/sim.sh` builds the lean sim (gameplay only: no window, renderer, sound or system
libraries; `--profile sim`) and runs it. The first build takes a few minutes; after a
gameplay change it takes seconds, and a tuning change needs no build at all (`--data`).

```bash
scripts/sim.sh --check                       # every file in scenarios/
scripts/sim.sh --check scenarios/stress.ron  # one or more files or directories
scripts/sim.sh --check --data /tmp/data      # with edited copies of assets/data/*.ron
scripts/sim.sh --check --bless               # accept changed outcomes (see below)
```

It prints only what needs a look (`--verbose` lists every scenario): `FAIL <file>` for broken
expectations, and `CHANGED <file>: <before>\n  -> <now>` for each scenario whose end differs
from the one kept in `scenarios/outcomes.txt` (screen, hero health, level, kills, bosses
slain, monsters and bosses alive, objectives). Changed outcomes are the black-box diff of a
gameplay change: check each makes sense, then `--bless` and commit `outcomes.txt` with the
change (CI fails on outcomes that differ from the file). A failure prints one block per
broken expectation:

```text
at tick 600: At(Conditions { tick: 600, ..., dragons_slain_at_least: Some(9), ... })
  - dragons slain is 0, expected >= 9
  state: {"state":"InRun","phase":"Fighting","seed":1,"hero":{...},"monster_count":12,...}
```

- `at tick N` is when it was checked (the last tick for `Event`/`NoEvent` expectations).
- The `- ...` lines are what was wrong; they are the important part.
- `state:` is the full state dump at that tick, as JSON: `state` (the screen), `phase`,
  `seed`, `hero` (position, health, level, xp, boons), `monster_count`, `monsters` (by
  kind, with positions), `dragons` and `stats` (elapsed, kills, dragons slain, lure).
- A file that doesn't parse (or doesn't exist) is one line, `FAIL <file>: <error>`: fix
  the RON first.

The last line counts the scenarios, failures and changed outcomes. The exit code is 1 if any failed or changed.

`cargo test --workspace --all-features` runs the same scenarios
(`sim::tests::every_scenario_passes`) and the committed replays
(`every_committed_replay_reproduces_its_run`). Run it before saying a change is safe.

## 2. Summarise

Report:
- how many scenarios ran and how many failed;
- for each failure: the file, the tick, the expectation and the `- ...` problem lines, with
  only the state that explains them (for example "hero at 12/100 health, 41 slimes
  alive") instead of the whole dump;
- your read of the cause, if the dump makes it clear, and what you would check next.

Don't paste whole dumps unless asked.

## Digging into a failure

- **Watch the run unfold.** Play the scenario as a script with dumps along the way. Its
  seed, ticks and commands are used; its expectations and loadout are not. Ticks here
  count from the first frame, about 2 before the run starts, so a dump's tick is about 2
  ahead of the same moment in `--check`.
  ```bash
  scripts/sim.sh scenarios/first_minute.ron --dump every:300 | grep '"dump"'
  ```
  Each `{"tick":T,"event":...}` line is an analytics event (`run_end`, `boon_picked`, ...).
  The last lines give the state hash and the tick time.
- **Another seed:** add `--seed N`. **A shorter run:** add `--ticks N`.
- **Other tuning numbers without a rebuild:** copy `assets/data/` to a directory, edit it,
  and add `--data <dir>`.
- **A replay** (`scenarios/replays/*.ron` or a saved `replays/*.ron`):
  `scripts/sim.sh --replay <file> [--until STEP]`.

## Writing a new scenario

1. Write `scenarios/<name>.ron`, starting with a comment that says what it checks:
   ```ron
   (
       seed: 1,
       ticks: 1200,                       // 60 per second, counted from the start of the run
       // loadout: (Warrior, Cinder, Emberwood),   // optional
       commands: [
           Hold(intent: (movement: (1.0, 0.0), attack: true), ticks: 600),
           Heal,                          // keep the hero alive when testing something else
           ChooseBoon(index: 0), ChooseBoon(index: 0),   // picks wait at the end and answer level-ups
       ],
       expect: [
           At(tick: 600, hero_alive: true, kills_at_least: 2),
           NoEvent(name: "run_end"),
       ],
   )
   ```
   `CLAUDE.md` lists the conditions: `screen`, `phase`, `hero_alive`,
   `hero_health_at_least/at_most`, `level_at_least`, `kills_at_least/at_most`,
   `dragons_slain_at_least`, `monsters_at_least/at_most`, `only_monsters`, `dragons`,
   `Event(name, outcome, by_tick)` and `NoEvent(name)`.
2. **Probe before guessing numbers.** Add an impossible check such as
   `At(tick: 600, dragons: 99)` and run `--check`. The failure prints the real state at
   that tick. Pick thresholds with some margin, then remove the probe.
3. **Check seeds 1-10, not just one.** Run the file with each seed swapped in:
   ```bash
   seeds=$(mktemp -d) && for n in $(seq 1 10); do
     sed "s/^    seed: [0-9][0-9]*/    seed: $n/" scenarios/<name>.ron > "$seeds/<name>-$n.ron"
   done
   scripts/sim.sh --check "$seeds"; rm -r "$seeds"
   ```
   Loosen the expectations until all ten pass, then say "Checked to hold for seeds 1-10"
   in the file's comment.
4. Every gameplay bug fix adds a regression scenario that fails before the fix and passes
   after it.

## Related tools

- `scripts/sim.sh balance --data <edited> --baseline assets/data --runs 200`:
  bots play seeded runs to compare tuning data.
- `scripts/sim.sh --profile scenarios/stress.ron --per-set`: what each gameplay step
  costs, per `GameSet`.
