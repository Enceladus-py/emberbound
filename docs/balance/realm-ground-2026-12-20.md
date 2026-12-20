# Realms on their own ground (2026-12-20)

Sazkara (#310), Kulzar (#311) and Buzkar (#312) got layouts of their own. Did the new ground change how hard each realm is?

`sim balance --realms all --bots kite,aggressive --runs 40 --minutes 15` on the shipped data after #312 (400 runs). Medians of run length.

| realm | kite: length p50 (s) | aggressive: length p50 (s) | bosses reached | bosses slain |
|---|---|---|---|---|
| Yarpak (emberwood) | 143 | 57 | 0.54 | 0.21 |
| Buzkar (frostfang) | 255 | 41 | 0.95 | 0.39 |
| Kumsar (sunscar) | 156 | 33 | 0.34 | 0.00 |
| Sazkara (marsh) | 58 | 62 | 0.34 | 0.00 |
| Kulzar (caldera) | 82 | 41 | 0.06 | 0.00 |

- The realm order is unchanged: Buzkar is the gentlest and Sazkara and Kulzar the hardest, as in the 2026-12-19 reports. Both bots together last about 61 s in Sazkara and in Kulzar (64 and 68 s before the new ground).
- The kite bot falls soonest in Sazkara. More crossings over the channels barely helped it, so the channels are not what stops it:

| Sazkara's channels | kite: length p50 (s) | aggressive: length p50 (s) |
|---|---|---|
| shipped: spacing 20, width 0.2, a boardwalk every 28 tiles | 58 | 62 |
| a boardwalk every 16 tiles | 62 | 61 |
| narrower (width 0.16), a boardwalk every 18 tiles | 60 | 61 |
| farther apart (spacing 24, width 0.18), every 16 tiles | 77 | 61 |

- So the shipped channels stay. Sazkara's leeches and toads, not its ground, are the next place to look for the kite bot's short runs (#72).

## Then: a gentler Sazkara opening

Sazkara's opening monsters, tried on Sazkara alone (80 runs each):

| change | kite: length p50 (s) | aggressive: length p50 (s) | bosses reached |
|---|---|---|---|
| shipped | 58 | 62 | 0.34 |
| fewer leeches in the first two stages | 59 | 55 | 0.15 |
| leeches 54 to 46 speed | 72 | 62 | 0.31 |
| bog toads: venom 1.5/s for 3 s to 1/s for 2 s, a shot every 3.5 s, not 3 | 77 | 64 | 0.44 |
| both (shipped next) | 85 | 64 | 0.41 |

Fewer leeches made runs shorter (fewer kills, less experience). Slower leeches and softer toads together let the kite bot last half again as long, still short of Yarpak's 143 s, so Sazkara stays a hard realm.
