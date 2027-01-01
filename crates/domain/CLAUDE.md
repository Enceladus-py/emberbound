# emberbound_domain

Pure game rules, **no engine** (only `serde`, `ron`, `simharness`). Most logic worth unit-testing lives here.
Check: `scripts/check.sh domain` (seconds).

- Tuning tables: `tuning.rs` (`Tables`, the file names) reads `assets/data/*.ron` into `bestiary`, `encounter` (`Pacing`), `progression`, `roster`, `boons`, `companion`, `realm`, `objective/rules.rs`. Each validates its file (`*/validate.rs`). See `docs/tuning-data.md`.
- Run rules: `combat.rs`, `progression.rs` (XP, levels, `HeroStats`), `boons.rs`, `powers.rs` (kut powers), `synergy.rs`, `combo.rs`, `encounter.rs` (the director), `chunk.rs`/`world.rs` (terrain gen), `objective/` (side goals), `missions.rs` and `daily.rs` (the daily missions), `ranking.rs` (the day's ranking: points, what is asked of the server and its answer).
- Between runs: `profile.rs` (+ `profile/save.rs` key=value save format, `profile/settings.rs`), `economy.rs`, `forge.rs`, `gear.rs`, `looks.rs` (skins, dyes), `records.rs`, `achievements.rs`, `tutorial.rs`.
- Harness: `command.rs` (every input as a `Command`, RON), `scenario.rs` (expectations, `Snapshot`), `replay.rs`, `bot.rs` (balance bots).
- Text: `lexicon/` (`mod.rs` keys, `table.rs` EN/TR entries). Every player-facing line goes here.
- Bestiary: `bestiary.rs` + `bestiary/` (`monsters.rs`, `bosses.rs`, `ai.rs`, `boss_rules.rs`). Roster: `roster.rs` + `roster/` (`heroes.rs`, `weapons.rs`).
- `game_account.rs` (#143): how the achievements stand at Google Play Games and Game Center, and what those stores ask about them (`scripts/achievements.sh`).
- `analytics.rs` + `analytics/`: game events and the opt-in batch (#71).
