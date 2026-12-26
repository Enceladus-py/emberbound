# A dragon that played the game by itself (2026-12-26)

From play: in a first run the dragon grew so strong that the hero never had to strike, and bosses fell in about
two seconds.

**Why.** Every source of the dragon's strength multiplies the others: its stage, the meals, the kut and their
synergy. A boss had only what the clock gives it, some 1,230 health for the first one.

**The change.** Foes keep up with a hero far ahead of a usual run (`rivals` in `director.ron`), and a boss takes half
of a breath that fights alone (`alone` in `dragons.ron`). See "Foes keep up, and a dragon is a partner" in
`docs/systems.md`.

**A dragon stacked with kut**, first boss of Emberwood, seconds until it falls (seeds 1-3,
`scenarios/dragon_fights_alone.ron` and the same with the hero striking):

| | before | after |
|---|---|---|
| the hero stands and watches | 2.5 - 3.2 | 23.5 - 37.7 |
| the hero fights too | 2.5 - 3.7 | 15.0 - 26.0 |

**Ordinary runs**, 20 runs a row of at most 9 minutes, Emberwood, the same seeds before and after:

| bots | length (s) | bosses slain | first boss, median (s) |
|---|---|---|---|
| kite, first card | 254 / 253 | 0.00 / 0.00 | 81 / 81 |
| duel, first card | 356 / 391 | 0.40 / 0.55 | 27 / 31 |
| duel, legendary gear and the Forge's Ember branch | 442 / 402 | 0.65 / 0.45 | 24 / 26 |
| duel, dragon kut first, never dies | - | 1.00 / 1.00 | 24 / 29 |
| never strikes, dragon kut first, never dies | - | 0.65 / 0.35 | 137 / 210 or more |

`Director::hero_ahead` stays at 1.0 to 1.2 for ordinary runs, so they meet the old numbers; it reached 4.4 in the
luckiest dragon run. Twenty runs a row are few: only the large differences mean anything. Later realms were not
compared run by run.
