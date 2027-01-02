// The play stats receiver (#71), and the day's ranking. Three routes:
//
// POST /v1/batch  One batch from the game (src/analytics.rs), as JSON in a
//                 plain-text body (the browser's beacon). Checked against the
//                 batch's shape, then kept with the day it arrived and the
//                 game's version, and with the key the device drew for that
//                 day, if it sent one: only who holds it can have the batch
//                 deleted (daily.js, `erase`), and nothing else uses it. The
//                 sender's address is never read or kept.
// GET  /v1/day?d=YYYY-MM-DD
//                 That day's batches, one JSON document a line, for the
//                 nightly totals (tools/stats). Needs the header
//                 `Authorization: Bearer <EXPORT_TOKEN>`. Without the keys.
// POST /v1/daily  The day's ranking, and `erase` (daily.js).
//
// Once a day (wrangler.toml) it deletes the batches older than the 12 months
// and the ranking's rows older than the three days that the privacy policy
// promises (docs/store/privacy-policy.md).

import { DELETE_OLD_RUNS, KEPT_DAYS, answerDaily, dayOf, isKey } from "./daily.js";

const MAX_BODY = 64 * 1024;
const MAX_EVENTS = 512;

const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "POST, OPTIONS",
  "Access-Control-Allow-Headers": "Content-Type",
};

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: CORS });
    }
    if (url.pathname === "/v1/batch" && request.method === "POST") {
      return receive(request, env);
    }
    if (url.pathname === "/v1/day" && request.method === "GET") {
      return exportDay(request, env, url.searchParams.get("d") || "");
    }
    if (url.pathname === "/v1/daily" && request.method === "POST") {
      return answerDaily(request, env, CORS);
    }
    return new Response("not found", { status: 404 });
  },

  async scheduled(event, env) {
    await env.DB.prepare(DELETE_OLD).run();
    // Today's stay, and those of the days a player may still be paid for.
    await env.DB.prepare(DELETE_OLD_RUNS).bind(dayOf(Date.now()) - KEPT_DAYS).run();
  },
};

export const DELETE_OLD = "DELETE FROM batches WHERE day < date('now', '-12 months')";

async function receive(request, env) {
  const declared = Number(request.headers.get("Content-Length") || "0");
  if (declared > MAX_BODY) {
    return new Response("too large", { status: 413, headers: CORS });
  }
  const text = await request.text();
  if (text.length > MAX_BODY) {
    return new Response("too large", { status: 413, headers: CORS });
  }
  const batch = parseBatch(text);
  if (!batch) {
    return new Response("not a batch", { status: 400, headers: CORS });
  }
  const day = new Date().toISOString().slice(0, 10);
  const { key, ...body } = batch;
  await env.DB.prepare("INSERT INTO batches (day, version, body, key) VALUES (?1, ?2, ?3, ?4)")
    .bind(day, batch.game_version, JSON.stringify(body), key)
    .run();
  return new Response(null, { status: 204, headers: CORS });
}

// The batch, if `text` has its shape; anything else is dropped.
export function parseBatch(text) {
  let batch;
  try {
    batch = JSON.parse(text);
  } catch {
    return null;
  }
  const isObject = (value) => value !== null && typeof value === "object" && !Array.isArray(value);
  if (!isObject(batch) || batch.schema !== 1) return null;
  if (typeof batch.game_version !== "string" || batch.game_version.length > 32) return null;
  if (!Number.isInteger(batch.seq) || batch.seq < 0) return null;
  if (!isObject(batch.summary)) return null;
  if (!Array.isArray(batch.events) || batch.events.length > MAX_EVENTS) return null;
  if (!batch.events.every((event) => isObject(event) && typeof event.event === "string")) return null;
  // Games from before 2027-01-02 send none.
  if (batch.key !== undefined && !isKey(batch.key)) return null;
  // Keep only the fields the game sends, so nothing else can ride along.
  return {
    key: batch.key ?? null,
    schema: 1,
    game_version: batch.game_version,
    seq: batch.seq,
    summary: batch.summary,
    events: batch.events,
  };
}

async function exportDay(request, env, day) {
  const token = env.EXPORT_TOKEN || "";
  const given = request.headers.get("Authorization") || "";
  if (token.length < 16 || given !== `Bearer ${token}`) {
    return new Response("forbidden", { status: 403 });
  }
  if (!/^\d{4}-\d{2}-\d{2}$/.test(day)) {
    return new Response("d=YYYY-MM-DD", { status: 400 });
  }
  const { results } = await env.DB.prepare("SELECT body FROM batches WHERE day = ?1 ORDER BY id")
    .bind(day)
    .all();
  const lines = results.map((row) => row.body).join("\n");
  return new Response(lines ? `${lines}\n` : "", {
    headers: { "Content-Type": "application/x-ndjson" },
  });
}
