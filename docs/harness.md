# Harness

How an agent (or a test) plays Alaz without a keyboard, a window or a full game build.
Gameplay is a deterministic black box: a seed plus a list of input commands always gives
the same run, so a change is checked by feeding fixed inputs to the headless sim and
reading what came out. Tuning numbers live in `assets/data/*.ron` ([tuning-data.md](tuning-data.md));
the game's systems are described in [systems.md](systems.md).

## The fast loop

1. **Build only gameplay.** `scripts/sim.sh <args>` builds the `sim` tool with
   `--no-default-features --features unlocked` (no renderer, window, gamepads, sound, UI or 3D view, and no
   system libraries) in the `sim` profile, then runs it. First build: a few minutes. After
   a gameplay change: seconds. Share one `CARGO_TARGET_DIR` between helpers.
2. **Tuning needs no build.** Copy `assets/data/` somewhere, edit it, and pass `--data DIR`
   to `--check`, a script run or `balance`.
3. **Read the black-box diff.** `scripts/sim.sh --check` plays all scenarios (about 20 s)
   and prints only failed expectations (`FAIL`) and scenarios whose end differs from
   `scenarios/outcomes.txt` (`CHANGED name: before -> now`: screen, hero health, level,
   kills, bosses slain, monsters and bosses alive, objectives). If the changes are meant,
   `--bless` rewrites the file; commit it with the change. CI fails on a stale file.
   Runs are bit-exact on every machine: gameplay maths goes through
   `emberbound_domain::math` (pure-Rust `libm`) and glam uses `libm` too (Bevy's `libm`
   feature), because the platform's `atan2`, `asin`, … round differently on other systems
   (#410). Clippy refuses `f32::sin` and friends outside presentation crates. A scenario
   marked `~name.ron` in the file is shown as `DRIFT` with `--verbose` and not enforced;
   none should need it.
4. **Check one crate.** `scripts/check.sh <crate>...` runs rustfmt, clippy `-D warnings`
   and the tests of each crate and prints one line each, or only what failed. `sim` is the
   app's gameplay lib (scenarios, replays, determinism); `game` is the full app.
5. **Leave the full build to CI** unless the change is in `ui`, `audio`, `view3d`, a
   `*ViewPlugin` or `src/` presentation code; those need
   `pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`.

What keeps it lean: the workspace's Bevy has only API features (`2d_api`); `ui`, `audio`
and `view3d` add the render and audio features themselves, the root package adds them
through its default `presentation` feature, and `emberbound_world` draws behind its
`view` feature. Gameplay code must not use `bevy::render`, materials or windows; CI's
"Lean sim" job fails if a presentation crate creeps into the gameplay build.

## Reference

The harness landed in pieces (#89–#98).

- **Commands** (#91): every input and debug action is an `emberbound_domain::command::Command`, written as RON with `command::to_ron`/`from_ron`:

  ```ron
  [
      StartRun(seed: Some(42)),
      Hold(intent: (movement: (1.0, 0.0), attack: true), ticks: 120),
      GrantBoon(boon: Fervor),
      SpawnHorde(count: 50),
  ]
  ```

  - Debug commands: `GrantEmbers(amount)`, `GrantGold(amount)`, `SmiteMonsters`, `SmiteDragon`, `Heal`, `SetHealth(value)`, `Hurt(amount)` (a blow on the hero through `DamageRequest`, so armour, mercy frames and the defensive boons apply), `GrantBoon(boon)`, `GrantGear(item)` (puts an item of gear in the profile), `SpawnHorde(count)` (the kinds of the run's realm in turn; pack hunters such as Buzkar's snow wolves arrive in packs) `BringWeather` (the realm's weather, #608), `PlantTree` (a wishing tree, #615; the dump's `tree` tells where its ribbons hang) and `Teleport(pos)`. They are recorded in replays.
  - `Equip(slot, item: Some(SwiftBoots))` (or `item: None` to empty the slot) wears an owned item of gear from the next run on; like `SetLoadout` it is carried out outside a run, and mid-run it only changes the profile.
  - Push commands onto the `CommandQueue` resource. `src/commands.rs` carries them out and is the only writer of `PlayerIntent`.
  - Each gameplay step (before `GameSet::Input`) carries out debug commands and `SetLoadout` up to the first tick command: `Intent` takes one step, `Hold`/`Wait` one step per tick. A step with no tick command queued uses the devices' live intent (`CommandQueue::set_live`, set every frame by `src/input`). `Pause` freezes the step.
  - While gameplay is frozen, the first waiting command that can act on the screen is carried out, one per frame: `Resume` (paused), `ChooseBoon`, `RerollBoons` and `BanishBoon` (choosing; a run has `Progression::rerolls` rerolls and `Progression::banishes` banishes, one each by default; a banished boon, kept in `HeroState::banished`, is never dealt again that run, and a fresh card takes its place), `StartRun`/`SetLoadout` (outside a run). So `Hold(..), ChooseBoon(index: 0)` picks whenever the level-up comes, and the rest of the `Hold` resumes after.
  - Menus read `MenuInput` (confirm, back, navigate, taps). Pause, resume and boon picks from any device are sent as commands. A new run clears the live intent but keeps the queue.

- **Headless** (#90): `emberbound::headless_app(seed)` runs the gameplay alone (`MinimalPlugins`, `StatesPlugin`, `GameplayPlugins`), one gameplay step per `update`, with a run already started through `StartRun`; `headless_gameplay()` is the same without the run. Drive it through the `CommandQueue`. `ten_minutes_of_play_need_no_window_renderer_or_audio` (`src/checks.rs`) plays ten minutes of game time on it, so a gameplay plugin that comes to need a presentation resource fails CI.

- **Determinism** (#89): `the_same_seed_and_inputs_play_out_the_same_at_any_frame_rate` (`src/checks.rs`) plays a scripted minute headless at 1, 2 and 0.7 steps per frame and compares the end state. Gameplay must never read the app's clock (`Time::elapsed`, which also counts menu time); use the run's clock, `RunStats::elapsed`.

- **`sim`** (#92): `scripts/sim.sh <script.ron | -> [--seed N] [--ticks N] [--dump every:N] [--data DIR]` plays a RON command list on the headless app (single-threaded, about 55,000 ticks/s in release on an M1) and prints JSON lines to stdout:
  - `{"tick":T,"event":"run_end",...}`: every analytics `GameEvent`.
  - `{"tick":T,"dump":{...}}`: `state` (the screen), `phase`, `seed`, `hero` (position, health, level, xp, boons, and `synergies`, the synergies awake by slug), `monster_count`, `monsters` by kind with positions, `dragons`, `objectives` (each with its kind, title, target, progress, goal and whether it `failed` (was missed), plus its own numbers: a place's tile and ring, the beacons lit, the clock of a timed one, the tiles a Wander has covered (`walked`)), `merchant` (the goblin merchant's place, errand, ware and price while they are here, #558) and `stats` (run stats, with the gold left to spend, `purse`). One every N ticks and one at the end.
  - `{"hash":"...","ticks":...,"ticks_per_second":...}`: the final state hash (floats by their bits) and the speed.
  - A tick is one gameplay step (1/60 s of game time), frozen or not. Without `--ticks` it stops when the queue is empty or the run is over. The library side is `emberbound::sim` (`run`, `dump`, `state_hash`). Example script: `scripts/ten_minutes.ron`.

- **Scenarios** (#94): `scenarios/*.ron` are fixed situations with expected results, run by `cargo test` (`sim::tests::every_scenario_passes`) and by `scripts/sim.sh --check [scenarios/ | file.ron ...]`. A failure prints the tick, the expectation and the state dump at that tick.
  - To add one, write `scenarios/<name>.ron`: `(seed, ticks, loadout: (Warrior, Cinder, Emberwood) /* optional */, weapon: Spear /* optional, else the hero's starting weapon */, gear: [BoneCharm, SwiftBoots] /* optional, given to the profile and worn */, forge: [HearthVigor, HearthRoot] /* optional, the Forge nodes of the build the run starts with (#423) */, belt: [HealingDraught, FuryFlask] /* optional, up to 3 potions put in the satchel and the run's belt, slot by slot (#421); they work by themselves */, grudge: (kind: SnowWolf, name: Kindar) /* optional, the grudge elite the run brings (#559) */, year: Leopard /* optional, the animal's year it passes in (#624) */, objectives: [Shrine(at: (-26, -16), seconds: 3, radius: 40.0)] /* optional, the run's objectives in place of its seed's draw; checked on load (`Scenario::check`): a goal above 0, at most four beacons, and an elite's or a hunt's kind one the realm's waves bring */, foes: [Slime, Bat] /* optional, the only monsters the realm sends (#598) */, boss_rush: true /* optional: bosses come after their kills alone, unhardened by time (#596) */, commands: [...], expect: [...])`. Ticks count from the start of the run, at 60 per second.
  - Expectations (`emberbound_domain::scenario`): `At(tick: N, <conditions>)` with any of `screen`, `phase`, `hero_alive`, `hero_health_at_least/at_most`, `level_at_least`, `kills_at_least/at_most`, `dragons_slain_at_least`, `monsters_at_least/at_most`, `only_monsters: ["Slime"]`, `dragons` (how many bosses), `only_dragons: ["YetiChieftain"]`, `dragon_health_at_most` (some boss is down to that share of its health, e.g. into Buzhan's blizzard), `ice_walls_at_least` (pillars of the Frost shaman's ice walls standing), `objectives_done_at_least/at_most`, `hero_pace_at_least/at_most` (1.0 unslowed; a chill lowers it), `hero_poisoned` (a dune scorpion's sting), `monsters_near: (within: R, kind: "SnowWolf", at_least: N, at_most: N)` (monsters within `R` of the hero), `synergies: ["CometTrail"]` (each listed synergy is awake), `synergies_at_most: 0`, `field_gear_at_least: 1` (items of gear gathered in the field, #422), `weather: "Blizzard"` (what is over the hero, `""` for none) and `weather_risen_at_least: 1` (#608), `wish: "Gale"` (the bargain in force, `""` for none) and `ribbons_tied_at_least: 1` (#615), `gold_spent_at_least: 1` (the run's gold spent at the goblin merchant, #558), `perfect_dodges_at_least/at_most` (#555), `meals: ["Slime", "Bat"]` (just these powers the dragon friend holds, the oldest first, #567), `lairs_open: 2` and `lairs_opened_at_least: 1` (lairs open now, and pairs opened since the first, #610), `stranded_loot_at_least/at_most` (pickups lying where the hero cannot walk, #436), `grudge_arrived` and `grudge_settled` (true or false, #559). With `until: M` the conditions need hold only once, at some tick from `tick` to `M`. Also `Event(name: "run_end", outcome: "victory", by_tick: N)` and `NoEvent(name: "run_end")`.
  - `scenarios/phoenix_feather.ron`, `no_feather.ron` and `scalemail.ron` show how to test the defensive boons with `Hurt` (space blows past the mercy window: 0.85 s after a hit, 2 s after a rebirth, the progression's `hurt` and `rebirth`).
  - Queue `ChooseBoon` picks at the end of `commands`: they wait there and answer offers whenever level-ups come. Keep the hero alive with explicit `Heal`s when the scenario tests something else.
  - Find good numbers by probing first: an impossible check such as `At(tick: 600, dragons: 99)` prints the state at that tick. Then check the expectations hold for seeds 1-10, not just one.
  - Every gameplay bug fix from now on adds a regression scenario.
  - A new weapon or signature needs a scenario too (#160): `sim::tests::every_weapon_and_signature_has_a_scenario` fails while some weapon is never a scenario's weapon (its `weapon:`, or the hero's starting weapon) or some hero's signature is never used by a scenario whose hero has it and dashes (`dash: true` in an intent).

- **Replays** (#93): the command handler records every run (`RunRecording`: seed, loadout, the gear worn (`gear: [...]`, left out when none), the Forge build (`forge: [HearthVigor, EmberCoin]`), the potion belt (`belt: [None, Some(FuryFlask), None]`, #421), the grudge (`grudge: Some((kind: Bat, name: Kindar))`, #559) and the wallet (`gold`) it started with (#251; each left out when none, and `sim --replay` puts them in the headless profile), each step's intent run-length encoded into `Hold`s, and the debug commands and boon picks in between). In debug mode a native run is saved to `replays/<time>-seed<N>.ron` when it ends, and `F8` or `R` saves the run so far (a download on the web; macOS needs `fn`+`F8`). Each file stores the game version and the live state hash.
  - `scripts/sim.sh --replay <file> [--until STEP]` plays one back and checks that hash (or dumps the state after STEP). Replays from another `GAME_VERSION` are refused with a message.
  - Runs worth keeping go in `scenarios/replays/`; `every_committed_replay_reproduces_its_run` plays them in CI. When a gameplay change alters how a committed replay ends, play it with `sim --replay`, check the new end state makes sense, and update its `hash`.

- **Balance** (#96): `scripts/sim.sh balance [--bots kite,aggressive,hunt] [--boons first|priority:fervor,keen_eye] [--runs N] [--loadouts all|hero:weapon[:dragon],...] [--realms all|realm,...] [--seeds N..] [--minutes M] [--data DIR] [--baseline DIR] [--csv FILE] [--threads N]` lets bots play `--runs` seeded runs each (one headless app per thread, `--minutes` of game time at most, 20 by default) and prints a Markdown report: clear rate, timeouts, run length and level percentiles, median kills, dragons slain, runs lost by minute, and pick and win rates per boon. `--baseline DIR` plays the same runs on other tuning files and shows each headline number's change; `--csv` writes one line per run. The report is the same for the same bots, seeds and data, at any thread count.
  - Bots (`emberbound_domain::bot`): `Policy::Idle` (stands still, the floor), `Kite` (keeps away from what is close, circles, slashes the nearest), `Aggressive` (charges the nearest, dashing in); a `Pilot` turns aside when the hero is stuck on terrain. `BoonPolicy::First` or `Priority(list)`. The driver is `emberbound::balance` (`play`, `play_all`, `summarize`, `markdown`, `csv`).
  - Forge (#423): `--forge hearth` starts every run with a whole branch's nodes (`blade`, `hearth`, `ember`), or `--forge blade_edge,hearth_vigor` with those nodes; compare builds by running each.
  - Gear (#138): `--gear swift_boots,bone_charm` has every run wear those items (one a slot), and `--gear legendary` (or `common`, `rare`, `epic`) the set of that rarity the `--data` tuning lists. Compare with and without by running both.
  - Loadouts (#146): `--loadouts warrior:spear,ranger:glaive:rime` plays each bot with each listed hero, weapon and dragon friend (`hero:weapon` keeps Cinder; the weapon must be in the hero's armory; the first realm), and `--loadouts all` with every hero and weapon the `--data` tuning lists (`balance::Pick::all`). Each bot and loadout gets its own row (`kite/first warrior:spear`), `--baseline` compares row by row, and `--csv` adds `hero,weapon,dragon` columns. The headless profile is given each pick (`Profile::own_and_select`), so locked picks play too; `sim balance` refuses a pick the tuning doesn't list, and `balance::play` stops with an error if a run didn't play its pick. Without `--loadouts` the default loadout is played and the output is as before.
  - Realms (#72): `--realms all` (every realm the `--data` tuning lists, in order) or `--realms emberwood,frostfang,sunscar,marsh,caldera` plays each bot and loadout in each listed realm (by `RealmId` slug; the profile is given the realm, opened as if the realm before it had its objectives done, and `balance::play` stops with an error if a run didn't play it; `sim balance` refuses a realm the tuning doesn't list). Each bot, loadout and realm gets its own row (`kite/first warrior:spear @frostfang`); after the report comes a "By realm" table with every bot and loadout of a realm together (clear rate, runs lost, timeouts, median length, level and kills, bosses reached and slain per run against the chain's length, and each bot's clear rate and bosses slain; `balance::summarize_realms`, `realm_markdown`; `--baseline` shows the change), and `--csv` adds `realm` and `bosses_reached` columns (a boss is reached once it is in the world; `BotRun::bosses_reached`). Without `--realms` the first realm is played and the output is byte for byte as before. To check a new realm is harder than the one before it: `sim balance --realms all --loadouts all --runs 20 --minutes 15` (reports in `docs/balance/`).
  - `--journal runs.csv` writes what each run was like, a row each: what stood nearest when the hero was hurt, the share of the time no foe was near, kills by minute, objectives, field items, duets, rides, weather (`src/journal.rs`).
  - To judge a tuning change: copy `assets/data/` to a directory, edit it, and run `sim balance --data <edited> --baseline assets/data --runs 200`. 200 runs take about 15 s on two cores.

- **Tick time and profiling** (#97): `sim` reports what each gameplay step cost, in microseconds of wall time (frozen steps don't count): its last lines include `{"tick_time":{"unit":"us","ticks":N,"p50":...,"p95":...,"p99":...,"worst":...,"mean":...}}`, and with `--per-set` a `"sets":{"Input":{...},"Ai":{...},...}` share of each `GameSet` (the headless app is single-threaded, so the time between the sets' boundaries is theirs; the whole step also counts the rest of the app's update). `--per-set` times the sets with extra systems, and adding a system can change the order of the unordered ones and so the run itself: its hash may differ from the same run without. A scenario file can be played as the script (its seed, ticks and commands; no loadout, no checks). Release builds use `opt-level = "s"`, so the numbers are for size-optimised code. `sim --profile <script | scenario> [--per-set]` prints the same as a Markdown table. The reference load is `scenarios/stress.ron`; the CI job "Tick-time report" puts its table in the job summary on every PR, as information only (it never fails: CI hardware is noisy). Compare numbers from the same machine.
  - Native CPU profile: build with symbols, `CARGO_PROFILE_RELEASE_DEBUG=true CARGO_PROFILE_RELEASE_STRIP=false cargo build --release -p emberbound --no-default-features --features unlocked --bin sim`. For text an agent can read, `perf record -g ./target/release/sim --profile scenarios/stress.ron` then `perf report --stdio --no-children | head -80`. For a flame graph, `samply record ./target/release/sim --profile scenarios/stress.ron` opens the Firefox Profiler (`samply record --save-only -o profile.json` saves it instead).
  - The game itself: `?debug` (`EMBERBOUND_DEBUG=1`) shows frame-time percentiles in-game, with the graphics quality and the monster count; `X` (with `cheats`) loads the stress scenario.
  - Graphics quality (#70): `Settings::graphics` (`Low`/`High`, saved as `settings.graphics=`; an old save loads as High) and `graphics_set_by` (`default`, `auto` or `player`). Low only changes what is drawn (`Update`): lower caps on live particles (`ui/src/fx/particles.rs`, `budget`) and damage numbers (`cap`; a blow on the hero always shows), thinner bursts, 40% of the screen shake, one steady vignette ring, and no dial pop or glow, portrait flinch or drifting XP embers, and in the camp no shadows from its forest. `src/diagnostics.rs` (`QualityProbe`) times the first 10 s of fighting in each run, and of each stay in the Hearth camp once it stands, while the quality is unset and picks Low once if most frames took over about 42 ms (under 24 fps, so a phone locked at 30 Hz keeps High); it never raises it or overrides the player's pick. Nothing of it may reach `FixedUpdate`, `GameRng` or `sim`.
  - Hot spots fixed without changing a run (the `sim` hashes stay the same): the chunk map hashes its keys with a cheap hasher (`ChunkKeyHasher`, it is never walked in hash order), and `keep_apart` (`monsters/src/ai/crowd.rs`) checks only the 3 x 3 grid cells around each monster, summing pushes in entity order as before.
  - WebAssembly: `trunk serve --release`, open the page with `?debug`, and record in the browser dev tools' Performance panel. For readable function names, set `data-wasm-opt="0"` in `index.html` and `strip = false` in `[profile.release]` locally (don't commit them).

- **Skill** (#98): `.claude/skills/run-scenario/SKILL.md` is the agent's loop for scenarios: build `sim` once, run `--check`, read and summarise failures, dig in with dumps, and write a new scenario (probe first, check seeds 1-10).
