# Implementation plan: Section 1, Foundation and Canvas connection

The one plan for this section. It has 2 parts, built in this order. Finish one part, run its checks and commit before starting the next.

| Part | What works after it |
|---|---|
| [01a Foundation](#part-01a-foundation) | An empty, private app that starts with your PC, backs itself up and can be restored |
| [01b Canvas connection](#part-01b-canvas-connection) | Your courses come in from Canvas every hour, and you see what changed |

Inside a part, "this plan" means that part, and "Task 3" means that part's Task 3. A task in another part is written with its label, such as "01a, Task 3".

## Needs the user

### For part 01a
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | Install **Node 26** (the current long-term version). Not needed to start: the project brings its own through `node@26`. The app that starts with your PC should use an installed one. Node 22 stops getting security fixes on 30 April 2027, in the middle of this project. | The plan is written for Node 26. Nothing is installed without you: `winget install OpenJS.NodeJS.LTS`, then check `node -v`. |
| 2 | The old code must be gone first (Section 0, Task 3). | **Answered: yes.** It is gone, so Task 1 can start. |
| 3 | Turn on Windows **device encryption** (Settings, Privacy & security, Device encryption). The app's key file sits on this disk, so this is what protects it if the PC is stolen. | The app works without it, and Settings recommends it. |
| 4 | Start before sign-in, using a startup task that stores no Windows password. | Yes. If test 0D-5 fails later, see "What Section 0 decides". |
| 5 | A second backup folder, such as a cloud drive. Backups hold course data and scores, unencrypted. | Off. Backups stay on the PC. |

### For part 01b
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | May the app connect to the real Canvas? You said yes to testing 0A with your own token. | Built and tested against a fake Canvas first. It connects to the real one if 0A worked and the school has not said no. |
| 2 | Pictures for the setup steps | Simple drawings. Real screenshots could show private data in a public repo. |
| 3 | When a new course appears in Canvas | The app shows it and asks. It never follows one by itself. |
| 4 | Largest file to download | 100 MB. Videos and audio are always linked, never downloaded. |

## Part 01a: Foundation
### Summary
The base every later section stands on: project setup, database with an owner on every record, encrypted secrets, safe logs, activity log with undo, web shell, private access, backup and restore, and starting with the PC. Canvas itself comes in [part 01b](#part-01b-canvas-connection), which needs this one finished.

### User Story
As a student, I want the app to start by itself, keep my data safe and private, and be able to come back from a backup, so that I can rely on it for a semester.

### Problem -> Solution
No usable code exists -> one small server that owns the data, plus an empty web app that later sections fill in.

### Metadata
- **Complexity**: Large (about 45 small files)
- **Source PRD**: [docs/prd/01-canvas-connection.md](../prd/01-canvas-connection.md), S1-30 to S1-36
- **Covers proofs**: PRD part 9 "Where it runs" and "Number of users"

### What Section 0 decides
Section 0 has no results yet. The design below is the default, and only these parts depend on it.

| Result | If it differs, change |
|---|---|
| 0D-5: the page did not open before sign-in, or showed "internet: no" | Only `ops/windows/install.ps1`. First choice: `-LogonType Password`, where Windows asks for and stores your password. Second: start at sign-in, and tell the user so. |
| 0D-3: Tailscale fails on campus wifi | Task 10's phone steps. The guard stays. PRD parts 9 and 10 then discuss a small server. |
| 0D overall fails, so the always-on part moves to a cloud server | Nothing in `src/`. Set `STUDY_HOME` and `STUDY_KEY_FILE` there and restore a backup. |

### UX Design
```
+--------------------------------------------------------------+
| Project COM       Courses  Activity*  Settings               |
| [!] status line: working / needs you, always in words        |
+--------------------------------------------------------------+
| Settings                                                     |
|  Backup    Last: today 3:02 am, OK     [Back up now]         |
|            Second folder: none         [Choose]              |
|            [Restore...]  [Export everything]  [Delete all]   |
|  Phone     "sam@example.com at pc.tail1.ts.net wants access" |
|            [Allow]  [Refuse]                                 |
+--------------------------------------------------------------+
* added by Section 2
```

| Touchpoint | Behavior |
|---|---|
| First start | Opens on "Connect Canvas" (01b) or "Restore a backup" |
| Restore | Lists backups by date, says what will be replaced, makes a safety backup first, then reconnects by itself |
| Delete all | Type DELETE, choose whether backups go too. The page then links to Canvas to delete the token there. |

### Mandatory Reading
`docs/PRD.md` parts 3, 9, 10, 11. `docs/plans/SHARED.md`, all of it. `docs/prd/01-canvas-connection.md`. Do **not** read or copy the old app in git history.

### External Documentation
Checked 2026-12-26.

| Topic | Source | Key takeaway |
|---|---|---|
| Node versions | [Release schedule](https://github.com/nodejs/Release) | 22 ends 2027-04-30, 24 ends 2028-04-30, **26 is Active LTS until 2029-04-30** |
| TypeScript in Node | [Docs](https://nodejs.org/docs/latest-v26.x/api/typescript.html) | Node 26 runs `.ts` files directly. No enums, no parameter properties, no `.tsx`. Imports need the `.ts` ending. |
| Built-in SQLite | [Docs](https://nodejs.org/docs/latest-v26.x/api/sqlite.html) | `Database` class, "release candidate". Foreign keys on by default. **An unknown named parameter throws**, which the owner rule uses. `undefined` is stored as NULL. |
| SQLite copy | [VACUUM](https://www.sqlite.org/lang_vacuum.html) | `VACUUM INTO` makes a consistent copy while in use. The target must not exist. An interrupted copy can be corrupt. |
| Time zones | [Node 26 notes](https://nodejs.org/en/blog/release/v26.0.0) | `Temporal` is built in on the server |
| Fastify | [Logging](https://fastify.dev/docs/latest/Reference/Logging/), [LTS](https://fastify.dev/docs/latest/Reference/LTS/) | `logger.stream` takes a custom output. The LTS page lists Node 20 and 22 only, so Node 26 is **unverified** until Task 1 passes. |
| Zod | [JSON Schema](https://zod.dev/json-schema) | `z.toJSONSchema()` is built in. Section 2 needs it for AI forms. |
| Tailscale Serve | [Docs](https://tailscale.com/docs/features/tailscale-serve), [source](https://github.com/tailscale/tailscale/blob/main/ipn/ipnlocal/serve.go) | Adds `Tailscale-User-Login`, after removing any copy the caller sent. **People you shared the PC with can also reach it.** The `Host` header is passed on. Public "funnel" traffic carries `Tailscale-Funnel-Request`. |
| Startup task | [Logon types](https://learn.microsoft.com/en-us/windows/win32/api/taskschd/ne-taskschd-task_logon_type), [settings](https://learn.microsoft.com/en-us/powershell/module/scheduledtasks/new-scheduledtasksettingsset) | S4U: "no access to either the network or to encrypted files". Tasks are stopped after **3 days** by default. |
| Windows encryption | [CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) | Tied to the user's sign-in, or readable by every user of the PC |

### Chosen libraries
| Library | For | Why this one |
|---|---|---|
| `node:sqlite` (built in) | Database | Nothing to compile on Windows or a server. Includes full-text search (seen in Node 22.17's build), which Section 6 needs. Fallback: `better-sqlite3`, behind `OwnerDb`. |
| `node:crypto` (built in) | Token encryption, file hashes | No package needed |
| `fastify`, `@fastify/static` | Web server, serving the web app | One package brings routing, logging and test requests without a port |
| `zod` 4 | Checking every outside input: config, requests, Canvas answers, AI answers | One definition gives the check, the type and the AI form |
| `react`, `react-dom`, `react-router` | Screens. Router in its simple "declarative" mode. | Fixed in SHARED. Later notifications link straight to a screen. |
| dev: `typescript`, `vite`, `@vitejs/plugin-react`, `vitest`, `@playwright/test`, `@biomejs/biome`, `@types/node`, `@types/react`, `@types/react-dom` | Build, tests. Biome formats and lints in one tool. | Playwright uses the installed Edge (`channel: "msedge"`), so no browser download |

Not chosen: an ORM (plain SQL is short and visible), a data-fetching library, a CSS framework, a date library, a logging package of our own.

### Patterns to Mirror
All of these are **planned, not yet real code**. Later plans cite them by heading.

#### NAMING_CONVENTION
Files `kebab-case.ts`, React files `PascalCase.tsx`. Functions start with a verb. Tables and columns are `snake_case` and singular; `OwnerDb` turns rows into `camelCase`. Moments end in `_at` (UTC text, `2026-10-06T03:59:00.000Z`), plain dates in `_on` (`2026-10-06`), amounts carry a unit (`size_bytes`). Ids are `crypto.randomUUID()`.

#### ERROR_HANDLING
```ts
// src/shared/errors.ts
export type ErrorCode = "bad_request" | "not_found" | "forbidden" | "conflict"
  | "offline" | "login_refused" | "internal";         // each area adds its own codes here
export class AppError extends Error {
  readonly code: ErrorCode;
  readonly context: Record<string, string | number>;  // ids and names of steps, never contents
  constructor(code: ErrorCode, message: string, options: { cause?: unknown; context?: Record<string, string | number> } = {}) {
    super(message, { cause: options.cause });
    this.code = code; this.context = options.context ?? {};
  }
}
// Every failed request answers: { "error": { "code": "offline", "message": "words for the student" } }
```
`message` is shown to the student, so it says what happened and what to do. Unknown errors become `internal` with a general message, and the details go to the log only.

#### LOGGING_PATTERN
```ts
// src/server/core/secret.ts
export class Secret {
  readonly #value: string;
  constructor(value: string) { this.#value = value; rememberForScrubbing(value); }
  reveal(): string { return this.#value; }            // called only where the value is sent or encrypted
  toString() { return "[secret]"; }
  toJSON() { return "[secret]"; }
  [Symbol.for("nodejs.util.inspect.custom")]() { return "[secret]"; }
}
// src/server/core/log.ts - the only place that writes logs
const stream = { write: (line: string) => appendFileSync(todaysLogFile(), scrubSecrets(line)) };
log.info({ area: "backup", step: "copy", files: 12 }, "backup finished");
```
Two locks: `Secret` never prints itself, and the output replaces every known secret value. Never log request bodies, headers, Canvas answers, document text, chat or grades. One file a day in `logs/`, kept 14 days.

#### REPOSITORY_PATTERN
```ts
// src/server/core/owner-db.ts - only core/ and backup/ may import node:sqlite
export class OwnerDb {
  // Always binds :ownerId. SQL that forgets it throws "Unknown named parameter 'ownerId'".
  all<T>(schema: z.ZodType<T>, sql: string, params: SqlParams = {}): T[] { /* prepare, all, camelCase, parse */ }
  get<T>(schema: z.ZodType<T>, sql: string, params: SqlParams = {}): T | undefined { /* same, first row */ }
  run(sql: string, params: SqlParams = {}): number { /* returns rows changed */ }
  transaction<T>(work: () => T): T { /* BEGIN, COMMIT, or ROLLBACK and rethrow. Joins an open one. Never async. */ }
}
// src/server/core/settings.ts
export const settings = {                              // the one list. Later sections add lines here.
  syncMinutes: { schema: z.number().int().min(15), fallback: 60 },
} satisfies Record<string, { schema: z.ZodType; fallback: unknown }>;
export type SettingKey = keyof typeof settings;
export type SettingValue<K extends SettingKey> = z.output<(typeof settings)[K]["schema"]>;
export function readSetting<K extends SettingKey>(db: OwnerDb, key: K): SettingValue<K> {
  const row = db.get(settingRow, "SELECT value FROM setting WHERE owner_id = :ownerId AND key = :key", { key });
  const { schema, fallback } = settings[key];
  return (row ? schema.parse(JSON.parse(row.value)) : fallback) as SettingValue<K>;
}
```
```sql
-- Every table: owner first in the key, and links that carry the owner, so a row can never point at another owner's row.
CREATE TABLE example (
  owner_id TEXT NOT NULL REFERENCES owner(id), id TEXT NOT NULL,
  parent_id TEXT NOT NULL, created_at TEXT NOT NULL,
  PRIMARY KEY (owner_id, id),
  FOREIGN KEY (owner_id, parent_id) REFERENCES parent(owner_id, id)
) STRICT;
```
Joins always match on `owner_id` as well as the id.

#### MIGRATION_PATTERN
`src/server/core/migrations/0001-foundation.sql`, `0002-canvas.sql`, and so on. At start the runner compares the highest number with `PRAGMA user_version`, makes a backup if data exists (once Task 8 is built), then runs each new file in one transaction. A file that has been merged is never edited. A database newer than the app refuses to open, with a clear message.

#### SERVICE_AND_ROUTE_PATTERN
```ts
// src/server/<area>/<thing>.ts: OwnerDb first, the current time passed in, no request objects
export function renameCourse(db: OwnerDb, input: RenameCourse, now: Date): Course { ... }
// src/server/<area>/routes.ts: check input, call one function, return its result
app.post("/api/courses/:id/name", async (request) =>
  renameCourse(request.ownerDb, parseInput(renameCourseSchema, readInput(request)), now()));
// src/server/core/http.ts: the address wins, so a body can't swap the id. Fastify types both as unknown.
export const readInput = (request: FastifyRequest) => ({ ...(request.body as object | null), ...(request.params as object) });
// request.ownerDb: app.decorateRequest, filled by a hook from resolveOwner, plus a "declare module" line for its type
```
Rules that decide something (what changed, what is due) are pure functions in `src/shared/<area>/`. GET never changes anything.

#### ACTIVITY_PATTERN
```ts
recordActivity(db, { actor: "user", area: "courses", kind: "course_renamed",
  summary: "Renamed BIO 101 to Bio", reason: "You changed it",
  undo: { kind: "course_renamed", data: { courseId, previousName } } }, now);   // same transaction as the change
registerUndo("course_renamed", (db, data) => { ... });                           // each area registers its own
```
`undoActivity` runs the handler, marks the entry `undone_at`, and records the undo. If the thing changed again since, the handler throws `conflict` rather than overwriting. `undo: null` means "cannot be undone", and the summary says so.

#### JOB_PATTERN
```ts
export interface Job {
  name: string;
  isDue(input: { now: Date; lastFinishedAt: Date | null; hasWokenUp: boolean; hasJustStarted: boolean }): boolean;
  run(db: OwnerDb, now: Date): Promise<void>;
}
```
One ticker checks all jobs for each owner each minute. If more than 3 minutes passed between two checks, the PC slept, so `hasWokenUp` is true. This needs no Windows code. A job never overlaps itself, and a failure is stored in `job_run` and shown, never swallowed. Five days off means one run, not five.

#### TEST_STRUCTURE
```ts
// tests/server/core/settings.test.ts mirrors src/server/core/settings.ts
test("a setting saved by one owner is invisible to another", async () => {
  await using app = await makeTestApp({ now: "2026-10-06T12:00:00Z", owners: ["ana", "ben"] });
  saveSetting(app.dbFor("ana"), "syncMinutes", 30);
  expect(readSetting(app.dbFor("ben"), "syncMinutes")).toBe(60);
});
```
`makeTestApp` (in `tests/support/`) uses a temporary folder, a fixed clock, a real database file and no network. Requests go through `app.request(owner, method, path)`, without a port. Made-up data only.

### Core data model
The whole contract, from PRD part 10. **Each table is created only by the section named.** Later sections may add columns and tables, but not rename these. Every table except `owner` starts with `owner_id`.

| Table | Key columns | Added by |
|---|---|---|
| `owner` | `id`, `label`, `created_at` | 1a |
| `setting` | `key`, `value` (JSON) | 1a |
| `secret` | `name`, `ciphertext` | 1a |
| `activity` | `id`, `at`, `actor` (app, user), `area`, `kind`, `summary`, `reason`, `undo` (JSON), `undone_at` | 1a |
| `job_run` | `name`, `last_started_at`, `last_finished_at`, `last_error` | 1a |
| `stored_file` | `sha256`, `size_bytes`, `media_type`, `original_name`, `created_at` | 1a |
| `source` | `id`, `kind` (canvas_api, calendar_link, upload, manual), `label` | 1b |
| `connection` | `id`, `source_id`, `kind`, `base_url`, `canvas_user_id`, `expires_on`, `last_ok_at`, `last_problem` | 1b |
| `course` | `id`, `source_id`, `external_id`, `name`, `short_name`, `color`, `term_*`, `time_zone`, `is_followed`, `removed_at` | 1b |
| `source_record` | `id`, `source_id`, `course_id`, `kind`, `external_id`, `title`, `web_url`, `due_at`, `payload` (JSON), `removed_at` | 1b |
| `record_change` | `id`, `record_id`, `run_id`, `change`, `field`, `old_value`, `new_value`, `seen_at` | 1b |
| `sync_run`, `sync_part` | outcome of each run, and of each course and kind | 1b |
| `document` | text taken from a file, page or upload, by page | 2 |
| `fact` | `subject_kind`, `subject_id`, `field`, `value`, `origin` (user, source, ai), `record_id`, `quote`, `state`, `seen_at` | 2 |
| `task`, `task_source` | `course_id`, `type`, `title`, `is_hidden`, `hand_in_state`. The date comes from the winning `fact`. | 2 |
| `question` | what waits in "Needs you": `kind`, `subject_*`, `evidence`, `answer`, `hidden_until` | 2 (list screen in 3) |
| `class_meeting`, `meeting_change` | `course_id`, `entry_id`, `occurrence_on`, `starts_at`, `ends_at`, `kind`, `room`, `state`; the student's own changes to one class. Section 7 adds `attendance` and `catch_up`. | 3 |
| `busy_time`, `busy_skip`, `school_day`, `hidden_record` | one-off or repeating; breaks, finals and changed days; hidden calendar events | 3 |
| `study_block` | `work_key`, `task_id`, `starts_at`, `ends_at`, `purpose`, `reason`, `is_pinned`, `outcome` | 4 |
| `day_limit`, `plan_run`, `plan_request`, `time_sample` | a day's own limit; each plan with what it replaced; "a plan is needed"; real times | 4 |
| `notification`, `notification_item`, `seen_task`, `task_change` | `kind`, `text`, `send_at`, `state`, `sequence_id`, `reason`; what each message told, once ever; the dates last seen and how they changed | 5 |
| `material`, `material_match` | `record_id` or `document_id`; `meeting_id`, `status`, `clues` | 6 |
| `material_text`, `material_visit`, `material_vector`, `material_decision`, `lecture_change`; `course.slides_mode` | search index; `meeting_id`, `is_yes`; `from_meeting_id`, `kind`, `value` | 6 |
| `chat_message`, `chat_proposal` | messages, and changes waiting for a tap | 8 |
| `course_grading`; `seen_task.has_score` | target, cutoffs, credits and rules the student chose. Scores typed by hand are `fact` rows; what-if scores are never stored. | 9 |
| `study_item`, `study_review`, `study_note`; `study_block.paused_at`, `paused_seconds` | question or card, its page, next review; every answer; typed notes | 10a |
| `exam_topic`, `exam_topic_class`, `exam_block_part` | topics of an exam with a rating, their lectures, what is in each block | 10b |
| `course_study`, `study_made`, `study_judgement` | AI switch for a course; what was made for each lecture; the student's judgement | 10c |

**Why sources and facts are separate:** a sync only ever writes `source_record`. A correction by the user is a `fact`. So no sync can overwrite one (PRD rule 5).

### Where things live
```
<STUDY_HOME>, default: <your user folder>/.study-assistant
  data/app.db              the database
  data/files/<owner id>/ab/<sha256>   downloaded and uploaded files, named by content, never shared between owners
  secret.key               outside data/, so it is never in a backup
  backups/<stamp>/         app.db (no token) and manifest.json
  backups/files/<owner id>/  one copy of each file for all backups
  logs/<date>.log
```
Settings from the environment, checked once in `config.ts`: `STUDY_HOME`, `STUDY_PORT` (8787), `STUDY_KEY_FILE` (for a server). Everything the student can change is in the `setting` table.

### Files to Change
| File | Action | Justification |
|---|---|---|
| `package.json`, `tsconfig.json`, `biome.json`, `vite.config.ts`, `vitest.config.ts`, `playwright.config.ts`, `index.html` | CREATE | Setup |
| `.gitignore` | UPDATE | Allow made-up test files, ignore test output |
| `src/shared/errors.ts`, `src/shared/time.ts` | CREATE | Error shape, showing times in the school's zone |
| `src/server/main.ts`, `src/server/app.ts` | CREATE | Start, and build the app from parts |
| `src/server/core/`: `config`, `secret`, `log`, `database`, `owner-db`, `migrations/0001-foundation.sql`, `secret-store`, `settings`, `activity`, `jobs`, `file-store`, `http`, `access-guard`, `routes` | CREATE | Foundation |
| `src/server/backup/`: `backup.ts`, `restore.ts`, `export.ts`, `delete-all.ts`, `routes.ts`, `cli.ts` | CREATE | S1-32, S1-35, S1-36 |
| `src/web/main.tsx`, `src/web/core/` (`AppShell.tsx`, `StatusLine.tsx`, `api.ts`, `use-api.ts`), `src/web/settings/` | CREATE | Shell and Settings |
| `src/web/core/styles.css`, `src/web/core/fonts/` | EXISTS, extend | The look, see [DESIGN.md](../../DESIGN.md) |
| `ops/windows/install.ps1`, `ops/windows/uninstall.ps1` | CREATE | **The only Windows-only code in the project** |
| `tests/` mirroring `src/`, `tests/support/make-test-app.ts`, `tests/architecture.test.ts`, `tests/e2e/` | CREATE | Tests |

### NOT Building
- Login screens or accounts (Section 11). The owner is the single row in `owner`, found in one function, `resolveOwner(request)`.
- The Activity screen (Section 2). This plan stores entries and undo.
- Notifications (Section 5), a tray icon, an installer, auto-update.
- Encrypted backups. Device encryption and your choice of folder cover this for now.
- An abstraction over operating systems. There is one folder of Windows scripts, and nothing else.

### Step-by-Step Tasks

#### 01a, Task 1: Project setup
- **ACTION**: Create the setup files and one passing test.
- **IMPLEMENT**: `"type": "module"`, `"engines": { "node": ">=26 <27" }`, exact versions saved. `tsconfig`: strict, `noEmit`, `module: nodenext`, `erasableSyntaxOnly`, `verbatimModuleSyntax`, `rewriteRelativeImportExtensions`, `noUncheckedIndexedAccess`, `jsx: react-jsx`. Scripts: `check` (tsc, then `biome ci .`), `test`, `test:e2e`, `build` (Vite to `dist/web`), `start` (`node src/server/main.ts`), `dev:server` (`node --watch`), `dev:web` (`vite build --watch`).
- **IMPLEMENT**: `tests/architecture.test.ts` reads the source files and fails if: a file passes 500 lines; anything in `src/` contains `win32`, `powershell` or `.exe`; `src/web` imports from `src/server`; or `node:sqlite` is imported outside `src/server/core` and `src/server/backup`.
- **IMPLEMENT**: add `!tests/fixtures/**` to `.gitignore`, since Section 0 ignores all PDFs. Fixtures are always made up.
- **GOTCHA**: Vite's own dev server would need a second address through the access guard. Building on change avoids that, at the cost of refreshing by hand.
- **VALIDATE**: `npm run check && npm test && npm run build` pass, and Fastify answers one request on Node 26.

#### 01a, Task 2: Configuration, errors and logs
- **ACTION**: Build `config.ts`, `errors.ts`, `secret.ts`, `log.ts`.
- **MIRROR**: ERROR_HANDLING, LOGGING_PATTERN
- **IMPLEMENT**: `STUDY_HOME` must be an absolute path, and not inside the repo. Scrubbing replaces each known secret and its URL-encoded form.
- **GOTCHA**: a startup task has no window, so anything printed to the console is lost. Logs go to the file, and errors before the log exists go to `logs/startup-error.log`.
- **VALIDATE**: tests plant a secret in a message, an object, a nested error cause and a URL, and find it in no log line.

#### 01a, Task 3: Database, migrations and the owner rule
- **ACTION**: Build `database.ts`, `owner-db.ts` and `0001-foundation.sql`.
- **MIRROR**: REPOSITORY_PATTERN, MIGRATION_PATTERN
- **IMPLEMENT**: open with `timeout: 5000` and `PRAGMA journal_mode = WAL`. On first start create one `owner`. `resolveOwner(request)` returns it, and tests pass their own.
- **IMPLEMENT**: `tests/support/make-test-app.ts` starts here with the folder, clock, database and `dbFor(owner)`. Task 6 adds `request`.
- **IMPLEMENT**: a test that reads the list of tables and fails if one has no `owner_id`, or has a foreign key without it. It covers every future table by itself. Tables that `PRAGMA table_list` calls `shadow` are left out: SQLite makes them for a search table, which has the column itself (06a).
- **GOTCHA**: SQLite can't see a forgotten owner in a joined table, only in the whole statement. The composite keys and the two-owner tests cover joins.
- **VALIDATE**: tests for SQL without `:ownerId` (throws), a child pointing at another owner's parent (refused), a failed migration (nothing changed), a newer database (refuses to open).

#### 01a, Task 4: Key file and secret store (S1-31)
- **ACTION**: Build `secret-store.ts`: `saveSecret`, `readSecret`, `deleteSecret`.
- **IMPLEMENT**: 32 random bytes in `secret.key`, made on first use, with mode `0o600`. AES-256-GCM, a new 12-byte nonce each time, stored as `v1.<nonce>.<tag>.<data>`. The owner id and secret name go in as "additional data", so a value copied to another row can't be opened.
- **Why not Windows account encryption:** it depends on the user being signed in, and the app must start before that. The version that works without sign-in can be opened by every user of the PC. A key file works the same before sign-in, on Windows and on a server.
- **What this protects**: the token in a copied database, a backup, a log or a screenshot. **What it does not**: a program already running as the user, or a stolen disk without device encryption. Settings says so.
- **GOTCHA**: if `secret.key` is missing while secrets exist, don't make a new one silently. Ask for a new token, and keep all other data.
- **VALIDATE**: tests for a round trip, a changed byte (refused), a value moved to another owner (refused), a missing key. By hand: `icacls` on the folder lists only you, SYSTEM and Administrators.

#### 01a, Task 5: Settings, activity and jobs
- **ACTION**: Build `settings.ts`, `activity.ts`, `jobs.ts`.
- **MIRROR**: REPOSITORY_PATTERN, ACTIVITY_PATTERN, JOB_PATTERN
- **IMPLEMENT**: every setting has a name, a schema and a default in one list. Section 1's default is `syncMinutes: 60` (PRD part 8). Later sections add theirs.
- **VALIDATE**: tests for undo, undo twice (refused), undo after a later change (`conflict`), a job after a 5-day gap (runs once), a job that throws (stored, others still run), and a job still running (not started again).

#### 01a, Task 6: Web server and private access (S1-33)
- **ACTION**: Build `app.ts`, `http.ts`, `access-guard.ts`, `main.ts`.
- **IMPLEMENT**: listen on `127.0.0.1` only. `createApp(config, deps)` returns `start` and `close`, so a restore can restart it inside the same process. Port in use: log it and exit.
- **The guard, before every request:**

| Check | Refuses |
|---|---|
| `Tailscale-Funnel-Request` header present | Anyone, if the app was made public by mistake |
| `Host` is `localhost` or `127.0.0.1` with our port, or the approved phone address | Websites that trick the browser into calling the app |
| Phone address: `Tailscale-User-Login` equals the approved login | People the PC was shared with |
| Anything but GET or HEAD: `Origin` is one of those addresses, and the body is JSON (01b and Section 2 may allow file uploads) | Other websites sending changes |

- **IMPLEMENT**: a first visit from an unknown `*.ts.net` address with a login is refused, and shown in Settings **on the PC** as "wants access". Allow and refuse work only from `localhost`.
- **IMPLEMENT**: headers on every answer: `Content-Security-Policy: default-src 'self'; img-src 'self' data:; frame-ancestors 'none'`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`. `GET /api/health` returns the version, the last job errors and the age of the last backup.
- **GOTCHA**: another Windows account on the same PC can open `localhost`. Accepted for a personal PC, and written in Settings.
- **VALIDATE**: one test per table row, plus one that the server is not listening on the wifi address.

#### 01a, Task 7: Web shell
- **ACTION**: Build the shell, status line and Settings page.
- **IMPLEMENT**: `useApi(path, schema)` loads, checks the answer, and returns `loading`, `data` or `error`. It refreshes when the page is shown again and every 60 seconds. `StatusLine` lists problems in words, with an icon and color as extras, in an `aria-live` area.
- **IMPLEMENT**: `src/shared/time.ts` shows a moment in a given time zone, using `Intl`. Exactly midnight reads "Mon Oct 5, 12:00 am (midnight tonight)", dated to the evening it ends, never as the next morning.
- **IMPLEMENT**: the look is `src/web/core/styles.css`, which already exists: plain CSS with variables for color and spacing, light and dark. The shell, status line (`.problem`), buttons and fields are in `docs/design/today.html` and `states.html`; build the React parts with the same markup and class names. Add only what Settings needs. A "skip to content" link, visible focus, real buttons and labels, usable at 320 px wide.
- **GOTCHA**: the security policy of Task 6 blocks `style="..."` in HTML. React sets styles through the page's own script, which is allowed. Course colors use the `data-course` attribute.
- **GOTCHA**: Node can't run `.tsx`, so tests of screens go through Playwright, and logic lives in `.ts` files.
- **VALIDATE**: Playwright opens Settings with the keyboard only, at phone and desktop width. Unit tests for 11:59 pm, midnight, and a clock change.

#### 01a, Task 8: Backup (S1-32, S1-35)
- **ACTION**: Build `backup.ts` as a job, and "Back up now".
- **IMPLEMENT**:
```
work in backups/.partial-<stamp>/ (delete old .partial folders first)
VACUUM INTO app.db; open the copy; DELETE FROM secret; VACUUM; integrity_check must say ok; close
copy each stored file not yet in backups/files/<owner id>/, and check its hash
write manifest.json last: format_version, schema_version, app_version, made_at, file hashes
rename to backups/<stamp>/
keep the newest 14; delete shared files that no kept backup lists
if a second folder is set, do the same there; its failure is reported but does not undo the first
```
- **IMPLEMENT**: due when the last good backup is over 24 hours old. The second folder must exist, be writable, and be outside `STUDY_HOME`. Settings warns that it will hold course data and scores.
- **GOTCHA**: a cloud drive may be paused or full. Show the age of **each** folder's last good backup.
- **VALIDATE**: tests for a clean copy, no token bytes in any backup file, a crash halfway (ignored next time), 15 backups (14 kept, no needed file lost), an unwritable second folder.

#### 01a, Task 9: Restore, export, delete all (S1-32, S1-36)
- **ACTION**: Build `restore.ts`, `export.ts`, `delete-all.ts`, `cli.ts`.
- **IMPLEMENT**:
```
restore: check manifest, hashes, integrity_check, and schema_version not newer than the app
  make a safety backup of the current data
  build data.new/ from the backup; keep the current token only if it belongs to the same connection
  close the app -> data to data.old, data.new to data -> start (older data is migrated)
  start failed? put data.old back and say so. Worked? delete data.old
```
- **IMPLEMENT**: `npm run restore -- --from <backup folder> --home <empty folder>` calls the same function for a clean copy.
- **IMPLEMENT**: export writes `exports/<stamp>/` with one JSON file per table and the files under safe names, never `secret`. The page shows the folder path.
- **IMPLEMENT**: delete all needs the word DELETE. It closes the app, removes `data/`, `secret.key`, `logs/`, `exports/` and, if ticked, both backup folders' contents made by the app. Then it starts empty.
- **GOTCHA**: delete only inside folders the app created, identified by `manifest.json`. Never a whole folder the user picked.
- **VALIDATE**: **proof for PRD part 9**: a test backs up, restores into a clean folder, starts a second app there on another port, and compares every table except `secret`. Also: damaged backup (refused, nothing changed), newer backup (refused), failed start (old data back).

#### 01a, Task 10: Start with the PC, and reach it from the phone (S1-30, S1-33)
- **ACTION**: Write `ops/windows/install.ps1` and `uninstall.ps1`.
- **IMPLEMENT**, run once as administrator. It stops with a clear message if the installed Node is older than 26, because Windows starts the app with that one:
```powershell
$repo = Split-Path (Split-Path $PSScriptRoot)
if ([int]((node -p "process.versions.node").Split(".")[0]) -lt 26) { throw "Install Node 26 first: winget install OpenJS.NodeJS.LTS" }
$action = New-ScheduledTaskAction -Execute (Get-Command node).Source -Argument "src\server\main.ts" -WorkingDirectory $repo
$who = New-ScheduledTaskPrincipal -UserId "$env:USERDOMAIN\$env:USERNAME" -LogonType S4U
$when = @((New-ScheduledTaskTrigger -AtStartup),
          (New-ScheduledTaskTrigger -Once -At (Get-Date) -RepetitionInterval (New-TimeSpan -Minutes 5)))
$how = New-ScheduledTaskSettingsSet -MultipleInstances IgnoreNew -ExecutionTimeLimit ([TimeSpan]::Zero) `
       -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable
Register-ScheduledTask -TaskName "study-assistant" -Action $action -Principal $who -Trigger $when -Settings $how -Force
```
- The 5-minute trigger restarts the app after a crash. While it runs, the extra start is ignored.
- **Phone, you do**: Tailscale from Section 0 with "Run unattended" on, then `tailscale serve --bg 8787`. Open the address on the phone, and press Allow on the PC.
- **GOTCHA**: without `-ExecutionTimeLimit` zero, Windows stops the app after 3 days. That zero means "no limit", and that a repetition without an end goes on forever, is **unverified**. The checks below show both.
- **GOTCHA**: Ollama starts only when the user signs in, so Section 2 must treat "AI not running yet" as normal.
- **VALIDATE** by hand: restart, don't sign in, open it on the phone after 5 minutes. End the `node` process in Task Manager, and it is back within 5 minutes. `(Get-ScheduledTask study-assistant).Settings.ExecutionTimeLimit` shows `PT0S`. It still runs after 4 days. From a second device on the same wifi, `http://<PC address>:8787` does not open.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S1-30 starts with the PC, recovers | 10 | Restart and crash checks by hand |
| S1-31 token encrypted, never leaks | 2, 4 | Secret store and log tests. Full search in 01b, Task 10. |
| S1-32 daily backup, restore, export | 8, 9 | Backup, restore and export tests |
| S1-33 reachable only by the user | 6, 10 | Guard tests, second device by hand |
| S1-34 every record has an owner | 3 | Table scan, two-owner tests |
| S1-35 (S) second folder, no token | 8 | Token search in backup files |
| S1-36 delete everything | 9 | Folder is empty afterwards, user's other files untouched |
| Done: a backup restores into a clean copy, and it runs | 9 | The part 9 proof test |
| Done: two test users cannot see each other's data | 3 | Two owners, repeated over HTTP in 01b, Task 10 |
| Part 9: where it runs | 1, 9 | Architecture test, clean restore |
| Part 9: number of users | 3 | Table scan, two-owner tests |

S1-01 to S1-23, and the other "Done when" lines, are in [part 01b](#part-01b-canvas-connection). Section 1 has no L items.

### Validation Commands
```bash
npm run check      # EXPECT: no type, format or lint errors
npm test           # EXPECT: all pass, no network used
npm run build      # EXPECT: dist/web exists
npm run test:e2e   # EXPECT: all pass, in Edge
npm audit --omit=dev   # EXPECT: no high or critical
```

### Edge Cases Checklist
- [ ] Disk full during backup, migration or logging
- [ ] The app is started twice
- [ ] `STUDY_HOME` has spaces or non-English letters
- [ ] The PC clock jumps back, or sleeps in the middle of a backup
- [ ] A backup from an older version is restored
- [ ] Two browser tabs change the same thing

### Acceptance Criteria
- [ ] All tasks done, all validation commands pass, and the hand checks in Task 10 are recorded
- [ ] Every row of the trace table has a passing test or a written hand check
- [ ] No Windows-only code outside `ops/windows`

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| The startup task has no internet before sign-in | Medium | High | 0D-5 tests it. Only one line of `install.ps1` changes. |
| `node:sqlite` changes, as a release candidate | Low | Medium | Used in two folders only. `better-sqlite3` is the fallback. |
| A library does not support Node 26 or TypeScript 7 yet | Low | Medium | Task 1 finds out first. Node 24 is the fallback. |
| The user picks a synced folder for `STUDY_HOME` | Low | High | Settings and docs say to use the second backup folder instead |

### Notes
- Checked on this PC with Node 22.17, in memory: SQL without the owner parameter throws, an owner-carrying foreign key refuses another owner's row, and a cleaned `VACUUM INTO` copy no longer contains the secret.
- **Confidence**: 8 out of 10. The least certain part is Windows startup.

## Part 01b: Canvas connection
### Summary
Connect Canvas in a few guided steps, choose courses, and keep their data fresh on a schedule, with a history of every change and an honest status. The login sits behind one boundary, proven by running the same tests with a token and with a simulated official login. Build [part 01a](#part-01a-foundation) first.

### User Story
As a student, I want to connect Canvas in a few minutes and trust that the data is fresh, or be told plainly when it is not, so that I never plan on old information.

### Problem -> Solution
An empty app -> followed courses that sync hourly, keep every change, and say when something is wrong.

### Metadata
- **Complexity**: Large (about 35 small files, half of them tests)
- **Source PRD**: [docs/prd/01-canvas-connection.md](../prd/01-canvas-connection.md), S1-01 to S1-23
- **Covers proof**: PRD part 9 "Canvas access"

### What Section 0 decides
| Result | What changes here |
|---|---|
| 0E: personal use refused | Tasks 2, 5 and 6 stop at the fake Canvas, and no real token is used. Tasks 1, 3 and 4 stay, because the calendar link and uploads use them. Section 2 comes next. |
| 0A: a data type is blocked in some courses | Nothing. "Blocked" is a normal outcome, and Section 2 offers uploads. |
| 0A: files can't be read when the Files page is hidden | Remove the "collect file ids" step in Task 4 |
| 0A: how Canvas answers for blocked pages | Task 2 asks "does the login still work?" and does not rely on 401 or 403 alone. Only the fake's examples change. |
| 0A: field names differ | The mapping file in Task 4, and the fake |

**Confirm in 0A** (unverified, not looked up again because Canvas's policy also covers its documentation): `/users/self` and its fields; which code a blocked page returns; `time_zone` on courses; `access_restricted_by_date`; the `Retry-After` and rate headers; whether file downloads redirect to another host; the address of the token page (`/profile/settings`).

### UX Design
```
Connect Canvas                                     Step 2 of 3
 1 Your school's Canvas address   [ school.instructure.com ]  OK
 2 Make a token   (drawing)  Account > Settings > New Access Token
                  [Open that page in Canvas]
   Paste it here  [ ********** ]     Expires on [ 2027-01-25 ]
   [Check]        Problem: "Canvas refused this token. Copy it again;
                  it is shown only once."
 3 "Hello, Sam Example. Choose your courses"
   [x] BIO 101   Fall 2026          short name [Bio]  color [blue]
   [ ] Advising  no term dates, probably not a class
   [Show 41 older courses]
```

| Touchpoint | Behavior |
|---|---|
| Status line, every screen | "Working, synced 12 min ago", "Expires in 3 days. [Replace token]", "Expired. Showing data from Tue 4:10 pm", "Blocked by your school", "Offline" |
| Courses screen | Each course: last sync, what was read, what is blocked, recent changes. [Sync now] |
| Replace token | One box and one date, under a minute. The old token stays until the new one is proven. |

### Mandatory Reading
[Part 01a](#part-01a-foundation): all "Patterns to Mirror", and "Core data model". `docs/plans/SHARED.md`. `docs/prd/01-canvas-connection.md`. [Section 0 plan](00-prove-the-risks.plan.md), "Canvas endpoints for 0A". `docs/results/00-results.md`, once it exists.

### External Documentation
Canvas facts come only from the tables in the [Section 0 plan](00-prove-the-risks.plan.md), checked 2026-12-26: the token goes in the `Authorization` header, lists give 10 items a page and a `Link` header with the next address, 429 means slow down, and one request at a time is unlikely to be throttled. Announcements cover only 14 days unless dates are set. No new libraries.

### Patterns to Mirror
From [part 01a](#part-01a-foundation), planned and not yet real code: NAMING_CONVENTION, ERROR_HANDLING, LOGGING_PATTERN, REPOSITORY_PATTERN, SERVICE_AND_ROUTE_PATTERN, ACTIVITY_PATTERN, JOB_PATTERN, TEST_STRUCTURE.

This plan adds three, also **planned, not yet real code**.

#### CANVAS_BOUNDARY
```ts
// src/server/canvas/canvas-source.ts - what the rest of the app may use
export interface CanvasSource {
  whoAmI(): Promise<CanvasPerson>;                              // { externalId, name, timeZone }
  listCourses(): Promise<CourseInput[]>;
  read(course: CourseRef, kind: RecordKind): Promise<ReadResult>;
  openFile(file: FileRef): Promise<ReadableStream<Uint8Array>>;
}
export type ReadResult =
  | { outcome: "ok"; records: RecordInput[]; isComplete: boolean } // false: nothing may be marked removed
  | { outcome: "blocked" }                                      // the login works, this page is closed
  | { outcome: "failed"; error: AppError };                     // try again later, change nothing

// src/server/canvas/login.ts - known only inside src/server/canvas
export interface CanvasLogin {
  readonly kind: "token" | "official_login";
  getAccess(): Promise<Secret>;        // renews by itself when the access is about to end
  renewAfterRefusal(): Promise<boolean>; // true: try the request once more. A token always says false.
}
```
`token-login.ts` is the only implementation in `src/`. `tests/support/simulated-official-login.ts` is the second. It is not shipped, because the PRD says unused versions are not built.

#### IMPORT_PATTERN
```ts
// src/server/sources/import-records.ts - the ONE way outside data enters the database, from any source
export function importRecords(db: OwnerDb, batch: {
  sourceId: string; courseId: string | null; kind: RecordKind;
  records: RecordInput[];
  isComplete: boolean;                  // only then may missing items be marked removed
  runId: string | null;
}, now: Date): ImportSummary;           // counts, and the list of changes
```
Section 2's calendar link and uploads call this same function with their own `sourceId`. It writes `source_record` and `record_change` only.

#### RECORD_SHAPE
```ts
// src/shared/sources/records.ts - no Canvas words: a calendar link must be able to fill the same form
export const recordKinds = ["assignment", "module", "page", "file", "announcement", "syllabus", "calendar_event"] as const;
export const assignmentPayload = z.object({
  descriptionHtml: z.string().nullable(), pointsPossible: z.number().nullable(),
  opensAt: z.string().nullable(), closesAt: z.string().nullable(), handInTypes: z.array(z.string()),
  submission: z.object({ state: z.enum(["handed_in", "not_handed_in", "graded", "excused", "unknown"]),
    submittedAt: z.string().nullable(), score: z.number().nullable(), isLate: z.boolean().nullable(), isMissing: z.boolean().nullable() }).nullable(),
});  // one schema per kind. Null means "this source does not say", never "no".
```
`RecordInput` is `{ externalId, title, webUrl, dueAt, payload }`. A later section may add kinds and optional fields.

### Files to Change
| File | Action | Justification |
|---|---|---|
| `src/server/core/migrations/0002-canvas.sql` | CREATE | `source`, `connection`, `course`, `source_record`, `record_change`, `sync_run`, `sync_part` |
| `src/shared/sources/records.ts`, `compare-records.ts` | CREATE | Record shapes, and what changed (pure) |
| `src/shared/canvas/`: `connection-state.ts`, `expiry-reminder.ts`, `sync-timing.ts`, `summarize-run.ts`, `suggest-courses.ts` | CREATE | Pure rules |
| `src/server/sources/import-records.ts` | CREATE | IMPORT_PATTERN |
| `src/server/core/public-fetch.ts` | CREATE | The one way to open an address outside Canvas (Task 2) |
| `src/server/canvas/`: `canvas-source.ts`, `login.ts`, `token-login.ts`, `client.ts`, `address.ts`, `endpoints.ts`, `map-records.ts`, `connect.ts`, `courses.ts`, `sync.ts`, `files.ts`, `routes.ts` | CREATE | The connection |
| `src/web/canvas/`: `ConnectPage.tsx`, `ReplaceToken.tsx`, `ChooseCourses.tsx`, `CoursesPage.tsx`, `steps/*.svg` | CREATE | Screens |
| `src/web/core/StatusLine.tsx`, `src/shared/errors.ts`, `src/server/app.ts` | UPDATE | Connection states, new error codes, routes |
| `tests/support/fake-canvas/`: `server.ts`, `state.ts`, `sample-courses.ts`; `tests/support/simulated-official-login.ts` | CREATE | The fake |

### NOT Building
- Official login for real, the calendar link, uploads, reading file contents, or matching items between sources.
- Tasks, facts, or a Course page. The Courses screen shows only what arrived and what changed.
- Grade weights (`assignment_groups`) and quiz limits. Sections 2 and 9 add them as new record kinds: one endpoint and one mapping each.
- Phone messages. Section 5 sends what `expiry-reminder.ts` and the connection state already decide.
- Webhooks, parallel requests, or a general plug-in system.

### Step-by-Step Tasks

#### 01b, Task 1: Records, history and the import function (S1-12, S1-13)
- **ACTION**: Write migration `0002`, `records.ts`, `compare-records.ts`, `import-records.ts`.
- **MIRROR**: MIGRATION_PATTERN, IMPORT_PATTERN, RECORD_SHAPE
- **IMPLEMENT**: `source_record` is unique on `(owner_id, source_id, kind, external_id)`, so two assignments with the same name stay two. It also has `content_hash`, `first_seen_at`, `last_seen_at`, `stored_sha256`, `stored_version`.
- **IMPLEMENT**: `compareRecords(previous, incoming, isComplete)` returns `added`, `changed` (field, old, new), `removed` and `returned`. `removed` is always empty when `isComplete` is false. A removed item keeps its data and history, and clears `removed_at` if it comes back.
- **GOTCHA**: leave out values that change on every request, such as signed file addresses, or every sync reports changes.
- **VALIDATE**: unit tests for each result, same names, an incomplete list, an item that returns, and an unchanged second run (zero changes). The same tests run with a `calendar_link` source that fills only title and date.

#### 01b, Task 2: The Canvas client (S1-15, S1-23)
- **ACTION**: Build `address.ts`, `login.ts`, `token-login.ts`, `client.ts`.
- **IMPLEMENT**: `normalizeAddress` accepts `school.instructure.com` or a full address and returns an `https` origin. It refuses `http`, IP addresses, `localhost`, and addresses with a user name in them. Only tests can allow the fake's local address, through `createApp`, never through a setting.
- **IMPLEMENT**, one function for every request:
```
GET only. One request at a time per connection. 30-second limit.
the address must be on the saved Canvas origin, including every "next" page
429 (or 403 with a rate-limit message): wait Retry-After, else 2, 4, 8, 16, 32 s; then "failed"
network error or 5xx: retry twice, then "offline"
answer is not JSON (a wifi sign-in page, maintenance): "offline", never "empty"
401 or 403: renewAfterRefusal() and one retry; still refused -> is /users/self still accepted?
    yes -> this page is "blocked"          (ask every time: an older "yes" may be out of date)
    401 -> "login_refused", stop the run   403 -> "blocked_by_school", stop the run
404 on a list -> "blocked" (page turned off)
follow Link rel="next" to the end; if any page fails, the whole list is "failed"
```
- **IMPLEMENT**: check every answer with a loose Zod schema. One bad item is skipped, logged by id and counted, and makes the list incomplete. It does not lose the course.
- **IMPLEMENT**: a file download may redirect to another `https` host. Follow it without the token, through `openPublicUrl` in `src/server/core/public-fetch.ts`. Section 2's calendar link uses it too, so it lives outside the Canvas folder:
```
openPublicUrl(url, { maxBytes, timeoutMs, signal }) -> { stream, contentType, finalHost }
https only, port 443, no user name in the address, at most 5 redirects, each checked again from the top
host is an IP address: check it directly (Node does not call lookup for those)
otherwise https.request with our own lookup: resolve all addresses, refuse if ANY is not public,
    and connect to exactly those, so a second DNS answer can't swap in a private one
not public: every block marked "not globally reachable" in the IANA special-purpose lists, plus multicast
    (224.0.0.0/4, ff00::/8), 192.88.99.0/24, 64:ff9b::/96, 2001::/23 and 2002::/16, in one net.BlockList
stop at maxBytes while reading. Errors name the host only, never the path or query.
```
- **GOTCHA**: Node may call `lookup` with `all: true`, and then expects a list. Use `agent: false`, so no connection opened by other code is reused.
- **GOTCHA**: a half-read list must never count as complete, or real items would be marked removed.
- **GOTCHA**: Canvas text is information only. It is never shown as raw HTML, and never run.
- **VALIDATE**: a test for each line above, plus: a "next" link to another site is refused and gets no token; a login that dies between two pages stops the run; `openPublicUrl` refuses `127.0.0.1`, `[::1]`, `::ffff:10.0.0.1`, `169.254.169.254`, `100.64.0.1`, a name that resolves to both a public and a private address, and a redirect to any of them.

#### 01b, Task 3: The fake Canvas and the simulated official login
- **ACTION**: Build `tests/support/fake-canvas/` with Node's `http`, on a random local port, and `simulated-official-login.ts`.
- **IMPLEMENT**: the fake uses the test's clock and made-up courses. Tests can tell it to:

| Ability | For |
|---|---|
| Split lists into pages, with `Link` headers | S1-10 |
| Answer 429 for the next N requests, and count requests at the same moment | S1-15 |
| Answer 401 to an ended login, and 401 **or** 403 to one closed page | S1-23 |
| Add, change, move, remove and bring back items; shift all dates by a week | S1-12, S1-13 |
| Fail halfway through a list, time out, or return an HTML page | S1-14 |
| Hide the file list while single files still open; redirect a download | S1-10, S1-16 |
| Publish an empty course all at once; drop a course; hold 200 old ones | Edge cases |
| Be a second person | S1-22 |

- **IMPLEMENT**: the simulated login has a one-hour access and a renewal, matching PRD part 15. It renews when under 5 minutes are left, or after a refusal. It can be told to refuse, as when a school removes approval. The fake checks the time itself, so an old access really fails.
- **IMPLEMENT**: `describeForEachLogin(name, tests)` runs a group of tests with both logins. Tasks 4 to 7 and 10 use it.
- **VALIDATE**: the fake has its own short test, and a sync that lasts 3 simulated hours passes with the official login, renewing at least twice.

#### 01b, Task 4: Read every kind of data (S1-10)
- **ACTION**: Build `endpoints.ts`, `map-records.ts`, `canvas-source.ts`.
- **IMPLEMENT**: endpoints exactly as in the Section 0 table, with 100 items a page. Syllabus and term dates come with the course. Submission status comes with the assignment. Module items are stored inside their module. Both calendar event types are read; an event that is really an assignment is skipped, because the assignment is already there.
- **IMPLEMENT**: if the file list is blocked, collect file ids from module items and from links in pages, the syllabus, descriptions and announcements, and read each one. This list is never `isComplete`.
- **IMPLEMENT**: only the assignment list and the course list decide hand-in status and scores. Scores are stored, never logged, and not shown until Section 9.
- **GOTCHA**: announcements need a **fixed** start date: the term start, or 180 days before the course was first seen. A start date that moves with today would make old announcements look removed.
- **GOTCHA**: a finished or locked course may answer with almost no fields. Mark the course "closed", keep its data, and change nothing else.
- **VALIDATE**: for both logins, every kind arrives with the right count and fields, and a missing field becomes null.

#### 01b, Task 5: Connect and replace the token (S1-01, S1-02, S1-03, S1-22)
- **ACTION**: Build `connect.ts`, its routes, `ConnectPage.tsx`, `ReplaceToken.tsx`.
- **IMPLEMENT**: check the address without a token first, then the token with `/users/self`. Nothing is saved until both work. The token is saved with `saveSecret` and wrapped in `Secret` as soon as it arrives.

| Cause | How it is recognized | Message says |
|---|---|---|
| `wrong_address` | The name does not exist while `instructure.com` does, or it does not answer like Canvas | Check the address, with an example |
| `offline` | Neither name can be found, or an HTML sign-in page answers | Check the internet or the wifi sign-in page |
| `login_refused` | 401 | Copy the token again, or make a new one |
| `blocked_by_school` | 403 on `/users/self` | The school blocks this. What still works, and whom to ask. |

- **IMPLEMENT**: expiry defaults to 30 days from today, and must be in the future. A date over 30 days away gets a gentle warning, since Canvas limits student tokens to 30 days.
- **IMPLEMENT**: replacing compares `canvas_user_id`. A different person is refused with `different_canvas_user`, and nothing changes. Otherwise swap the token and date in one transaction, record it in the activity log with `undo: null`, and sync.
- **GOTCHA**: the token field is `type="password"` with `autocomplete="off"`, cleared after sending. No route ever returns the token, not even its last letters.
- **VALIDATE**: a test for each cause, a wrong person, and that the old token still works after a failed replacement. By hand: a stranger to the app connects in under 5 minutes, and replacing takes under one.

#### 01b, Task 6: Choose courses (S1-04, S1-05)
- **ACTION**: Build `suggest-courses.ts`, `courses.ts`, `ChooseCourses.tsx`.
- **IMPLEMENT**: tick a course when the user is a student in it and today is inside its term, or the term starts within 60 days. Untick the rest, and show the reason in words: "ended in May", "no term dates, probably not a class", "you are not a student here". The user's choice always wins.
- **IMPLEMENT**: active courses are listed first. Older ones load only when asked.
- **IMPLEMENT**: the short name defaults to the course code. The eight colors are the `data-course` values in `styles.css`, always next to the name.
- **IMPLEMENT**: following, unfollowing and renaming go in the activity log with undo. Unfollowing stops the sync and keeps the data.
- **GOTCHA**: Canvas does not say which courses give no credit. This is a guess from term dates, so the reason must be visible.
- **VALIDATE**: unit tests for each reason, 200 old courses, an unpublished course, and undo.

#### 01b, Task 7: Sync (S1-11, S1-12, S1-14, S1-15, S1-17)
- **ACTION**: Build `sync.ts` as a job, `sync-timing.ts`, `summarize-run.ts`, and "Sync now".
- **MIRROR**: JOB_PATTERN, IMPORT_PATTERN, ACTIVITY_PATTERN
- **IMPLEMENT**:
```
one run at a time; "Sync now" during a run joins it
whoAmI: refused, blocked or offline -> save that problem, stop, keep all data
course list -> new courses are offered, missing ones marked removed, their data kept
for each followed course that is due, nearest deadline first; for each kind:
    read -> importRecords in its own transaction -> save the outcome in sync_part
finish: ok | partial (names what failed) | failed; then one activity entry per course
```
- **IMPLEMENT**, timing (pure): every 60 minutes; every 30 when the course has something due within 72 hours. At once after waking, after starting, or on demand, if the last run is over 10 minutes old. A blocked kind is tried again once a day.
- **IMPLEMENT**, summary (pure): 5 or more changes of the same field in one course become one line: "Bio: 30 due dates moved, all 7 days later". Fewer are listed one by one, with old and new values.
- **IMPLEMENT**: the first sync of a course says "added 40 items" once.
- **GOTCHA**: a crash can leave a run marked "running". At start, mark such runs failed.
- **VALIDATE**, for both logins: a moved due date appears after the next sync with its history; a removed item is marked; a half-failed run keeps the good parts and names the bad; a bulk shift gives one entry; five days off gives one run; never two requests at once.

#### 01b, Task 8: Connection status and reminders (S1-20, S1-21)
- **ACTION**: Build `connection-state.ts`, `expiry-reminder.ts`, and update `StatusLine`.
- **IMPLEMENT**: the state is worked out when asked, from saved facts and the current time, so it can't go stale. First match wins:

| State | When |
|---|---|
| expired | Canvas refused the login itself, or no token is saved (after a restore) |
| blocked | Canvas accepts no one: 403 on `/users/self` |
| offline | The last try could not reach Canvas |
| expiring | 7 days or fewer until the saved date, or the date has passed while Canvas still accepts the token |
| working | Otherwise |

- Always with the last successful sync. Old data stays visible in every state.
- **IMPLEMENT**: reminders at 7, 3 and 1 days. After a gap, only the nearest one is shown. Each is recorded in the activity log once and shown in the status line, with a link to the Canvas token page and to Replace token. **Until Section 5 exists, reminders appear only inside the app**, and the page says so.
- **GOTCHA**: count days in the school's time zone, not in UTC.
- **VALIDATE**: a table test of every state, each reminder day, a 5-day gap, and an official login (never "expiring").

#### 01b, Task 9: Files only when needed (S1-16)
- **ACTION**: Build `files.ts`: `ensureFile(db, recordId)`, and `GET /api/files/:recordId`.
- **IMPLEMENT**: a sync stores only a file's name, size, type and date. `ensureFile` downloads when something needs the content, and again only if the size or date changed. It writes to a temporary file, checks the size while reading, hashes it, and moves it into `file-store`.
- **IMPLEMENT**: over 100 MB, or video or audio: refused with `too_large_link_only`, and the link to Canvas.
- **GOTCHA**: send files with `Content-Disposition: attachment` and `nosniff`. A web page inside a course must never run inside the app.
- **GOTCHA**: file names are untrusted. They are shown as text, and never used as a path.
- **VALIDATE**: tests for one download on two requests, a changed file, a size that lies, a broken download (nothing kept), and a name like `..\..\x`.

#### 01b, Task 10: Whole-section proof
- **ACTION**: Write the tests that close Section 1.
- **IMPLEMENT**:
  1. **Same sync, two logins** (part 9): the full story of connect, choose, sync, change, sync. The stored records must be equal for both.
  2. **No readable token**: plant known token and renewal values, run everything including failures, backup and export. Then search every file under `STUDY_HOME` except `secret.key`, and every answer sent to the browser, for the values as plain text, URL-encoded, base64 and UTF-16.
  3. **Two users over HTTP**: ana and ben use the same course numbers. Every `GET`, and every change with the other's ids, gives 404 or only their own data. A list of all routes makes a new route fail until it is covered.
  4. **Expired login**: a clear message, all data still readable, and replacing the token continues without duplicates.
  5. **Browser story** in Playwright, at phone width and by keyboard: connect, choose, sync, see a moved date.
- **VALIDATE**: all pass. Then, **only after decision 1**, you connect the real Canvas yourself and compare two courses by hand: number of assignments, three due dates, one hand-in status. Change nothing in Canvas; wait for a real date change, and check that it shows up.
- **GOTCHA**: an AI assistant may run the fake, never the real connection. Real output stays out of the repo and the chat.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S1-01 guided setup | 5, 6 | Browser story, timed by hand |
| S1-02 expiry date | 5 | Default and past dates |
| S1-03 clear causes | 5 | One test per cause |
| S1-04 choose courses | 6 | `suggest-courses` tests |
| S1-05 (S) short name, color | 6 | Rename and undo |
| S1-10 read all nine kinds | 4 | Counts and fields, both logins (submission status is inside the assignment) |
| S1-11 schedule, wake, on demand | 7 | `sync-timing` tests |
| S1-12 changes and history | 1, 7 | Compare tests, moved date |
| S1-13 removed, not deleted | 1, 7 | Removed and returned |
| S1-14 keep the good parts | 7 | Half-failed run |
| S1-15 respect limits | 2, 7 | 429, one request at a time |
| S1-16 files when needed | 9 | Download count |
| S1-17 (S) near deadlines more often | 7 | `sync-timing` tests |
| S1-20 one state, last sync | 8 | State table test |
| S1-21 reminders | 8 | 7, 3, 1 and a gap |
| S1-22 replacing loses nothing, right person | 5, 10 | Wrong person refused, no duplicates |
| S1-23 expired or blocked page | 2 | 401 and 403, each with a working and a dead login |
| S1-30 to S1-36 | 01a | [Trace table there](#part-01a-foundation) |
| Done: courses sync, a changed date appears | 7, 10 | Moved date, real courses by hand |
| Done: same tests, token and official login | 3 to 7, 10 | `describeForEachLogin` |
| Done: backup restores and runs | 01a, Task 9 | Clean restore |
| Done: two users kept apart | 10 | Two users over HTTP |
| Done: expired token is clear, data usable | 8, 10 | Expired login |
| Done: no readable token | 10 | Token search |
| Part 9: Canvas access | 10 | Same sync, two logins |

### PRD edge cases
| Case | Handled in |
|---|---|
| Hundreds of old courses | Task 6: loaded only when asked, never synced |
| Unpublished, then everything at once | Task 7: "added 40 items" once |
| Course dropped or added | Task 7: data kept, new course offered |
| Every date shifted by a week | Task 7: one summary |
| Two assignments with the same name | Task 1: Canvas id decides |
| 11:59 pm, midnight, another time zone | UTC stored, shown in the course's zone (01a, Task 7) |
| Very large file or video | Task 9 |
| PC off for five days | Tasks 7, 8: one sync, one reminder |

### Validation Commands
The same as in [part 01a](#part-01a-foundation): `npm run check`, `npm test`, `npm run build`, `npm run test:e2e`. EXPECT: all pass, without internet. The tests must never contact a real Canvas: `makeTestApp` refuses any address that is not local.

### Acceptance Criteria
- [ ] All tasks done, and every trace row has a passing test
- [ ] The six "Done when" lines in the PRD are ticked, with the real-course check done by the user, or Section 1 stays "waiting for 0E"
- [ ] Nothing outside `src/server/canvas` knows how the login works. `architecture.test.ts` checks that no other folder imports `login`, `token-login` or `client`.
- [ ] The private-words check from Section 0, Task 2 passes before every commit. Without your private list it cannot run: then only made-up data is used, and the debrief says so.

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| The school or Instructure does not allow it | Medium | High | Everything is built on the fake. The import function also serves the calendar link and uploads. |
| Real Canvas answers differ from the fake | High | Medium | 0A results update the fake first, then the mapping |
| A misread answer marks real work as removed | Medium | High | Only complete lists count, nothing is deleted, and items can return |
| A first sync of many pages is slow | Medium | Low | One request at a time is polite. Progress is shown per course. |
| Reminders go unseen before Section 5 | Medium | Medium | Shown on every screen, and old data stays usable |

### Notes
- **For Section 2**: call `importRecords` for the calendar link and uploads. Add quiz limits (S2-12) and grade groups as new record kinds. Descriptions, pages and the syllabus are stored as untrusted HTML text.
- **For Section 5**: send messages from `connectionState` and `dueReminder`. Don't work them out again.
- **Confidence**: 7 out of 10. The logic is well covered by the fake. The uncertain part is how this school's Canvas really behaves.
