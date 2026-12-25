# emberbound_combat

Weapons, projectiles, damage, loot, the dragon companion and the kut (boon) powers. Gameplay
in `FixedUpdate` `GameSet`s; `CombatViewPlugin` holds its few drawn bits. Check: `scripts/check.sh combat`.

- `damage.rs`: **the only place health is reduced and actors die** (`DamageRequest` in).
- `sword.rs` (every weapon pattern: arcs, thrusts, shots, slams), `aim.rs`, `projectile.rs` (both sides' shots), `meteor.rs` (ground blows), `flail.rs`, `beam.rs`.
- `companion.rs`: the bonded dragon (flight, breath, growth). Breath effects: `chill.rs`, `curse.rs`, `bloom.rs`.
- Hero signatures: `nova.rs`, `volley.rs`, `shadowstep.rs`, `wake.rs`. Hazards: `contact.rs`, `poison.rs`, `lava.rs`. `loot.rs` (drops, magnet, pickups), `regen.rs`. The perfect dodge (#555): `dodge.rs`.
- Kut powers (one file each): `blows.rs`, `execute.rs`, `halo.rs`, `lifesteal.rs`, `rimebite.rs`, `rush.rs`, `second_wind.rs`, `skyfall.rs`, `smoulder.rs`, `storm.rs`, `stormcall.rs`, `ward.rs`, `wildfire.rs`, `synergy.rs`. Their numbers are in `assets/data/boons.ron`; rules in `domain/src/powers.rs`.
- Every weapon and signature needs a scenario (`scenarios/`).
