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

## Looking at the art

`cargo run -p emberbound_pixelart --example preview -- out.bmp [all|actors|dragons|camp|forge|world|scene|glyphs]`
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
