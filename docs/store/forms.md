# Answers for the stores' forms

Drafted from what the code does today. Look at the live forms when filling them in: their questions change. If ads,
purchases or cloud saves are added (#76, #77), all of this and the privacy policy change first.

## Google Play: Data safety

| Question | Answer | Why |
|---|---|---|
| Does the app collect or share any of the required user data types? | Yes, collects | Google counts data as collected when it leaves the device, and the play stats of a player who shares them do |
| Which types? | App activity: App interactions, and Other actions. Personal info: User IDs | What happened in play, with no ID but a random key that changes every day. Who joins the day's ranking also sends a name the game made up and a key drawn for that day: not tied to an account or a person, but it marks a player's result, so it is declared to be safe. The receiver never reads the sender's address |
| Shared with others? | No | Cloudflare only stores it for us, which Google does not count as sharing. The ranking shows a result to other players because its player pressed Join for just that |
| Processed ephemerally? | No | Play stats are kept for 12 months, the ranking about three days |
| Required or optional? | Optional | The stats are off until the player says yes, and no result is sent before the player joins the ranking. Opening its screen sends the day and the number of open realms, and the day's key of who joined; the day after, the game asks with that key which place they came in, to pay it |
| Why? | Analytics (the stats); App functionality (the ranking) | To balance the game; to show the day's best runs and pay the first ten in the game's own gold |
| Encrypted in transit? | Yes | HTTPS only |
| Can users ask for their data to be deleted? | Yes | *Settings*, *About*, *Delete my data* deletes the play stats and the ranking's results from the server. The address the form asks for is the policy's page, whose second section says how. Stats from versions before 2 January 2027 carry no key and go when their 12 months are up |
| Privacy policy | `https://enceladus-py.github.io/emberbound/privacy.html` ([README](README.md)) | It must be a public web page, not a PDF, and linked **inside the app** too: Settings does so |
| Account creation | None | |

**With Google Play Games** (`mobile/android/games-ids.xml` turns it on), what Google's library collects
counts as the app's ([Google's list](https://developer.android.com/games/pgs/data-collection)): add *Personal info: User
IDs* (the player's gamer name and picture), *App activity: Other actions* (achievements), and *App info and performance:
Diagnostics*, for App functionality and Analytics. Optional, as the library starts only for a player who links the game.
Encrypted in transit. Players delete it in their Play Games profile. It is no account of the game's own, so *Account
creation* stays *None*.

An app built without the repository's `STATS_URL` sends nothing, never asks, and has no ranking to show.

## Google Play: other declarations

| | |
|---|---|
| Ads | No |
| App access | Everything is open without an account |
| Category | Game, Role Playing |
| Target audience | The owner's choice. 13 and over keeps the app out of the extra rules for children's apps |
| Contact email | Needed, and shown on the page: alazdragonbond@gmail.com, as in the policy and under *About* in Settings (`privacy::CONTACT`) |

## App Store: App Privacy (when iOS comes, #75)

Usage Data: Product Interaction, for Analytics. Identifiers: User ID (the ranking's made-up name and the day's key), and
User Content: Gameplay Content (the result shown there), for App Functionality. None linked to the user; none used for
tracking. Game Center adds nothing: what a player who links it shares goes to Apple, and we receive none of it.

## Age rating (both stores)

| Question | Answer |
|---|---|
| Violence | Fantasy violence: a pixel-art hero fights monsters with swords, bows and fire. The slain vanish in a puff |
| Blood, gore | None drawn. Some names speak of blood ("Blood Pact") |
| Fear | Mild: skeletal masks, wraiths, boss fights |
| Sexual content, nudity, bad language | None |
| Drugs, alcohol, tobacco | None. The camp's alchemist sells magic potions |
| Gambling, loot boxes | None. Chests are found in play or bought with gold from play, never with money |
| Players talking or sharing with each other | None. The Share button opens the phone's own share sheet. The day's ranking shows other players' points under names the game makes up: nobody can type one. Who links Google Play Games or Game Center shows achievements to others as they have set it there |
| Purchases | None |
