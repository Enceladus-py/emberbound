# CLAUDE.md

Guidance for agents (and humans) working on **Alaz: Dragon Bond**, a pixel-art
dragon action RPG in Rust + Bevy 0.20 that ships to the web as WebAssembly.
The repository and crates keep the original `emberbound` name. Player-facing
docs live in [README.md](README.md).

## Layout and dependency rules

The app (`src/`, a library plus the `emberbound` binary) wires the crates together; the crates live in `crates/`.

| Crate | Role | May depend on |
|---|---|---|
| `domain` | Pure game rules: combat, boons, economy, Forge, progression, bestiary, encounter director, world gen, profile, records, analytics events, lexicon (EN/TR text), commands | `serde`, `ron`; **no engine** |
| `pixelart` | Every sprite and the pixel font, drawn in code | nothing |
| `sound` | Every sound effect, synthesised in code | nothing |
| `core` | Shared kernel: states, `GameSet`s, components, messages, resources | `domain`, `pixelart`, Bevy |
| `world` | Camera, tile map, hero entity and movement, y-sort | `core`, `domain`, Bevy |
| `combat` | Sword, projectiles, damage, loot, companion | `core`, `domain`, Bevy |
| `monsters` | Run director, spawning, monster and dragon AI | `core`, `domain`, Bevy |
| `ui` | HUD, menus, end screens, effects | `core`, `domain`, `pixelart`, Bevy |
| `audio` | Plays the synthesised sounds | `core`, `domain`, `sound`, Bevy |

Rules:
- `domain`, `pixelart` and `sound` stay **engine-free**. They must build and test without Bevy, and they hold the logic worth unit-testing.
- Gameplay crates (`world`, `combat`, `monsters`, `ui`, `audio`) **never depend on each other**. They cooperate only through what `core` defines. The "who owns what" table in `crates/core/src/lib.rs` says which crate owns which concern.
- The binary (`src/`) owns input devices, the command handler, the profile store, run setup, XP and levels, applying boons, and state transitions.
- The app comes in two plugin groups (`src/lib.rs`): `GameplayPlugins` (core, session, commands, and the gameplay plugins `WorldPlugin`, `CombatPlugin`, `MonstersPlugin`) and `PresentationPlugins` (input, profile store, language, diagnostics, haptics, `WorldViewPlugin`, `CombatViewPlugin`, UI, sound, cheats). Gameplay must run without a window, renderer, assets, audio or devices: what it needs from them goes behind a message or a resource with a headless default (the `SpriteLibrary` keeps frames but uploads nothing without `Assets<Image>`).
- Gameplay systems belong in a `GameSet` (`Input → Ai → Movement → Combat → Resolve → Cleanup`, in `FixedUpdate`, which runs only while `RunPhase::Fighting`). Put them in their owner's share, e.g. `.in_set(GameSet::Ai.of(Owner::Combat))`, and chain systems of one crate that touch the same data: `no_two_gameplay_systems_race_for_the_same_data` (in `src/checks.rs`) fails on any unordered pair. They read `PlayerIntent`, never devices.
- Gameplay randomness comes from `GameRng`. Cosmetic randomness (particles, damage numbers) comes from `FxRng`, so effects never change a run.
- All player-facing text goes through the lexicon (`crates/domain/src/lexicon`), in both English and Turkish. New names follow [docs/naming.md](docs/naming.md).
- Every hero look (a `HeroIdle…` cycle in `crates/pixelart/src/sheets/hero.rs`) comes with its strike pose (`HeroStrike…`, mapped by `core::hero_strike`), and its signature visuals: an after-image tint (`afterimage_tint` in `world/src/hero.rs`), a tumble for a Volley Roll look (`HeroTumble…`, `core::hero_tumble`), and so on for new signatures. A new hero or weapon look adds them in the same PR; `every_weapon_strikes_in_its_own_look` and `every_hero_look_has_its_own_strike_pose` fail without them. Animation is presentation only (`Update`, driven by messages such as `GameCue`), never part of the gameplay step.
- There are no asset files. Sprites, fonts and sounds are all generated in code. Tuning numbers are data in `assets/data/*.ron`, embedded in every build (see Harness).

## Checks (what CI runs)

`.github/workflows/ci.yml`, job **"Format, lint and test"**, on the latest stable Rust:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

