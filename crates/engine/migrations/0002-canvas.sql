-- Where data comes from: canvas_api, calendar_link, upload, manual. Later sections add kinds.
CREATE TABLE source (
  owner_id TEXT NOT NULL REFERENCES owner(id),
  id TEXT NOT NULL,
  kind TEXT NOT NULL,
  label TEXT NOT NULL,
  created_at TEXT NOT NULL,
  PRIMARY KEY (owner_id, id)
) STRICT;

-- The login itself is never here, only what is known about it.
CREATE TABLE connection (
  owner_id TEXT NOT NULL REFERENCES owner(id),
  id TEXT NOT NULL,
  source_id TEXT NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('token', 'official_login')),
  base_url TEXT NOT NULL,
  canvas_user_id TEXT NOT NULL,
  expires_on TEXT,
  last_problem TEXT,
  reminded_days INTEGER, -- the last reminder about the end of this token: 7, 3 or 1 days before it
  PRIMARY KEY (owner_id, id),
  UNIQUE (owner_id, source_id),
  FOREIGN KEY (owner_id, source_id) REFERENCES source(owner_id, id)
) STRICT;

CREATE TABLE course (
  owner_id TEXT NOT NULL REFERENCES owner(id),
  id TEXT NOT NULL,
  source_id TEXT NOT NULL,
  external_id TEXT NOT NULL,
  name TEXT NOT NULL,
  short_name TEXT NOT NULL,
  color INTEGER NOT NULL CHECK (color BETWEEN 1 AND 8),
  term_name TEXT,
  term_starts_at TEXT,
  term_ends_at TEXT,
  time_zone TEXT,
  is_followed INTEGER CHECK (is_followed IN (0, 1)), -- empty until the student has chosen
  is_student INTEGER CHECK (is_student IN (0, 1)), -- empty: the source doesn't say
  is_closed INTEGER NOT NULL DEFAULT 0 CHECK (is_closed IN (0, 1)), -- by the school. The rest of the row is from before.
  is_past INTEGER NOT NULL DEFAULT 0 CHECK (is_past IN (0, 1)), -- the student's part in it is completed
  first_seen_at TEXT NOT NULL,
  removed_at TEXT,
  PRIMARY KEY (owner_id, id),
  UNIQUE (owner_id, source_id, external_id),
  FOREIGN KEY (owner_id, source_id) REFERENCES source(owner_id, id)
) STRICT;

-- What a source says, and nothing that the student or the AI says. Only `import_records` writes it.
CREATE TABLE source_record (
  owner_id TEXT NOT NULL REFERENCES owner(id),
  id TEXT NOT NULL,
  source_id TEXT NOT NULL,
  course_id TEXT,
  kind TEXT NOT NULL,
  external_id TEXT NOT NULL,
  title TEXT NOT NULL,
  web_url TEXT,
  due_at TEXT,
  payload TEXT NOT NULL, -- JSON
  content_hash TEXT NOT NULL,
  first_seen_at TEXT NOT NULL,
  last_seen_at TEXT NOT NULL,
  removed_at TEXT, -- gone from the source. The row and its history stay.
  stored_sha256 TEXT, -- the content of a file, once it was needed
  stored_version TEXT, -- the size and date that the file had then
  PRIMARY KEY (owner_id, id),
  UNIQUE (owner_id, source_id, kind, external_id),
  FOREIGN KEY (owner_id, source_id) REFERENCES source(owner_id, id),
  FOREIGN KEY (owner_id, course_id) REFERENCES course(owner_id, id),
  FOREIGN KEY (owner_id, stored_sha256) REFERENCES stored_file(owner_id, sha256)
) STRICT;

CREATE TABLE sync_run (
  owner_id TEXT NOT NULL REFERENCES owner(id),
  id TEXT NOT NULL,
  source_id TEXT NOT NULL,
  started_at TEXT NOT NULL,
  finished_at TEXT,
  outcome TEXT NOT NULL CHECK (outcome IN ('running', 'ok', 'partial', 'failed')),
  problem TEXT,
  PRIMARY KEY (owner_id, id),
  FOREIGN KEY (owner_id, source_id) REFERENCES source(owner_id, id)
) STRICT;

CREATE TABLE sync_part (
  owner_id TEXT NOT NULL REFERENCES owner(id),
  run_id TEXT NOT NULL,
  course_id TEXT NOT NULL,
  kind TEXT NOT NULL,
  outcome TEXT NOT NULL CHECK (outcome IN ('ok', 'blocked', 'failed')),
  problem TEXT,
  is_list_closed INTEGER NOT NULL DEFAULT 0 CHECK (is_list_closed IN (0, 1)), -- found one by one, without the list
  finished_at TEXT NOT NULL,
  PRIMARY KEY (owner_id, run_id, course_id, kind),
  FOREIGN KEY (owner_id, run_id) REFERENCES sync_run(owner_id, id),
  FOREIGN KEY (owner_id, course_id) REFERENCES course(owner_id, id)
) STRICT;

CREATE INDEX sync_part_by_course ON sync_part (owner_id, course_id, kind, finished_at);

CREATE TABLE record_change (
  owner_id TEXT NOT NULL REFERENCES owner(id),
  id TEXT NOT NULL,
  record_id TEXT NOT NULL,
  run_id TEXT,
  change TEXT NOT NULL CHECK (change IN ('added', 'changed', 'removed', 'returned')),
  field TEXT, -- only for `changed`
  old_value TEXT, -- JSON. Empty: the source didn't say.
  new_value TEXT, -- JSON
  seen_at TEXT NOT NULL,
  PRIMARY KEY (owner_id, id),
  FOREIGN KEY (owner_id, record_id) REFERENCES source_record(owner_id, id),
  FOREIGN KEY (owner_id, run_id) REFERENCES sync_run(owner_id, id)
) STRICT;
