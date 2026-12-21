# emberbound_world

The hero, movement and terrain (gameplay), and how the world is drawn (behind the `view` feature).
Check: `scripts/check.sh world` (gameplay only, no system libraries).

- Gameplay (`WorldPlugin`): `hero.rs` (spawn, steering from `PlayerIntent`, dashes, signatures' movement), `movement.rs` (velocity, knockback, terrain collision, corner assist), `tilemap.rs` (keeps terrain loaded round the hero).
- View (`WorldViewPlugin`, feature `view`, needs the renderer): `camera.rs` (follow, shake, phone zoom), `ground_view.rs` (bakes ground chunks into images), `steps.rs` (step puffs), `ysort.rs`. Also the pose/after-image parts of `hero.rs` (`register_view`).
- Without `view`, view-only items in `hero.rs` go unused (allowed at the crate root).
