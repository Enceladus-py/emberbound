# How the art is made

Every sprite, tile, glyph and the pixel font are drawn in code, in
`crates/pixelart`. This note records why they stay that way (#341).

## The question

Would it be simpler to keep the sprites as image files (PNG sheets) and load
them, instead of drawing them in code?

## What drawing in code costs today

Measured on 2026-12-20:

- **No build-time cost.** Nothing is generated while compiling. The sprites
  are drawn once when the game starts.
- **Start-up:** all 231 sheets, 749 frames and about 426,000 pixels are
  drawn in about 21 ms natively (a few times that in the browser), once.
- **Download:** the same pixels as compressed image data would be about
  70 KB; the drawing code is of the same order, so the page would not get
  smaller.

## Why the art stays in code

- Most sprites are already written as pixel grids (`art(rows)` with a
  one-letter palette), which read like an image file in text: a change
  shows line by line in a pull request.
- Code gives what files cannot without a second tool: one palette shared
  by every sheet, realm looks drawn from the same shapes in other colours,
  dyes (the Shop's looks) and outlines added in one place, and tests that
  pin the art (`the_woods_ground_is_unchanged`) or check a look (Kulzar's
  basalt is darker than grass).
- The 3D view builds its voxel models from these same pixels at run time,
  so a file loader would still hand pixels to the same code.
- Image files would add asset loading on the web (a frame or more before a
  sprite exists), and the game would no longer start fully drawn.

## Creatures seen from every side

The heroes are drawn by hand in eight facings. The dragon friends, the
elder dragons, the charging bosses (`sheets/brutes.rs`), the summoner bosses
(`sheets/summoners.rs`), the sentinels (`sheets/sentinels.rs`) and the great
serpents (`sheets/serpents.rs`) are
sculpted instead (`crates/pixelart/src/sculpt.rs`): each is posed once out of
balls, limbs, fins and single pixels, and drawn from every side in flat
palette colours, so a new frame is a new pose rather than eight new
pictures. A facing holds six frames of moving and two of breath
(a boss's: rearing up, then striking or calling; `pixelart::cycle` says how many go
round). In the game a `Heading` turns a
figure through the facings between, and `SpriteLibrary::face` shows them,
holding a deed's frame while it is given one. In 3D a big figure's sheet is
16 to 33 MB of models, so `view3d` lets go of those not seen for a while: look
at the size before adding frames or sides to a boss.

What a hero does now and then, a dash, a flinch and a fall (`HeroDeed…`,
`crates/pixelart/src/sheets/deeds.rs`), is posed from the hero's own hand-drawn
layers and then leaned, sunk or laid down, so every weapon and outfit moves
alike without being drawn again.

Where a horde or a tree covers the hero in a run, they show through it in
their own colours with a golden rim (`crates/view3d/src/through.rs`).

The camp's people (`sheets/folk.rs`) stand between the two: bodies drawn by hand
from five sides and mirrored for the rest, with arms and tools posed in 3D over
them.

## Looking at the art

`cargo run -p emberbound_pixelart --example preview -- out.bmp [all|actors|dragons|friends|elders|brutes|summoners|sentinels|serpents|camp|forge|world|scene|glyphs]`
writes a contact sheet of every sprite (or a group), so the art can be
looked at without running the game. The Screenshots workflow shows it in
play.

The web page's loading screen (`index.html`, #438) shows a few of the same
sprites before the game has arrived, so they and the pixel font are written
into the page: after changing one of them, run
`cargo run -p emberbound_pixelart --example loading -- index.html` (a test
fails while the page is behind). Its bar follows the download against the
size `scripts/stamp-wasm-size.sh` writes into the page after a build, and the
game says when it has begun to draw (`src/loading.rs`).

## If hand-drawn art arrives

A sheet drawn elsewhere can come in as a pixel grid (one character per
palette colour) in the same files, and keeps every benefit above. If a
large painted set ever arrives that does not fit the palette, that is the
time to add an image loader for it alone.
