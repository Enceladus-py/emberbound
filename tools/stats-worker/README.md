# Play stats receiver

A Cloudflare Worker that keeps the play stats players choose to share (#71).
The game sends a batch now and then, only for a player who turned "Share
play stats" on in Settings. A batch holds what happened in the game (runs,
falls, gold, purchases) and the game's version; no player, device or install
ID. The Worker never reads or keeps the sender's address. Batches older than
12 months are deleted once a day, as the privacy policy says.

Each night the `Play stats` workflow (`.github/workflows/stats.yml`) fetches
the day before and writes its totals (run length, first-boss wins by realm,
when and to what players fall, purchases, the tutorial) to the job summary,
with `crates/stats`.

## Deploy (once)

In this folder, with Node installed and a Cloudflare account:

1. `npx wrangler login`
2. `npx wrangler d1 create alaz-stats`, and paste the `database_id` it
   prints into `wrangler.toml`.
3. `npx wrangler d1 execute alaz-stats --remote --file=schema.sql`
4. `npx wrangler secret put EXPORT_TOKEN`, and type a long random token
   (at least 16 characters; `openssl rand -hex 24` makes one).
5. `npx wrangler deploy`. It prints the Worker's address, such as
   `https://alaz-stats.<you>.workers.dev`.

Then in GitHub, under the repository's Settings > Secrets and variables >
Actions:

- Variables: `STATS_URL` = the Worker's address with `/v1/batch` on the end,
  e.g. `https://alaz-stats.<you>.workers.dev/v1/batch`. The next web build
  sends to it; while it is empty the game sends nothing.
- Secrets: `STATS_EXPORT_TOKEN` = the token from step 4. The nightly
  totals start the next night (or run the workflow by hand).

## By hand

    curl -H "Authorization: Bearer $TOKEN" "https://alaz-stats.<you>.workers.dev/v1/day?d=2026-12-21" > day.ndjson
    cargo run -p emberbound_stats -- day.ndjson
