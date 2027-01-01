# The Chain Flail, the Shield and Mace, the Imp Lord and the Bog Witch, 2027-01-01 (#354)

The round after [weapons-2026-12-30.md](weapons-2026-12-30.md), which left the Chain Flail as the weakest weapon up close and
the Imp Lord as the wall of Kulzar. All of it is measured with bots (`duel` closes in, `kite` keeps away), not with players.

## Bosses

`sim balance --bots duel,kite --loadouts all --gear legendary --runs 6 --minutes 15` in the boss's realm: 216 runs a row.
"Fell" is the share of the runs that met the boss and ended while it stood. Its standard error is about 4 points.

**First, where every realm's second boss stood**: the Frost Drake 60%, the Frost Shaman 56% and the Tomb Guardian 58% (the last
two of 36 and 24 meetings only), the Imp Lord 80%, the Bog Witch 90%. So the Bog Witch, whom nobody had named, was the worst.

Both keep 110 away, out of every blade's reach, while what they raise comes between, and the Imp Lord hops off through a portal
as soon as he is reached. Less health or fewer imps alone did little; standing nearer did most.

| Imp Lord (Kulzar, seeds 7000 on) | fell | his fall took |
|---|---|---|
| before | 80% | 81 s |
| four imps at most, two at a time, health 420 | 77% | 62 s |
| stands at 85, portals at 90 every 7 s | 70% | 58 s |
| the same, four imps at most, two at a time | 70% | 50 s |
| stands at 75, portals at 80 every 8 s, health 420, golems rarer | 61% | 43 s |
| **stands at 75, portals at 80 every 8 s, health 420, four imps, two at a time** | 58% | 37 s |
| the same, bolts every 3.2 s (2.6) | 58% | 38 s |
| the same, fewer obsidian golems in the waves | 58% | 39 s |
| the same, two bolts a fan (neither aimed at the hero, so not taken) | 51% | 40 s |

| Bog Witch (Sazkara, seeds 7000 on) | fell | her fall took |
|---|---|---|
| before | 90% | 76 s |
| stands at 80, health 440, two raised at a time (three enraged), five at most | 71% | 43 s |
| **the same, four at most, every 7.5 s, bolts of 10 every 2.8 s** | 60% | 48 s |

Seeds 8000 on, not used for choosing: the Imp Lord 82% to 57%, the Bog Witch 84% to 54%. Bosses a run went from 1.44 to 1.83
in Kulzar and from 1.10 to 1.37 in Sazkara. Without gear the Imp Lord still ends 73% of the runs that meet him.

## Weapons

`--realms all --minutes 9`, no gear, seeds 7000 to 7029: 150 runs a weapon and bot, as in the last report, whose means over all
weapons are 0.93 (duel) and 0.65 (kite). Bosses a run (standard error).

| weapon | duel | kite |
|---|---|---|
| Chain Flail, before | 0.71 (0.04) | 0.51 (0.04) |
| damage 22 | 0.87 (0.04) | 0.59 (0.04) |
| damage 24 | 0.76 (0.04) | 0.56 (0.04) |
| **damage 21, reach 32, as many turns a second** | 0.97 (0.04) | 0.61 (0.04) |
| Shield and Mace, before | 0.82 (0.03) | 0.49 (0.04) |
| damage 16 | 0.92 (0.03) | 0.45 (0.04) |
| **damage 15, reach 26** | 0.96 (0.03) | 0.59 (0.04) |

The Shield and Mace came up in a table of all 18 weapons with the new flail and bosses (10 seeds a realm, 100 runs a weapon),
where it was the lowest with both bots together (0.80 and 0.36, against means of 1.04 and 0.69).

Left alone: the Longsword and the Flame Tome are low on the move (0.40 and 0.46 in that table) but near the mean up close (1.00
and 0.98); the Dragon Whistle is the other way round (0.76 and 0.92). Each has a way of playing that suits it.
