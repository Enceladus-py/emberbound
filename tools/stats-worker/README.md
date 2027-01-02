# Play stats receiver and the day's ranking

A Cloudflare Worker that keeps the play stats players choose to share (#71).
The game sends a batch now and then, only for a player who turned "Share
play stats" on in Settings. A batch holds what happened in the game (runs,
falls, gold, purchases), the game's version and a random key the device drew for
that day alone; no player, device or install ID. The device remembers its keys,
and a player who deletes their data has it send them (`erase`): the Worker then
deletes the batches that came with them. Nothing else uses the keys, and the
nightly export leaves them out. The Worker never reads or keeps the sender's
address. Batches older than 12 months are deleted once a day, as the privacy
policy says.

Each night the `Play stats` workflow (`.github/workflows/stats.yml`) fetches
the day before and writes its totals (run length, first-boss wins by realm,
when and to what players fall, purchases, the tutorial) to the job summary,
with `crates/stats`.

The same Worker keeps the day's ranking (`src/daily.js`): for each player who
joined, their best run of the day under a name the game made up, with a key
their device drew for that day alone. The day after, the game asks with that
key which place its player came in, and pays the first ten in gold by itself
(`assets/data/ranking.ron`); the server only names the day before's first, who
wears a crown for a day. Rows go after about three days. Points are
reckoned by the game and only checked here to be possible, so someone who
writes requests by hand can still post a made-up result: if that becomes a
nuisance, the next step is to send the run's replay and play it over.

Tests: `node --test` in this folder (Node 22.5 or newer, nothing to install).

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

## Update a Worker that is already up

After a change to `schema.sql` or `src/`, in this folder:

0. Only for a database from before 2027-01-02, once:
   `npx wrangler d1 execute alaz-stats --remote --file=upgrade-1-keys.sql`
1. `npx wrangler d1 execute alaz-stats --remote --file=schema.sql`
   (only adds what is missing; what is there stays).
2. `npx wrangler deploy`

In this order: the Worker from before runs on with the new column. A game that
sends something new is released after the Worker that knows it.

To see that the ranking answers (`players 0` on a quiet day):

    curl -d '{"schema":1,"ask":"look","day":0,"league":1}' "https://alaz-stats.<you>.workers.dev/v1/daily"

## By hand

    curl -H "Authorization: Bearer $TOKEN" "https://alaz-stats.<you>.workers.dev/v1/day?d=2026-12-21" > day.ndjson
    cargo run -p emberbound_stats -- day.ndjson
