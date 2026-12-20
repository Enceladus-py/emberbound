-- One row a batch, as the game sent it. No address, device or player ID is
-- kept, only the day it arrived (UTC) and the game's version.
CREATE TABLE IF NOT EXISTS batches (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  day TEXT NOT NULL,
  version TEXT NOT NULL,
  body TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS batches_day ON batches (day);
