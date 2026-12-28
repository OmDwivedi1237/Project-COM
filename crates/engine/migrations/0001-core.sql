CREATE TABLE owner (
  id TEXT NOT NULL PRIMARY KEY,
  label TEXT NOT NULL,
  created_at TEXT NOT NULL
) STRICT;

CREATE TABLE job_run (
  owner_id TEXT NOT NULL REFERENCES owner(id),
  name TEXT NOT NULL,
  last_started_at TEXT,
  last_finished_at TEXT,
  last_error TEXT,
  PRIMARY KEY (owner_id, name)
) STRICT;
