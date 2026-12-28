# Answers for the stores' forms

Drafted from what the code does today. Look at the live forms when filling them in: their questions change. If ads,
purchases or cloud saves are added (#76, #77), all of this and the privacy policy change first.

## Google Play: Data safety

| Question | Answer | Why |
|---|---|---|
| Does the app collect or share any of the required user data types? | Yes, collects | Google counts data as collected when it leaves the device, and the play stats of a player who shares them do |
| Which types? | App activity: App interactions, and Other actions | What happened in play. No ID goes with it, and the receiver never reads the sender's address |
| Shared with others? | No | Cloudflare only stores it for us, which Google does not count as sharing |
| Processed ephemerally? | No | Kept for 12 months |
| Required or optional? | Optional | Off until the player says yes |
| Why? | Analytics | To balance the game |
| Encrypted in transit? | Yes | HTTPS only |
| Can users ask for their data to be deleted? | No | Nothing in it says whose it is. The policy says so |
| Privacy policy | `https://enceladus-py.github.io/emberbound/privacy.html` ([README](README.md)) | It must be a public web page, not a PDF, and linked **inside the app** too: Settings does so |
| Account creation | None | |

An app built without the repository's `STATS_URL` sends nothing and never asks.

## Google Play: other declarations

| | |
|---|---|
| Ads | No |
| App access | Everything is open without an account |
| Category | Game, Role Playing |
| Target audience | The owner's choice. 13 and over keeps the app out of the extra rules for children's apps |
| Contact email | Needed, and shown on the page: alazdragonbond@gmail.com, as in the policy and under *Contact us* in Settings (`privacy::CONTACT`) |

## App Store: App Privacy (when iOS comes, #75)

Usage Data: Product Interaction. Used for Analytics; not linked to the user; not used for tracking.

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
| Purchases | None |
