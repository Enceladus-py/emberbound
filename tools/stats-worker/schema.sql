-- One row a batch, as the game sent it. No address, device or player ID is
-- kept, only the day it arrived (UTC) and the game's version.
CREATE TABLE IF NOT EXISTS batches (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  day TEXT NOT NULL,
  version TEXT NOT NULL,
  body TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS batches_day ON batches (day);

-- The day's ranking: one row a player who joined, a day. The key is drawn by
-- the device for that day alone; the name is three numbers of the game's. The
-- league is how many realms the player has open.
CREATE TABLE IF NOT EXISTS daily_runs (
  day INTEGER NOT NULL,
  key TEXT NOT NULL,
  name TEXT NOT NULL,
  league INTEGER NOT NULL,
  points INTEGER NOT NULL,
  realm TEXT NOT NULL,
  seconds INTEGER NOT NULL,
  PRIMARY KEY (day, key)
) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS daily_runs_points ON daily_runs (day, league, points DESC, seconds);
