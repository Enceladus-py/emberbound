# emberbound_ui

HUD, menus, end screens and world effects. Presentation (needs the renderer and system libraries;
CI builds it). Mobile first: check phone sizes (the `shots` tour, `.github/workflows/shots.yml`).

- Shared: `theme.rs` (palette, font sizes), `widgets.rs` (labels, coin `¤` lines), `menu.rs` (keys, mouse and touch alike), `carousel.rs`.
- In run: `hud.rs` + `hud/` (`vitals.rs`, `xp.rs`, `boss.rs`, `badge.rs`, `belt.rs`, `cooldown.rs`, `combo.rs`, `pointers.rs`, `size.rs`), `map/` (the minimap, the large map, their icons and ground), `objectives.rs`, `hunt.rs` (lairs, morsels, the fed dragon's motes), `boons.rs` (level-up choice), `boon_strip.rs`, `pause.rs`, `revive.rs`, `announce.rs`, `synergies.rs`, `tutorial.rs`, `pad.rs` (touch controls), `fx/` (particles, damage numbers, flashes, fog).
- The Hearth camp (#424), where the game opens: `hub.rs` (walking, talking, its buttons), `hub/stage.rs` (how it is drawn, and what was picked showing there), `hub/credits.rs` (the credits in the sky at the cliff, #447).
- The ember vale (#650), where the spark bowl leads and the player flies the dragon, each over its own area: `vale.rs`.
- Screens: `main_menu.rs`, `heroes.rs`, `dragons.rs`, `realms.rs` (loadout steps), `end_screens.rs`, `shop.rs`, `skins.rs`, `forge.rs` + `forge/tree.rs` (the skill tree's drawing), `equipment.rs`, `records.rs`, `achievements.rs`, `ranking.rs` (the day's), `settings.rs`, `licences.rs`, `share.rs`, `hearth.rs`.
- `missions.rs`: the rows of the daily missions, on the camp's board and the main menu.
- All text through the lexicon (`domain/src/lexicon`), EN and TR.
