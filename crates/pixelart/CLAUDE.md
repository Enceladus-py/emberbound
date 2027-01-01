# emberbound_pixelart

Every sprite and the pixel font, drawn in code (no deps, engine-free). Check: `scripts/check.sh pixelart`.

- `sprite_id.rs`: `SpriteId`, the name of every sprite, and `SpriteId::ALL`. A new sprite adds a variant here and its drawing in `sheets/`.
- `lib.rs`: `SpriteSheet`, `sheet(id)`, dyes and outfits (`dyed_sheet`, `outfit_sheet`). `icons.rs`: gear, UI, pad and boon glyph enums. `hud.rs`: portraits, cooldown sweep, charge ring.
- `sheets/`: one file per subject. Heroes (8 directions each): `tamrin.rs`, `evrenya.rs`, `odhan.rs`, `taskurt.rs`, `tozgun.rs`, `yildra.rs`, each with `<hero>/outfits.rs` (skins); `hero.rs` maps looks. Also `monsters.rs`, `dragons.rs`, `companion.rs`, realm boss files, `tiles.rs`, `props.rs`, `effects.rs`, `projectiles.rs`, `glyphs/`, `ui_icons.rs`, `pad.rs`, `portrait.rs`.
- `sculpt.rs`: creatures posed once in 3D (balls, limbs, fins, dots) and drawn from all eight sides, frame by frame; `sheets/companion.rs`, `sheets/dragons.rs`, `sheets/brutes.rs`, `sheets/summoners.rs`, `sheets/sentinels.rs` and `sheets/serpents.rs` use it. New turning creatures should too (list a boss in `sheets::turns_as_boss`).
- `sheets/deeds.rs`: every hero's dash, flinch and fall (`HeroDeed…`, frames named by `Deed`), posed from their own layers; a new hero or weapon look needs its `deeds`.
- `canvas.rs` (RGBA surface, ASCII-art loader), `palette.rs` (the 32 shared colours: use these), `font.rs`, `fire.rs` (menu bonfire).
- Tests (`tests.rs`, `tests/`): frames not empty, outlines, every look distinct. Art direction: `docs/art.md`.
- `sheets/folk.rs`: the camp's people, 8 directions: bodies drawn by hand, arms and tools posed in 3D.
- `examples/icon.rs`: the web version's and the iOS app's icons, drawn from the Android app's vector files (96 pixels of two units a side, the middle 64 seen) as Trunk builds the page.