- Formatting follows `rustfmt.toml` (`max_width = 110`).
- A native build needs `pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`. The first build takes several minutes.
- If your local `rustc` is older than a dependency's `rust-version`, add `--ignore-rust-version`. CI's newer clippy may flag lints your local one doesn't.
- Quick engine-free loop: `cargo test -p emberbound_domain -p emberbound_pixelart -p emberbound_sound`.
- `deploy.yml` also gates every PR: "Domain tests" (the engine-free crates) and "Build WebAssembly" (`trunk build --release` for `wasm32-unknown-unknown`), so a change that breaks the wasm build fails a check. Only merges to `main` deploy to GitHub Pages.

## Branches, commits and PRs

- Branch from an up-to-date `main` as `agent/<issue>-<short-slug>`.
- Commit messages follow Conventional Commits with a scope, e.g. `feat(harness): …`, `fix(encounter): …`. Add `(part of #N)` when the commit is a slice of a larger issue.
- The PR body says `Closes #N`, or `Part of #N` with what is left. It summarises the change and includes test evidence: the three commands above and the test count.
- PRs are squash-merged after an independent review and a green CI. Never force-push `main`.
- Issue labels: `agent-ready` (can be picked up), priorities `P0`–`P3`, `epic`, `blocked` and `needs-human`.

## Debugging and play-testing

- `--features cheats` adds debug keys: `G` embers, `H` smite monsters, `N` smite the dragon, `T` heal, `B` next boon, `X` stress scenario. Each key only queues a debug `Command` (see below). It is never enabled in releases.
- `?debug` on the web (`EMBERBOUND_DEBUG=1` natively) shows the GPU/backend, the run seed and a frame-time report. Pair it with `X` to stress-test.
- `?seed=N` (`EMBERBOUND_SEED=N`) fixes the run seed. The seed is also shown on the end screens.
- `?lang=tr` (`EMBERBOUND_LANG=tr`) plays in Turkish.

## Harness

