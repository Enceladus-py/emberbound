# Monetization plan

How Alaz: Dragon Bond can earn on mobile without selling power, and what is
already in the code. Written 2026-12-20. Nothing here signs up for, connects
or configures a store, payment provider, ad network or analytics service:
each of those waits for a decision (see "Open questions").

## Principles

- **Never pay to win.** Real money buys time-savers, cosmetics and
  convenience, never a stronger hero than a free player can earn. The
  `Store` port (`crates/domain/src/ports.rs`) already says so.
- **Free players finish the game.** Every hero, weapon, dragon, realm and
  Forge rank stays earnable with gold from play.
- **Ads are opt-in only.** A rewarded ad is offered as a choice ("watch to
  revive"), never forced between runs. No interstitials, no banners in a
  fight.
- **Show exactly what a purchase gives.** No loot boxes bought with real
  money or with a currency bought with real money.
- **Mobile first.** The web build stays a free demo with no store
  (`NoStore`).

## What players can buy

| product | price band | what it gives | kind |
|---|---|---|---|
| Wyrmwarden's Pact | one-time, mid (about the price of a small premium game) | +25% gold from every run for good, a hero look of its own, no ads | non-consumable |
| Dragon Scales, small / medium / large packs | low / mid / high | Scales, the premium currency (`Profile::scales`) | consumable |
| Starter bundle | low, offered once after the first boss falls | a pack of Scales and one rare item of gear the player picks | one-time |

Scales buy only cosmetics and convenience:

- **Looks**: hero looks, dragon friend colours, dash trails and the Hearth's
  fire colour.
- **Convenience**: a second free revive in a run (the first revive costs gold,
  as today), re-rolling a boon offer once a run, an extra daily-challenge
  attempt that counts towards the day's best.

## Rewarded ads (opt-in)

| where | reward | cap |
|---|---|---|
| Death screen | revive without paying gold | once a run |
| End screen | double the run's gold | once a run |
| Daily challenge | one more attempt at today's daily | once a day |
| Main menu | a free chest of gold, every 4 hours | 6 a day |

Wyrmwarden's Pact owners get each of these rewards without the ad.

## Retention, which makes the rest work

- **Daily challenge** (#286): one shared run a day with a streak. Done.
- **Flow** (#72): a beatable first boss, a gentler opening and a breather
  for a hurt hero, so new players stay. In progress.
- **Achievements and gear**: already in. Later: weekly challenge, seasonal
  events with their own looks, and a shared leaderboard for the daily (needs
  a server).

## What is in the code today

- `Store` port with `purchase(product)` and `show_rewarded_ad()`, and
  `NoStore` for the web (`crates/domain/src/ports.rs`).
- `Profile::scales`, the premium currency, saved with the profile. The
  daily challenge pays 5 Scales for the day's first run and 15 more on every
  seventh day in a row (`crates/domain/src/looks.rs`).
- Looks: seven dyes for a hero's cloth (20 to 45 Scales), bought once and
  worn on any look, each hero's own and each skin keeping its own pick
  (`Wardrobe` in the profile). The dye redraws the hero's sprites
  everywhere, the 3D view included; how each skin takes a dye is
  `crates/pixelart/src/sheets/skin_dyes.rs`.
- The Shop screen, from the main menu: the dyes, the Scales held, and the
  real-money products reading "On mobile soon" while the store is `NoStore`.
- Gold economy, revive for gold, the Forge, gear, the daily challenge.

## Next steps in code (no accounts needed)

1. More looks: dragon friend colours, dash trails and the Hearth's fire.
2. Real-money rows in the Shop that call `Store::purchase` once a store
   adapter exists (#266).
3. The rewarded-ad offers on the death and end screens, behind the `Store`
   port, hidden where the store says ads are unavailable.

## Open questions for the owner

1. Which stores first: Google Play, the App Store, or both (#73, #266)?
2. Which ad network, if any (for example AdMob), and whether to show ads at
   all or rely on purchases.
3. Prices in each band, and which regions launch first.
4. Whether play stats (#250) may count purchases and ad views, which needs
   a privacy policy that says so (#78).
5. Whether the Wyrmwarden's Pact should also remove the gold cost of the
   first revive.
