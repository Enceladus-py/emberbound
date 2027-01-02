// The day's ranking: each player's best run of the day, of those who joined,
// among the players who have as many realms open (their league).
//
// POST /v1/daily  A request of the game (`ranking::Request` in crates/domain),
//                 as JSON in a plain-text body, answered in plain lines
//                 (`ranking::Standings`):
//   look   how the league stands, and where the one with `key` is, if given
//   send   keeps the better of this result and the one `key` has, its name
//          and its league
//   leave  takes the result of `key` off
//   erase  deletes the play stats that came with any of `keys` (index.js), and
//          is answered with "erased" alone
//
// The day after, the game looks at the day that is over with that day's key,
// and pays its player for the place they came in. So a day's rows stay for two
// days more.
//
// A row is a day, a key the device drew for that day alone, a name the game
// made (three numbers, never typed words), the league, the points, the realm
// and the time. The sender's address is never read or kept, and rows are
// deleted after three days.
//
// The game reckons the points (assets/data/ranking.ron). They are not proven
// here, only checked to be possible for what the run is said to have done.

const MAX_BODY = 4096;
// How many keys one request to erase may hold; the game asks again for more.
const MOST_KEYS = 100;
const DAY_SECONDS = 86_400;
// Days count from 2026-01-01 UTC, day 0 (`daily::EPOCH_DAY`).
const EPOCH_DAY = 20_454;
// A run begun before midnight may be sent this long after it.
const LATE_SECONDS = 3 * 3600;
// How many rows a look shows.
const TOP = 10;

// What no run reaches.
const MOST = { points: 999_999, kills: 99_999, bosses: 60, objectives: 200, seconds: 6 * 3600 };
const MOST_LEAGUE = 20;
// Faster than any hero slays, over a whole run.
const MOST_KILLS_A_SECOND = 12;
// The first boss takes at least this long to come and fall, and each after it.
const LEAST_SECONDS_A_BOSS = 20;
const LEAST_SECONDS_AN_OBJECTIVE = 5;
// More than `ranking.ron` gives for a foe, a boss and an objective, and than
// its realms and trials make of them, with room for tuning.
const MOST_POINTS = { kills: 2, bosses: 300, objectives: 150 };
const MOST_SHARE = 20;

export const dayOf = (ms) => Math.floor(ms / 1000 / DAY_SECONDS) - EPOCH_DAY;

// A key the device drew: nobody else can name it.
export const isKey = (value) => typeof value === "string" && /^[0-9a-f]{32}$/.test(value);
const isCount = (value, most) => Number.isInteger(value) && value >= 0 && value <= most;

// The request, if `text` holds one; anything else is dropped.
export function parseAsk(text) {
  let ask;
  try {
    ask = JSON.parse(text);
  } catch {
    return null;
  }
  if (ask === null || typeof ask !== "object" || ask.schema !== 1) return null;
  const { ask: kind, day, league, key, keys } = ask;
  if (kind === "erase") {
    const some = Array.isArray(keys) && keys.length > 0 && keys.length <= MOST_KEYS;
    return some && keys.every(isKey) ? { kind, keys } : null;
  }
  if (!["look", "send", "leave"].includes(kind) || !isCount(day, 100_000)) return null;
  if (!isCount(league, MOST_LEAGUE) || league < 1) return null;
  const keyed = isKey(key);
  if (!keyed && (key !== undefined || kind !== "look")) return null;
  if (kind !== "send") return { kind, day, league, key: keyed ? key : null };
  const { name, realm, points, kills, bosses, objectives, seconds } = ask;
  const parts = typeof name === "string" && /^(\d{1,3})\.(\d{1,3})\.(\d{1,2})$/.exec(name);
  if (!parts || parts.slice(1, 3).some((word) => Number(word) > 255) || Number(parts[3]) < 1) return null;
  if (typeof realm !== "string" || !/^[a-z_]{1,24}$/.test(realm)) return null;
  const score = { points, kills, bosses, objectives, seconds };
  if (!Object.entries(MOST).every(([field, most]) => isCount(score[field], most))) return null;
  if (points < 1 || kills > 50 + seconds * MOST_KILLS_A_SECOND) return null;
  if (seconds < bosses * LEAST_SECONDS_A_BOSS || seconds < objectives * LEAST_SECONDS_AN_OBJECTIVE) return null;
  const worth = Object.entries(MOST_POINTS).reduce((sum, [field, most]) => sum + score[field] * most, 0);
  if (points > worth * MOST_SHARE) return null;
  return { kind, day, league, key, name, realm, score };
}

// Whether `day`'s run can have ended with `score` by now: it is the day's, or
// the day before's just after midnight, and the day is old enough for it.
export function isInTime(day, score, now) {
  const today = dayOf(now);
  const since = now / 1000 - (EPOCH_DAY + day) * DAY_SECONDS;
  const open = day === today || (day === today - 1 && since < DAY_SECONDS + LATE_SECONDS);
  // A device's clock may run a little ahead.
  return open && score.seconds <= since + 300;
}

