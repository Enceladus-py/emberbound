# Alazar: Dragon of Embers

A pixel-art dragon action RPG that runs in the browser, written in Rust with
[Bevy](https://bevyengine.org) and compiled to WebAssembly.

*Alaz* is Turkish for "flame". You are Tamrin, last of the Alazar ("those of
the flame"), bonded to a hatchling dragon called Kivo. Cut through the
monsters of a procedurally generated valley, gather their embers, choose kut
(blessings) as you level, and lure out and slay three elder dragons: Yosgar
the Moss Wyrm, Buzhan the Frost Drake and Kulhan the Ashen Tyrant. Four
harder realms with bosses of their own lie beyond Yarpak Woods.
Kivo grows up alongside you. Between runs you walk the Hearth camp, from
the fire to the dragon meadow, the bazaar and the old stones, and talk to its people: the Smith for the Forge's skill tree, the
Quartermaster for your gear, the Alchemist for potions, the Dragon keeper
for the dragon at your side, and the realm gate to set out; the stairs lead
down to the undercity, where you walk through a hall for each realm
you have opened and every foe you have beaten stands in stone. What
you pick shows in the camp (Settings has a Simple menu for the old grid).
Your best run is remembered and shown on the end screens (in the browser's
local storage on the web, in `emberbound-best-run.txt` natively).

Every sprite is drawn procedurally in code, and so is the pixel font (its
glyphs are compiled into a TrueType file at start-up), so the repository
contains no image or font files at all.

The game speaks English and Turkish. Every name and line of text lives in
one lexicon (`crates/domain/src/lexicon`); the names are invented words built
from Turkic roots, listed with their meanings in [docs/naming.md](docs/naming.md).
It starts in the device's language (English when that is neither), until the
player picks one in Settings. For testing, `?lang=tr` in the page URL (or
`EMBERBOUND_LANG=tr` natively) plays in Turkish without touching the save.

The repository and crates keep their original `emberbound` names, and so do
the save keys, so existing saves still load.

## Controls

| Action | Keys |
|---|---|
| Move | `WASD` / arrow keys |
| Attack | `Space` / `J` / left click (hold) |
| Aim | The mouse, while you use it; otherwise it turns to the nearest enemy in reach, or where you face |
| Special move: the hero's signature, such as the Warrior's dash or the Ranger's Volley Roll (brief invulnerability) | `Shift` / `K` |
| Pick a kut | `1` `2` `3` |
| Pause / resume | `Esc` / `P` (`Enter` also resumes) |
| Open / close the large map | `M` |
| Start / restart | `Enter` |

### On a phone or tablet

Hold the device in landscape. The first tap goes fullscreen where the
browser allows it.

| Action | Touch |
|---|---|
| Move | Thumb anywhere on the left side (a stick appears under it and stays put until you lift) |
| Attack | Hold anywhere on the right side (an attack stick appears under it and stays put); slide away from its centre to aim. Its button shows the weapon in hand |
| Special move | The small button beside it, showing the hero's move |
| Pick a kut | Tap a card |
| Resume | Tap (the run pauses itself when you switch apps or tabs) |
| Start / restart | Tap |

## Kut (boons)

Gaining a level offers three kut, blessings for the rest of the run: every level at first, later every
third, when the one you pick counts twice (the levels between make you a little stronger). They come in three rarities, and the
rarer ones change how a run plays rather than just its numbers:

- **Common** (grey): steady upgrades such as Whetted Edge (+25% attack
  damage), Scalemail (+2 armor), Thornhide (monsters that touch you get hurt)
  or Ember Tithe (+25% experience).
- **Rare** (frost): Ember Wake (your special move leaves a trail of fire, or
  rings you with it if you cast in place), Sanguine Edge (critical hits heal),
  Twin Flame (Kivo's bolts pierce), Wildfire (slain monsters burst into fire
  bolts), Last Stand (stronger and faster when wounded) and more.
- **Legendary** (gold, smouldering frame): Crescent Wave (every third swing
  hurls a piercing crescent of light), Phoenix Feather (survive one fatal
  blow in a burst of flame) and Molten Heart (huge damage, but it is
  *cursed* and costs 30 max health).

Legendaries become likelier as you level. Most kut stack up to a limit;
the card shows how many you already have.

## What a run may hold

None of these needs an extra button or menu:

- **Riding your dragon**: once it has grown, run one way for a second and it carries you, fast,
  over trees, water and the horde. Then it rests a while.
- **The hunt**: between two bosses a pair of lairs stands open. One may ask you to hold its ground,
  another to beat a giant, another to catch a meal that runs away; the map shows which. Win one, stand by
  the morsel, and your dragon takes on that foe's power for the run. It holds two, and each pair makes a mix.
  Eating at one lair shuts the other, so choose; the next two open once a boss has fallen.
- **Items** are few and worth having: a cleared realm gives two to four. Its last boss always leaves a good
  one, and so does your first full list of objectives; those you finish after that pay more gold.
- **Perfect dodge**: turn a blow aside just as your special move begins, and time slows and your next
  strike lands harder.
- **Knocked into things**: throw a foe into a tree, a rock or another foe, and it is hurt and dazed.
- **Dragon duet**: strike the foe your dragon just ringed in gold, and it bursts over everything around.
- **The day wears on**: a run begins in the realm's own light, sees the sun go down and ends by moonlight. Clear the realm and dawn breaks.
- **The wishing tree**: a white birch hung with ribbons stands somewhere between two bosses. Tie one of its two ribbons for a gift with a price, until the next boss falls, or walk on.
- **Weather**: every few minutes something rolls in for half a minute, on you and your foes alike:
  lightning, a blizzard, a sandstorm, mist or a rain of embers. The marks on the ground say where to not stand.
  A wounded boss calls it down on the fight; lead it under the marks.
- **The goblin merchant**: may walk up with one ware. Stand beside them to buy it with the run's gold.
- **The grudge**: the monster that struck you down remembers you, and comes back in your next run,
  bigger and under a name of its own.
- **Lore scrolls**: the slain leave one now and then, a piece of the history of Alaz.

## Run it

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
trunk serve --release        # http://localhost:8080
```

A native window works too: `cargo run --release`. To build an APK for an Android phone, see
[docs/mobile.md](docs/mobile.md).

For play-testing, `--features cheats` adds debug keys (`G` embers, `H` smite
monsters, `N` smite the dragon, `T` heal, `B` take the next boon, `X` stress
scenario); see `src/cheats.rs`.

To measure performance, open a `cheats` build with `?debug` (natively,
`EMBERBOUND_DEBUG=1`) and press `X`: 300 monsters surround the hero and a
late run's boons are granted. Every 10 s the frame time's median, 95th and
99th percentile and worst frame are logged and shown in the bottom-left
corner.

```bash
cargo test -p emberbound_domain -p emberbound_pixelart   # engine-free, fast
```

## Deploy to GitHub Pages

1. Push this repository to GitHub (branch `main`).
2. In *Settings -> Pages*, set *Source* to **GitHub Actions**.
3. Every push to `main` runs `.github/workflows/deploy.yml`, which tests the
   domain, builds with Trunk and publishes `dist/`.

The build uses relative URLs, so it works under `https://<user>.github.io/<repo>/`.

## Reporting a rendering bug on a phone

If the game draws garbage on a phone, two things pin down the cause:

1. **The GPU.** Open the game with `?debug` at the end of the URL. The GPU,
   driver and graphics backend show in the bottom-left corner; take a
   screenshot. (Natively, run with `EMBERBOUND_DEBUG=1`.)
2. **The console.** On the phone, turn on *Developer options → USB
   debugging* and connect it to a computer with Chrome. Open
   `chrome://inspect` on the computer, pick the game's tab under the phone
   and copy the console output (the game logs a `GPU: ...` line at start).
   Also open `chrome://gpu` on the phone and save the page.

Attach the screenshot, the console output and the `chrome://gpu` report to
the issue.

## Replaying a run

Every run starts from a seed. With `?debug` it is shown in the overlay and at
the bottom of the game-over and victory screens; players never see it. Add `?seed=<number>` to the
page URL (natively, `EMBERBOUND_SEED=<number>`) and every run starts from
that seed: the same world and the same random rolls. Gameplay randomness is
kept apart from cosmetic effects, so particles never change a run, and the
fight plays out in fixed steps, so the same seed and the same inputs give the
same run at any frame rate.

With `?debug` (natively `EMBERBOUND_DEBUG=1`) every run is recorded:
natively it is saved to `replays/` when it ends, and `F8` or `R` saves it at
any moment (the web downloads the file). Play it back, and check it ends in the
same state, with:

```bash
cargo run --release --bin sim -- --replay replays/<file>.ron
```

`--until <step>` stops after that gameplay step and prints the state there.

## Simulating runs

`sim` plays a script of commands with no window, as fast as the CPU allows,
and prints what happened as JSON lines: every analytics event, state dumps,
and a final state hash.

```bash
cargo run --release --bin sim -- scripts/ten_minutes.ron --seed 7 --dump every:3600
```

A script is a RON list of commands (`Hold`, `Wait`, `ChooseBoon`, `Heal`,
`SpawnHorde`, ...; see `crates/domain/src/command.rs`). `--ticks N` stops after
N gameplay steps (60 per second of game time), and `-` reads the script from
stdin. The same script and seed always give the same hash.

`scenarios/` holds fixed situations with expected results (the first minute's
pacing, the stress horde, a dragon fight). `cargo test` plays them all, and
so does `cargo run --release --bin sim -- --check`.

## Architecture

The code is organised by bounded context, and dependencies point inwards: the
engine depends on the rules, never the reverse.

```
                 emberbound (app)           composition root: GameplayPlugins + PresentationPlugins,
                                            input adapter, run session, command handler
                        |
     +---------+--------+--------+---------+
   world    combat    monsters    ui         one Bevy plugin per bounded context
     +---------+--------+--------+---------+   (they never depend on each other)
                        |
                      core                   shared kernel: states, sets, components,
                     /    \                  messages, resources, sprite library
               domain      pixelart          pure Rust, no engine
```

| Crate | Role |
|---|---|
| `crates/domain` | The rules: combat maths, XP and boons, the bestiary, the encounter director, companion growth, valley generation. No dependencies; randomness is a port (`RandomSource`). |
| `crates/simharness` | Plays a game step by step and checks what came of it; knows nothing of this game. |
| `crates/pixelart` | Every sprite, authored as palette-indexed grids and rasterised to RGBA. No dependencies. |
| `crates/core` | The contract the gameplay crates cooperate through, and the adapters for the domain's ports (`GameRng`) and the art (`SpriteLibrary`). |
| `crates/world` | Camera, tile map, the hero, movement and terrain collision. |
| `crates/combat` | Sword, projectiles, damage resolution, loot, the dragon companion. |
| `crates/monsters` | Drives the domain's director; monster and dragon AI. |
| `crates/ui` | HUD, screens, announcements, damage numbers and effects. |
| `src/` | Wires everything together as two plugin groups, `GameplayPlugins` (runs headless: `emberbound::headless_app(seed)`) and `PresentationPlugins`; turns devices into commands; owns the life cycle of a run. |

Gameplay crates talk only through messages (`DamageRequest`, `ActorDied`,
`SpawnProjectile`, ...) and components defined in `core`, and read input as a
device-independent `PlayerIntent` rather than key codes.

## License

Copyright (c) 2026 Berat Dalsuna. All rights reserved: the code is here to be read, not reused. See [LICENSE](LICENSE).

The open-source software inside the game keeps its own licences:
[docs/licences/third-party.txt](docs/licences/third-party.txt), also shown in the game under Settings.
