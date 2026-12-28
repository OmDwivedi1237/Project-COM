CREATE TABLE owner (
  id TEXT NOT NULL PRIMARY KEY,
  label TEXT NOT NULL,
  created_at TEXT NOT NULL
) STRICT;

CREATE TABLE setting (
  owner_id TEXT NOT NULL REFERENCES owner(id),
  key TEXT NOT NULL,
  value TEXT NOT NULL, -- JSON
  PRIMARY KEY (owner_id, key)
) STRICT;

-- Never a value. Only what should be in Windows' own store, to say what is missing after a restore.
CREATE TABLE secret_name (
  owner_id TEXT NOT NULL REFERENCES owner(id),
  name TEXT NOT NULL,
  label TEXT NOT NULL,
  saved_at TEXT NOT NULL,
  PRIMARY KEY (owner_id, name)
) STRICT;

CREATE TABLE activity (
  owner_id TEXT NOT NULL REFERENCES owner(id),
  id TEXT NOT NULL,
  at TEXT NOT NULL,
  actor TEXT NOT NULL CHECK (actor IN ('app', 'user')),
  area TEXT NOT NULL,
  kind TEXT NOT NULL,
  summary TEXT NOT NULL,
  reason TEXT NOT NULL,
  undo TEXT, -- JSON for the handler of this kind. NULL: cannot be undone.
  undone_at TEXT,
  PRIMARY KEY (owner_id, id)
) STRICT;

CREATE TABLE job_run (
  owner_id TEXT NOT NULL REFERENCES owner(id),
  name TEXT NOT NULL,
  last_started_at TEXT, -- empty as long as it failed before it began
  last_finished_at TEXT, -- the last run that worked
  last_error TEXT, -- the words for the student, until a run works again
  PRIMARY KEY (owner_id, name)
) STRICT;

CREATE TABLE stored_file (
  owner_id TEXT NOT NULL REFERENCES owner(id),
  sha256 TEXT NOT NULL,
  size_bytes INTEGER NOT NULL,
  media_type TEXT NOT NULL,
  original_name TEXT NOT NULL,
  created_at TEXT NOT NULL,
  PRIMARY KEY (owner_id, sha256)
) STRICT;
