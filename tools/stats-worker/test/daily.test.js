// The ranking against a real SQLite, which D1 is: `node --test` in
// tools/stats-worker (Node 22.5 or newer, nothing to install).

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";

import worker from "../src/index.js";
import { answerDaily, dayOf, isInTime, parseAsk } from "../src/daily.js";

const read = (name) => readFileSync(new URL(name, import.meta.url), "utf8");

// As much of D1 as the Worker uses.
function database() {
  const db = new DatabaseSync(":memory:");
  db.exec(read("../schema.sql"));
  return {
    prepare: (sql) => ({
      values: [],
      bind(...values) {
        return { ...this, values };
      },
      // D1 takes `?1` by place; SQLite's binding here wants them by name.
      args() {
        return Object.fromEntries(this.values.map((value, i) => [`?${i + 1}`, value]));
      },
      async run() {
        db.prepare(sql).run(this.args());
      },
      async first() {
        return db.prepare(sql).get(this.args()) ?? null;
      },
      async all() {
        return { results: db.prepare(sql).all(this.args()) };
      },
    }),
  };
}

const key = (n) => n.toString(16).padStart(32, "0");
// Noon of day 365 (2027-01-01).
const NOON = Date.UTC(2027, 0, 1, 12);
const DAY = 86_400_000;

function asker(env, now = NOON) {
  return async (body) => {
    const text = typeof body === "string" ? body : JSON.stringify({ schema: 1, day: 365, league: 2, ...body });
    const request = new Request("https://stats.example/v1/daily", { method: "POST", body: text });
    const answer = await answerDaily(request, env, {}, now);
    return { status: answer.status, text: await answer.text() };
  };
}

const run = (n, name, points, seconds, more = {}) => ({
  ask: "send", key: key(n), name, points, realm: "emberwood",
  kills: 300, bosses: 2, objectives: 3, seconds, ...more,
});
const rows = (text) => text.split("\n").filter((line) => line.startsWith("row ")).map((line) => line.split(" "));

test("the game's own requests get the answer the game reads", async () => {
  const env = { DB: database() };
  const ask = asker(env);
  const dayBefore = asker(env, NOON - DAY);
  await dayBefore({ ...run(1, "0.4.7", 1900, 900, { realm: "marsh" }), day: 364 });
  await dayBefore({ ...run(2, "3.5.42", 1200, 900), day: 364 });
  await ask(run(7, "15.15.99", 140, 260));
  await ask(run(8, "0.4.7", 2210, 1204));
  await ask(run(9, "1.1.1", 9000, 1204, { league: 3 }));
  // Written and read by crates/domain/src/ranking.rs too.
  const [look, lookWithKey, send, leave] = read("requests.txt").trim().split("\n");
  assert.equal((await ask(look)).text.split("\n")[2], "players 2");
  assert.equal((await ask(send)).text, read("answer.txt"));
  assert.equal((await ask(lookWithKey)).text, read("answer.txt"));
  const left = (await ask(leave)).text;
  assert.ok(left.includes("players 2") && !left.includes("you ") && !left.includes("3.5.42"), left);
});

test("more points rank first, then the quicker, and a tie shares a rank", async () => {
  const ask = asker({ DB: database() });
  const order = [[900, 900], [700, 400], [700, 401], [699, 100]];
  for (const [n, score] of [...order.entries()].reverse()) await ask(run(n, `${n}.0.1`, ...score));
  await ask(run(50, "9.9.9", ...order[1]));
  const { text } = await ask({ ask: "look", key: key(50) });
  assert.deepEqual(rows(text).map(([, rank]) => Number(rank)), [1, 2, 2, 4, 5]);
  assert.equal(rows(text)[0][2], "0.0.1");
  assert.ok(text.includes("\nyou 2 9.9.9 "), text);
});

test("only the best stays, under the newest name", async () => {
  const ask = asker({ DB: database() });
  await ask(run(1, "1.1.1", 800, 600, { realm: "marsh" }));
  const { text } = await ask(run(1, "2.2.2", 700, 100));
  assert.equal(text, "day 365\nleague 2\nplayers 1\nyou 1 2.2.2 800 marsh 600\nrow 1 2.2.2 800 marsh 600\n");
  assert.ok((await ask(run(1, "2.2.2", 800, 599))).text.includes("row 1 2.2.2 800 emberwood 599"));
  assert.ok((await ask(run(1, "2.2.2", 801, 900))).text.includes("row 1 2.2.2 801 emberwood 900"));
});

test("a player who opens a realm moves on with their best", async () => {
  const ask = asker({ DB: database() });
  await ask(run(1, "1.1.1", 800, 600));
  await ask(run(2, "2.1.1", 500, 600));
  const { text } = await ask(run(1, "1.1.1", 800, 600, { league: 3 }));
  assert.ok(text.includes("league 3\nplayers 1\nyou 1 1.1.1 800"), text);
  const old = (await ask({ ask: "look", key: key(1) })).text;
  assert.ok(old.includes("players 1\nrow 1 2.1.1") && !old.includes("you "), old);
});

test("a look shows ten, and where the asker is beyond them", async () => {
  const ask = asker({ DB: database() });
  for (let n = 1; n <= 30; n++) await ask(run(n, "1.1.1", n, 300));
  const { text } = await ask({ ask: "look", key: key(3) });
  assert.equal(rows(text).length, 10);
  assert.ok(text.includes("players 30\nyou 28 1.1.1 3 emberwood 300\n"), text);
});

