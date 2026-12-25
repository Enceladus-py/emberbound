# Answers for the stores' forms

Drafted from what the code does today. Look at the live forms when filling them in: their questions change. If ads,
purchases or cloud saves are added (#76, #77), all of this and the privacy policy change first.

## Google Play: Data safety

| Question | Answer | Why |
|---|---|---|
| Does the app collect or share any of the required user data types? | No | The app has no internet permission. Google counts data as collected when it leaves the device; the save and the play stats stay on it |
| Privacy policy | The page's address, once it is up | Asked for even when nothing is collected. It must be a public web page, not a PDF, and linked **inside the app** too, which is still to be built |
| Account creation | None | |

The browser version's opt-in play stats are no part of the Android app, so they are in the privacy policy and not here.

## Google Play: other declarations

| | |
|---|---|
| Ads | No |
| App access | Everything is open without an account |
| Category | Game, Role Playing |
| Target audience | The owner's choice. 13 and over keeps the app out of the extra rules for children's apps |
| Contact email | Needed, and shown on the page |

## App Store: App Privacy (when iOS comes, #75)

Data Not Collected, as long as the iOS app sends nothing either.

## Age rating (both stores)

| Question | Answer |
|---|---|
| Violence | Fantasy violence: a pixel-art hero fights monsters with swords, bows and fire. The slain vanish in a puff |
| Blood, gore | None drawn. Some names speak of blood ("Blood Pact") |
| Fear | Mild: skeletal masks, wraiths, boss fights |
| Sexual content, nudity, bad language | None |
| Drugs, alcohol, tobacco | None. The camp's alchemist sells magic potions |
| Gambling, loot boxes | None. Chests are found in play or bought with gold from play, never with money |
| Players talking or sharing with each other | None. The Share button opens the phone's own share sheet |
| Purchases | None. The shop shows rows for real-money items as "On mobile soon" |

**Before release:** hide those "On mobile soon" rows, or build the purchases (#76). A shop that shows what cannot be
bought is likely to be asked about in review.