// More points first, then the fewer seconds.
const BETTER = "(excluded.points > points OR (excluded.points = points AND excluded.seconds < seconds))";
const SEND = `
  INSERT INTO daily_runs (day, key, name, league, points, realm, seconds)
  VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
  ON CONFLICT (day, key) DO UPDATE SET
    name = excluded.name,
    league = excluded.league,
    realm = CASE WHEN ${BETTER} THEN excluded.realm ELSE realm END,
    seconds = CASE WHEN ${BETTER} THEN excluded.seconds ELSE seconds END,
    points = MAX(excluded.points, points)`;

// What came without a key, from games older than this, is nobody's to name.
const ERASE = "DELETE FROM batches WHERE key IN (SELECT value FROM json_each(?1))";

// How many days a day's rows stay after it.
export const KEPT_DAYS = 2;
export const DELETE_OLD_RUNS = "DELETE FROM daily_runs WHERE day < ?1";

// Who came first on a day, in every league: all of them on a tie. One look
// into the index a league, however many played.
const FIRSTS = `
  WITH RECURSIVE leagues (league) AS (
    SELECT 1 UNION ALL SELECT league + 1 FROM leagues WHERE league < ${MOST_LEAGUE}
  )
  SELECT run.league, run.name, run.points, run.realm, run.seconds
  FROM leagues CROSS JOIN daily_runs AS run INDEXED BY daily_runs_points
  WHERE run.day = ?1 AND run.league = leagues.league AND (run.points, run.seconds) = (
    SELECT points, seconds FROM daily_runs
    WHERE day = ?1 AND league = leagues.league ORDER BY points DESC, seconds LIMIT 1
  )
  LIMIT 100`;

export async function answerDaily(request, env, headers, now = Date.now()) {
  const reply = (body, status) =>
    new Response(body, {
      status,
      headers: { ...headers, "Content-Type": "text/plain;charset=UTF-8", "Cache-Control": "no-store" },
    });
  if (Number(request.headers.get("Content-Length") || "0") > MAX_BODY) return reply("too large", 413);
  const text = await request.text();
  if (text.length > MAX_BODY) return reply("too large", 413);
  const ask = parseAsk(text);
  if (!ask) return reply("not a request", 400);
  if (ask.kind === "erase") {
    await env.DB.prepare(ERASE).bind(JSON.stringify(ask.keys)).run();
    return reply("erased\n", 200);
  }
  if (ask.kind === "send") {
    if (!isInTime(ask.day, ask.score, now)) return reply("not today", 409);
    const { points, seconds } = ask.score;
    await env.DB.prepare(SEND)
      .bind(ask.day, ask.key, ask.name, ask.league, points, ask.realm, seconds)
      .run();
  } else if (ask.kind === "leave") {
    await env.DB.prepare("DELETE FROM daily_runs WHERE day = ?1 AND key = ?2").bind(ask.day, ask.key).run();
  }
  return reply(await standings(env.DB, ask), 200);
}

// How the league stands that day, as the game reads it.
async function standings(db, { day, league, key }) {
  const ahead = `SELECT COUNT(*) AS ahead FROM daily_runs
    WHERE day = ?1 AND league = ?2 AND (points > ?3 OR (points = ?3 AND seconds < ?4))`;
  const [{ players }, { results: top }, { results: firsts }, own] = await Promise.all([
    db.prepare("SELECT COUNT(*) AS players FROM daily_runs WHERE day = ?1 AND league = ?2").bind(day, league).first(),
    db
      .prepare(
        `SELECT name, points, realm, seconds FROM daily_runs
         WHERE day = ?1 AND league = ?2 ORDER BY points DESC, seconds, key LIMIT ${TOP}`,
      )
      .bind(day, league)
      .all(),
    db.prepare(FIRSTS).bind(day - 1).all(),
    key &&
      db
        .prepare("SELECT name, points, realm, seconds FROM daily_runs WHERE day = ?1 AND key = ?2 AND league = ?3")
        .bind(day, key, league)
        .first(),
  ]);
  const line = (what, rank, run) => [what, rank, run.name, run.points, run.realm, run.seconds].join(" ");
  const lines = [`day ${day}`, `league ${league}`, `players ${players}`];
  if (own) {
    const before = await db.prepare(ahead).bind(day, league, own.points, own.seconds).first();
    lines.push(line("you", before.ahead + 1, own));
  }
  const same = (a, b) => a.points === b.points && a.seconds === b.seconds;
  for (const run of top) {
    // Who did the same shares a rank.
    lines.push(line("row", top.findIndex((other) => same(other, run)) + 1, run));
  }
  // Who was first the day before, among as many realms, and a crown for each
  // one shown who was, among however many they had open then. Nothing but the
  // name tells that two days' results are one player's.
  const champion = firsts.find((first) => first.league === league);
  if (champion) lines.push(line("champion", 1, champion));
  const shown = new Set([...top, ...(own ? [own] : [])].map((run) => run.name));
  for (const name of new Set(firsts.map((first) => first.name))) {
    if (shown.has(name)) lines.push(`crown ${name}`);
  }
  return `${lines.join("\n")}\n`;
}