test("the day after, a player finds their place with that day's key", async () => {
  const env = { DB: database() };
  for (let n = 1; n <= 12; n++) await asker(env)(run(n, `${n}.1.1`, n * 100, 300));
  for (const later of [DAY, 2 * DAY]) {
    const ask = asker(env, NOON + later);
    for (const [n, rank] of [[12, 1], [10, 3], [1, 12]]) {
      const { text } = await ask({ ask: "look", key: key(n) });
      assert.ok(text.includes(`players 12\nyou ${rank} ${n}.1.1 ${n * 100} `), text);
    }
  }
});

test("the day before's first is named, and wears a crown wherever they are shown", async () => {
  const env = { DB: database() };
  const before = asker(env, NOON - DAY);
  // Two leagues, and a tie for first in the second.
  await before({ ...run(1, "1.1.1", 900, 300), day: 364 });
  await before({ ...run(2, "2.1.1", 800, 300), day: 364 });
  for (const n of [3, 4]) await before({ ...run(n, `${n}.1.1`, 700, 300, { league: 3 }), day: 364 });
  const ask = asker(env);
  const quiet = (await ask({ ask: "look" })).text;
  assert.equal(quiet, "day 365\nleague 2\nplayers 0\nchampion 1 1.1.1 900 emberwood 300\n");
  await ask(run(20, "2.1.1", 950, 300));
  await ask(run(21, "4.1.1", 640, 300));
  const { text } = await ask(run(22, "1.1.1", 500, 300));
  assert.ok(text.endsWith("\nchampion 1 1.1.1 900 emberwood 300\ncrown 1.1.1\ncrown 4.1.1\n"), text);
  // Beyond the ten too, for their own line.
  for (let n = 30; n < 40; n++) await ask(run(n, "9.9.9", 2_000, 300));
  const own = (await ask({ ask: "look", key: key(22) })).text;
  assert.ok(own.includes("\nyou 13 1.1.1 ") && own.endsWith("crown 1.1.1\n"), own);
  assert.ok(!(await ask({ ask: "look" })).text.includes("crown"));
  const first = (await asker(env)({ ask: "look", day: 0 })).text;
  assert.equal(first, "day 0\nleague 2\nplayers 0\n");
});

test("what can't be is refused", async () => {
  const good = { schema: 1, day: 365, league: 2, ...run(1, "1.1.1", 825, 400) };
  assert.ok(parseAsk(JSON.stringify(good)));
  const broken = [
    { schema: 2 }, { ask: "drop" }, { day: -1 }, { day: "365" }, { key: "x" }, { key: undefined },
    { league: 0 }, { league: 99 }, { league: undefined }, { realm: "Some Words" }, { realm: undefined },
    { name: "Some Words" }, { name: "1.1.0" }, { name: "999.1.1" }, { bosses: 61 }, { points: 0 }, { kills: 1.5 },
    { points: 400_000 }, { kills: 9_000 }, { seconds: 10 }, { seconds: -1 }, { seconds: 1e9 }, { objectives: 100 },
  ];
  for (const change of broken) assert.equal(parseAsk(JSON.stringify({ ...good, ...change })), null, JSON.stringify(change));
  for (const text of ["", "null", "[]", "day 365"]) assert.equal(parseAsk(text), null);
  const ask = asker({ DB: database() });
  assert.equal((await ask("nonsense")).status, 400);
  assert.equal((await ask("x".repeat(2_000))).status, 413);
  assert.equal((await ask({ ...run(1, "1.1.1", 9, 60), day: 364 })).status, 409);
});

test("a result is taken on its day, and a little past midnight", () => {
  const score = { seconds: 1_800 };
  const midnight = Date.UTC(2027, 0, 1);
  assert.equal(dayOf(midnight), 365);
  assert.equal(dayOf(midnight - 1), 364);
  assert.ok(isInTime(365, score, NOON) && !isInTime(366, score, NOON) && !isInTime(364, score, NOON));
  assert.ok(isInTime(364, score, midnight + 3_600_000));
  assert.ok(!isInTime(365, score, midnight + 600_000), "the day is ten minutes old");
});

test("the nightly clean-up keeps today and the two days before", async () => {
  const env = { DB: database() };
  const today = dayOf(Date.now());
  for (const day of [today - 3, today - 2, today - 1, today]) {
    const sent = await asker(env, (20_454 + day) * 86_400_000 + 43_200_000)({ ...run(1, "1.1.1", 9, 60), day });
    assert.equal(sent.status, 200);
  }
  await worker.scheduled({}, env);
  for (const [day, players] of [[today - 3, 0], [today - 2, 1], [today - 1, 1], [today, 1]]) {
    assert.ok((await asker(env)({ ask: "look", day })).text.includes(`players ${players}\n`), `${day}`);
  }
});

test("the route answers any page's game, and the stats' routes stay", async () => {
  const env = { DB: database() };
  const post = (path, body) => worker.fetch(new Request(`https://stats.example${path}`, { method: "POST", body }), env);
  const answer = await post("/v1/daily", '{"schema":1,"ask":"look","day":365,"league":1}');
  assert.equal(answer.headers.get("Access-Control-Allow-Origin"), "*");
  assert.equal(await answer.text(), "day 365\nleague 1\nplayers 0\n");
  const batch = '{"schema":1,"game_version":"0.9.0","seq":0,"summary":{},"events":[]}';
  assert.equal((await post("/v1/batch", batch)).status, 204);
  assert.equal((await post("/v1/else", "")).status, 404);
});
