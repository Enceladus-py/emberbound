# Legendary gear against no gear, 2026-12-13

The "`sim balance --runs 200` with a full Legendary set equipped is compared
against no gear" item of #138. Measured on `main` at ab6886f with the shipped
tuning. Nothing was tuned.

## How it was run

```bash
cargo run --release --bin sim -- balance --bots kite,aggressive --runs 200 --threads 4
cargo run --release --bin sim -- balance --bots kite,aggressive --runs 200 --threads 4 --gear legendary
```

800 runs in all: 200 seeded runs (seeds 1-200) for each bot, with and
without gear. Every run used the default loadout (Warrior, Cinder, Yarpak
Woods) and lasted 20 minutes at most. Each pass took about 50 s on 2 cores.
The Legendary set is the
four items `gear.ron` lists as Legendary: Alazar Signet, Wyrmheart Amulet,
Windstrider Boots and Fury Bracers, one in each slot.

## Results

| bot | gear | runs | clear rate % | length p10 / p50 / p90 (s) | level p50 | kills p50 | dragons slain (mean) | lost in minute 0-1 |
|---|---|---|---|---|---|---|---|---|
| kite/first | none | 200 | 0.0 | 70 / 92 / 133 | 4 | 36 | 0.00 | 5 |
| kite/first | legendary | 200 | 0.0 | 68 / 91 / 129 | 4 | 37 | 0.01 | 8 |
| aggressive/first | none | 200 | 0.0 | 28 / 36 / 48 | 3 | 27 | 0.00 | 197 |
| aggressive/first | legendary | 200 | 0.0 | 29 / 38 / 53 | 3 | 29 | 0.01 | 191 |

## Reading it

- **Clear rate: no change (0% to 0%).** The bots are weak players. No run
  cleared the realm either way, so clear rate can't show what gear is
  worth. `docs/balance/realms-2026-12-12.md` found the same thing.
- **Gear helps a little, mostly a bot that trades blows.** The aggressive
  bot lives about 2 s longer at the median and about 5 s longer at p90. It
  also gets 2 more kills at the median, and 6 fewer of its runs are lost in
  the first minute. The kite bot, which avoids contact, is unchanged within
  noise; it even lost 8 runs in the first minute with gear against 5
  without. Elder dragons slain, counted from `--csv` (the report's means
  are rounded): with gear 3 in 200 for each bot (kite seeds 59, 92 and
  188; aggressive 54, 76 and 140); without, 1 for the kite bot (seed 149)
  and none for the aggressive one. Too few to read much into.
- So a full Legendary set is a modest edge, not a power spike: it does not
  turn a losing run into a win. That fits gear as a perk for every run
  that sits under the Forge and the boons. Whether it should matter more is
  a question for the balance pass (#72), together with the bots that never
  clear.
