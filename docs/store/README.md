# The store page

Everything the Google Play page needs, and most of what the App Store will (#78). Nothing here is published by itself.

| File | What it is |
|---|---|
| `en-US/`, `tr-TR/` | Name, short and full description; `keywords.txt` is for the App Store only |
| [privacy-policy.md](privacy-policy.md), [privacy-policy-tr.md](privacy-policy-tr.md) | Privacy policy, a draft until the contact email is filled in |
| [forms.md](forms.md) | Answers for the data, age-rating and other forms |
| [trailer.md](trailer.md) | Shot list for a video |

`crates/domain/tests/store_page.rs` checks the texts against the stores' limits.

## Pictures

The repository keeps no image files; this draws them into `target/store/`:

```bash
scripts/store.sh              # icon, banner, and the eight screenshots in both languages
scripts/store.sh 2868x1320    # the screenshots at another size
```

| Picture | Google Play asks for | Made at |
|---|---|---|
| `icon-512.png` | 512x512 PNG, at most 1 MB | 512x512 |
| `banner.png` | "Feature graphic", 1024x500, no transparency | 1024x500 |
| `en/`, `tr/` | Phone: 2 to 8, sides 320 to 3840 px; for a game to be recommended, at least three at 1920x1080 | 1920x1080 |

The same screenshots do for tablets there (16:9, sides of at least 1080 px). The App Store wants landscape 2868x1320
(6.9-inch iPhone) and 2752x2064 (13-inch iPad). These sizes were read on the stores' help pages in December 2026.

## Still to decide or do (the owner)

- The contact email: the one blank left in both privacy policies. Take out their "Draft" line too, and set the date. The next web build then puts the policy up beside the game
  (`https://enceladus-py.github.io/emberbound/privacy.html`, `privacy-tr.html`) and Settings links to it; while a blank is
  left, neither happens. To look at the pages before: `cargo run -p emberbound_domain --example privacy -- target/privacy --draft`.
- Deploy the stats receiver again (`npx wrangler deploy` in `tools/stats-worker`), so it deletes stats older than the
  12 months the policy promises. Before the policy goes up.
- On iOS Settings has no link to the policy yet (`share::open_page` does nothing there), which the App Store asks for.
- The app's ID, final with the first upload (#74), and a Google Play developer account.