The game harness lets an agent or a test drive the game without a keyboard. It landed in pieces (#89–#98).

- **Commands** (#91): every input and debug action is an `emberbound_domain::command::Command`, written as RON with `command::to_ron`/`from_ron`:

  ```ron
  [
      StartRun(seed: Some(42)),
      Hold(intent: (movement: (1.0, 0.0), attack: true), ticks: 120),
      GrantBoon(boon: Fervor),
      SpawnHorde(count: 50),
  ]
  ```

  - Debug commands: `GrantEmbers(amount)`, `SmiteMonsters`, `SmiteDragon`, `Heal`, `SetHealth(value)`, `Hurt(amount)` (a blow on the hero through `DamageRequest`, so armour, mercy frames and the defensive boons apply), `GrantBoon(boon)`, `SpawnHorde(count)` and `Teleport(pos)`. They are recorded in replays.
  - Push commands onto the `CommandQueue` resource. `src/commands.rs` carries them out and is the only writer of `PlayerIntent`.
  - Each gameplay step (before `GameSet::Input`) carries out debug commands and `SetLoadout` up to the first tick command: `Intent` takes one step, `Hold`/`Wait` one step per tick. A step with no tick command queued uses the devices' live intent (`CommandQueue::set_live`, set every frame by `src/input`). `Pause` freezes the step.
  - While gameplay is frozen, the first waiting command that can act on the screen is carried out, one per frame: `Resume` (paused), `ChooseBoon` (choosing), `StartRun`/`SetLoadout` (outside a run). So `Hold(..), ChooseBoon(index: 0)` picks whenever the level-up comes, and the rest of the `Hold` resumes after.
  - Menus read `MenuInput` (confirm, back, navigate, taps). Pause, resume and boon picks from any device are sent as commands. A new run clears the live intent but keeps the queue.
- **Headless** (#90): `emberbound::headless_app(seed)` runs the gameplay alone (`MinimalPlugins`, `StatesPlugin`, `GameplayPlugins`), one gameplay step per `update`, with a run already started through `StartRun`; `headless_gameplay()` is the same without the run. Drive it through the `CommandQueue`. `ten_minutes_of_play_need_no_window_renderer_or_audio` (`src/checks.rs`) plays ten minutes of game time on it, so a gameplay plugin that comes to need a presentation resource fails CI.
- **Determinism** (#89): `the_same_seed_and_inputs_play_out_the_same_at_any_frame_rate` (`src/checks.rs`) plays a scripted minute headless at 1, 2 and 0.7 steps per frame and compares the end state. Gameplay must never read the app's clock (`Time::elapsed`, which also counts menu time); use the run's clock, `RunStats::elapsed`.
- **`sim`** (#92): `cargo run --release --bin sim -- <script.ron | -> [--seed N] [--ticks N] [--dump every:N] [--data DIR]` plays a RON command list on the headless app (single-threaded, about 55,000 ticks/s in release on an M1) and prints JSON lines to stdout:
  - `{"tick":T,"event":"run_end",...}`: every analytics `GameEvent`.
  - `{"tick":T,"dump":{...}}`: `state` (the screen), `phase`, `seed`, `hero` (position, health, level, xp, boons), `monster_count`, `monsters` by kind with positions, `dragons`, `objectives` (each with its kind, target, progress and goal), and `stats` (run stats). One every N ticks and one at the end.
  - `{"hash":"...","ticks":...,"ticks_per_second":...}`: the final state hash (floats by their bits) and the speed.
  - A tick is one gameplay step (1/60 s of game time), frozen or not. Without `--ticks` it stops when the queue is empty or the run is over. The library side is `emberbound::sim` (`run`, `dump`, `state_hash`). Example script: `scripts/ten_minutes.ron`.
- **Scenarios** (#94): `scenarios/*.ron` are fixed situations with expected results, run by `cargo test` (`sim::tests::every_scenario_passes`) and by `cargo run --release --bin sim -- --check [scenarios/ | file.ron ...]`. A failure prints the tick, the expectation and the state dump at that tick.
  - To add one, write `scenarios/<name>.ron`: `(seed, ticks, loadout: (Warrior, Cinder, Emberwood) /* optional */, weapon: Spear /* optional, else the hero's starting weapon */, commands: [...], expect: [...])`. Ticks count from the start of the run, at 60 per second.
  - Expectations (`emberbound_domain::scenario`): `At(tick: N, <conditions>)` with any of `screen`, `phase`, `hero_alive`, `hero_health_at_least/at_most`, `level_at_least`, `kills_at_least/at_most`, `dragons_slain_at_least`, `monsters_at_least/at_most`, `only_monsters: ["Slime"]`, `dragons`, `objectives_done_at_least/at_most`. Also `Event(name: "run_end", outcome: "victory", by_tick: N)` and `NoEvent(name: "run_end")`.
  - `scenarios/phoenix_feather.ron`, `no_feather.ron` and `scalemail.ron` show how to test the defensive boons with `Hurt` (space blows past the mercy window: 0.85 s after a hit, 2 s after a rebirth).
  - Queue `ChooseBoon` picks at the end of `commands`: they wait there and answer offers whenever level-ups come. Keep the hero alive with explicit `Heal`s when the scenario tests something else.
  - Find good numbers by probing first: an impossible check such as `At(tick: 600, dragons: 99)` prints the state at that tick. Then check the expectations hold for seeds 1-10, not just one.
  - Every gameplay bug fix from now on adds a regression scenario.
- **Replays** (#93): the command handler records every run (`RunRecording`: seed, loadout, each step's intent run-length encoded into `Hold`s, and the debug commands and boon picks in between). In debug mode a native run is saved to `replays/<time>-seed<N>.ron` when it ends, and `F8` or `R` saves the run so far (a download on the web; macOS needs `fn`+`F8`). Each file stores the game version and the live state hash.
  - `cargo run --release --bin sim -- --replay <file> [--until STEP]` plays one back and checks that hash (or dumps the state after STEP). Replays from another `GAME_VERSION` are refused with a message.
  - Runs worth keeping go in `scenarios/replays/`; `every_committed_replay_reproduces_its_run` plays them in CI. When a gameplay change alters how a committed replay ends, play it with `sim --replay`, check the new end state makes sense, and update its `hash`.
- **Tuning data** (#95): the bestiary (every monster's and dragon's stats, and how monsters scale with difficulty) is `assets/data/bestiary.ron`, read into `emberbound_domain::bestiary::Bestiary`; the director's pacing (difficulty curve, monster cap, spawn interval and packs) is `assets/data/director.ron`, read into `emberbound_domain::encounter::Pacing`; the stats every hero shares, the XP curve and what Last Stand does are `assets/data/progression.ron`, read into `emberbound_domain::progression::Progression`; each playable hero's body (health, speed, armour, signature cooldown) and each weapon's blow are `assets/data/heroes.ron`, read into `emberbound_domain::roster::Roster` (the armories, signatures and weapon patterns stay in code; a hero the roster does not list plays the Warrior, see `Roster::resolve`); each boon's rarity, stack cap and effects (stat changes such as `Times`, `Plus`, `Set` with optional clamps), plus the rarity draw weights, are `assets/data/boons.ron`, read into `emberbound_domain::boons::BoonTable` (a boon's name, aspect and curse stay in code). How each dragon friend's breath flies is `assets/data/dragons.ron`, read into `emberbound_domain::companion::Companions` (a dragon's element, breath and bond perk stay in code; a dragon the file does not list plays Cinder, see `Companions::resolve`; the run's dragon is `HeroState::dragon`). How each realm's ground is laid out (`TerrainMix`: the noise thresholds and chances behind every tile), which monsters its waves bring as the run goes on (`stages`: the last stage reached by bosses slain, then seconds, applies) and its boss chain (`bosses`: each boss in the order it is fought, with the `kills_to_lure` since the previous one fell; a run is won when the last boss of its realm's chain falls) is `assets/data/realms.ron`, read into `emberbound_domain::realm::Realms` (a realm the file does not list plays Emberwood, see `Realms::resolve`; a listed realm opens after `objectives_to_unlock` objectives in the realm before it, see `Profile::has_realm`, and a run in one not yet opened plays Emberwood; the run's ground is generated from its realm's mix at run start, so a reload applies from the next run). How a run's side objectives are drawn (the kinds, how many per run, how far a relic lies, how many a hunt asks for, and the elite's stats, traits and arrival time; `monsters/src/elite.rs` brings it in) is `assets/data/objectives.ron`, read into `emberbound_domain::objective::ObjectiveRules` (`ObjectivePlanner::roll` draws them; `RunObjectives::record` moves them on; finishing every one in a run opens the chest, one free boon pick that `track_objectives` adds to `PendingBoons`; `src/objectives.rs` draws a run's into `RunStats::objectives` from a random source of its own, seeded from the run seed, so they never shift `GameRng`). Each is validated on load (`from_ron`, unknown fields refused). Every build embeds them with `include_str!`; gameplay reads them from the `Tuning` resource (`tuning.bestiary.monster(kind, difficulty)`, `.dragon(kind)`; the run's `Director` takes `tuning.director` and its realm's spec (`tuning.realms.spec(hero.realm)`), and `HeroState::new(&tuning, hero, weapon)` the progression and roster when the run starts; boons are offered and applied with `tuning.boons`). A new table goes in `tuning::Tables` and `tuning::FILES`. `sim --data <dir>` plays with the files found in `<dir>` instead (`emberbound::data_dir::read_tables`), so a value can be tried without a rebuild. Natively, the game hot-reloads the files (`src/hot_reload.rs`: `EMBERBOUND_DATA`, else `assets/data/`, polled twice a second): a file that parses and validates replaces `Tuning` and sends `TuningReloaded`, and the run's director and hero adopt it mid-run (the hero's stats are rebuilt from the new starting stats with the boons taken so far); a broken file is reported and ignored. The web build keeps the embedded tables. Replays do not record the tuning, so a run played with edited data (or reloaded mid-run) does not reproduce in `sim --replay`, which plays the shipped tables.
- **Balance** (#96): `cargo run --release --bin sim -- balance [--bots kite,aggressive] [--boons first|priority:fervor,keen_eye] [--runs N] [--loadouts all|hero:weapon[:dragon],...] [--seeds N..] [--minutes M] [--data DIR] [--baseline DIR] [--csv FILE] [--threads N]` lets bots play `--runs` seeded runs each (one headless app per thread, `--minutes` of game time at most, 20 by default) and prints a Markdown report: clear rate, timeouts, run length and level percentiles, median kills, dragons slain, runs lost by minute, and pick and win rates per boon. `--baseline DIR` plays the same runs on other tuning files and shows each headline number's change; `--csv` writes one line per run. The report is the same for the same bots, seeds and data, at any thread count.
  - Bots (`emberbound_domain::bot`): `Policy::Idle` (stands still, the floor), `Kite` (keeps away from what is close, circles, slashes the nearest), `Aggressive` (charges the nearest, dashing in); a `Pilot` turns aside when the hero is stuck on terrain. `BoonPolicy::First` or `Priority(list)`. The driver is `emberbound::balance` (`play`, `play_all`, `summarize`, `markdown`, `csv`).
  - Loadouts (#146): `--loadouts warrior:spear,ranger:glaive:rime` plays each bot with each listed hero, weapon and dragon friend (`hero:weapon` keeps Cinder; the weapon must be in the hero's armory; the first realm), and `--loadouts all` with every hero and weapon the `--data` tuning lists (`balance::Pick::all`). Each bot and loadout gets its own row (`kite/first warrior:spear`), `--baseline` compares row by row, and `--csv` adds `hero,weapon,dragon` columns. The headless profile is given each pick (`Profile::own_and_select`), so locked picks play too; `sim balance` refuses a pick the tuning doesn't list, and `balance::play` stops with an error if a run didn't play its pick. Without `--loadouts` the default loadout is played and the output is as before.
  - To judge a tuning change: copy `assets/data/` to a directory, edit it, and run `sim balance --data <edited> --baseline assets/data --runs 200`. 200 runs take about 15 s on two cores.
- **Economy** (#64): a finished run pays gold into the profile's wallet (`Profile::gold`): `emberbound_domain::economy::payout` gives kills × 1, full minutes × 10, elder dragons × 150 and objectives × 75, and half as much again for a cleared realm, part by part (`Payout`). `finish_run` (`src/session.rs`) adds it (`Profile::earn`, which also counts `stats.gold_earned`). Gold buys heroes and weapons (`Profile::unlock_hero`, `unlock_weapon`) and Forge ranks (`Profile::upgrade_forge`; `emberbound_domain::forge`, saved as `forge.<upgrade>=rank`): Vitality and Might strengthen the hero at `reset_run` (`ForgeRanks::strengthen`), Greed adds its share to the payout. The Forge screen (`GameState::Forge`, `crates/ui/src/forge.rs`, between Play and Settings on the main menu) sells the ranks with `Profile::upgrade_forge`; the profile store saves the change like any other. The end screens show the same breakdown, from `RunStats::payout` (`crates/core`), which `finish_run` pays from too; revives are still to come. Dragon Scales (`Profile::scales`, saved as `scales=N`) are the premium balance a store will fill; nothing earns or spends them yet. Reset progress keeps them, since a store fills them. The platform's shop and rewarded ads sit behind `emberbound_domain::ports::Store` (with `NoStore` for a platform without one); nothing uses it yet. Don't give a gameplay-step system more data to touch lightly: it can change the order the executor runs the unordered systems in, and so the order of their deferred spawns (see `SetClock` in `src/sim.rs`). A `LastPayout` resource in `finish_run` shifted the ranger and throwing-knives scenarios and the katana check (#212). Registering one more resource shifted the same three (#216), so the store gets its resource only with the first screen that uses it. The katana check fails there because the dragon walks into a hero who has stopped, not because the cut overshoots.
- **Tick time and profiling** (#97): `sim` reports what each gameplay step cost, in microseconds of wall time (frozen steps don't count): its last lines include `{"tick_time":{"unit":"us","ticks":N,"p50":...,"p95":...,"p99":...,"worst":...,"mean":...}}`, and with `--per-set` a `"sets":{"Input":{...},"Ai":{...},...}` share of each `GameSet` (the headless app is single-threaded, so the time between the sets' boundaries is theirs; the whole step also counts the rest of the app's update). `--per-set` times the sets with extra systems, and adding a system can change the order of the unordered ones and so the run itself: its hash may differ from the same run without. A scenario file can be played as the script (its seed, ticks and commands; no loadout, no checks). Release builds use `opt-level = "s"`, so the numbers are for size-optimised code. `sim --profile <script | scenario> [--per-set]` prints the same as a Markdown table. The reference load is `scenarios/stress.ron`; the CI job "Tick-time report" puts its table in the job summary on every PR, as information only (it never fails: CI hardware is noisy). Compare numbers from the same machine.
  - Native CPU profile: build with symbols, `CARGO_PROFILE_RELEASE_DEBUG=true CARGO_PROFILE_RELEASE_STRIP=false cargo build --release --bin sim`. For text an agent can read, `perf record -g ./target/release/sim --profile scenarios/stress.ron` then `perf report --stdio --no-children | head -80`. For a flame graph, `samply record ./target/release/sim --profile scenarios/stress.ron` opens the Firefox Profiler (`samply record --save-only -o profile.json` saves it instead).
  - The game itself: `?debug` (`EMBERBOUND_DEBUG=1`) shows frame-time percentiles in-game; `X` (with `cheats`) loads the stress scenario.
  - WebAssembly: `trunk serve --release`, open the page with `?debug`, and record in the browser dev tools' Performance panel. For readable function names, set `data-wasm-opt="0"` in `index.html` and `strip = false` in `[profile.release]` locally (don't commit them).
- **Skill** (#98): `.claude/skills/run-scenario/SKILL.md` is the agent's loop for scenarios: build `sim` once, run `--check`, read and summarise failures, dig in with dumps, and write a new scenario (probe first, check seeds 1-10).
