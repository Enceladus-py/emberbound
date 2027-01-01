# emberbound_core

Shared kernel every Bevy crate builds on: states, `GameSet`s, components, messages, resources.
Gameplay-safe: only Bevy's API features (no renderer); texture enums come from `wgpu-types`.
Check: `scripts/check.sh core`.

- `lib.rs`: `CorePlugin` and the **"who owns what" table**: which crate owns which concern. Read it before adding a system.
- `state.rs` (`GameState`, `RunPhase`, `GameSet`, `Owner`), `components.rs`, `messages.rs` (cross-crate messages such as `DamageRequest`, `GameCue`, `FxRequest`), `resources.rs` (`CommandQueue`, `PlayerIntent`, `RunStats`, `HeroState`, `Tuning`, `GameRng`/`FxRng`, …).
- `sprites.rs`: `SpriteLibrary` (pixelart frames to images; uploads nothing headless). `ground.rs`: how ground tiles look per realm (`GroundLook`, chunk baking). `view.rs`: `ViewAngle` (isometric or flat). `looks.rs`: skins and dyes on heroes. `interpolate.rs`, `touch.rs`.
- Phones: `activity.rs` (calls into Android's `MainActivity`), `ios.rs`, `game_center.rs`; `game_account.rs` and `ranking.rs` are what `ui` and the app say to each other.
- Adding a resource here can shift entity order: run `scripts/sim.sh --check` after.
