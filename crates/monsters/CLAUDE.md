# emberbound_monsters

The run director, spawning, and every monster's and boss's AI. Gameplay only. Check: `scripts/check.sh monsters`.

- `director.rs` feeds the domain's encounter `Director` (pacing in `assets/data/director.ron`); `spawning.rs`: where monsters and bosses enter (the ring, hordes, packs, leash).
- Lesser monsters: `ai/mod.rs` (one small system per `Behavior`), `ai/chase.rs`, `swoop.rs`, `skirmish.rs`, `lunge.rs`, `pack.rs`, `burrow.rs`, `blink.rs`, `latch.rs`, `flee.rs` (a lair's runaway), plus `crowd.rs` (keep apart), `steering.rs`, `shield.rs`, `frost.rs`, `bog.rs`; `route.rs` (flow field), `split.rs`, `elite.rs`, `guards.rs` (a sealed hoard's guards), `lairs.rs` (the hunt's lairs, #567), `posture.rs`, `ice_wall.rs`.
- `merchant.rs`: the wandering goblin merchant (#558), who is no monster: their visits, walk and trade.
- `wishes.rs`: the wishing tree between bosses and the bargain tied there (#615).
- `weather.rs`: what rolls in between bosses (#608): its fire, and what comes down.
- Bosses by pattern: `dragon/` (elder dragons: `flight.rs`, `attacks.rs`, `spawn.rs`, `blizzard.rs`, `ash.rs`), `brute.rs`, `summoner.rs`, `sentinel.rs`, `hydra.rs`, `burrower.rs`. Those drawn from every side carry `posture::Turns`. Shared numbers: `boss_rules` in `assets/data/bestiary.ron`.
- A new or changed boss gets a scenario; check `scripts/sim.sh --check` for changed outcomes.
