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
