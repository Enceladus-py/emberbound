# First bosses of Kumsar, Sazkara and Kulzar (2026-12-20)

After boss chests (#329), evolutions (#330) and the weapon pass (#331), the bots still slay no first boss in Kumsar, Sazkara or
Kulzar (Yarpak: 0.38 a run for the kite bot). Three changes were tried on those three realms, 80 runs each
(`sim balance --bots kite,aggressive --runs 40 --realms sunscar,marsh,caldera`). Bosses reached and slain are per run.

| change | Kumsar: reached / slain | Sazkara: reached / slain | Kulzar: reached / slain |
|---|---|---|---|
| shipped | 0.34 / 0.00 | 0.41 / 0.00 | 0.06 / 0.00 |
| first boss after 35 kills, not 50 | 0.59 / 0.04 | 0.57 / 0.00 | 0.21 / 0.00 |
| first boss after 30 kills | 0.70 / 0.04 | 0.66 / 0.01 | 0.41 / 0.00 |
| softer first bosses (a fifth to a third less health, 1 to 2 less armor) | 0.34 / 0.01 | 0.41 / 0.04 | 0.06 / 0.00 |
| both: softer, after 40 kills | 0.50 / 0.05 | 0.54 / 0.00 | 0.10 / 0.00 |
| a gentle 20 s opening (one weak monster kind) | 0.73 / 0.03 | 0.26 / 0.00 | 0.04 / 0.00 |

- An earlier boss only meets the bot sooner, at a lower level, and the run ends sooner.
- Softer bosses help little, because the bots seldom reach them.
- A gentle opening helped Kumsar a little and hurt Sazkara: with only bog toads at first, the kite bot gathers almost no
  experience and falls at level 1.

None of these ships. The bots fall to these realms' ordinary monsters long before their bosses, and their simple play (kite
away, or walk in) is where the gap is, not the boss numbers. The next step for these realms needs how real players fare there:
the opt-in local play stats (#250), or play tests on phones.

## Then: softer opening monsters (shipped)

The monsters each hard realm opens with were made a little softer: dune scorpions 30 to 24 health, no armor, venom 1.5/s for 4 s
to 1/s for 3 s; scarabs 4 to 3 contact damage; bog toads 18 to 14 health; leech venom 2 to 1.5/s; magma slimes 24 to 20
health; ash wraiths 7 to 5 contact damage. Measured with each first boss after 40 kills instead of 50, and, on its own, with
Kulzar's lava hurting less:

| change | Kumsar: reached / slain | Sazkara: reached / slain | Kulzar: reached / slain |
|---|---|---|---|
| shipped before | 0.34 / 0.00 | 0.41 / 0.00 | 0.06 / 0.00 |
| softer openers | 0.65 / 0.03 | 0.52 / 0.01 | 0.12 / 0.00 |
| softer openers, first boss after 40 kills | 0.80 / 0.05 | 0.57 / 0.01 | 0.21 / 0.00 |
| lava 4 to 1 a blow (alone) | 0.34 / 0.00 | 0.41 / 0.00 | 0.09 / 0.00 (kite bot lasts 107 s, not 82) |

Shipped: the softer openers, the first boss after 40 kills, and Kulzar's lava at 2.5 a blow. Twice as many bot runs now reach
the first boss in Kumsar, and Kulzar's three times as many, but a bot still slays one in only about one run in twenty in
Kumsar and almost never in Sazkara and Kulzar. Yarpak's first boss falls in 0.38 of the kite bot's runs.

## Then: softer first bosses, again (shipped)

With more runs reaching the first boss after the gentler openings, softer first bosses were tried again: the Drowned Captain 504
to 380 health and 4 to 2 armor, the Scorpion Queen 547 to 400 health and 3 to 1 armor, the Obsidian Colossus 792 to 520 health
and 5 to 2 armor.

| | Kumsar: reached / slain | Sazkara: reached / slain | Kulzar: reached / slain |
|---|---|---|---|
| gentler openings (#333) | 0.80 / 0.05 | 0.57 / 0.01 | 0.32 / 0.00 |
| and softer first bosses | 0.82 / 0.10 | 0.57 / 0.04 | 0.34 / 0.01 |

The kite bot now slays Kumsar's first boss in 0.20 of its runs (Yarpak's: 0.38).

## Then: Sazkara opens with leeches alone (shipped)

For the first 20 s Sazkara now sends only leeches (quick, frail, worth experience), and the bog toads' spit joins after. Tried on
Sazkara and Kulzar after #334, 80 runs each:

| change | Sazkara: reached / slain | Kulzar: reached / slain |
|---|---|---|
| after #334 | 0.57 / 0.04 | 0.34 / 0.01 |
| fewer bog toads and ash wraiths at first | 0.74 / 0.10 | 0.19 / 0.00 |
| leeches alone (Kulzar: magma slimes alone) for 20 s | 0.95 / 0.12 | 0.24 / 0.00 |

Sazkara ships the leech-only opening: the kite bot there lasts 115 s, not 79, and slays the Drowned Captain in 0.22 of its runs,
close to Yarpak's 0.38. Kulzar did worse with either change, so it keeps its opening and stays the hardest realm.

## Then: Kulzar (shipped)

Kulzar's opening mixes made it worse (above), so its lava and first boss were tried instead, 120 runs each:

| change | reached / slain | kite bot: length p50, slain |
|---|---|---|
| after #335 | 0.32 / 0.02 | 93 s, 0.03 |
| lava 2.5 to 1 a blow | 0.41 / 0.03 | 100 s, 0.07 |
| and a softer Obsidian Colossus (520 to 420 health, armor 2 to 1, its lava cracks 7.5 to 5) | 0.40 / 0.07 | 100 s, 0.10 |
| and the Colossus after 30 kills, not 40 (shipped) | 0.66 / 0.08 | 98 s, 0.12 |

Kulzar stays the hardest realm, a little behind Sazkara (0.12) and Kumsar (0.10).
