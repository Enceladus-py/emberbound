# CLAUDE.md

**Alazar: Dragon of Embers**, a mobile-first pixel-art dragon action RPG in Rust + Bevy 0.20,
shipped to the web as WebAssembly. The repository and crates keep the old `emberbound`
name. Player-facing docs: [README.md](README.md). Each crate has a short `CLAUDE.md` with
its key files; read the one for the crate you touch, not the whole tree.

## Where things are

| Read | For |
|---|---|
| [docs/harness.md](docs/harness.md) | The fast loop: headless sim, scenarios, outcomes, replays, balance bots, profiling |
| [docs/tuning-data.md](docs/tuning-data.md) | What each `assets/data/*.ron` file holds |
| [docs/systems.md](docs/systems.md) | Economy, achievements, analytics, tutorial, gear, kut powers |
| [docs/art.md](docs/art.md), [docs/naming.md](docs/naming.md) | Art direction; names of things (EN/TR) |
| [docs/balance/](docs/balance/), [docs/monetization.md](docs/monetization.md) | Balance reports; monetization plan |

## Crates

The app (`src/`: a library plus the `emberbound`, `sim` and `shots` binaries) wires the crates together.

| Crate | Role | May depend on |
|---|---|---|
| `domain` | Pure game rules: combat, boons, economy, Forge, progression, bestiary, director, world gen, profile, records, achievements, analytics, lexicon (EN/TR), commands, scenarios, replays | `serde`, `ron`, `simharness` (its examples also `pixelart`); **no engine** |
| `simharness` | The game-agnostic part of the harness: checks scenarios tick by tick, compares kept outcomes. To become its own library | `serde`; **no engine, no `emberbound` crate** |
| `pixelart` | Every sprite and the pixel font, drawn in code | nothing |
| `sound` | Every sound effect and the music (a small tracker), synthesised in code | nothing |
| `core` | Shared kernel: states, `GameSet`s, components, messages, resources | `domain`, `pixelart`, Bevy |
| `world` | Hero, movement, terrain; camera, ground drawing and y-sort behind `view` | `core`, `domain`, Bevy |
| `combat` | Weapons, projectiles, damage, loot, companion, kut powers | `core`, `domain`, Bevy |
| `monsters` | Run director, spawning, monster and boss AI | `core`, `domain`, Bevy |
| `ui` | HUD, menus, end screens, effects | `core`, `domain`, `pixelart`, Bevy |
| `audio` | Plays the synthesised sounds and music | `core`, `domain`, `sound`, Bevy |
| `view3d` | The 3D view: voxel twins of every sprite, ground, light. Presentation only | `core`, `domain`, Bevy |
| `android` | The Android app's native library around `emberbound::play` (empty elsewhere); packed by `mobile/android`, see [docs/mobile.md](docs/mobile.md) | `emberbound`, Bevy |
| `stats` | Totals of shared play stats (#71), a small CLI | `serde_json` |

## Rules

- `domain`, `pixelart`, `sound` and `simharness` stay **engine-free**: they build and test without Bevy and hold the logic worth unit-testing.
- Gameplay crates (`world`, `combat`, `monsters`, `ui`, `audio`) **never depend on each other**; they cooperate through `core`. The "who owns what" table in `crates/core/src/lib.rs` says which crate owns which concern.
- `src/` owns input devices, the command handler, the profile store, run setup, XP and levels, applying boons and state transitions.
- Two plugin groups (`src/lib.rs`): `GameplayPlugins` (core, session, commands, objectives, `WorldPlugin`, `CombatPlugin`, `MonstersPlugin`) and `PresentationPlugins` (devices, profile store, language, diagnostics, haptics, the `*ViewPlugin`s, 3D, UI, sound, cheats; behind the default `presentation` feature). Gameplay runs without a window, renderer, assets, audio or devices: what it needs from them goes behind a message or a resource with a headless default. Gameplay crates use only Bevy's API features: no `bevy::render`, materials or windows outside a `view`/presentation feature (CI's lean-sim job checks).
- Gameplay systems belong in a `GameSet` (`Input → Ai → Movement → Combat → Resolve → Cleanup`, in `FixedUpdate`, only while `RunPhase::Fighting`), in their owner's share (`.in_set(GameSet::Ai.of(Owner::Combat))`). Chain systems of one crate that touch the same data: `no_two_gameplay_systems_race_for_the_same_data` (`src/checks.rs`) fails on an unordered pair. They read `PlayerIntent`, never devices.
- Gameplay randomness comes from `GameRng`; cosmetic randomness (particles, damage numbers) from `FxRng`, so effects never change a run. Gameplay never reads the app clock; use `RunStats::elapsed`.
- Gameplay maths uses `emberbound_domain::math` (`math::sin(x)`, `math::atan2(y, x)`, …), never `f32::sin` and friends, so a seed plays out the same on every device (#410); clippy enforces it. Presentation crates allow the std ones at their root.
- Adding a `Resource` or component can shift entity order and change fragile scenarios and the replay hash: check `scripts/sim.sh --check`.
- All player-facing text goes through the lexicon (`crates/domain/src/lexicon`), in English and Turkish. New names follow [docs/naming.md](docs/naming.md).
- Every hero look (`HeroIdle…` in `pixelart` sheets) comes with its strike pose (`HeroStrike…`, mapped by `core::hero_strike`) and its signature visuals (after-image tint in `world/src/hero.rs`, `HeroTumble…` for a Volley Roll look, …), in the same PR; `every_weapon_strikes_in_its_own_look` and `every_hero_look_has_its_own_strike_pose` fail without them. Animation is presentation (`Update`, driven by messages such as `GameCue`).
- No asset files: sprites, fonts and sounds are generated in code. Tuning numbers are data in `assets/data/*.ron` ([docs/tuning-data.md](docs/tuning-data.md)), never gameplay `const`s: `gameplay_crates_gain_no_tuning_consts` (`src/checks/tuning.rs`) fails on a new numeric const in `core`, `world`, `combat` or `monsters` unless `docs/tuning-allowlist.txt` lists it as cosmetic, engine plumbing or `rule`, with a reason (and fails on stale entries).
- The code is proprietary (`LICENSE`). After a change of `Cargo.lock`, run `python tools/licences.py`: it writes the notices the game shows (`docs/licences/third-party.txt`), and CI checks them.
- Every gameplay bug fix adds a regression scenario; a new weapon or signature needs a scenario too ([docs/harness.md](docs/harness.md)).

## Checking a change

Inner loop (no system libraries needed; see [docs/harness.md](docs/harness.md)):

```bash
scripts/check.sh domain monsters      # fmt, clippy -D warnings, tests: one line per crate, or the failures
scripts/sim.sh --check                # every scenario: failures and changed outcomes only (~20 s)
scripts/sim.sh --check --data DIR     # with edited tuning files, no rebuild
scripts/sim.sh --check --bless        # accept meant outcome changes into scenarios/outcomes.txt
```

CI (`.github/workflows/ci.yml`, latest stable Rust) runs `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets --all-features -- -D warnings` and
`cargo test --workspace --all-features`, plus the lean sim job and "Android code"
(clippy for the phone's target, and the app's Java); `deploy.yml` adds
"Domain tests" and "Build WebAssembly" (`trunk build --release`); only merges to `main`
deploy to GitHub Pages. A full native build needs
`pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev` and several
minutes: leave it to CI unless the change is presentation. Bevy 0.20.1 needs rustc ≥ 1.97.1
(an older local rustc: `--ignore-rust-version`); CI's newer clippy may flag more.
Formatting follows `rustfmt.toml` (`max_width = 110`).

Cloud agents: share one `CARGO_TARGET_DIR` between helpers and keep it between runs; don't
rebuild the whole game per change.

## Branches, commits and PRs

- Branch from an up-to-date `main` as `agent/<issue>-<short-slug>`; several issues per branch are fine.
- Conventional Commits with a scope (`feat(harness): …`, `fix(encounter): …`); add `(part of #N)` for a slice of a larger issue.
- PR body: `Closes #N` (or `Part of #N` with what is left), a summary and test evidence (commands and test counts).
- Squash-merged after an independent review and green CI; close the issues it settles. Never force-push `main`.
- Labels: `agent-ready`, `P0`–`P3`, `epic`, `blocked`, `needs-human`.

## Debugging and play-testing

- `--features cheats`: debug keys `G` embers, `H` smite monsters, `N` smite the dragon, `T` heal, `B` next boon, `X` stress scenario. Each only queues a debug `Command`. Never in releases.
- `?debug` (`EMBERBOUND_DEBUG=1`): GPU/backend, run seed, frame-time report. `?seed=N` (`EMBERBOUND_SEED`) fixes the seed. `?lang=tr` (`EMBERBOUND_LANG=tr`) plays in Turkish. `?view=flat` (`EMBERBOUND_VIEW=flat`) the straight-down view.
- `F8`/`R` with `?debug` saves a replay; `scripts/sim.sh --replay <file>` plays it back.
