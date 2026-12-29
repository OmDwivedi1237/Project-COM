# Shared rulebook for all implementation plans

Every plan in this folder follows this file. If a plan needs something different, change this file first and say why in the decision log. Product rules live in the [main PRD](../PRD.md); they win over everything here.

**The shape, decided by the owner on 27 December 2026:** one Tauri desktop app with everything inside it. No separate Node program, no helper program, and nothing to open in a browser on the PC. The reasons and the evidence for each choice below are under [Architecture](#architecture).

## Fixed decisions

| Topic | Decision | Why |
|---|---|---|
| Starting point | The old repo code was stale and is gone (tag `old-app-before-purge`). No plan may read it, copy it or build on it. | User's instruction. It was a Tauri app too, which changes nothing. |
| Shape | One Tauri 2 app for Windows: one program file, one process of ours that holds the database, the jobs, the rules, the window and the tray icon | The owner's choice |
| Language | **Rust** for everything that decides, stores or connects. **TypeScript** with React only draws screens. | One copy of every rule, and it runs with no window open. See [A1](#a1-what-lives-where) |
| Inner interface | One set of routes (`axum`). The window calls it inside the process, the phone over HTTP. | One set of screens, one copy of the logic. See [A2](#a2-one-interface-for-window-and-phone) |
| Web side | React with Vite, built into the app. Node (22 is installed) is only a build tool, never needed to run the app. | |
| Look | **Skyline, approved by the owner.** [DESIGN.md](../../DESIGN.md) says how everything looks, and `docs/design/` shows it. The plans say what is on a screen and in which order, never colors, shapes or layout style. | The owner's decision, 27 December 2026 |
| Data | One SQLite file plus one files folder, both under a single data folder | Backup and moving are a copy |
| AI | Ollama on the PC, behind one internal boundary | PRD part 9 |
| Notifications / phone access | ntfy / the app's own small HTTP listener behind Tailscale Serve, pending test 0D | PRD part 9 |
| Tests | `cargo test` for rules, database and fake Canvas; Playwright for whole-app checks in the installed Edge; a short list by hand | See [A8](#a8-tests) |
| Libraries | Picked in [part 01a](01-canvas-connection.plan.md#part-01a-foundation), "Chosen libraries". Later plans reuse them, and add one only with a reason in the decision log. | Avoid drift |

## Architecture

Checked on 27 December 2026 against the linked pages. "Unverified" means that no official page said it, or that nothing was tried. **No line of this has been built yet.** Part 01a, Task 1 proves the shape with the smallest real app before anything is stacked on it.

### A1. What lives where

```
one program (Project COM)
+-- src-tauri          window, tray, start with Windows, one running copy, one command. Thin. The only Windows-only code.
|     +-- web side     React screens inside the program. Draw, format times, nothing else.
+-- crates/engine      database, routes, jobs, Canvas, files, AI, messages, phone listener. Knows no window.
+-- crates/rules       pure rules: dates, planner, counts, grades, matching. No database, clock, network or files.
```

| Option for the rules | For | Against |
|---|---|---|
| **Rust (chosen)** | One copy, used by jobs, window and phone. Runs with the window closed. Tested without a window. The compiler catches a missing case or a wrong type in the planner and the grades. | A harder language to read than TypeScript. Slower to build. |
| TypeScript in the window | Easier to read | Nothing runs when the window is closed ([A2](#a2-one-interface-for-window-and-phone), [A3](#a3-background-work)), and the phone would run its own copy on its own data |
| Both | - | Two copies of the planner that drift apart |
| TypeScript inside Rust, by an embedded JavaScript engine | One readable copy | One more engine to maintain, without time zone support of its own. Nobody else builds like this. |

What this costs the owner: rules can't be changed without knowing a little Rust, or asking an AI to. To soften that, `crates/rules` uses plain functions and plain data, no traits, macros or lifetimes of its own unless the compiler demands one, and each rule stands beside a table of examples in words.

- **Types** for the web side are generated from the Rust structs with [`ts-rs`](https://docs.rs/ts-rs/latest/ts_rs/), written by a test. So a changed field breaks the web build, and nobody writes a type twice.
- **Purity is held by three checks, not by the compiler alone.** `crates/rules/Cargo.toml` lists only `serde`, `serde_json`, `ts-rs`, `jiff`, and later `schemars` and `unicode-normalization` (02a), `num-rational`, `num-bigint` and `num-traits` (09a). A plan that needs another one adds it here with a reason. Hashes, new ids and the host of an address are made in the engine and passed in. `tests/architecture.rs` checks that list and refuses `std::fs`, `std::net`, `std::env` and `std::time`. And since `jiff` itself can read the clock, `crates/rules/clippy.toml` forbids `Timestamp::now`, `Zoned::now` and `TimeZone::system` (`disallowed-methods`), and `HashMap` and `HashSet` (`disallowed-types`), whose order differs from run to run: `BTreeMap` or a sorted list instead.
- Whole numbers of 64 bits would become `bigint` in TypeScript, while `JSON.parse` gives numbers. So `.cargo/config.toml` sets [`TS_RS_LARGE_INT`](https://github.com/Aleph-Alpha/ts-rs) to `number`. None of our numbers comes near 2^53.

### A2. One interface for window and phone

The engine has one [`axum`](https://docs.rs/axum/latest/axum/) `Router` with the routes that the plans name (`GET /api/today`, `POST /api/attendance`). A `Router` can be called without a network ([its own test example](https://github.com/tokio-rs/axum/blob/main/examples/testing/src/main.rs) says so), and that is how the window uses it.

| | Window | Phone |
|---|---|---|
| Way in | The one Tauri command `api`, with the envelope below | HTTP to `127.0.0.1:8787`, through Tailscale Serve |
| Who is it | `Caller::Window`, set by the command | `Caller::Phone`, set by the listener after the access guard |
| Screens | The same React app. `callApi()` picks the way in with `isTauri()`, and gives back the same thing both ways. | The same files, sent by the listener |
| Not allowed | - | Routes marked `pc_only`: checking a Canvas address, Canvas token, [Disconnect] and official login (11a), calendar links, [Back up now], the list of backups, choosing the second backup folder, restore, export, delete everything, [Save a copy], switching phone access, approving a login, start with Windows, opening addresses or folders on the PC. A plan that marks another route adds it here. |

- **The envelope.** A Tauri answer carries [only a body](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri/src/ipc/mod.rs), no status. So: *in*, the raw body, with `X-Method`, `X-Path`, `X-Content-Type` and `X-File-Name` as headers of the call, and no other header is passed on. A call that changes something also carries `X-Request-Id`: `api.rs` runs each id once and answers `conflict` to a second one. (Tauri sets `Content-Type` of the call itself, so the body's own type travels as `X-Content-Type`, and `api.rs` turns it back.) *Out*, 4 bytes with the length of a small JSON head `{ status, content_type }`, that head, then the body as it is. `callApi()` unpacks it. It is defined once, in `src-tauri/src/api.rs` and `src/web/core/call-api.ts`, and tested with an error, a picture and an upload.
- **Body limits**: 1 MB, and 25 MB for the routes named as uploads (02c, 06a). They are set in the router, because `axum` stops at [2 MB](https://github.com/tokio-rs/axum/blob/main/axum-core/src/extract/default_body_limit.rs) by itself. They hold for both ways in.
- `Caller` is put into the request by the way in, after any value from outside was removed. No header can claim to be the window.
- **A screen knows who asks** from `GET /api/me` (`{ caller: "window" | "phone" }`), and leaves out what is `pc_only`. The route refuses it anyway. Tests start `test-app` as either one.
- **The web files** are built into the Tauri program, and the engine knows no Tauri. So the engine takes a function "path to file", and `test-app` passes one that reads `dist/`.
- **`GET` never changes anything**, and every request that changes something goes through one layer that also makes the plan again (04b). Both ways in pass that layer.
- **No streams.** A Tauri command answers once, and whether Tailscale passes a stream on unchanged is unverified. The one place that wants words as they are written (08b) asks for the growing text every 250 ms, the same way on both.
- Rejected: opening `http://127.0.0.1` inside the window. The port would have to be open all the time, and any program or web page on the PC could knock on it. Rejected too: one Tauri command for each action. The phone would need a second list of the same things.

### A3. Background work

**Jobs run in Rust, inside the program, on Tauri's own async runtime. The web side has no job, timer or retry that matters.**

- Evidence against jobs in a hidden window: Microsoft says of a hidden WebView2 that Chromium "throttles activities on the page" and that some tasks "are run less frequently" ([IsVisible](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2controller.isvisible)); suspending "pauses WebView script timers" ([TrySuspendAsync](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2.trysuspendasync)); Chromium checks some timers of a hidden page only [once a minute](https://developer.chrome.com/blog/timer-throttling-in-chrome-88).
- **Closing the window really closes it**, and the program goes on in the tray. This gives the memory of the web view back to the PC. When the last window closes, Tauri raises [`ExitRequested`](https://docs.rs/tauri/latest/tauri/enum.RunEvent.html) without a code, and the app answers `prevent_exit()`. [Quit] in the tray menu ends it for real, with the words "No syncs and no reminders until you open it again". Unverified until 01a, Task 1: that nothing else ends the program then.
- **Opening it again builds a new window**, by one function `open_window()` for the first start, the tray and a second start. It always runs as an async task: Tauri warns that building a window ["deadlocks when used in a synchronous command or event handlers"](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri/src/webview/webview_window.rs) on Windows. In `tauri.conf.json` the window has `create: false`, or `--hidden` would open it anyway.
- **Tray**: [built in](https://v2.tauri.app/learn/system-tray/). Open, Sync now, last sync, Quit.
- **One running copy**: the official [single-instance plugin](https://v2.tauri.app/plugin/single-instance/), registered first. A second start opens the window of the first.
- **Start with Windows**: an entry of our own under `HKCU\...\Run`, with the argument `--hidden` (`src-tauri/src/autostart.rs`). It is a per-user entry, needs no administrator, and runs **after signing in**. On by default in the installed app, a switch in Settings, never set by a development build. **Running a newer installer by hand removes the entry** ([installer script](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi)), so the installed app writes it again at every start while the switch is on.
- **Sleep**: one ticker each minute. A gap of more than 3 minutes means that the PC slept or the program stood still: everything that is due runs once.
- **Crashes**: a panic in a request becomes a 500 (`tower-http`'s `CatchPanic` layer on the router), and one in a job is a failure of that job, since each run is its own task. So `panic = "abort"` is forbidden in `Cargo.toml`, although Tauri's page on [app size](https://v2.tauri.app/concept/size/) suggests it. A lock that a panic left "poisoned" is taken anyway, because its transaction was rolled back on the way out. 01a tests it: a route that panics inside a transaction, then a normal one. If the whole program dies, it stays off until it is opened or the student signs in again. Windows' own restart for crashed programs only [offers](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-registerapplicationrestart) a restart, so it is not used. The student is told by the message that waits at ntfy ("Canvas was last checked at...", 05a).
- **What is lost against the Node plan**: nothing runs before the student signs in to Windows. After an update that restarts the PC at night, Windows can [sign the user in and lock the screen](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/component-updates/winlogon-automatic-restart-sign-on--arso-) by itself. Whether it does on Windows 11 Home is unverified, and is part of 0D's test 5.

### A4. The database

- **Only the engine opens it**, with [`rusqlite`](https://docs.rs/crate/rusqlite/latest) and its bundled SQLite (3.55, compiled with [FTS5](https://github.com/rusqlite/rusqlite/blob/master/libsqlite3-sys/build.rs)). There is no SQL plugin and no path from the web side to the file.
- **One connection behind one lock, taken once.** The edge takes it: a route or a job step calls `with_db(owner, |db| ...)` on a `spawn_blocking` thread, so a long query doesn't stop the phone listener. Everything inside gets `&OwnerDb`, which borrows the held connection, and never locks again. The lock is never held across a network call or a wait, so what the plans call "one transaction, without a pause" stays true.
- **Transactions join.** `rusqlite`'s own `transaction()` can't be nested, and functions of several areas must be able to run as one change. So `db.transaction(...)` counts its depth: the outermost one begins and commits, an inner one joins, and an error anywhere rolls back all of it. `rehearse` (08a) must be the outermost.
- **Owner**: every table has `owner_id`, and `OwnerDb` is the only type with query functions. It binds `:owner_id` itself and refuses SQL without it (01a, REPOSITORY_PATTERN).
- **Migrations**: numbered SQL files built into the program, run at start, each in a transaction, after a copy of the database. `PRAGMA user_version` holds the number. A database from a newer version is refused with words, never opened.
- **Backup** is `VACUUM INTO` plus the files. **Restore** unpacks and checks the backup in a new folder, swaps the `data` folders at the next start, before the database is opened, restarts the program by itself, and then opens the window even if the program was started hidden. The old folder stays until the restored one has opened.
- **Data folder**: `STUDY_HOME`, default `%LOCALAPPDATA%\study-app-data`, with `data\` (database and files), `backups\` and `logs\` in it. The name is fixed and is not the product's. It must be neither `%LOCALAPPDATA%\<product name>`, where the installer [puts the program](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi), nor `%LOCALAPPDATA%\<identifier>`, where WebView2 keeps its files and which the uninstaller can delete. Never a synced folder: a cloud drive that touches an open database can break it.
- **A development build is another app.** `src-tauri/tauri.dev.conf.json` gives it its own identifier, ending in `.dev`. `src-tauri/build.rs` applies that file to every debug build, also a plain `cargo build`, so never make an installer with `--debug`. That ending also gives it its own data folder (`study-app-data-dev`), port (8788), names in the Credential Manager and tray title, and no start with Windows. Without this, the installed app's single-instance lock would swallow it, or it would migrate the real database. Tests always set `STUDY_HOME` to a temporary folder.

### A5. Secrets

- **What is secret**: the Canvas token (01b), the calendar links (02b, 03a), the ntfy topic (05a). They go into the **Windows Credential Manager**, through [`keyring-core`](https://docs.rs/keyring-core/latest/keyring_core/) with [`windows-native-keyring-store`](https://docs.rs/windows-native-keyring-store/latest/windows_native_keyring_store/). Windows encrypts them for this Windows account. Persistence is set to `Local`, since the default (`Enterprise`) may copy them to other PCs. One entry holds at most [2,560 bytes](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw).
- An entry is named `<identifier>/<owner id>/<name>`. The store is Windows-only, so `src-tauri` sets it as `keyring-core`'s default store at start, and the engine uses only `keyring-core`. Tests set its mock store.
- This replaces the key file and the encrypted table of the Node plan. That design was needed because the server ran before signing in. The new app never does.
- So a backup, an export or a copied data folder holds no secret by construction. After a restore **on another PC** Settings lists what is missing: the token, each calendar link, and a new ntfy topic, which must also be entered on the phone, or messages go nowhere. "Delete everything" removes the entries too.
- **What it doesn't stop**: another program running as the same Windows user can ask for the entry. That was true of the key file too.
- `Secret` is a type that prints as `[secret]`, has no `Serialize`, and is only opened inside the Canvas and ntfy senders. The log scrubber is a second net. The token goes in through one `pc_only` route and never comes out of any. 

### A6. The phone

- The program answers the phone itself: a small HTTP listener (the same `axum` router plus the access guard) on `127.0.0.1:8787`, started only while "Phone access" is on. [Tailscale Serve](https://tailscale.com/docs/features/tailscale-serve) carries it to the student's own devices with HTTPS. Tailscale's own advice is to listen on localhost only.
- **Login**: Serve adds `Tailscale-User-Login` and removes a copy that came from outside. The guard accepts only the approved login, the approved host name (never `localhost` or an IP address), and for changes our own `Origin` with JSON, or with `application/octet-stream` on the routes named as uploads. **What is approved is a login, not a device**, once, in the PC window. Any other device with the same Tailscale account then gets in without a question, and Settings says so; a lost phone is removed at Tailscale. Requests through Funnel (public) [carry no identity](https://tailscale.com/docs/features/tailscale-serve), so they are refused. No cookie and no pairing code: an iPhone keeps the storage of Safari and of an app on the home screen apart.
- **Accepted, as before**: another program on this PC, also one of another Windows account, could knock on the port with made-up headers while "Phone access" is on. This PC has one user.
- **Screens on the phone** are the same web files, put on the home screen (manifest and service worker). The service worker is registered only outside the Tauri window.
- **PC asleep or off**: the phone shows the app from its own copy and the last Today with its time, and says "Can't reach your PC". Messages planned ahead still arrive, because they wait at ntfy (05a). Nothing typed on the phone is kept for later.
- **Tauri on the phone itself: not used.** iOS builds need [Xcode on a Mac](https://v2.tauri.app/start/prerequisites/) and a paid Apple account to [hand them out](https://v2.tauri.app/distribute/app-store/); app stores are out of scope in the PRD; and the phone app would still have to ask this PC for everything over the same HTTP listener. It would add an app and remove nothing.

### A7. Files, AI and messages, without Node

| Job | Way | Notes |
|---|---|---|
| Reading a PDF: text with positions, and drawing a page | [`pdfium-render`](https://docs.rs/pdfium-render/latest/pdfium_render/) with a `pdfium.dll` that ships with the app, the [build without V8](https://github.com/bblanchon/pdfium-binaries), so it can run no script | See "Parts that aren't crates" below |
| PowerPoint and Word | [`zip`](https://docs.rs/zip/latest/zip/) and [`quick-xml`](https://docs.rs/quick-xml/latest/quick_xml/), with our own size limits. Neither page promises protection against ZIP bombs. | `quick-xml` reports a `DOCTYPE` as its own event and answers unknown entities with an error. A file with a `DOCTYPE` is refused. |
| Web pages | [`scraper`](https://docs.rs/scraper/latest/scraper/) (html5ever) | |
| Photos and scanned pages | [`ocrs`](https://github.com/robertknight/ocrs) with its two model files shipped along | Pure Rust, but its authors call it "an early preview", Latin letters only. Tried first on made-up scans (02a). If it is not good enough, the app says that it can't read pictures, and the dates are typed in (S2-07 allows this). Windows' own OCR is out: Microsoft says it needs an [app package](https://learn.microsoft.com/en-us/uwp/api/windows.media.ocr), which our installer doesn't make. |
| Calendar files | [`icalendar`](https://docs.rs/icalendar/latest/icalendar/) reads, [`rrule`](https://docs.rs/rrule/latest/rrule/) repeats | Moved single events and Outlook's zone names are ours to handle and test (02b). Unverified in both crates. |
| Days and time zones | [`jiff`](https://docs.rs/jiff/0.2/jiff/) 0.2, since `ts-rs` and `schemars` don't know version 1 yet | Brings the time zone list along on Windows. Skipped and doubled hours follow the "compatible" rule by default, as the plans want. |
| Ollama, Canvas, ntfy, calendar links | [`reqwest`](https://docs.rs/reqwest/latest/reqwest/) over HTTPS; Ollama at `127.0.0.1:11434` | No `openssl`: `rustls` or Windows' own TLS. Forms: [`schemars`](https://docs.rs/schemars/latest/schemars/) makes the JSON Schema from the same struct that `serde` then checks the answer with |
| Exact grades | [`num-rational`](https://docs.rs/num-rational/latest/num_rational/) with big whole numbers | No floating point in a grade (09a) |

**Parts that aren't crates.** `pdfium.dll` and the two `ocrs` model files are not in the repo. `npm run setup` downloads the exact versions named in `src-tauri/resources/versions.json` and refuses a file whose SHA-256 differs; the build checks it again. A test that needs one and doesn't find it fails with "run npm run setup".

**Untrusted files are read in a child process**: the same program file started with `--read-file`, which gets the bytes, gives back text or a picture, and ends. A Windows job object limits its memory and ends it with the parent, and a timer ends it when it hangs. A crash in PDFium then costs one file, not the app. This is not a second program to install, and it lives for seconds. It is no full sandbox: a hole in PDFium would still run as the student. The branch for `--read-file` comes before the single-instance check. `src-tauri` hands the engine the way to start and limit this child, so the engine has no Windows code in it. `test-app` knows `--read-file` too, without the memory limit, and the limit itself has its own test in `src-tauri`.

### A8. Tests

| Kind | Tool | Covers | Can't cover |
|---|---|---|---|
| Rules | `cargo test`, no window, no database | Planner, dates, grades, counts, matching | |
| Engine | `cargo test` with a temporary folder, the router called directly, and a fake Canvas, ntfy and Ollama on local ports | Database, routes, jobs, imports, two owners | |
| Whole app in a browser | Playwright with the [installed Edge](https://playwright.dev/docs/browsers) against `test-app`, a test-only program that runs the engine with fakes and a clock that can be moved | All screens, keyboard, axe, phone width, offline copy, stories over days. Edge and WebView2 share their engine. | The Tauri command, the tray |
| Real window | Playwright connected to the built app through [WebView2's debugging port](https://playwright.dev/docs/webview2) | A handful of checks: window opens, `api` answers, CSP holds, an outside link does not open inside | Anything outside the web page |
| By hand | A list in 01a and 05b | Tray menu, start with Windows, sleep and wake, installer, SmartScreen, a real phone, real Canvas, real Ollama | |

Tauri's [WebDriver route](https://v2.tauri.app/develop/tests/webdriver/) also works on Windows, but needs `tauri-driver` and an Edge driver of exactly the installed version. It isn't used. The real-window checks run on a development build, so they never touch the installed app or its data.

### A9. Permissions, CSP and what the web side may do

- [By default](https://v2.tauri.app/security/capabilities/) every command of an app may be called from every window. So `build.rs` lists the only command (`AppManifest::new().commands(&["api"])`), and one capability gives `allow-api` to the window `main`. No plugin permission is given to the web side, and of the core permissions only the five that a title bar of our own needs: `core:window:allow-start-dragging`, `allow-internal-toggle-maximize`, `allow-minimize`, `allow-toggle-maximize` and `allow-close`. They move, size and close the app's own window and reach no data. The window has `decorations: false`, and the title bar has `data-tauri-drag-region` ([Tauri's page](https://v2.tauri.app/learn/window-customization/)). 01a, Task 8 adds them and tests that the list is exactly this. **If dragging, resizing or snapping is worse than in a normal window**, take Windows' own title bar, drop the five permissions, and leave `.window-buttons` out. The smallest window is 640 by 560 px. `withGlobalTauri` stays off.
- CSP in `tauri.conf.json`: `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' blob:; font-src 'self'; connect-src ipc: http://ipc.localhost; base-uri 'none'; form-action 'none'; frame-src 'none'`. Tauri [adds its own hashes](https://v2.tauri.app/security/csp/) at build time. The phone gets it as a header, with `connect-src 'self'`, and three more lines, because `default-src 'none'` [would block them](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/manifest-src): `manifest-src 'self'; worker-src 'self'; frame-ancestors 'none'`.
- The window never goes anywhere else: every navigation away from the app's own address is stopped. A link with `target="_blank"` does nothing in WebView2 by itself, so in the window an outside `https` link goes to a `pc_only` route, which checks it and opens the student's normal browser.
- Course text is never shown as HTML.

### A10. Installer, versions and updates

- **Installer**: Tauri's NSIS `-setup.exe`, [for the current user, without administrator rights](https://v2.tauri.app/distribute/windows-installer/). No MSI. WebView2 is [part of Windows 11](https://v2.tauri.app/start/prerequisites/). The first installer build downloads the NSIS tools by itself (from general knowledge, unverified).
- **Not signed.** A certificate costs money each year. If the file came from a browser, Windows shows ["Windows protected your PC"](https://v2.tauri.app/distribute/sign/windows/): More info, then Run anyway. An installer that was built on this PC normally shows nothing. If **Smart App Control** is on, Windows blocks unknown unsigned programs, and [there is no exception for a single app](https://learn.microsoft.com/windows/apps/develop/smart-app-control/overview). On this PC the registry says that it is off.
- **Updates**: run the newer `-setup.exe`. It closes the app and replaces it, and the data folder is untouched. Start with Windows comes back at the next start of the app (A3). Tauri's updater is not used: it [must have a signing key](https://v2.tauri.app/plugin/updater/) that can never be lost, and an address to ask, for one PC that builds its own app. Section 11 reopens this.
- **Version**: one number in the root `Cargo.toml`, `0.<section>.<fix>`. Without a number of its own, Tauri [takes Cargo's](https://v2.tauri.app/reference/config/). It is shown in Settings, in the log and in each backup.

### A11. Section 11 when everything is a desktop app

A rented server for many students no longer fits: it would be a second product with its own shell, login, database folders and duty hours. So **each student installs the app on their own PC**. That removes most of the old plan, because no student's data ever reaches the owner of the project: no student folders, sessions, server, status monitoring, far backups or AI bill. What stays: the gates, the school's written yes, the official Canvas login, the privacy notice, the outside review, help, the pilot. What is new: a signed installer and updates that arrive by themselves, since the owner can no longer walk over to the PC.

The hard point is the login. A secret shipped inside an app [is no secret](https://datatracker.ietf.org/doc/html/rfc8252#section-8.5), and whether a school's Canvas gives out logins without one (PKCE) is **unknown**. It is a question to the school and to Instructure, never read out of Canvas's docs by a chat. If the answer is no, a small login service would be needed, and the owner decides again.


### A12. What Part 01a, Task 1 has to prove

Nothing else starts before these hold in a real build on this PC:

1. `npm run tauri build` works with the tools that are here, and gives a `-setup.exe`.
2. The window shows a value that Rust read from a SQLite table through the command `api`.
3. After the window is closed, the process goes on and a test job still ticks each minute. Then the tray's [Open] opens it, it is closed again, and a second start opens it. Started with `--hidden`, no window appears. [Quit] ends it.
4. The installed app and a development build run side by side, each with its own data.
5. `cargo test` runs the same route without a window.
6. The CSP blocks an inline script, and a link to another address doesn't open in the window.
7. An error, a picture and an upload pass the envelope of `api` unchanged. A panic in a route gives a 500, and the next request works.

If one fails, the plan is corrected here first.

### What the PC needs to build it

| Needed | On this PC, checked 27 December 2026 (looked at, nothing installed) |
|---|---|
| Microsoft C++ Build Tools with "Desktop development with C++" | There: Build Tools 2022 with MSVC 14.44 and Windows SDK 10.0.22621 |
| WebView2 runtime | There: 159 |
| Rust, MSVC version | There: 1.92. Tauri's plugins ask for [1.94](https://github.com/tauri-apps/plugins-workspace), and `serde_rusqlite` for [1.96](https://crates.io/crates/serde_rusqlite/0.46.0). **The owner runs `rustup update stable` once, before Section 1 starts.** |
| Node as a build tool | There: 22.17 |
| Free disk | 29 GB. A Rust build folder can take 5 to 10 GB (estimate). `cargo clean` gives it back. |

If the C++ tools were missing, the owner would run `winget install Microsoft.VisualStudio.2022.BuildTools` and tick "Desktop development with C++". Whether a build really works is first tried in 01a, Task 1.

## Folder layout

```
Cargo.toml               the workspace, the version number, shared lint rules
crates/rules/src/<area>/ pure rules and the types they use
crates/engine/src/<area>/ core, backup, sources, canvas, documents, ai, knowledge, calendar, planner, notify, materials, attendance, chat, grades, study
crates/engine/migrations/ 0001-core.sql and so on
src-tauri/               the Tauri program: window, tray, command, capabilities, installer settings. The only Windows-only code.
src/web/<area>/          screens: core, settings, canvas, course, activity, then the same area names
src/web/api-types/       TypeScript types, generated from Rust. Never edited.
tests/                   one crate: rules/, engine/, architecture.rs, support/ (test app, fake Canvas), fixtures/ (made up); and e2e/ for Playwright
experiments/             Section 0 only, throwaway, stays on Node
docs/design/             the approved look: six pages to open in a browser and to copy from
```

## Rules for every plan

1. Code decides, AI reads. Scheduling, dates, counts and grades are pure functions in `crates/rules` with no AI, no clock and no database inside; the current time is passed in.
2. Every table has an owner column, and every query filters by owner.
3. Times are stored in UTC, and shown in the school's time zone.
4. Windows-only code stays in `src-tauri`. The engine builds and passes its tests without a window and without Tauri.
5. Secrets never reach the web side, logs, AI or notifications. One exception: the ntfy topic, shown in Settings after a tap (05a, Task 8).
6. Each code file stays under 500 lines.
7. No unneeded abstraction. The five boundaries in PRD part 9 are the only planned ones.
8. Each task names its test. A section is finished only when its PRD "Done when" list is. It can be merged earlier, with the user's own checks still open: see the [build rules](../../.claude/build-rules.md).
9. Sketches in the plans show what is on a screen and in which order, never how it looks. That comes from [DESIGN.md](../../DESIGN.md).
10. The web side decides nothing. It draws what a route answers, formats times and counts down. A rule that is needed on a screen is a route.
11. A type that a rule takes or gives is defined in `crates/rules/src/<area>/`. The functions around it that need the database are in `crates/engine/src/<area>/`, which passes the type on (`pub use`). The rules crate never names the engine. Where a snippet in a plan shows both together, this rule says which part goes where.
12. **Screens are built with their section**, in the approved look. A screen that `DESIGN.md` lists under "Not designed yet" is made from its parts, and added to `docs/design/` and `DESIGN.md` in the same section.
13. No `unwrap()` or `expect()` outside tests, except where the line above says why it can't fail. No `unsafe` outside `src-tauri`.

## Names in two languages

Rust writes `snake_case` for functions, fields and files, and `PascalCase` for types. JSON and the generated TypeScript keep the Rust field names unchanged. So `due_at` is `due_at` in the database, in Rust, in an answer and on a screen, and one search finds all of them. Only the web side's own functions and components keep TypeScript's `camelCase` and `PascalCase`.

## Plan format

- Path: `docs/plans/NN-short-name.plan.md`, using the `/ecc:prp-plan` template.
- One plan file for each section, named like its file in `docs/prd/`. A large section has parts inside that file (01a, 01b), built in order, each checked and committed alone. A part stays under 500 lines, but the file may be longer.
- There is no code to copy patterns from yet. "Patterns to Mirror" shows the exact pattern set by an earlier **plan**, with its file and heading, and is marked "planned, not yet real code". Never present invented code as existing.
- Include a trace table: every M and S requirement ID, and every "Done when" line and PRD part 9 proof for that section, mapped to a task and a test. L items are listed under NOT Building.
- The template's "stop and ask" becomes: pick the safest reversible default, and list it under "Needs the user" at the top of the plan.
- Tasks are in build order, small enough to check one at a time, each ending with a commit-sized result.
- Check outside facts against official docs and link them. Mark anything not checked as "unverified".

## Contracts

Names that more than one section uses. The plan that creates a contract adds it here in one row, and later plans use it exactly.

| Contract | Kind | Created by | Where defined |
|---|---|---|---|
| `CANVAS_PRIVATE_DIR` | Setting: folder for real course data used in development, outside the repo. Default `%USERPROFILE%\canvas-private`. | Section 0 | [Section 0 plan](00-prove-the-risks.plan.md), "Where things live" |
| AI scoring set, `scoring-set/<document-id>/` with the source file, `source.txt` and `answer.json` (`format_version` 1) | File format, permanent. Later sections may add optional lists, not rename fields. | Section 0 | [Section 0 plan](00-prove-the-risks.plan.md), Task 6 |
| AI pass rule: missed, wrong date, flagged uncertain, invented, real quote | Scoring terms | Section 0 | [Section 0 plan](00-prove-the-risks.plan.md), Task 8 |
| `docs/results/00-results.md` | Written results, with courses as Course A, Course B | Section 0 | [Section 0 plan](00-prove-the-risks.plan.md), Task 13 |
| Core data model: table names, key columns, and which section adds each | Database. Later sections may add, not rename. | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), "Core data model" |
| `STUDY_HOME` (default `%LOCALAPPDATA%\study-app-data`, with `data\`, `backups\`, `logs\`), `STUDY_PORT` (8787). A development build has its own of both. | Settings from the environment | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), "Where things live" |
| `with_db(owner, work)`, `OwnerDb`, `db.transaction(work)`, `owner_of(caller)` | The only way to the database, and to the owner. The lock is taken once, transactions join. | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), REPOSITORY_PATTERN, Task 4 |
| `Caller` (`Window`, `Phone`), `pc_only`, command `api`, `callApi`, `GET /api/me` | Who asks, what the phone may not, and the one way in for the window | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), SERVICE_AND_ROUTE_PATTERN, Tasks 1 and 7 |
| `Registry` | What later sections add at start: questions, undo, change handlers, message kinds, Chat actions. The same name again replaces it. | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), REGISTRY |
| `Platform` | What only Windows can do, handed in by `src-tauri`: asset files, opening addresses and folders, restart, start with Windows. Later parts add `mark_from_internet` (01b), `start_reader` (02a) and `free_bytes` (06a). Tests hand in made-up ones. | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), PLATFORM |
| `AppError`, `ErrorCode`, and the `{ error: { code, message } }` answer | Error shape. Areas add codes. | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), ERROR_HANDLING |
| `Secret`, `save_secret`, `read_secret`, `delete_secret`, `list_missing_secrets` | Secrets in the Windows Credential Manager, and log scrubbing | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), LOGGING_PATTERN, Task 5 |
| `record_activity`, `register_undo`, `undo_activity` | Activity log and undo | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), ACTIVITY_PATTERN, Task 6 |
| `Job` | Everything that runs on a schedule or after waking | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), JOB_PATTERN, Task 6 |
| `read_setting`, `save_setting` | Student's settings, one list with defaults | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), Task 6 |
| `useApi`, `StatusLine`, `src/web/core/show-time.ts` | Web shell, and showing times in the school's zone | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), Task 8 |
| `make_test_app`, `test-app`, `architecture.rs`, `npm run check`, `test`, `build`, `test:e2e`, `test:window`, `audit`, `setup` | Test engine with two owners, the test-only program for Playwright, rule checks, commands | Section 1a | [Part 01a](01-canvas-connection.plan.md#part-01a-foundation), TEST_STRUCTURE, Tasks 2 and 4 |
| `import_records`, `RecordInput`, `record_kinds` | The one way outside data enters, from any source | Section 1b | [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), IMPORT_PATTERN, RECORD_SHAPE |
| `CanvasSource`, `ReadResult` | Canvas boundary. The login stays inside `crates/engine/src/canvas`. | Section 1b | [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), CANVAS_BOUNDARY |
| `ensure_file` | Get a course file's content, downloading only if needed | Section 1b | [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), Task 9 |
| `read_canvas_info`, and the rules `find_connection_state`, `find_reminder` | Connection status and expiry reminders. Section 5 sends them. | Section 1b | [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), Task 8 |
| Fake Canvas, `describe_for_each_login` | Test support | Section 1b | [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), Task 3 |
| `open_public_url` | The only way to open an address outside Canvas. Refuses private network addresses. | Section 1b | [Part 01b](01-canvas-connection.plan.md#part-01b-canvas-connection), Task 2 |
| `fill_form`, `FormJob`, `FormResult`, `AiModel`, `ai_for(db)` | AI boundary: read this text, fill in this form. "waiting" is a normal result. The queue always comes from `ai_for(db)`, also for `write_text`. | Section 2a | [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), AI_BOUNDARY |
| UNTRUSTED_TEXT_PATTERN | How outside text is put in a prompt | Section 2a | [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), UNTRUSTED_TEXT_PATTERN |
| `ParsedDocument`, tables `document`, `document_page` | Text of any file or page, by page | Section 2a | [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), PARSED_DOCUMENT, Tasks 1, 2 |
| `locate_quote`, `normalize_for_match` | The exact quote check | Section 2a | [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), Task 3 |
| `resolve_when`, `WhenContext`, `WhenResult` | Words to a date | Section 2a | [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), Task 4 |
| `npm run score -- <model>` | Scores any model on the scoring set | Section 2a | [Part 02a](02-course-knowledge.plan.md#part-02a-reading-documents), Task 8 |
| `fact` rows and who may write them, `choose_value` | Sources, corrections and conflicts | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), FACT_MODEL, Task 2 |
| `DueValue` | A day, and a moment if a time was given | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), DUE_VALUE |
| `list_tasks`, `TaskView`, `TaskType`, `Chosen` | How every section reads deadlines | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), TASK_VIEW |
| `course_entry` and its kinds | Meetings, topics, weights, policies, people, breaks, outside sites | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), Task 1 |
| `set_user_value`, `clear_user_value`, `add_task`, `hide_task`, `show_task` | Changes by the student, with undo | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), Task 5 |
| `match_item`, `title_parts` | Same item or not | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), Task 3 |
| `QuestionInput`, `ask_question`, `register_answer`, `answer_question`, `hide_question`, `list_questions`, `QuestionCard` | Everything that waits for the student | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), QUESTION_CONTRACT |
| `add_canvas_items`, `update_canvas_dates` settings: `acts` or `asks` | How much the app does alone | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), Task 4 |
| `parse_calendar` | Reads a calendar file | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), Task 6 |
| `reading`, `reading_item` | What the AI proposed, before it counts | Section 2c | [Part 02c](02-course-knowledge.plan.md#part-02c-syllabus-review-hidden-deadlines-and-coverage), READING_STATE |
| `check_coverage`, `CoverageLine` | What was found and what is missing | Section 2c | [Part 02c](02-course-knowledge.plan.md#part-02c-syllabus-review-hidden-deadlines-and-coverage), COVERAGE_LINE |
| `list_course_entries`, `EntryView`, `SourceLine` | Reading meetings, topics, weights and policies with their sources | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), TASK_VIEW |
| `Question`, `Answer`, `AnswerHandler`, `relevant_on` (order), `expires_on` (when it goes) | Shapes of the question contract | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), QUESTION_CONTRACT |
| `school_time_zone`, `to_due_value` | The school's zone, and a day and clock time to a `DueValue` | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), Task 1, DUE_VALUE |
| `ClassMeeting`, `list_meetings`, `change_meeting`, `clear_meeting_change`, `add_meeting` | Dated classes with permanent ids. `regenerate_meetings` never touches `meeting_change`. | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), CLASS_MEETING |
| `register_change_handler`, `announce_change`, `Change` | Tells later parts that something a plan depends on changed. Areas here: `course`, `meetings`, `busy`, `school_days`, `settings`. Later sections add theirs to the type. | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), CHANGE_SIGNAL |
| Questions `term_dates`, `school_break`, `pattern_start`, `class_change`, `moved_class_left`, `exam_cluster` | What the calendar asks | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), Tasks 3, 9 |
| `CalendarItem`, `list_calendar` | What calendar views draw. Section 4 adds `study_block` items. | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), CALENDAR_ITEM |
| `TakenTime`, `list_taken`, `free_slots`, setting `quiet_hours` | The planner's view of time. Study blocks are never in `list_taken`. | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), TAKEN_TIME |
| `school_day`, `weekly_days`, `plan_meetings`, `exam_slot` | School-wide days, repeating days, classes from a pattern, exams in the day | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), Tasks 1, 4 |
| `add_course_entry`, `hide_course_entry` | Class times typed in by the student | Section 3a | [Part 03a](03-calendar-and-today.plan.md#part-03a-time-classes-and-the-calendar), Task 3 |
| `pick_next`, `NextThing`, `BlockView` | What is next, and the shape Section 4's blocks must have | Section 3b | [Part 03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add), NEXT_THING |
| `describe_due`, `hand_in_label` | Words for deadlines, for screens and messages | Section 3b | [Part 03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add), Task 1 |
| `compare_questions`, `hidden_until` | Order of questions, and "Not now" | Section 3b | [Part 03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add), Task 4 |
| `read_quick_add`, `QuickAddDraft`, `Choice` | One typed line to an item, without AI | Section 3b | [Part 03b](03-calendar-and-today.plan.md#part-03b-today-needs-you-and-quick-add), QUICK_ADD_DRAFT |
| `make_plan`, `PlanInput`, `WorkItem`, `PlanOutput` | The planner: one pure function, minutes in and minutes out | Section 4a | [Part 04a](04-planner.plan.md#part-04a-making-the-plan), MAKE_PLAN |
| `collect_work` | The one place that decides what gets planned. Sections 7, 9 and 10 add to it. | Section 4a | [Part 04a](04-planner.plan.md#part-04a-making-the-plan), Task 3 |
| `study_block`, `list_blocks`, `StudyBlockView`, `read_short` | Blocks and what is not in the plan. A moved block keeps its id. | Section 4a | [Part 04a](04-planner.plan.md#part-04a-making-the-plan), STUDY_BLOCK |
| `estimate_for`, fields `estimate_minutes` and `work_done`, `TaskView.estimate_minutes`, `is_work_done`, `word_count` | How long work takes, and that it is finished. `work_done` is not "handed in". | Section 4a | [Part 04a](04-planner.plan.md#part-04a-making-the-plan), Tasks 1, 2 |
| Settings `study_limits`, `preferred_study_time`, `study_blocks`, `finish_early_hours`, `change_plan` | What the plan must respect, and whether it may change by itself | Section 4 | [Part 04a](04-planner.plan.md#part-04a-making-the-plan), Task 1; [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), Task 1 |
| `request_plan`, `replan_if_needed`, `PlanChange`, `Change` area `plan` | When the plan is made again. `plan` is announced after blocks changed. | Section 4b | [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), REPLAN_PATTERN |
| `answer_block`, `skip_block`, `move_block`, `set_pinned` | The only ways to act on a block, all with undo | Section 4b | [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), BLOCK_ACTIONS |
| `clear_days`, `set_light_day`, `add_extra_time`, `clear_day_limit`, table `day_limit` | Sick, away, light and extra days | Section 4b | [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), BLOCK_ACTIONS, Task 5 |
| `time_sample`, `learned_estimate` | Real times, and what is learned from them | Section 4b | [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), Task 7 |
| Questions `does_not_fit`, `pinned_problem`, `unfinished_work`, `old_work`, `plan_change`, `project_steps` | What the planner asks | Section 4b | [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), Tasks 1, 3, 4, 6, 8 |
| `TaskView.joined_task_ids` | Ids of tasks that were joined into this one. Anything that stores a `task_id` looks here too. | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), TASK_VIEW, Task 3 |
| `register_message_kind`, `MessageKind`, `Candidate`, `MessageText` | The one way to tell the student something on the phone. `item` is told once, ever. | Section 5a | [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages), MESSAGE_KIND |
| `decide_messages`, `UrgentCase` | Limits, quiet hours, combining. Names no kind. The four urgent cases are closed. | Section 5a | [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages), DECIDE_MESSAGES |
| `Sender` | How messages travel. `ntfy_sender.rs` is the first. | Section 5a | [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages), SENDER |
| `notification`, `notification_item`, `seen_task`, `task_change` | Outbox and history; what changed on a task, from any source | Section 5a | [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages), Tasks 1, 3, 6 |
| Settings `send_messages`, `messages_per_day`, `weekly_plan_at`, `message_kinds`, `hide_names` | What reaches the phone | Section 5a | [Part 05a](05-phone-and-briefs.plan.md#part-05a-messages), Tasks 1, 8 |
| `StudyView`, `/study/<block_id>`, area `crates/engine/src/study` | The simple study screen. Section 10 adds its tools there. | Section 5b | [Part 05b](05-phone-and-briefs.plan.md#part-05b-the-app-on-the-phone), STUDY_VIEW, Task 4 |
| OFFLINE_COPY | What the phone keeps: the app's files, the last Today, and from 10a on today's review cards. Nothing else. Changes are never queued on the phone. | Section 5b | [Part 05b](05-phone-and-briefs.plan.md#part-05b-the-app-on-the-phone), OFFLINE_COPY |
| `start_block`, `StudyBlockView.started_at` | Starting a block, once | Section 4a | [Part 04a](04-planner.plan.md#part-04a-making-the-plan), STUDY_BLOCK |
| `MaterialView`, `list_materials`, `read_material_text`, tables `material`, `material_text` | Every course file, page, link and own file, and its text by slide. Ids are permanent. | Section 6a | [Part 06a](06-materials-and-lectures.plan.md#part-06a-the-library), MATERIAL, LIBRARY_CONTRACT |
| `search_materials`, `SearchHit` | Search with the slide number. `some_words` and `meaning` are only "the closest thing". | Section 6a | [Part 06a](06-materials-and-lectures.plan.md#part-06a-the-library), LIBRARY_CONTRACT, Tasks 4, 8 |
| Settings `material_space_mb`, `search_by_meaning` | Space for course files (4,000); the second AI model | Section 6a | [Part 06a](06-materials-and-lectures.plan.md#part-06a-the-library), Tasks 3, 8 |
| `match_lectures`, `read_name`, `number_lectures`, `place_topics` | Pure rules: which file belongs to which lecture, and why | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), MATCH_LECTURES, Tasks 1 to 3 |
| `get_lecture`, `list_lectures`, `lectures_of`, `LectureView` | Everything about one lecture. A `likely` file is always shown as "maybe". | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), LECTURE_VIEW |
| `material_match` (app), `material_decision` (student) | Matching again never writes the second table | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), Task 4 |
| `lecture_change` | "One lecture behind", and the professor's own count | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), Task 1 |
| `Change` area `materials` | Files or status of a lecture changed, late slides included | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), Task 4 |
| Questions `likely_match`, `lecture_count`, `no_slides`, `slides_move` | What matching asks | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), Task 5 |
| `links_for_block` | Slides first in `StudyBlockView.links`; `https` addresses before those that need the PC | Section 6b | [Part 06b](06-materials-and-lectures.plan.md#part-06b-lectures-and-their-slides), Task 7 |
| `mark_classes`, `list_marks`, `Mark`, table `attendance`, `Change` area `attendance` | What the student said about a class. No row means attended. "Cancelled" is `change_meeting`. | Section 7a | [Part 07a](07-attendance-and-catchup.plan.md#part-07a-attendance), ATTENDANCE |
| `AbsenceRule`, `count_absences`, `absences_of` | The course's rule, and the only place that counts. Always "your own count", never in a message or in `/api/today`. | Section 7a | [Part 07a](07-attendance-and-catchup.plan.md#part-07a-attendance), ABSENCE_RULE |
| `what_if`, `Fact` | Facts about missing a coming class, unknown rule first. Section 8 shows them as they are. | Section 7a | [Part 07a](07-attendance-and-catchup.plan.md#part-07a-attendance), Task 6 |
| Questions `missed_week`, `absence_rule`, `absence_limit`, `old_catch_up`, `plan_catch_up`, `missed_exam` | What attendance and catching up ask | Section 7 | [Part 07a](07-attendance-and-catchup.plan.md#part-07a-attendance), Tasks 2, 4, 5; [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), Tasks 1, 5, 6 |
| `path` on a question's option | Opens a page of the app instead of answering | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), QUESTION_CONTRACT |
| `catch_up`, `list_catch_ups`, `get_catch_up`, work key `catchup:<subject_id>` | Lectures and videos to catch up on, dropped ones included | Section 7b | [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), CATCH_UP |
| `plan_with_wishes`, `wish_deadline`, `series`, `place` | "By then, if it costs nobody anything", and an order. Called through `plan_with_extra` once 09b is built. | Section 7b | [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), WISHED_PLAN |
| `read_work`, `set_work_minutes`, `finish_work` | Changing or finishing work, whether it is a task or not | Section 7b | [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), Task 1 |
| `plan_run.changes` | What a run did, so that undoing its cause can put it back | Section 4 | [Part 04b](04-planner.plan.md#part-04b-living-with-the-plan), Task 2 |
| Settings `catch_up_minutes` (60), `add_catch_ups` (`acts` or `asks`) | Catch-up blocks | Section 7b | [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), Task 1 |
| Message kinds `missed_week` (line only), `catch_up`, `late_slides` | Section 7's messages, none urgent | Section 7 | [Part 07a](07-attendance-and-catchup.plan.md#part-07a-attendance), Task 5; [Part 07b](07-attendance-and-catchup.plan.md#part-07b-catch-up), Tasks 4, 5 |
| `is_private` on a question | Its words never go into the phone's kept copy of Today | Section 2b | [Part 02b](02-course-knowledge.plan.md#part-02b-facts-corrections-and-the-calendar-link), QUESTION_CONTRACT |
| `register_chat_action`, `register_chat_question`, `Part`, `Found`, `Focus` | The one way to add something to Chat. The core names no action. The same name again replaces it. | Section 8a | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), CHAT_FORM, CHAT_REGISTRY |
| `ChatAnswer`, `AnswerLine` | A `fact` line must carry its source. AI text has its own kind of line. | Section 8a | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), CHAT_ANSWER |
| `chat_message`, `chat_proposal`, `rehearse` | History, and changes that wait for a tap | Section 8a | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), PROPOSAL, Task 6 |
| `collect_activities` | The activity ids written during a piece of work, to undo them together | Section 8a | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), Task 6 |
| `suggest_moves`, `raise_limit` | A place for a block on a wished day, or the two nearest offers; a higher limit for any day | Section 8a, in the planner's folder | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), Task 5 |
| `tests/fixtures/chat/requests.rs`, `npm run chat-set -- <model>` | The fixed set of requests. Each new chat action adds rows. | Section 8 | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), Task 8; [Part 08b](08-chat.plan.md#part-08b-chat-that-explains-fast-and-safe), Task 6 |
| `write_text`, `WriteJob`, `AiModel.write` | AI text for the student to read, word by word. Never parsed, never acted on. | Section 8b | [Part 08b](08-chat.plan.md#part-08b-chat-that-explains-fast-and-safe), WRITTEN_TEXT |
| `hold_background`, `warm_up` | Background reading waits while the student chats | Section 8b | [Part 08b](08-chat.plan.md#part-08b-chat-that-explains-fast-and-safe), Task 2 |
| Setting `chat_skips_confirm` (off) | Small changes without a tap, only if the patterns read the whole sentence | Section 8a | [Part 08a](08-chat.plan.md#part-08a-chat-that-answers-and-does), Task 6 |
| `calculate_grade`, `final_with`, `what_is_needed`, `GradeInput`, `Fraction` | The one grade calculation, in exact fractions. No floating point. | Section 9a | [Part 09a](09-grades.plan.md#part-09a-knowing-where-you-stand), GRADE_INPUT, CALCULATE_GRADE |
| `list_scores`, `has_score`; facts `score`, `score_use`, `grade_group` | The only way to a score. Never in `TaskView`, messages, `/api/today` or an AI prompt. | Section 9a | [Part 09a](09-grades.plan.md#part-09a-knowing-where-you-stand), COURSE_GRADING, Task 1 |
| `grade_of`, `set_course_grading`, table `course_grading`, `Change` area `grades` | Result, what is needed, Canvas's number and the reason; the student's choices for a course | Section 9a | [Part 09a](09-grades.plan.md#part-09a-knowing-where-you-stand), COURSE_GRADING |
| Record kind `course_total`; optional `group_external_id`, `left_out_of_final`, `grading_type`, `graded_at`, `never_drop_external_ids` | What Canvas says about grades. All field names are to be confirmed in 0A. | Section 9a | [Part 09a](09-grades.plan.md#part-09a-knowing-where-you-stand), Task 1 |
| `plan_with_extra`, `PlanInput.extras`, `is_at_risk` | **The way to call the planner from now on.** Extra blocks only use time the finished plan left free. | Section 9b | [Part 09b](09-grades.plan.md#part-09b-grades-that-help), EXTRA_TIME, Task 1 |
| `collect_extras`, `points_at_stake`, work key `extra:<task_id>`, block reason `target`, setting `grade_push` | Who gets extra time, and what an item can give or cost | Section 9b | [Part 09b](09-grades.plan.md#part-09b-grades-that-help), Tasks 1, 2, 4 |
| `read_late_rule`, `late_until`; questions `missing_work`, `score_changed` | Until when late work counts; planning it after its due date | Section 9 | [Part 09b](09-grades.plan.md#part-09b-grades-that-help), Task 3; [Part 09a](09-grades.plan.md#part-09a-knowing-where-you-stand), Task 1 |
| Message kind `new_grade`; settings `grade_points` | "A grade arrived in Bio", never which or what; the GPA scale | Section 9b | [Part 09b](09-grades.plan.md#part-09b-grades-that-help), Tasks 4, 5 |
| `pause_block`, `resume_block`, `extend_block`, `studied_seconds` | Pausing and extending a started block. The timer and the suggested minutes leave pauses out. | Section 10a | [Part 10a](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews), Task 1 |
| `study_item`, `study_review`, `list_items`, `add_card`, `answer_item` | Cards, terms and questions. `next_on` null: not in the reviews. | Section 10a | [Part 10a](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews), STUDY_ITEM |
| `after_answer`, `pick_reviews`, `REVIEW_GAPS_DAYS` | When an item comes back, and which 20 are asked today | Section 10a | [Part 10a](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews), REVIEW_SCHEDULE, Task 5 |
| Settings `review_minutes` (10), `study_rhythm` (off) | `build_input` takes the review minutes off each day's `limit`. Reviews are no work item. | Section 10a | [Part 10a](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews), Tasks 1, 6 |
| `study_note`, `LectureView.typed_notes` | Typed notes of a lecture. In no message, AI prompt or `/api/today`. | Section 10a | [Part 10a](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews), Task 3 |
| `to_plain_notation` | Formulas as plain text (x², H₂O), and whether that worked. No HTML. | Section 10a | [Part 10a](10-study-mode.plan.md#part-10a-focus-sessions-notes-cards-and-reviews), Task 4 |
| `fill_exam_blocks`, `refill_exam`, `get_exam_plan`, `topics_of_exam` | What goes into the exam blocks the planner made. Never when or how long. | Section 10b | [Part 10b](10-study-mode.plan.md#part-10b-exam-plans), EXAM_PLAN |
| `read_covers`, fields `exam_format`, `exam_allowed`; questions `exam_covers`, `exam_over` | What an exam covers and allows; "was the study time right?" | Section 10b | [Part 10b](10-study-mode.plan.md#part-10b-exam-plans), Tasks 1, 2, 5 |
| `may_help`, `course_study`, question `ai_rule` | The only place that says whether AI study help is allowed now: switch, live exam, open quiz. Asked when making and when showing. | Section 10c | [Part 10c](10-study-mode.plan.md#part-10c-study-help-from-the-ai), STUDY_HELP, Task 1 |
| `is_gate_open`, `made_with`, `study_judgement` | Each kind of AI study help stays off until judged. Another model or instruction closes it. | Section 10c | [Part 10c](10-study-mode.plan.md#part-10c-study-help-from-the-ai), Task 5 |
| `check_question`, `check_term`, `check_point` | What the AI wrote, against the slides. The only way into `study_item` and `study_made`. | Section 10c | [Part 10c](10-study-mode.plan.md#part-10c-study-help-from-the-ai), CHECKED_OUTPUT |
| Chat question `practice` | "Quiz me on..." gives a link. The list is at 44 names. | Section 10c | [Part 10c](10-study-mode.plan.md#part-10c-study-help-from-the-ai), Task 8 |
| `official_login`, `SchoolLogin`, `permissions.rs` | The real login behind `CanvasLogin`. **A new Canvas endpoint needs a line there and a new yes by the school.** | Section 11a | [Part 11a](11-other-students.plan.md#part-11a-approval-official-login-and-a-program-for-others), OFFICIAL_LOGIN, Tasks 2, 3 |
| `may_use_ai`, `AiStatus::SwitchedOff`, `SchoolRules` | The student's consent and the school's rules, asked by `ai_for(db)` | Section 11b | [Part 11b](11-other-students.plan.md#part-11b-consent-privacy-and-the-pilot), Task 1 |
| `docs/results/11-gates.md` | Gates, outside answers and costs, each with evidence | Section 11a | [Part 11a](11-other-students.plan.md#part-11a-approval-official-login-and-a-program-for-others), Task 1 |

## Decision log

| Section | Decision | Reason |
|---|---|---|
| 0 | The GitHub repo is public, so real course data stays outside it, and docs use course aliases only | Ignore rules alone can be bypassed by mistake |
| 0 | `experiments/` uses plain `.mjs` with no packages, on Node, an exception to the Tauri shape | Throwaway, nothing to install, deleted after Section 0 |
| 0 | The test token is encrypted for the Windows account, and only the user runs scripts that touch Canvas, never an AI agent | PRD part 11, and Canvas policy section 3(j) |
| 0, 1 | The app is built first, against a fake Canvas. Test 0A runs with the user's own token once 01b is ready for it, without waiting for the school. | The user's decision, 26 December 2026. A "no" from the school still stops the real connection. |
| 0 | 0B and 0C come after 0A, and course files come through the token instead of being saved by hand | The user's decision. By hand stays the fallback for blocked files. |
| 0 | First models to test: `qwen3.5:9b`, `qwen3.5:4b`, `gemma4:e4b`. No model is chosen until 0C has results. | Sizes suit the PC and its 33 GB of free disk |
| 0 | Every Ollama call sets `num_ctx`, and treats a cut-off answer as an error | The default is 4k tokens on this PC, which cuts long syllabi |
| 0 | Old code is removed only after the user's explicit OK, by a normal commit, with the tag `old-app-before-purge` | Keeps history and can be undone |
| 1 | Split into 01a (foundation) and 01b (Canvas), built in that order | Each can be checked alone |
| 1 | A sync writes only `source_record`. User corrections and AI findings are `fact` rows. | No sync can overwrite a correction (PRD rule 5) |
| 1 | An item counts as removed only when its whole list was read | A failed page must not look like deleted work |
| 1 | The simulated official login lives in `tests/`, not in the app | PRD part 9: unused versions are not built |
| 1 | Canvas facts not in Section 0's table are marked "confirm in 0A", and Canvas's docs were not fetched again | Canvas policy section 3(j) |
| 2 | Split into 02a (reading), 02b (facts, calendar link), 02c (review, coverage), built in that order | Each can be checked alone, and 02b is useful without any AI |
| 2 | The AI copies the words ("Week 5"), and code works out the date. The AI's own guess is only a second opinion. | PRD rule 1 |
| 2 | Quotes must match exactly after fixed clean-up steps, and may not cut a word or number. No "almost the same". | "October 1" would otherwise be found inside "October 12" |
| 2 | Three small forms per syllabus, not one. The app's own score replaces 0C's as the final word. | Small models lose items in long forms |
| 2 | What the AI read waits in `reading_item`. It becomes a `fact` only when the student accepts it. | A misread date can't reach the plan |
| 2 | An accepted announcement or description becomes the student's own value, with the quote | The PRD ranks it as a suggestion only |
| 2 | If two sources agreed and Canvas then changed, the Canvas date is taken over. Every other disagreement asks. | Joins S2-22 with PRD part 4 |
| 1 | The web side is rebuilt on change (`vite build --watch`) and loaded from the program. No Vite dev server. | One address and one CSP, the same as in the installed app. `tauri dev` runs with `--no-dev-server`, since it [starts one of its own](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-cli/src/dev.rs) otherwise. |
| 2 | New libraries: `pdfium-render` with a pinned `pdfium.dll`, `zip`, `quick-xml`, `scraper`, `icalendar`, `rrule`; for photos and scans only: `ocrs` | Each does something we should not write ourselves. See A7. |
| 2 | `unicode-normalization` for NFKC | Rust's standard library has none, and quotes must match exactly |
| 2 | Photos are read by OCR, not by the AI model | An AI could invent the sentence it quotes |
| 2 | An Ollama model that runs on another computer is refused | It can be called through the local address, and would send course text away |
| 3 | Split into 03a (time, classes, calendar) and 03b (Today, Needs you, quick add), built in that order | Each can be checked alone, and 03b stands on 03a's records |
| 3 | Class meetings are stored rows with permanent ids. The student's change to one class is in its own table, which updating never writes. | Sections 6 and 7 attach slides and absences to them, and no update can undo a change |
| 3 | When a pattern changes by itself, only classes from today on follow | Past classes carry attendance |
| 3 | A break named in one course is asked about for the others, not copied | It may be one professor's day off |
| 3 | Repeating busy times are a rule, worked out when read | Nothing hangs on a single one |
| 3 | We build the calendar views ourselves. FullCalendar 7 (MIT) is the fallback. | They only show things, a phone needs a list, and Rust already does the time zones |
| 3 | All time zone work is in Rust. Screens get days, minutes and finished words. | A phone abroad must show the school's time |
| 3 | A personal calendar enters through `import_records` as `personal_event`, and never becomes a task. All-day events don't block time. | One way in for outside data |
| 3 | Quick add uses fixed rules, not AI | Works at once, and the same line always gives the same item |
| 3 | New test library `@axe-core/playwright` (MPL-2.0) | Checks contrast and labels on every screen |
| 4 | Split into 04a (making the plan) and 04b (living with it), built in that order. Migrations `0007` and `0008`. | 04a is useful with one button, and 04b stands on it |
| 4 | No optimisation library and no property-test library | Earliest deadline first finds room when there is room, and every block can be explained. A seeded generator of our own is enough. |
| 4 | New work is never placed on today unless it would be late otherwise, or the student asks for extra time | Today should not change under the student |
| 4 | The 24-hour target gives way before anything goes short. The daily limit never does. | PRD part 8 and S4-32 |
| 4 | When it does not fit, time is shared out by weight, whole need first. The plan stays valid while the question is open. | "A 0.5% task never pushes out exam study", and ignoring a question must be safe |
| 4 | "Start earlier" is offered only for a day the student closed | The planner already starts earlier by itself when there is room |
| 4 | Undoing a change gives back the exact plan from before it. Undoing a plan pins what goes back. | Otherwise the next plan would move it again |
| 4 | Estimates and "finished" are the student's own facts, not planner tables | Undo, joining tasks and sync safety already work there |
| 4 | Learning is the middle of the last 5 real times, from 3 on, for each course and kind of work | Can be explained in one line, and one bad night does not matter |
| 4 | Project steps come from fixed lists, without AI. The AI only finds steps the professor wrote (02c). | A small model would give the same three words, slower |
| 5 | Split into 05a (messages) and 05b (the phone), built in that order. Migration `0009`. | 05a is useful with only the ntfy app, and 05b links from its messages |
| 5 | Every message is told once by a database rule on what it tells, not on its text | Restarts, new wording and moved times can't cause a second one |
| 5 | If it is unclear whether a message went out, ntfy is asked. If that is no longer possible, it is not sent again. | A missing message is better than a double one, and the app shows the thing anyway |
| 5 | Texts use clock times and "At 7:30 pm Canvas showed...", never "in 4 hours" or "you have not" | They may wait 48 hours while the PC is off |
| 5 | Buttons in messages are links into the app. No request is sent from a button. | An iPhone shows nothing when such a request fails, and the access guard would need a hole |
| 5 | A change that could not be saved on the phone is not kept for later | The plan may have changed by then. "Not saved" is honest. |
| 5 | The ntfy topic may be shown in Settings, after a tap. The only exception to rule 5. | The phone has to be told the topic |
| 5 | A "Canvas was last checked..." message always waits at ntfy, and each sync pushes it on | It is the only way to be told that the PC itself is off |
| 6 | Split into 06a (library, built whatever 0B says) and 06b (lectures). Migrations `0010` and `0011`. | 06a is useful alone, and only 06b depends on 0B |
| 6 | Search is SQLite's own FTS5, with its own copy of the text | Nothing to install. Pointing at another table's rowid breaks when a backup rewrites the file. |
| 6 | Course files are never shown in an `iframe` or as HTML. The app shows its own text, and PDF pages as pictures made in Rust. | Files are untrusted |
| 6 | At most 4 GB of course files, and nothing fetched by itself below 10 GB free. The app deletes no original by itself. | About 30 GB were free, and backups double each file |
| 6 | A lecture number counts only after the count was proven by a date or a tap | In a trial with made-up courses the looser rule confirmed wrong files, the strict one none |
| 6 | Matching uses no AI | Each reason can be shown, and the same files always give the same answer |
| 6 | After a cancelled class, topics move one class on, marked as not sure. Deadlines and exams never move. | S6-16, and rule 1 |
| 6 | Search by meaning compares all vectors in memory, no vector database. Off by default. | 8,000 slides took 6 ms |
| 7 | Split into 07a (marks, rules, count) and 07b (catch-up), built in that order. Migrations `0012` and `0013`. | 07a is useful alone |
| 7 | Absences are counted when shown, never stored | Undo, a cancelled class or a corrected rule can't leave a wrong number |
| 7 | The absence limit is read by fixed patterns from the quote, not taken from the AI's `limit`. Any doubt means "unknown". | "More than 3" allows 3, "3 or more" allows 2, and a small model mixes them up |
| 7 | A catch-up is ordinary work with a loose deadline (14 days or the next exam) and a wish to be done before the next class | A full week must not report a catch-up that fits next week. Tried on 10,000 weeks: no other work lost time. |
| 7 | Undoing a change puts back what that run moved, where it still stands untouched, and keeps later changes | One rule for all undo. Exact if nothing else happened. |
| 7 | The email draft is a fixed text without AI, and can only be copied | A model invents friendly reasons |
| 7 | Absence limits warn in the app only | No message may contain an absence count (S5-25) |
| 8 | Split into 08a (answers, actions, undo, history) and 08b (explaining, speed, planted text), built in that order. Migration `0014`. | 08a works without any AI |
| 8 | Fixed patterns read first, and only if every word fits. The AI reads the rest. | Instant, works with the AI off. In a trial they read 35 of 59 requests and none of 30 tricky sentences wrongly. |
| 8 | The AI copies words into a form of five fields. Code rejects words the student did not type. | It can't invent a course, day or number |
| 8 | All 41 names are shown to the model at once. Two steps only if the measured set fails. | A second call costs time |
| 8 | The call that chooses an action never sees text from outside, not even a title. The call that explains has no form. | S8-31 holds even with a model that obeys planted text |
| 8 | What is from the course files is labeled by code for a whole answer, not by the AI for each sentence | A small model can't be trusted to say where it knows something from |
| 8 | A card is made by running the change and rolling it back | It shows the real warnings, and never offers what would be refused |
| 8 | No Markdown, links or pictures from AI answers, no second chat model, no tool loop, no MCP | Smaller, and nothing to abuse |
| 9 | Split into 09a (knowing) and 09b (using), built in that order. Migrations `0015` and `0016`. | 09a is useful without the planner, messages or Chat |
| 9 | Grades are calculated in exact fractions (`num-rational`), and only rounded when shown. A cutoff is compared with the unrounded number. | 8.33 and 0.1 have no exact floating-point value, and a letter can hang on it |
| 9 | Group weights count in full as soon as the group has a score; "need" is worked out from the final total | Believed to be Canvas's way, so a difference has a reason. To be confirmed in 0A. |
| 9 | Dropped scores: the set that leaves the best result, not the lowest percentages | With different points the two differ (67.5% against 50% in the example). Checked against every combination on 5,000 courses. |
| 9 | A missing item counts as 0 unless the student switches it off | The safer number, as in the PRD's example, and always said beside it |
| 9 | What-if is a route that only calculates and answers. It writes nothing, and no table for tried scores exists. | One calculation in one language. What is never stored can't be mixed up with real scores. |
| 9 | A difference from Canvas is explained by trying each reason, at most two together. None fits: "I don't know why". | With more reasons, chance fits too |
| 9 | The push is a second pass into free time, 30 to 60 minutes, at most 3 courses, never today, days under three quarters of the limit | It can't cost other work anything. On 5,000 weeks no other block changed. |
| 9 | A grade message names the course only, not the item | S9-23, and the text passes through ntfy, Apple and Google |
| 10 | Split into 10a (sessions, notes, cards, reviews), 10b (exam plans) and 10c (everything with AI), built in that order. Migrations `0017` to `0019`. | 10a and 10b ship even if the local AI fails |
| 10 | Reviews use fixed gaps of 3, 7, 14, 30 and 60 days, in our own few lines. Not SM-2 or FSRS. | Two buttons are enough, anyone can check a date by hand, no permission or dependency needed. Every answer is stored, so it can be changed later. |
| 10 | Reviews lower the daily limit by 10 minutes and have no clock time | The planner's 13 rules stay as they are |
| 10 | The planner decides when exam study happens, and a pure function only fills the blocks with topics | One scheduler. A rating never moves a block. Tried on 20,000 made-up exams. |
| 10 | Unknown coverage: assume everything since the last exam, say "assumed", ask once | prd/10 |
| 10 | Summaries go through a form, not `write_text` | Each point needs a quote that code can check |
| 10 | The AI gives an answer and three wrong ones, and code makes the choices | The answer can't be missing from them |
| 10 | Each kind of AI help opens only after the student judged it on 5 decks: 45 of 50 for questions | In the trial a question with the sense turned around passed every check by code |
| 10 | A syllabus that mentions AI switches AI study help off until the student answers | The app can't judge what a professor's sentence allows |
| 10 | The app asks "Are you taking it now?" while an online quiz is open | It can't see whether a quiz was started |
| 10 | Formulas are plain text, and the slide shows the original. No math library. | Slide text has lost its raised digits anyway. KaTeX is the fallback. |
| 10 | The phone also keeps today's review cards, to read only | The rule "changes are never kept on the phone" stays |
| All | The app is called "Project COM" for now. It is written in one place in the code. | The name is not final |
| All | On the phone, Today, Calendar, Study and Chat are one tap away, and everything else at most two. Until Sections 5 and 8 add theirs, Needs you and quick add are one tap away too. A bar at the bottom ([DESIGN.md](../../DESIGN.md#navigation)). | PRD part 7 |
| All | One plan file for each section. The former files 01a, 01b and so on are now parts inside it, with the same labels. | The user asked for it. Labels such as "05a, Task 8" still work. |
| All | **One Tauri app with everything inside it, instead of a Node server and a browser** | The owner's decision, 27 December 2026. Shape and evidence: [Architecture](#architecture). |
| All | Rules, database, jobs and connections in Rust, screens in TypeScript | A1 and A3: jobs must run with the window closed, and window and phone must share one copy |
| All | One `axum` router for both. The window calls it in memory through one command, `api`. | Every route in the plans stays as it was, and the phone needs no second list of actions |
| All | The pure rules are a crate of their own | Its short list of dependencies, a test and three clippy rules keep database, network, clock and chance out of them |
| All | Secrets in the Windows Credential Manager, no key file, no `secret` table | The app only runs while the student is signed in, so the reason for the key file is gone |
| All | Start at sign-in instead of before it, no restart every 5 minutes | A window and a tray icon need a signed-in user. The loss is written down in A3. |
| All | No streams between engine and screen | A Tauri command answers once, and Tailscale's behavior is unverified |
| All | JSON keeps Rust's `snake_case` names | One name for one thing |
| All | The engine gets Windows abilities as a struct of functions, `Platform`, not as a trait or a second crate | It must run and be tested without Tauri, and nine functions need no more than that |
| 1 | Restoring and deleting everything write `pending.json` and restart. The work is done before the database is opened. | Windows doesn't let open files be replaced |
| 1 | `cargo-deny` and the pinned files are fetched by `npm run setup` into the project, each with its SHA-256 | Nothing is installed on the PC, and a changed file stops the build |
| 1, 2 | `jiff` 0.2 instead of 1 | The newest `ts-rs` and `schemars` only know 0.2. A small change once they follow. |
| 1 | `tower` is named as a library of the engine | Calling the router without a port needs its `oneshot`. `axum` brings it along anyway. |
| 1 | An app that can't start shows Windows' own message box with the reason, not a web window | It has to work when the web side can't. Its button says OK, not Quit. |
| 1 | `serde_rusqlite` turns rows into structs | A few lines of our own would have to repeat what it does for `bool`, empty fields and column names |
| 10 | Cards are exported in the window only | On the phone a file would go to its downloads and stay there. S10-26 asks for no place. |
| 1, 6 | [Save a copy] puts a file into `exports\files\` and opens that folder. No downloads, and only from the window. | A web view in a tray app has no download bar, and the phone has [Open in Canvas] |
| All | The trials described in the plans ("Tried with a throwaway version") ran in JavaScript | They prove the rules and the numbers, not the Rust code. The same tables and generated cases are the tests of the Rust version. |
| All | The first look is rejected, and the new one, Skyline, is approved. Screens are built with their sections. | The owner's words, 27 December 2026 |
| All | The window draws its own title bar, with five window permissions (A9) | The approved look has the command box in it |
| All | A development build is an app of its own: identifier, data, port, secrets | Otherwise it would share the installed app's lock and change the real database |
| All | Data under a fixed name, not the product's, and outside the folders that the installer and WebView2 use | A restore would move the program away, and a new product name would lose the data |
| 1 | A Tailscale login is approved, not a device | Serve tells who the user is, not which device asks |
| 11 | Each student installs the app on their own PC. No server, sessions, student folders, status page or AI bill. | A11. The student's data never reaches the owner. |
| 11 | The way to a login without a secret inside the app is asked of the school and Instructure, and decides whether Section 11 goes on | A secret inside an installed program is public (RFC 8252) |
| 11 | A signed installer, and updates that arrive by themselves, only from Section 11 on | They cost money and a key that can't be lost, and one PC needs neither |

## Discrepancy log

Filled in by each agent when it checks the plan before its own. Rows up to "Final" were written for the web app that came before the Tauri app, and keep its names (`src/server`, `readSetting`). The fixes hold in the plans under the new names.

| Checked plan | Checked by | Problem found | Fix |
|---|---|---|---|
| PRD and prd/00 | Section 0 | The 0E message did not mention the API or AI, but PRD part 15 says AI use must be disclosed | Added one sentence to the message in prd/00 |
| PRD and prd/00 | Section 0 | prd/08 says the 3-second chat target is confirmed in 0C, but 0C did not measure it | Added to 0C's measures |
| PRD and prd/00 | Section 0 | PRD part 14 gives Section 0 two questions (phone type, PC availability) that prd/00 never asked | Added to "Before starting" in prd/00 |
| PRD and prd/00 | Section 0 | PRD part 15 left ntfy's 3-day delay limit to be confirmed | Confirmed in the ntfy docs, row updated |
| 00 plan | Section 1 | Test 0D-5 did not check for internet before sign-in, and the plan had softened Microsoft's "no access to the network" to "network shares". Section 1 needs to reach Canvas at that point. | Exact wording restored, and the test page now shows whether the internet works |
| 00 plan | Section 1 | The Canvas probe refused any other address, so its own file download test would fail if Canvas redirects downloads | Downloads may redirect, over https and without the token |
| 00 plan | Section 1 | If the token died halfway, every remaining course would have been marked "blocked" | On a 401 the probe checks the login again, and stops if it is dead |
| 00 plan | Section 1 | The private-words check misses names, without an error, if the list is saved as "UTF-8 with BOM" (tried it) | Task 2 says which encoding to pick |
| 00 plan | Section 1 | The startup script assumed the admin window was already in the repo folder. It opens elsewhere. | Added the line that goes there |
| 00 plan | Section 1 | S2-12 needs quiz time limits and attempts, but 0A never tried to read them | Added to the assignments row of 0A's table |
| PRD and prd/01 | Section 1 | PRD part 11 promises "delete everything", but only Section 11 had a requirement for it | Added S1-36 to prd/01 |
| SHARED | Section 1 | Node 22 was fixed as the runtime, but its support ends in April 2027 | Changed to Node 26, see the decision log |
| 01b plan | Section 2 | `ReadResult` "ok" meant "complete list", but Task 4's hidden-files list and Task 2's skipped items are never complete. Real files would have been marked removed. | Added `isComplete` to it |
| 01b plan | Section 2 | A "login still works" answer was reused for a minute. A token that died in that minute would make every later page look blocked for a day (S1-23). | Asked every time |
| 01b plan | Section 2 | "Refuse private network addresses" had no rule, and sat in the Canvas folder where the calendar link can't use it | Exact rule, in `src/server/core/public-fetch.ts` |
| 01a plan | Section 2 | `readSetting` took a schema and default at every call, while Task 5 and SHARED say there is one list | It now reads both from the list |
| 01a plan | Section 2 | The route example would not compile (Fastify types the input as unknown), and a body could replace the id in the address | Added `readInput`, address wins |
| 01a plan | Section 2 | No task created `makeTestApp`, which every test uses | Added to Task 3 |
| prd/02 | Section 2 | "Disagreement asks" and part 4's "a changed Canvas date acts" contradict each other when an old syllabus disagrees | One sentence added under "Which source wins" |
| 02b plan | Section 3 | A question about "Oct 12 or Oct 14" was dropped after its one date, `relevantOn`. On Oct 13 it would vanish while Oct 14 could still be true. | Added `expiresOn`, the last possible date |
| 02b plan | Section 3 | Every Canvas calendar event became a deadline. A weekly "Lecture" event would be 28 tasks, and "Midterm 2 review" would be joined with Midterm 2. | Events carry a start and end, and only `isDeadlineEvent` ones become tasks |
| 02b plan | Section 3 | Only the knowledge folder may read `fact`, but nothing let others read class times, breaks or topics | Added `listCourseEntries` |
| 02b plan | Section 3 | `SourceLine`, `Question`, `Answer` and `AnswerHandler` were used but never defined | Defined in the two contracts |
| 02b plan | Section 3 | "The school's time zone" had no source without Canvas, and no function turned a day and time into a `DueValue` | Added `schoolTimeZone` and `toDueValue` |
| 02b plan | Section 3 | The question card needed two taps (choose, then save), but S3-11 asks for one | One button per answer |
| 02b plan | Section 3 | "Tentative" shared a field with "worked out", so a tentative "Week 5" date lost its "worked out" mark (S2-04) | Tentative is only on the task |
| 02b, 02c plans | Section 3 | `document:<slot>` was never defined. A new syllabus posted as a new file would have left the old one's dates in place. | The slot is the document's role, stored on `document` |
| 02b, 02c plans | Section 3 | An exam's room had no field to go into | Added `place` |
| 02a, 02c plans | Section 3 | "No class on Thursday" was read without its day, and a room change for one day would have changed every class | Added `when_text`. One-day changes go to Section 3. |
| 02a, 02b plans | Section 3 | The form had no place for "every other week" or "first half only", though the data model did | Added `pattern_text`, checked in the review |
| 02a plan | Section 3 | A comment said quick add uses the AI | Removed |
| Section 1 plans | Section 3 | None found, apart from the new tables now named in 01a's data model | - |
| 03a plan | Section 4 | A pattern with other weekdays is a new entry. Its classes would have got new ids, so a cancelled class came back, and absences lost their class. | The new entry takes over the dropped row of the same course, kind and day |
| 03a plan | Section 4 | A pattern that starts in week 8 would have added classes back to week 1 | `from` applies whenever the course already had classes of that kind |
| 03a plan | Section 4 | "From today on" makes a second entry with the same natural key | The day is added to the key |
| 03a plan | Section 4 | An online exam open for a week, without a known time limit, would have become a 2-hour exam | No limit known: more than 4 hours counts as a window |
| 03a plan | Section 4 | Only two of the changes a plan depends on were said to be announced. Busy times, quiet hours, moved classes and unfollowing were not. | Table of who announces what, and the area `settings` |
| 03b plan | Section 4 | `running` and `finished` in `BlockView` were not defined | Defined |
| 02b plan | Section 4 | When two tasks are joined, one id vanished, and blocks or scores pointing at it with it | The row stays with `joined_into`, and `TaskView` has `joinedTaskIds` |
| 01a plan | Section 4 | The data model lacked the planner's tables | Added |
| prd/04 | Section 4 | S4-03 asks to finish 24 hours before, but exam study runs up to the evening before (its own table, and prd/10) | One sentence: the target is for work that is handed in |
| 04a plan | Section 5 | Planning an overfull week again with nothing changed moved blocks in about 5 of 20,000 weeks, and rule 7 hid it behind "when everything fits" | Step 8 keeps the old blocks unless a heavier item really gains. Tried on 20,000 weeks: none move. Rule 7 now always holds. |
| 04b plan | Section 5 | The "nothing changed" check compared with the blocks from before the plan, so after every plan that moved something the week was planned again | The hash is taken after saving, and after an undo |
| 04a plan | Section 5 | It was not said that `wish` is worked out again before each piece. Example 2 (60 + 30) needs that. | One half-sentence |
| 04a plan | Section 5 | The activity text in Task 7 did not match example 1 | 10 h 45 in 10 blocks |
| 04a plan | Section 5 | [Start] stored `started_at`, but no function did it and no view showed it | Added `startBlock` and `startedAt` |
| prd/05 | Section 5 | "Due in 4 hours" and "not handed in yet" can be false when a waiting message arrives | One sentence above the examples |
| 05a plan | Section 6 | An urgent change that waits as a question (exam moved today, deadline now within 48 hours) fell under "a question about something within 3 days", so it was not urgent | The first row that fits counts, open questions included |
| 05a plan | Section 6 | An exam's room was watched, but no text or row said what is told when it changes | One text without the room, and the row for exams within 7 days |
| 05a plan | Section 6 | After two tasks are joined, the same deadline could be told again under the other id | `joinedTaskIds` are looked at |
| 05b plan | Section 6 | None found. That [Material] needs an `https` address is handled in 06b, Task 7. | - |
| 01a plan | Section 6 | The "every table has `owner_id`" test would fail on the helper tables SQLite makes for a search table | Tables of type `shadow` are left out |
| prd/06 | Section 6 | "Lecture number that fits the count" plus the topic can both be wrong together after a cancelled class the app never heard of | One sentence: the count must have been checked once |
| 06a plan | Section 7 | Hits in unfollowed courses were taken out after `LIMIT`. In a trial 60 slides of an old course hid all 13 real hits. | Filtered inside the query. It reads 500 rows, so "8 more in this file" can be counted. |
| 06a plan | Section 7 | Task 4's test "a removed page is not found" contradicted Task 1, where the text of removed files stays | The test names both cases |
| 06b plan | Section 7 | The proof of the count asked for two files with a number **and** a date. Course A has one, so lectures 3 and 4 would not be confirmed as its table says. The trial had counted date-only files too. | "Whose class is known from a date in the name or from the student" |
| 06b plan | Section 7 | `LectureFile` had no status, so nobody could show a likely recording as "maybe" | Added `status` |
| 06b plan | Section 7 | "Then two topics share that class", but a lecture had room for one | `topics` is a list for matching; the view joins the titles |
| 06b plan | Section 7 | How the reading of a topic is found, and the question about slides of a cancelled class, were not defined. With 0B under 4, the student's own files had no status. | All three defined |
| 04a, 04b plans | Section 7 | Undo was exact only if nothing else had happened, and otherwise not described | One rule, and `plan_run.changes` |
| 04b plan | Section 7 | Estimates and "finished" were written as facts of a task, but a catch-up is not a task | `work-store.ts` in 07b |
| 02b plan | Section 7 | An option of a question could not lead to a page, and an absence policy had no place for lates or lab limits | Added `path` and `absenceRule` |
| 07a plan | Section 8 | The absence count could still reach the phone's kept copy: `/api/today` carries `firstQuestion`, and `absence_limit` has the count in its words | `isPrivate` on a question (02b). Today counts it but doesn't show its words (03b). |
| 07a plan | Section 8 | "What if" added a class that was already marked a second time, and had no words for courses with points or without a limit | Both defined in Task 6 |
| 07a plan | Section 8 | The weekly line says "Tap to say", but nothing said that the page it opens shows the question | One sentence in Task 5 |
| 07b plan | Section 8 | The item of the message held `marked_at`, so changing missed to excused would tell the same catch-up twice | `opened_at` |
| 07b plan | Section 8 | "The next class" was not said to be after now. For a class of last week it could be over, and the block would say "Before the next class" about the past. | The first class after now |
| 07b plan | Section 8 | `catch_up` had no `line`, so nobody could tell what happens on a day without room | Line added |
| 04b plan | Section 8 | Only today can get more time by a function, but the PRD's example raises tomorrow's limit | `raiseLimit`, built in 08a, Task 5 |
| 08b plan | Section 9 | The chat answer became a stream, so 04b's hook ("before the answer is sent") came too late for changes made inside a message: a typed "yes", a one-tap choice, "undo that" | `handle-message.ts` calls `replanIfNeeded` itself (08b, Task 1) |
| 08a, 08b plans | Section 9 | The model that chooses an action was given the student's last two messages. A tapped choice or suggestion is stored as one, and its label holds course names and titles from Canvas. That broke the barrier of S8-31. | Only typed messages are passed on. `read_by` has `suggestion`, and the marker test covers both. |
| 08a plan | Section 9 | A typed "yes" would have applied the ticks as the server made them, also a part the student had unticked on the card | The page sends the ticks along (`ticked`) |
| 08a plan | Section 9 | `skip_facts` had no line type for facts of `whatIf` without a source: a `fact` line needs one, and a `note` may hold no number | They are `own` lines |
| 08a plan | Section 9 | "I was sick Monday to Wednesday" about past days called `clearDays`, which is only for today or later (07a) | Only days from today on are cleared. For past days the card has only the classes. |
| 08a, 03a plans | Section 9 | `apply` returns warnings, but `changeMeeting` returned nothing. For busy times no function was named. | `changeMeeting` returns its warnings, and 03a names `addBusyTime` |
| 08a, 06b, 04b plans | Section 9 | Chat used the tables `lecture_change` and `plan_run`, which only their own folders may read | `changeLectures` (06b, Task 1) and `listPlanChanges` (in `replan.ts`, built in 08a) |
| 08b plan | Section 9 | In "plan my week", an answer to `does_not_fit` was no proposal, so "undo that" would have undone an older change | It is stored as an applied proposal (08b, Task 4) |
| 04a plan | Section 9 | Its note told Section 9 to raise the `weight` of items in a weak course. Weight decides who goes short, so that could push out exam study of another course. | Note replaced: a second pass (09b, Task 1) |
| 01a plan | Section 9 | The data model planned a `score` table with `is_what_if`, so real and tried scores would share a table | Row replaced. Real ones are facts, tried ones are not stored. |
| 09b plan | Section 10 | A pinned or started extra block would have vanished: `main` got no work item for it, and 04a removes blocks without one | `main` gets an item for each such block. Rule 14 says what it compares. |
| 09b plan | Section 10 | Extra blocks have no `task_id`, so nothing gave them links or words | Those of the task named in the key; `describe-block.ts` added to the files |
| 09a plan | Section 10 | The activity for a changed target could name it. 04b shows activities as "Because" on Today, which the phone keeps. | It says "Target changed", without letter or number |
| 09b plan | Section 10 | Chat row 19 asked "In which course?" though only one course has scores | It answers. With two or more it asks. |
| 09a, 09b plans | Section 10 | Worked grade examples calculated again by hand: no error | - |
| 04a, 08b plans | Section 10 | Notes told Section 10 to give reviews a shorter shortest block, and to use `writeText` for summaries, where no quote can be checked | Both notes replaced (10a, Task 6; 10c, Task 3) |
| 10a plan | Section 11 | "Known before its day: nothing changes" left the card due for its exam again at once. In a run, 10 known cards were asked 210 times in exam week. | Only `lastOn` becomes today. Now 30 times. |
| 10a plan | Section 11 | "Missed: back in 3 days" could be later than the day already set, so a missed card came back after a known one | Or on its set day, if sooner. Run over 160,000 answers: never later now. |
| 10a plan | Section 11 | Reviews lower the plan's daily limit, and 04b and 08a write `day_limit` from the plan's numbers. An accepted raise was 10 minutes too small. | The review minutes are added back before writing |
| 10a plan | Section 11 | With the PC off, the phone's kept review cards stayed open during an exam (S10-41) | The kept answer carries the exam times |
| 10b plan | Section 11 | Not said when a topic of several lectures counts as missed | If one of its lectures does |
| 10c plan | Section 11 | A quiz with several attempts can still be taken after the first hand-in, but help opened then | "Handed in" ends the question only for a quiz known to allow one attempt |
| 10c plan | Section 11 | During an exam or quiz, cards written by hand stayed in the reviews. 10a had left that to 10c. | Left out too |
| 10c plan | Section 11 | The switch for a course missed search by meaning and the export of AI cards (S10-40) | Both added |
| 10a, 10b, 10c plans | Section 11 | Worked examples calculated again by hand (dates, 225 minutes in 15 parts, three exams, gate numbers): no error. No second scheduler found. | - |
| 01a plan | Section 11 | **Closed road (PRD part 9, number of users):** files were named by content only, so two students shared one, and one student's clean-up would have deleted the other's (S11-22) | The owner's id is part of the path, in backups too |
| 01a plan | Section 11 | Not said that jobs run for each owner | One ticker, all jobs, each owner |
| 02a plan | Section 11 | **Closed road (AI model with many users):** `fillForm` didn't know whose call it was, so no limit for each student was possible | The queue comes from `aiFor(db)` |
| 02a plan | Final | `aiFor(db)` stood only in a comment. No task built it, and it was in no contract row, though 11b depends on it | Built in 02a, Task 6; added to the `fillForm` row |
| 05a plan | Final | "Tasks not done" could be read as `isWorkDone`. An essay that is finished but not handed in would then have got no alarm. | Only "handed in" silences `hand_in`, the brief and a change message |
| 07b plan | Final | Late slides were told only while the catch-up was open. It is usually done before the next class, so slides two days late were never told (S7-13). | Also told once when it is done, for 14 days, without a new block |
| 07b plan | Final | Only `markClasses` announced a change. Dropping or keeping a catch-up, [Plan it again] and a ticked video never asked for a plan. | Every change of `catch_up` announces `attendance` |
| 07b plan | Final | "3 catch-ups are planned" on the lock screen is an absence count | Text without the number |
| 07b, 09b plans | Final | `findChoices` and `pullForward` had to call the new planner function, but their files were not in the lists | Added to both |
| 09b plan | Final | After the update every score that was already there would have counted as new. "Gone if the page was opened" had nothing that stores it. | `has_score` starts as null, first look is silent; the condition is removed |
| 09b plan | Final | It asked for 200 ms where 07b allows 500 ms with wishes | Both named |
| 10a, 10c plans | Final | The review minutes are added back in four files, and the switch and live quizzes change `reviews.ts` and `meaning.ts`. None were listed. | Added to the files |
| 11a plan | Final | The invite was lost on the trip to Canvas and back, so no new student could have joined | `sign_in.invite_hash` |
| 11a plan | Final | The guard refused the login page's own scripts. After a school ended, "everything stays readable" was untrue once the session was over. | Both said exactly |
| 11b plan | Final | "Gone after 14 days" holds for the far backups, but copies of `service.db` made before updates were kept by number, not by age | Deleted after 7 days |
| 11b plan | Final | `web-push-sender.ts` lay in a folder that doesn't exist | `src/server/notify` |
| SHARED | Final | `Change` area `settings` was listed under 04b, but 03a defines and announces it. 05a uses 03a's `class_change`, which had no row. | Rows corrected and added |
| SHARED, architecture | Review of the Tauri shape | Data folder equal to the install folder, so a restore would have moved the program away | Fixed name of its own, and only `data\` is swapped (A4) |
| SHARED, architecture | Review of the Tauri shape | A development build would have opened the installed app's window, or migrated the real database | It is an app of its own (A4) |
| SHARED, architecture | Review of the Tauri shape | A Tauri answer has no status or type, so an error looked like success | The envelope (A2) |
| SHARED, architecture | Review of the Tauri shape | "Caught, that job only" had no mechanism, and one panic could have locked the database for good | Catching layer, own tasks, no `panic = "abort"`, test (A3) |
| SHARED, architecture | Review of the Tauri shape | Transactions of several areas can't be nested in `rusqlite`, and a second lock would hang the app | The lock is taken once, transactions count their depth (A4) |
| SHARED, architecture | Review of the Tauri shape | Opening the window from the tray could hang on Windows, and `--hidden` would have shown it | One async `open_window()`, `create: false` (A3) |
| SHARED, architecture | Review of the Tauri shape | Running a newer installer switches off the start with Windows, without a word | Written again at every start (A3) |
| SHARED, architecture | Review of the Tauri shape | The CSP blocked the phone's manifest | Three more lines for the phone (A9) |
| SHARED, architecture | Review of the Tauri shape | The rules crate could still read the clock through `jiff`, and `HashMap` changes its order | Clippy rules (A1) |
| SHARED, architecture | Review of the Tauri shape | Uploads were refused by the guard and by a 2 MB limit; "a new device is approved" can't be built | Upload routes named; a login is approved (A2, A6) |
| SHARED, architecture | Review of the Tauri shape | Calendar links were not in the list of secrets, names had no owner, and nobody said what is missing after a restore | A5 completed |
| SHARED, architecture | Review of the Tauri shape | Screens could not know what the phone must not see, and nobody gave the engine the web files | `GET /api/me`, and a function that gives files (A2) |
| Rust in 01a to 11 | Review of all plans | `AppError` stood in the rules crate, and rules used types of the engine. Neither can compile. | `AppError` is in the engine, and rule 11 says where types live |
| SHARED, A2 | 01a, Task 1 | Tauri overwrites `Content-Type` on every call, so the type of a body would have been lost | `X-Content-Type` in the envelope |
| SHARED, A4 and 01a | 01a, Task 1 | The development config was only used with `--config`. A plain `cargo build` would have had the installed app's lock and data | `build.rs` applies it to every debug build |
| 01a | 01a, Task 2 | `--no-dev-server` can't be built into `npm run tauri dev` | `npm run dev` |
| SHARED, A2 | 01a, Task 3 | If an answer gets lost, Tauri sends the same call again by itself, so a change could happen twice | An id on every call that changes something. The second one is refused (01a, Task 7). |
| 01a | Review of 01a, Task 6 | A job saw neither its last try nor the database. A failed backup or sync would have been tried again every minute, and the sync could not see its deadlines. | `is_due` gets the database and `last_started_at` |
| 01a | Review of 01a, Task 7 | Every refused visitor wrote lines into the log, so anybody who knocks could fill it | The guard stands before the log, and each reason is logged once |
| 01a | Review of 01a, Task 8 | The status line could not say which job failed, and an error while drawing left an empty window without a Close button | A job has a `title`, and its message is whole sentences that name the thing; one error boundary with the title bar |
| SHARED, A9 | 01a, Task 8, tried in the real window | Open question: is our own title bar worse than a normal one? | It stays. Dragging, resizing by the edges, the smallest width, double-click and dragging out of the maximized state work like a normal window. Snapping with the mouse is still checked by the owner. |
| 01a | Review of 01a, Tasks 9 and 10 | "Restore" deleted the old data although a file that another program held was missing from the safety backup. A damaged file in `backups\files` was trusted by its name for ever. | The old data stays as `data.damaged-<stamp>` unless the safety backup holds all of it, and stored files are checked again |
| 01a | Review of 01a, Tasks 9 and 10 | A restore brought back a removed phone login and a second folder that the student had stopped using. A changed backup could name tables that lead out of the export folder. | Phone access and the second folder belong to the PC; a backup must have the tables that the migrations make |
| 01a | Review of 01a, Tasks 9 and 10 | Two PCs with one second folder delete each other's backups after 14 days | Settings says to use a folder of its own for each PC. A folder for each PC inside it is not built. |
| A3, 01a | Building 01a, Task 11 | The autostart plugin turns the entry on again after the student switched it off in Windows' Task Manager | About 30 lines of our own, which leave that choice alone |
| 01b | Review of 01b, Task 4 | The start for announcements moved with the term, so a school that changes the term made old ones look removed. Texts that Canvas holds back replaced the stored ones. | A start that never moves, and a missing text keeps the stored one |
| 01b | Review of 01b, Task 4 | The calendar was also asked for assignments, only to throw them away, and a refusal of that question hid the real events | Only `type=event` is asked |
| 01b | Review of 01b, Task 4 | A hidden file list means up to 300 single questions for a course at every sync | Read once a day, 15 minutes at most for each kind |
| 01a | Review of all plans | The newest `jiff` doesn't fit the newest `ts-rs` | Versions named, and proven in 01a, Task 2 |
| 02b | Review of all plans | A question's `kind` was a fixed text, which can't be read back from the database (found while fixing) | `String` |
| All | Review of all plans | Nothing said what a chat does while the look isn't approved | Rule 12 |
| 02c | Review of all plans | [Open original] opened course files, against 01b | [Open in Canvas] and [Save a copy] |
| SHARED, 01a | Review of all plans | The list of `pc_only` routes was incomplete | Completed in A2, and a test compares it |
| 05a | Review of all plans | A backup restored on the same PC would have told old things again | `restored_at` |
| 01b, 03b, 05a | Review of all plans | The phone offered to replace the token, which only the window may | Words that point to the PC |
| 06b, 09a | Review of all plans | Both created `random_course.rs` | 09a's is `random_grades.rs` |
| 01b | Review while building | A pasted token was lost when Canvas was busy, and a changed backup could decide where a new token goes | The field keeps it until Canvas has decided; the token is stored together with its address; without one the student types the address |
| 01b | Building 01b, Task 7 | The Courses screen stood in the UX design and in the file list, but in no task | Part of Task 9, before the whole-app story that needs it |
| 01a, 02 | Review of 01b, Task 7 | "This can't be undone" would have stood on every line of news from Canvas | Only on things that somebody did |
