-- Once, before schema.sql, for a database made before batches had keys
-- (2027-01-02). SQLite can't add a column only if it is missing: a second time
-- this fails and changes nothing.
ALTER TABLE batches ADD COLUMN key TEXT;
