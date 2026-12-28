# Implementation plan: Section 1, Foundation and Canvas connection

The one plan for this section. It has 2 parts, built in this order. Finish one part, run its checks and commit before starting the next.

| Part | What works after it |
|---|---|
| [01a Foundation](#part-01a-foundation) | An empty, private desktop app that starts with Windows, lives in the tray, backs itself up and can be restored |
| [01b Canvas connection](#part-01b-canvas-connection) | Your courses come in from Canvas every hour, and you see what changed |

Inside a part, "this plan" means that part, and "Task 3" means that part's Task 3. A task in another part is written with its label, such as "01a, Task 3".

## Needs the user

### For part 01a
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | **Before this section starts**: update Rust once with `rustup update stable`. The PC has 1.92, and the libraries ask for 1.96. | None. Task 1 checks it and stops if it is older. Everything else that is needed was there on 27 December 2026 ([list](SHARED.md#what-the-pc-needs-to-build-it)). |
| 2 | The look of the screens. | Done: approved on 27 December 2026 ([DESIGN.md](../../DESIGN.md)). |
| 3 | Install the finished app with its `-setup.exe`. It isn't signed, so Windows may warn you ([what you will see](SHARED.md#a10-installer-versions-and-updates)). | A chat builds the installer and never runs it. |
| 4 | Start with Windows, after you sign in, hidden in the tray. | On in the installed app, with a switch in Settings. |
| 5 | Turn on Windows **device encryption** (Settings, Privacy & security, Device encryption). It is what protects your data if the PC is stolen. | The app works without it, and Settings recommends it. |
| 6 | A second backup folder, such as a cloud drive. Backups hold course data and scores, unencrypted. | Off. Backups stay on the PC. |

### For part 01b
| # | Decision | Default until you say otherwise |
|---|---|---|
| 1 | May the app connect to the real Canvas? You said yes to testing 0A with your own token. | Built and tested against a fake Canvas first. It connects to the real one if 0A worked and the school has not said no. |
| 2 | Pictures for the setup steps | Simple drawings. Real screenshots could show private data in a public repo. |
| 3 | When a new course appears in Canvas | The app shows it and asks. It never follows one by itself. |
| 4 | Largest file to download | 100 MB. Videos and audio are always linked, never downloaded. |

## Part 01a: Foundation
### Summary
First the smallest real Tauri app, to prove the shape. Then the base every later section stands on: database with an owner on every record, secrets in Windows' own store, safe logs, activity log with undo, jobs, one set of routes for window and phone, web shell, backup and restore, and starting with Windows. Canvas itself comes in [part 01b](#part-01b-canvas-connection), which needs this one finished.

### User Story
As a student, I want an app that starts by itself, keeps my data safe and private, and can come back from a backup, so that I can rely on it for a semester.

### Problem -> Solution
No usable code exists -> one desktop program that owns the data, plus an empty set of screens that later sections fill in.

### Metadata
- **Complexity**: Large (about 55 small files)
- **Source PRD**: [docs/prd/01-canvas-connection.md](../prd/01-canvas-connection.md), S1-30 to S1-36
- **Covers proofs**: PRD part 9 "Where it runs" and "Number of users"

### What Section 0 decides
Section 0 has no results yet. The design below is the default, and only these parts depend on it.

| Result | If it differs, change |
|---|---|
| 0D-5: what happens after a restart, before and after signing in | Only the sentence in Settings that says when the app comes back |
| 0D-3: Tailscale fails on campus wifi | Nothing here. The phone then needs mobile data, see 05b. |
| 0D-1, 0D-2: messages don't arrive in time | Nothing here. Section 5 changes its sender. |

### UX Design
What is on the screens and in which order. How it looks comes from the approved `DESIGN.md`.
```
every screen:  status line, always in words, then the screens that exist so far (Courses, Settings)

Settings
  Backup    Last: today 3:02 am, OK                [Back up now]
            Second folder: none                    [Change]
            [Restore...]  [Export everything]  [Delete everything]
  This PC   Start with Windows: on                 [Turn off]
            Version 0.1.0
  Phone     Off                                    [Turn on]
            "sam@example.com wants access"         [Allow] [Refuse]
```

| Touchpoint | Behavior |
|---|---|
| First start | Opens on "Connect Canvas" (01b) or "Restore a backup" |
| Close the window | The app goes on in the tray. The first time, it says so once. |
| Tray icon | Open, Quit. Sync now and the last sync come with 01b. |
| Restore | Lists backups by date, says what will be replaced, makes a safety backup first, then restarts by itself |
| Delete everything | Type DELETE, choose whether backups go too. The page then links to Canvas to delete the token there. |

### Mandatory Reading
`docs/PRD.md` parts 3, 9, 10, 11. [SHARED.md](SHARED.md), all of it: its [Architecture](SHARED.md#architecture) is the reasoning behind every task here, with the evidence. `docs/prd/01-canvas-connection.md`. Do **not** read or copy the old app in git history.

### External Documentation
Checked 27 December 2026. The pages behind the decisions are linked in SHARED's Architecture. These are needed in addition while building.

| Topic | Source | Key takeaway |
|---|---|---|
| Config file | [Reference](https://v2.tauri.app/reference/config/) | A second file is merged over the first. For the development build `build.rs` does it, by the variable `TAURI_CONFIG`, so that a plain `cargo build` gets it too. |
| SQL parameters | [rusqlite `Error`](https://docs.rs/rusqlite/latest/rusqlite/enum.Error.html) | Binding a name that the statement doesn't have gives `InvalidParameterName`. The owner rule uses this. |
| SQLite copy | [VACUUM](https://www.sqlite.org/lang_vacuum.html) | `VACUUM INTO` makes a consistent copy while in use. The target must not exist. An interrupted copy can be corrupt. |
| Panics in a request | [`catch_panic`](https://docs.rs/tower-http/latest/tower_http/catch_panic/index.html) | Turns a panic in a handler into an answer |
| Opening an address or folder | [Opener plugin](https://v2.tauri.app/plugin/opener/) | Has Rust functions `open_url` and `open_path`. The web side gets no permission for it. |
| Licenses and known holes | [`cargo-deny`](https://embarkstudios.github.io/cargo-deny/) | One command checks both for all crates |
| Tailscale Serve | [Docs](https://tailscale.com/docs/features/tailscale-serve), [source](https://github.com/tailscale/tailscale/blob/main/ipn/ipnlocal/serve.go) | Adds `Tailscale-User-Login`, after removing any copy the caller sent. **People you shared the PC with can also reach it.** The `Host` header is passed on. Public "funnel" traffic carries `Tailscale-Funnel-Request`. |

### Chosen libraries
| Library | For | Why this one |
|---|---|---|
| `tauri` 2, `tauri-build`, plugins `single-instance`, `opener`; `windows-registry` for start with Windows | Window, tray, installer, one copy, start with Windows, the student's browser | The owner's choice, and the official plugins |
| `axum`, `tower-http`, `tokio` | Routes, for window and phone | Can be called without a port. `tokio` is Tauri's runtime already. |
| `rusqlite` with `bundled`; `serde_rusqlite` | Database; a row to a struct by column names | SQLite inside the program, full-text search included. The second one also turns [0 and 1 into `bool`](https://docs.rs/serde_rusqlite/latest/serde_rusqlite/). |
| `serde`, `serde_json`, `ts-rs` with `jiff-impl` | Data in and out, types for the web side | One struct gives the check, the JSON and the TypeScript type |
| `jiff`, **version 0.2, not 1** | Days, moments, time zones | Brings the zone list along on Windows. [`ts-rs` 12](https://crates.io/crates/ts-rs/12.0.1/dependencies) and [`schemars` 1](https://crates.io/crates/schemars/1.2.3/dependencies) know only 0.2. `rusqlite`'s own `jiff` feature wants 1.0 and stays off: moments are stored as text. |
| `keyring-core`, `windows-native-keyring-store` | Secrets | Windows' own store. The second one only in `src-tauri`. |
| `tracing`, `tracing-subscriber` | Logs | Takes our own output, which scrubs |
| `uuid`, `sha2`, `async-trait` | Ids, file hashes, traits with async functions | Small and common |
| `react`, `react-dom`, `react-router`, `@tauri-apps/api` | Screens. Router in its simple "declarative" mode. | Messages link straight to a screen |
| build and tests: `@tauri-apps/cli`, `typescript`, `vite`, `@vitejs/plugin-react`, `@playwright/test`, `@biomejs/biome`, `cargo-deny` | | Playwright uses the installed Edge (`channel: "msedge"`), so no browser download |

Not chosen: an ORM (plain SQL is short and visible), a data-fetching library, a CSS framework, a second test runner for the web side, a file-dialog plugin (a folder is typed or pasted).

### Patterns to Mirror
All of these are **planned, not yet real code**. Later plans cite them by heading.

#### NAMING_CONVENTION
Rust files, functions, fields, tables and columns are `snake_case`, tables singular, types `PascalCase`. React files are `PascalCase.tsx`, other web files `kebab-case.ts`. Functions start with a verb. JSON and generated types keep the Rust names ([Names in two languages](SHARED.md#names-in-two-languages)). Moments end in `_at` (`Timestamp`, UTC text `2026-10-06T03:59:00Z`), plain dates in `_on` (`Date`, `2026-10-06`), amounts carry a unit (`size_bytes`). `Id(String)` holds a UUID as text. New ones are made in the engine.

#### ERROR_HANDLING
```rust
// crates/engine/src/core/errors.rs - in the engine, because Rust lets only the crate that owns AppError write IntoResponse and From for it
#[derive(Serialize, TS)] #[serde(rename_all = "snake_case")]
pub enum ErrorCode { BadRequest, NotFound, Forbidden, Conflict, Offline, LoginRefused, Internal }   // each area adds its own here
pub struct AppError {
    pub code: ErrorCode,
    pub message: String,                                // for the student: what happened, and what to do
    pub context: Vec<(&'static str, String)>,           // for the log: ids and names of steps, never contents
    pub source: Option<Box<dyn Error + Send + Sync>>,
}
pub type Result<T> = std::result::Result<T, AppError>;
impl IntoResponse for AppError { .. }                   // the answer below. From<rusqlite::Error> and the like: Internal, with the cause in `source`
// Every failed request answers: { "error": { "code": "offline", "message": "words for the student" } }
```
`crates/rules` doesn't know `AppError`. A rule that can say no answers with a small enum of its own, and the engine turns it into words. An error that isn't an `AppError` becomes `Internal` with a general message, and the details go to the log only. A panic is a bug, never a way to report something.

#### LOGGING_PATTERN
```rust
// crates/engine/src/core/secret.rs
pub struct Secret(String);                              // new() also tells the scrubber the value
impl Secret { pub fn reveal(&self) -> &str }            // called only where the value is sent or stored
impl Debug for Secret { /* "[secret]" */ }              // no Display, no Serialize, no Clone
// crates/engine/src/core/log.rs - the only place that sets up logs. JSON lines, through one writer that scrubs.
tracing::info!(area = "backup", step = "copy", files = 12, "backup finished");
```
Two locks: `Secret` can't print itself, and the writer replaces every known secret value. Never log request bodies, headers, Canvas answers, document text, chat or grades. One file a day in `logs\`, kept 14 days.

#### REPOSITORY_PATTERN
```rust
// crates/engine/src/core/owner_db.rs - only core/ and backup/ may name rusqlite
impl Engine {
    // The one way to the database. Runs on a blocking thread and holds the lock until `work` returns.
    pub async fn with_db<T: Send + 'static>(&self, owner: &Id, work: impl FnOnce(&OwnerDb) -> Result<T> + Send + 'static) -> Result<T>;
}
impl OwnerDb<'_> {                                      // borrows the held connection. Never locks again.
    // Always binds :owner_id. SQL that forgets it fails with InvalidParameterName. A parameter without a value fails too.
    pub fn all<T: DeserializeOwned>(&self, sql: &str, params: Params) -> Result<Vec<T>>;     // a row becomes a struct by column names (serde_rusqlite)
    pub fn get<T: DeserializeOwned>(&self, sql: &str, params: Params) -> Result<Option<T>>;
    pub fn run(&self, sql: &str, params: Params) -> Result<usize>;                           // rows changed
    pub fn transaction<T>(&self, work: impl FnOnce() -> Result<T>) -> Result<T>;             // an inner one joins, any error rolls back all
    pub fn services(&self) -> &Services;                // Registry, Platform, AI queue. No other global state.
}
// crates/engine/src/core/settings.rs - the one list. Later sections add lines here.
pub const SYNC_MINUTES: Setting<u32> = Setting { key: "sync_minutes", fallback: || 60, is_ok: |v| *v >= 15 };
pub fn read_setting<T>(db: &OwnerDb, setting: &Setting<T>) -> Result<T>;     // a stored value that no longer fits gives the fallback, and a log line
pub fn save_setting<T>(db: &OwnerDb, setting: &Setting<T>, value: &T) -> Result<()>;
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
A column with JSON text is a field of our own type `Json<T>` (in `owner_db.rs`), which reads and writes that text. Joins always match on `owner_id` as well as the id. An inner transaction that failed can't be ignored: the outermost one then rolls back even if its own work returned `Ok`.

#### MIGRATION_PATTERN
`crates/engine/migrations/0001-core.sql`, `0002-canvas.sql`, and so on, built in with `include_str!`. At start the runner compares the highest number with `PRAGMA user_version`, makes a backup if data exists (once Task 9 is built), then runs each new file in one transaction. A file that has been merged is never edited. A database newer than the app is refused, with a clear message in a window.

#### SERVICE_AND_ROUTE_PATTERN
```rust
// crates/engine/src/<area>/<thing>.rs: OwnerDb first, the current time passed in, no request types
pub fn rename_course(db: &OwnerDb, course_id: &Id, input: RenameCourse, now: Timestamp) -> Result<Course> { ... }
// crates/engine/src/<area>/routes.rs: check input, call one function, return its result
pub fn routes() -> Router<Engine> {
    Router::new().route("/api/courses/{id}/name", post(rename)).route("/api/canvas/token", post(save_token).layer(pc_only()))
}
async fn rename(State(engine): State<Engine>, caller: Caller, Path(id): Path<Id>, Input(input): Input<RenameCourse>) -> Result<Json<Course>> {
    let now = engine.now();
    engine.with_db(&engine.owner_of(&caller), move |db| rename_course(db, &id, input, now)).await.map(Json)
}
```
`Input<T>` is our own JSON extractor: unknown fields and wrong types answer `bad_request` in our error shape. Rules that decide something (what changed, what is due) are pure functions in `crates/rules`. A `GET` never changes anything. The plans write addresses as `/api/courses/:id/name`; `axum` writes `{id}`.

#### REGISTRY
```rust
// crates/engine/src/core/registry.rs - what areas add at start. No area is named in the core.
pub struct Registry { /* one BTreeMap by name for each kind of entry */ }
registry.register_undo("course_renamed", |db, data: CourseRenamed, now| ...);
// 02b adds register_answer, 03a register_change_handler, 05a register_message_kind, 08a register_chat_action and register_chat_question
// crates/engine/src/app.rs - the only list of areas
pub fn build_registry() -> Registry { let mut r = Registry::default(); settings::register(&mut r); canvas::register(&mut r); r }
```
The same name again replaces the entry, so a later section can take one over. Entries run in the order of their names.

#### ACTIVITY_PATTERN
```rust
record_activity(db, Activity { actor: Actor::User, area: "courses", kind: "course_renamed",
    summary: "Renamed BIO 101 to Bio".into(), reason: "You changed it".into(),
    undo: Some(json!({ "course_id": id, "previous_name": previous })) }, now)?;      // same transaction as the change
```
`undo_activity` runs the handler registered under `kind`, marks the entry `undone_at`, and records the undo. If the thing changed again since, the handler answers `Conflict` rather than overwriting. `undo: None` means "cannot be undone", and the summary says so. That sentence is for things that somebody did. An entry that only tells what Canvas changed, or a reminder, has nothing to undo and leaves it out.

#### JOB_PATTERN
```rust
// crates/engine/src/core/jobs.rs
#[async_trait] pub trait Job: Send + Sync {
    fn name(&self) -> &'static str;
    fn title(&self) -> &'static str;   // for the student: "The backup"
    fn is_due(&self, db: &OwnerDb, at: JobMoment) -> Result<bool>;   // { now, last_started_at, last_finished_at, has_woken_up, has_just_started }
    async fn run(&self, engine: &Engine, owner: &Id, now: Timestamp) -> Result<()>;   // with_db for each step, never across a wait
}
```
One ticker in the engine checks all jobs for each owner each minute. More than 3 minutes between two checks means that the PC slept, so `has_woken_up` is true. This needs no Windows code. A job never overlaps itself, each run is its own task, and a failure or panic is stored in `job_run` and shown, never swallowed. Five days off means one run, not five. `last_finished_at` is the last run that worked, `last_started_at` the last try. A job that failed is due again at the next check, so a job that could do harm by trying each minute looks at `last_started_at` and waits. The message of a failed job is shown as it is, so it is whole sentences that say what broke and one way to fix it: "The backup didn't work. The folder is full. Free some space." An error without words of its own gets them from the job's `title`.

#### PLATFORM
```rust
// crates/engine/src/core/platform.rs - the few things that only src-tauri can do, as functions it hands in at start
pub struct Platform { pub read_asset: .., pub open_url: .., pub open_folder: .., pub restart: .., pub set_autostart: .., pub is_autostart_on: .. }
```
It is not a layer for other operating systems. It exists so that the engine compiles and is tested without Tauri. `test-app` gives functions that write down what was asked. 01b adds `mark_from_internet`, 02a `start_reader`, 06a `free_bytes`: each in both `platform.rs` files.

#### TEST_STRUCTURE
```rust
// tests/engine/core/settings.rs mirrors crates/engine/src/core/settings.rs
#[tokio::test]
async fn a_setting_saved_by_one_owner_is_invisible_to_another() {
    let app = make_test_app(TestApp { now: "2026-10-06T12:00:00Z", owners: &["ana", "ben"] }).await;
    app.db("ana", |db| save_setting(db, &SYNC_MINUTES, &30)).await;
    assert_eq!(app.db("ben", |db| read_setting(db, &SYNC_MINUTES)).await, 60);
}
```
`make_test_app` (in `tests/support/`) uses a temporary folder, a clock that stands still until it is moved, a real database file, the mock secret store and no network. `app.request("ana", "GET", "/api/settings", None)` calls the router without a port. Made-up data only.

### Core data model
The whole contract, from PRD part 10. **Each table is created only by the section named.** Later sections may add columns and tables, but not rename these. Every table except `owner` starts with `owner_id`.

| Table | Key columns | Added by |
|---|---|---|
| `owner` | `id`, `label`, `created_at` | 1a |
| `setting` | `key`, `value` (JSON) | 1a |
| `secret_name` | `name`, `label`, `saved_at`. **Never a value**: only what should be in Windows' store, to say what is missing after a restore. | 1a |
| `activity` | `id`, `at`, `actor` (app, user), `area`, `kind`, `summary`, `reason`, `undo` (JSON), `undone_at` | 1a |
| `job_run` | `name`, `last_started_at`, `last_finished_at`, `last_error` | 1a |
| `stored_file` | `sha256`, `size_bytes`, `media_type`, `original_name`, `created_at` | 1a |
| `source` | `id`, `kind` (canvas_api, calendar_link, upload, manual), `label` | 1b |
| `connection` | `id`, `source_id`, `kind`, `base_url`, `canvas_user_id`, `expires_on`, `last_problem` | 1b |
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
<STUDY_HOME>, default: %LOCALAPPDATA%\study-app-data      (a development build: study-app-data-dev)
  data\app.db              the database
  data\files\<owner id>\ab\<sha256>   downloaded and uploaded files, named by content, never shared between owners
  backups\<stamp>\         app.db and manifest.json
  backups\files\<owner id>\  one copy of each file for all backups
  exports\<stamp>\         what "Export everything" wrote
  logs\<date>.log
  pending.json             only while a restore or "delete everything" waits for the restart
Windows Credential Manager: <identifier>/<owner id>/<name>      the secrets
```
Settings from the environment, checked once in `config.rs`: `STUDY_HOME`, `STUDY_PORT` (8787, development 8788). Everything the student can change is in the `setting` table.

### Files to Change
| File | Action | Justification |
|---|---|---|
| `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml`, `rust-toolchain.toml`, `clippy.toml`, `deny.toml`, `package.json`, `tsconfig.json`, `biome.json`, `vite.config.ts`, `playwright.config.ts`, `index.html` | CREATE | Setup |
| `.gitignore` | UPDATE | Rust and tool folders, made-up test files, the files that `npm run setup` puts into `src-tauri/resources/`, each by its own name. `versions.json` is committed. |
| `src-tauri/`: `Cargo.toml`, `build.rs`, `tauri.conf.json`, `tauri.dev.conf.json`, `capabilities/main.json`, `icons/`, `src/main.rs`, `window.rs`, `tray.rs`, `api.rs`, `platform.rs` | CREATE | The Tauri program. **The only Windows-only code.** |
| `crates/rules/`: `Cargo.toml`, `clippy.toml`, `src/lib.rs`, `src/ids.rs` | CREATE | Pure rules, the type `Id` |
| `crates/engine/`: `Cargo.toml`, `src/lib.rs`, `src/app.rs`, `migrations/0001-core.sql` | CREATE | Build the engine from parts |
| `crates/engine/src/core/`: `config`, `errors`, `secret`, `log`, `database`, `owner_db`, `secret_store`, `settings`, `activity`, `jobs`, `registry`, `platform`, `file_store`, `http`, `caller`, `phone_listener`, `access_guard`, `routes` | CREATE | Foundation |
| `crates/engine/src/backup/`: `backup.rs`, `restore.rs`, `export.rs`, `delete_all.rs`, `pending.rs`, `routes.rs` | CREATE | S1-32, S1-35, S1-36 |
| `src/web/main.tsx`, `src/web/core/` (`AppShell.tsx`, `StatusLine.tsx`, `call-api.ts`, `use-api.ts`, `show-time.ts`), `src/web/settings/`, `src/web/api-types/` (generated) | CREATE | Shell and Settings |
| `src/web/core/styles.css`, `src/web/core/screens.css`, `src/web/core/fonts/` | EXISTS | The approved look. Add to it only what `DESIGN.md` allows. |
| `scripts/setup.mjs` | CREATE | `npm run setup`: tools and files with a fixed version and hash |
| `tests/`: `Cargo.toml`, `rules/`, `engine/`, `architecture.rs`, `support/` (`make_test_app.rs`, `bin/test_app.rs`), `e2e/`, `window/` | CREATE | Tests |

### NOT Building
- Login screens or accounts (Section 11). The owner is the single row in `owner`, found in one function, `owner_of(caller)`.
- The Activity screen (Section 2). This plan stores entries and undo.
- Messages to the phone (Section 5), pop-up messages by Windows, updates by themselves, a signature (Section 11).
- Encrypted backups. Device encryption and your choice of folder cover this for now.
- Support for macOS or Linux. `src-tauri` is written for Windows, and nothing else is.

### Step-by-Step Tasks

#### 01a, Task 1: The smallest real Tauri app
- **ACTION**: First check the tools, then build one window, one tray icon, one command, one table, one test and one installer. Nothing else starts before this works.
- **IMPLEMENT**, the check of the tools. Each command only looks. **A chat installs nothing**: if a line fails, stop, and give the owner the last column.

| Command | Expected | If not, the owner runs |
|---|---|---|
| `rustc --version` | 1.96 or newer, `x86_64-pc-windows-msvc` in `rustup show` | `rustup update stable` |
| `"${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property displayName` | One line | `winget install Microsoft.VisualStudio.2022.BuildTools`, then tick "Desktop development with C++" |
| `node --version` | 22.12 or newer | `winget install OpenJS.NodeJS.LTS` |
| Free space on the disk of the repo | 15 GB | Make room |

- **IMPLEMENT**: the workspace (`src-tauri`, `crates/rules`, `crates/engine`, `tests`), written by hand and not with a starter kit. Migration `0001-core.sql` with only `owner` and `job_run`; a job `tick` that writes its time each minute; `GET /api/health` that reads it; a plain page that shows it. The page has no styling and is no screen in the sense of the look.
- **IMPLEMENT**: `api.rs` and `call-api.ts` with [the envelope](SHARED.md#a2-one-interface-for-window-and-phone), and an address that doesn't begin with `/api/` is refused. `window.rs` with `open_window()`, `tray.rs`, `--hidden`, single instance as the first plugin, `prevent_exit` on the last window. CSP and capability as in [A9](SHARED.md#a9-permissions-csp-and-what-the-web-side-may-do), without the title bar: the window keeps Windows' own frame until Task 8 brings ours. `tauri.dev.conf.json` as in [A4](SHARED.md#a4-the-database).
- **IMPLEMENT**: the app's name stands only in `tauri.conf.json`, and Rust reads it from there. Identifier `io.github.project-com.desktop`, for development with `.dev` at the end. The icon is a plain placeholder: a few blocks in the course colors of `DESIGN.md`.
- **IMPLEMENT**, for this task only: routes `/api/test/error`, `/api/test/picture`, `/api/test/upload` and `/api/test/panic`, compiled only with the feature `test-routes`, never in the installer build.
- **GOTCHA**: a release build started from `target\` is "the installed app" for Windows. So with `STUDY_HOME` set, the app never touches start with Windows, and every build that a chat starts has it set to a temporary folder.
- **VALIDATE**: the seven proofs of [A12](SHARED.md#a12-what-part-01a-task-1-has-to-prove). A chat checks 2 and 5 to 7 with `cargo test` and Playwright on WebView2's debugging port, and 3 and 4 by starting and ending the programs it built, reading `job_run`, and asking Windows for the windows of the process. The tray's menu, and 1 with a real installation, are the owner's: Task 11. Write the size of the installer, the build time and the memory with an open and a closed window into the build log.
- **If one fails**: correct SHARED first, then this plan. After three real attempts, stop and report.

#### 01a, Task 2: Commands and checks
- **ACTION**: Set up the commands, the lints, `architecture.rs` and the test support.
- **IMPLEMENT**, `package.json`, exact versions saved:

| `npm run` | Does |
|---|---|
| `check` | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `tsc --noEmit`, `biome ci .`, and that `src/web/api-types` is what Rust generates now |
| `test` | `cargo test --workspace` |
| `build` | Vite to `dist/`, then `cargo build --workspace` |
| `test:e2e` | Builds the web side and `test-app`, then Playwright in Edge |
| `test:window` | Development build with the debugging port, then the few checks of the real window |
| `audit` | `cargo deny check`, `npm audit --omit=dev` |
| `setup` | `scripts/setup.mjs`: `cargo-deny` into `.tools/` of this folder, later files such as `pdfium.dll` (02a). Exact versions, SHA-256 checked. Nothing outside the repo folder is changed. |
| `dev`, `tauri build` | The development build (`tauri dev --no-dev-server`, a script of its own, because npm can't add the flag to `tauri dev`); the installer |

- **IMPLEMENT**: lints for the workspace: `unsafe_code` denied (allowed in `src-tauri`), `unwrap_used` and `expect_used` denied outside tests, `await_holding_lock` denied. `panic = "abort"` is not set. The clippy rules for `crates/rules` are in [A1](SHARED.md#a1-what-lives-where).
- **IMPLEMENT**: `tests/architecture.rs` reads the source files and fails if: a file passes 500 lines; `crates/` names `tauri`, `windows` or `winapi`; `crates/rules` lists a crate outside the list in [A1](SHARED.md#a1-what-lives-where) or names `std::fs`, `std::net`, `std::env` or `std::time`; `rusqlite` is named outside `crates/engine/src/core` and `crates/engine/src/backup`; `reveal()` is called outside the files on a list; `src/web` names `invoke`, `fetch` or `localStorage` outside `call-api.ts` (05b adds the service worker); or `Cargo.toml` sets `panic`.
- **IMPLEMENT**: the crate `tests` with the test programs `rules`, `engine` and `architecture`, and the program `test-app` (`tests/support/bin/test_app.rs`): the engine on a random local port with fakes, `--as window` or `--as phone`, and extra addresses under `/test/` that move the clock. It isn't part of the app.
- **IMPLEMENT**: add `!tests/fixtures/**` to `.gitignore`, since Section 0 ignores all PDFs. Fixtures are always made up. Also ignore `target/`, `.tools/` and `dist/`.
- **GOTCHA**: web functions without a page (`show-time.ts`) are tested by Playwright's runner, without opening one. There is no second test runner.
- **IMPLEMENT**: `rust-toolchain.toml` says `channel = "stable"` and no number, so `rustup` never downloads another version by itself.
- **VALIDATE**: every command runs and passes. One struct with a `Timestamp`, a `Date` and an `Id` comes out as a TypeScript type with three texts, which proves that the library versions fit together. For each rule of `architecture.rs`, a broken example text makes it fail.

#### 01a, Task 3: Configuration, errors and logs
- **ACTION**: Build `config.rs`, `errors.rs`, `secret.rs`, `log.rs`.
- **MIRROR**: ERROR_HANDLING, LOGGING_PATTERN
- **IMPLEMENT**: `STUDY_HOME` must be an absolute path, not inside the repo, and not inside a folder of OneDrive, Dropbox or Google Drive (by the folder names Windows and those programs use). Scrubbing replaces each known secret, its URL-encoded and its base64 form.
- **GOTCHA**: a program with a window has no console. Logs go to the file, and errors before the log exists go to `logs\startup-error.log`. If the app can't start (newer database, folder not writable, disk full), it shows Windows' own message box with the reason, and its OK ends the program. Never nothing. (Not a web window: it must work when the web side can't.)
- **VALIDATE**: tests plant a secret in a message, a field, a nested error cause and an address, and find it in no log line; a panic is written to the log.

#### 01a, Task 4: Database, migrations and the owner rule
- **ACTION**: Build `database.rs`, `owner_db.rs`, `registry.rs`, `platform.rs`, and finish `0001-core.sql`. It has not been merged yet, so it may still change.
- **MIRROR**: REPOSITORY_PATTERN, MIGRATION_PATTERN, REGISTRY, PLATFORM
- **IMPLEMENT**: open with `PRAGMA foreign_keys = ON`, `journal_mode = WAL`, `busy_timeout = 5000`. On first start create one `owner`. `owner_of(caller)` returns it, and tests pass their own.
- **IMPLEMENT**: `make_test_app` with the folder, clock, database and `app.db(owner, work)`. Task 7 adds `request`.
- **IMPLEMENT**: a test that reads the list of tables and fails if one has no `owner_id`, or has a foreign key without it. It covers every future table by itself. Tables that `PRAGMA table_list` calls `shadow` are left out: SQLite makes them for a search table, which has the column itself (06a).
- **GOTCHA**: SQLite can't see a forgotten owner in a joined table, only in the whole statement. The composite keys and the two-owner tests cover joins.
- **GOTCHA**: `rusqlite` leaves a parameter that got no value as NULL, without an error. `OwnerDb` compares the number of parameters itself.
- **VALIDATE**: tests for SQL without `:owner_id` (fails), a parameter without a value (fails), a child pointing at another owner's parent (refused), a failed migration (nothing changed), a newer database (refuses to open), an inner transaction that fails while the outer goes on (all rolled back), a panic inside a transaction (rolled back, the next call works), 50 calls at once, and a struct with a `bool`, an `Option`, a `Date`, a `Timestamp` and a `Json<T>` written and read back.

#### 01a, Task 5: Secrets (S1-31)
- **ACTION**: Build `secret_store.rs`: `save_secret`, `read_secret`, `delete_secret`, `list_missing_secrets`.
- **MIRROR**: LOGGING_PATTERN
- **IMPLEMENT**: as in [A5](SHARED.md#a5-secrets): one entry for each owner and name, `Local` persistence, at most 2,560 bytes. `secret_name` keeps the name and a label for the student ("Canvas token"), never the value. `list_missing_secrets` compares the two.
- **What this protects**: the token in a copied database, a backup, a log or a screenshot. **What it does not**: a program already running as the student. Settings says so.
- **GOTCHA**: a missing entry is a normal result ("enter your token again"), not a crash, and all other data stays.
- **GOTCHA**: `save_secret` writes to Windows first and to the table second. If the second fails, the entry is taken back.
- **VALIDATE**: with the mock store: round trip, two owners with the same name, a missing entry, a store that fails, 2,561 bytes (refused with words). One test in `src-tauri`, with the real store and a made-up name: write, read, delete.

#### 01a, Task 6: Settings, activity, undo and jobs
- **ACTION**: Build `settings.rs`, `activity.rs`, `jobs.rs`.
- **MIRROR**: REPOSITORY_PATTERN, ACTIVITY_PATTERN, JOB_PATTERN
- **IMPLEMENT**: every setting has a name, a type, a check and a default in one list. Section 1's default is `sync_minutes` 60 (PRD part 8). Later sections add theirs.
- **IMPLEMENT**: `tick` from Task 1 goes. [Quit] waits up to 5 seconds for running jobs, then ends; every job must survive being cut off.
- **VALIDATE**: tests for undo, undo twice (refused), undo after a later change (`conflict`), a job after a 5-day gap (runs once), a job that fails and one that panics (stored, others still run), and a job still running (not started again).

#### 01a, Task 7: Routes, and private access from the phone (S1-33)
- **ACTION**: Build `http.rs`, `caller.rs`, `phone_listener.rs`, `access_guard.rs` and the core's `routes.rs`.
- **MIRROR**: SERVICE_AND_ROUTE_PATTERN
- **IMPLEMENT**: one `Router` with, from outside to inside: catch a panic, the phone's guard, which also sets `Caller`, log (method, route pattern, status, time; never the address with its values), body limit, `pc_only`, the route. The guard stands before the log, so that refused visitors can't fill it: each reason is logged once. 25 MB are set on routes named as uploads. An unknown address under `/api/` answers `not_found` in our error shape, and everything else is a web file from `read_asset`, with `index.html` for screens.
- **IMPLEMENT**: `phone_listener` runs only while the setting `phone_access` is on, on `127.0.0.1` only. Port in use: the status line says so, and the app goes on. It ends and starts without a restart of the app.
- **The guard, before every request of the phone:**

| Check | Refuses |
|---|---|
| `Tailscale-Funnel-Request` header present, or no `Tailscale-User-Login` | Anyone, if the app was made public by mistake; other programs that don't pretend |
| `Host` is the approved `*.ts.net` name. Never `localhost` or an IP address. | Websites that trick a browser on this PC into calling the app |
| `Tailscale-User-Login` equals the approved login | People the PC was shared with |
| Anything but GET or HEAD: `Origin` is that address, and the body is JSON, or `application/octet-stream` on the routes named as uploads | Other websites sending changes |

- **IMPLEMENT**: a first visit from an unknown login is refused, kept in memory, and shown in Settings in the window as "wants access". Allow and refuse are `pc_only`.
- **IMPLEMENT**: headers on every answer to the phone: the CSP of A9 for the phone, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, and `Cache-Control: no-store` on `/api/`. `GET /api/me` says who asks. `GET /api/health` returns the version, the last job errors and the age of the last backup.
- **IMPLEMENT**: `POST /api/open` (`pc_only`) opens an `https` address in the student's browser through `Platform.open_url`, or the backup or export folder, by name and not by path. Nothing else.
- **GOTCHA**: another program on this PC can knock on the port with made-up headers while phone access is on. Accepted ([A6](SHARED.md#a6-the-phone)), and written in Settings.
- **VALIDATE**: one test for each table row; each `pc_only` route as the phone (403), and the marked routes are exactly those of a written list in the test, which follows [A2](SHARED.md#a2-one-interface-for-window-and-phone); a header that claims to be the window (ignored); `/api/open` with `http:`, `file:`, `javascript:` and a path (refused); a test over all routes that no `GET` changes the database; the listener doesn't answer on the wifi address.

#### 01a, Task 8: Web shell
- **ACTION**: Build the shell, status line and Settings page.
- **IMPLEMENT**: `useApi(path)` loads through `callApi`, and returns `loading`, `data` or `error`. It refreshes when the screen is shown again and every 60 seconds. `StatusLine` lists problems in words, in an `aria-live` area.
- **IMPLEMENT**: `show-time.ts` shows a moment in a given time zone, using `Intl`. It decides nothing. Exactly midnight reads "Mon Oct 5, 12:00 am (midnight tonight)", dated to the evening it ends, never as the next morning.
- **IMPLEMENT**: the look, the parts and their class names come from `DESIGN.md` and the pages in `docs/design/`. The shell is the title bar and `.nav`, with only the screens that exist. The title bar brings its five window permissions ([A9](SHARED.md#a9-permissions-csp-and-what-the-web-side-may-do)). On the phone it is left out. The command box comes with quick add (Section 3). In any case there is a "skip to content" link, visible focus, real buttons and labels, nothing told by color alone, and use at 320 px width.
- **IMPLEMENT**: an outside link is one component, `OutsideLink.tsx`: in the window it calls `/api/open`, on the phone it is a plain link with `rel="noopener noreferrer"`.
- **IMPLEMENT**: one error boundary around everything. The window has no frame of its own, so without it an error while drawing would leave an empty window without a Close button. It shows the title bar, "This screen stopped working." and a button that loads the page again.
- **GOTCHA**: the CSP blocks `style="..."` in HTML and styles that a script adds as text. React's `style` property is allowed, since it sets each value through the page's own script.
- **VALIDATE**: Playwright opens Settings with the keyboard only, at phone and desktop width, as window and as phone (no `pc_only` part is shown). `show-time.ts` for 11:59 pm, midnight, a clock change and a PC in another time zone. `test:window`: the real window shows Settings, and an outside link opens nothing inside.

#### 01a, Task 9: Backup (S1-32, S1-35)
- **ACTION**: Build `backup.rs` as a job, and "Back up now".
- **IMPLEMENT**:
```
work in backups\.partial-<stamp>\ (delete old .partial folders first)
VACUUM INTO app.db; open the copy; integrity_check must say ok; close
copy each stored file that is not in backups\files\<owner id>\ yet, or is damaged there, and check its hash
write manifest.json last: format_version, schema_version, app_version, made_at, file hashes
rename to backups\<stamp>\
keep the newest 14; delete shared files that no kept backup lists
if a second folder is set, do the same there; its failure is reported but does not undo the first
```
- **IMPLEMENT**: due when the last good backup is over 24 hours old and the last try over an hour ago. A stored file that can't be read is tried again for a while, then told. The second folder's backups lie in `study-app-backups\` in it, one folder for one PC. The second folder must be a full path on a drive of this PC (`\\server\share` is refused), exist, be writable, and be outside `STUDY_HOME`. Settings warns that it will hold course data and scores.
- **GOTCHA**: a cloud drive may be paused or full. Show the age of **each** folder's last good backup.
- **GOTCHA**: `VACUUM INTO` holds the database's lock. Copying the files doesn't need it, so it is let go first.
- **VALIDATE**: tests for a clean copy, no secret's bytes in any backup file, a crash halfway (ignored next time), 15 backups (14 kept, no needed file lost), an unwritable second folder.

#### 01a, Task 10: Restore, export, delete everything (S1-32, S1-36)
- **ACTION**: Build `restore.rs`, `export.rs`, `delete_all.rs`, `pending.rs`.
- **IMPLEMENT**, replacing data only while nothing has it open:
```
restore: check manifest, hashes, integrity_check, and schema_version not newer than the app
  make a safety backup of the current data; build data.new\ from the backup
  write pending.json { "do": "restore" }, then Platform.restart
at the next start, before the database is opened:
  data -> data.old, data.new -> data; open it (older data is migrated)
  failed? put data.old back and say so. Worked? delete data.old, then pending.json. Then open the window, also with --hidden.
```
- **IMPLEMENT**: the old data is only deleted if the safety backup holds all of it. Otherwise it stays as `data.damaged-<stamp>`, and the student is told its name.
- **IMPLEMENT**: a backup is input from outside. Its tables, triggers and views must be those that the migrations make for its version. Phone access, the approved login and the second folder belong to the PC and not to the data: after a restore phone access is off, no login is approved, and the second folder is the one of today or none.
- **IMPLEMENT**: a crash at any line leaves a state that the next start finishes or takes back, because `pending.json` goes last. After a restore the setting `restored_at` holds the moment, so that Section 5 doesn't tell old things again. On a fresh start, "Restore a backup" takes the path of a backup folder. Afterwards Settings lists what `list_missing_secrets` finds.
- **IMPLEMENT**: restore, export and delete everything are `pc_only`, as is choosing the second backup folder (Task 9).
- **IMPLEMENT**: export writes `exports\<stamp>\` with one JSON file per table and the files under safe names. The page shows the folder and [Open the folder].
- **IMPLEMENT**: delete everything needs the word DELETE. The secrets go at once. Then `pending.json { "do": "delete" }` and a restart, which removes `data\`, `logs\`, the exports and, if ticked, the backups made by the app in both folders. Then it starts empty. Copies of course files that the student saved (`exports\files\`) stay, because the student may have worked in them, and the page says so before.
- **GOTCHA**: delete only folders that the app made, known by `manifest.json`. Never a whole folder that the student picked.
- **GOTCHA**: a virus scanner may hold a file for a moment. Renaming is tried again for 10 seconds, then the start stops with words.
- **VALIDATE**: **proof for PRD part 9**: a test backs up, restores into another `STUDY_HOME`, starts a second engine there, and compares every table. Also: damaged backup (refused, nothing changed), newer backup (refused), a stop after each line of the block above, failed start (old data back), delete with files of the student's own beside ours (untouched).

#### 01a, Task 11: Installer, start with Windows, and the phone (S1-30, S1-33)
- **ACTION**: Finish the installer settings, start with Windows, and the steps for the owner in `docs/results/01-results.md`.
- **IMPLEMENT**: [A3](SHARED.md#a3-background-work): the autostart entry with `--hidden`, written again at every start of the installed app while the switch `start_with_windows` is on. Not in a development build, and not with `STUDY_HOME` set.
- **IMPLEMENT**: the installer as in [A10](SHARED.md#a10-installer-versions-and-updates): current user, English. A newer installer opened by hand asks whether to uninstall first, and its box about data means only the web view's folder: the owner picks "Do not uninstall". Uninstalling leaves the data folder, and Settings says where it is.
- **GOTCHA**: Ollama also starts only after signing in, maybe after us. Section 2 must treat "AI not running yet" as normal.
- **By the owner**, in this order, each with a line for the result:
  1. Run the `-setup.exe`. Note what Windows says.
  2. Close the window, open it from the tray, close it, open it by the start menu (still one app), [Quit].
  3. Start again, sign out and in: the tray icon is there, and no window. Settings turns it off and on.
  4. Let the PC sleep for 10 minutes: the log shows one "woke up".
  5. Build version 0.1.1, install it over the first: the data is still there, and it still starts with Windows.
  6. Tailscale from Section 0, "Phone access" on, then `tailscale serve --bg 8787`. Open the address on the phone, and press Allow on the PC.
  7. From a second device on the same wifi, `http://<PC address>:8787` does not open.
  8. After 4 days without a restart: still running, a backup for each day.
- **VALIDATE**, by the chat: `npm run tauri build` gives a `-setup.exe`; tests with a made-up `Platform` for each case in which autostart is and isn't written.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S1-30 starts with the PC, recovers | 1, 6, 11 | Job tests, closed window, by the owner |
| S1-31 token encrypted, never leaks | 3, 5 | Secret store and log tests. Full search in 01b, Task 10. |
| S1-32 daily backup, restore, export | 9, 10 | Backup, restore and export tests |
| S1-33 reachable only by the user | 7, 11 | Guard tests, second device by hand |
| S1-34 every record has an owner | 4 | Table scan, two-owner tests |
| S1-35 (S) second folder, no token | 9 | Secret search in backup files |
| S1-36 delete everything | 10 | Folder is empty afterwards, student's other files untouched |
| Done: a backup restores into a clean copy, and it runs | 10 | The part 9 proof test |
| Done: two test users cannot see each other's data | 4 | Two owners, repeated over the routes in 01b, Task 10 |
| Part 9: where it runs | 1, 2, 10 | A12's proofs, architecture test, clean restore |
| Part 9: number of users | 4 | Table scan, two-owner tests |

S1-01 to S1-23, and the other "Done when" lines, are in [part 01b](#part-01b-canvas-connection). Section 1 has no L items.

### Validation Commands
```bash
npm run check        # EXPECT: no type, format or lint errors, generated types up to date
npm test             # EXPECT: all pass, no network used
npm run build        # EXPECT: dist/ exists, all crates build
npm run test:e2e     # EXPECT: all pass, in Edge
npm run test:window  # EXPECT: the few real-window checks pass
npm run audit        # EXPECT: no known hole of high or critical severity, no unwanted license
npm run tauri build  # EXPECT: a -setup.exe. Never run it.
```

### Edge Cases Checklist
- [ ] Disk full during backup, migration or logging
- [ ] The app is started twice, also while the first one is still starting
- [ ] `STUDY_HOME` has spaces or non-English letters
- [ ] The PC clock jumps back, or sleeps in the middle of a backup
- [ ] A backup from an older version is restored
- [ ] Window and phone change the same thing

### Acceptance Criteria
- [ ] All tasks done, all validation commands pass, and the owner's list in Task 11 is written down
- [ ] Every row of the trace table has a passing test or a written hand check
- [ ] No Windows-only code outside `src-tauri`

### Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Something in the Tauri shape doesn't hold on this PC | Medium | High | Task 1 finds out before anything is built on it |
| Rust builds are slow and fill the disk | High | Low | `cargo check` while working, `cargo clean` when space is short, 15 GB checked first |
| A virus scanner or Smart App Control blocks an unsigned program | Low | High | By the owner, step 1. The way out is a certificate, see A10. |
| The app is quit or crashes, and nothing syncs | Medium | Medium | The tray says it, the phone gets "Canvas was last checked at..." (05a) |
| The student picks a synced folder for `STUDY_HOME` | Low | High | Refused where it can be recognized. The second backup folder is for that. |

### Notes
- Nothing of this part was tried yet. An earlier version of this plan was tried in part with Node and SQLite: an owner-carrying foreign key refuses another owner's row. That is SQLite's own behavior and stays true.
- **Confidence**: 7 out of 10. The parts are common, but nobody here has built this combination yet. Task 1 is there to raise it.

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

**Confirm in 0A** (unverified, not looked up again because Canvas's policy also covers its documentation): `/users/self` and its fields; which code a blocked page returns; `time_zone` on courses; `access_restricted_by_date`; the `Retry-After` and rate headers; whether file downloads redirect to another host; the address of the token page (`/profile/settings`); whether a locked page or assignment has the text `null`; whether `updated_at` moves by itself; whether course texts link files as `/files?preview=ID`; the fields of a closed course; whether a text that the teacher emptied comes as `null` or as `""` (`null` keeps the old text); what Canvas answers without a login (the check of the address takes any 401 or 403 in JSON); whether a course whose start moved into the future is left out of both lists (it would be told as no longer in Canvas).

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
   [x] BIO 101   Fall 2026          short name [Bio]
   [ ] Advising  no term dates, probably not a class
   [Show 41 older courses]
```

| Touchpoint | Behavior |
|---|---|
| Status line, every screen. On the phone "Replace it in the app on your PC" stands in place of [Replace token], since only the window may do it. | "Working, synced 12 min ago", "Expires in 3 days. [Replace token]", "Expired. Showing data from Tue 4:10", "Blocked by your school", "Offline" |
| Courses screen | Each course: last sync, what was read, what is blocked, recent changes. [Sync now] |
| Replace token | One box and one date, under a minute. The old token stays until the new one is proven. |

### Mandatory Reading
[Part 01a](#part-01a-foundation): all "Patterns to Mirror", and "Core data model". `docs/plans/SHARED.md`. `docs/prd/01-canvas-connection.md`. [Section 0 plan](00-prove-the-risks.plan.md), "Canvas endpoints for 0A". `docs/results/00-results.md`, once it exists.

### External Documentation
Canvas facts come only from the tables in the [Section 0 plan](00-prove-the-risks.plan.md), checked 2026-12-26: the token goes in the `Authorization` header, lists give 10 items a page and a `Link` header with the next address, 429 means slow down, and one request at a time is unlikely to be throttled. Announcements cover only 14 days unless dates are set.

New library: [`reqwest`](https://docs.rs/reqwest/latest/reqwest/) (MIT or Apache-2.0), with [its own name lookup](https://docs.rs/reqwest/latest/reqwest/dns/trait.Resolve.html) as the hook for the address check in Task 2. Checked 27 December 2026.

### Patterns to Mirror
From [part 01a](#part-01a-foundation), planned and not yet real code: NAMING_CONVENTION, ERROR_HANDLING, LOGGING_PATTERN, REPOSITORY_PATTERN, SERVICE_AND_ROUTE_PATTERN, REGISTRY, ACTIVITY_PATTERN, JOB_PATTERN, TEST_STRUCTURE.

This plan adds three, also **planned, not yet real code**.

#### CANVAS_BOUNDARY
```rust
// crates/engine/src/canvas/canvas_source.rs - what the rest of the app may use
// Built as a struct: there is one Canvas source, and what differs is the login behind it.
pub struct CanvasSource { /* private */ }
impl CanvasSource {
    pub async fn who_am_i(&self) -> Result<CanvasPerson>;                          // { external_id, name, time_zone }
    pub async fn list_courses(&self) -> Result<Vec<CourseInput>>;
    pub async fn read(&self, course: &CourseRef, kind: RecordKind) -> ReadResult;
    pub async fn open_file(&self, course_id: &str, file_id: &str, limits: FetchLimits) -> Result<(Option<u64>, WebStream)>;
}
pub enum ReadResult {
    Ok { records: Vec<RecordInput>, is_complete: bool },   // false: nothing may be marked removed
    Blocked,                                               // the login works, this page is closed
    Failed(AppError),                                      // try again later, change nothing
}
// crates/engine/src/canvas/login.rs - known only inside crates/engine/src/canvas
#[async_trait] pub trait CanvasLogin: Send + Sync {
    fn kind(&self) -> LoginKind;                           // Token | OfficialLogin
    async fn get_access(&self) -> Result<Secret>;          // renews by itself when the access is about to end
    async fn renew_after_refusal(&self) -> Result<bool>;   // true: try the request once more. A token always says false.
}
```
`token_login.rs` is the only implementation in the app. `tests/support/simulated_official_login.rs` is the second. It is not shipped, because the PRD says unused versions are not built.

#### IMPORT_PATTERN
```rust
// crates/engine/src/sources/import_records.rs - the ONE way outside data enters the database, from any source
pub struct Batch { pub source_id: Id, pub course_id: Option<Id>, pub kind: RecordKind, pub records: Vec<RecordInput>,
    pub is_complete: bool,                 // only then may missing items be marked removed
    pub run_id: Option<Id> }
pub fn import_records(db: &OwnerDb, batch: Batch, now: Timestamp) -> Result<ImportSummary>;    // counts, and the list of changes
```
Section 2's calendar link and uploads call this same function with their own `source_id`. It writes `source_record` and `record_change` only.

#### RECORD_SHAPE
```rust
// crates/rules/src/sources/records.rs - no Canvas words: a calendar link must be able to fill the same form
pub enum RecordKind { Assignment, Module, Page, File, Announcement, Syllabus, CalendarEvent }      // the contract's record_kinds
pub struct RecordInput { pub external_id: String, pub title: String, pub web_url: Option<String>, pub due_at: Option<Timestamp>, pub payload: Payload }
pub enum Payload { Assignment(AssignmentPayload), /* one for each kind. None in a field means "this source does not say", never "no". */ }
pub struct AssignmentPayload {
    pub description_html: Option<String>, pub points_possible: Option<String>,                    // numbers of grades stay text, "8.33" (09a)
    pub opens_at: Option<Timestamp>, pub closes_at: Option<Timestamp>, pub hand_in_types: Vec<String>,
    pub submission: Option<Submission>,
}
pub struct Submission { pub state: HandInState, pub submitted_at: Option<Timestamp>, pub score: Option<String>,   // HandedIn | NotHandedIn | Graded | Excused | Unknown
    pub is_late: Option<bool>, pub is_missing: Option<bool> }
```
A later section may add kinds and optional fields. A stored payload from an older version must still be read: new fields are `Option` with `#[serde(default)]`.

### Files to Change
| File | Action | Justification |
|---|---|---|
| `crates/engine/migrations/0002-canvas.sql` | CREATE | `source`, `connection`, `course`, `source_record`, `record_change`, `sync_run`, `sync_part` |
| `crates/rules/src/sources/records.rs`, `compare_records.rs` | CREATE | Record shapes, and what changed (pure) |
| `crates/rules/src/canvas/`: `connection_state.rs`, `expiry_reminder.rs`, `sync_timing.rs`, `summarize_run.rs`, `suggest_courses.rs` | CREATE | Pure rules |
| `crates/engine/src/sources/import_records.rs` | CREATE | IMPORT_PATTERN |
| `crates/engine/src/core/public_fetch.rs` | CREATE | The one way to open an address outside Canvas (Task 2) |
| `crates/engine/src/canvas/`: `canvas_source.rs`, `login.rs`, `token_login.rs`, `client.rs`, `address.rs`, `endpoints.rs`, `map_records.rs`, `connect.rs`, `courses.rs`, `sync.rs`, `files.rs`, `routes.rs` | CREATE | The connection |
| `src/web/canvas/`: `ConnectPage.tsx`, `ReplaceToken.tsx`, `ChooseCourses.tsx`, `CoursesPage.tsx`, `steps/*.svg` | CREATE | Screens |
| `src/web/core/StatusLine.tsx`, `crates/engine/src/core/errors.rs`, `crates/engine/src/app.rs` | UPDATE | Connection states, new error codes, routes |
| `src-tauri/src/tray.rs`, `platform.rs`; `crates/engine/src/core/platform.rs` | UPDATE | Sync now, last sync; `mark_from_internet` (Task 9) |
| `tests/support/fake_canvas/`: `server.rs`, `state.rs`, `sample_courses.rs`; `tests/support/simulated_official_login.rs` | CREATE | The fake |

### NOT Building
- Official login for real, the calendar link, uploads, reading file contents, or matching items between sources.
- Tasks, facts, or a Course page. The Courses screen shows only what arrived and what changed.
- Grade weights (`assignment_groups`) and quiz limits. Sections 2 and 9 add them as new record kinds: one endpoint and one mapping each.
- Phone messages. Section 5 sends what `expiry_reminder.rs` and the connection state already decide.
- Webhooks, parallel requests, or a general plug-in system.

### Step-by-Step Tasks

#### 01b, Task 1: Records, history and the import function (S1-12, S1-13)
- **ACTION**: Write migration `0002`, `records.rs`, `compare_records.rs`, `import_records.rs`.
- **MIRROR**: MIGRATION_PATTERN, IMPORT_PATTERN, RECORD_SHAPE
- **IMPLEMENT**: `source_record` is unique on `(owner_id, source_id, kind, external_id)`, so two assignments with the same name stay two. It also has `content_hash`, `first_seen_at`, `last_seen_at`, `stored_sha256`, `stored_version`.
- **IMPLEMENT**: `compare_records(previous, incoming, is_complete)` returns `added`, `changed` (field, old, new), `removed` and `returned`. `removed` is always empty when `is_complete` is false. A removed item keeps its data and history, and clears `removed_at` if it comes back.
- **GOTCHA**: leave out values that change on every request, such as signed file addresses, or every sync reports changes.
- **VALIDATE**: unit tests for each result, same names, an incomplete list, an item that returns, and an unchanged second run (zero changes). The same tests run with a `calendar_link` source that fills only title and date.

#### 01b, Task 2: The Canvas client (S1-15, S1-23)
- **ACTION**: Build `address.rs`, `login.rs`, `token_login.rs`, `client.rs`.
- **IMPLEMENT**: `normalize_address` accepts `school.instructure.com` or a full address and returns an `https` origin. It refuses `http`, IP addresses, `localhost`, and addresses with a user name in them. Only tests can allow the fake's local address, when the engine is built, never through a setting.
- **IMPLEMENT**, one function for every request:
```
GET only. One request at a time per connection. 30-second limit.
the address must be on the saved Canvas origin, including every "next" page
429 (or 403 with a rate-limit message): wait Retry-After, else 2, 4, 8, 16, 32 s; then "failed"
network error or 5xx: retry twice, then "offline"
answer is not JSON (a wifi sign-in page, maintenance): "offline", never "empty"
401 or 403: renew_after_refusal() and one retry; still refused -> is /users/self still accepted?
    yes -> this page is "blocked"          (ask every time: an older "yes" may be out of date)
    401 -> "login_refused", stop the run   403 -> "blocked_by_school", stop the run
404 on a list -> "blocked" (page turned off)
follow Link rel="next" to the end; if any page fails, the whole list is "failed"
```
- **IMPLEMENT**: read every list as `Vec<serde_json::Value>` first, then each item into a loose struct where all but the id is optional. One bad item is skipped, logged by id and counted, and makes the list incomplete. It does not lose the course.
- **IMPLEMENT**: a file download may redirect to another `https` host. Follow it without the token, through `open_public_url` in `crates/engine/src/core/public_fetch.rs`. Section 2's calendar link uses it too, so it lives outside the Canvas folder:
```rust
open_public_url(url, { max_bytes, timeout }) -> { stream, content_type, final_host }
https only, port 443, no user name in the address, at most 5 redirects, each checked again from the top
    (reqwest's own redirects are switched off: Policy::none())
host is an IP address: check it directly, because the name lookup is not asked for those
otherwise our own lookup for reqwest: resolve all addresses, refuse if ANY is not public,
    and hand over exactly those, so a second DNS answer can't swap in a private one
not public: every block marked "not globally reachable" in the IANA special-purpose lists, plus multicast
    (224.0.0.0/4, ff00::/8), 192.88.99.0/24, 64:ff9b::/96, 2001::/23 and 2002::/16, in one table of our own
stop at max_bytes while reading. Errors name the host only, never the path or query.
```
- **GOTCHA**: a new `reqwest` client for each call, with `no_proxy()` and no cookies. A proxy would look the name up itself, past our check, and a reused connection would skip it. The table of blocks is our own, because `is_global` is not in stable Rust. An IPv4 address inside an IPv6 one (`::ffff:10.0.0.1`) is unpacked first.
- **GOTCHA**: on a network that only allows a proxy, public links and Canvas can't be reached. The app says "offline".
- **GOTCHA**: a half-read list must never count as complete, or real items would be marked removed.
- **GOTCHA**: Canvas text is information only. It is never shown as raw HTML, and never run.
- **VALIDATE**: a test for each line above, plus: a "next" link to another site is refused and gets no token; a login that dies between two pages stops the run; `open_public_url` refuses `127.0.0.1`, `[::1]`, `::ffff:10.0.0.1`, `169.254.169.254`, `100.64.0.1`, a name that resolves to both a public and a private address, and a redirect to any of them.

#### 01b, Task 3: The fake Canvas and the simulated official login
- **ACTION**: Build `tests/support/fake_canvas/`, a small `axum` server on a random local port, and `simulated_official_login.rs`.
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
- **IMPLEMENT**: `describe_for_each_login!` makes two tests out of one body, one for each login, so a failure names the login. Tasks 4 to 7 and 10 use it.
- **VALIDATE**: the fake has its own short test, and a sync that lasts 3 simulated hours passes with the official login, renewing at least twice.

#### 01b, Task 4: Read every kind of data (S1-10)
- **ACTION**: Build `endpoints.rs`, `map_records.rs`, `canvas_source.rs`.
- **IMPLEMENT**: endpoints exactly as in the Section 0 table, with 100 items a page. Syllabus and term dates come with the course. Submission status comes with the assignment. Module items are stored inside their module. Of the calendar only `type=event` is read; an event that is really an assignment is skipped, because the assignment is already there. Scores of a whole course are asked for only in 09a.
- **IMPLEMENT**: if the file list is blocked, collect file ids from module items and from links in pages, the syllabus, descriptions and announcements, and read each one. This list is never `is_complete`.
- **IMPLEMENT**: only the assignment list and the course list decide hand-in status and scores. Scores are stored, never logged, and not shown until Section 9.
- **GOTCHA**: announcements need a **fixed** start date: 3650 days before the course was first seen. One that moves with today, or with a term that the school changes, would make old announcements look removed.
- **GOTCHA**: a text that Canvas holds back (`null`) never replaces the stored one. An emptied one (`""`) does.
- **GOTCHA**: one read of one kind takes 15 minutes at most, or a slow Canvas would keep all other courses waiting.
- **GOTCHA**: a finished or locked course may answer with almost no fields. Mark the course "closed", keep its data, and change nothing else.
- **VALIDATE**: for both logins, every kind arrives with the right count and fields, and a missing field becomes null.

#### 01b, Task 5: Connect and replace the token (S1-01, S1-02, S1-03, S1-22)
- **ACTION**: Build `connect.rs`, its routes, `ConnectPage.tsx`, `ReplaceToken.tsx`.
- **IMPLEMENT**: check the address without a token first, then the token with `/users/self`. Nothing is saved until both work. The token is saved with `save_secret` and wrapped in `Secret` as soon as it arrives.

| Cause | How it is recognized | Message says |
|---|---|---|
| `wrong_address` | The name does not exist while `instructure.com` does, or it does not answer like Canvas | Check the address, with an example |
| `offline` | Neither name can be found, or an HTML sign-in page answers | Check the internet or the wifi sign-in page |
| `login_refused` | 401 | Copy the token again, or make a new one |
| `blocked_by_school` | 403 on `/users/self` | The school blocks this. What still works, and whom to ask. |

- **IMPLEMENT**: expiry defaults to 30 days from today, and must be in the future. A date over 30 days away gets a gentle warning, since Canvas limits student tokens to 30 days.
- **IMPLEMENT**: replacing compares `canvas_user_id`. A different person is refused with `different_canvas_user`, and nothing changes. Otherwise `save_secret` writes the new token (01a, Task 5), then one transaction saves the date and the activity entry with `undo: null`. If that fails, the old token, still held in memory, is written back. Then sync.
- **GOTCHA**: the token field is `type="password"` with `autocomplete="off"`. It is emptied once Canvas has accepted or refused the token, and keeps it when nothing was decided (no internet, Canvas busy), because Canvas shows a token only once. If this PC has no token for the saved address, for example after a restore, the student types the address of the school as well, because the one in a backup can have been changed. No route ever returns the token, not even its last letters.
- **VALIDATE**: a test for each cause, a wrong person, and that the old token still works after a failed replacement. By hand: a stranger to the app connects in under 5 minutes, and replacing takes under one.

#### 01b, Task 6: Choose courses (S1-04, S1-05)
- **ACTION**: Build `suggest_courses.rs`, `courses.rs`, `ChooseCourses.tsx`.
- **IMPLEMENT**: tick a course when the user is a student in it and today is inside its term, or the term starts within 60 days. Untick the rest, and show the reason in words: "ended in May", "no term dates, probably not a class", "you are not a student here". The user's choice always wins.
- **IMPLEMENT**: active courses are listed first. Older ones load only when asked.
- **IMPLEMENT**: the short name defaults to the course code. `course.color` holds a number from 1 to 8. What it looks like is the look's business, and it always stands next to the name.
- **IMPLEMENT**: following, unfollowing and renaming go in the activity log with undo. Unfollowing stops the sync and keeps the data.
- **GOTCHA**: Canvas does not say which courses give no credit. This is a guess from term dates, so the reason must be visible.
- **VALIDATE**: unit tests for each reason, 200 old courses, an unpublished course, and undo.

#### 01b, Task 7: Sync (S1-11, S1-12, S1-14, S1-15, S1-17)
- **ACTION**: Build `sync.rs` as a job, `sync_timing.rs`, `summarize_run.rs`, and "Sync now".
- **MIRROR**: JOB_PATTERN, IMPORT_PATTERN, ACTIVITY_PATTERN
- **IMPLEMENT**:
```
one run at a time; "Sync now" during a run joins it
who_am_i: refused, blocked or offline -> save that problem, stop, keep all data
course list -> new courses are offered, missing ones marked removed, their data kept
for each followed course that is due, nearest deadline first; for each kind:
    read -> import_records in its own transaction -> save the outcome in sync_part
finish: ok | partial (names what failed) | failed; then one activity entry per course
```
- **IMPLEMENT**, timing (pure): every `sync_minutes` (60); every 30 when the course has something due within 72 hours. At once after waking or after starting, if the last run is over 10 minutes old, and always on demand. A blocked kind is tried again once a day, and so is a file list that had to be collected out of texts (up to 300 single questions). "Sync now" reads both.
- **IMPLEMENT**, summary (pure): 5 or more changes of the same field in one course become one line: "Bio: 30 due dates moved, all 7 days later". Fewer are listed one by one, with old and new values.
- **IMPLEMENT**: the first sync of a course says "added 40 items" once.
- **IMPLEMENT**, the tray: Sync now, and "Last sync 2:10 pm" or the problem in words. It calls the same functions as the page.
- **GOTCHA**: the database's lock is never held while Canvas is asked. Read first, then import in its own `with_db`.
- **GOTCHA**: a crash can leave a run marked "running". At start, mark such runs failed.
- **VALIDATE**, for both logins: a moved due date appears after the next sync with its history; a removed item is marked; a half-failed run keeps the good parts and names the bad; a bulk shift gives one entry; five days off gives one run; never two requests at once.

#### 01b, Task 8: Connection status and reminders (S1-20, S1-21)
- **ACTION**: Build `connection_state.rs`, `expiry_reminder.rs`, and update `StatusLine`.
- **IMPLEMENT**: the state is worked out when asked, from saved facts and the current time, so it can't go stale. First match wins:

| State | When |
|---|---|
| expired | Canvas refused the login itself, or no token is saved (after a restore) |
| blocked | Canvas accepts no one: 403 on `/users/self` |
| offline | The last try could not reach Canvas |
| expiring | 7 days or fewer until the saved date, or the date has passed while Canvas still accepts the token |
| working | Otherwise |

- Always with the last successful sync. Old data stays visible in every state.
- **IMPLEMENT**: reminders at 7, 3 and 1 days. After a gap, only the nearest one is shown. Each is recorded in the activity log once and shown in the status line, with a link to the Canvas token page and, in the window only, to Replace token. **Until Section 5 exists, reminders appear only inside the app**, and the page says so.
- **GOTCHA**: count days in the school's time zone, not in UTC.
- **VALIDATE**: a table test of every state, each reminder day, a 5-day gap, and an official login (never "expiring").

#### 01b, Task 9: Files only when needed (S1-16)
- **ACTION**: Build `files.rs`: `ensure_file(engine, owner, record_id)`, and `POST /api/files/:record_id/save`.
- **IMPLEMENT**: a sync stores only a file's name, size, type and date. `ensure_file` downloads when something needs the content, and again only if the size or date changed. It writes to a temporary file, checks the size while reading, hashes it, and moves it into `file-store`.
- **IMPLEMENT**: over 100 MB, or video or audio: refused with `too_large_link_only`, and the link to Canvas.
- **IMPLEMENT**, getting a file out: [Save a copy] writes it to `exports\files\` under a safe name, and the window opens that folder (`pc_only`). WebView2 is never told to download, and the app never opens a course file itself. On the phone there is only the link to Canvas.
- **GOTCHA**: a web page or program inside a course must never run because of the app. Files from outside get Windows' mark for the internet (`Zone.Identifier`), written by `src-tauri` through `Platform.mark_from_internet`, so Office opens them in its protected view.
- **GOTCHA**: file names are untrusted. They are shown as text, and never used as a path.
- **IMPLEMENT**, the Courses screen of the UX design (`CoursesPage.tsx`): for each followed course the last sync, what was read, what is blocked, and the recent changes with old and new values; its files with [Open in Canvas] and [Save a copy]. "Choose courses" stays reachable from it.
- **VALIDATE**: tests for one download on two requests, a changed file, a size that lies, a broken download (nothing kept), and a name like `..\..\x`.

#### 01b, Task 10: Whole-section proof
- **ACTION**: Write the tests that close Section 1.
- **IMPLEMENT**:
  1. **Same sync, two logins** (part 9): the full story of connect, choose, sync, change, sync. The stored records must be equal for both.
  2. **No readable token**: plant known token and renewal values, run everything including failures, backup and export. Then search every file under `STUDY_HOME`, and every answer of every route, for the values as plain text, URL-encoded, base64 and UTF-16.
  3. **Two users over the routes**: ana and ben use the same course numbers. Every `GET`, and every change with the other's ids, gives 404 or only their own data. A list of all routes makes a new route fail until it is covered.
  4. **Expired login**: a clear message, all data still readable, and replacing the token continues without duplicates.
  5. **Whole-app story** in Playwright, at phone width and by keyboard: connect, choose, sync, see a moved date.
- **VALIDATE**: all pass. Then, **only after decision 1**, you connect the real Canvas yourself and compare two courses by hand: number of assignments, three due dates, one hand-in status. Change nothing in Canvas; wait for a real date change, and check that it shows up.
- **GOTCHA**: an AI assistant may run the fake, never the real connection. Real output stays out of the repo and the chat.

### Trace table
| PRD line | Task | Test |
|---|---|---|
| S1-01 guided setup | 5, 6 | Whole-app story, timed by hand |
| S1-02 expiry date | 5 | Default and past dates |
| S1-03 clear causes | 5 | One test per cause |
| S1-04 choose courses | 6 | `suggest_courses` tests |
| S1-05 (S) short name, color | 6 | Rename and undo |
| S1-10 read all nine kinds | 4 | Counts and fields, both logins (submission status is inside the assignment) |
| S1-11 schedule, wake, on demand | 7 | `sync_timing` tests |
| S1-12 changes and history | 1, 7 | Compare tests, moved date |
| S1-13 removed, not deleted | 1, 7 | Removed and returned |
| S1-14 keep the good parts | 7 | Half-failed run |
| S1-15 respect limits | 2, 7 | 429, one request at a time |
| S1-16 files when needed | 9 | Download count |
| S1-17 (S) near deadlines more often | 7 | `sync_timing` tests |
| S1-20 one state, last sync | 8 | State table test |
| S1-21 reminders | 8 | 7, 3, 1 and a gap |
| S1-22 replacing loses nothing, right person | 5, 10 | Wrong person refused, no duplicates |
| S1-23 expired or blocked page | 2 | 401 and 403, each with a working and a dead login |
| S1-30 to S1-36 | 01a | [Trace table there](#part-01a-foundation) |
| Done: courses sync, a changed date appears | 7, 10 | Moved date, real courses by hand |
| Done: same tests, token and official login | 3 to 7, 10 | `describe_for_each_login` |
| Done: backup restores and runs | 01a, Task 10 | Clean restore |
| Done: two users kept apart | 10 | Two users over the routes |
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
| 11:59 pm, midnight, another time zone | UTC stored, shown in the course's zone (01a, Task 8) |
| Very large file or video | Task 9 |
| PC off for five days | Tasks 7, 8: one sync, one reminder |

### Validation Commands
The same as in [part 01a](#part-01a-foundation): `npm run check`, `npm test`, `npm run build`, `npm run test:e2e`. EXPECT: all pass, without internet. The tests must never contact a real Canvas: `make_test_app` refuses any address that is not local.

### Acceptance Criteria
- [ ] All tasks done, and every trace row has a passing test
- [ ] The six "Done when" lines in the PRD are ticked, with the real-course check done by the user, or Section 1 stays "waiting for 0E"
- [ ] Nothing outside `crates/engine/src/canvas` knows how the login works. `architecture.rs` checks that no other folder uses `login`, `token_login` or `client`, and that `reqwest` is named only in `canvas`, `core/public_fetch.rs`, and later `ai` and `notify`.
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
- **For Section 2**: call `import_records` for the calendar link and uploads. Add quiz limits (S2-12) and grade groups as new record kinds. Descriptions, pages and the syllabus are stored as untrusted HTML text.
- **For Section 5**: send messages from `connection_state` and `due_reminder`. Don't work them out again.
- **Confidence**: 7 out of 10. The logic is well covered by the fake. The uncertain part is how this school's Canvas really behaves.
